// Bluetooth pairing agent: without one BlueZ cannot ask for a PIN or show a code, so keyboards, phones and
// older devices fail to pair. One default agent in the shell serves every Pair() (control centre, Settings,
// other apps) and incoming requests. D-Bus: org.bluez.Agent1 at AGENT_PATH, capability KeyboardDisplay.
// Event-driven: the thread sleeps on NameOwnerChanged and registers again when bluetoothd restarts.
use crate::gfx::{Canvas, Rgba};
use crate::sys::Msg;
use crate::text::{Style, Text};
use crate::theme::*;
use calloop::channel::Sender;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};
use zbus::zvariant::{ObjectPath, OwnedValue};

const AGENT_PATH: &str = "/org/mist/bluez/agent";

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Pin,                  // type the device's PIN (text)
    Passkey,              // type a number, up to 6 digits
    Confirm(String),      // is this code on the device too?
    Authorize,            // an incoming pairing without a code
    Service,              // a paired but untrusted device wants to connect
    Show(String),         // type this code on the device (keyboards)
}

pub struct Ask {
    pub path: String,
    pub name: String,
    pub kind: Kind,
    // Some(answer) = accepted, None = rejected
    pub reply: Option<mpsc::Sender<Option<String>>>,
}

pub enum Ev {
    Ask(Ask),
    // BlueZ gave up on the request (timeout, the device left)
    Cancel,
    // a shown code is no longer needed: the device paired
    Paired(String),
}

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.bluez.Error")]
pub enum Error {
    #[zbus(error)]
    ZBus(zbus::Error),
    Rejected(String),
}

struct Agent {
    tx: Sender<Msg>,
}

async fn alias(c: &zbus::Connection, path: &str) -> String {
    let r = c.call_method(Some("org.bluez"), path, Some("org.freedesktop.DBus.Properties"), "Get", &("org.bluez.Device1", "Alias")).await;
    r.ok().and_then(|m| m.body().deserialize::<OwnedValue>().ok()).and_then(|v| String::try_from(v).ok()).unwrap_or_else(|| path.rsplit('/').next().unwrap_or("").to_string())
}

impl Agent {
    // show the sheet and wait for its answer without blocking zbus' executor
    async fn ask(&self, c: &zbus::Connection, path: &ObjectPath<'_>, kind: Kind) -> Result<String, Error> {
        let (rtx, rrx) = mpsc::channel();
        let name = alias(c, path.as_str()).await;
        let _ = self.tx.send(Msg::BtAgent(Ev::Ask(Ask { path: path.to_string(), name, kind, reply: Some(rtx) })));
        loop {
            match rrx.try_recv() {
                Ok(Some(s)) => return Ok(s),
                Ok(None) | Err(mpsc::TryRecvError::Disconnected) => return Err(Error::Rejected("rejected".into())),
                Err(mpsc::TryRecvError::Empty) => async_io::Timer::after(Duration::from_millis(100)).await,
            };
        }
    }
    async fn show(&self, c: &zbus::Connection, path: &ObjectPath<'_>, code: String) {
        let name = alias(c, path.as_str()).await;
        let _ = self.tx.send(Msg::BtAgent(Ev::Ask(Ask { path: path.to_string(), name, kind: Kind::Show(code), reply: None })));
    }
}

#[zbus::interface(name = "org.bluez.Agent1")]
impl Agent {
    async fn request_pin_code(&self, #[zbus(connection)] c: &zbus::Connection, device: ObjectPath<'_>) -> Result<String, Error> {
        self.ask(c, &device, Kind::Pin).await
    }
    async fn request_passkey(&self, #[zbus(connection)] c: &zbus::Connection, device: ObjectPath<'_>) -> Result<u32, Error> {
        self.ask(c, &device, Kind::Passkey).await?.parse().map_err(|_| Error::Rejected("not a number".into()))
    }
    async fn request_confirmation(&self, #[zbus(connection)] c: &zbus::Connection, device: ObjectPath<'_>, passkey: u32) -> Result<(), Error> {
        self.ask(c, &device, Kind::Confirm(format!("{passkey:06}"))).await.map(|_| ())
    }
    async fn request_authorization(&self, #[zbus(connection)] c: &zbus::Connection, device: ObjectPath<'_>) -> Result<(), Error> {
        self.ask(c, &device, Kind::Authorize).await.map(|_| ())
    }
    async fn authorize_service(&self, #[zbus(connection)] c: &zbus::Connection, device: ObjectPath<'_>, _uuid: String) -> Result<(), Error> {
        self.ask(c, &device, Kind::Service).await.map(|_| ())
    }
    async fn display_pin_code(&self, #[zbus(connection)] c: &zbus::Connection, device: ObjectPath<'_>, pincode: String) {
        self.show(c, &device, pincode).await
    }
    async fn display_passkey(&self, #[zbus(connection)] c: &zbus::Connection, device: ObjectPath<'_>, passkey: u32, _entered: u16) {
        self.show(c, &device, format!("{passkey:06}")).await
    }
    fn cancel(&self) {
        let _ = self.tx.send(Msg::BtAgent(Ev::Cancel));
    }
    fn release(&self) {
        let _ = self.tx.send(Msg::BtAgent(Ev::Cancel));
    }
}

