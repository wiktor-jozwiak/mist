// Mist Settings data: what the pages show and the commands they run. Slow reads (pactl, BlueZ, nmcli,
// checkupdates, xdg-mime, the system summary) go to one worker thread; its answers come back on the app's
// channel (appwin Cx::tx) as `Res`. Small config files (settings.json, idle.json, wallpaper.json, comp.conf,
// outputs) are read and written here directly, every write atomic (tmp + rename) so mist-ui's inotify sees one
// finished file; the shell is told with `mist-ui-bin msg ui settings`, the compositor with `action reload`.
use crate::control::{Bt, Net, Snd};
use serde_json::{json, Value};
use std::process::Command;
use std::sync::mpsc::{channel, Receiver, Sender};

pub enum Req {
    // a wallpaper for a preview (its path), decoded away from the window
    Photo(String),
    Snd,
    Bt,
    Net,
    // saved VPN / WireGuard profiles and the airplane mode flag
    Vpn,
    // airplane mode on / off: every radio (Wi-Fi, mobile data, Bluetooth), restored to what was on before
    Airplane(bool),
    // a VPN profile up / down; nmcli's message when it fails (no secret agent: a password it has to ask for)
    VpnSet(String, bool),
    Info,
    Updates,
    // the latest Mist release on GitHub (true: skip the 12 h cache)
    MistVer(bool),
    // install that release (scripts/update.sh); Res::MistUp reports each step
    MistUp(MistVer),
    Mime,
    Time,
    Tzs,
    Profile,
    Mons,
    // a command line, then the named state again
    Run(Vec<String>, &'static str),
    BtPower(bool),
    BtScan(bool),
    BtConnect(String, bool),
    BtPair(String),
    // join a network: a saved one by name, a new one with the password on nmcli's stdin (--ask), never in argv
    Wifi(String, Option<String>),
    // places matching the text (`mistd geo`)
    Geo(String),
    // record a shortcut for this bind ((keys, action) as binds() lists it; None: a new `exec` of the command)
    GrabKey(Option<(String, String)>, String),
    // a picture for the lock screen: chosen from the disk, or a live scene's still in this size (lockui.rs)
    LockPick,
    LockScene(String, i32, i32),
}

pub enum Res {
    Photo(String, Option<tiny_skia::Pixmap>),
    Snd(Snd),
    Bt(Bt),
    Net(Net, Vec<Wifi>),
    Vpn(Vec<Vpn>, bool),
    Info(Vec<(String, String)>),
    Updates(Result<Vec<String>, String>, String),
    MistVer(MistVer),
    MistUp(MistUp),
    Mime(Vec<(String, Vec<String>)>),
    Time(String, bool),
    Tzs(Vec<String>),
    Profile(String, Vec<String>),
    Mons(Vec<Mon>),
    BtDone,
    // the join failed: nmcli's message
    WifiErr(String),
    // the asked text, the places found
    Geo(String, Vec<Value>),
    // the recorded combination ("cancel" / "timeout" / "" when there is no mist-comp) for that GrabKey
    KeyGrab(Option<(String, String)>, String, String),
    // the picture made for the lock screen, or what went wrong ("" when nothing was chosen)
    LockImg(Result<String, String>),
}

// Mist itself against its latest GitHub release (asked only while Settings is open, cached 12 h)
#[derive(Clone, Default, Debug)]
pub struct MistVer {
    // this build (mist-ui's Cargo version)
    pub cur: String,
    // the newest release tag without "v", "" when unknown
    pub latest: String,
    // its release page
    pub url: String,
    // why the check failed ("" when it did not)
    pub err: String,
    // how this Mist was installed (`update.sh kind`), read only when a newer release is out
    pub how: String,
}
// the update started from Settings
#[derive(Clone, Default, Debug, PartialEq)]
pub enum MistUp {
    #[default]
    Idle,
    // the step update.sh is at: download, verify, install; "terminal" for a build in a terminal window
    Busy(String),
    // installed, the old binaries still run
    Done,
    Fail(String),
}
impl MistVer {
    // update.sh can do it without the user's own git work
    pub fn can_update(&self) -> bool {
        matches!(self.how.as_str(), "release" | "git" | "arch")
    }
    pub fn outdated(&self) -> bool {
        !self.latest.is_empty() && ver_tuple(&self.latest) > ver_tuple(&self.cur)
    }
}

// "v0.10.2-rc1" -> [0, 10, 2]: numeric, so 0.10 sorts after 0.9
pub fn ver_tuple(v: &str) -> Vec<u64> {
    v.trim().trim_start_matches(['v', 'V']).split(['-', '+']).next().unwrap_or("").split('.').map(|x| x.parse().unwrap_or(0)).collect()
}

pub const MIST_REPO: &str = "wiktor-jozwiak/mist";

fn update_sh(args: &[&str]) -> Command {
    let mut c = Command::new("sh");
    c.arg(crate::paths::mist_path("scripts/update.sh")).args(args);
    if let Some(d) = std::path::Path::new(&bin()).parent() {
        c.env("MIST_BIN_DIR", d);
    }
    c
}

// runs the update to its end; `step` hears each stage. A release install runs here, a build in a terminal
// (makepkg asks for the sudo password, cargo takes minutes). The script outlives a closed window.
fn mist_update(v: &MistVer, step: impl Fn(MistUp)) -> MistUp {
    use std::io::{BufRead, Read};
    use std::os::unix::process::CommandExt;
    use std::process::Stdio;
    if v.how != "release" {
        step(MistUp::Busy("terminal".into()));
        // a terminal's exit code says little: the script leaves "ok" here when it got to the end
        let mark = format!("{}/mist-update-{}", std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into()), std::process::id());
        let _ = std::fs::remove_file(&mark);
        let script = update_sh(&["install", &v.latest]);
        let mut c = Command::new("kitty");
        c.args(["-e", "sh", "-c", "sh \"$0\" install \"$1\" || { echo; read -p 'Enter: zamknij' x; }"]);
        c.arg(crate::paths::mist_path("scripts/update.sh")).arg(&v.latest);
        c.envs(script.get_envs().filter_map(|(k, x)| Some((k, x?)))).env("MIST_UPDATE_RESULT", &mark);
        let r = c.process_group(0).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        let ok = std::fs::read_to_string(&mark).is_ok_and(|s| s.trim() == "ok");
        let _ = std::fs::remove_file(&mark);
        return match r {
            Err(e) => MistUp::Fail(format!("kitty: {e}")),
            Ok(_) if ok => MistUp::Done,
            Ok(_) => MistUp::Fail("Przerwano w terminalu".into()),
        };
    }
    step(MistUp::Busy("download".into()));
    let mut ch = match update_sh(&["install", &v.latest]).process_group(0).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() {
        Ok(c) => c,
        Err(e) => return MistUp::Fail(e.to_string()),
    };
    for l in ch.stdout.take().into_iter().flat_map(|o| std::io::BufReader::new(o).lines()).map_while(Result::ok) {
        if matches!(l.as_str(), "verify" | "install") {
            step(MistUp::Busy(l));
        }
    }
    let mut err = String::new();
    if let Some(mut e) = ch.stderr.take() {
        let _ = e.read_to_string(&mut err);
    }
    match ch.wait() {
        Ok(s) if s.success() => MistUp::Done,
        _ => MistUp::Fail(err.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("update.sh").to_string()),
    }
}

