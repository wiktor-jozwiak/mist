//! Sticky keys (accessibility, comp.conf `sticky_keys on`): Shift, Ctrl and Alt (AltGr too) can be typed one
//! at a time. A modifier tapped on its own stays down until the next key or mouse click, then lets go;
//! tapped twice it is let go at once. Held with another key it works as it always did.
//!
//! Super is left out: its release opens Start (`bindr SUPER+Super_L`), which a latch would swallow.
//!
//! The press goes through, the release of a lone tap is swallowed, so xkb and every client simply see the
//! modifier held; after the next key the release is injected (`MistComp::sticky_release`).
use std::collections::BTreeSet;

use smithay::{
    backend::input::KeyState,
    input::keyboard::{FilterResult, Keycode},
    utils::SERIAL_COUNTER,
};

use crate::MistComp;

#[derive(Default)]
pub struct Sticky {
    /// modifiers pressed with nothing else touched since: their release latches them
    alone: BTreeSet<u32>,
    /// down in xkb after their physical release, let go after the next key or click
    latched: BTreeSet<u32>,
    /// latched ones pressed a second time: their physical release lets them go
    unlatch: BTreeSet<u32>,
    /// let go by the next key while still physically held: their physical release is not sent again
    ignore_release: BTreeSet<u32>,
    /// what was last announced (`stickykeys` event)
    sent: String,
}

/// evdev codes of Left/Right Shift, Left/Right Ctrl, Left Alt, AltGr
pub fn is_mod(ev: u32) -> bool {
    matches!(ev, 42 | 54 | 29 | 97 | 56 | 100)
}

fn name(ev: u32) -> &'static str {
    match ev {
        42 | 54 => "shift",
        29 | 97 => "ctrl",
        56 => "alt",
        _ => "altgr",
    }
}

impl Sticky {
    /// A key event (evdev code): true = swallow it, no client hears it.
    pub fn filter(&mut self, ev: u32, pressed: bool) -> bool {
        if !is_mod(ev) {
            if pressed {
                // a chord (Shift held, then a letter): the modifiers are not taps
                self.alone.clear();
            }
            return false;
        }
        if pressed {
            if self.latched.contains(&ev) {
                self.unlatch.insert(ev);
                return true;
            }
            self.alone.insert(ev);
            false
        } else if self.ignore_release.remove(&ev) {
            true
        } else if self.unlatch.remove(&ev) {
            self.latched.remove(&ev);
            false
        } else if self.alone.remove(&ev) {
            self.latched.insert(ev);
            true
        } else {
            false
        }
    }

    /// The latched modifiers to let go of now (after a key or a click).
    pub fn take_latched(&mut self) -> Vec<u32> {
        let evs: Vec<u32> = std::mem::take(&mut self.latched).into_iter().collect();
        for ev in &evs {
            if self.unlatch.remove(ev) {
                self.ignore_release.insert(*ev);
            }
        }
        evs
    }

    pub fn any(&self) -> bool {
        !self.latched.is_empty()
    }

    /// "shift,ctrl": what is latched now (`stickykeys` event data), None when it did not change.
    pub fn changed(&mut self) -> Option<String> {
        let mut n: Vec<&str> = self.latched.iter().map(|e| name(*e)).collect();
        n.dedup();
        let now = n.join(",");
        (now != self.sent).then(|| {
            self.sent = now.clone();
            now
        })
    }
}

impl MistComp {
    /// Let go of the latched modifiers (the key or click they were for is done).
    pub fn sticky_release(&mut self, time: u32) {
        let evs = self.sticky.take_latched();
        if let Some(kb) = self.seat.get_keyboard() {
            for ev in evs {
                kb.input::<(), _>(self, Keycode::new(ev + 8), KeyState::Released, SERIAL_COUNTER.next_serial(), time, |_, _, _| FilterResult::Forward);
            }
        }
        self.sticky_notify();
    }

    /// Tell the shell what is latched (the island can show it).
    pub fn sticky_notify(&mut self) {
        if let Some(n) = self.sticky.changed() {
            self.hypr_event("stickykeys", &n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIFT: u32 = 42;
    const A: u32 = 30;

    #[test]
    fn a_tap_latches_until_the_next_key() {
        let mut s = Sticky::default();
        assert!(!s.filter(SHIFT, true), "the press goes through");
        assert!(s.filter(SHIFT, false), "the release of a lone tap is swallowed");
        assert!(s.any());
        assert!(!s.filter(A, true));
        assert_eq!(s.take_latched(), vec![SHIFT]);
        assert!(!s.any());
    }

    #[test]
    fn a_chord_is_not_a_tap() {
        let mut s = Sticky::default();
        s.filter(SHIFT, true);
        s.filter(A, true);
        assert!(!s.filter(SHIFT, false), "released normally");
        assert!(!s.any());
    }

    #[test]
    fn a_second_tap_lets_go() {
        let mut s = Sticky::default();
        s.filter(SHIFT, true);
        s.filter(SHIFT, false);
        assert!(s.filter(SHIFT, true), "second press swallowed");
        assert!(!s.filter(SHIFT, false), "its release reaches xkb");
        assert!(!s.any());
    }

    #[test]
    fn let_go_while_still_held_is_not_released_twice() {
        let mut s = Sticky::default();
        s.filter(SHIFT, true);
        s.filter(SHIFT, false);
        s.filter(SHIFT, true); // second tap, still down
        assert_eq!(s.take_latched(), vec![SHIFT], "a key came: released now");
        assert!(s.filter(SHIFT, false), "the physical release is swallowed");
    }

    #[test]
    fn super_and_letters_are_not_sticky() {
        let mut s = Sticky::default();
        assert!(!is_mod(125) && !is_mod(A));
        assert!(!s.filter(125, true) && !s.filter(125, false));
        assert!(!s.any());
    }

    #[test]
    fn changes_are_announced_once() {
        let mut s = Sticky::default();
        assert_eq!(s.changed(), None);
        s.filter(SHIFT, true);
        s.filter(SHIFT, false);
        assert_eq!(s.changed().as_deref(), Some("shift"));
        assert_eq!(s.changed(), None);
        s.take_latched();
        assert_eq!(s.changed().as_deref(), Some(""));
    }
}
