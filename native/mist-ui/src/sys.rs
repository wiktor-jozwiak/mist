// Data sources of mist-ui, each on its own thread, all event driven (no polling): Hyprland's event
// socket, NetworkManager and BlueZ over D-Bus, `pactl subscribe` for the default sink, inotify on the
// state files Quickshell still writes (phone, open popup, Do Not Disturb), `mistd stats` for CPU / RAM / net.
// Every change becomes one Msg on the main loop's channel.
use calloop::channel::Sender;
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Debug, Clone, Default)]
pub struct Win {
    pub class: String,
    pub title: String,
    pub monitor: i64,
}

#[derive(Debug, Clone, Default)]
pub struct Client {
    pub address: String,
    pub class: String,
    pub title: String,
    pub ws_name: String,
    pub ws_id: i64,
    pub focus: i64, // focusHistoryID, 0 = the active window
    pub fullscreen: i64,
    pub rect: (i64, i64, i64, i64), // at + size, global layout px
    pub pid: i32,                   // -1 when the compositor does not know it
    pub hung: bool,                 // no pong to the compositor's ping (mist-comp hang.rs)
}

#[derive(Debug, Clone, Default)]
pub struct Hypr {
    pub clients: Vec<Client>,
    pub focused_ws: i64,
    pub active: Option<Win>,
    pub monitors: Vec<(i64, String, i64)>, // id, name, active workspace id
    pub mon_pos: Vec<(String, i64, i64)>,  // name, x, y
    pub ws_windows: Vec<(i64, i64)>,       // workspace id, window count
}

