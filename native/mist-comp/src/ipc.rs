//! Line IPC on $XDG_RUNTIME_DIR/mist-comp/<wayland socket>.sock (one command per connection).
//! `layers` | `windows` | `shot <out.ppm>` (written after the next frame) | `quit`
use std::{
    io::{BufRead, BufReader, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::PathBuf,
};

use smithay::{
    desktop::{layer_map_for_output, WindowSurfaceType},
    reexports::calloop::{generic::Generic, EventLoop, Interest, Mode, PostAction},
};

use smithay::backend::input::{ButtonState, KeyState};

use crate::{CalloopData, MistComp};

pub fn path(socket: &str) -> PathBuf {
    let dir = PathBuf::from(std::env::var("XDG_RUNTIME_DIR").unwrap_or("/tmp".into())).join("mist-comp");
    let _ = std::fs::create_dir_all(&dir);
    dir.join(format!("{socket}.sock"))
}

pub fn serve(event_loop: &mut EventLoop<CalloopData>, socket: &str) {
    let p = path(socket);
    let _ = std::fs::remove_file(&p);
    let listener = UnixListener::bind(&p).expect("ipc socket");
    listener.set_nonblocking(true).unwrap();
    event_loop
        .handle()
        .insert_source(Generic::new(listener, Interest::READ, Mode::Level), |_, l, data| {
            while let Ok((stream, _)) = l.accept() {
                handle(data, stream);
            }
            Ok(PostAction::Continue)
        })
        .unwrap();
}

fn handle(state: &mut MistComp, mut stream: UnixStream) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_millis(200)));
    let mut line = String::new();
    let _ = BufReader::new(&stream).read_line(&mut line);
    let mut it = line.split_whitespace();
    let reply = match it.next().unwrap_or("") {
        "layers" => {
            let mut s = String::new();
            for o in state.space.outputs() {
                let map = layer_map_for_output(o);
                for l in map.layers() {
                    let g = map.layer_geometry(l).unwrap_or_default();
                    s += &format!("{} {} {:?} {},{} {}x{}\n", o.name(), l.namespace(), l.layer(), g.loc.x, g.loc.y, g.size.w, g.size.h);
                }
            }
            s
        }
        "windows" => {
            let title = |w: &smithay::desktop::Window| {
                w.toplevel()
                    .and_then(|t| {
                        smithay::wayland::compositor::with_states(t.wl_surface(), |s| {
                            s.data_map
                                .get::<smithay::wayland::shell::xdg::XdgToplevelSurfaceData>()
                                .and_then(|d| d.lock().unwrap().app_id.clone())
                        })
                    })
                    .unwrap_or_default()
            };
            let mut s: String = state
                .space
                .elements()
                .map(|w| {
                    let g = state.space.element_geometry(w).unwrap_or_default();
                    let bar = if state.bar_h(w) > 0 { " bar" } else { "" };
                    let bar = if crate::wm::data(w).pinned.get() { format!("{bar} pinned") } else { bar.to_string() };
                    format!("{} ws{} {},{} {}x{}{bar}\n", title(w), crate::wm::data(w).ws.get(), g.loc.x, g.loc.y, g.size.w, g.size.h)
                })
                .collect();
            for (w, loc) in &state.stash {
                s += &format!("{} ws{} hidden {},{}\n", title(w), crate::wm::data(w).ws.get(), loc.x, loc.y);
            }
            s
        }
        "action" => {
            let rest = line.trim().splitn(2, char::is_whitespace).nth(1).unwrap_or("");
            match crate::config::parse_action(rest.trim()) {
                Some(a) => {
                    state.do_action(a);
                    "ok\n".into()
                }
                None => format!("bad action {rest:?}\n"),
            }
        }
        // `output` lists "NAME on|off"; `output NAME off|on` turns a monitor off or on
        "output" => match (it.next(), it.next()) {
            (None, _) => state.space.outputs().map(|o| format!("{} on\n", o.name())).chain(state.off_outputs.iter().map(|o| format!("{} off\n", o.name()))).collect(),
            (Some(name), Some(v @ ("on" | "off"))) => match state.set_output_enabled(name, v == "on") {
                Ok(()) => "ok\n".into(),
                Err(e) => format!("error {e}\n"),
            },
            _ => "usage: output [NAME on|off]\n".into(),
        },
        // synthetic input (tests): evdev key codes, BTN_LEFT/RIGHT
        // `scroll N`: N wheel notches (> 0 down), binds first
        "scroll" => {
            let n: f64 = it.next().and_then(|n| n.parse().ok()).unwrap_or(0.0);
            if !state.wheel_bind(n * 120.0) {
                let t = state.start_time.elapsed().as_millis() as u32;
                let frame = smithay::input::pointer::AxisFrame::new(t)
                    .source(smithay::backend::input::AxisSource::Wheel)
                    .value(smithay::backend::input::Axis::Vertical, n * 15.0)
                    .v120(smithay::backend::input::Axis::Vertical, (n * 120.0) as i32);
                let p = state.seat.get_pointer().unwrap();
                p.axis(state, frame);
                p.frame(state);
            }
            "ok".into()
        }
        // the workspace swipe as libinput drives it (tests): `swipe begin`, `swipe <dx> [dy]`, `swipe end|cancel`
        "swipe" => {
            match it.next() {
                Some("begin") => state.swipe = Some(crate::state::Swipe::default()),
                Some("end") => state.swipe_end(false),
                Some("cancel") => state.swipe_end(true),
                Some(n) => {
                    if let (Some(s), Ok(d)) = (state.swipe.as_mut(), n.parse::<f64>()) {
                        s.last = d;
                        s.dx += d;
                        s.last_y = it.next().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                        s.dy += s.last_y;
                        state.swipe_update();
                    }
                }
                None => {}
            }
            "ok\n".into()
        }
        // the 4-finger snap swipe (snapswipe.rs): `swipe4 begin`, `swipe4 DX DY`, `swipe4 end`
        "swipe4" => {
            match it.next() {
                Some("begin") => crate::snapswipe::begin(),
                Some("end") => {
                    if let Some(k) = crate::snapswipe::end(false) {
                        state.do_action(crate::config::Action::Snap(k));
                    }
                }
                Some(n) => crate::snapswipe::update(n.parse().unwrap_or(0.0), it.next().and_then(|v| v.parse().ok()).unwrap_or(0.0)),
                None => {}
            }
            "ok\n".into()
        }
        "key" | "motion" | "rel" | "button" => {
            // synthetic input is activity like any other (idle lock / DPMS timers)
            state.idle.notify_activity(&state.seat);
            let t = state.start_time.elapsed().as_millis() as u32;
            let args: Vec<&str> = it.collect();
            let press = |a: Option<&&str>| a.map(|a| *a == "press");
            let r = match (line.split_whitespace().next().unwrap_or(""), args.as_slice()) {
                ("key", [code, st]) => code.parse::<u32>().ok().map(|c| {
                    let ks = if press(Some(st)) == Some(true) { KeyState::Pressed } else { KeyState::Released };
                    state.handle_key((c + 8).into(), ks, t)
                }),
                ("motion", [x, y]) => x.parse().ok().zip(y.parse().ok()).map(|(x, y): (f64, f64)| state.pointer_to((x, y).into(), t)),
                // a mouse's own motion: moves nothing while a game holds the pointer
                ("rel", [x, y]) => x.parse().ok().zip(y.parse().ok()).map(|(x, y): (f64, f64)| state.pointer_by((x, y).into(), (x, y).into(), t as u64 * 1000)),
                ("button", [b, st]) => {
                    let code = match *b { "left" => Some(0x110), "right" => Some(0x111), "middle" => Some(0x112), _ => None };
                    code.map(|c| {
                        let bs = if press(Some(st)) == Some(true) { ButtonState::Pressed } else { ButtonState::Released };
                        state.handle_button(c, bs, t)
                    })
                }
                _ => None,
            };
            // motion marks what it changes itself, like the real one
            state.dirty |= !matches!(line.split_whitespace().next(), Some("motion" | "rel"));
            // like real input (input.rs): a press pings the focused window (hang.rs)
            if r.is_some() && args.last() == Some(&"press") {
                state.hang_ping();
            }
            if r.is_some() { "ok\n".into() } else { "usage: key CODE press|release | motion X Y | rel DX DY | button left|right press|release\n".into() }
        }
        // open menus: their window and where their surface is on the desktop
        "popups" => {
            let mut s = String::new();
            for w in state.space.elements() {
                let (Some(root), Some(loc)) = (smithay::wayland::seat::WaylandFocus::wl_surface(w), state.space.element_location(w)) else { continue };
                for (p, off) in smithay::desktop::PopupManager::popups_for_surface(&root) {
                    let at = loc - w.geometry().loc + off;
                    let g = p.geometry();
                    s += &format!("{} {},{} {}x{}\n", crate::hyprcompat::app_id(w), at.x + g.loc.x, at.y + g.loc.y, g.size.w, g.size.h);
                }
            }
            s
        }
        "locked" => format!("{} surfaces={}\n", state.locked, state.lock.surfaces.len()),
        "blurs" => crate::blur::per_cache(),
        "blur-reset" => {
            crate::blur::reset();
            "ok\n".into()
        }
        // the open overview's grid: one line per window, its place (output-relative, bar included)
        // (+ its workspace, " sel" on the selected one)
        "overview" => match state.anim.overview.as_ref() {
            Some(o) => o
                .places(std::time::Instant::now())
                .into_iter()
                .map(|(row, w, r)| {
                    let sel = if o.selected() == Some(w) { " sel" } else { "" };
                    format!("{} {} {},{} {}x{} ws{}{sel}{}\n", o.output, crate::hyprcompat::app_id(w), r.loc.x, r.loc.y, r.size.w, r.size.h, o.rows[row].ws, if o.closing { " closing" } else { "" })
                })
                .collect(),
            None => "closed\n".into(),
        },
        "stats" => {
            let (calls, runs) = crate::blur::counts();
            format!("frames {} commits {} windows {} hidden {} wakeups {} blur {runs}/{calls}\n", state.frames, state.commits, state.space.elements().count(), state.stash.len(), state.wakeups)
        }
        // commits per client over N seconds (default 3): who keeps the screen busy
        "top" => {
            let secs = it.next().and_then(|v| v.parse::<u64>().ok()).unwrap_or(3).clamp(1, 60);
            state.top = Some(Default::default());
            let _ = state.loop_handle.insert_source(smithay::reexports::calloop::timer::Timer::from_duration(std::time::Duration::from_secs(secs)), move |_, _, st: &mut crate::state::MistComp| {
                let mut v: Vec<_> = st.top.take().unwrap_or_default().into_iter().collect();
                v.sort_by(|a, b| b.1.cmp(&a.1));
                let s: String = v.iter().map(|(n, c)| format!("{:7.1}/s {n}\n", *c as f64 / secs as f64)).collect();
                use std::io::Write;
                let _ = stream.write_all(if s.is_empty() { b"none\n" } else { s.as_bytes() });
                smithay::reexports::calloop::timer::TimeoutAction::Drop
            });
            return;
        }
        // the next key combination pressed (Mist Settings recording a shortcut): "SUPER+B", "cancel" (Escape) or
        // "timeout" after N seconds (default 10); a newer grab replaces an older one
        "grabkey" => {
            let secs = it.next().and_then(|v| v.parse::<u64>().ok()).unwrap_or(10).clamp(1, 60);
            static GRABS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let n = GRABS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if let Some((_, mut old)) = state.key_grab.replace((n, stream)) {
                use std::io::Write;
                let _ = old.write_all(b"cancel\n");
            }
            let _ = state.loop_handle.insert_source(smithay::reexports::calloop::timer::Timer::from_duration(std::time::Duration::from_secs(secs)), move |_, _, st: &mut crate::state::MistComp| {
                if st.key_grab.as_ref().is_some_and(|g| g.0 == n) {
                    if let Some((_, mut s)) = st.key_grab.take() {
                        use std::io::Write;
                        let _ = s.write_all(b"timeout\n");
                    }
                }
                smithay::reexports::calloop::timer::TimeoutAction::Drop
            });
            return;
        }
        // each window's xdg geometry against its surfaces' bounding box (what the client draws past its shape)
        "geom" => state
            .space
            .elements()
            .map(|w| {
                let opaque = smithay::wayland::seat::WaylandFocus::wl_surface(w).map(|s| {
                    smithay::wayland::compositor::with_states(&s, |st| {
                        let mut a = st.cached_state.get::<smithay::wayland::compositor::SurfaceAttributes>();
                        a.current().opaque_region.as_ref().map(|r| r.rects.iter().map(|(k, r)| format!("{k:?} {}x{}+{}+{}", r.size.w, r.size.h, r.loc.x, r.loc.y)).collect::<Vec<_>>().join(","))
                    })
                });
                format!("{} geometry {:?} bbox {:?} opaque {:?}\n", crate::hyprcompat::app_id(w), w.geometry(), w.bbox(), opaque.flatten())
            })
            .collect(),
        // sizes of what grows with time (memory hunting): collections in the state and the blur's caches
        "mem" => {
            let (cache, glass, behind) = crate::blur::sizes();
            let st = &*state;
            format!(
                "windows {} stash {} pending {} listeners {} restore {} ext_ws {} focus_history {} inhibitors {} screencopy {} window_copies {} shortcuts {} fence_waits {} out_seq {} anim.open {} anim.moved {} anim.layers {} anim.closing {} blur.cache {cache} blur.glass {glass} blur.behind {behind}\n",
                st.space.elements().count(),
                st.stash.len(),
                st.pending.len(),
                st.hypr_listeners.len(),
                st.restore.len(),
                st.ext_ws.len(),
                st.focus_history.len(),
                st.inhibitors.len(),
                st.screencopy.len(),
                st.window_copies.len(),
                st.shortcuts.len(),
                st.fence_waits.len(),
                st.out_seq.len(),
                st.anim.open.len(),
                st.anim.moved.len(),
                st.anim.layers.len(),
                st.anim.closing.len(),
            )
        }
        "prof" => crate::prof::take(),
        "frametime" => crate::prof::frametime(),
        // render passes per output since start (and how many of them changed pixels)
        "passes" => {
            let mut v: Vec<_> = state.out_passes.iter().collect();
            v.sort();
            v.iter().map(|(n, p)| format!("{n} {p} {}\n", state.out_seq.get(*n).unwrap_or(&0))).collect()
        }
        "night" => format!("{}\n", state.night),
        "workspaces" => state.ws_active.iter().map(|(o, w)| format!("{o} {w}\n")).collect(),
        // the DRM session renders the picture here at once (its frame loop does not serve `shot`)
        "shot" if state.udev.is_some() => match it.next() {
            Some(p) => match crate::screencopy::shot_output(state, std::path::Path::new(p), it.next()) {
                Ok(()) => "ok\n".into(),
                Err(e) => format!("error {e}\n"),
            },
            None => "usage: shot <out.ppm> [output]\n".into(),
        },
        "shot-win" => match (it.next(), it.next()) {
            (Some(p), Some(id)) => match crate::screencopy::shot_window(state, std::path::Path::new(p), id) {
                Ok(()) => "ok\n".into(),
                Err(e) => format!("error {e}\n"),
            },
            _ => "usage: shot-win <out.ppm> <app_id>\n".into(),
        },
        "shot" => match it.next() {
            Some(p) => {
                state.shot_output = it.next().map(String::from);
                state.shot = Some((p.into(), stream));
                state.dirty = true;
                state.force_full = true;
                // an output that never renders (a wrong name) must not hold the client for good; only this
                // shot's timer may end it (a later shot within 3 s is another request)
                static SHOT_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
                let n = SHOT_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                let _ = state.loop_handle.insert_source(smithay::reexports::calloop::timer::Timer::from_duration(std::time::Duration::from_secs(3)), move |_, _, st: &mut crate::state::MistComp| {
                    if SHOT_SEQ.load(std::sync::atomic::Ordering::Relaxed) != n {
                        return smithay::reexports::calloop::timer::TimeoutAction::Drop;
                    }
                    if let Some((_, mut s)) = st.shot.take() {
                        let _ = s.write_all(b"error timeout (no frame of that output)\n");
                    }
                    smithay::reexports::calloop::timer::TimeoutAction::Drop
                });
                return;
            }
            None => "usage: shot <out.ppm> [output]\n".into(),
        },
        "focus" => {
            let f = state.seat.get_keyboard().unwrap().current_focus().and_then(|f| smithay::wayland::seat::WaylandFocus::wl_surface(&f).map(|c| c.into_owned()));
            let layer = f.as_ref().and_then(|f| {
                state.space.outputs().find_map(|o| {
                    layer_map_for_output(o)
                        .layer_for_surface(f, WindowSurfaceType::TOPLEVEL)
                        .map(|l| l.namespace().to_string())
                })
            });
            let lock = f.as_ref().is_some_and(|f| state.lock.surfaces.values().any(|l| l.wl_surface() == f));
            let popup = f.as_ref().is_some_and(|f| state.popups.find_popup(f).is_some());
            match (f, layer) {
                (None, _) => "none\n".into(),
                (Some(_), _) if popup => "popup\n".into(),
                (Some(_), _) if lock => "lock\n".into(),
                (Some(_), Some(ns)) => format!("layer {ns}\n"),
                (Some(_), None) => "window\n".into(),
            }
        }
        "quit" => {
            state.loop_signal.stop();
            "ok\n".into()
        }
        // a new compositor binary without logging out: exit 75, start-mist starts it again (not in safe mode)
        // and reopens the windows (the session file is written first)
        "restart" => {
            if state.udev.is_some() {
                state.session_write();
            }
            state.restart = true;
            state.loop_signal.stop();
            "ok\n".into()
        }
        c => format!("unknown command {c:?}\n"),
    };
    let _ = stream.write_all(reply.as_bytes());
}