pub fn mist_release(force: bool) -> MistVer {
    let mut v = latest_release(force);
    if v.outdated() {
        v.how = update_sh(&["kind"]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    }
    v
}

fn latest_release(force: bool) -> MistVer {
    let cur = env!("CARGO_PKG_VERSION").to_string();
    // test hook: MIST_LATEST=0.9.0 pretends that is the newest release (no network)
    if let Ok(l) = std::env::var("MIST_LATEST") {
        let latest = l.trim_start_matches('v').to_string();
        return MistVer { url: format!("https://github.com/{MIST_REPO}/releases/tag/v{latest}"), cur, latest, ..Default::default() };
    }
    let cache = format!("{}/.cache/mist/release.json", home());
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let old: Value = std::fs::read_to_string(&cache).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let from = |v: &Value, err: String| MistVer {
        cur: cur.clone(),
        latest: v["tag"].as_str().unwrap_or("").trim_start_matches('v').to_string(),
        url: v["url"].as_str().unwrap_or("").to_string(),
        err,
        how: String::new(),
    };
    if !force && now.saturating_sub(old["checked"].as_u64().unwrap_or(0)) < 12 * 3600 && old["tag"].is_string() {
        return from(&old, String::new());
    }
    let o = Command::new("curl")
        .args(["-sfL", "--max-time", "8", "--proto", "=https", "-H", "Accept: application/vnd.github+json", "-H", "User-Agent: mist-settings"])
        .arg(format!("https://api.github.com/repos/{MIST_REPO}/releases/latest"))
        .output();
    let got: Option<Value> = o.ok().filter(|o| o.status.success()).and_then(|o| serde_json::from_slice(&o.stdout).ok());
    match got.as_ref().and_then(|v| Some((v["tag_name"].as_str()?.to_string(), v["html_url"].as_str().unwrap_or("").to_string()))) {
        Some((tag, url)) => {
            let v = json!({ "checked": now, "tag": tag, "url": url });
            write_atomic(&cache, &v.to_string());
            from(&v, String::new())
        }
        // offline: the last known answer, else only the error
        None => from(&old, "Brak połączenia z GitHub".into()),
    }
}

#[derive(Clone, Default, Debug)]
pub struct Wifi {
    pub on: bool,
    pub ssid: String,
    pub signal: u8,
    pub secure: bool,
    pub known: bool,
}

#[derive(Clone, Default, Debug)]
pub struct Mon {
    pub name: String,
    pub desc: String,
    pub w: i64,
    pub h: i64,
    pub hz: f64,
    pub x: i64,
    pub y: i64,
    pub scale: f64,
}

// the categories of Aplikacje > Domyślne aplikacje: label, icon, mime types (the first one is asked)
pub const MIME_CATS: [(&str, &str, &[&str]); 8] = [
    ("Przeglądarka", "world", &["x-scheme-handler/http", "x-scheme-handler/https", "text/html", "application/xhtml+xml"]),
    ("Pliki", "folder", &["inode/directory"]),
    ("Poczta", "mail", &["x-scheme-handler/mailto"]),
    ("Muzyka", "music", &["audio/mpeg", "audio/flac", "audio/ogg", "audio/x-wav", "audio/mp4"]),
    ("Wideo", "video", &["video/mp4", "video/x-matroska", "video/webm", "video/quicktime"]),
    ("Zdjęcia", "photo", &["image/png", "image/jpeg", "image/webp", "image/gif"]),
    ("Edytor tekstu", "file", &["text/plain"]),
    ("Dokumenty PDF", "file", &["application/pdf"]),
];

// where the answers go: the app's calloop channel, or a plain mpsc one for `--png`
pub type Out = std::sync::Arc<dyn Fn(Box<dyn std::any::Any + Send>) -> bool + Send + Sync>;
pub fn start(out: Out) -> Sender<Req> {
    let (tx, rx) = channel();
    let _ = std::thread::Builder::new().name("settings".into()).stack_size(512 * 1024).spawn(move || worker(rx, out));
    tx
}

fn sh(cmd: &str) -> String {
    Command::new("sh").args(["-c", cmd]).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default()
}

fn worker(rx: Receiver<Req>, out: Out) {
    let bus = zbus::blocking::Connection::system().ok();
    let send = |r: Res| out(Box::new(r));
    while let Ok(first) = rx.recv() {
        // coalesce: a dragged slider sends many volumes, the same state is asked once
        let mut reqs = vec![first];
        while let Ok(r) = rx.try_recv() {
            reqs.push(r);
        }
        let mut want: Vec<&'static str> = Vec::new();
        let mut runs: Vec<Vec<String>> = Vec::new();
        for r in reqs {
            let w = match r {
                Req::Snd => "snd",
                Req::Bt => "bt",
                Req::Net => "net",
                Req::Vpn => "vpn",
                Req::VpnSet(name, on) => {
                    // its own thread: a tunnel that takes long (or never answers) must not stall the other pages
                    let (out, bus) = (out.clone(), bus.clone());
                    let _ = std::thread::Builder::new().name("vpn".into()).spawn(move || {
                        let o = Command::new("nmcli").args(["--wait", "20", "connection", if on { "up" } else { "down" }, "id", &name]).output();
                        let e = match o {
                            Ok(o) if o.status.success() => String::new(),
                            Ok(o) => String::from_utf8_lossy(&o.stderr).lines().find(|l| !l.trim().is_empty()).unwrap_or("nmcli").trim_start_matches("Error: ").to_string(),
                            Err(e) => e.to_string(),
                        };
                        let _ = out(Box::new(Res::WifiErr(e)));
                        let bt_on = bus.as_ref().map(|c| crate::control::bt_state(c).on).unwrap_or(false);
                        let _ = out(Box::new(Res::Vpn(vpn_list(), airplane_active(bt_on))));
                    });
                    continue;
                }
                Req::Airplane(on) => {
                    airplane_set(bus.as_ref(), on);
                    "vpn"
                }
                Req::Info => "info",
                Req::Updates => "updates",
                Req::MistVer(force) => {
                    if force {
                        "mistver!"
                    } else {
                        "mistver"
                    }
                }
                Req::MistUp(v) => {
                    // its own thread: a download or a build must not stall the other pages
                    let out = out.clone();
                    let _ = std::thread::Builder::new().name("mist-update".into()).spawn(move || {
                        let r = mist_update(&v, |s| {
                            let _ = out(Box::new(Res::MistUp(s)));
                        });
                        let _ = out(Box::new(Res::MistUp(r)));
                    });
                    continue;
                }
                Req::Mime => "mime",
                Req::Time => "time",
                Req::Tzs => "tzs",
                Req::Profile => "profile",
                Req::Mons => "mons",
                Req::Run(c, then) => {
                    // only the last of the same command with another value (pactl set-sink-volume X 40%)
                    runs.retain(|p| p.len() != c.len() || p[..p.len() - 1] != c[..c.len() - 1]);
                    runs.push(c);
                    then
                }
                Req::BtPower(on) => {
                    if let (Some(c), Some(a)) = (&bus, bus.as_ref().and_then(crate::control::bt_adapter)) {
                        let _ = c.call_method(Some("org.bluez"), a.as_str(), Some("org.freedesktop.DBus.Properties"), "Set", &("org.bluez.Adapter1", "Powered", zbus::zvariant::Value::from(on)));
                    }
                    "bt"
                }
                Req::BtScan(on) => {
                    if let (Some(c), Some(a)) = (&bus, bus.as_ref().and_then(crate::control::bt_adapter)) {
                        let _ = c.call_method(Some("org.bluez"), a.as_str(), Some("org.bluez.Adapter1"), if on { "StartDiscovery" } else { "StopDiscovery" }, &());
                    }
                    "bt"
                }
                Req::BtConnect(path, on) => {
                    if let Some(c) = bus.clone() {
                        let out = out.clone();
                        let _ = std::thread::Builder::new().name("bt-connect".into()).spawn(move || {
                            let _ = c.call_method(Some("org.bluez"), path.as_str(), Some("org.bluez.Device1"), if on { "Connect" } else { "Disconnect" }, &());
                            let _ = out(Box::new(Res::BtDone));
                            let _ = out(Box::new(Res::Bt(crate::control::bt_state(&c))));
                        });
                    }
                    ""
                }
                Req::Wifi(ssid, pwd) => {
                    use std::io::Write;
                    let mut c = Command::new("nmcli");
                    match &pwd {
                        None => c.args(["connection", "up", "id", &ssid]),
                        Some(_) => c.args(["--ask", "device", "wifi", "connect", &ssid]),
                    };
                    c.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
                    if let Ok(mut ch) = c.spawn() {
                        if let (Some(p), Some(mut i)) = (&pwd, ch.stdin.take()) {
                            let _ = writeln!(i, "{p}");
                        }
                        if let Ok(o) = ch.wait_with_output() {
                            if !o.status.success() {
                                let e = String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("nmcli").trim_start_matches("Error: ").to_string();
                                let _ = out(Box::new(Res::WifiErr(e)));
                            }
                        }
                    }
                    "net"
                }
                Req::Geo(q) => {
                    let out = out.clone();
                    let _ = std::thread::Builder::new().name("geo".into()).spawn(move || {
                        let lang = if crate::i18n::setting() == "pl" || std::env::var("LANG").unwrap_or_default().starts_with("pl") { "pl" } else { "en" };
                        let o = Command::new(crate::paths::mistd()).args(["geo", &q, lang]).stderr(std::process::Stdio::null()).output();
                        let v: Vec<Value> = o.ok().and_then(|o| serde_json::from_slice(&o.stdout).ok()).unwrap_or_default();
                        let _ = out(Box::new(Res::Geo(q, v)));
                    });
                    ""
                }
                Req::Photo(p) => {
                    let out = out.clone();
                    let _ = std::thread::Builder::new().name("photo".into()).spawn(move || {
                        let v = crate::img::decode_file(&p, super::deskui::PHOTO);
                        let _ = out(Box::new(Res::Photo(p, v)));
                    });
                    continue;
                }
                r @ (Req::LockPick | Req::LockScene(..)) => {
                    // its own thread: the dialog stays open as long as the user likes
                    let out = out.clone();
                    let _ = std::thread::Builder::new().name("lockimg".into()).spawn(move || {
                        let v = match r {
                            Req::LockScene(id, w, h) => super::lockui::scene_still(&id, w, h),
                            _ => match crate::files::portal::pick_image(&crate::i18n::tr("Zdjęcie na ekran blokady")) {
                                Some(p) => super::lockui::import(&p, &super::lockui::own_dir()),
                                None => Err(String::new()),
                            },
                        };
                        let _ = out(Box::new(Res::LockImg(v)));
                    });
                    continue;
                }
                Req::GrabKey(target, cmd) => {
                    // the compositor answers when a combination is pressed (or after 10 s)
                    let out = out.clone();
                    let _ = std::thread::Builder::new().name("grabkey".into()).spawn(move || {
                        let k = comp_ipc_wait("grabkey 10", 12).unwrap_or_default();
                        let _ = out(Box::new(Res::KeyGrab(target, cmd, k.trim().to_string())));
                    });
                    ""
                }
                Req::BtPair(path) => {
                    if let Some(c) = bus.clone() {
                        let out = out.clone();
                        let _ = std::thread::Builder::new().name("bt-pair".into()).spawn(move || {
                            if c.call_method(Some("org.bluez"), path.as_str(), Some("org.bluez.Device1"), "Pair", &()).is_ok() {
                                let _ = c.call_method(Some("org.bluez"), path.as_str(), Some("org.freedesktop.DBus.Properties"), "Set", &("org.bluez.Device1", "Trusted", zbus::zvariant::Value::from(true)));
                                let _ = c.call_method(Some("org.bluez"), path.as_str(), Some("org.bluez.Device1"), "Connect", &());
                            }
                            let _ = out(Box::new(Res::BtDone));
                            let _ = out(Box::new(Res::Bt(crate::control::bt_state(&c))));
                        });
                    }
                    ""
                }
            };
            if !w.is_empty() && !want.contains(&w) {
                want.push(w);
            }
        }
        for c in runs {
            let _ = Command::new(&c[0]).args(&c[1..]).status();
        }
        for w in want {
            let ok = match w {
                "snd" => send(Res::Snd(crate::control::snd_state())),
                "bt" => bus.as_ref().map(|c| send(Res::Bt(crate::control::bt_state(c)))).unwrap_or(true),
                "net" => send(Res::Net(crate::control::net_state(), wifi_list())),
                "vpn" => {
                    let bt_on = bus.as_ref().map(|c| crate::control::bt_state(c).on).unwrap_or(false);
                    send(Res::Vpn(vpn_list(), airplane_active(bt_on)))
                }
                "info" => send(Res::Info(info())),
                "updates" => {
                    let o = Command::new("checkupdates").output();
                    let r = match o {
                        // 2 = nothing to update
                        Ok(o) if o.status.success() || o.status.code() == Some(2) => Ok(String::from_utf8_lossy(&o.stdout).lines().map(String::from).collect()),
                        Ok(o) => Err(String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("checkupdates").to_string()),
                        Err(e) => Err(e.to_string()),
                    };
                    send(Res::Updates(r, last_upgrade()))
                }
                "mistver" => send(Res::MistVer(mist_release(false))),
                "mistver!" => send(Res::MistVer(mist_release(true))),
                "mime" => send(Res::Mime(mime_state())),
                "time" => {
                    let s = sh("timedatectl show -p Timezone -p NTP");
                    let get = |k: &str| s.lines().find_map(|l| l.strip_prefix(k)).unwrap_or("").to_string();
                    send(Res::Time(get("Timezone="), get("NTP=") == "yes"))
                }
                "tzs" => send(Res::Tzs(sh("timedatectl list-timezones").lines().map(String::from).collect())),
                "profile" => {
                    let cur = sh("powerprofilesctl get").trim().to_string();
                    let all = sh("powerprofilesctl list").lines().filter_map(|l| l.trim_start_matches(['*', ' ']).strip_suffix(':').map(String::from)).collect();
                    send(Res::Profile(cur, all))
                }
                "mons" => send(Res::Mons(monitors())),
                _ => true,
            };
            if !ok {
                return;
            }
        }
    }
    // the window closed: stop a discovery we started
    if let (Some(c), Some(a)) = (&bus, bus.as_ref().and_then(crate::control::bt_adapter)) {
        let _ = c.call_method(Some("org.bluez"), a.as_str(), Some("org.bluez.Adapter1"), "StopDiscovery", &());
    }
}

// monitors mist-comp has turned off ("NAME off" lines of its `output` command)
pub fn outputs_off() -> Vec<String> {
    comp_ipc("output").unwrap_or_default().lines().filter_map(|l| l.strip_suffix(" off").map(String::from)).collect()
}

// A saved VPN or WireGuard profile of NetworkManager.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vpn {
    pub name: String,
    pub kind: String,
    pub on: bool,
}

