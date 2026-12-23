//! Real session backend: libseat + udev + DRM/GBM (single GPU) + libinput.
//!
//! Damage driven like the nested backend: an output renders only when the state is dirty and its previous
//! frame has been scanned out (vblank). Idle = no renders, no timers. NVIDIA: no overlay planes (they break),
//! cursor plane and direct scan-out stay on.
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::Duration,
};

use smithay::{
    backend::{
        allocator::{
            dmabuf::Dmabuf,
            gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
            Fourcc,
        },
        drm::{
            compositor::FrameFlags,
            exporter::gbm::GbmFramebufferExporter,
            output::{DrmOutput, DrmOutputManager, DrmOutputRenderElements},
            DrmDevice, DrmDeviceFd, DrmEvent, DrmNode, NodeType,
        },
        egl::{context::ContextPriority, EGLContext, EGLDevice, EGLDisplay},
        libinput::{LibinputInputBackend, LibinputSessionInterface},
        renderer::{
            element::{
                memory::MemoryRenderBufferRenderElement,
                surface::{render_elements_from_surface_tree, WaylandSurfaceRenderElement},
                Kind,
            },
            gles::GlesRenderer,
            ImportDma, ImportMemWl,
        },
        session::{libseat::LibSeatSession, Event as SessionEvent, Session},
        udev::{all_gpus, primary_gpu, UdevBackend, UdevEvent},
    },
    desktop::{
        layer_map_for_output,
    },
    input::pointer::{CursorImageAttributes, CursorImageStatus},
    output::{Mode as WlMode, Output, PhysicalProperties},
    reexports::{
        calloop::{
            timer::{TimeoutAction, Timer},
            EventLoop,
        },
        drm::{
            control::{connector, crtc, Device as _, ModeTypeFlags},
            Device as _,
        },
        input::Libinput,
        rustix::fs::OFlags,
        wayland_server::backend::GlobalId,
    },
    utils::{DeviceFd, IsAlive, Scale, Transform},
    wayland::{
        compositor::with_states,
        dmabuf::{DmabufFeedbackBuilder, DmabufState},
    },
};

use crate::{cursor::Cursors, CalloopData, MistComp};

smithay::backend::renderer::element::render_elements! {
    pub OutElem<=GlesRenderer>;
    Pointer = MemoryRenderBufferRenderElement<GlesRenderer>,
    CursorSurface = WaylandSurfaceRenderElement<GlesRenderer>,
    Scene = crate::scene::ViewElem,
}

/// a queued frame carries the wp_presentation feedback of what it shows (sent at its vblank)
type Feedback = Option<smithay::desktop::utils::OutputPresentationFeedback>;
type Mgr = DrmOutputManager<GbmAllocator<DrmDeviceFd>, GbmFramebufferExporter<DrmDeviceFd>, Feedback, DrmDeviceFd>;
type Out = DrmOutput<GbmAllocator<DrmDeviceFd>, GbmFramebufferExporter<DrmDeviceFd>, Feedback, DrmDeviceFd>;

struct Surf {
    output: Output,
    drm_output: Out,
    global: GlobalId,
    /// a frame is queued: wait for its vblank before rendering again
    pending: bool,
    /// something changed while a frame was queued: render this output again at its vblank
    redraw: bool,
    /// nothing changed on screen: frame callbacks wait for the next (estimated) vblank, so a client that
    /// commits every frame without damage (a browser) runs at the refresh rate, not in a busy loop
    idle_tick: bool,
    /// frames queued, and the vblank watchdog (one timer per output, armed while frames are queued)
    queued: u64,
    watchdog: bool,
    /// page flips the kernel refused (logged first, then rarely)
    flip_errors: u64,
    /// adaptive sync on now; None = the output refused it (never retried)
    vrr: Option<bool>,
    /// the connector's modes (wlr-output-management picks among them)
    modes: Vec<smithay::reexports::drm::control::Mode>,
}

pub struct Udev {
    pub session: LibSeatSession,
    node: DrmNode,
    mgr: Mgr,
    pub renderer: GlesRenderer,
    surfaces: HashMap<crtc::Handle, Surf>,
    pub cursors: Cursors,
    nvidia: bool,
    dpms_off: bool,
    /// night light: warm gamma ramp on every crtc (hardware LUT, no per-frame shader pass)
    pub night: bool,
}

impl Udev {
    /// DPMS: off clears every crtc (planes disabled, no renders until on); on renders a full frame.
    pub fn set_active(&mut self, on: bool) {
        self.dpms_off = !on;
        for s in self.surfaces.values_mut() {
            if !on {
                if let Err(e) = s.drm_output.with_compositor(|c| c.clear()) {
                    tracing::warn!("dpms off {}: {e}", s.output.name());
                }
            }
            s.pending = false;
        }
    }

    /// Night light on/off: rewrite each crtc's gamma ramp (~4000 K: green x0.84, blue x0.66, as the old shader).
    pub fn set_night(&mut self, on: bool) {
        self.night = on;
        let crtcs: Vec<crtc::Handle> = self.surfaces.keys().copied().collect();
        for c in crtcs {
            self.apply_gamma(c);
        }
    }

    fn apply_gamma(&self, c: crtc::Handle) {
        let dev = self.mgr.device();
        let Ok(info) = dev.get_crtc(c) else { return };
        let n = info.gamma_length() as usize;
        if n < 2 {
            return;
        }
        let (g, b) = if self.night { (0.84, 0.66) } else { (1.0, 1.0) };
        let ramp = |k: f64| -> Vec<u16> { (0..n).map(|i| (i as f64 / (n - 1) as f64 * k * 65535.0).round() as u16).collect() };
        if let Err(e) = dev.set_gamma(c, &ramp(1.0), &ramp(g), &ramp(b)) {
            tracing::warn!("gamma {c:?}: {e}");
        }
    }

