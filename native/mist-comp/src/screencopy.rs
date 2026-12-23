//! wlr-screencopy-unstable-v1: screenshots (grim, screenshot.sh, shot.sh) and screen casting through
//! xdg-desktop-portal (-wlr / -hyprland: OBS, Discord, browsers).
//!
//! A copy re-renders that output offscreen: no cost unless a client asks. shm buffers are read back in the
//! buffer's own byte order (BGRA) when the driver can; dmabuf buffers (`screencopy_dmabuf on` in comp.conf)
//! are rendered into directly on the GPU, nothing read back. `copy_with_damage` (casting) waits until the
//! output shows a new frame: a still screen costs nothing. Casting is announced to mist-ui ("screencast"
//! events). Locked sessions refuse (never leak the desktop behind the lock).
use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            damage::OutputDamageTracker,
            gles::{ffi, GlesError, GlesRenderer, GlesTarget, GlesTexture},
            Bind, ExportMem, Offscreen, Renderer,
        },
    },
    output::Output,
    reexports::{
        wayland_protocols_wlr::screencopy::v1::server::{
            zwlr_screencopy_frame_v1::{self, ZwlrScreencopyFrameV1},
            zwlr_screencopy_manager_v1::{self, ZwlrScreencopyManagerV1},
        },
        wayland_server::{
            protocol::{wl_buffer::WlBuffer, wl_shm},
            Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource,
        },
    },
    utils::{Physical, Rectangle, Transform},
    wayland::{dmabuf::get_dmabuf, shm::with_buffer_contents_mut},
};

use crate::{udev::OutElem, MistComp};

pub struct FrameData {
    output: Option<Output>,
    /// physical, output-relative
    region: Rectangle<i32, Physical>,
    /// the pointer drawn in (screen casting usually asks for it)
    cursor: bool,
}

pub struct Pending {
    frame: ZwlrScreencopyFrameV1,
    buffer: WlBuffer,
    /// copy_with_damage: served once the output shows a frame newer than this one
    after: Option<u64>,
    damage: bool,
}

pub fn init(dh: &DisplayHandle) {
    dh.create_global::<MistComp, ZwlrScreencopyManagerV1, _>(3, ());
}

impl GlobalDispatch<ZwlrScreencopyManagerV1, ()> for MistComp {
    fn bind(_: &mut Self, _: &DisplayHandle, _: &Client, res: New<ZwlrScreencopyManagerV1>, _: &(), init: &mut DataInit<'_, Self>) {
        init.init(res, ());
    }
}

impl Dispatch<ZwlrScreencopyManagerV1, ()> for MistComp {
    fn request(
        state: &mut Self,
        _: &Client,
        mgr: &ZwlrScreencopyManagerV1,
        req: zwlr_screencopy_manager_v1::Request,
        _: &(),
        _: &DisplayHandle,
        init: &mut DataInit<'_, Self>,
    ) {
        use zwlr_screencopy_manager_v1::Request;
        let (frame, output, region, cursor) = match req {
            Request::CaptureOutput { frame, output, overlay_cursor } => (frame, output, None, overlay_cursor != 0),
            Request::CaptureOutputRegion { frame, output, x, y, width, height, overlay_cursor } => {
                (frame, output, Some(Rectangle::<i32, Physical>::new((x, y).into(), (width, height).into())), overlay_cursor != 0)
            }
            Request::Destroy => return,
            _ => return,
        };
        let Some(output) = Output::from_resource(&output) else {
            let f = init.init(frame, FrameData { output: None, region: Default::default(), cursor: false });
            f.failed();
            return;
        };
        let size = output.current_mode().map(|m| m.size).unwrap_or_default();
        let full = Rectangle::from_size(size);
        let region = region.and_then(|r| r.intersection(full)).unwrap_or(full);
        let f = init.init(frame, FrameData { output: Some(output.clone()), region, cursor });
        f.buffer(wl_shm::Format::Xrgb8888, region.size.w as u32, region.size.h as u32, region.size.w as u32 * 4);
        if mgr.version() >= 3 {
            // a whole output can go straight into a client's dmabuf (opt-in until tested on each driver)
            if state.config.screencopy_dmabuf && region == full {
                f.linux_dmabuf(Fourcc::Xrgb8888 as u32, region.size.w as u32, region.size.h as u32);
            }
            f.buffer_done();
        }
    }
}