#[cfg(test)]
mod net_tests {
    use super::*;

    #[test]
    fn vpns_from_nmcli_lines() {
        let all = "Połączenie przewodowe 1:802-3-ethernet\nwork\\:office:vpn\nhome-wg:wireguard\ndocker0:bridge\n";
        let active = "Połączenie przewodowe 1:802-3-ethernet\nhome-wg:wireguard\n";
        let v = parse_vpns(all, active);
        assert_eq!(v, vec![Vpn { name: "work:office".into(), kind: "vpn".into(), on: false }, Vpn { name: "home-wg".into(), kind: "wireguard".into(), on: true }]);
        assert!(parse_vpns("", "").is_empty());
    }

    #[test]
    fn airplane_flag_roundtrip() {
        assert_eq!(airplane_parse(&airplane_json(true, false)), (true, false));
        assert_eq!(airplane_parse(&airplane_json(false, true)), (false, true));
        // a missing or broken file brings everything back
        assert_eq!(airplane_parse(""), (true, true));
    }
}

// `nmcli -t -f NAME,TYPE connection show [--active]` lines: the VPN and WireGuard profiles, the active ones marked
pub(crate) fn parse_vpns(all: &str, active: &str) -> Vec<Vpn> {
    let split = |l: &str| l.rsplit_once(':').map(|(n, t)| (n.replace("\\:", ":"), t.to_string()));
    let on: Vec<String> = active.lines().filter_map(split).filter(|(_, t)| t == "vpn" || t == "wireguard").map(|(n, _)| n).collect();
    all.lines().filter_map(split).filter(|(_, t)| t == "vpn" || t == "wireguard").map(|(name, kind)| Vpn { on: on.contains(&name), name, kind }).collect()
}

