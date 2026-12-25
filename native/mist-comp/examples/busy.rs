//! Test client (tests/t-watchdog.sh): a 200x150 window that commits a new frame every BUSY_MS (5) ms without
//! waiting for frame callbacks, the way a broken client burns CPU/GPU. mist-comp's watchdog should name it.
//! BUSY_FRAME=1: a well-behaved animating client instead (tests/t-occlude.sh): draws on every frame callback,
//! marks itself opaque; BUSY_ID (app_id, mist-busy) and BUSY_SIZE (WxH, 200x150) for several of them,
//! BUSY_DAMAGE (WxH) damages only that much in the middle of the window each frame; BUSY_PAINT=1 paints it a
//! new colour each time; BUSY_DAMAGE_AT (x,y) puts it there instead.
//! BUSY_SUB=1 (tests/t-subinput.sh): a subsurface as large as the window placed below it (a video plane under
//! a player's controls); prints `enter main` / `enter sub` for the surface the pointer enters.
//! BUSY_DECO=client|server (tests/t-ownbar.sh): asks for that xdg-decoration mode, prints `deco MODE` as answered.
use std::{io::Write, os::fd::AsFd, time::Duration};

use wayland_client::{
    delegate_noop,
    protocol::{wl_buffer, wl_callback, wl_compositor, wl_pointer, wl_region, wl_registry, wl_seat, wl_shm, wl_shm_pool, wl_subcompositor, wl_subsurface, wl_surface},
    Connection, Dispatch, QueueHandle,
};
use wayland_protocols::xdg::{
    decoration::zv1::client::{zxdg_decoration_manager_v1, zxdg_toplevel_decoration_v1},
    shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base},
};

#[derive(Default)]
struct App {
    compositor: Option<wl_compositor::WlCompositor>,
    shm: Option<wl_shm::WlShm>,
    wm: Option<xdg_wm_base::XdgWmBase>,
    sub: Option<wl_subcompositor::WlSubcompositor>,
    seat: Option<wl_seat::WlSeat>,
    deco: Option<zxdg_decoration_manager_v1::ZxdgDecorationManagerV1>,
    main: Option<wl_surface::WlSurface>,
    configured: bool,
    frame_done: bool,
}

impl Dispatch<wl_callback::WlCallback, ()> for App {
    fn event(app: &mut Self, _: &wl_callback::WlCallback, ev: wl_callback::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wl_callback::Event::Done { .. } = ev {
            app.frame_done = true;
        }
    }
}

impl Dispatch<wl_registry::WlRegistry, ()> for App {
    fn event(app: &mut Self, reg: &wl_registry::WlRegistry, ev: wl_registry::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
        if let wl_registry::Event::Global { name, interface, .. } = ev {
            match interface.as_str() {
                "wl_compositor" => app.compositor = Some(reg.bind(name, 4, qh, ())),
                "wl_shm" => app.shm = Some(reg.bind(name, 1, qh, ())),
                "xdg_wm_base" => app.wm = Some(reg.bind(name, 1, qh, ())),
                "wl_subcompositor" => app.sub = Some(reg.bind(name, 1, qh, ())),
                "zxdg_decoration_manager_v1" => app.deco = Some(reg.bind(name, 1, qh, ())),
                "wl_seat" => app.seat = Some(reg.bind(name, 1, qh, ())),
                _ => {}
            }
        }
    }
}

impl Dispatch<xdg_wm_base::XdgWmBase, ()> for App {
    fn event(_: &mut Self, wm: &xdg_wm_base::XdgWmBase, ev: xdg_wm_base::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_wm_base::Event::Ping { serial } = ev {
            wm.pong(serial);
        }
    }
}

impl Dispatch<xdg_surface::XdgSurface, ()> for App {
    fn event(app: &mut Self, xs: &xdg_surface::XdgSurface, ev: xdg_surface::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_surface::Event::Configure { serial } = ev {
            xs.ack_configure(serial);
            app.configured = true;
        }
    }
}

impl Dispatch<xdg_toplevel::XdgToplevel, ()> for App {
    fn event(_: &mut Self, _: &xdg_toplevel::XdgToplevel, ev: xdg_toplevel::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_toplevel::Event::Close = ev {
            std::process::exit(0);
        }
    }
}
impl Dispatch<wl_pointer::WlPointer, ()> for App {
    fn event(app: &mut Self, _: &wl_pointer::WlPointer, ev: wl_pointer::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wl_pointer::Event::Enter { surface, .. } = ev {
            println!("enter {}", if Some(&surface) == app.main.as_ref() { "main" } else { "sub" });
        }
    }
}
impl Dispatch<zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1, ()> for App {
    fn event(_: &mut Self, _: &zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1, ev: zxdg_toplevel_decoration_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let zxdg_toplevel_decoration_v1::Event::Configure { mode } = ev {
            println!("deco {:?}", mode.into_result().unwrap());
        }
    }
}
delegate_noop!(App: ignore zxdg_decoration_manager_v1::ZxdgDecorationManagerV1);
delegate_noop!(App: ignore wl_seat::WlSeat);
delegate_noop!(App: ignore wl_subcompositor::WlSubcompositor);
delegate_noop!(App: ignore wl_subsurface::WlSubsurface);
delegate_noop!(App: ignore wl_compositor::WlCompositor);
delegate_noop!(App: ignore wl_surface::WlSurface);
delegate_noop!(App: ignore wl_region::WlRegion);
delegate_noop!(App: ignore wl_shm::WlShm);
delegate_noop!(App: ignore wl_shm_pool::WlShmPool);
delegate_noop!(App: ignore wl_buffer::WlBuffer);