    fn crtc_of(&self, output: &str) -> Option<crtc::Handle> {
        self.surfaces.iter().find(|(_, s)| s.output.name() == output).map(|(c, _)| *c)
    }

    /// wlr-output-management: switch an output to one of its connector's modes (size and refresh).
    pub fn set_mode(&mut self, output: &str, mode: WlMode) -> bool {
        let Some(c) = self.crtc_of(output) else { return false };
        let Some(s) = self.surfaces.get_mut(&c) else { return false };
        let Some(m) = s.modes.iter().find(|m| WlMode::from(**m) == mode).copied() else { return false };
        match s.drm_output.use_mode::<_, OutElem>(m, &mut self.renderer, &DrmOutputRenderElements::default()) {
            Ok(()) => {
                s.output.change_current_state(Some(mode), None, None, None);
                true
            }
            Err(e) => {
                tracing::warn!("mode {output}: {e:?}");
                false
            }
        }
    }

    /// wlr-gamma-control: the output's gamma ramp length (None: no such output / no LUT).
    pub fn gamma_size(&self, output: &str) -> Option<u32> {
        let c = self.crtc_of(output)?;
        let n = self.mgr.device().get_crtc(c).ok()?.gamma_length();
        (n >= 2).then_some(n)
    }

    /// A client's ramps (red, green, blue, each gamma_size long) replace the night light's on this output.
    pub fn set_gamma(&self, output: &str, r: &[u16], g: &[u16], b: &[u16]) -> bool {
        let Some(c) = self.crtc_of(output) else { return false };
        self.mgr.device().set_gamma(c, r, g, b).is_ok()
    }

    /// The client is gone: back to Mist's own ramp (night light or linear).
    pub fn reset_gamma(&self, output: &str) {
        if let Some(c) = self.crtc_of(output) {
            self.apply_gamma(c);
        }
    }

    /// A frame is queued on some output (its vblank will come).
    pub fn any_pending(&self) -> bool {
        self.surfaces.values().any(|s| s.pending)
    }

    pub fn import_dmabuf(&mut self, dmabuf: &Dmabuf) -> bool {
        self.renderer.import_dmabuf(dmabuf, None).is_ok()
    }
}