pub enum Msg {
    Hypr(Hypr),
    Net(String),
    Bt(bool, Option<Option<f32>>),
    Volume(f32, bool),
    Stats(i32, f32, f32, f64),
    Phone(Option<crate::bar::Phone>),
    Ui(String, String),
    Dnd(bool),
    Tray(Vec<crate::tray::Item>),
    Pins,
    Ipc(crate::ipc::Request),
    Note(crate::notif::Note),
    Phone2(Option<Value>),
    Players(Vec<crate::media::Player>),
    Data(String, Value),
    HyprEv(String, String),
    // the cursor while a window is dragged (snap.rs)
    Cursor(f32, f32),
    Audio(Audio),
    BtDevs(Vec<BtDev>),
    Profile(String),
    Battery(Option<Bat>),
    // the accent taken from the wallpaper changed (theme::wall_accent_update)
    Accent,
    Sys(Value),
    NmLine(String),
    Wall(String, String),
    Lock,
    /// D-Bus idle inhibitors alive (idle::screensaver)
    IdleInhibit(u32),
    IdleCfg,
    ConfErr(String, String), // a file in ~/.config/mist that is not JSON: its name, where it breaks ("" = it is fine)
    Polkit(crate::polkit::Ev),
    BtAgent(crate::btagent::Ev),
    Shot(String),
    // the screen frozen for a region screenshot: the picture, the monitor, copy to the clipboard
    ShotFrozen(String, String, bool),
    // a window thumbnail for the dock's window picker (wincap.rs): address, image
    WinThumb(String, tiny_skia::Pixmap),
    // mistd has drawn an icon tile the dock asked for
    Tile,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Audio {
    pub sink: String,
    pub sink_desc: String,
    pub vol: f32,
    pub mute: bool,
    pub source: String,
    pub src_desc: String,
    pub src_vol: f32,
    pub src_mute: bool,
    pub mic_users: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BtDev {
    pub address: String,
    pub name: String,
    pub connected: bool,
    pub battery: Option<f32>,
}

fn spawn<F: FnOnce() + Send + 'static>(name: &str, f: F) {
    let _ = std::thread::Builder::new().name(name.into()).stack_size(256 * 1024).spawn(f);
}

// ------------------------------------------------------------------ Hyprland
fn hypr_dir() -> String {
    format!("{}/hypr/{}", std::env::var("XDG_RUNTIME_DIR").unwrap_or_default(), std::env::var("HYPRLAND_INSTANCE_SIGNATURE").unwrap_or_default())
}
pub fn hypr_request(cmd: &str) -> Option<Value> {
    let mut s = UnixStream::connect(format!("{}/.socket.sock", hypr_dir())).ok()?;
    s.write_all(cmd.as_bytes()).ok()?;
    let mut out = String::new();
    s.read_to_string(&mut out).ok()?;
    serde_json::from_str(&out).ok()
}
// `hyprctl eval <lua>` without the process: the same request straight on the socket (Hyprland and mist-comp
// both take it); blocks until the compositor answers, so call it off the UI thread or use hypr_eval
pub fn hypr_eval_sync(lua: &str) -> Option<String> {
    let mut s = UnixStream::connect(format!("{}/.socket.sock", hypr_dir())).ok()?;
    let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
    s.write_all(format!("eval {lua}").as_bytes()).ok()?;
    let mut out = String::new();
    s.read_to_string(&mut out).ok()?;
    Some(out)
}
pub fn hypr_eval(lua: &str) {
    let lua = lua.to_string();
    let _ = std::thread::Builder::new().name("hypr-eval".into()).stack_size(64 * 1024).spawn(move || {
        let _ = hypr_eval_sync(&lua);
    });
}
pub fn hypr_now() -> Hypr {
    hypr_state()
}
fn hypr_state() -> Hypr {
    let mut h = Hypr::default();
    if let Some(a) = hypr_request("j/activewindow") {
        if a.get("address").is_some() {
            h.active = Some(Win {
                class: a["class"].as_str().unwrap_or("").into(),
                title: a["title"].as_str().unwrap_or("").into(),
                monitor: a["monitor"].as_i64().unwrap_or(-1),
            });
        }
    }
    if let Some(Value::Array(ms)) = hypr_request("j/monitors") {
        for m in ms {
            h.monitors.push((m["id"].as_i64().unwrap_or(0), m["name"].as_str().unwrap_or("").into(), m["activeWorkspace"]["id"].as_i64().unwrap_or(0)));
            h.mon_pos.push((m["name"].as_str().unwrap_or("").into(), m["x"].as_i64().unwrap_or(0), m["y"].as_i64().unwrap_or(0)));
        }
    }
    if let Some(Value::Array(cs)) = hypr_request("j/clients") {
        for c in cs {
            if c["mapped"].as_bool() == Some(false) {
                continue;
            }
            h.clients.push(Client {
                address: c["address"].as_str().unwrap_or("").into(),
                class: c["class"].as_str().unwrap_or("").into(),
                title: c["title"].as_str().unwrap_or("").into(),
                ws_name: c["workspace"]["name"].as_str().unwrap_or("").into(),
                ws_id: c["workspace"]["id"].as_i64().unwrap_or(0),
                focus: c["focusHistoryID"].as_i64().unwrap_or(99),
                fullscreen: c["fullscreen"].as_i64().unwrap_or(0),
                pid: c["pid"].as_i64().unwrap_or(-1) as i32,
                hung: c["notResponding"].as_bool().unwrap_or(false),
                rect: {
                    let v = |k: &str, i: usize| c[k][i].as_i64().unwrap_or(0);
                    (v("at", 0), v("at", 1), v("size", 0), v("size", 1))
                },
            });
        }
    }
    if let Some(a) = hypr_request("j/activeworkspace") {
        h.focused_ws = a["id"].as_i64().unwrap_or(1);
    }
    if let Some(Value::Array(ws)) = hypr_request("j/workspaces") {
        for w in ws {
            h.ws_windows.push((w["id"].as_i64().unwrap_or(0), w["windows"].as_i64().unwrap_or(0)));
        }
    }
    h
}
// windowtitlev2 data "ADDR,TITLE": the new title into the state; false when it changed nothing we know
fn patch_title(h: &mut Hypr, data: &str) -> bool {
    let (addr, title) = data.split_once(',').unwrap_or((data, ""));
    let addr = format!("0x{}", addr.trim_start_matches("0x"));
    let Some(c) = h.clients.iter_mut().find(|c| c.address == addr) else { return false };
    if c.title == title {
        return false;
    }
    c.title = title.into();
    if c.focus == 0 {
        if let Some(a) = &mut h.active {
            a.title = title.into();
        }
    }
    true
}

#[cfg(test)]
mod title_tests {
    use super::*;
    #[test]
    fn a_title_change_patches_the_client_and_the_active_window() {
        let mut h = Hypr::default();
        h.clients.push(Client { address: "0x55aa".into(), title: "old".into(), focus: 0, ..Default::default() });
        h.clients.push(Client { address: "0x66bb".into(), title: "other".into(), focus: 1, ..Default::default() });
        h.active = Some(Win { title: "old".into(), ..Default::default() });
        assert!(patch_title(&mut h, "55aa,new, with a comma"));
        assert_eq!(h.clients[0].title, "new, with a comma");
        assert_eq!(h.active.as_ref().unwrap().title, "new, with a comma");
        assert!(!patch_title(&mut h, "55aa,new, with a comma"), "same title again: nothing to send");
        assert!(patch_title(&mut h, "66bb,x"));
        assert_eq!(h.active.as_ref().unwrap().title, "new, with a comma", "not the active window");
        assert!(!patch_title(&mut h, "77cc,unknown"));
    }
}

pub fn hyprland(tx: Sender<Msg>) {
    spawn("hypr", move || loop {
        let mut last = hypr_state();
        let _ = tx.send(Msg::Hypr(last.clone()));
        let Ok(s) = UnixStream::connect(format!("{}/.socket2.sock", hypr_dir())) else {
            // another compositor (no instance signature): its socket will never appear, nothing to retry
            if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_none_or(|v| v.is_empty()) {
                return;
            }
            std::thread::sleep(Duration::from_secs(2));
            continue;
        };
        let mut r = BufReader::new(s);
        let mut line = String::new();
        loop {
            line.clear();
            if r.read_line(&mut line).unwrap_or(0) == 0 {
                break;
            }
            let ev = line.split(">>").next().unwrap_or("");
            if matches!(ev, "activelayout" | "screencast" | "fullscreen" | "submap" | "urgent" | "activespecial" | "configreloaded" | "monitoraddedv2" | "monitorremovedv2" | "pin" | "mistdrag" | "mistsnap" | "mistcover" | "mistlock") {
                let data = line.trim_end().splitn(2, ">>").nth(1).unwrap_or("").to_string();
                let _ = tx.send(Msg::HyprEv(ev.to_string(), data));
            }
            // an app asks to minimize (xdg set_minimized, Zen's yellow dot): park it on special:minimized
            if ev == "minimized" {
                if let Some(d) = line.trim_end().split(">>").nth(1) {
                    if d.ends_with(",1") {
                        let a = d.split(',').next().unwrap_or("");
                        let a = if a.starts_with("0x") { a.to_string() } else { format!("0x{a}") };
                        let _ = hypr_eval_sync(&format!("MistMinimize('{a}')"));
                    }
                }
            }
            // a title changed (browsers and terminals do it often): patch the last state instead of 5 requests
            if ev == "windowtitlev2" {
                if patch_title(&mut last, line.trim_end().splitn(2, ">>").nth(1).unwrap_or("")) {
                    let _ = tx.send(Msg::Hypr(last.clone()));
                }
                continue;
            }
            if matches!(ev, "activewindow" | "minimized" | "changefloatingmode" | "urgent" | "fullscreen" | "workspacev2" | "focusedmonv2" | "openwindow" | "closewindow" | "movewindowv2" | "mistnotresponding"
                | "createworkspacev2" | "destroyworkspacev2" | "moveworkspacev2" | "monitoraddedv2" | "monitorremovedv2" | "activespecialv2")
            {
                // coalesce bursts (a workspace switch sends several events)
                std::thread::sleep(Duration::from_millis(15));
                last = hypr_state();
                let _ = tx.send(Msg::Hypr(last.clone()));
            }
        }
    });
}

// ------------------------------------------------------------------ NetworkManager
pub fn network(tx: Sender<Msg>) {
    spawn("net", move || {
        let Ok(c) = zbus::blocking::Connection::system() else { return };
        let get = || -> String {
            let t: String = c
                .call_method(Some("org.freedesktop.NetworkManager"), "/org/freedesktop/NetworkManager", Some("org.freedesktop.DBus.Properties"), "Get", &("org.freedesktop.NetworkManager", "PrimaryConnectionType"))
                .ok()
                .and_then(|m| m.body().deserialize::<zbus::zvariant::OwnedValue>().ok())
                .and_then(|v| String::try_from(v).ok())
                .unwrap_or_default();
            if t.contains("ethernet") { "ethernet".into() } else if t.contains("wireless") { "wifi".into() } else if t.is_empty() { "none".into() } else { "ethernet".into() }
        };
        let _ = tx.send(Msg::Net(get()));
        let rule = "type='signal',sender='org.freedesktop.NetworkManager',interface='org.freedesktop.DBus.Properties',member='PropertiesChanged',path='/org/freedesktop/NetworkManager'";
        let _ = c.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "AddMatch", &(rule,));
        let mut last = String::new();
        for m in zbus::blocking::MessageIterator::from(&c) {
            let Ok(m) = m else { continue };
            if m.header().member().map(|x| x.as_str()) != Some("PropertiesChanged") {
                continue;
            }
            let n = get();
            if n != last {
                last = n.clone();
                let _ = tx.send(Msg::Net(n));
            }
        }
    });
}