fn main() {
    let ms = std::env::var("BUSY_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(5);
    let conn = Connection::connect_to_env().expect("wayland");
    let mut q = conn.new_event_queue();
    let qh = q.handle();
    conn.display().get_registry(&qh, ());
    let mut app = App::default();
    q.roundtrip(&mut app).unwrap();
    let surface = app.compositor.as_ref().unwrap().create_surface(&qh, ());
    let xs = app.wm.as_ref().unwrap().get_xdg_surface(&surface, &qh, ());
    let top = xs.get_toplevel(&qh, ());
    let id = std::env::var("BUSY_ID").unwrap_or_else(|_| "mist-busy".into());
    let framed = std::env::var("BUSY_FRAME").is_ok_and(|v| v == "1");
    // before the app id, as some toolkits do
    if let Ok(want) = std::env::var("BUSY_DECO") {
        use zxdg_toplevel_decoration_v1::Mode;
        let d = app.deco.as_ref().unwrap().get_toplevel_decoration(&top, &qh, ());
        d.set_mode(if want == "client" { Mode::ClientSide } else { Mode::ServerSide });
        std::mem::forget(d);
    }
    top.set_title(id.clone());
    top.set_app_id(id);
    surface.commit();
    while !app.configured {
        q.blocking_dispatch(&mut app).unwrap();
    }
    let size = std::env::var("BUSY_SIZE").ok().and_then(|v| v.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))));
    let (w, h): (i32, i32) = size.unwrap_or((200, 150));
    let fd = unsafe { libc::memfd_create(c"busy".as_ptr(), libc::MFD_CLOEXEC) };
    let mut f = unsafe { <std::fs::File as std::os::fd::FromRawFd>::from_raw_fd(fd) };
    f.write_all(&vec![0x60u8; (w * h * 4) as usize]).unwrap();
    let pool = app.shm.as_ref().unwrap().create_pool(f.as_fd(), w * h * 4, &qh, ());
    let buf = pool.create_buffer(0, w, h, w * 4, wl_shm::Format::Xrgb8888, &qh, ());
    if std::env::var("BUSY_SUB").is_ok_and(|v| v == "1") {
        app.main = Some(surface.clone());
        let _pointer = app.seat.as_ref().unwrap().get_pointer(&qh, ());
        let plane = app.compositor.as_ref().unwrap().create_surface(&qh, ());
        let ss = app.sub.as_ref().unwrap().get_subsurface(&plane, &surface, &qh, ());
        ss.place_below(&surface);
        ss.set_desync();
        let pbuf = pool.create_buffer(0, w, h, w * 4, wl_shm::Format::Xrgb8888, &qh, ());
        plane.attach(Some(&pbuf), 0, 0);
        plane.damage_buffer(0, 0, w, h);
        plane.commit();
        std::mem::forget((ss, pbuf));
    }
    if framed {
        let region = app.compositor.as_ref().unwrap().create_region(&qh, ());
        region.add(0, 0, w, h);
        surface.set_opaque_region(Some(&region));
        println!("busy on frame callbacks");
        let part = std::env::var("BUSY_DAMAGE").ok().and_then(|v| v.split_once('x').and_then(|(a, b)| Some((a.parse::<i32>().ok()?, b.parse::<i32>().ok()?))));
        let at = std::env::var("BUSY_DAMAGE_AT").ok().and_then(|v| v.split_once(',').and_then(|(a, b)| Some((a.parse::<i32>().ok()?, b.parse::<i32>().ok()?))));
        let (dx, dy, dw, dh) = part.map(|(pw, ph)| { let (x, y) = at.unwrap_or(((w - pw) / 2, (h - ph) / 2)); (x, y, pw, ph) }).unwrap_or((0, 0, w, h));
        // BUSY_PAINT=1: the damaged part changes colour every frame (else the pixels stay the same)
        let paint = std::env::var("BUSY_PAINT").is_ok_and(|v| v == "1");
        // BUSY_PAINT_DELAY (ms): stay grey that long first
        let from = std::time::Instant::now() + Duration::from_millis(std::env::var("BUSY_PAINT_DELAY").ok().and_then(|v| v.parse().ok()).unwrap_or(0));
        let mut n = 0u32;
        loop {
            if paint && std::time::Instant::now() >= from {
                use std::os::unix::fs::FileExt;
                n += 1;
                // a short cycle would alias: two grabs a whole number of cycles apart look like a still window
                let c = [n as u8, (n as u8).wrapping_mul(83), (n as u8).wrapping_mul(151), 0];
                let row: Vec<u8> = c.iter().copied().cycle().take(dw as usize * 4).collect();
                for y in dy..dy + dh {
                    f.write_at(&row, ((y * w + dx) * 4) as u64).unwrap();
                }
            }
            surface.attach(Some(&buf), 0, 0);
            surface.damage_buffer(dx, dy, dw, dh);
            surface.frame(&qh, ());
            surface.commit();
            app.frame_done = false;
            while !app.frame_done {
                q.blocking_dispatch(&mut app).unwrap();
            }
        }
    }
    println!("busy every {ms} ms");
    loop {
        surface.attach(Some(&buf), 0, 0);
        surface.damage_buffer(0, 0, w, h);
        surface.commit();
        conn.flush().unwrap();
        q.dispatch_pending(&mut app).unwrap();
        if let Some(g) = conn.prepare_read() {
            let _ = g.read();
        }
        q.dispatch_pending(&mut app).unwrap();
        std::thread::sleep(Duration::from_millis(ms));
    }
}
