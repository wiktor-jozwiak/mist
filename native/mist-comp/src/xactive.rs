//! _NET_ACTIVE_WINDOW: the X11 window with the keyboard, None (0) when a Wayland surface or nothing has it.
//! Smithay 0.7 writes the root window there on every focus change it sees (FocusIn / FocusOut of the root).
//! Wine takes the property for the foreground window: Fortnite then ignored clicks although X sent them.
//! A connection of its own (Smithay's is private) writes the right window on a focus change and again
//! whenever the property turns out different. Nothing runs between focus changes.
use std::os::fd::{AsRawFd, BorrowedFd};

use smithay::reexports::calloop::{generic::Generic, Interest, Mode, PostAction};
use x11rb::{
    connection::Connection,
    protocol::{
        xproto::{AtomEnum, ChangeWindowAttributesAux, ConnectionExt as _, EventMask, PropMode},
        Event,
    },
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
};

use crate::{focus::KbFocus, MistComp};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

pub struct XActive {
    conn: RustConnection,
    root: u32,
    atom: u32,
    want: u32,
}

impl XActive {
    fn connect(display: u32) -> Res<Self> {
        let (conn, screen) = RustConnection::connect(Some(&format!(":{display}")))?;
        let root = conn.setup().roots[screen].root;
        let atom = conn.intern_atom(false, b"_NET_ACTIVE_WINDOW")?.reply()?.atom;
        conn.change_window_attributes(root, &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE))?.check()?;
        Ok(XActive { conn, root, atom, want: 0 })
    }

    fn write(&self) -> Res<()> {
        self.conn.change_property32(PropMode::REPLACE, self.root, self.atom, AtomEnum::WINDOW, &[self.want])?;
        self.conn.flush()?;
        Ok(())
    }

    /// Every queued event is taken: a reply may have read some off the socket, which would not wake the loop.
    fn check(&self) -> Res<()> {
        while let Some(e) = self.conn.poll_for_event()? {
            if !matches!(e, Event::PropertyNotify(n) if n.atom == self.atom) {
                continue;
            }
            let now = self.conn.get_property(false, self.root, self.atom, AtomEnum::WINDOW, 0, 1)?.reply()?;
            if now.value32().and_then(|mut v| v.next()) != Some(self.want) {
                self.write()?;
            }
        }
        Ok(())
    }
}

/// XWayland is up and Smithay manages it.
pub fn start(state: &mut MistComp, display: u32) {
    let x = match XActive::connect(display) {
        Ok(x) => x,
        Err(e) => return tracing::warn!("x11 active window: {e}"),
    };
    // SAFETY: the connection is open here; the event loop gets its own copy of the descriptor
    let fd = match unsafe { BorrowedFd::borrow_raw(x.conn.stream().as_raw_fd()) }.try_clone_to_owned() {
        Ok(fd) => fd,
        Err(e) => return tracing::warn!("x11 active window: {e}"),
    };
    let source = Generic::new(fd, Interest::READ, Mode::Level);
    let added = state.loop_handle.insert_source(source, |_, _, state| {
        let Some(x) = state.xactive.as_ref() else { return Ok(PostAction::Remove) };
        if let Err(e) = x.check() {
            tracing::warn!("x11 active window: {e}");
            state.xactive = None;
            return Ok(PostAction::Remove);
        }
        Ok(PostAction::Continue)
    });
    if let Err(e) = added {
        return tracing::warn!("x11 active window: {e}");
    }
    state.xactive = Some(x);
    let focus = state.seat.get_keyboard().and_then(|k| k.current_focus());
    state.x11_active(focus.as_ref());
}

impl MistComp {
    /// The keyboard went to `focus`.
    pub fn x11_active(&mut self, focus: Option<&KbFocus>) {
        let Some(x) = self.xactive.as_mut() else { return };
        x.want = match focus {
            Some(KbFocus::X11(w)) => w.window_id(),
            _ => 0,
        };
        // a dead connection is reported and dropped by the event source
        if let Err(e) = x.write() {
            tracing::debug!("x11 active window: {e}");
        }
    }
}