// ------------------------------------------------------------------ BlueZ
pub fn bluetooth(tx: Sender<Msg>) {
    spawn("bt", move || {
        let Ok(c) = zbus::blocking::Connection::system() else { return };
        type Props = std::collections::HashMap<String, zbus::zvariant::OwnedValue>;
        type Objs = std::collections::HashMap<zbus::zvariant::OwnedObjectPath, std::collections::HashMap<String, Props>>;
        let devs = || -> Vec<BtDev> {
            let Ok(m) = c.call_method(Some("org.bluez"), "/", Some("org.freedesktop.DBus.ObjectManager"), "GetManagedObjects", &()) else { return Vec::new() };
            let Ok(objs) = m.body().deserialize::<Objs>() else { return Vec::new() };
            let mut v: Vec<BtDev> = objs.values().filter_map(|i| {
                let d = i.get("org.bluez.Device1")?;
                let st = |k: &str| d.get(k).and_then(|v| String::try_from(v.clone()).ok()).unwrap_or_default();
                Some(BtDev {
                    address: st("Address"),
                    name: [st("Alias"), st("Name")].into_iter().find(|x| !x.is_empty()).unwrap_or_default(),
                    connected: d.get("Connected").and_then(|v| bool::try_from(v.clone()).ok()).unwrap_or(false),
                    battery: i.get("org.bluez.Battery1").and_then(|p| p.get("Percentage")).and_then(|v| u8::try_from(v.clone()).ok()).map(|v| v as f32 / 100.0),
                })
            }).collect();
            v.sort_by(|a, b| a.address.cmp(&b.address));
            v
        };
        let get = || -> (bool, Option<Option<f32>>) {
            let Ok(m) = c.call_method(Some("org.bluez"), "/", Some("org.freedesktop.DBus.ObjectManager"), "GetManagedObjects", &()) else { return (false, None) };
            let Ok(objs) = m.body().deserialize::<Objs>() else { return (false, None) };
            let b = |p: &Props, k: &str| p.get(k).and_then(|v| bool::try_from(v).ok()).unwrap_or(false);
            let on = objs.values().any(|i| i.get("org.bluez.Adapter1").map(|p| b(p, "Powered")).unwrap_or(false));
            let dev = objs.values().find(|i| i.get("org.bluez.Device1").map(|p| b(p, "Connected")).unwrap_or(false)).map(|i| {
                i.get("org.bluez.Battery1").and_then(|p| p.get("Percentage")).and_then(|v| u8::try_from(v).ok()).map(|v| v as f32 / 100.0)
            });
            (on, dev)
        };
        let mut last = get();
        let _ = tx.send(Msg::Bt(last.0, last.1));
        let _ = tx.send(Msg::BtDevs(devs()));
        let rule = "type='signal',sender='org.bluez'";
        let _ = c.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "AddMatch", &(rule,));
        for m in zbus::blocking::MessageIterator::from(&c) {
            if m.is_err() {
                continue;
            }
            // most signals (signal strength, a scan) change neither
            let now = get();
            if now != last {
                last = now;
                let _ = tx.send(Msg::Bt(now.0, now.1));
            }
            let _ = tx.send(Msg::BtDevs(devs()));
        }
    });
}