fn register(c: &zbus::blocking::Connection) -> zbus::Result<()> {
    let p = ObjectPath::try_from(AGENT_PATH)?;
    c.call_method(Some("org.bluez"), "/org/bluez", Some("org.bluez.AgentManager1"), "RegisterAgent", &(&p, "KeyboardDisplay"))?;
    c.call_method(Some("org.bluez"), "/org/bluez", Some("org.bluez.AgentManager1"), "RequestDefaultAgent", &(&p,))?;
    Ok(())
}

// serve the agent on `c` and keep it registered; returns only when the bus is gone
fn serve(c: zbus::blocking::Connection, tx: Sender<Msg>) -> zbus::Result<()> {
    c.object_server().at(AGENT_PATH, Agent { tx: tx.clone() })?;
    let dbus = zbus::blocking::fdo::DBusProxy::new(&c)?;
    // subscribed before the first attempt, so a bluetoothd that starts in between is not missed
    let owners = dbus.receive_name_owner_changed_with_args(&[(0, "org.bluez")])?;
    let attempt = |c: &zbus::blocking::Connection| {
        if let Err(e) = register(c) {
            eprintln!("bluetooth agent: {e}");
        }
    };
    if dbus.name_has_owner("org.bluez".try_into()?).unwrap_or(false) {
        attempt(&c);
    }
    for s in owners {
        if s.args()?.new_owner().is_some() {
            attempt(&c);
        } else {
            let _ = tx.send(Msg::BtAgent(Ev::Cancel));
        }
    }
    Ok(())
}

pub fn spawn(tx: Sender<Msg>) {
    let _ = std::thread::Builder::new().name("bt-agent".into()).stack_size(256 * 1024).spawn(move || {
        if let Err(e) = zbus::blocking::Connection::system().and_then(|c| serve(c, tx)) {
            eprintln!("bluetooth agent: {e}");
        }
    });
}