pub fn init(event_loop: &mut EventLoop<CalloopData>, data: &mut CalloopData) -> Result<(), Box<dyn std::error::Error>> {
    let (session, notifier) = LibSeatSession::new()?;
    let seat = session.seat();

    let path = pick_gpu(&seat)?;
    tracing::info!("gpu {}", path.display());
    if heads(&path).0 == 0 {
        tracing::warn!("{} has no display connectors (a render-only GPU?): MIST_COMP_DRM_DEVICE should name the display card, see mist-comp --probe", path.display());
    }
    // hybrid laptops: the HDMI port often hangs off the other GPU, which mist-comp does not drive (yet)
    for other in all_gpus(&seat).unwrap_or_default().into_iter().filter(|g| *g != path) {
        let outs = connected(&other);
        if !outs.is_empty() {
            tracing::warn!("{} has connected outputs {:?} that mist-comp cannot drive from {}; MIST_COMP_DRM_DEVICE={} drives those instead", other.display(), outs, path.display(), other.display());
        }
    }
    let fd = open_as_master(&mut session.clone(), &path)?;
    let fd = DrmDeviceFd::new(DeviceFd::from(fd));
    let node = DrmNode::from_file(fd.clone())?;
    let (drm, drm_notifier) = DrmDevice::new(fd.clone(), true)?;
    // explicit sync (NVIDIA 555+, Mesa): clients hand acquire / release points instead of implicit fences
    if !data.config.no_explicit_sync && smithay::wayland::drm_syncobj::supports_syncobj_eventfd(&fd) {
        tracing::info!("explicit sync: linux-drm-syncobj-v1");
        data.syncobj = Some(smithay::wayland::drm_syncobj::DrmSyncobjState::new::<MistComp>(&data.display_handle, fd.clone()));
    }
    let gbm = GbmDevice::new(fd)?;

    let egl = unsafe { EGLDisplay::new(gbm.clone())? };
    // Smithay leaves the priority out where EGL has no context priorities; a driver that has them may still refuse
    let ctx = EGLContext::new_with_priority(&egl, ContextPriority::High).or_else(|e| {
        tracing::warn!("no high priority EGL context ({e}), using the default priority");
        EGLContext::new(&egl)
    })?;
    let mut renderer = unsafe { GlesRenderer::new(ctx)? };
    let mut render_node = EGLDevice::device_for_display(&egl).ok().and_then(|d| d.try_get_render_node().ok().flatten());
    // a display-only card (sun4i-drm, rockchip...): Mesa's KMSRO renders on the SoC's GPU behind this same gbm
    // device. The apps must be told that GPU's node, also when EGL does not name it
    if !node.has_render() {
        let gl = gl_string(&mut renderer, smithay::backend::renderer::gles::ffi::RENDERER);
        if software(&gl) {
            tracing::warn!("{} only displays and Mesa found no GPU to render for it: software rendering ({gl})", path.display());
        } else {
            render_node = render_node.or_else(only_render_node);
            tracing::info!("{} only displays, {gl} renders ({})", path.display(), render_node.and_then(|n| n.dev_path()).map_or("render node unknown".into(), |p| p.display().to_string()));
        }
    }
    let render_node = render_node.unwrap_or(node);

    let nvidia = drm.get_driver().map(|d| d.name().to_string_lossy().to_lowercase().contains("nvidia")).unwrap_or(false);
    if nvidia {
        // what bug reports need: the driver and the EGL Wayland platform the apps use (explicit sync lives there)
        let ver = std::fs::read_to_string("/sys/module/nvidia/version").unwrap_or_default();
        let eglw = ["/usr/lib", "/usr/lib64", "/usr/lib/x86_64-linux-gnu"]
            .iter()
            .filter_map(|d| std::fs::read_dir(d).ok())
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .find(|n| n.starts_with("libnvidia-egl-wayland.so.") && n.matches('.').count() >= 4)
            .unwrap_or_else(|| "?".into());
        tracing::info!("nvidia {} ({eglw}); direct scan-out {}", ver.trim(), format!("{:?}", data.config.direct_scanout).to_lowercase());
    }
    let render_formats = renderer.egl_context().dmabuf_render_formats().clone();
    let mgr = DrmOutputManager::new(
        drm,
        GbmAllocator::new(gbm.clone(), GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT),
        GbmFramebufferExporter::new(gbm.clone(), Some(render_node)),
        Some(gbm),
        [Fourcc::Argb8888, Fourcc::Xrgb8888, Fourcc::Abgr8888],
        render_formats,
    );

    let dh = data.display_handle.clone();
    let state = data;

    // shm formats + linux-dmabuf v4 from the real GPU
    let udev = Udev { session: session.clone(), node, mgr, renderer, surfaces: HashMap::new(), cursors: Cursors::load(), nvidia, dpms_off: false, night: false };
    state.shm_state.update_formats(udev.renderer.shm_formats());
    let formats = udev.renderer.dmabuf_formats();
    let feedback = DmabufFeedbackBuilder::new(render_node.dev_id(), formats).build()?;
    let mut dmabuf_state = DmabufState::new();
    let global = dmabuf_state.create_global_with_default_feedback::<MistComp>(&dh, &feedback);
    state.dmabuf = Some((dmabuf_state, global));

    // vblank: the queued frame is on screen
    event_loop.handle().insert_source(drm_notifier, move |event, meta, data| match event {
        DrmEvent::VBlank(crtc) => vblank(data, crtc, meta.take()),
        DrmEvent::Error(e) => tracing::error!("drm: {e:?}"),
    })?;

    // input
    let mut libinput = Libinput::new_with_udev::<LibinputSessionInterface<LibSeatSession>>(session.clone().into());
    libinput.udev_assign_seat(&seat).map_err(|_| "libinput seat")?;
    event_loop.handle().insert_source(LibinputInputBackend::new(libinput.clone()), |event, _, data| {
        if let smithay::backend::input::InputEvent::DeviceAdded { device } = &event {
            let mut d = device.clone();
            {
                use smithay::reexports::input::DeviceCapability as Cap;
                tracing::info!(
                    "input device: {} (keyboard {}, pointer {}, touch {})",
                    d.name(),
                    d.has_capability(Cap::Keyboard),
                    d.has_capability(Cap::Pointer),
                    d.has_capability(Cap::Touch)
                );
            }
            if let Some(flat) = data.config.pointer_flat {
                if d.config_accel_is_available() {
                    let p = if flat { smithay::reexports::input::AccelProfile::Flat } else { smithay::reexports::input::AccelProfile::Adaptive };
                    let _ = d.config_accel_set_profile(p);
                }
            }
            // touchpads: tap to click, like every desktop
            if d.config_tap_finger_count() > 0 {
                let _ = d.config_tap_set_enabled(true);
            }
            if d.has_capability(smithay::reexports::input::DeviceCapability::Keyboard) {
                // its LEDs as the others' are now (Num Lock is on from the start)
                if let Some(k) = data.seat.get_keyboard() {
                    d.led_update(k.led_state().into());
                }
                data.kbd_leds.push(d);
            }
        }
        if let smithay::backend::input::InputEvent::DeviceRemoved { device } = &event {
            data.kbd_leds.retain(|k| k != device);
        }
        data.process_input_event(event);
    })?;

    // VT switch away / back
    event_loop.handle().insert_source(notifier, move |event, _, data| match event {
        SessionEvent::PauseSession => {
            libinput.suspend();
            if let Some(u) = data.udev.as_mut() {
                u.mgr.pause();
            }
        }
        SessionEvent::ActivateSession => {
            let _ = libinput.resume();
            if let Some(u) = data.udev.as_mut() {
                let _ = u.mgr.activate(false);
                for s in u.surfaces.values_mut() {
                    s.pending = false;
                }
                // the compositor on the other VT may have left its own gamma ramp
                if u.night {
                    u.set_night(true);
                }
            }
            data.force_full = true;
            data.dirty = true;
        }
    })?;

    // monitors hot-plug
    let udev_backend = UdevBackend::new(&seat)?;
    event_loop.handle().insert_source(udev_backend, move |event, _, data| {
        if let UdevEvent::Changed { device_id } = event {
            if data.udev.as_ref().is_some_and(|u| u.node.dev_id() == device_id) {
                let dh = data.display_handle.clone();
                scan(data, &dh);
            }
        }
    })?;

    let mut vt_session = session;
    state.vt_switch = Some(Box::new(move |vt| {
        if let Err(e) = vt_session.change_vt(vt) {
            tracing::warn!("vt {vt}: {e}");
        }
    }));
    state.udev = Some(udev);
    scan(state, &dh);
    state.dirty = true;
    Ok(())
}