// ------------------------------------------------------------------ default devices + capture streams (pactl json)
fn pactl_json(args: &[&str]) -> Value {
    Command::new("pactl").arg("-f").arg("json").args(args).output().ok().and_then(|o| serde_json::from_slice(&o.stdout).ok()).unwrap_or(Value::Null)
}
fn vol_of(d: &Value) -> f32 {
    d["volume"].as_object().and_then(|m| m.values().next()).and_then(|c| c["value"].as_f64()).map(|v| (v / 65536.0) as f32).unwrap_or(0.0)
}
fn update_sink(a: &mut Audio) {
    if let Value::Array(s) = pactl_json(&["list", "sinks"]) {
        if let Some(d) = s.iter().find(|d| d["name"].as_str() == Some(&a.sink)) {
            a.sink_desc = d["description"].as_str().unwrap_or("").into();
            a.vol = vol_of(d);
            a.mute = d["mute"].as_bool().unwrap_or(false);
        }
    }
}
fn update_source(a: &mut Audio) {
    if let Value::Array(s) = pactl_json(&["list", "sources"]) {
        if let Some(d) = s.iter().find(|d| d["name"].as_str() == Some(&a.source)) {
            a.src_desc = d["description"].as_str().unwrap_or("").into();
            a.src_vol = vol_of(d);
            a.src_mute = d["mute"].as_bool().unwrap_or(false);
        }
    }
}
fn update_mic_users(a: &mut Audio) {
    let mut monitor_ids = Vec::new();
    if let Value::Array(s) = pactl_json(&["list", "sources"]) {
        for d in &s {
            if d["monitor_of_sink"].is_string() || d["name"].as_str().map(|n| n.ends_with(".monitor")).unwrap_or(false) {
                monitor_ids.push(d["index"].as_i64().unwrap_or(-1));
            }
        }
    }
    if let Value::Array(o) = pactl_json(&["list", "source-outputs"]) {
        a.mic_users.clear();
        for so in o {
            if monitor_ids.contains(&so["source"].as_i64().unwrap_or(-2)) {
                continue;
            }
            let p = &so["properties"];
            if p["node.name"].as_str().map(|n| n.starts_with("mist_eq")).unwrap_or(false) {
                continue;
            }
            let n = [p["application.name"].as_str(), p["node.description"].as_str(), p["media.name"].as_str()].into_iter().flatten().find(|x| !x.is_empty()).unwrap_or("").to_string();
            if !n.is_empty() && !a.mic_users.contains(&n) {
                a.mic_users.push(n);
            }
        }
    }
}
pub fn audio_state() -> Audio {
    let mut a = Audio::default();
    let info = pactl_json(&["info"]);
    a.sink = info["default_sink_name"].as_str().unwrap_or("").into();
    a.source = info["default_source_name"].as_str().unwrap_or("").into();
    update_sink(&mut a);
    update_source(&mut a);
    update_mic_users(&mut a);
    a
}
// ------------------------------------------------------------------ default sink volume (PipeWire via pactl)
fn volume() -> (f32, bool) {
    let out = Command::new("wpctl").args(["get-volume", "@DEFAULT_AUDIO_SINK@"]).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    // "Volume: 0.50 [MUTED]"
    let v = out.split_whitespace().nth(1).and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0);
    (v, out.contains("MUTED"))
}
pub fn audio(tx: Sender<Msg>) {
    // no sound server: `pactl subscribe` ends at once; asked again after 2 s, then ever more rarely (30 s at most)
    let mut wait = 1;
    spawn("audio", move || loop {
        let began = std::time::Instant::now();
        let (v, m) = volume();
        let _ = tx.send(Msg::Volume(v, m));
        let mut a = audio_state();
        let _ = tx.send(Msg::Audio(a.clone()));
        use std::os::unix::process::CommandExt;
        let mut c = Command::new("pactl");
        c.arg("subscribe").stdout(Stdio::piped()).stderr(Stdio::null());
        // without it every mist-ui restart left an orphaned `pactl subscribe`; at 64 of them pipewire-pulse
        // refuses new clients and apps lose sound
        unsafe {
            c.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
                Ok(())
            });
        }
        let Ok(mut ch) = c.spawn() else { return };
        let r = BufReader::new(ch.stdout.take().unwrap());
        // the lines come through a channel, so a burst (a browser stream starts, moves, changes volume: a dozen
        // events) is gathered for up to 300 ms and pactl is asked once per kind, not once per line
        let (ltx, lrx) = std::sync::mpsc::channel::<String>();
        let _ = std::thread::Builder::new().name("audio-ev".into()).stack_size(64 * 1024).spawn(move || {
            for l in r.lines().map_while(Result::ok) {
                if ltx.send(l).is_err() {
                    break;
                }
            }
        });
        let mut last = (v, m);
        while let Ok(first) = lrx.recv() {
            let mut lines = vec![first];
            let until = std::time::Instant::now() + Duration::from_millis(300);
            while let Some(left) = until.checked_duration_since(std::time::Instant::now()) {
                match lrx.recv_timeout(left.min(Duration::from_millis(60))) {
                    Ok(l) => lines.push(l),
                    Err(_) => break,
                }
            }
            let has = |k: &str| lines.iter().any(|l| l.contains(k));
            let (is_sink, is_source, is_source_output, is_server) = (has("on sink #"), has("on source #"), has("on source-output"), has("on server"));
            if is_sink || is_source || is_source_output || is_server {
                let before = a.clone();
                if is_server {
                    a = audio_state();
                } else {
                    if is_sink {
                        update_sink(&mut a);
                    }
                    if is_source {
                        update_source(&mut a);
                    }
                    if is_source_output {
                        update_mic_users(&mut a);
                    }
                }
                let now = (a.vol, a.mute);
                if now != last {
                    last = now;
                    let _ = tx.send(Msg::Volume(now.0, now.1));
                }
                // the same state again (a stream event that changed nothing shown) is not sent
                if a != before {
                    let _ = tx.send(Msg::Audio(a.clone()));
                }
            }
        }
        let _ = ch.wait();
        wait = if began.elapsed().as_secs() >= 5 { 2 } else { (wait * 2).min(30) };
        std::thread::sleep(Duration::from_secs(wait));
    });
}