pub(crate) fn vpn_list() -> Vec<Vpn> {
    parse_vpns(&sh("nmcli -t -f NAME,TYPE connection show"), &sh("nmcli -t -f NAME,TYPE connection show --active"))
}

// every radio off, or back to what was on; `bus` is the system bus (BlueZ)
pub(crate) fn airplane_set(bus: Option<&zbus::blocking::Connection>, on: bool) {
    let bt_on = bus.map(|c| crate::control::bt_state(c).on).unwrap_or(false);
    let power = |on: bool| {
        if let (Some(c), Some(a)) = (bus, bus.and_then(crate::control::bt_adapter)) {
            let _ = c.call_method(Some("org.bluez"), a.as_str(), Some("org.freedesktop.DBus.Properties"), "Set", &("org.bluez.Adapter1", "Powered", zbus::zvariant::Value::from(on)));
        }
    };
    if on {
        // what was on is remembered once: a second "on" must not overwrite it with "all off"
        if !airplane_flag() {
            let wifi = sh("nmcli radio wifi").trim() == "enabled";
            let _ = std::fs::create_dir_all(format!("{}/.local/state/mist", home()));
            write_atomic(&airplane_path(), &airplane_json(wifi, bt_on));
        }
        let _ = Command::new("nmcli").args(["radio", "all", "off"]).status();
        power(false);
    } else {
        let (wifi, bt) = std::fs::read_to_string(airplane_path()).map(|s| airplane_parse(&s)).unwrap_or((true, true));
        if wifi {
            let _ = Command::new("nmcli").args(["radio", "all", "on"]).status();
        }
        if bt {
            power(true);
        }
        let _ = std::fs::remove_file(airplane_path());
    }
}
// switched on here and not switched off since (no commands run: cheap enough for a panel opening)
pub(crate) fn airplane_flag() -> bool {
    std::path::Path::new(&airplane_path()).exists()
}