/// The GPU, as DRM master. logind makes the fd master when it hands it over (TakeDevice) to the active
/// session, but not while another compositor still holds the GPU (the greeter's, until it has exited), and
/// nobody makes it master later: every page flip would be refused. The fd cannot take master itself (the
/// kernel lets only its opener, logind, do that), so while the GPU is busy it is handed back and taken
/// again, up to 5 s. An inactive session (another VT in front) gets master when it is switched to.
fn open_as_master(session: &mut LibSeatSession, path: &std::path::Path) -> Result<std::os::fd::OwnedFd, Box<dyn std::error::Error>> {
    let flags = OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK;
    let start = std::time::Instant::now();
    loop {
        let fd = session.open(path, flags)?;
        if is_master(&fd) {
            if start.elapsed() > Duration::from_millis(50) {
                tracing::info!("drm master after {} ms (another compositor held the GPU)", start.elapsed().as_millis());
            }
            return Ok(fd);
        }
        if !session.is_active() {
            tracing::info!("session not active yet: drm master comes when it is switched to");
            return Ok(fd);
        }
        if start.elapsed() > Duration::from_secs(5) {
            tracing::warn!("no drm master after 5 s: another compositor holds the GPU, frames will be refused");
            return Ok(fd);
        }
        let _ = session.close(fd);
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// The card to drive: $MIST_COMP_DRM_DEVICE, else the primary GPU. One without connectors cannot show anything
/// (an SoC's render-only GPU: lima, panfrost, etnaviv also have a cardN), then a card that has them.
fn pick_gpu(seat: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if let Ok(p) = std::env::var("MIST_COMP_DRM_DEVICE") {
        return Ok(p.into());
    }
    let first = primary_gpu(seat)?.ok_or("no GPU")?;
    let pick = display_card(&first, &all_gpus(seat).unwrap_or_default(), heads);
    if pick != first {
        tracing::info!("{} has no display connectors, using {}", first.display(), pick.display());
    }
    Ok(pick)
}

/// `first` when it has connectors (or nothing has), else the first card with a screen on, else with connectors.
fn display_card(first: &Path, all: &[PathBuf], heads: impl Fn(&Path) -> (usize, usize)) -> PathBuf {
    if heads(first).0 > 0 {
        return first.into();
    }
    let with = |f: fn((usize, usize)) -> bool| all.iter().find(|p| f(heads(p)));
    with(|h| h.1 > 0).or_else(|| with(|h| h.0 > 0)).cloned().unwrap_or_else(|| first.into())
}

/// (connectors, connected ones) of a card, from sysfs: opening a card nobody holds would make this its master.
fn heads(card: &Path) -> (usize, usize) {
    let card = card.canonicalize().unwrap_or_else(|_| card.into());
    let Some(name) = card.file_name().map(|n| format!("{}-", n.to_string_lossy())) else { return (0, 0) };
    let on: Vec<bool> = std::fs::read_dir("/sys/class/drm")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.starts_with(&name) && !n.contains("-Writeback-")
        })
        .map(|e| std::fs::read_to_string(e.path().join("status")).is_ok_and(|s| s.trim() == "connected"))
        .collect();
    (on.len(), on.iter().filter(|c| **c).count())
}

/// The machine's render node when it has exactly one (more: no telling which one Mesa took).
fn only_render_node() -> Option<DrmNode> {
    let mut nodes = std::fs::read_dir("/dev/dri").ok()?.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("renderD"));
    let one = nodes.next()?;
    nodes.next().is_none().then(|| DrmNode::from_path(one.path()).ok()).flatten()
}

fn software(gl_renderer: &str) -> bool {
    ["llvmpipe", "softpipe", "swrast"].iter().any(|s| gl_renderer.contains(s))
}

/// glGetString (VERSION, RENDERER); empty when there is none.
pub(crate) fn gl_string(r: &mut GlesRenderer, name: u32) -> String {
    r.with_context(|gl| unsafe {
        let p = gl.GetString(name);
        if p.is_null() { String::new() } else { std::ffi::CStr::from_ptr(p as *const _).to_string_lossy().into_owned() }
    })
    .unwrap_or_default()
}

/// libdrm's drmIsMaster: ATTACHMODE needs master; with zeroed arguments a master gets EINVAL, anyone else
/// EACCES. (SET_MASTER cannot tell: it refuses a fd logind opened even when that fd is master.)
fn is_master(fd: &std::os::fd::OwnedFd) -> bool {
    use std::os::fd::AsRawFd;
    // DRM_IOWR(0xA8, struct drm_mode_mode_cmd): u32 connector_id + 68-byte drm_mode_modeinfo
    const DRM_IOCTL_MODE_ATTACHMODE: libc::c_ulong = 0xC048_64A8;
    let mut arg = [0u8; 72];
    let r = unsafe { libc::ioctl(fd.as_raw_fd(), DRM_IOCTL_MODE_ATTACHMODE, arg.as_mut_ptr()) };
    r == 0 || std::io::Error::last_os_error().raw_os_error() != Some(libc::EACCES)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    #[test]
    fn display_card_over_render_only() {
        let all: Vec<PathBuf> = ["/dev/dri/card0", "/dev/dri/card1", "/dev/dri/card2"].iter().map(PathBuf::from).collect();
        let pick = |first: usize, h: [(usize, usize); 3]| {
            let p = super::display_card(&all[first], &all, |c: &Path| h[all.iter().position(|a| a == c).unwrap()]);
            all.iter().position(|a| *a == p).unwrap()
        };
        // Pinebook with lima probed first: the display card
        assert_eq!(pick(0, [(0, 0), (2, 1), (0, 0)]), 1);
        // the one with a screen on before one without
        assert_eq!(pick(0, [(0, 0), (2, 0), (1, 1)]), 2);
        assert_eq!(pick(0, [(0, 0), (2, 0), (1, 0)]), 1);
        // a primary GPU with connectors stays, also when the screen is on another one (hybrid laptops)
        assert_eq!(pick(1, [(1, 1), (4, 0), (0, 0)]), 1);
        // nothing known: as before
        assert_eq!(pick(2, [(0, 0), (0, 0), (0, 0)]), 2);
    }

    /// A card opened directly (not through logind) while another compositor runs is not master here.
    #[test]
    fn card_opened_by_hand_is_not_master() {
        let Ok(f) = std::fs::OpenOptions::new().read(true).write(true).open("/dev/dri/card1") else { return };
        assert!(!super::is_master(&std::os::fd::OwnedFd::from(f)));
    }
}