// ------------------------------------------------------------------ inlined stats (was mistd stats)
fn stats_cpu() -> Option<(u64, u64)> {
    let s = std::fs::read_to_string("/proc/stat").ok()?;
    let v: Vec<u64> = s.lines().next()?.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
    if v.len() < 5 {
        return None;
    }
    Some((v.iter().sum(), v[3] + v[4]))
}

fn stats_mem() -> (f64, f64) {
    let s = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let (mut tot, mut avail) = (0.0, 0.0);
    for l in s.lines() {
        let mut it = l.split_whitespace();
        match (it.next(), it.next().and_then(|v| v.parse::<f64>().ok())) {
            (Some("MemTotal:"), Some(v)) => tot = v,
            (Some("MemAvailable:"), Some(v)) => avail = v,
            _ => {}
        }
    }
    (tot - avail, tot)
}

fn stats_net() -> (u64, u64) {
    let s = std::fs::read_to_string("/proc/net/dev").unwrap_or_default();
    let (mut rx, mut tx) = (0, 0);
    for l in s.lines().skip(2) {
        let Some((name, rest)) = l.split_once(':') else { continue };
        let n = name.trim();
        if n == "lo" || n.starts_with("docker") || n.starts_with("veth") || n.starts_with("br-") {
            continue;
        }
        let f: Vec<u64> = rest.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        if f.len() > 8 {
            rx += f[0];
            tx += f[8];
        }
    }
    (rx, tx)
}

