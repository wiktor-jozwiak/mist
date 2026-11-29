//! ext-session-lock (mist-ui-bin lock) and ext-idle-notify (mist-ui idle timers).
//!
//! Locked: outputs show only their lock surface (black until it has one, never the desktop), the pointer and
//! keyboard reach only lock surfaces, binds are limited to `bindl`.
use std::collections::HashMap;

use smithay::{
    delegate_idle_notify, delegate_session_lock,
    output::Output,
    reexports::wayland_server::protocol::{wl_output::WlOutput, wl_surface::WlSurface},
    utils::{Logical, Point, SERIAL_COUNTER},
    wayland::{
        idle_notify::{IdleNotifierHandler, IdleNotifierState},
        session_lock::{LockSurface, SessionLockHandler, SessionLockManagerState, SessionLocker},
    },
};
use smithay::reexports::{wayland_protocols::ext::session_lock::v1::server::ext_session_lock_v1::ExtSessionLockV1, wayland_server::Resource};

use crate::MistComp;

#[derive(Default)]
pub struct Lock {
    /// output name -> its lock surface
    pub surfaces: HashMap<String, LockSurface>,
    /// the lock object of the client holding the lock: only it may unlock
    pub owner: Option<ExtSessionLockV1>,
    /// an unlock request waits for the end of the dispatch (see unlock())
    unlock_check: bool,
}

/// Mist's own lock program (`mist-ui-bin lock`, PAM behind its unlock): the only client that may take over
/// a lock whose client died. Anything else would turn "kill the lock client" into an unlock.
fn is_lock_program(pid: i32) -> bool {
    let exe = std::fs::read_link(format!("/proc/{pid}/exe")).ok();
    let name = exe.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().trim_end_matches(" (deleted)").to_string()).unwrap_or_default();
    let args = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
    matches!(name.as_str(), "mist-ui-bin" | "mist-ui") && args.split(|b| *b == 0).nth(1) == Some(b"lock".as_slice())
}

impl SessionLockHandler for MistComp {
    fn lock_state(&mut self) -> &mut SessionLockManagerState {
        &mut self.lock_manager
    }

    fn lock(&mut self, confirmation: SessionLocker) {
        let lk = confirmation.ext_session_lock().clone();
        if self.locked {
            // ext-session-lock: a second lock while one is held gets `finished` (dropping the locker sends it).
            // Granting it let any client unlock the session with that second lock's unlock_and_destroy.
            let owner_alive = self.lock.owner.as_ref().is_some_and(|o| o.is_alive());
            let pid = lk.client().and_then(|c| c.get_credentials(&self.display_handle).ok()).map(|c| c.pid).unwrap_or(0);
            if owner_alive || !is_lock_program(pid) {
                tracing::warn!("session lock refused (already locked, pid {pid})");
                return;
            }
            tracing::info!("session lock taken over by pid {pid} (the previous lock client is gone)");
        }
        self.lock.owner = Some(lk);
        tracing::info!("session locked");
        self.locked = true;
        // nothing but black (or lock surfaces) is drawn from the next frame on
        self.force_full = true;
        self.dirty = true;
        confirmation.lock();
        // a cursor an app hid (a video, a game) must not stay hidden over the lock screen
        self.cursor_status = smithay::input::pointer::CursorImageStatus::default_named();
        let kb = self.seat.get_keyboard().unwrap();
        kb.set_focus(self, None, SERIAL_COUNTER.next_serial());
    }

    fn unlock(&mut self) {
        // smithay calls this for unlock_and_destroy on any lock object, also one that got `finished` (it posts a
        // protocol error and goes on). Only the owner's counts: that request destroys the owner's object, so
        // the check runs once the request is done, and a live owner means someone else asked.
        if self.lock.unlock_check {
            return;
        }
        self.lock.unlock_check = true;
        self.loop_handle.insert_idle(|st| {
            st.lock.unlock_check = false;
            if st.lock.owner.as_ref().is_some_and(|o| o.is_alive()) {
                tracing::warn!("unlock from a client that does not hold the lock: ignored");
                return;
            }
            st.lock.owner = None;
            if st.locked {
                st.finish_unlock();
            }
        });
    }
    fn new_surface(&mut self, surface: LockSurface, wl_output: WlOutput) {
        let Some(output) = Output::from_resource(&wl_output) else { return };
        if let Some(mode) = output.current_mode() {
            let size = output.current_transform().transform_size(mode.size).to_logical(1);
            surface.with_pending_state(|s| s.size = Some((size.w as u32, size.h as u32).into()));
        }
        surface.send_configure();
        // the keyboard goes to the primary monitor (where the password field is), else active output, else first
        let is_primary = output.name() == crate::paths::primary_monitor();
        let focus_here = is_primary || (self.active_output().as_ref() == Some(&output) && !self.lock.surfaces.contains_key(crate::paths::primary_monitor())) || self.lock.surfaces.is_empty();
        let wl = surface.wl_surface().clone();
        self.lock.surfaces.insert(output.name(), surface);
        if focus_here {
            let kb = self.seat.get_keyboard().unwrap();
            kb.set_focus(self, Some(wl.into()), SERIAL_COUNTER.next_serial());
        }
        self.dirty = true;
    }
}
delegate_session_lock!(MistComp);

impl IdleNotifierHandler for MistComp {
    fn idle_notifier_state(&mut self) -> &mut IdleNotifierState<Self> {
        &mut self.idle
    }
}
delegate_idle_notify!(MistComp);

impl MistComp {
    /// While locked: the lock surface under a point (output-relative surfaces start at the output origin).
    pub fn lock_surface_under(&self, pos: Point<f64, Logical>) -> Option<(WlSurface, Point<f64, Logical>)> {
        let o = self.space.outputs().find(|o| self.space.output_geometry(o).is_some_and(|g| g.to_f64().contains(pos)))?;
        let g = self.space.output_geometry(o)?;
        let s = self.lock.surfaces.get(&o.name())?;
        Some((s.wl_surface().clone(), g.loc.to_f64()))
    }
}

impl smithay::wayland::idle_inhibit::IdleInhibitHandler for MistComp {
    fn inhibit(&mut self, surface: WlSurface) {
        self.inhibitors.push(surface);
        self.idle.set_is_inhibited(true);
    }

    fn uninhibit(&mut self, surface: WlSurface) {
        self.inhibitors.retain(|s| *s != surface);
        self.idle.set_is_inhibited(!self.inhibitors.is_empty());
    }
}
smithay::delegate_idle_inhibit!(MistComp);

impl MistComp {
    /// Inhibitors whose surface is gone (the player crashed or closed without destroying its inhibitor)
    /// stop holding idle off; Smithay only reports explicit removals.
    pub fn prune_inhibitors(&mut self) {
        let n = self.inhibitors.len();
        if n == 0 {
            return;
        }
        self.inhibitors.retain(|s| smithay::reexports::wayland_server::Resource::is_alive(s));
        if self.inhibitors.len() != n {
            self.idle.set_is_inhibited(!self.inhibitors.is_empty());
        }
    }
}


impl MistComp {
    fn finish_unlock(&mut self) {
        tracing::info!("session unlocked");
        self.locked = false;
        self.lock.surfaces.clear();
        let top = self.top_window(None);
        self.focus_window(top.as_ref());
        self.force_full = true;
        self.dirty = true;
    }
}