// a shown code has no "done" call from BlueZ: look at Paired while the sheet is up (90 s at most)
pub fn watch_paired(path: String, closed: Arc<AtomicBool>, tx: Sender<Msg>) {
    let _ = std::thread::Builder::new().name("bt-paired".into()).stack_size(256 * 1024).spawn(move || {
        let Ok(c) = zbus::blocking::Connection::system() else { return };
        let t0 = Instant::now();
        while !closed.load(Ordering::Relaxed) {
            let r = c.call_method(Some("org.bluez"), path.as_str(), Some("org.freedesktop.DBus.Properties"), "Get", &("org.bluez.Device1", "Paired"));
            let paired = r.ok().and_then(|m| m.body().deserialize::<OwnedValue>().ok()).and_then(|v| bool::try_from(v).ok());
            // None: the device is gone
            if paired != Some(false) || t0.elapsed() > Duration::from_secs(90) {
                let _ = tx.send(Msg::BtAgent(Ev::Paired(path)));
                return;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
}

// ------------------------------------------------------------------ the sheet
pub struct Sheet {
    pub req: Ask,
    pub typed: String,
    pub hover: Option<u8>, // 0 cancel, 1 ok
    pub hits: Vec<(f32, f32, f32, f32, u8)>,
    // set when the sheet goes away: stops watch_paired
    pub closed: Arc<AtomicBool>,
}

impl Drop for Sheet {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::Relaxed);
        // still unanswered = rejected
        if let Some(r) = self.req.reply.take() {
            let _ = r.send(None);
        }
    }
}

impl Sheet {
    pub fn new(req: Ask) -> Sheet {
        Sheet { req, typed: String::new(), hover: None, hits: Vec::new(), closed: Arc::new(AtomicBool::new(false)) }
    }
    pub fn input(&self) -> bool {
        matches!(self.req.kind, Kind::Pin | Kind::Passkey)
    }
    pub fn key_text(&mut self, s: &str) {
        for ch in s.chars() {
            let ok = match self.req.kind {
                Kind::Pin => !ch.is_control() && self.typed.chars().count() < 16,
                Kind::Passkey => ch.is_ascii_digit() && self.typed.len() < 6,
                _ => false,
            };
            if ok {
                self.typed.push(ch);
            }
        }
    }
    // true = answered, the sheet closes
    pub fn accept(&mut self) -> bool {
        if matches!(self.req.kind, Kind::Show(_)) || (self.input() && self.typed.is_empty()) {
            return false;
        }
        if let Some(r) = self.req.reply.take() {
            let _ = r.send(Some(std::mem::take(&mut self.typed)));
        }
        true
    }
    // the user said no; a shown code means a pairing we started or accepted: stop it
    pub fn cancel(&mut self) {
        if let Some(r) = self.req.reply.take() {
            let _ = r.send(None);
        } else if matches!(self.req.kind, Kind::Show(_)) {
            let path = self.req.path.clone();
            let _ = std::thread::Builder::new().name("bt-cancel".into()).spawn(move || {
                if let Ok(c) = zbus::blocking::Connection::system() {
                    let _ = c.call_method(Some("org.bluez"), path.as_str(), Some("org.bluez.Device1"), "CancelPairing", &());
                }
            });
        }
    }

    // the whole monitor: dim + the card in the middle
    pub fn paint(&mut self, c: &mut Canvas, t: &mut Text) {
        let (w, h) = (c.w(), c.h());
        c.clear();
        self.hits.clear();
        crate::desktop::rect(c, 0.0, 0.0, w, h, 0.0, Rgba(4.0 / 255.0, 7.0 / 255.0, 14.0 / 255.0, 0.42));
        let cw = 376.0;
        let title = Style::ui(15.0, 600.0);
        let body = Style::ui(12.5, 450.0);
        let big = Style::ui(30.0, 600.0);
        let (heading, hint, code) = match &self.req.kind {
            Kind::Pin => ("Parowanie Bluetooth", "Wpisz kod PIN urządzenia", None),
            Kind::Passkey => ("Parowanie Bluetooth", "Wpisz kod pokazany na urządzeniu", None),
            Kind::Confirm(k) => ("Parowanie Bluetooth", "Czy urządzenie pokazuje ten sam kod?", Some(k.clone())),
            Kind::Authorize => ("Parowanie Bluetooth", "To urządzenie chce się sparować", None),
            Kind::Service => ("Połączenie Bluetooth", "To urządzenie chce się połączyć", None),
            Kind::Show(k) => ("Parowanie Bluetooth", "Wpisz ten kod na urządzeniu i naciśnij Enter", Some(k.clone())),
        };
        let (lt, lb, lg) = (crate::desktop::line_h(t, &title), crate::desktop::line_h(t, &body), crate::desktop::line_h(t, &big));
        let mut col_h = 56.0 + 10.0 + lt + 10.0 + lb + 6.0 + lb;
        if code.is_some() {
            col_h += 14.0 + lg;
        }
        if self.input() {
            col_h += 14.0 + 38.0;
        }
        col_h += 24.0 + 34.0;
        let (cardw, cardh) = (440.0, col_h + 56.0);
        let (x0, y0) = (((w - cardw) / 2.0).round(), ((h - cardh) / 2.0).round());
        crate::glass::Glass { radius: 26.0, tint: 0.3 + 0.82 * 0.2, shine: 1.15, shadow_opacity: 0.2, rims: false, ..Default::default() }.paint(c, x0, y0, cardw, cardh);
        let cx = x0 + cardw / 2.0;
        let lx = x0 + 32.0;
        let mut y = y0 + 28.0;
        crate::desktop::circle(c, cx, y + 28.0, 28.0, FILL2);
        c.icon(t, cx, y + 28.0, "bluetooth", 26.0, T1);
        y += 56.0 + 10.0;
        let center = |c: &mut Canvas, t: &mut Text, y: f32, s: &str, st: &Style, col: Rgba| {
            let sw = t.width(s, st).min(cw);
            crate::desktop::text(c, t, (cx - sw / 2.0).round(), y, s, st, col, false, Some(cw));
        };
        center(c, t, y, heading, &title, T1);
        y += lt + 10.0;
        center(c, t, y, &self.req.name, &body, T1);
        y += lb + 6.0;
        center(c, t, y, hint, &body, T2);
        y += lb;
        if let Some(k) = &code {
            y += 14.0;
            center(c, t, y, k, &big, T1);
            y += lg;
        }
        if self.input() {
            y += 14.0;
            crate::desktop::rect(c, lx, y, cw, 38.0, 19.0, FILL);
            crate::desktop::border(c, lx, y, cw, 38.0, 19.0, 1.0, accent());
            let fs = Style::ui(14.0, 450.0);
            let fh = crate::desktop::line_h(t, &fs);
            let tw = if self.typed.is_empty() { 0.0 } else { crate::desktop::text(c, t, lx + 16.0, y + (38.0 - fh) / 2.0, &self.typed, &fs, T1, false, Some(cw - 32.0)) };
            crate::desktop::rect(c, lx + 16.0 + tw.min(cw - 32.0), y + 10.0, 1.0, 18.0, 0.0, T1);
            y += 38.0;
        }
        y += 24.0;
        let bs = Style::ui(13.5, 550.0);
        let bh = crate::desktop::line_h(t, &bs);
        // a shown code has only "cancel"
        let show = matches!(self.req.kind, Kind::Show(_));
        let b1 = if show { cx - 75.0 } else { cx - 5.0 - 150.0 };
        crate::desktop::rect(c, b1, y, 150.0, 34.0, 17.0, if self.hover == Some(0) { FILL2 } else { FILL });
        let w1 = t.width("Anuluj", &bs);
        crate::desktop::text(c, t, b1 + (150.0 - w1) / 2.0, y + (34.0 - bh) / 2.0, "Anuluj", &bs, T1, false, None);
        self.hits.push((b1, y, 150.0, 34.0, 0));
        if !show {
            let b2 = cx + 5.0;
            crate::desktop::rect(c, b2, y, 150.0, 34.0, 17.0, if self.hover == Some(1) { accent() } else { Rgba::hex("#409CFF") });
            let ok = if self.input() { "Paruj" } else { "Zezwól" };
            let os = Style::ui(13.5, 600.0);
            let w2 = t.width(ok, &os);
            crate::desktop::text(c, t, b2 + (150.0 - w2) / 2.0, y + (34.0 - bh) / 2.0, ok, &os, Rgba::hex("#0e1420"), false, None);
            self.hits.push((b2, y, 150.0, 34.0, 1));
        }
        crate::glass::Glass { radius: 26.0, rim_only: true, shine: 1.15, ..Default::default() }.paint(c, x0, y0, cardw, cardh);
    }
    pub fn hit(&self, x: f32, y: f32) -> Option<u8> {
        self.hits.iter().find(|h| x >= h.0 && x < h.0 + h.2 && y >= h.1 && y < h.1 + h.3).map(|h| h.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufRead;
    use std::sync::Mutex;

    struct Manager(Arc<Mutex<Vec<String>>>);
    #[zbus::interface(name = "org.bluez.AgentManager1")]
    impl Manager {
        fn register_agent(&self, _agent: ObjectPath<'_>, capability: String) {
            self.0.lock().unwrap().push(format!("register {capability}"));
        }
        fn request_default_agent(&self, _agent: ObjectPath<'_>) {
            self.0.lock().unwrap().push("default".into());
        }
    }

    struct Bus(std::process::Child, String);
    impl Drop for Bus {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    // a private bus, never the real system one
    fn bus() -> Option<Bus> {
        let mut ch = std::process::Command::new("dbus-daemon").args(["--session", "--nofork", "--print-address"]).stdout(std::process::Stdio::piped()).spawn().ok()?;
        let mut a = String::new();
        std::io::BufReader::new(ch.stdout.take()?).read_line(&mut a).ok()?;
        Some(Bus(ch, a.trim().to_string()))
    }
    fn connect(b: &Bus) -> zbus::blocking::Connection {
        zbus::blocking::connection::Builder::address(b.1.as_str()).unwrap().build().unwrap()
    }
    fn wait(f: impl Fn() -> bool) -> bool {
        (0..200).any(|_| {
            std::thread::sleep(Duration::from_millis(10));
            f()
        })
    }

    #[test]
    fn mock_bluez() {
        let Some(b) = bus() else { return eprintln!("skipped: no dbus-daemon") };
        let log = Arc::new(Mutex::new(Vec::new()));
        let agent = connect(&b);
        let name = agent.unique_name().unwrap().to_string();
        let (tx, rx) = calloop::channel::channel::<Msg>();
        let (ev_tx, ev) = mpsc::channel();
        std::thread::spawn(move || {
            let mut l = calloop::EventLoop::<()>::try_new().unwrap();
            l.handle()
                .insert_source(rx, move |e, _, _| {
                    if let calloop::channel::Event::Msg(Msg::BtAgent(e)) = e {
                        let _ = ev_tx.send(e);
                    }
                })
                .unwrap();
            let _ = l.run(None, &mut (), |_| {});
        });
        std::thread::spawn(move || serve(agent, tx));
        // bluetoothd starts after the agent: it registers on NameOwnerChanged
        std::thread::sleep(Duration::from_millis(200));
        let bluez = connect(&b);
        bluez.object_server().at("/org/bluez", Manager(log.clone())).unwrap();
        bluez.request_name("org.bluez").unwrap();
        assert!(wait(|| log.lock().unwrap().len() == 2), "{:?}", log.lock().unwrap());
        assert_eq!(*log.lock().unwrap(), ["register KeyboardDisplay", "default"]);

        let dev = ObjectPath::try_from("/org/bluez/hci0/dev_AA").unwrap();
        let call = |method: &'static str| {
            let (c, to, dev) = (bluez.clone(), name.clone(), dev.to_owned());
            std::thread::spawn(move || match method {
                "RequestConfirmation" => c.call_method(Some(to.as_str()), AGENT_PATH, Some("org.bluez.Agent1"), method, &(dev, 42u32)),
                _ => c.call_method(Some(to.as_str()), AGENT_PATH, Some("org.bluez.Agent1"), method, &(dev,)),
            })
        };
        let next = || match ev.recv_timeout(Duration::from_secs(2)) {
            Ok(Ev::Ask(a)) => Sheet::new(a),
            _ => panic!("no request"),
        };

        // PIN typed and accepted
        let h = call("RequestPinCode");
        let mut s = next();
        assert_eq!((s.req.kind.clone(), s.req.name.as_str()), (Kind::Pin, "dev_AA"));
        assert!(!s.accept(), "an empty PIN is not an answer");
        s.key_text("0000");
        assert!(s.accept());
        assert_eq!(h.join().unwrap().unwrap().body().deserialize::<String>().unwrap(), "0000");

        // a passkey takes digits only
        let h = call("RequestPasskey");
        let mut s = next();
        s.key_text("12a34567");
        assert_eq!(s.typed, "123456");
        assert!(s.accept());
        assert_eq!(h.join().unwrap().unwrap().body().deserialize::<u32>().unwrap(), 123456);

        // confirmation: zero padded, a dropped sheet rejects with BlueZ's error name
        let h = call("RequestConfirmation");
        let s = next();
        assert_eq!(s.req.kind, Kind::Confirm("000042".into()));
        drop(s);
        let e = h.join().unwrap().unwrap_err().to_string();
        assert!(e.contains("org.bluez.Error.Rejected"), "{e}");

        // Cancel arrives while a request is still waiting
        let h = call("RequestAuthorization");
        let s = next();
        bluez.call_method(Some(name.as_str()), AGENT_PATH, Some("org.bluez.Agent1"), "Cancel", &()).unwrap();
        assert!(matches!(ev.recv_timeout(Duration::from_secs(2)), Ok(Ev::Cancel)));
        drop(s);
        assert!(h.join().unwrap().is_err());
    }

    // BT_PNG=dir cargo test -p mist-ui btagent::tests::png
    #[test]
    fn png() {
        let Ok(dir) = std::env::var("BT_PNG") else { return };
        let mut t = Text::new();
        for (n, kind) in [("pin", Kind::Pin), ("confirm", Kind::Confirm("004217".into())), ("show", Kind::Show("815302".into()))] {
            let mut s = Sheet::new(Ask { path: String::new(), name: "Keychron K3".into(), kind, reply: None });
            s.key_text("0000");
            let mut c = Canvas::new(800, 520);
            s.paint(&mut c, &mut t);
            c.pm.save_png(format!("{dir}/bt-{n}.png")).unwrap();
        }
    }
}