fn stats_round_rate(b: f64) -> f64 {
    if b < 1024.0 {
        b.round()
    } else if b < 1048576.0 {
        (b / 102.4).round() * 102.4
    } else {
        (b / 104857.6).round() * 104857.6
    }
}

// the screens are off (idle manager): nobody can see the CPU figure, the system card or the music card's
// progress, so the two-second sampler sleeps until they come back
static SCREENS_OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static STATS_THREAD: std::sync::OnceLock<std::thread::Thread> = std::sync::OnceLock::new();
pub fn screens_off(off: bool) {
    SCREENS_OFF.store(off, std::sync::atomic::Ordering::Relaxed);
    if !off {
        if let Some(t) = STATS_THREAD.get() {
            t.unpark();
        }
    }
}

pub fn stats(tx: Sender<Msg>) {
    spawn("stats", move || {
        let _ = STATS_THREAD.set(std::thread::current());
        let mut pc = stats_cpu();
        let mut pn = (stats_net(), std::time::Instant::now());
        let mut last = (0i32, 0.0f32, 0.0f32, 0.0f64);
        loop {
            std::thread::sleep(Duration::from_secs(2));
            if SCREENS_OFF.load(std::sync::atomic::Ordering::Relaxed) {
                while SCREENS_OFF.load(std::sync::atomic::Ordering::Relaxed) {
                    std::thread::park(); // woken by screens_off(false); a spurious wake-up re-checks
                }
                // the counters moved while nobody looked: start the next interval from now
                pc = stats_cpu();
                pn = (stats_net(), std::time::Instant::now());
                continue;
            }
            let c = stats_cpu();
            let pct = match (pc, c) {
                (Some((t0, i0)), Some((t1, i1))) if t1 > t0 => (100.0 * (1.0 - (i1 - i0) as f64 / (t1 - t0) as f64)).round() as i32,
                _ => 0,
            };
            pc = c;
            let (used, tot) = stats_mem();
            let (n, t) = (stats_net(), std::time::Instant::now());
            let dt = t.duration_since(pn.1).as_secs_f64().max(0.1);
            let rx = stats_round_rate(n.0.saturating_sub(pn.0 .0) as f64 / dt);
            pn = (n, t);
            let cur = (pct, (used / 1048576.0) as f32, (tot / 1048576.0) as f32, rx);
            if cur != last {
                let _ = tx.send(Msg::Stats(cur.0, cur.1, cur.2, cur.3));
                last = cur;
            }
        }
    });
}

// ------------------------------------------------------------------ state files written by Quickshell (inotify)
// where a configuration file stops being JSON ("wiersz 12, kolumna 3"), None when it parses. Every reader
// falls back to defaults on a broken file, so without this a typo silently resets a whole page of settings.
pub fn conf_error(text: &str) -> Option<String> {
    serde_json::from_str::<Value>(text).err().map(|e| format!("wiersz {}, kolumna {}", e.line(), e.column()))
}

// a field of settings.json whose value no reader understands ("pole theme: nieznana wartość nrod"); the reader
// then uses its default, which looks like the setting was ignored. Only fields with a closed set of values.
pub fn conf_field(v: &Value) -> Option<String> {
    let hex = |s: &str| s.len() == 7 && s.starts_with('#') && u32::from_str_radix(&s[1..], 16).is_ok();
    let ok = |k: &str, x: &Value| match (k, x.as_str()) {
        ("theme", Some(s)) => crate::theme::theme_known(s),
        ("accent", Some(s)) => s == "wallpaper" || hex(s),
        ("lang", Some(s)) => s == "auto" || crate::i18n::LANGS.iter().any(|l| l.0 == s),
        ("contrast", Some(s)) => s == "high" || s == "normal",
        ("motion", Some(s)) => s == "reduced" || s == "normal",
        _ => false,
    };
    ["theme", "accent", "lang", "contrast", "motion"].into_iter().find(|k| !v[*k].is_null() && !ok(k, &v[*k])).map(|k| {
        let shown = v[k].as_str().map(String::from).unwrap_or_else(|| v[k].to_string());
        format!("pole {k}: nieznana wartość {}", shown.chars().take(24).collect::<String>())
    })
}