/// Outputs were turned off or on: connectors <-> outputs again.
pub(crate) fn rescan(state: &mut MistComp) {
    let dh = state.display_handle.clone();
    scan(state, &dh);
}

/// Connected connectors <-> outputs.
fn scan(state: &mut MistComp, dh: &smithay::reexports::wayland_server::DisplayHandle) {
    let off: Vec<String> = state.off_outputs.iter().map(|o| o.name()).collect();
    let mut connected: Vec<String> = Vec::new();
    let Some(udev) = state.udev.as_mut() else { return };
    // monitoraddedv2 / monitorremovedv2 for mist-ui's island, sent once the outputs are settled
    let mut events: Vec<(&str, String)> = Vec::new();
    let drm = udev.mgr.device();
    let Ok(res) = drm.resource_handles() else { return };
    let mut wanted: Vec<(connector::Info, crtc::Handle)> = Vec::new();
    let mut used = Vec::new();
    for &conn in res.connectors() {
        let Ok(info) = drm.get_connector(conn, false) else { continue };
        if info.state() != connector::State::Connected || info.modes().is_empty() {
            continue;
        }
        connected.push(conn_name(&info));
        // turned off by the user: as if unplugged
        if off.contains(&conn_name(&info)) {
            continue;
        }
        // keep the crtc it already drives, else the first free one its encoders allow
        let existing = udev.surfaces.iter().find(|(_, s)| s.output.name() == conn_name(&info)).map(|(c, _)| *c);
        let crtc = existing.or_else(|| {
            info.encoders().iter().filter_map(|e| drm.get_encoder(*e).ok()).find_map(|enc| {
                res.filter_crtcs(enc.possible_crtcs())
                    .into_iter()
                    .find(|c| !used.contains(c) && !udev.surfaces.contains_key(c))
            })
        });
        if let Some(crtc) = crtc {
            used.push(crtc);
            wanted.push((info, crtc));
        }
    }

    // gone
    let gone: Vec<crtc::Handle> = udev.surfaces.keys().filter(|c| !used.contains(c)).copied().collect();
    for crtc in gone {
        if let Some(s) = udev.surfaces.remove(&crtc) {
            tracing::info!("output {} gone", s.output.name());
            events.push(("monitorremovedv2", format!("0,{},{}", s.output.name(), s.output.description())));
            state.space.unmap_output(&s.output);
            dh.remove_global::<MistComp>(s.global);
        }
    }

    // unplugging a turned-off monitor forgets that it was off
    state.off_outputs.retain(|o| connected.contains(&o.name()));

    // new
    let layout = crate::config::outputs(&state.config);
    for (info, crtc) in wanted {
        if udev.surfaces.contains_key(&crtc) {
            continue;
        }
        let name = conn_name(&info);
        let conf = layout.iter().find(|o| o.name == name).cloned();
        let mode_i = info.modes().iter().position(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED)).unwrap_or(0);
        let mut drm_mode = info.modes()[mode_i];
        // the configured size (and refresh), else the preferred size; the highest refresh there (165 Hz panels
        // prefer 60)
        let want = conf.as_ref().and_then(|c| c.mode);
        let size = want.map(|(w, h, _)| (w as u16, h as u16)).filter(|sz| info.modes().iter().any(|m| m.size() == *sz)).unwrap_or(drm_mode.size());
        let refresh = |m: &smithay::reexports::drm::control::Mode| WlMode::from(*m).refresh;
        let pick = info.modes().iter().filter(|m| m.size() == size).min_by_key(|m| match want.and_then(|w| w.2) {
            Some(hz) => (refresh(m) - hz).abs(),
            None => -refresh(m),
        });
        if let Some(m) = pick {
            drm_mode = *m;
        }
        let wl_mode = WlMode::from(drm_mode);
        let (pw, ph) = info.size().unwrap_or((0, 0));
        let output = Output::new(
            name.clone(),
            PhysicalProperties { size: (pw as i32, ph as i32).into(), subpixel: info.subpixel().into(), make: "Unknown".into(), model: "Unknown".into() },
        );
        let global = output.create_global::<MistComp>(dh);
        let pos = conf.as_ref().map(|c| c.pos).unwrap_or_else(|| {
            let x = state.space.outputs().filter_map(|o| state.space.output_geometry(o)).map(|g| g.loc.x + g.size.w).max().unwrap_or(0);
            (x, 0)
        });
        for m in info.modes() {
            output.add_mode(WlMode::from(*m));
        }
        output.set_preferred(WlMode::from(info.modes()[mode_i]));
        let scale = conf.as_ref().and_then(|c| c.scale).map(smithay::output::Scale::Fractional);
        let transform = conf.as_ref().and_then(|c| c.transform).unwrap_or(Transform::Normal);
        output.change_current_state(Some(wl_mode), Some(transform), scale, Some(pos.into()));
        state.space.map_output(&output, pos);

        let drm = udev.mgr.device();
        let mut planes = drm.planes(&crtc).ok();
        if udev.nvidia {
            if let Some(p) = planes.as_mut() {
                p.overlay.clear();
            }
        }
        let drm_output = match udev.mgr.initialize_output::<_, OutElem>(
            crtc,
            drm_mode,
            &[info.handle()],
            &output,
            planes,
            &mut udev.renderer,
            &DrmOutputRenderElements::default(),
        ) {
            Ok(o) => o,
            Err(e) => {
                tracing::warn!("output {name}: {e}");
                state.space.unmap_output(&output);
                dh.remove_global::<MistComp>(global);
                continue;
            }
        };
        tracing::info!("output {name} {}x{}@{} at {pos:?}", wl_mode.size.w, wl_mode.size.h, wl_mode.refresh);
        events.push(("monitoraddedv2", format!("0,{name},{}", output.description())));
        udev.surfaces.insert(crtc, Surf { output, drm_output, global, pending: false, redraw: false, idle_tick: false, queued: 0, watchdog: false, flip_errors: 0, vrr: Some(false), modes: info.modes().to_vec() });
        if udev.night {
            udev.apply_gamma(crtc);
        }
    }
    for o in state.space.outputs() {
        layer_map_for_output(o).arrange();
    }
    state.fix_ws();
    state.dirty = true;
    let changed = !events.is_empty();
    for (e, d) in events {
        state.hypr_event(e, &d);
    }
    if changed {
        state.outman_changed();
    }
}