impl Dispatch<ZwlrScreencopyFrameV1, FrameData> for MistComp {
    fn request(
        state: &mut Self,
        _: &Client,
        frame: &ZwlrScreencopyFrameV1,
        req: zwlr_screencopy_frame_v1::Request,
        _: &FrameData,
        _: &DisplayHandle,
        _: &mut DataInit<'_, Self>,
    ) {
        use zwlr_screencopy_frame_v1::Request;
        match req {
            Request::Copy { buffer } => {
                state.screencopy.push(Pending { frame: frame.clone(), buffer, after: None, damage: false });
                state.dirty = true;
            }
            Request::CopyWithDamage { buffer } => {
                // the client's first frame at once, then one per new output frame
                let out = frame.data::<FrameData>().and_then(|d| d.output.as_ref().map(|o| o.name())).unwrap_or_default();
                let now = state.out_seq.get(&out).copied().unwrap_or(0);
                let after = frame.client().and_then(|c| state.cast_seen.get(&c.id()).copied()).map(|seen| seen.max(now.saturating_sub(1)));
                state.screencopy.push(Pending { frame: frame.clone(), buffer, after, damage: true });
                state.dirty = true;
            }
            _ => {}
        }
    }
}

/// Serve queued copies (called from the main loop after rendering).
pub fn process(state: &mut MistComp) {
    if state.screencopy.is_empty() {
        return;
    }
    let mut waiting = Vec::new();
    for p in std::mem::take(&mut state.screencopy) {
        if !smithay::reexports::wayland_server::Resource::is_alive(&p.frame) {
            continue;
        }
        let Some(fd) = p.frame.data::<FrameData>() else { continue };
        if state.locked {
            p.frame.failed();
            continue;
        }
        let Some(output) = fd.output.clone() else { p.frame.failed(); continue };
        let seq = state.out_seq.get(&output.name()).copied().unwrap_or(0);
        if p.after.is_some_and(|a| seq <= a) {
            waiting.push(p);
            continue;
        }
        let (region, cursor) = (fd.region, fd.cursor);
        let ptr = state.seat.get_pointer().map(|p| p.current_location()).unwrap_or_default();
        let og = state.space.output_geometry(&output).unwrap_or_default();
        let scale = smithay::utils::Scale::from(output.current_scale().fractional_scale());
        let MistComp { space, gles, udev, headless, anim, cursor_status, .. } = state;
        let ok = {
            let copy = |r: &mut GlesRenderer, extra: Vec<OutElem>, clear| copy_into(r, space, anim, &output, region, &p.buffer, extra, clear);
            if let Some(h) = headless.as_mut() {
                copy(&mut h.renderer, Vec::new(), crate::scene::NESTED_CLEAR)
            } else if let Some(u) = udev.as_mut() {
                let extra = if cursor { crate::udev::pointer_elements(&mut u.renderer, &mut u.cursors, cursor_status, ptr, og, scale) } else { Vec::new() };
                copy(&mut u.renderer, extra, [0.0, 0.0, 0.0, 1.0])
            } else if let Some(g) = gles.as_ref() {
                copy(g.borrow_mut().renderer(), Vec::new(), crate::scene::NESTED_CLEAR)
            } else {
                false
            }
        };
        if !ok {
            p.frame.failed();
            continue;
        }
        if p.damage {
            if let Some(c) = p.frame.client() {
                state.cast_seen.insert(c.id(), seq);
            }
            p.frame.damage(0, 0, region.size.w as u32, region.size.h as u32);
            cast_note(state);
        }
        p.frame.flags(zwlr_screencopy_frame_v1::Flags::empty());
        let t = smithay::reexports::rustix::time::clock_gettime(smithay::reexports::rustix::time::ClockId::Monotonic);
        p.frame.ready((t.tv_sec as u64 >> 32) as u32, t.tv_sec as u32, t.tv_nsec as u32);
    }
    state.screencopy = waiting;
}

