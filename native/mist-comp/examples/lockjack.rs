//! Test client (tests/t-lockjack.sh): a second client that asks for a session lock while another one holds
//! it, then sends unlock_and_destroy whatever the answer was. Prints "locked" / "finished". A compositor that
//! follows ext-session-lock answers "finished" and stays locked.
use wayland_client::{protocol::wl_registry, Connection, Dispatch, QueueHandle};
use wayland_protocols::ext::session_lock::v1::client::{ext_session_lock_manager_v1 as mgr, ext_session_lock_v1 as lock};

#[derive(Default)]
struct App {
    mgr: Option<mgr::ExtSessionLockManagerV1>,
    answer: Option<&'static str>,
}

impl Dispatch<wl_registry::WlRegistry, ()> for App {
    fn event(app: &mut Self, reg: &wl_registry::WlRegistry, ev: wl_registry::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
        if let wl_registry::Event::Global { name, interface, .. } = ev {
            if interface == "ext_session_lock_manager_v1" {
                app.mgr = Some(reg.bind(name, 1, qh, ()));
            }
        }
    }
}
impl Dispatch<mgr::ExtSessionLockManagerV1, ()> for App {
    fn event(_: &mut Self, _: &mgr::ExtSessionLockManagerV1, _: mgr::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<lock::ExtSessionLockV1, ()> for App {
    fn event(app: &mut Self, _: &lock::ExtSessionLockV1, ev: lock::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            lock::Event::Locked => app.answer = Some("locked"),
            lock::Event::Finished => app.answer = Some("finished"),
            _ => {}
        }
    }
}

fn main() {
    let conn = Connection::connect_to_env().expect("wayland");
    let mut q = conn.new_event_queue();
    let qh = q.handle();
    conn.display().get_registry(&qh, ());
    let mut app = App::default();
    q.roundtrip(&mut app).unwrap();
    let l = app.mgr.as_ref().expect("no ext_session_lock_manager_v1").lock(&qh, ());
    while app.answer.is_none() {
        q.blocking_dispatch(&mut app).unwrap();
    }
    println!("{}", app.answer.unwrap());
    l.unlock_and_destroy();
    let _ = q.roundtrip(&mut app);
    println!("sent unlock_and_destroy");
}