// Airplane mode: ~/.local/state/mist/airplane.json {"wifi": bool, "bt": bool} remembers what was on before.
fn airplane_path() -> String {
    format!("{}/.local/state/mist/airplane.json", home())
}
pub(crate) fn airplane_json(wifi: bool, bt: bool) -> String {
    format!("{{\"wifi\": {wifi}, \"bt\": {bt}}}\n")
}
pub(crate) fn airplane_parse(s: &str) -> (bool, bool) {
    let v: Value = serde_json::from_str(s).unwrap_or(Value::Null);
    (v["wifi"].as_bool().unwrap_or(true), v["bt"].as_bool().unwrap_or(true))
}
// on while the flag file is there and nothing was switched back on by hand (Wi-Fi, Bluetooth)
pub(crate) fn airplane_active(bt_on: bool) -> bool {
    std::path::Path::new(&airplane_path()).exists() && sh("nmcli radio wifi").trim() != "enabled" && !bt_on
}

pub(crate) fn wifi_list() -> Vec<Wifi> {
    let known: Vec<String> = sh("nmcli -t -f NAME,TYPE connection show").lines().filter(|l| l.ends_with(":802-11-wireless")).map(|l| l.rsplit_once(':').map(|x| x.0).unwrap_or(l).replace("\\:", ":")).collect();
    let mut v: Vec<Wifi> = Vec::new();
    for l in sh("nmcli -t -f IN-USE,SSID,SIGNAL,SECURITY device wifi list --rescan no").lines() {
        // fields split on unescaped ':'
        let mut f: Vec<String> = vec![String::new()];
        let mut esc = false;
        for ch in l.chars() {
            match (esc, ch) {
                (false, '\\') => esc = true,
                (false, ':') => f.push(String::new()),
                (_, c) => {
                    esc = false;
                    f.last_mut().unwrap().push(c);
                }
            }
        }
        if f.len() < 4 || f[1].is_empty() || v.iter().any(|w| w.ssid == f[1]) {
            continue;
        }
        v.push(Wifi { on: f[0] == "*", known: known.contains(&f[1]), ssid: f[1].clone(), signal: f[2].parse().unwrap_or(0), secure: !f[3].is_empty() && f[3] != "--" });
    }
    v.sort_by(|a, b| b.on.cmp(&a.on).then(b.signal.cmp(&a.signal)));
    v.truncate(12);
    v
}

fn monitors() -> Vec<Mon> {
    let Some(Value::Array(ms)) = crate::sys::hypr_request("j/monitors") else { return Vec::new() };
    let mut v: Vec<Mon> = ms
        .iter()
        .map(|m| Mon {
            name: m["name"].as_str().unwrap_or("").into(),
            desc: [m["make"].as_str().unwrap_or(""), m["model"].as_str().unwrap_or("")].iter().filter(|s| !s.is_empty() && **s != "Unknown").cloned().collect::<Vec<_>>().join(" "),
            w: m["width"].as_i64().unwrap_or(0),
            h: m["height"].as_i64().unwrap_or(0),
            hz: m["refreshRate"].as_f64().unwrap_or(60.0),
            x: m["x"].as_i64().unwrap_or(0),
            y: m["y"].as_i64().unwrap_or(0),
            scale: m["scale"].as_f64().unwrap_or(1.0),
        })
        .collect();
    v.sort_by_key(|m| (m.x, m.y));
    v
}