/// Render `region` of one output into the client's buffer: dmabuf on the GPU, shm read back.
fn copy_into(r: &mut GlesRenderer, space: &smithay::desktop::Space<smithay::desktop::Window>, anim: &crate::anim::Anims, output: &Output, region: Rectangle<i32, Physical>, buffer: &WlBuffer, extra: Vec<OutElem>, clear: [f32; 4]) -> bool {
    if let Ok(dmabuf) = get_dmabuf(buffer) {
        let mut dmabuf = dmabuf.clone();
        let size = smithay::backend::allocator::Buffer::size(&dmabuf);
        if size.w != region.size.w || size.h != region.size.h {
            return false;
        }
        let mut elements = extra;
        elements.extend(crate::scene::elements(r, space, None, false, output, anim, None).into_iter().map(|e| OutElem::Scene(crate::scene::ViewElem::Plain(e))));
        let mut tracker = OutputDamageTracker::new((size.w, size.h), 1.0, Transform::Normal);
        let Ok(mut fb) = r.bind(&mut dmabuf) else { return false };
        let Ok(res) = tracker.render_output(r, &mut fb, 0, &elements, clear) else { return false };
        // the client reads it as soon as `ready` arrives
        let _ = res.sync.wait();
        return true;
    }
    // shm: BGRA rows (the buffer's byte order) when the driver reads them back so, else RGBA swapped here
    let Some((px, swap)) = grab(r, space, anim, output, region, extra, clear) else { return false };
    with_buffer_contents_mut(buffer, |ptr, len, d| {
        if d.width != region.size.w || d.height != region.size.h || d.stride < d.width * 4 {
            return false;
        }
        let dst = unsafe { std::slice::from_raw_parts_mut(ptr, len) };
        let w4 = d.width as usize * 4;
        for y in 0..d.height as usize {
            let row = &px[y * w4..(y + 1) * w4];
            let off = d.offset as usize + y * d.stride as usize;
            let out = &mut dst[off..off + w4];
            if swap {
                // RGBA bytes -> XRGB8888 little endian (B, G, R, X)
                for (o, i) in out.chunks_exact_mut(4).zip(row.chunks_exact(4)) {
                    o[0] = i[2];
                    o[1] = i[1];
                    o[2] = i[0];
                    o[3] = 255;
                }
            } else {
                out.copy_from_slice(row);
            }
        }
        true
    })
    .unwrap_or(false)
}

/// A damage-driven copy was served: tell mist-ui casting started; a timer says when it stops.
fn cast_note(state: &mut MistComp) {
    let first = state.cast_last.is_none();
    state.cast_last = Some(std::time::Instant::now());
    if !first {
        return;
    }
    state.hypr_event("screencast", "1,0");
    let t = smithay::reexports::calloop::timer::Timer::from_duration(std::time::Duration::from_secs(1));
    let _ = state.loop_handle.insert_source(t, |_, _, st| {
        use smithay::reexports::calloop::timer::TimeoutAction;
        // no frame asked for 3 s (the stream ended or the client is gone)
        if st.cast_last.is_some_and(|t| t.elapsed().as_secs() >= 3) {
            st.cast_last = None;
            st.cast_seen.clear();
            st.hypr_event("screencast", "0,0");
            return TimeoutAction::Drop;
        }
        TimeoutAction::ToDuration(std::time::Duration::from_secs(1))
    });
}