fn read_json(p: &str) -> Value {
    std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null)
}
pub fn state_files(tx: Sender<Msg>) {
    spawn("state", move || {
        let run = format!("{}/mist", std::env::var("XDG_RUNTIME_DIR").unwrap_or_default());
        let st = format!("{}/.local/state/mist", std::env::var("HOME").unwrap_or_default());
        let cfg = format!("{}/.config/mist", std::env::var("HOME").unwrap_or_default());
        let _ = std::fs::create_dir_all(&run);
        let send_all = |which: &str| {
            if which.is_empty() || which == "phone.json" {
                let p = read_json(&format!("{run}/phone.json"));
                let ph = if p["online"].as_bool().unwrap_or(false) || p["pair"].as_bool().unwrap_or(false) {
                    Some(crate::bar::Phone { pair: p["pair"].as_bool().unwrap_or(false), charging: p["charging"].as_bool().unwrap_or(false), battery: p["battery"].as_i64().unwrap_or(-1) as i32 })
                } else {
                    None
                };
                let _ = tx.send(Msg::Phone(ph));
            }
            if which.is_empty() || which == "ui.json" {
                let u = read_json(&format!("{run}/ui.json"));
                let _ = tx.send(Msg::Ui(u["popup"].as_str().unwrap_or("").into(), u["screen"].as_str().unwrap_or("").into()));
            }
            if which.is_empty() || which == "notifications.json" {
                // only "dnd" matters; the file also holds the history
                let n = read_json(&format!("{st}/notifications.json"));
                let _ = tx.send(Msg::Dnd(n["dnd"].as_bool().unwrap_or(false)));
            }
            if which.is_empty() || which == "wallpaper.json" {
                let (live, image) = crate::wall::Wall::read_cfg();
                let _ = tx.send(Msg::Wall(live, image));
            }
        };
        send_all("");
        let check = |name: &str| {
            if !name.ends_with(".json") {
                return;
            }
            let Ok(text) = std::fs::read_to_string(format!("{cfg}/{name}")) else { return };
            let at = conf_error(&text).or_else(|| if name == "settings.json" { serde_json::from_str::<Value>(&text).ok().and_then(|v| conf_field(&v)) } else { None });
            // "" = the file is fine (again): its notice, if one is up, goes
            let _ = tx.send(Msg::ConfErr(name.into(), at.unwrap_or_default()));
        };
        for e in std::fs::read_dir(&cfg).into_iter().flatten().flatten() {
            check(&e.file_name().to_string_lossy());
        }
        unsafe {
            let fd = libc::inotify_init1(libc::IN_CLOEXEC);
            for d in [&run, &st, &cfg] {
                let c = std::ffi::CString::new(d.as_str()).unwrap();
                libc::inotify_add_watch(fd, c.as_ptr(), libc::IN_CLOSE_WRITE | libc::IN_MOVED_TO);
            }
            let mut buf = [0u8; 4096];
            loop {
                let n = libc::read(fd, buf.as_mut_ptr() as *mut libc::c_void, buf.len());
                if n <= 0 {
                    std::thread::sleep(Duration::from_secs(1));
                    continue;
                }
                let mut i = 0usize;
                while i < n as usize {
                    let ev = &*(buf.as_ptr().add(i) as *const libc::inotify_event);
                    let name_len = ev.len as usize;
                    let name = std::ffi::CStr::from_ptr(buf.as_ptr().add(i + std::mem::size_of::<libc::inotify_event>()) as *const libc::c_char).to_string_lossy().to_string();
                    if matches!(name.as_str(), "phone.json" | "ui.json" | "notifications.json" | "wallpaper.json") {
                        send_all(&name);
                    } else if name == "idle.json" {
                        let _ = tx.send(Msg::IdleCfg);
                    } else if name == "apps.json" {
                        let _ = tx.send(Msg::Pins);
                    }
                    // the same name may be written in the state or runtime directory: only the file in
                    // ~/.config/mist is read
                    check(&name);
                    i += std::mem::size_of::<libc::inotify_event>() + name_len;
                }
            }
        }
    });
}

// ------------------------------------------------------------------ power profile (power-profiles-daemon)
pub fn power_profile(tx: Sender<Msg>) {
    spawn("profile", move || {
        let Ok(c) = zbus::blocking::Connection::system() else { return };
        let get = || -> String {
            c.call_method(Some("net.hadess.PowerProfiles"), "/net/hadess/PowerProfiles", Some("org.freedesktop.DBus.Properties"), "Get", &("net.hadess.PowerProfiles", "ActiveProfile"))
                .ok()
                .and_then(|m| m.body().deserialize::<zbus::zvariant::OwnedValue>().ok())
                .and_then(|v| String::try_from(v).ok())
                .unwrap_or_default()
        };
        let mut last = get();
        let _ = tx.send(Msg::Profile(last.clone()));
        let rule = "type='signal',sender='net.hadess.PowerProfiles',member='PropertiesChanged'";
        let _ = c.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "AddMatch", &(rule,));
        // only the signal: the replies to get()'s own calls come through here too (a reply, a get(), a reply...)
        for m in zbus::blocking::MessageIterator::from(&c) {
            let Ok(m) = m else { continue };
            let h = m.header();
            if h.message_type() != zbus::message::Type::Signal || h.member().map(|x| x.as_str()) != Some("PropertiesChanged") {
                continue;
            }
            let p = get();
            if p != last {
                last = p.clone();
                let _ = tx.send(Msg::Profile(p));
            }
        }
    });
}