fn last_upgrade() -> String {
    // the last "starting full system upgrade" in pacman's log: [2026-10-21T19:02:11+0200]
    let log = std::fs::read_to_string("/var/log/pacman.log").unwrap_or_default();
    log.lines().rev().find(|l| l.contains("starting full system upgrade")).and_then(|l| l.get(1..17)).map(|d| d.replace('T', " ")).unwrap_or_default()
}

fn mime_state() -> Vec<(String, Vec<String>)> {
    let mut caches = String::new();
    for d in crate::apps::data_dirs() {
        caches.push_str(&std::fs::read_to_string(format!("{d}/applications/mimeinfo.cache")).unwrap_or_default());
        caches.push('\n');
    }
    MIME_CATS
        .iter()
        .map(|(_, _, mimes)| {
            let cur = sh(&format!("xdg-mime query default {}", mimes[0])).trim().trim_end_matches(".desktop").to_string();
            let mut cands: Vec<String> = Vec::new();
            for m in mimes.iter() {
                for l in caches.lines() {
                    if let Some(r) = l.strip_prefix(m).and_then(|r| r.strip_prefix('=')) {
                        for id in r.split(';').filter(|s| !s.is_empty()) {
                            let id = id.trim_end_matches(".desktop").to_string();
                            if !cands.contains(&id) {
                                cands.push(id);
                            }
                        }
                    }
                }
            }
            if !cur.is_empty() && !cands.contains(&cur) {
                cands.insert(0, cur.clone());
            }
            (cur, cands)
        })
        .collect()
}

fn info() -> Vec<(String, String)> {
    let rd = |p: &str| std::fs::read_to_string(p).unwrap_or_default();
    let os = rd("/etc/os-release").lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")).unwrap_or("Linux").trim_matches('"').to_string();
    let cpuinfo = rd("/proc/cpuinfo");
    let cpu = cpuinfo.lines().find_map(|l| l.strip_prefix("model name").and_then(|r| r.split_once(':')).map(|x| x.1.trim().to_string())).unwrap_or_default();
    let threads = cpuinfo.lines().filter(|l| l.starts_with("processor")).count();
    let mem_kb: u64 = rd("/proc/meminfo").lines().find_map(|l| l.strip_prefix("MemTotal:")).and_then(|r| r.split_whitespace().next()?.parse().ok()).unwrap_or(0);
    let mut gpu = sh("nvidia-smi --query-gpu=name,driver_version --format=csv,noheader 2>/dev/null").lines().next().map(|l| l.replace(", ", " · sterownik ")).unwrap_or_default();
    if gpu.is_empty() {
        gpu = sh("lspci 2>/dev/null | grep -iE 'vga|3d controller' | head -1").split_once(": ").map(|x| x.1.trim().to_string()).unwrap_or_default();
    }
    let comp = if std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default() == "mist" { "mist-comp".to_string() } else { "Hyprland".to_string() };
    let mist = sh(&format!("git -C {} log -1 --format='%h · %cs' 2>/dev/null", crate::paths::mist_path(""))).trim().to_string();
    vec![
        ("Nazwa urządzenia".into(), rd("/etc/hostname").trim().to_string()),
        ("System".into(), os),
        ("Jądro".into(), rd("/proc/sys/kernel/osrelease").trim().to_string()),
        ("Procesor".into(), if threads > 0 { format!("{cpu} · {threads} wątków") } else { cpu }),
        ("Karta graficzna".into(), gpu),
        ("Pamięć RAM".into(), format!("{:.1} GB", mem_kb as f64 / 1048576.0)),
        ("Kompozytor".into(), comp),
        ("Wersja Mist".into(), if mist.is_empty() { env!("CARGO_PKG_VERSION").to_string() } else { format!("{} · {mist}", env!("CARGO_PKG_VERSION")) }),
    ]
}

// ------------------------------------------------------------------ config files
pub fn home() -> String {
    std::env::var("HOME").unwrap_or_default()
}
pub fn cfg(name: &str) -> String {
    format!("{}/.config/mist/{name}", home())
}
pub fn write_atomic(path: &str, s: &str) {
    if let Some(d) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let tmp = format!("{path}.tmp");
    if std::fs::write(&tmp, s).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}
pub fn read_json(name: &str) -> Value {
    std::fs::read_to_string(cfg(name)).ok().and_then(|s| serde_json::from_str(&s).ok()).filter(|v: &Value| v.is_object()).unwrap_or_else(|| json!({}))
}
// merge `patch` into ~/.config/mist/<name>
pub fn patch_json(name: &str, patch: Value) -> Value {
    let mut v = read_json(name);
    if let Some(o) = patch.as_object() {
        for (k, x) in o {
            if x.is_null() {
                v.as_object_mut().map(|m| m.remove(k));
            } else {
                v[k] = x.clone();
            }
        }
    }
    write_atomic(&cfg(name), &v.to_string());
    v
}

pub fn bin() -> String {
    // after an update the running file is unlinked ("... (deleted)"): the new one has its path
    std::env::current_exe().map(|p| p.to_string_lossy().trim_end_matches(" (deleted)").to_string()).unwrap_or_else(|_| "mist-ui-bin".into())
}
// a command for the running shell: `mist-ui-bin msg <target> <func> [args]`
pub fn shell_msg(args: &[&str]) {
    // a test does not talk to the running shell
    if cfg!(test) {
        return;
    }
    let b = bin();
    let mut v: Vec<&str> = vec![&b, "msg"];
    v.extend_from_slice(args);
    crate::appwin::spawn(&v);
}
// the shell (the bare `mist-ui-bin`, not this window or Mist Files) ends; its guard starts it again
pub fn restart_shell() {
    let me = std::process::id().to_string();
    for e in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
        let pid = e.file_name().to_string_lossy().to_string();
        if pid == me || !pid.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if std::fs::read_to_string(e.path().join("comm")).unwrap_or_default().trim() != "mist-ui-bin" {
            continue;
        }
        let cmd = std::fs::read(e.path().join("cmdline")).unwrap_or_default();
        if cmd.split(|b| *b == 0).filter(|a| !a.is_empty()).count() == 1 {
            let _ = Command::new("kill").arg(&pid).status();
        }
    }
}
pub fn under_mist_comp() -> bool {
    std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default() == "mist"
}
// one line on mist-comp's IPC socket ($XDG_RUNTIME_DIR/mist-comp/<wayland display>.sock)
pub fn comp_ipc(line: &str) -> Option<String> {
    comp_ipc_wait(line, 2)
}
// the same, waiting up to `secs` for the answer (grabkey answers when a key is pressed)
pub fn comp_ipc_wait(line: &str, secs: u64) -> Option<String> {
    use std::io::{Read, Write};
    let p = format!("{}/mist-comp/{}.sock", std::env::var("XDG_RUNTIME_DIR").ok()?, std::env::var("WAYLAND_DISPLAY").ok()?);
    let mut s = std::os::unix::net::UnixStream::connect(p).ok()?;
    let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(secs)));
    s.write_all(format!("{line}\n").as_bytes()).ok()?;
    let mut out = String::new();
    let _ = s.read_to_string(&mut out);
    Some(out)
}