fn conn_name(info: &connector::Info) -> String {
    format!("{}-{}", info.interface().as_str(), info.interface_id())
}

/// The queued frame is on screen: its presentation feedback, then the next frame if one waits.
fn vblank(state: &mut MistComp, crtc: crtc::Handle, meta: Option<smithay::backend::drm::DrmEventMetadata>) {
    use smithay::{backend::drm::DrmEventTime, reexports::wayland_protocols::wp::presentation_time::server::wp_presentation_feedback::Kind as Fk};
    let Some(udev) = state.udev.as_mut() else { return };
    let Some(s) = udev.surfaces.get_mut(&crtc) else { return };
    let fb = match s.drm_output.frame_submitted() {
        Ok(fb) => fb.flatten(),
        Err(e) => {
            tracing::warn!("frame_submitted: {e:?}");
            None
        }
    };
    s.pending = false;
    if let Some(mut fb) = fb {
        let refresh = s.output.current_mode().map(|m| m.refresh).filter(|r| *r > 0);
        let refresh = match refresh {
            Some(mhz) if s.vrr == Some(true) => smithay::wayland::presentation::Refresh::variable(Duration::from_nanos(1_000_000_000_000 / mhz as u64)),
            Some(mhz) => smithay::wayland::presentation::Refresh::fixed(Duration::from_nanos(1_000_000_000_000 / mhz as u64)),
            None => smithay::wayland::presentation::Refresh::Unknown,
        };
        let (time, flags, seq) = match meta {
            Some(m) => match m.time {
                DrmEventTime::Monotonic(t) => (t, Fk::Vsync | Fk::HwClock | Fk::HwCompletion, m.sequence as u64),
                DrmEventTime::Realtime(_) => (monotonic_now(), Fk::Vsync, m.sequence as u64),
            },
            None => (monotonic_now(), Fk::Vsync, 0),
        };
        fb.presented::<_, smithay::utils::Monotonic>(time, refresh, seq, flags);
    }
    state.fifo_signal();
    if let Some(s) = state.udev.as_ref().and_then(|u| u.surfaces.get(&crtc)) {
        let period = s.output.current_mode().map(|m| m.refresh).filter(|r| *r > 0).map(|mhz| Duration::from_nanos(1_000_000_000_000 / mhz as u64));
        crate::prof::vblank(&s.output.name(), period, s.redraw);
    }
    let again = state.udev.as_mut().and_then(|u| u.surfaces.get_mut(&crtc)).is_some_and(|s| std::mem::take(&mut s.redraw));
    if state.redraw_after_vblank {
        render_all(state);
    } else if again {
        render_one(state, crtc);
    }
}

/// CLOCK_MONOTONIC now (the clock wp_presentation was bound with).
fn monotonic_now() -> Duration {
    smithay::utils::Clock::<smithay::utils::Monotonic>::new().now().into()
}

/// One refresh of the output (16.7 ms when the mode does not say).
fn frame_period(o: &Output) -> Duration {
    o.current_mode().map(|m| m.refresh).filter(|r| *r > 0).map(|mhz| Duration::from_nanos(1_000_000_000_000 / mhz as u64)).unwrap_or(Duration::from_micros(16_667))
}

/// The pointer's elements on an output (`og`: its geometry), empty when the pointer is elsewhere or hidden.
/// Shared by the screen and screen casting (overlay_cursor).
pub fn pointer_elements(
    renderer: &mut GlesRenderer,
    cursors: &mut Cursors,
    cursor_status: &mut CursorImageStatus,
    ptr: smithay::utils::Point<f64, smithay::utils::Logical>,
    og: smithay::utils::Rectangle<i32, smithay::utils::Logical>,
    scale: Scale<f64>,
) -> Vec<OutElem> {
    let mut elements: Vec<OutElem> = Vec::new();
    if !og.to_f64().contains(ptr) {
        return elements;
    }
    let at = ptr - og.loc.to_f64();
    if let CursorImageStatus::Surface(ref surf) = *cursor_status {
        if !surf.alive() {
            *cursor_status = CursorImageStatus::default_named();
        }
    }
    match cursor_status {
        CursorImageStatus::Hidden => {}
        CursorImageStatus::Named(icon) => {
            if let Some((buf, hot)) = cursors.get_icon(*icon) {
                let loc = (at - hot.to_f64()).to_physical(scale);
                if let Ok(e) = MemoryRenderBufferRenderElement::from_buffer(renderer, loc, &buf, None, None, None, Kind::Cursor) {
                    elements.push(OutElem::Pointer(e));
                }
            }
        }
        CursorImageStatus::Surface(surf) => {
            let hot = with_states(surf, |st| {
                st.data_map.get::<std::sync::Mutex<CursorImageAttributes>>().map(|a| a.lock().unwrap().hotspot).unwrap_or_default()
            });
            let loc = (at - hot.to_f64()).to_physical(scale).to_i32_round();
            elements.extend(render_elements_from_surface_tree(renderer, surf, loc, scale, 1.0, Kind::Cursor).into_iter().map(OutElem::CursorSurface));
        }
    }
    elements
}

