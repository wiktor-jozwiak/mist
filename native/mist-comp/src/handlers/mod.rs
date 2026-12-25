pub mod compositor;
pub mod layer_shell;
pub mod extra;
pub mod protocols;
mod xdg_shell;

use crate::MistComp;

//
// Wl Seat
//

use smithay::input::{Seat, SeatHandler, SeatState};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::Resource;
use smithay::wayland::output::OutputHandler;
use smithay::wayland::selection::data_device::{
    set_data_device_focus, ClientDndGrabHandler, DataDeviceHandler, DataDeviceState, ServerDndGrabHandler,
};
use smithay::wayland::selection::SelectionHandler;
use smithay::{delegate_data_device, delegate_output, delegate_seat};

impl SeatHandler for MistComp {
    type KeyboardFocus = crate::focus::KbFocus;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<MistComp> {
        &mut self.seat_state
    }

    // the keyboards' Caps / Num / Scroll Lock LEDs: libinput leaves them to the compositor
    fn led_state_changed(&mut self, _seat: &Seat<Self>, led_state: smithay::input::keyboard::LedState) {
        for d in &mut self.kbd_leds {
            d.led_update(led_state.into());
        }
    }

    fn cursor_image(&mut self, _seat: &Seat<Self>, image: smithay::input::pointer::CursorImageStatus) {
        self.cursor_status = image;
        self.dirty = true;
    }

    fn focus_changed(&mut self, seat: &Seat<Self>, focused: Option<&crate::focus::KbFocus>) {
        use smithay::wayland::seat::WaylandFocus;
        let dh = &self.display_handle;
        let client = focused.and_then(|f| f.wl_surface()).and_then(|s| dh.get_client(s.id()).ok());
        // where the keys go (comp.log; a session where typing reaches nothing shows it here)
        let to = match focused.and_then(|f| f.wl_surface()) {
            None => "nothing".to_string(),
            Some(s) => {
                // an open menu: named after its window
                let root = self.popups.find_popup(&s).and_then(|p| smithay::desktop::find_popup_root_surface(&p).ok());
                let menu = if root.is_some() { "menu of " } else { "" };
                let s = root.map(std::borrow::Cow::Owned).unwrap_or(s);
                let win = self.space.elements().chain(self.stash.iter().map(|(w, _)| w)).find(|w| w.wl_surface().is_some_and(|x| *x == *s));
                match win {
                    Some(w) => format!("{menu}window {}", crate::hyprcompat::app_id(w)),
                    None => self
                        .space
                        .outputs()
                        .find_map(|o| smithay::desktop::layer_map_for_output(o).layer_for_surface(&s, smithay::desktop::WindowSurfaceType::TOPLEVEL).map(|l| format!("layer {}", l.namespace())))
                        .unwrap_or_else(|| if self.locked { "lock screen".into() } else { "a surface".into() }),
                }
            }
        };
        tracing::info!("keyboard focus: {to}");
        set_data_device_focus(dh, seat, client.clone());
        smithay::wayland::selection::primary_selection::set_primary_focus(dh, seat, client);
        self.x11_active(focused);
    }
}

delegate_seat!(MistComp);

//
// Wl Data Device
//

impl SelectionHandler for MistComp {
    type SelectionUserData = ();

    // Wayland clipboard -> X11 clients
    fn new_selection(&mut self, ty: smithay::wayland::selection::SelectionTarget, source: Option<smithay::wayland::selection::SelectionSource>, _seat: Seat<Self>) {
        if let Some(xwm) = self.xwm.as_mut() {
            if let Err(e) = xwm.new_selection(ty, source.map(|s| s.mime_types())) {
                tracing::debug!("x11 selection: {e}");
            }
        }
    }

    fn send_selection(&mut self, ty: smithay::wayland::selection::SelectionTarget, mime: String, fd: std::os::fd::OwnedFd, _seat: Seat<Self>, _: &()) {
        if let Some(xwm) = self.xwm.as_mut() {
            if let Err(e) = xwm.send_selection(ty, mime, fd, self.loop_handle.clone()) {
                tracing::debug!("x11 send selection: {e}");
            }
        }
    }
}

impl DataDeviceHandler for MistComp {
    fn data_device_state(&self) -> &DataDeviceState {
        &self.data_device_state
    }
}

impl ClientDndGrabHandler for MistComp {
    // the dragged thing follows the pointer (scene.rs draws it) until the drop
    fn started(&mut self, _source: Option<smithay::reexports::wayland_server::protocol::wl_data_source::WlDataSource>, icon: Option<WlSurface>, _seat: Seat<Self>) {
        self.dnd_icon = icon.map(|s| (s, (0, 0).into()));
        self.dirty = true;
    }
    fn dropped(&mut self, _target: Option<WlSurface>, _validated: bool, _seat: Seat<Self>) {
        self.dnd_icon = None;
        self.dirty = true;
    }
}
impl ServerDndGrabHandler for MistComp {}

delegate_data_device!(MistComp);

//
// Wl Output & Xdg Output
//

impl OutputHandler for MistComp {}
delegate_output!(MistComp);