/// Render one output's space (windows + layers, `extra` on top) offscreen once and read `region` back: BGRA when
/// the driver reads it so (`false`), else RGBA (`true`: bytes to swap).
fn grab(r: &mut GlesRenderer, space: &smithay::desktop::Space<smithay::desktop::Window>, anim: &crate::anim::Anims, output: &Output, region: Rectangle<i32, Physical>, extra: Vec<OutElem>, clear: [f32; 4]) -> Option<(Vec<u8>, bool)> {
    let size = output.current_mode()?.size;
    let mut tex: GlesTexture = r.create_buffer(Fourcc::Abgr8888, (size.w, size.h).into()).ok()?;
    let mut elements = extra;
    elements.extend(crate::scene::elements(r, space, None, false, output, anim, None).into_iter().map(|e| OutElem::Scene(crate::scene::ViewElem::Plain(e))));
    let mut tracker = OutputDamageTracker::new(size, 1.0, Transform::Normal);
    let mut fb = r.bind(&mut tex).ok()?;
    tracker.render_output(r, &mut fb, 0, &elements, clear).ok()?;
    let rect = Rectangle::new((region.loc.x, region.loc.y).into(), (region.size.w, region.size.h).into());
    read_any(r, &mut fb, rect)
}

/// `rect` of a rendered framebuffer: BGRA when the driver reads it so (`false`), else RGBA (`true`: bytes to swap).
pub fn read_any(r: &mut GlesRenderer, fb: &mut GlesTarget<'_>, rect: Rectangle<i32, smithay::utils::Buffer>) -> Option<(Vec<u8>, bool)> {
    [(Fourcc::Argb8888, false), (Fourcc::Abgr8888, true)].into_iter().find_map(|(format, swap)| Some((read_back(r, fb, rect, format, |px| px.to_vec()).ok()?, swap)))
}

/// Read `rect` of a rendered framebuffer and hand the pixels to `f`. Smithay reads through a pixel buffer object,
/// which OpenGL ES 2.0 does not have: there a plain glReadPixels, RGBA (Abgr8888) only.
pub fn read_back<T>(r: &mut GlesRenderer, fb: &mut GlesTarget<'_>, rect: Rectangle<i32, smithay::utils::Buffer>, format: Fourcc, f: impl FnOnce(&[u8]) -> T) -> Result<T, GlesError> {
    if !crate::blur::only_gles2(r) {
        let map = r.copy_framebuffer(fb, rect, format)?;
        return Ok(f(r.map_texture(&map)?));
    }
    if format != Fourcc::Abgr8888 {
        return Err(GlesError::UnsupportedPixelFormat(format));
    }
    let (w, h) = (rect.size.w.max(0), rect.size.h.max(0));
    let mut px = vec![0u8; w as usize * h as usize * 4];
    // a frame that draws nothing: it only makes `fb` the bound framebuffer
    let mut frame = r.render(fb, (w, h).into(), Transform::Normal)?;
    let err = frame.with_context(|gl| unsafe {
        while gl.GetError() != ffi::NO_ERROR {}
        gl.ReadPixels(rect.loc.x, rect.loc.y, w, h, ffi::RGBA, ffi::UNSIGNED_BYTE, px.as_mut_ptr() as *mut _);
        gl.GetError()
    })?;
    drop(frame);
    if err != ffi::NO_ERROR {
        return Err(GlesError::UnknownPixelFormat);
    }
    Ok(f(&px))
}

/// The renderer of whichever backend runs (headless tests, the DRM session, nested).
fn with_renderer<T>(state: &mut MistComp, f: impl FnOnce(&mut GlesRenderer, &smithay::desktop::Space<smithay::desktop::Window>, &crate::anim::Anims) -> T) -> Option<T> {
    let MistComp { space, gles, udev, headless, anim, .. } = state;
    if let Some(h) = headless.as_mut() {
        Some(f(&mut h.renderer, space, anim))
    } else if let Some(u) = udev.as_mut() {
        Some(f(&mut u.renderer, space, anim))
    } else {
        gles.as_ref().map(|g| f(g.borrow_mut().renderer(), space, anim))
    }
}