/// Render every output that changed and is not waiting for a vblank.
pub fn render_all(state: &mut MistComp) {
    state.redraw_after_vblank = false;
    let Some(udev) = state.udev.as_mut() else { return };
    if !udev.session.is_active() || udev.dpms_off {
        return;
    }
    let crtcs: Vec<crtc::Handle> = udev.surfaces.keys().copied().collect();
    for crtc in crtcs {
        render_one(state, crtc);
    }
    state.force_full = false;
}

/// Only the outputs where a client committed (handlers/compositor.rs: a window's or a layer's monitors):
/// a browser streaming on one monitor no longer rebuilds and diffs the other one's frame.
pub fn render_outputs(state: &mut MistComp, names: &std::collections::HashSet<String>) {
    let Some(udev) = state.udev.as_mut() else { return };
    if !udev.session.is_active() || udev.dpms_off {
        return;
    }
    let crtcs: Vec<crtc::Handle> = udev.surfaces.iter().filter(|(_, s)| names.contains(&s.output.name())).map(|(c, _)| *c).collect();
    for crtc in crtcs {
        render_one(state, crtc);
    }
}

fn render_one(state: &mut MistComp, crtc: crtc::Handle) {
    // Hyprland misc.vrr = 3: adaptive sync only while a fullscreen window (game / video) is on the output
    let out = state.udev.as_ref().and_then(|u| u.surfaces.get(&crtc)).map(|s| s.output.clone());
    let vrr_want = state.config.vrr && out.as_ref().is_some_and(|o| state.fullscreen_on(o));
    // a fullscreen game: its buffer may replace the composited frame on the primary plane
    let flags = match state.config.direct_scanout {
        crate::config::Scanout::On => FrameFlags::DEFAULT,
        crate::config::Scanout::Game if out.as_ref().is_some_and(|o| state.game_fullscreen_on(o)) => FrameFlags::ALLOW_CURSOR_PLANE_SCANOUT | FrameFlags::ALLOW_PRIMARY_PLANE_SCANOUT,
        _ => FrameFlags::ALLOW_CURSOR_PLANE_SCANOUT,
    };
    let dnd = state.dnd_at();
    let MistComp { udev, space, seat, cursor_status, start_time, force_full, redraw_after_vblank, locked, lock, frames, anim, out_seq, out_passes, loop_handle, .. } = state;
    let Some(udev) = udev.as_mut() else { return };
    let Some(s) = udev.surfaces.get_mut(&crtc) else { return };
    if s.pending {
        s.redraw = true;
        let _ = redraw_after_vblank;
        return;
    }
    let output = s.output.clone();
    let Some(og) = space.output_geometry(&output) else { return };
    let scale = Scale::from(output.current_scale().fractional_scale());

    // pointer on top
    let t0 = std::time::Instant::now();
    let ptr = seat.get_pointer().unwrap().current_location();
    let mut elements = pointer_elements(&mut udev.renderer, &mut udev.cursors, cursor_status, ptr, og, scale);
    let scene = crate::scene::elements(&mut udev.renderer, space, lock.surfaces.get(&output.name()), *locked, &output, anim, dnd.as_ref());
    let zoom_at = crate::scene::pointer_on(space, &output, ptr);
    elements.extend(crate::scene::view(scene, anim.zoom, zoom_at).into_iter().map(OutElem::Scene));

    if s.vrr.is_some_and(|v| v != vrr_want) {
        s.vrr = match s.drm_output.with_compositor(|c| c.use_vrr(vrr_want)) {
            Ok(()) => {
                tracing::info!("vrr {}: {vrr_want}", output.name());
                Some(vrr_want)
            }
            Err(e) => {
                tracing::warn!("vrr {}: {e:?}, off for good", output.name());
                None
            }
        };
    }
    if *force_full {
        s.drm_output.reset_buffers();
    }
    *out_passes.entry(output.name()).or_insert(0) += 1;
    let t1 = std::time::Instant::now();
    crate::prof::add(0, t1 - t0);
    let rendered = match s.drm_output.render_frame(&mut udev.renderer, &elements, [0.0, 0.0, 0.0, 1.0], flags) {
        Ok(r) => !r.is_empty,
        Err(e) => {
            tracing::warn!("render {}: {e:?}", output.name());
            false
        }
    };
    // smithay 0.7 frees the GL textures / EGLImages of destroyed client buffers (and our dropped
    // textures) only here: without it every closed panel, resized window and dmabuf stayed in memory
    let _ = smithay::backend::renderer::Renderer::cleanup_texture_cache(&mut udev.renderer);
    let t2 = std::time::Instant::now();
    crate::prof::add(1, t2 - t1);
    let mut queued = false;
    if rendered {
        *out_seq.entry(output.name()).or_insert(0) += 1;
        let fb = crate::scene::take_feedback(space, lock.surfaces.get(&output.name()), &output);
        match s.drm_output.queue_frame(Some(fb)) {
            Ok(()) => {
                s.pending = true;
                s.queued += 1;
                *frames += 1;
                queued = true;
            }
            Err(e) => {
                // the frame never reached the screen, but the damage tracking counts it as shown: the next
                // frames would only redraw what changed since, over a screen that does not show it (stale,
                // garbled windows). Draw everything again on the next refresh.
                s.flip_errors += 1;
                if s.flip_errors <= 5 || s.flip_errors % 1000 == 0 {
                    tracing::warn!("queue {} (#{}): {e:?}; full redraw", output.name(), s.flip_errors);
                }
                s.drm_output.reset_buffers();
                let _ = loop_handle.insert_source(Timer::from_duration(frame_period(&output)), |_, _, st: &mut MistComp| {
                    st.dirty = true;
                    TimeoutAction::Drop
                });
            }
        }
    }

    let t3 = std::time::Instant::now();
    crate::prof::add(2, t3 - t2);
    if queued {
        // frame callbacks for what is on this output: clients draw the next frame while this one scans out
        crate::scene::send_frames(space, lock.surfaces.get(&output.name()), &output, start_time.elapsed());
        crate::prof::add(3, t3.elapsed());
        crate::prof::frame(&output.name(), t3 - t0);
        if let Some((icon, _)) = dnd.as_ref() {
            smithay::desktop::utils::send_frames_surface_tree(icon, &output, start_time.elapsed(), Some(Duration::ZERO), |_, _| Some(output.clone()));
        }
        // a vblank that never comes freezes the output: say so in the log
        if !s.watchdog {
            s.watchdog = true;
            let q = s.queued;
            let _ = loop_handle.insert_source(Timer::from_duration(Duration::from_secs(2)), move |_, _, st: &mut MistComp| {
                if let Some(s) = st.udev.as_mut().and_then(|u| u.surfaces.get_mut(&crtc)) {
                    s.watchdog = false;
                    if s.pending && s.queued == q {
                        tracing::warn!("{}: no vblank 2 s after a frame was queued (output stuck)", s.output.name());
                    }
                }
                TimeoutAction::Drop
            });
        }
    } else if !s.idle_tick {
        // nothing new on screen: the callbacks go out at the next (estimated) vblank
        s.idle_tick = true;
        let _ = loop_handle.insert_source(Timer::from_duration(frame_period(&output)), move |_, _, st: &mut MistComp| {
            let Some(o) = st.udev.as_mut().and_then(|u| u.surfaces.get_mut(&crtc)).map(|s| {
                s.idle_tick = false;
                s.output.clone()
            }) else {
                return TimeoutAction::Drop;
            };
            let lock = st.lock.surfaces.get(&o.name());
            crate::scene::take_feedback(&st.space, lock, &o).discarded();
            crate::scene::send_frames(&st.space, lock, &o, st.start_time.elapsed());
            let _ = st.display_handle.flush_clients();
            TimeoutAction::Drop
        });
    }
}