// comp.conf: the flags this app sets. When the file is new it gets every one of them with the default's value
// (a user comp.conf replaces the defaults' plain flags, binds and autostart still come from the defaults).
pub const COMP_DEFAULT: &str = include_str!("../../../assets/comp-default.conf");
const COMP_KEYS: [&str; 10] = ["keyboard", "numlock", "cursor_size", "animations", "sticky_keys", "pointer", "swipe", "middle_click_paste", "vrr", "swallow"];

fn directive<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    // a key of two words (`corner tl`) matches lines starting with both
    text.lines().rev().map(str::trim).filter(|l| !l.starts_with('#')).filter_map(|l| l.strip_prefix(key).filter(|v| v.starts_with(char::is_whitespace)).map(str::trim)).next()
}
// the effective value of a comp.conf flag ("" when neither file has it)
pub fn comp_get(key: &str) -> String {
    let user = std::fs::read_to_string(cfg("comp.conf")).ok();
    match &user {
        Some(u) => directive(u, key).map(String::from).unwrap_or_default(),
        None => directive(COMP_DEFAULT, key).map(String::from).unwrap_or_default(),
    }
}
pub fn comp_set(key: &str, val: &str) {
    let path = cfg("comp.conf");
    let mut lines: Vec<String> = match std::fs::read_to_string(&path) {
        Ok(s) => s.lines().map(String::from).collect(),
        Err(_) => {
            let mut v = vec!["# mist-comp settings (Mist Settings writes the flags below; binds and autostart come from the defaults".to_string(), "# until this file has its own `bind` / `exec` lines). Directives: see native/assets/comp-default.conf".to_string()];
            for k in COMP_KEYS {
                if let Some(d) = directive(COMP_DEFAULT, k) {
                    v.push(format!("{k} {d}"));
                }
            }
            v
        }
    };
    let line = format!("{key} {val}");
    match lines.iter().rposition(|l| l.trim() == key || l.trim().strip_prefix(key).is_some_and(|v| v.starts_with(char::is_whitespace))) {
        Some(i) => lines[i] = line,
        None => lines.push(line),
    }
    write_atomic(&path, &(lines.join("\n") + "\n"));
    comp_ipc("action reload");
}

// ~/.config/mist/outputs with new scales: monitors left to right, each starting where the previous one's logical
// width ends; then the compositor applies it (reload)
pub fn set_scale(mons: &[Mon], name: &str, scale: f64) {
    let mut x = 0i64;
    let mut out = String::from("# mist-comp output layout: NAME X Y (logical px) [scale S]\n");
    for m in mons {
        let s = if m.name == name { scale } else { m.scale };
        out.push_str(&format!("{} {} {}", m.name, x, m.y));
        if (s - 1.0).abs() > 0.001 {
            out.push_str(&format!(" scale {s}"));
        }
        out.push('\n');
        x += (m.w as f64 / s).round() as i64;
    }
    write_atomic(&cfg("outputs"), &out);
    comp_ipc("action reload");
}