/// Pixels from `grab` (Argb8888 = BGRA in memory, or Abgr8888 = RGBA when `rgba`) as a binary PPM.
fn write_ppm(path: &std::path::Path, px: &[u8], w: usize, h: usize, rgba: bool) -> Result<(), String> {
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    out.reserve(w * h * 3);
    for p in px.as_chunks::<4>().0.iter().take(w * h) {
        out.extend_from_slice(&if rgba { [p[0], p[1], p[2]] } else { [p[2], p[1], p[0]] });
    }
    std::fs::write(path, out).map_err(|e| e.to_string())
}

/// IPC `shot` on the DRM session: the output rendered offscreen at once. The frame loop serves `shot` only
/// in the headless and nested backends, so on udev the IPC client waited for good.
pub fn shot_output(state: &mut MistComp, path: &std::path::Path, name: Option<&str>) -> Result<(), String> {
    if state.locked {
        return Err("locked".into());
    }
    let output = match name {
        Some(n) => state.space.outputs().find(|o| o.name() == n).cloned().ok_or_else(|| format!("no output {n}"))?,
        None => state.space.outputs().next().cloned().ok_or("no output")?,
    };
    let size = output.current_mode().ok_or("no mode")?.size;
    let region = Rectangle::from_size(size);
    let (px, rgba) = with_renderer(state, |r, space, anim| grab(r, space, anim, &output, region, Vec::new(), [0.0, 0.0, 0.0, 1.0])).flatten().ok_or("render failed")?;
    write_ppm(path, &px, size.w as usize, size.h as usize, rgba)
}

/// IPC `shot-win <out.ppm> <app_id>`: one window alone, at its output's scale, with nothing that covers it
/// (tests and bug reports without taking the screen from the user).
pub fn shot_window(state: &mut MistComp, path: &std::path::Path, app_id: &str) -> Result<(), String> {
    use smithay::backend::renderer::{element::{surface::WaylandSurfaceRenderElement, AsRenderElements}};
    if state.locked {
        return Err("locked".into());
    }
    let w = state.space.elements().find(|w| crate::hyprcompat::app_id(w) == app_id).cloned().ok_or_else(|| format!("no window {app_id}"))?;
    let scale = state.space.outputs_for_element(&w).first().map(|o| o.current_scale().fractional_scale()).unwrap_or(1.0);
    let geo = w.geometry();
    let size = geo.size.to_f64().to_physical_precise_round::<f64, i32>(scale);
    if size.w <= 0 || size.h <= 0 {
        return Err("empty window".into());
    }
    let res = with_renderer(state, |r, _, _| -> Option<Vec<u8>> {
        let loc = smithay::utils::Point::<i32, smithay::utils::Logical>::from((-geo.loc.x, -geo.loc.y)).to_f64().to_physical_precise_round::<f64, i32>(scale);
        let elems: Vec<WaylandSurfaceRenderElement<GlesRenderer>> = w.render_elements(r, loc, scale.into(), 1.0);
        let mut tex: GlesTexture = r.create_buffer(Fourcc::Abgr8888, (size.w, size.h).into()).ok()?;
        let mut fb = r.bind(&mut tex).ok()?;
        let mut tracker = OutputDamageTracker::new(size, scale, Transform::Normal);
        tracker.render_output(r, &mut fb, 0, &elems, [0.0, 0.0, 0.0, 1.0]).ok()?;
        let px = read_back(r, &mut fb, Rectangle::from_size((size.w, size.h).into()), Fourcc::Abgr8888, |px| px.to_vec()).ok()?;
        drop(fb);
        let _ = r.cleanup_texture_cache();
        Some(px)
    });
    let px = res.flatten().ok_or("render failed")?;
    write_ppm(path, &px, size.w as usize, size.h as usize, true)
}