/// `mist-comp --probe`: what the DRM backend would light up (read-only, no master, no modeset).
struct Card(std::fs::File);
impl std::os::fd::AsFd for Card {
    fn as_fd(&self) -> std::os::fd::BorrowedFd<'_> {
        self.0.as_fd()
    }
}
impl smithay::reexports::drm::Device for Card {}
impl smithay::reexports::drm::control::Device for Card {}

// connectors with a screen on them, read without DRM master (empty when the card cannot be opened)
fn connected(path: &std::path::Path) -> Vec<String> {
    use smithay::reexports::drm::control::Device as _;
    let Ok(f) = std::fs::OpenOptions::new().read(true).write(true).open(path) else { return Vec::new() };
    let card = Card(f);
    let Ok(res) = card.resource_handles() else { return Vec::new() };
    res.connectors()
        .iter()
        .filter_map(|&c| card.get_connector(c, false).ok())
        .filter(|i| i.state() == connector::State::Connected)
        .map(|i| conn_name(&i))
        .collect()
}

pub fn probe() -> Result<(), Box<dyn std::error::Error>> {
    use smithay::reexports::drm::control::Device as _;
    let path = pick_gpu("seat0")?;
    // every GPU, so a hybrid laptop shows which one its external screen is on
    for g in all_gpus("seat0").unwrap_or_default().into_iter().filter(|g| *g != path) {
        if heads(&g).0 == 0 {
            println!("other gpu {} render only (no connectors)", g.display());
        } else {
            println!("other gpu {} connected {:?}", g.display(), connected(&g));
        }
    }
    let card = Card(std::fs::OpenOptions::new().read(true).write(true).open(&path)?);
    let drv = smithay::reexports::drm::Device::get_driver(&card)?;
    println!("{} driver={}", path.display(), drv.name().to_string_lossy());
    match DrmNode::from_path(&path).ok().filter(|n| n.has_render()) {
        Some(n) => println!("render node {}", n.dev_path_with_type(NodeType::Render).unwrap_or_default().display()),
        None => println!("no render node of its own (display only): needs Mesa KMSRO, the only GPU to render on: {}", only_render_node().and_then(|n| n.dev_path()).map_or("none or several".into(), |p| p.display().to_string())),
    }
    let res = card.resource_handles().map_err(|e| format!("{} cannot drive a display ({e}): set MIST_COMP_DRM_DEVICE to a card with connectors", path.display()))?;
    let layout = crate::config::outputs(&crate::config::load());
    for &c in res.connectors() {
        let info = card.get_connector(c, false)?;
        if info.state() != connector::State::Connected || info.modes().is_empty() {
            continue;
        }
        let pref = info.modes().iter().position(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED)).unwrap_or(0);
        let p = info.modes()[pref];
        let best = info.modes().iter().filter(|m| m.size() == p.size()).max_by_key(|m| m.vrefresh()).unwrap();
        let crtcs: Vec<_> = info
            .encoders()
            .iter()
            .filter_map(|e| card.get_encoder(*e).ok())
            .flat_map(|e| res.filter_crtcs(e.possible_crtcs()))
            .collect();
        println!(
            "{} preferred {}x{}@{} -> {}x{}@{} crtcs {} pos {:?}",
            conn_name(&info),
            p.size().0, p.size().1, p.vrefresh(),
            best.size().0, best.size().1, best.vrefresh(),
            crtcs.len(),
            layout.iter().find(|o| o.name == conn_name(&info))
        );
    }
    Ok(())
}