fn is_bind(l: &str) -> bool {
    let l = l.trim_start();
    l.starts_with("bind ") || l.starts_with("bindr ") || l.starts_with("bindl ")
}
// (keys, action) of a bind line
fn bind_of(l: &str) -> Option<(String, String)> {
    let rest = l.trim().split_once(char::is_whitespace)?.1.trim();
    let (keys, act) = rest.split_once(char::is_whitespace)?;
    Some((keys.to_string(), act.trim().to_string()))
}
// The shortcut editor: `target` (keys, action) gets `keys` (None: removed); no target: a new `bind KEYS exec
// CMD` for `cmd`. A comp.conf without binds of its own takes the defaults' first (its binds replace them all),
// then the compositor reloads. Err: the combination is taken (that bind's action).
pub fn bind_set(target: Option<&(String, String)>, keys: Option<&str>, cmd: &str) -> Result<(), String> {
    let path = cfg("comp.conf");
    let text = bind_edit(&std::fs::read_to_string(&path).unwrap_or_default(), target, keys, cmd)?;
    write_atomic(&path, &text);
    comp_ipc("action reload");
    Ok(())
}
// bind_set on the file's text
fn bind_edit(user: &str, target: Option<&(String, String)>, keys: Option<&str>, cmd: &str) -> Result<String, String> {
    let mut lines: Vec<String> = user.lines().map(String::from).collect();
    if !lines.iter().any(|l| is_bind(l)) {
        lines.push("# shortcuts (Mist Settings > Keyboard shortcuts; these replace all the default binds)".into());
        lines.extend(COMP_DEFAULT.lines().filter(|l| is_bind(l)).map(String::from));
    }
    let same = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
    if let Some(k) = keys {
        if let Some((_, act)) = lines.iter().filter_map(|l| is_bind(l).then(|| bind_of(l)).flatten()).find(|(kk, act)| same(kk, k) && target.is_none_or(|t| t.1 != *act)) {
            return Err(act);
        }
    }
    match target {
        Some((tk, ta)) => {
            let i = lines.iter().position(|l| is_bind(l) && bind_of(l).is_some_and(|(k, a)| same(&k, tk) && a == *ta)).ok_or_else(String::new)?;
            match keys {
                Some(k) => {
                    let kind = lines[i].split_whitespace().next().unwrap_or("bind").to_string();
                    lines[i] = format!("{kind:<5} {k:<18} {ta}");
                }
                None => {
                    lines.remove(i);
                }
            }
        }
        None => lines.push(format!("bind  {:<18} exec {}", keys.unwrap_or_default(), cmd.trim())),
    }
    Ok(lines.join("\n") + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mist_versions() {
        assert!(ver_tuple("v0.10.0") > ver_tuple("0.9.3"));
        assert!(ver_tuple("0.4.1") > ver_tuple("0.4.0"));
        assert_eq!(ver_tuple("v0.5.0-rc1"), vec![0, 5, 0]);
        let v = |l: &str| MistVer { cur: "0.4.0".into(), latest: l.into(), ..Default::default() };
        assert!(v("0.5.0").outdated());
        assert!(!v("0.4.0").outdated());
        assert!(!v("0.3.9").outdated());
        assert!(!v("").outdated()); // unknown: no banner
        let how = |h: &str| MistVer { how: h.into(), ..v("0.5.0") }.can_update();
        assert!(how("release") && how("git") && how("arch"));
        assert!(!how("git-dirty") && !how("other") && !how("")); // no update.sh: the release page only
    }

    #[test]
    fn shortcut_edits() {
        // a comp.conf with flags only takes the default binds first
        let t = bind_edit("numlock on\n", Some(&("SUPER+W".into(), "exec mist-ui-bin default-app".into())), Some("SUPER+SHIFT+F"), "").unwrap();
        assert!(t.starts_with("numlock on\n"));
        assert!(t.contains("bind  SUPER+SHIFT+F"));
        assert!(!t.lines().any(|l| l.split_whitespace().nth(1) == Some("SUPER+W")));
        assert!(t.lines().any(|l| l.contains("SUPER+Tab") && l.ends_with("msg switcher next")));
        // taken by another bind: refused, named
        assert_eq!(bind_edit(&t, Some(&("SUPER+SHIFT+F".into(), "exec mist-ui-bin default-app".into())), Some("super+tab"), ""), Err("exec mist-ui-bin msg switcher next".into()));
        // bindl stays bindl, a new one is an exec, Backspace removes
        let t = bind_edit(&t, Some(&("XF86AudioMute".into(), "exec wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle".into())), Some("SUPER+M"), "").unwrap();
        assert!(t.lines().any(|l| l.starts_with("bindl SUPER+M ")));
        let t = bind_edit(&t, None, Some("SUPER+ALT+K"), "kitty -e btop").unwrap();
        assert!(t.lines().any(|l| l.split_whitespace().collect::<Vec<_>>() == ["bind", "SUPER+ALT+K", "exec", "kitty", "-e", "btop"]));
        let t = bind_edit(&t, Some(&("SUPER+ALT+K".into(), "exec kitty -e btop".into())), None, "").unwrap();
        assert!(!t.contains("SUPER+ALT+K"));
    }
}

// back to the default shortcuts: comp.conf without its own bind lines
// the battery's charge limit (charge_control_end_threshold, %): its folder and value; None without one
pub fn charge_limit() -> Option<(String, u32)> {
    let root = std::env::var("MIST_POWER_SUPPLY").unwrap_or_else(|_| "/sys/class/power_supply".into());
    let mut dirs: Vec<_> = std::fs::read_dir(&root).ok()?.flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("BAT"))).collect();
    dirs.sort();
    dirs.into_iter().find_map(|d| {
        let v = std::fs::read_to_string(d.join("charge_control_end_threshold")).ok()?.trim().parse().ok()?;
        Some((d.to_string_lossy().into_owned(), v))
    })
}
// root writes the limit now and a tmpfiles.d line that sets it again at every boot (100: the line goes)
pub fn charge_limit_cmd(dir: &str, pct: u32) -> Vec<String> {
    let script = r#"f="$1/charge_control_end_threshold"; echo "$2" > "$f" || exit 1; c=/etc/tmpfiles.d/mist-charge-limit.conf; if [ "$2" -lt 100 ]; then printf 'w %s - - - - %s\n' "$f" "$2" > "$c"; else rm -f "$c"; fi"#;
    ["pkexec", "sh", "-c", script, "sh", dir, &pct.to_string()].iter().map(|s| s.to_string()).collect()
}

pub fn binds_reset() {
    let path = cfg("comp.conf");
    let Ok(user) = std::fs::read_to_string(&path) else { return };
    let kept: Vec<&str> = user.lines().filter(|l| !is_bind(l) && !l.starts_with("# shortcuts (Mist Settings")).collect();
    write_atomic(&path, &(kept.join("\n") + "\n"));
    comp_ipc("action reload");
}

// the shortcuts as the compositor has them: (keys, action), from comp.conf when it has binds, else the defaults
pub fn binds() -> Vec<(String, String)> {
    let user = std::fs::read_to_string(cfg("comp.conf")).unwrap_or_default();
    let has = user.lines().any(|l| l.trim_start().starts_with("bind"));
    let src = if has { user.as_str() } else { COMP_DEFAULT };
    src.lines()
        .map(str::trim)
        .filter(|l| l.starts_with("bind ") || l.starts_with("bindr ") || l.starts_with("bindl "))
        .filter_map(|l| {
            let mut it = l.splitn(3, char::is_whitespace).map(str::trim);
            it.next();
            let rest = l.split_once(char::is_whitespace)?.1.trim();
            let (keys, act) = rest.split_once(char::is_whitespace)?;
            let _ = it;
            Some((keys.to_string(), act.trim().to_string()))
        })
        .collect()
}
