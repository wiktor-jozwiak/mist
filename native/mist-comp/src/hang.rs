//! "Not responding" (macOS spinning wheel / Windows "(Not Responding)"): a key press or a click in a window
//! pings its xdg_wm_base (at most once per PONG_FRESH, nothing at all while nobody types or clicks). No pong
//! within LIMIT marks the window hung: `notResponding` in j/clients and a `mistnotresponding>>addr,1` event,
//! the dock shows it and puts "Wymuś zamknięcie" first. The pong that finally comes clears it (`addr,0`).
//! X11 windows are not pinged (no _NET_WM_PING here).
use std::time::{Duration, Instant};

use smithay::desktop::Window;
use smithay::reexports::calloop::timer::{TimeoutAction, Timer};
use smithay::utils::SERIAL_COUNTER;
use smithay::wayland::shell::xdg::ShellClient;

use crate::MistComp;

pub const LIMIT: Duration = Duration::from_secs(5);
const PONG_FRESH: Duration = Duration::from_secs(2);

#[derive(Default)]
pub struct HangData {
    pub ping_at: std::cell::Cell<Option<Instant>>,
    pub pong_at: std::cell::Cell<Option<Instant>>,
    pub hung: std::cell::Cell<bool>,
}

/// Ping due: none pending and no pong in the last PONG_FRESH.
pub fn due(ping_at: Option<Instant>, pong_at: Option<Instant>, now: Instant) -> bool {
    ping_at.is_none() && pong_at.is_none_or(|p| now.duration_since(p) >= PONG_FRESH)
}

impl MistComp {
    /// After a key press / button press: ping the focused window's client when due.
    pub fn hang_ping(&mut self) {
        let Some(w) = self.focused_window() else { return };
        let Some(t) = w.toplevel() else { return };
        let d = &crate::wm::data(&w).hang;
        let now = Instant::now();
        if !due(d.ping_at.get(), d.pong_at.get(), now) {
            return;
        }
        if t.client().send_ping(SERIAL_COUNTER.next_serial()).is_err() {
            return;
        }
        d.ping_at.set(Some(now));
        let addr = crate::wm::data(&w).addr.get();
        let _ = self.loop_handle.insert_source(Timer::from_duration(LIMIT), move |_, _, st: &mut MistComp| {
            let w = st.space.elements().find(|w| crate::wm::data(w).addr.get() == addr).cloned();
            if let Some(w) = w {
                let d = &crate::wm::data(&w).hang;
                if d.ping_at.get().is_some_and(|p| p.elapsed() >= LIMIT) && !d.hung.get() {
                    d.hung.set(true);
                    tracing::info!("window {addr:x} ({}) not responding", crate::hyprcompat::app_id(&w));
                    st.hypr_event("mistnotresponding", &format!("{addr:x},1"));
                }
            }
            TimeoutAction::Drop
        });
    }

    /// The client answered: every window of it is alive again.
    pub fn hang_pong(&mut self, client: &ShellClient) {
        let wins: Vec<Window> = self.space.elements().filter(|w| w.toplevel().is_some_and(|t| t.client() == *client)).cloned().collect();
        let now = Instant::now();
        for w in wins {
            let d = &crate::wm::data(&w).hang;
            d.ping_at.set(None);
            d.pong_at.set(Some(now));
            if d.hung.replace(false) {
                let addr = crate::wm::data(&w).addr.get();
                tracing::info!("window {addr:x} responds again");
                self.hypr_event("mistnotresponding", &format!("{addr:x},0"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_due() {
        let now = Instant::now();
        assert!(due(None, None, now));
        assert!(!due(Some(now), None, now), "one pending ping at a time");
        assert!(!due(None, Some(now), now + Duration::from_millis(500)), "fresh pong: no ping per key press");
        assert!(due(None, Some(now), now + PONG_FRESH));
    }
}