// ------------------------------------------------------------------ laptop battery (UPower DisplayDevice)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bat {
    pub pct: f32,
    pub charging: bool,
    pub full: bool,
    /// to empty (discharging) or to full (charging), 0 = unknown
    pub secs: i64,
}

// the battery on its PropertiesChanged signal; no battery (desktops): one call and the thread ends
pub fn battery(tx: Sender<Msg>) {
    spawn("battery", move || {
        let Ok(c) = zbus::blocking::Connection::system() else { return };
        const PATH: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
        let get = || -> Option<Bat> {
            let m = c.call_method(Some("org.freedesktop.UPower"), PATH, Some("org.freedesktop.DBus.Properties"), "GetAll", &("org.freedesktop.UPower.Device",)).ok()?;
            let p: std::collections::HashMap<String, zbus::zvariant::OwnedValue> = m.body().deserialize().ok()?;
            let u = |k: &str| p.get(k).and_then(|v| u32::try_from(v).ok()).unwrap_or(0);
            let x = |k: &str| p.get(k).and_then(|v| i64::try_from(v).ok()).unwrap_or(0);
            // Type 2: a battery; IsPresent false on a desktop's empty DisplayDevice
            if !p.get("IsPresent").and_then(|v| bool::try_from(v).ok()).unwrap_or(false) || u("Type") != 2 {
                return None;
            }
            // State: 1 charging, 2 discharging, 4 full, 5 pending charge (a charge limit reached)
            let st = u("State");
            Some(Bat {
                pct: p.get("Percentage").and_then(|v| f64::try_from(v).ok()).unwrap_or(0.0) as f32,
                charging: st == 1,
                full: st == 4 || st == 5,
                secs: if st == 1 { x("TimeToFull") } else { x("TimeToEmpty") },
            })
        };
        let Some(mut last) = get() else { return };
        let _ = tx.send(Msg::Battery(Some(last)));
        let rule = format!("type='signal',sender='org.freedesktop.UPower',path='{PATH}',member='PropertiesChanged'");
        let _ = c.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "AddMatch", &(rule.as_str(),));
        for m in zbus::blocking::MessageIterator::from(&c) {
            let Ok(m) = m else { continue };
            let h = m.header();
            if h.message_type() != zbus::message::Type::Signal || h.member().map(|x| x.as_str()) != Some("PropertiesChanged") {
                continue;
            }
            let b = get();
            if b != Some(last) {
                let _ = tx.send(Msg::Battery(b));
                match b {
                    Some(b) => last = b,
                    None => return,
                }
            }
        }
    });
}

// ------------------------------------------------------------------ mistd island (clipboard, USB, drives, camera, Caps / Num Lock)
/// mist-comp announces Caps / Num Lock itself (`mistlock`): while this file is there `mistd island` does not ask
/// the keyboards' LEDs 4 times a second. Written at the first such event, removed when mist-ui starts.
pub fn comp_lock_flag() -> String {
    format!("{}/mist/comp-lock", std::env::var("XDG_RUNTIME_DIR").unwrap_or("/tmp".into()))
}

pub fn island_events(tx: Sender<Msg>) {
    let _ = std::fs::remove_file(comp_lock_flag());
    spawn("mistd-island", move || loop {
        use std::os::unix::process::CommandExt;
        let bin = crate::paths::mistd();
        let mut c = Command::new(bin);
        c.arg("island").stdout(Stdio::piped()).stderr(Stdio::null());
        unsafe {
            c.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
                Ok(())
            });
        }
        let Ok(mut ch) = c.spawn() else { return };
        for l in BufReader::new(ch.stdout.take().unwrap()).lines() {
            let Ok(l) = l else { break };
            if let Ok(v) = serde_json::from_str::<Value>(&l) {
                let _ = tx.send(Msg::Sys(v));
            }
        }
        let _ = ch.wait();
        std::thread::sleep(Duration::from_secs(5));
    });
}

// ------------------------------------------------------------------ NetworkManager events (C locale lines)
pub fn nm_monitor(tx: Sender<Msg>) {
    spawn("nmcli", move || loop {
        use std::os::unix::process::CommandExt;
        let mut c = Command::new("nmcli");
        c.arg("monitor").env("LC_ALL", "C").env("LANG", "C").stdout(Stdio::piped()).stderr(Stdio::null());
        unsafe {
            c.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
                Ok(())
            });
        }
        let Ok(mut ch) = c.spawn() else { return };
        for l in BufReader::new(ch.stdout.take().unwrap()).lines() {
            let Ok(l) = l else { break };
            let _ = tx.send(Msg::NmLine(l));
        }
        let _ = ch.wait();
        std::thread::sleep(Duration::from_secs(15));
    });
}
