// Mist Settings (`mist-ui-bin settings [page]`, Super+O): the system settings in one window: a sidebar with
// every page, in groups (no pages of links in between), a page of cards each, and a search over every row that
// opens the page at that row. Mist's look: glass sidebar, coloured page tiles, dark translucent window.
// An appwin app like Mist Files: CPU drawn into wl_shm, no GPU context, single instance (a second launch
// hands its page to the running one). Nothing is polled while idle: data is read when a page opens or the
// window gets focus, after each change, and every 2 s only while a Bluetooth scan runs.
pub(crate) mod backend;
mod deskui;
mod lockui;
pub(crate) mod pages;
mod art;
mod paint;

use crate::appwin::{self, Cmd, Cx, Ev, Logic, WinId, LEFT};
use crate::edit::{EditResult, LineEdit};
use backend::{Mon, Req, Res, Wifi};
use pages::{Act, Page};
use serde_json::{json, Value};
use smithay_client_toolkit::seat::keyboard::Keysym;
use smithay_client_toolkit::seat::pointer::CursorIcon;
use std::any::Any;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

pub const W0: u32 = 1120;
// tall enough for the whole sidebar (it scrolls in a lower window)
pub const H0: u32 = 820;

// Parse pins locally, including incomplete numeric input while typing.
fn pin_result(q: &str) -> Option<Value> {
    let (a, b) = q.split_once(',')?;
    let lat = a.trim().parse::<f64>().ok()?;
    let lon = b.trim().parse::<f64>().ok()?;
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return None;
    }
    Some(json!({"city": crate::i18n::tr("Dom").as_ref(), "region": q, "lat": lat, "lon": lon}))
}

#[test]
fn precise_pin() {
    assert_eq!(pin_result("52.12345, -18.3").unwrap()["lat"], 52.12345);
    for q in ["91,0", "0,-181", "NaN,0", "52.1,", "Paris"] {
        assert!(pin_result(q).is_none());
    }
}

// the text fields
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fid {
    Search,
    WifiPwd,
    Tz,
    Place,
    Keys,
    // the installed apps' filter
    Apps,
    // the command of a new shortcut
    BindCmd,
    // a workspace's name (0 = workspace 1)
    WsName(u8),
    // the desktop's own colour as #rrggbb, the name of a saved arrangement
    Hex,
    SetName,
    // the lock screen's own line under the clock
    LockNote,
}

// the sliders
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sl {
    Sink,
    Source,
    App(usize),
    // a number of widgets.json: card ("desk": all of them), key
    Cfg(&'static str, &'static str),
    // the own colour being mixed: hue, saturation, lightness
    Hsl(u8),
}

#[derive(Clone, PartialEq, Debug)]
pub enum Hit {
    A(Act),
    Slider(Sl, f32, f32),
    // the clock or a card in the desktop's preview: dragged, or clicked for its settings
    Thing(String),
    Field(Fid),
    // a drop-down list's button (which list: see Settings::menu)
    Pick(String),
    // anywhere outside the open list: closes it
    MenuOut,
    Light(u8),
    Drag,
    Content,
    // the content's scroll bar: its track (y, height) and the thumb's height
    Scroll(f32, f32, f32),
}

#[derive(Default)]
pub struct Data {
    pub snd: Option<crate::control::Snd>,
    pub bt: Option<crate::control::Bt>,
    pub net: Option<crate::control::Net>,
    pub wifi: Vec<Wifi>,
    pub wifi_on: bool,
    pub vpn: Vec<backend::Vpn>,
    /// monitors turned off (mist-comp `output`)
    pub mons_off: Vec<String>,
    pub airplane: bool,
    pub wifi_err: String,
    pub info: Vec<(String, String)>,
    pub updates: Option<Result<Vec<String>, String>>,
    pub checking: bool,
    pub last_upgrade: String,
    // Mist against its latest release (None until the worker answers)
    pub mistver: Option<backend::MistVer>,
    pub mistup: backend::MistUp,
    pub mime: Vec<(String, Vec<String>)>,
    pub tz: String,
    pub ntp: bool,
    pub tzs: Vec<String>,
    pub profile: String,
    pub profiles: Vec<String>,
    pub mons: Vec<Mon>,
    pub drives: Vec<crate::files::fs::Drive>,
    // login, full name, groups
    pub user: (String, String, Vec<String>),
    pub face: String,
    pub night: bool,
    pub dnd: bool,
    // settings.json "dnd_auto": quiet hours, fullscreen, screen sharing
    pub dnd_auto: Value,
    // settings.json "accent": "wallpaper"
    pub accent_wall: bool,
    pub notif_count: usize,
    pub idle: (u32, u32),
    pub wall: Value,
    pub contrast: bool,
    pub reduced_motion: bool,
    pub text_scale: f32,
    pub place: String,
    // the place comes from the IP address (location.json "auto", or no file yet)
    pub place_auto: bool,
    // `mistd geo` answers for the place field, and whether one is on its way
    pub found: Vec<Value>,
    pub geo_busy: bool,
}

pub struct Settings {
    pub win: Option<WinId>,
    pub w: f32,
    pub h: f32,
    pub focused: bool,
    pub page: Page,
    back: Vec<Page>,
    pub scroll: f32,
    pub max_scroll: f32,
    pub hits: Vec<(f32, f32, f32, f32, Hit)>,
    pub hover: Option<Hit>,
    pub mouse: (f32, f32),
    drag: Option<(Sl, f32, f32)>,
    // the scroll bar's thumb held: where in it (px from its top), the track (y, height), the thumb's height
    pub sb_drag: Option<(f32, f32, f32, f32)>,
    pub field: Option<Fid>,
    pub search: LineEdit,
    pub wifi_pwd: LineEdit,
    pub tz_q: LineEdit,
    pub keys_q: LineEdit,
    pub apps_q: LineEdit,
    // the search result the arrow keys are on
    pub search_sel: usize,
    // the data only other pages ask for was asked for the search
    search_read: bool,
    // the open drop-down list, its entries and button as last painted, the entry the arrow keys are on
    pub menu: Option<String>,
    pub menu_items: Vec<(String, bool, Act)>,
    pub menu_at: (f32, f32, f32, f32),
    pub menu_sel: Option<usize>,
    // a row to show: its title, until when it is lit, whether the page was scrolled to it; its middle's y as painted
    pub focus_row: Option<(String, Instant, bool)>,
    pub focus_y: Option<f32>,
    // the sidebar in a low window: scrolled by, at most; bring the current page into view on the next paint
    pub side_scroll: f32,
    pub side_max: f32,
    pub side_follow: bool,
    pub bind_cmd: LineEdit,
    // workspace names 1-6 (settings.json "workspace_names")
    pub ws_names: Vec<LineEdit>,
    // a shortcut being recorded: for this bind (None: a new one for bind_cmd)
    pub grabbing: Option<Option<(String, String)>>,
    pub place_q: LineEdit,
    // when the typed place is searched (a short pause after the last key)
    geo_at: Option<Instant>,
    // widgets.json (the desktop and its widgets)
    pub cfg: crate::desktop::Cfg,
    // when a dragged change of it is written, and what it was before the last changes (Ctrl+Z) and after undoing
    pub cfg_at: Option<Instant>,
    pub undo: Vec<Value>,
    pub redo: Vec<Value>,
    // the desktop's pages (deskui.rs): the preview's pictures, its place and scale, what is held in it
    pub dv: deskui::View,
    pub pv: (f32, f32, f32),
    pub held: Option<deskui::Held>,
    // the lock screen's preview shows it with somebody there; its own line as typed
    pub lock_awake: bool,
    pub lock_note: LineEdit,
    // the setting whose own colour is being mixed, the colour, its field
    pub hex_for: Option<(&'static str, &'static str)>,
    pub hsl: [f32; 3],
    pub hex: LineEdit,
    pub set_name: LineEdit,
    // the saved arrangement asked about before it is deleted
    pub set_ask: Option<String>,
    // the content's width, and the height of what stands still over it, as last painted
    pub cw: f32,
    pub pin: f32,
    pub wifi_ask: Option<String>,
    pub text: crate::text::Text,
    pub icons: crate::apps::Icons,
    pub imgs: crate::img::Images,
    pub art: art::Art,
    pub thumbs: std::collections::HashMap<String, Option<std::rc::Rc<tiny_skia::Pixmap>>>,
    pub presets: Vec<Value>,
    pub apps: Vec<(String, String, String, String)>,
    apps_all: Option<crate::apps::Apps>,
    req: Option<Sender<Req>>,
    pub d: Data,
    pub toast: Option<(String, Instant)>,
    want: Option<Page>,
    scan_at: Option<Instant>,
    pending: Option<u64>,
}

impl Settings {
    pub fn new(page: Page) -> Settings {
        let mut s = Settings {
            win: None,
            w: W0 as f32,
            h: H0 as f32,
            focused: true,
            page,
            back: Vec::new(),
            scroll: 0.0,
            max_scroll: 0.0,
            hits: Vec::new(),
            hover: None,
            mouse: (-1.0, -1.0),
            drag: None,
            sb_drag: None,
            field: None,
            search: LineEdit::default(),
            wifi_pwd: LineEdit::default(),
            tz_q: LineEdit::default(),
            keys_q: LineEdit::default(),
            apps_q: LineEdit::default(),
            search_sel: 0,
            search_read: false,
            menu: None,
            menu_items: Vec::new(),
            menu_at: (0.0, 0.0, 0.0, 0.0),
            menu_sel: None,
            focus_row: None,
            focus_y: None,
            side_scroll: 0.0,
            side_max: 0.0,
            side_follow: true,
            bind_cmd: LineEdit::default(),
            ws_names: (1..=6).map(|i| LineEdit::new(backend::read_json("settings.json")["workspace_names"][i.to_string()].as_str().unwrap_or(""))).collect(),
            grabbing: None,
            place_q: LineEdit::default(),
            geo_at: None,
            cfg: crate::desktop::Cfg::load(),
            cfg_at: None,
            undo: Vec::new(),
            redo: Vec::new(),
            dv: Default::default(),
            pv: (0.0, 0.0, 1.0),
            held: None,
            lock_awake: false,
            lock_note: LineEdit::default(),
            hex_for: None,
            hsl: [0.0; 3],
            hex: LineEdit::default(),
            set_name: LineEdit::default(),
            set_ask: None,
            cw: 772.0,
            pin: 0.0,
            wifi_ask: None,
            text: crate::text::Text::new(),
            icons: crate::apps::Icons::new(),
            imgs: crate::img::Images::new(),
            art: Default::default(),
            thumbs: Default::default(),
            presets: crate::presets::load(),
            apps: Vec::new(),
            apps_all: None,
            req: None,
            d: Data::default(),
            toast: None,
            want: None,
            scan_at: None,
            pending: None,
        };
        s.read_local();
        s
    }

    // the small local state: config files, the user, the disks (all quick reads)
    fn read_local(&mut self) {
        self.write_waiting();
        self.cfg = crate::desktop::Cfg::load();
        let d = &mut self.d;
        let st = backend::read_json("settings.json");
        d.contrast = st["contrast"] == "high";
        d.reduced_motion = st["motion"] == "reduced";
        d.text_scale = st["text_scale"].as_f64().unwrap_or(1.0) as f32;
        d.dnd_auto = st["dnd_auto"].clone();
        d.accent_wall = st["accent"] == "wallpaper";
        // normally the shell has worked it out already (then this only reads the cache)
        if d.accent_wall && crate::theme::wall_accent_update() {
            crate::theme::reload_accent();
        }
        let idle = backend::read_json("idle.json");
        d.idle = (idle["lock"].as_u64().unwrap_or(600) as u32, idle["off"].as_u64().unwrap_or(900) as u32);
        d.wall = backend::read_json("wallpaper.json");
        d.night = crate::control::night_on();
        let n: Value = std::fs::read_to_string(format!("{}/.local/state/mist/notifications.json", backend::home())).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        d.dnd = n["dnd"].as_bool().unwrap_or(false);
        d.notif_count = n["entries"].as_array().map(|a| a.len()).unwrap_or(0);
        let loc = backend::read_json("location.json");
        d.place = loc["city"].as_str().unwrap_or("").to_string();
        d.place_auto = loc.get("auto").and_then(|a| a.as_bool()).unwrap_or(loc.get("lat").is_none());
        let login = std::env::var("USER").unwrap_or_default();
        let pw = std::fs::read_to_string("/etc/passwd").unwrap_or_default();
        let full = pw.lines().find(|l| l.starts_with(&format!("{login}:"))).and_then(|l| l.split(':').nth(4)).map(|g| g.split(',').next().unwrap_or("").to_string()).filter(|g| !g.is_empty()).unwrap_or_else(|| login.clone());
        let groups = std::fs::read_to_string("/etc/group").unwrap_or_default().lines().filter(|l| l.rsplit(':').next().map(|m| m.split(',').any(|u| u == login)).unwrap_or(false)).filter_map(|l| l.split(':').next().map(String::from)).collect();
        d.user = (login, full, groups);
        d.face = [format!("{}/.face", backend::home()), format!("/var/lib/AccountsService/icons/{}", d.user.0)].into_iter().find(|p| std::path::Path::new(p).is_file()).unwrap_or_default();
        d.drives = crate::files::fs::drives();
    }

    pub fn accent_now(&self) -> u32 {
        let c = crate::theme::accent();
        ((c.0 * 255.0).round() as u32) << 16 | ((c.1 * 255.0).round() as u32) << 8 | (c.2 * 255.0).round() as u32
    }
    // the shown wallpaper: its thumbnail and name
    pub fn wall_now(&self) -> (String, String) {
        let live = self.d.wall["live"].as_str().unwrap_or("");
        if !live.is_empty() {
            let name = self.presets.iter().find(|p| p["id"] == live && p.get("mode").is_some()).and_then(|p| p["name"].as_str()).unwrap_or(live).to_string();
            return (crate::presets::thumb_path(&format!("live:{live}")), name);
        }
        let img = self.d.wall["image"].as_str().unwrap_or("").to_string();
        let name = img.rsplit('/').next().unwrap_or("").rsplit_once('.').map(|x| x.0.replace(['-', '_'], " ")).unwrap_or_default();
        (img, name)
    }
    pub fn app_list(&self) -> &Vec<(String, String, String, String)> {
        &self.apps
    }
    pub fn app_name(&self, id: &str) -> String {
        self.apps.iter().find(|a| a.0 == id).map(|a| a.1.clone()).unwrap_or_else(|| id.rsplit('.').next().unwrap_or(id).to_string())
    }
    fn load_apps(&mut self) {
        let a = crate::apps::Apps::load();
        let mut v: Vec<(String, String, String, String)> = a.entries.iter().filter(|e| !e.no_display && !e.exec.is_empty()).map(|e| (e.id.clone(), e.name.clone(), e.icon.clone(), if e.comment.is_empty() { e.generic.clone() } else { e.comment.clone() })).collect();
        v.sort_by_key(|x| x.1.to_lowercase());
        // a name shown by the mime chips also for hidden entries
        self.apps_all = Some(a);
        self.apps = v;
    }

    fn has_worker(&self) -> bool {
        self.req.is_some()
    }
    fn send(&self, r: Req) {
        if let Some(t) = &self.req {
            let _ = t.send(r);
        }
    }
    // what a page needs, asked when it opens
    fn enter(&mut self, p: Page) {
        use Page::*;
        let mut reqs: Vec<Req> = Vec::new();
        match p {
            Home => {
                reqs.extend([Req::Net, Req::Bt, Req::Snd, Req::Info]);
                if self.d.mistver.is_none() {
                    reqs.push(Req::MistVer(false));
                }
                if self.d.updates.is_none() && !self.d.checking {
                    self.d.checking = true;
                    reqs.push(Req::Updates);
                }
            }
            Display => reqs.push(Req::Mons),
            Sound => reqs.push(Req::Snd),
            Bluetooth => reqs.push(Req::Bt),
            Network => reqs.extend([Req::Net, Req::Vpn]),
            About => {
                reqs.push(Req::Info);
                if self.d.mistver.is_none() {
                    reqs.push(Req::MistVer(false));
                }
            }
            Apps => reqs.push(Req::Mime),
            Time => reqs.extend([Req::Time, Req::Tzs]),
            Power => reqs.push(Req::Profile),
            Storage => self.d.drives = crate::files::fs::drives(),
            Updates => {
                if self.d.mistver.is_none() {
                    reqs.push(Req::MistVer(false));
                }
                if self.d.updates.is_none() && !self.d.checking {
                    self.d.checking = true;
                    reqs.push(Req::Updates)
                }
            }
            DeskSets => self.read_sets(),
            LockScreen => {
                let s = self.cfg.s("lock", "note");
                self.lock_note.set(&s);
            }
            _ => {}
        }
        if deskui::has_pin(p) && self.d.mons.is_empty() {
            // the preview has the monitor's shape
            reqs.push(Req::Mons);
        }
        if p != Wallpaper && !deskui::has_pin(p) && !self.thumbs.is_empty() {
            // ~110 kB per decoded thumbnail, the preview's cards and data: only while the page shows them
            self.thumbs.clear();
            self.dv.clear();
            unsafe { libc::malloc_trim(0) };
        }
        for r in reqs {
            self.send(r);
        }
    }
    pub fn go(&mut self, p: Page, cx: &mut Cx) {
        if p != self.page {
            self.back.push(self.page);
            if self.back.len() > 32 {
                self.back.remove(0);
            }
        }
        self.page = p;
        self.scroll = 0.0;
        self.side_follow = true;
        self.menu = None;
        self.focus_row = None;
        self.wifi_ask = None;
        if self.field != Some(Fid::Search) {
            self.field = None;
        }
        self.search.set("");
        self.field = None;
        self.held = None;
        self.hex_for = None;
        self.set_ask = None;
        self.enter(p);
        self.redraw(cx);
    }
    pub fn can_back(&self) -> bool {
        !self.back.is_empty() || self.page.parent().is_some()
    }
    // the search looks through every page's rows: what only an opened page reads is asked once, on the first key
    fn search_data(&mut self) {
        self.scroll = 0.0;
        self.search_sel = 0;
        if !self.search_read {
            self.search_read = true;
            for r in [Req::Mons, Req::Snd, Req::Mime, Req::Time, Req::Profile] {
                self.send(r);
            }
        }
    }
    fn open_menu(&mut self, key: Option<String>, cx: &mut Cx) {
        self.menu = key;
        self.menu_sel = None;
        self.menu_items.clear();
        self.redraw(cx);
    }
    fn redraw(&self, cx: &mut Cx) {
        if let Some(id) = self.win {
            cx.redraw(id);
        }
    }
    fn say(&mut self, s: &str, cx: &mut Cx) {
        self.toast = Some((s.to_string(), Instant::now() + Duration::from_millis(2600)));
        cx.wake_at(Instant::now() + Duration::from_millis(2650));
    }
    // settings.json changed: the shell re-reads language, accent, contrast
    fn tell_shell(&self) {
        backend::shell_msg(&["ui", "settings"]);
    }

    fn set_slider(&mut self, s: Sl, v: f32) {
        let v = v.clamp(0.0, 1.0);
        match s {
            Sl::Cfg(card, key) => return self.set_num(card, key, v),
            Sl::Hsl(i) => return self.set_hsl(i, v),
            _ => {}
        }
        let pct = format!("{}%", (v * 100.0).round() as i32);
        let Some(snd) = &mut self.d.snd else { return };
        match s {
            Sl::Sink => {
                if let Some(d) = snd.sinks.iter_mut().find(|d| d.name == snd.sink) {
                    d.vol = v;
                }
                self.send(Req::Run(vec!["pactl".into(), "set-sink-volume".into(), "@DEFAULT_SINK@".into(), pct], "snd"));
            }
            Sl::Source => {
                if let Some(d) = snd.sources.iter_mut().find(|d| d.name == snd.source) {
                    d.vol = v;
                }
                self.send(Req::Run(vec!["pactl".into(), "set-source-volume".into(), "@DEFAULT_SOURCE@".into(), pct], "snd"));
            }
            Sl::App(i) => {
                let Some(a) = snd.apps.get_mut(i) else { return };
                a.vol = v;
                let ins = a.inputs.clone();
                for ix in ins {
                    self.send(Req::Run(vec!["pactl".into(), "set-sink-input-volume".into(), ix.to_string(), pct.clone()], "snd"));
                }
            }
            Sl::Cfg(..) | Sl::Hsl(_) => {}
        }
    }

    pub fn act(&mut self, a: Act, cx: &mut Cx) {
        let run = |v: &[&str], then: &'static str| Req::Run(v.iter().map(|s| s.to_string()).collect(), then);
        match a {
            Act::Nav(p) => return self.go(p, cx),
            Act::Goto(p, row) => {
                self.go(p, cx);
                let until = Instant::now() + Duration::from_millis(1800);
                self.focus_row = Some((row, until, false));
                cx.wake_at(until + Duration::from_millis(20));
                return;
            }
            Act::Back => {
                self.side_follow = true;
                self.focus_row = None;
                if let Some(p) = self.back.pop() {
                    self.page = p;
                    self.scroll = 0.0;
                    self.enter(p);
                } else if let Some(p) = self.page.parent() {
                    self.page = p;
                    self.scroll = 0.0;
                    self.enter(p);
                }
            }
            Act::Lang(code) => {
                crate::i18n::set(code);
                self.load_apps();
                self.tell_shell();
            }
            Act::Accent(c) => {
                backend::patch_json("settings.json", json!({ "accent": format!("#{c:06x}") }));
                self.d.accent_wall = false;
                crate::theme::reload_accent();
                self.tell_shell();
            }
            // a theme brings its own accent: a picked one (or the wallpaper's) goes
            Act::Theme(id) => {
                backend::patch_json("settings.json", json!({ "theme": if id == "mist" { Value::Null } else { json!(id) }, "accent": Value::Null }));
                self.d.accent_wall = false;
                crate::theme::reload_accent();
                self.tell_shell();
            }
            Act::Contrast(on) => {
                backend::patch_json("settings.json", json!({ "contrast": if on { json!("high") } else { Value::Null } }));
                crate::theme::reload_contrast();
                self.d.contrast = on;
                self.tell_shell();
            }
            // reduced motion: the shell's own tweens (settings.json) and the compositor's (comp.conf, mist-comp only)
            Act::Motion(reduced) => {
                backend::patch_json("settings.json", json!({ "motion": if reduced { json!("reduced") } else { Value::Null } }));
                crate::theme::reload_contrast();
                self.d.reduced_motion = reduced;
                if backend::under_mist_comp() {
                    backend::comp_set("animations", if reduced { "off" } else { "on" });
                }
                self.tell_shell();
            }
            Act::TextScale(k) => {
                backend::patch_json("settings.json", json!({ "text_scale": if k == 100 { Value::Null } else { json!(k as f64 / 100.0) } }));
                crate::theme::reload_contrast();
                self.d.text_scale = k as f32 / 100.0;
                self.tell_shell();
                // window title bars are the compositor's
                backend::comp_ipc("action reload");
            }
            Act::Night(on) => {
                let _ = std::fs::create_dir_all(format!("{}/.local/state/mist", backend::home()));
                let _ = std::fs::write(crate::control::night_path(), if on { "1" } else { "0" });
                let c = crate::control::night_cmd(on);
                appwin::spawn(&c.iter().map(|s| s.as_str()).collect::<Vec<_>>());
                self.d.night = on;
            }
            Act::Dnd(on) => {
                backend::shell_msg(&["notif", "dnd", if on { "true" } else { "false" }]);
                self.d.dnd = on;
            }
            Act::NotifClear => {
                backend::shell_msg(&["notif", "clear"]);
                self.d.notif_count = 0;
                self.say("Wyczyszczono powiadomienia", cx);
            }
            Act::WallLive(id) => self.d.wall = backend::patch_json("wallpaper.json", json!({ "live": id })),
            Act::WallPhoto(p) => self.d.wall = backend::patch_json("wallpaper.json", json!({ "live": "", "image": p })),
            Act::WallMusic(on) => self.d.wall = backend::patch_json("wallpaper.json", json!({ "music": on })),
            Act::WallTempo(t) => self.d.wall = backend::patch_json("wallpaper.json", json!({ "tempo": t })),
            Act::Gallery => backend::shell_msg(&["mist", "toggle", "wallpaper"]),
            Act::Desk(card, key, v) => {
                self.keep_undo();
                self.cfg.set(card, key, v);
                self.tell_shell();
            }
            Act::DeskChip(card, key, v) => {
                self.keep_undo();
                if let Some(gr) = crate::desktop::groups(card).into_iter().find(|g| g.key == key) {
                    self.cfg.click(card, &gr, &v);
                }
                self.tell_shell();
            }
            Act::DeskSlot(i, k) => {
                self.keep_undo();
                self.cfg.put_slot(i, k);
                self.tell_shell();
            }
            // the desktop's pages (deskui.rs)
            a @ (Act::WidgetShow(..) | Act::Look(..) | Act::Custom(..) | Act::OwnLook(..) | Act::LookToAll(_) | Act::LookReset | Act::ClockReset | Act::DeskReset | Act::WidgetReset(_) | Act::Preset(_) | Act::LockPreset(_) | Act::LockReset | Act::LockFromDesk | Act::LockExtra(_) | Act::LockAwake(_) | Act::LockForget | Act::Width(..) | Act::Arrange(_) | Act::Tidy | Act::Undo | Act::Redo | Act::SetSave | Act::SetLoad(_) | Act::SetAsk(_) | Act::SetDelete(_)) => self.desk_act(a, cx),
            Act::LockPick => {
                self.send(Req::LockPick);
                self.say("Wybierz zdjęcie w oknie plików", cx);
            }
            Act::LockScene(id) => {
                let (w, h) = self.d.mons.iter().map(|m| (m.w, m.h)).max_by_key(|m| m.0 * m.1).unwrap_or((1920, 1080));
                self.send(Req::LockScene(id, w as i32, h as i32));
                self.say("Przygotowuję kadr sceny…", cx);
            }
            Act::Place(i) => {
                if let Some(v) = self.d.found.get(i).cloned() {
                    backend::write_atomic(&backend::cfg("location.json"), &json!({"city": v["city"], "lat": v["lat"], "lon": v["lon"], "auto": false}).to_string());
                    self.d.place = v["city"].as_str().unwrap_or("").to_string();
                    self.d.place_auto = false;
                    self.d.found.clear();
                    self.place_q.set("");
                    self.field = None;
                    // the shell's weather thread asks for the new place now
                    self.tell_shell();
                    self.say(&format!("Pogoda dla: {}", self.d.place), cx);
                }
            }
            // record a combination: the compositor takes the next one pressed (it reaches no bind or app)
            Act::KeyGrab(t) => {
                if t.is_none() && self.bind_cmd.text.trim().is_empty() {
                    self.field = Some(Fid::BindCmd);
                    self.say("Najpierw wpisz polecenie", cx);
                } else {
                    self.grabbing = Some(t.clone());
                    self.send(Req::GrabKey(t, self.bind_cmd.text.clone()));
                }
            }
            Act::KeysReset => {
                backend::binds_reset();
                self.say("Przywrócono domyślne skróty", cx);
            }
            Act::PlaceAuto => {
                // on: mistd asks ipinfo.io on its next weather read; off: the place stays as it is, now fixed
                self.d.place_auto = !self.d.place_auto;
                let mut loc = backend::read_json("location.json");
                if !loc.is_object() {
                    loc = json!({});
                }
                loc["auto"] = json!(self.d.place_auto);
                if self.d.place_auto {
                    loc.as_object_mut().map(|o| o.remove("lat"));
                }
                backend::write_atomic(&backend::cfg("location.json"), &loc.to_string());
                self.tell_shell();
            }
            Act::Output(name, on) => {
                if let Some(e) = backend::comp_ipc(&format!("output {name} {}", if on { "on" } else { "off" })).filter(|r| r.starts_with("error")) {
                    self.say(e.trim(), cx);
                }
                self.send(Req::Mons);
            }
            Act::Primary(name) => {
                backend::patch_json("settings.json", json!({ "primary": name }));
            }
            Act::Restart => backend::restart_shell(),
            Act::Sink(n) => self.send(run(&["pactl", "set-default-sink", &n], "snd")),
            Act::Source(n) => self.send(run(&["pactl", "set-default-source", &n], "snd")),
            Act::SinkMute => self.send(run(&["pactl", "set-sink-mute", "@DEFAULT_SINK@", "toggle"], "snd")),
            Act::SourceMute => self.send(run(&["pactl", "set-source-mute", "@DEFAULT_SOURCE@", "toggle"], "snd")),
            Act::AppMute(i) => {
                for ix in self.d.snd.as_ref().and_then(|s| s.apps.get(i)).map(|a| a.inputs.clone()).unwrap_or_default() {
                    self.send(run(&["pactl", "set-sink-input-mute", &ix.to_string(), "toggle"], "snd"));
                }
            }
            Act::BtPower(on) => self.send(Req::BtPower(on)),
            Act::BtScan(on) => {
                self.send(Req::BtScan(on));
                self.scan_at = on.then(|| Instant::now() + Duration::from_secs(2));
                if on {
                    cx.wake_at(Instant::now() + Duration::from_secs(2));
                }
            }
            Act::BtConn(p, on) => {
                self.send(Req::BtConnect(p, on));
                self.say(if on { "Łączę…" } else { "Rozłączam…" }, cx);
            }
            Act::BtPair(p) => {
                self.send(Req::BtPair(p));
                self.say("Paruję…", cx);
            }
            Act::Wifi(ssid) => {
                let w = self.d.wifi.iter().find(|w| w.ssid == ssid).cloned().unwrap_or_default();
                self.d.wifi_err.clear();
                if w.known || !w.secure {
                    self.send(Req::Wifi(ssid, if w.known { None } else { Some(String::new()) }));
                    self.say("Łączę…", cx);
                } else {
                    self.wifi_ask = Some(ssid);
                    self.wifi_pwd.set("");
                    self.field = Some(Fid::WifiPwd);
                }
            }
            Act::WifiOn(on) => {
                self.d.wifi_on = on;
                self.send(run(&["nmcli", "radio", "wifi", if on { "on" } else { "off" }], "net"));
            }
            Act::Airplane(on) => {
                self.d.airplane = on;
                self.send(Req::Airplane(on));
                self.send(Req::Net);
                self.send(Req::Bt);
            }
            // a VPN up / down (nmcli); the list is asked again after
            Act::Vpn(name, on) => {
                if let Some(v) = self.d.vpn.iter_mut().find(|v| v.name == name) {
                    v.on = on;
                }
                self.d.wifi_err.clear();
                self.send(Req::VpnSet(name, on));
            }
            Act::NetEditor => appwin::spawn(&["nm-connection-editor"]),
            Act::Idle(k, s) => {
                backend::patch_json("idle.json", json!({ k: s }));
                if k == "lock" {
                    self.d.idle.0 = s;
                } else {
                    self.d.idle.1 = s;
                }
            }
            Act::Profile(p) => {
                self.d.profile = p.clone();
                self.send(run(&["powerprofilesctl", "set", &p], "profile"));
            }
            Act::Setting(k, v) => {
                backend::patch_json("settings.json", json!({ k: v.clone() }));
                if k == "dnd_auto" {
                    self.d.dnd_auto = v;
                } else if k == "accent" {
                    // this window draws with it too: worked out here (one decode), the shell reads the cache
                    self.d.accent_wall = true;
                    crate::theme::wall_accent_update();
                    crate::theme::reload_accent();
                }
                self.tell_shell();
            }
            Act::ChargeLimit(on) => {
                if let Some((dir, _)) = backend::charge_limit() {
                    self.send(Req::Run(backend::charge_limit_cmd(&dir, if on { 80 } else { 100 }), "profile"));
                }
            }
            Act::SessionMenu => backend::shell_msg(&["mist", "toggle", "session"]),
            Act::Lock => appwin::spawn(&[&backend::bin(), "lock"]),
            Act::LockPreview => appwin::spawn(&[&backend::bin(), "lock", "preview", "6"]),
            Act::Scale(n, s) => {
                backend::set_scale(&self.d.mons, &n, s);
                if let Some(m) = self.d.mons.iter_mut().find(|m| m.name == n) {
                    m.scale = s;
                }
                self.pending = Some(1);
                cx.wake_at(Instant::now() + Duration::from_millis(400));
            }
            Act::Comp("__paccache", _) => appwin::spawn(&["kitty", "-e", "sh", "-c", "sudo paccache -r; echo; read -p 'Enter: zamknij' x"]),
            Act::Comp("__overview", _) => {
                backend::comp_ipc("action overview");
            }
            Act::Comp(k, v) => backend::comp_set(k, &v),
            Act::DefApp(i, id) => {
                let mut v: Vec<String> = vec!["xdg-mime".into(), "default".into(), format!("{id}.desktop")];
                v.extend(backend::MIME_CATS[i].2.iter().map(|m| m.to_string()));
                if let Some(m) = self.d.mime.get_mut(i) {
                    m.0 = id;
                }
                self.send(Req::Run(v, "mime"));
            }
            Act::Launch(id) => {
                if let Some(e) = self.apps_all.as_ref().and_then(|a| a.entries.iter().find(|e| e.id == id)) {
                    let exec: Vec<&str> = e.exec.split_whitespace().filter(|a| !(a.len() == 2 && a.starts_with('%'))).collect();
                    let cmd = exec.join(" ");
                    crate::app::sh(&if e.terminal { format!("kitty -e {cmd}") } else { cmd });
                }
            }
            Act::Ntp(on) => {
                self.d.ntp = on;
                self.send(run(&["timedatectl", "set-ntp", if on { "true" } else { "false" }], "time"));
            }
            Act::Tz(z) => {
                self.d.tz = z.clone();
                self.tz_q.set("");
                self.field = None;
                self.send(run(&["timedatectl", "set-timezone", &z], "time"));
            }
            Act::Passwd => appwin::spawn(&["kitty", "-e", "passwd"]),
            Act::Update => {
                let up = if std::path::Path::new("/usr/bin/yay").exists() { "yay -Syu" } else { "sudo pacman -Syu" };
                appwin::spawn(&["kitty", "-e", "sh", "-c", &format!("{up}; echo; read -p 'Enter: zamknij' x")]);
                self.d.updates = None;
            }
            Act::CheckUpdates => {
                self.d.checking = true;
                self.send(Req::Updates);
                self.send(Req::MistVer(true));
            }
            Act::MistUpdate => {
                if let (Some(v), false) = (self.d.mistver.clone(), matches!(self.d.mistup, backend::MistUp::Busy(_))) {
                    self.d.mistup = backend::MistUp::Busy(String::new());
                    self.send(Req::MistUp(v));
                }
            }
            Act::MistRestart => {
                // the shell through its guard, this window by hand: both on the new binary
                backend::restart_shell();
                appwin::spawn(&["sh", "-c", "sleep 1; exec \"$0\" settings updates", &backend::bin()]);
                cx.cmds.push(Cmd::Exit);
            }
            Act::Open(p) => appwin::spawn(&[&backend::bin(), "files", &p]),
            Act::EditComp => {
                let p = backend::cfg("comp.conf");
                if !std::path::Path::new(&p).exists() {
                    // the flags only: binds and autostart stay the defaults until the file has its own
                    backend::comp_set("numlock", &{
                        let v = backend::comp_get("numlock");
                        if v.is_empty() { "off".to_string() } else { v }
                    });
                }
                appwin::spawn(&["gnome-text-editor", &p]);
            }
            Act::CopyInfo => {
                let s: Vec<String> = self.d.info.iter().map(|(k, v)| format!("{}: {v}", crate::i18n::tr(k))).collect();
                crate::edit::copy_text(&s.join("\n"));
                self.say("Skopiowano", cx);
            }
            Act::Zoom(z) => {
                backend::comp_ipc(&format!("action zoom {z}"));
            }
            Act::Url(u) => {
                appwin::spawn(&["xdg-open", &u]);
            }
        }
        self.redraw(cx);
    }

    // the drop-down lists on screen, top to bottom
    fn picks(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for h in &self.hits {
            if let Hit::Pick(k) = &h.4 {
                if !v.contains(k) {
                    v.push(k.clone());
                }
            }
        }
        v
    }
    fn hit_at(&self, x: f32, y: f32) -> Option<Hit> {
        self.hits.iter().rev().find(|h| x >= h.0 && y >= h.1 && x < h.0 + h.2 && y < h.1 + h.3).map(|h| h.4.clone())
    }
    fn edit_of(&mut self, f: Fid) -> &mut LineEdit {
        match f {
            Fid::Search => &mut self.search,
            Fid::WifiPwd => &mut self.wifi_pwd,
            Fid::Tz => &mut self.tz_q,
            Fid::Keys => &mut self.keys_q,
            Fid::Apps => &mut self.apps_q,
            Fid::BindCmd => &mut self.bind_cmd,
            Fid::Place => &mut self.place_q,
            Fid::WsName(i) => &mut self.ws_names[i as usize],
            Fid::Hex => &mut self.hex,
            Fid::SetName => &mut self.set_name,
            Fid::LockNote => &mut self.lock_note,
        }
    }

    fn key(&mut self, k: Keysym, utf8: Option<String>, cx: &mut Cx) {
        let m = cx.mods;
        if m.ctrl && (k == Keysym::w || k == Keysym::q) {
            self.write_waiting();
            if let Some(id) = self.win {
                cx.cmds.push(Cmd::Close(id));
            }
            self.win = None;
            cx.cmds.push(Cmd::Exit);
            return;
        }
        // an open list takes the keys
        if self.menu.is_some() {
            let n = self.menu_items.len();
            let at = self.menu_sel.or_else(|| self.menu_items.iter().position(|i| i.1)).unwrap_or(0);
            match k {
                Keysym::Up => self.menu_sel = Some(at.saturating_sub(1)),
                Keysym::Down => self.menu_sel = Some((at + 1).min(n.saturating_sub(1))),
                Keysym::Return | Keysym::KP_Enter => {
                    let a = self.menu_items.get(at).map(|i| i.2.clone());
                    self.open_menu(None, cx);
                    if let Some(a) = a {
                        self.act(a, cx);
                    }
                }
                Keysym::Escape => self.open_menu(None, cx),
                _ => {}
            }
            return self.redraw(cx);
        }
        if m.ctrl && k == Keysym::f {
            self.field = Some(Fid::Search);
            self.search.select_all();
            return self.redraw(cx);
        }
        if m.alt && k == Keysym::Left {
            return self.act(Act::Back, cx);
        }
        // undo and redo on the desktop's pages (a text field has none of its own)
        if m.ctrl && self.field.is_none() && deskui::has_pin(self.page) {
            let z = matches!(k, Keysym::z | Keysym::Z);
            if z || matches!(k, Keysym::y | Keysym::Y) {
                return self.act(if z && !m.shift { Act::Undo } else { Act::Redo }, cx);
            }
        }
        if self.field == Some(Fid::Search) && matches!(k, Keysym::Up | Keysym::Down) {
            let n = paint::search_hits(self).len();
            self.search_sel = if k == Keysym::Up { self.search_sel.saturating_sub(1) } else { (self.search_sel + 1).min(n.saturating_sub(1)) };
            return self.redraw(cx);
        }
        if let Some(f) = self.field {
            let r = self.edit_of(f).key(k, utf8.as_deref(), m.ctrl, m.shift);
            match r {
                EditResult::Accept => match f {
                    Fid::WifiPwd => {
                        let pwd = self.wifi_pwd.text.clone();
                        if let Some(ssid) = self.wifi_ask.take() {
                            self.send(Req::Wifi(ssid, Some(pwd)));
                            self.say("Łączę…", cx);
                        }
                        self.wifi_pwd.set("");
                        self.field = None;
                    }
                    Fid::Tz => {
                        let q = crate::files::smart::fold(self.tz_q.text.trim()).replace(' ', "_");
                        if let Some(z) = self.d.tzs.iter().find(|z| !q.is_empty() && crate::files::smart::fold(z).contains(&q)).cloned() {
                            return self.act(Act::Tz(z), cx);
                        }
                    }
                    Fid::Search => {
                        // Enter opens the chosen result (the first one, unless the arrows moved)
                        if let Some(h) = paint::search_hits(self).into_iter().nth(self.search_sel) {
                            return self.act(h.act(), cx);
                        }
                    }
                    Fid::Keys | Fid::Apps => self.field = None,
                    Fid::Hex => {
                        if self.hex_typed(cx) {
                            self.field = None;
                        } else {
                            self.say("Wpisz kolor jako #rrggbb", cx);
                        }
                    }
                    Fid::SetName => return self.act(Act::SetSave, cx),
                    Fid::LockNote => {
                        self.field = None;
                        let s = self.lock_note.text.trim().to_string();
                        self.act(Act::Look("lock", "note", json!(s)), cx);
                        self.say("Zapisano", cx);
                    }
                    Fid::WsName(_) => {
                        self.field = None;
                        let names: serde_json::Map<String, Value> = self.ws_names.iter().enumerate().filter(|(_, e)| !e.text.trim().is_empty()).map(|(i, e)| ((i + 1).to_string(), Value::String(e.text.trim().to_string()))).collect();
                        backend::patch_json("settings.json", json!({ "workspace_names": names }));
                        self.tell_shell();
                        self.say("Zapisano", cx);
                    }
                    Fid::BindCmd => {
                        self.field = None;
                        return self.act(Act::KeyGrab(None), cx);
                    }
                    Fid::Place => {
                        if self.d.found.is_empty() {
                            self.geo_at = Some(Instant::now());
                            self.tick(cx);
                        } else {
                            return self.act(Act::Place(0), cx);
                        }
                    }
                },
                EditResult::Cancel => {
                    if f == Fid::WifiPwd {
                        self.wifi_ask = None;
                    }
                    self.edit_of(f).set("");
                    self.field = None;
                }
                EditResult::Used => {
                    if f == Fid::Search {
                        self.search_data();
                    }
                    if f == Fid::Hex {
                        self.hex_typed(cx);
                    }
                    if f == Fid::Place {
                        self.d.found.clear();
                        // searched once typing pauses, not on every key
                        let at = Instant::now() + Duration::from_millis(350);
                        self.geo_at = Some(at);
                        cx.wake_at(at);
                    }
                }
                EditResult::Ignored => {}
            }
            return self.redraw(cx);
        }
        match k {
            Keysym::Escape | Keysym::BackSpace => self.act(Act::Back, cx),
            Keysym::Up => self.scroll_by(-60.0, cx),
            Keysym::Down => self.scroll_by(60.0, cx),
            Keysym::Page_Up => self.scroll_by(-(self.h - 140.0), cx),
            Keysym::Page_Down => self.scroll_by(self.h - 140.0, cx),
            _ => {
                // typing anywhere searches (like the Windows Settings box)
                if let Some(t) = utf8.filter(|t| !t.is_empty() && t.chars().all(|c| !c.is_control()) && !m.ctrl && !m.alt) {
                    self.field = Some(Fid::Search);
                    self.search.set("");
                    self.search.insert(&t);
                    self.search_data();
                    self.redraw(cx);
                }
            }
        }
    }
    // the held scroll bar thumb follows the pointer
    fn sb_to(&mut self, y: f32, cx: &mut Cx) {
        let Some((grab, ty, th, tbh)) = self.sb_drag else { return };
        let k = ((y - grab - ty) / (th - tbh).max(1.0)).clamp(0.0, 1.0);
        let s = (k * self.max_scroll).round();
        if s != self.scroll {
            self.scroll = s;
        }
        self.redraw(cx);
    }
    fn scroll_by(&mut self, dy: f32, cx: &mut Cx) {
        let s = (self.scroll + dy).clamp(0.0, self.max_scroll.max(0.0));
        if s != self.scroll {
            self.scroll = s;
            self.redraw(cx);
        }
    }

    fn press(&mut self, x: f32, y: f32, b: u32, cx: &mut Cx) {
        let Some(id) = self.win else { return };
        if b != LEFT {
            return;
        }
        let h = self.hit_at(x, y);
        if self.menu.is_some() {
            self.open_menu(None, cx);
            if h == Some(Hit::MenuOut) {
                return;
            }
        }
        // a click elsewhere leaves the field (the Wi‑Fi password stays until Escape / Enter)
        if !matches!(h, Some(Hit::Field(_))) && self.field.is_some() && self.field != Some(Fid::WifiPwd) {
            self.field = None;
            self.redraw(cx);
        }
        match h {
            Some(Hit::Light(0)) => {
                self.write_waiting();
                cx.cmds.push(Cmd::Close(id));
                self.win = None;
                cx.cmds.push(Cmd::Exit);
            }
            Some(Hit::Light(1)) => cx.cmds.push(Cmd::Minimize(id)),
            Some(Hit::Light(_)) => cx.cmds.push(Cmd::Maximize(id)),
            Some(Hit::Drag) => cx.cmds.push(Cmd::Move(id)),
            Some(Hit::A(a)) => self.act(a, cx),
            Some(Hit::Pick(k)) => self.open_menu(Some(k), cx),
            Some(Hit::Thing(k)) => self.take(k, x, y),
            Some(Hit::Slider(s, x0, w)) => {
                self.drag = Some((s, x0, w));
                if matches!(s, Sl::Cfg(..) | Sl::Hsl(_)) {
                    self.keep_undo();
                    self.write_soon(cx);
                }
                self.set_slider(s, (x - x0) / w);
                self.redraw(cx);
            }
            Some(Hit::Scroll(ty, th, tbh)) => {
                // on the thumb: hold it where it was taken; on the track: the thumb's middle jumps there
                let at = ty + self.scroll / self.max_scroll.max(1.0) * (th - tbh);
                let grab = if y >= at && y <= at + tbh { y - at } else { tbh / 2.0 };
                self.sb_drag = Some((grab, ty, th, tbh));
                self.sb_to(y, cx);
            }
            Some(Hit::Field(f)) => {
                self.field = Some(f);
                if f == Fid::Tz && self.d.tzs.is_empty() {
                    self.send(Req::Tzs);
                }
                self.redraw(cx);
            }
            _ => {}
        }
    }

    fn pointer(&mut self, ev: Ev, cx: &mut Cx) {
        match ev {
            Ev::Motion(x, y) => {
                self.mouse = (x, y);
                if let Some((s, x0, w)) = self.drag {
                    self.set_slider(s, (x - x0) / w);
                    if matches!(s, Sl::Cfg(..) | Sl::Hsl(_)) {
                        self.write_soon(cx);
                    }
                    return self.redraw(cx);
                }
                if self.sb_drag.is_some() {
                    return self.sb_to(y, cx);
                }
                if self.held.is_some() {
                    return self.drag_to(x, y, cx);
                }
                let h = self.hit_at(x, y);
                if h != self.hover {
                    let c = match &h {
                        Some(Hit::A(_)) | Some(Hit::Pick(_)) | Some(Hit::Slider(..)) | Some(Hit::Light(_)) | Some(Hit::Scroll(..)) => CursorIcon::Pointer,
                        Some(Hit::Thing(_)) => CursorIcon::Grab,
                        Some(Hit::Field(_)) => CursorIcon::Text,
                        _ => CursorIcon::Default,
                    };
                    cx.cursor(c);
                    self.hover = h;
                    self.redraw(cx);
                }
            }
            Ev::Leave => {
                self.mouse = (-1.0, -1.0);
                if self.hover.take().is_some() {
                    self.redraw(cx);
                }
            }
            Ev::Press(x, y, b, _) => self.press(x, y, b, cx),
            Ev::Release(..) => {
                if self.sb_drag.take().is_some() {
                    self.redraw(cx);
                }
                self.let_go(cx);
                match self.drag.take() {
                    Some((Sl::Cfg(..) | Sl::Hsl(_), ..)) => self.write_waiting(),
                    Some(_) => self.send(Req::Snd),
                    None => {}
                }
            }
            Ev::Scroll(x, _, dy) => {
                // a wheel notch comes as 15 px: 60 px per notch (like the arrow keys), Mist Files takes 3x
                if self.menu.is_some() {
                    return;
                }
                if x <= paint::SIDE_X + paint::SIDE_W {
                    let to = (self.side_scroll + dy * 4.0).clamp(0.0, self.side_max);
                    if to != self.side_scroll {
                        self.side_scroll = to;
                        self.redraw(cx);
                    }
                } else {
                    self.scroll_by(dy * 4.0, cx);
                }
            }
            _ => {}
        }
    }

    fn apply_res(&mut self, r: Res, cx: &mut Cx) {
        let d = &mut self.d;
        match r {
            Res::Snd(s) => {
                // a slider being dragged keeps its own value
                if self.drag.is_none() {
                    d.snd = Some(s);
                }
            }
            Res::Bt(b) => {
                if !b.discovering {
                    self.scan_at = None;
                }
                d.bt = Some(b);
            }
            Res::Net(n, w) => {
                d.wifi_on = !w.is_empty() || std::process::Command::new("nmcli").args(["radio", "wifi"]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim() == "enabled").unwrap_or(false);
                d.net = Some(n);
                d.wifi = w;
            }
            Res::Vpn(v, a) => {
                d.vpn = v;
                d.airplane = a;
            }
            Res::Info(i) => d.info = i,
            Res::Updates(u, last) => {
                d.updates = Some(u);
                d.last_upgrade = last;
                d.checking = false;
            }
            Res::MistVer(v) => d.mistver = Some(v),
            Res::MistUp(u) => d.mistup = u,
            Res::Mime(m) => d.mime = m,
            Res::Time(tz, ntp) => {
                d.tz = tz;
                d.ntp = ntp;
            }
            Res::Tzs(t) => d.tzs = t,
            Res::Photo(p, pm) => self.photo_came(p, pm),
            Res::LockImg(Ok(p)) => {
                // made anew under the same name: the old picture is not shown for it
                self.thumbs.retain(|k, _| !k.starts_with(&p));
                self.dv.pics.retain(|k, _| !k.starts_with("lock"));
                self.keep_undo();
                self.put("lock", "bg", json!("photo"));
                self.put("lock", "bgi", json!(p));
                self.write_cfg();
                self.say("Ustawiono tło ekranu blokady", cx);
                return;
            }
            Res::LockImg(Err(e)) => {
                if !e.is_empty() {
                    self.say(&e, cx);
                }
                return;
            }
            Res::KeyGrab(t, cmd, k) => {
                if self.grabbing.as_ref() != Some(&t) {
                    return; // a newer recording took over
                }
                self.grabbing = None;
                let r = match k.as_str() {
                    "cancel" | "timeout" => Ok(None),
                    "" => Err("Nagrywanie skrótów działa tylko w mist-comp".to_string()),
                    // Backspace alone removes the shortcut
                    "BackSpace" if t.is_some() => backend::bind_set(t.as_ref(), None, "").map(|_| Some("Usunięto skrót".to_string())).map_err(|_| String::new()),
                    _ => backend::bind_set(t.as_ref(), Some(&k), &cmd)
                        .map(|_| Some(format!("Skrót: {}", k.replace('+', " + "))))
                        .map_err(|a| if a.is_empty() { String::new() } else { format!("{} ma już: {}", k.replace('+', " + "), crate::i18n::tr(&pages::describe(&a).1)) }),
                };
                match r {
                    Ok(Some(msg)) => {
                        if t.is_none() {
                            self.bind_cmd.set("");
                        }
                        self.say(&msg, cx);
                    }
                    Ok(None) => {}
                    Err(e) if !e.is_empty() => self.say(&e, cx),
                    Err(_) => {}
                }
                self.redraw(cx);
            }
            Res::Geo(q, v) => {
                // only the answer for what the field holds now
                if q == self.place_q.text.trim() {
                    d.found = v;
                    d.geo_busy = false;
                }
            }
            Res::Profile(p, all) => {
                d.profile = p;
                d.profiles = all;
            }
            Res::Mons(m) => {
                d.mons = m;
                d.mons_off = backend::outputs_off();
            }
            Res::BtDone => {}
            Res::WifiErr(e) => {
                d.wifi_err = e;
            }
        }
        self.redraw(cx);
    }
}

impl Logic for Settings {
    fn app_id(&self) -> &str {
        "mist-settings"
    }
    // a theme picked elsewhere (Control centre, another window): the toggles shown follow settings.json
    fn theme_changed(&mut self, _cx: &mut Cx) {
        let st = backend::read_json("settings.json");
        self.d.contrast = st["contrast"] == "high";
        self.d.reduced_motion = st["motion"] == "reduced";
        self.d.text_scale = st["text_scale"].as_f64().unwrap_or(1.0) as f32;
        self.d.accent_wall = st["accent"] == "wallpaper";
    }
    fn opened(&mut self, id: WinId, _token: u64, cx: &mut Cx) {
        self.win = Some(id);
        if self.req.is_none() {
            let tx = std::sync::Mutex::new(cx.tx.clone());
            self.req = Some(backend::start(std::sync::Arc::new(move |m| tx.lock().map(|t| t.send(m).is_ok()).unwrap_or(false))));
        }
        self.load_apps();
        let p = self.want.take().unwrap_or(self.page);
        self.page = p;
        // the home page's tiles, the about data for the search and the hero
        self.send(Req::Info);
        self.enter(p);
        if p != Page::Home {
            self.send(Req::Net);
            self.send(Req::Vpn);
            self.send(Req::Bt);
        }
    }
    fn paint(&mut self, _id: WinId, c: &mut crate::gfx::Canvas, cx: &mut Cx) {
        self.dv.late = false;
        self.paint_win(c);
        self.dv.go = false;
        // the styles' pictures come next; not while something is held, the hand waits for the frames
        if self.dv.late && self.drag.is_none() && self.held.is_none() {
            cx.wake_at(Instant::now());
        }
    }
    fn event(&mut self, id: WinId, ev: Ev, cx: &mut Cx) {
        match ev {
            Ev::Key(k, u) => self.key(k, u, cx),
            Ev::Focus(f) => {
                self.focused = f;
                if f {
                    // things change outside (another app, the control centre): read the page again
                    self.read_local();
                    self.enter(self.page);
                }
                cx.redraw(id);
            }
            Ev::Resized => {
                self.scroll = self.scroll.min(self.max_scroll.max(0.0));
            }
            e => self.pointer(e, cx),
        }
    }
    fn close_requested(&mut self, id: WinId, cx: &mut Cx) {
        self.write_waiting();
        cx.cmds.push(Cmd::Close(id));
        self.win = None;
        cx.cmds.push(Cmd::Exit);
    }
    fn tick(&mut self, cx: &mut Cx) {
        let now = Instant::now();
        if self.dv.late && self.drag.is_none() && self.held.is_none() {
            (self.dv.late, self.dv.go) = (false, true);
            self.redraw(cx);
        }
        if self.toast.as_ref().is_some_and(|t| t.1 <= now) {
            self.toast = None;
            self.redraw(cx);
        }
        if self.focus_row.as_ref().is_some_and(|f| f.1 <= now) {
            self.focus_row = None;
            self.redraw(cx);
        }
        // a dragged change of the desktop: to the file and the shell, a few times a second
        if let Some(t) = self.cfg_at {
            if t <= now {
                self.write_cfg();
            } else {
                cx.wake_at(t);
            }
        }
        if self.pending.take().is_some() {
            self.send(Req::Mons);
        }
        if let Some(t) = self.geo_at {
            if t <= now {
                self.geo_at = None;
                let q = self.place_q.text.trim().to_string();
                if (q.contains(',') || q.contains('.')) && q.chars().all(|c| c.is_ascii_digit() || "+-., ".contains(c) || c.is_whitespace()) {
                    self.d.geo_busy = false;
                    self.d.found = pin_result(&q).into_iter().collect();
                } else if q.chars().count() >= 2 {
                    self.d.geo_busy = true;
                    self.send(Req::Geo(q));
                } else {
                    self.d.found.clear();
                }
                self.redraw(cx);
            } else {
                cx.wake_at(t);
            }
        }
        // a Bluetooth scan: new devices every 2 s while the page shows them
        if let Some(t) = self.scan_at {
            if t <= now {
                if self.page == Page::Bluetooth {
                    self.send(Req::Bt);
                }
                self.scan_at = Some(now + Duration::from_secs(2));
                cx.wake_at(now + Duration::from_secs(2));
            } else {
                cx.wake_at(t);
            }
        }
    }
    fn message(&mut self, args: Vec<String>, cx: &mut Cx) {
        // another launch: its page (or the current one); a closed window opens again
        let p = args.first().and_then(|a| Page::from_id(a));
        if self.win.is_none() {
            self.want = p;
            cx.new_window(&crate::i18n::tr("Ustawienia"), W0, H0, (720, 520));
            return;
        }
        if let Some(p) = p {
            self.go(p, cx);
        }
    }
    fn async_msg(&mut self, m: Box<dyn Any + Send>, cx: &mut Cx) {
        if let Ok(r) = m.downcast::<Res>() {
            self.apply_res(*r, cx);
        }
    }
}

// offscreen check: `settings --png out.png [page] [WxH]` (data read synchronously, no window)
fn render_png(args: &[String]) -> i32 {
    let out = &args[1];
    let page = args.get(2).and_then(|s| Page::from_id(s)).unwrap_or(Page::Home);
    let (w, h) = args.get(3).and_then(|s| s.split_once('x')).map(|(a, b)| (a.parse().unwrap_or(W0), b.parse().unwrap_or(H0))).unwrap_or((W0, H0));
    let mut s = Settings::new(page);
    s.load_apps();
    let note = s.cfg.s("lock", "note");
    s.lock_note.set(&note);
    // the worker's answers, read here in line
    let (tx, rx) = std::sync::mpsc::channel::<Box<dyn Any + Send>>();
    let tx = std::sync::Mutex::new(tx);
    let req = backend::start(std::sync::Arc::new(move |m| tx.lock().map(|t| t.send(m).is_ok()).unwrap_or(false)));
    for r in [Req::Snd, Req::Bt, Req::Net, Req::Vpn, Req::Info, Req::Mime, Req::Time, Req::Profile, Req::Mons, Req::MistVer(false)] {
        let _ = req.send(r);
    }
    let t0 = Instant::now();
    let mut got = 0;
    while got < 10 && t0.elapsed() < Duration::from_secs(8) {
        if let Ok(m) = rx.recv_timeout(Duration::from_millis(200)) {
            if let Ok(r) = m.downcast::<Res>() {
                apply_plain(&mut s, *r);
                got += 1;
            }
        }
    }
    if let Some(q) = args.iter().find_map(|a| a.strip_prefix("q=")) {
        s.search.set(q);
    }
    if let Some(y) = args.iter().find_map(|a| a.strip_prefix("scroll=")).and_then(|v| v.parse().ok()) {
        s.scroll = y;
    }
    // up=download|verify|install|terminal|done|<an error>: the Mist row at that point of an update
    if let Some(u) = args.iter().find_map(|a| a.strip_prefix("up=")) {
        s.d.mistup = match u {
            "done" => backend::MistUp::Done,
            "download" | "verify" | "install" | "terminal" => backend::MistUp::Busy(u.into()),
            e => backend::MistUp::Fail(e.into()),
        };
    }
    // row=<title>: as opened from the search; menu=<n>: the page's n-th drop-down list open
    if let Some(r) = args.iter().find_map(|a| a.strip_prefix("row=")) {
        s.focus_row = Some((r.into(), Instant::now() + Duration::from_secs(60), false));
    }
    let mut c = crate::gfx::Canvas::new(w, h);
    // hot=x,y: the pointer there; custom=card.key: that colour's sliders open
    if let Some((x, y)) = args.iter().find_map(|a| a.strip_prefix("hot=")).and_then(|v| v.split_once(',')).and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))) {
        s.paint_win(&mut c);
        s.hover = s.hit_at(x, y);
    }
    if let Some(k) = args.iter().find_map(|a| a.strip_prefix("custom=")) {
        s.hex_for = ["tone", "accent", "glowc", "clockc"].into_iter().find(|x| *x == k).map(|x| ("desk", x));
        s.hsl = [0.58, 0.8, 0.6];
        s.hex.set("#4794eb");
    }
    if page == Page::DeskSets {
        s.read_sets();
    }
    if let Some(n) = args.iter().find_map(|a| a.strip_prefix("menu=")).and_then(|v| v.parse::<usize>().ok()) {
        s.paint_win(&mut c);
        s.menu = s.picks().into_iter().nth(n);
    }
    let n: u32 = std::env::var("MIST_BENCH").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    s.paint_win(&mut c);
    if n > 0 {
        let t = Instant::now();
        for _ in 0..n {
            s.paint_win(&mut c);
        }
        println!("paint {:.2} ms", t.elapsed().as_secs_f64() * 1000.0 / n as f64);
    }
    c.pm.save_png(out).map(|_| 0).unwrap_or(1)
}
// Res without a window (render_png)
fn apply_plain(s: &mut Settings, r: Res) {
    let d = &mut s.d;
    match r {
        Res::Snd(x) => d.snd = Some(x),
        Res::Bt(x) => d.bt = Some(x),
        Res::Net(n, w) => {
            d.net = Some(n);
            d.wifi = w;
        }
        Res::Vpn(v, a) => {
            d.vpn = v;
            d.airplane = a;
        }
        Res::Info(i) => d.info = i,
        Res::MistVer(v) => d.mistver = Some(v),
        Res::Mime(m) => d.mime = m,
        Res::Time(tz, ntp) => {
            d.tz = tz;
            d.ntp = ntp;
        }
        Res::Profile(p, all) => {
            d.profile = p;
            d.profiles = all;
        }
        Res::Mons(m) => {
                d.mons = m;
                d.mons_off = backend::outputs_off();
            }
        _ => {}
    }
}

// a page of Mist Settings from the shell: the old Ustawienia panel's names map to their pages here
pub fn open(page: &str) {
    let id = match page {
        "" | "desk" => "desktop",
        "clock" => "desk-clock",
        "lock" => "lockscreen",
        "notif" => "notifications",
        p => p,
    };
    let id = if Page::from_id(id).is_some() { id } else { "desktop" };
    appwin::spawn(&[&backend::bin(), "settings", id]);
}

pub fn run(args: &[String]) -> i32 {
    if args.first().map(|s| s.as_str()) == Some("--png") {
        return render_png(args);
    }
    if appwin::forward("settings", args) {
        return 0;
    }
    // the launch's arguments come to message(), which opens the window
    appwin::run("settings", Box::new(Settings::new(Page::Home)))
}

#[cfg(test)]
mod desk_tests {
    use super::*;

    // every page is in the sidebar or under one that is, and its name leads back to it
    #[test]
    fn pages_reachable() {
        let side: Vec<Page> = pages::SIDEBAR.iter().flat_map(|g| g.iter().copied()).collect();
        for p in pages::ALL {
            assert_eq!(Page::from_id(p.id()), Some(p));
            assert!(side.contains(&p.top()) || p == Page::Accounts, "{p:?}");
        }
        assert_eq!(side.iter().filter(|p| p.parent().is_some()).count(), 0);
        // a widget's key opens that widget; the names of merged pages still open something
        for w in crate::desktop::WIDGETS {
            assert_eq!(Page::from_id(w.0), Some(Page::Widget(w.0)));
        }
        for old in ["personalization", "widgets", "language", "default-apps", "general", "time", "system", "devices"] {
            assert!(Page::from_id(old).is_some(), "{old}");
        }
    }

    // every page paints in the default and in the smallest window, and the sidebar reaches its last page there
    #[test]
    fn pages_paint() {
        if !crate::text::has_ui_font() {
            return;
        }
        let mut s = Settings::new(Page::Home);
        for (w, h) in [(W0, H0), (720, 520)] {
            for p in pages::ALL {
                s.page = p;
                s.side_follow = true;
                s.paint_win(&mut crate::gfx::Canvas::new(w, h));
                assert!(p == Page::Accounts || s.hits.iter().any(|x| x.4 == Hit::A(Act::Nav(p.top()))), "{p:?} at {w}x{h}");
            }
        }
    }

    // a list opens over its page: an entry is clickable, everything else closes it
    #[test]
    fn drop_down_list() {
        if !crate::text::has_ui_font() {
            return;
        }
        let mut s = Settings::new(Page::Power);
        let mut c = crate::gfx::Canvas::new(W0, H0);
        s.paint_win(&mut c);
        s.menu = s.picks().first().cloned();
        assert!(s.menu.is_some());
        s.paint_win(&mut c);
        assert_eq!(s.menu_items.len(), 8);
        for (_, _, a) in s.menu_items.clone() {
            let h = s.hits.iter().rev().find(|h| h.4 == Hit::A(a.clone())).cloned().unwrap();
            assert_eq!(s.hit_at(h.0 + h.2 / 2.0, h.1 + h.3 / 2.0), Some(Hit::A(a)));
            assert!(h.1 >= 0.0 && h.1 + h.3 <= H0 as f32);
        }
        assert_eq!(s.hit_at(4.0, 4.0), Some(Hit::MenuOut));
    }

    // a search result scrolls its page to the row
    #[test]
    fn search_opens_the_row() {
        if !crate::text::has_ui_font() {
            return;
        }
        let mut s = Settings::new(Page::Home);
        s.search.set("przyciemnienie");
        let h = paint::search_hits(&s).into_iter().find(|h| h.page == Page::LockScreen).expect("found");
        assert_eq!(h.act(), Act::Goto(Page::LockScreen, "Przyciemnienie".into()));
        s.search.set("");
        s.page = Page::LockScreen;
        s.focus_row = Some(("Przyciemnienie".into(), Instant::now() + Duration::from_secs(9), false));
        s.paint_win(&mut crate::gfx::Canvas::new(W0, 560));
        assert!(s.scroll > 0.0);
        let y = s.focus_y.expect("painted");
        assert!(y > 92.0 && y < 560.0, "{y}");
        // other words and no diacritics find a page too
        for (q, p) in [("jasnosc", Page::Display), ("haslo", Page::Accounts), ("wifi", Page::Network), ("tapeta", Page::Wallpaper)] {
            s.search.set(q);
            assert!(paint::search_hits(&s).iter().any(|h| h.page == p), "{q}");
        }
    }

    fn desk_page(p: Page, v: Value) -> Settings {
        let mut s = Settings::new(p);
        s.cfg.v = v;
        // the preview's monitor, whatever this machine has
        s.d.mons = vec![Mon { name: "T-1".into(), w: 1920, h: 1080, scale: 1.0, ..Default::default() }];
        s
    }
    fn cards(n: usize) -> Value {
        json!({ "order": ["calendar", "weather", "system", "clocks", "music", "note", "time", "photo", "astro", "net"], "desk": { "cards": n } })
    }
    fn thing(s: &Settings, k: &str) -> (f32, f32, f32, f32) {
        s.hits.iter().find(|h| h.4 == Hit::Thing(k.into())).map(|h| (h.0, h.1, h.2, h.3)).unwrap_or_else(|| panic!("no {k} in the preview"))
    }

    // the desktop page: a widget tile's gear and a card's cross lie over their tile / card, so a click on them must
    // not fall through to it; the scrolled rows take no clicks under the preview
    #[test]
    fn desktop_page_hits() {
        if !crate::text::has_ui_font() {
            eprintln!("skipped: no UI font installed (Inter, Noto Sans, DejaVu Sans)");
            return;
        }
        let mut s = desk_page(Page::Desktop, cards(3));
        let mut c = crate::gfx::Canvas::new(1120, 820);
        s.paint_win(&mut c);
        let gears: Vec<_> = s.hits.iter().filter(|h| h.2 <= 28.0 && matches!(h.4, Hit::A(Act::Nav(Page::Widget(_))))).cloned().collect();
        assert!(!gears.is_empty());
        for (x, y, w, h, k) in &gears {
            if *y > 92.0 + s.pin {
                assert!(s.hit_at(x + w / 2.0, y + h / 2.0).as_ref() == Some(k), "covered: {k:?}");
            }
        }
        for k in ["calendar", "weather", "system", "clock"] {
            let t = thing(&s, k);
            assert_eq!(s.hit_at(t.0 + t.2 / 2.0, t.1 + t.3 / 2.0), Some(Hit::Thing(k.into())));
        }
        // pointed at, a card shows its cross
        s.hover = Some(Hit::Thing("system".into()));
        s.paint_win(&mut c);
        let x = s.hits.iter().find(|h| h.2 == 22.0 && h.4 == Hit::A(Act::WidgetShow("system", false))).cloned().expect("a cross");
        assert_eq!(s.hit_at(x.0 + 11.0, x.1 + 11.0), Some(x.4));
        s.scroll = 200.0;
        s.paint_win(&mut c);
        for h in s.hits.clone().iter().filter(|h| matches!(h.4, Hit::A(Act::WidgetShow(_, true)))) {
            let (x, y) = (h.0 + h.2 / 2.0, h.1 + h.3 / 2.0);
            assert!(y > 92.0 + s.pin || s.hit_at(x, y) != Some(h.4.clone()), "a tile under the preview is clickable");
        }
    }

    // a card dragged onto another one's place takes it; free, it stays where it is put; undo brings both back
    #[test]
    fn desk_drag() {
        if !crate::text::has_ui_font() {
            return;
        }
        let mut cx = Cx::detached();
        let mut s = desk_page(Page::Desktop, cards(5));
        let start = s.cfg.v.clone();
        let mut c = crate::gfx::Canvas::new(1120, 820);
        s.paint_win(&mut c);
        let mid = |t: (f32, f32, f32, f32)| (t.0 + t.2 / 2.0, t.1 + t.3 / 2.0);
        let (a, b) = (mid(thing(&s, "calendar")), mid(thing(&s, "clocks")));
        s.take("calendar".into(), a.0, a.1);
        for i in 1..=10 {
            let f = i as f32 / 10.0;
            s.drag_to(a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f, &mut cx);
        }
        s.let_go(&mut cx);
        assert_eq!(s.cfg.shown(), ["weather", "system", "clocks", "calendar", "music"]);
        // written
        assert_eq!(crate::desktop::Cfg::load().shown(), s.cfg.shown());
        s.act(Act::Undo, &mut cx);
        assert_eq!(s.cfg.v, start);
        s.act(Act::Redo, &mut cx);
        assert_eq!(s.cfg.shown()[3], "calendar");
        // free: turning it on moves nothing, a drag moves only the held card
        s.paint_win(&mut c);
        let before = thing(&s, "music");
        s.act(Act::Arrange(true), &mut cx);
        s.paint_win(&mut c);
        assert_eq!(thing(&s, "music"), before);
        let m = mid(before);
        s.take("music".into(), m.0, m.1);
        s.drag_to(m.0 - 60.0, m.1 + 70.0, &mut cx);
        s.let_go(&mut cx);
        s.paint_win(&mut c);
        let now = thing(&s, "music");
        // (it goes on a little, off the card it was let go over and level with the others)
        assert!((now.0 - before.0 + 60.0).abs() < 30.0 && (now.1 - before.1 - 70.0).abs() < 30.0, "{before:?} {now:?}");
        let lay = |s: &mut Settings| crate::desklook::layout(&s.cfg, &mut s.text, 1920, 1080);
        let clear = |s: &mut Settings| {
            let l = lay(s);
            s.cfg.shown().iter().all(|k| !crate::desklook::covered(&l, k))
        };
        assert!(clear(&mut s));
        // widgets taken off and put on, one after another: each gets a place of its own (they used to pile up)
        for k in ["music", "clocks", "system", "calendar"] {
            s.act(Act::WidgetShow(k, false), &mut cx);
        }
        for k in ["note", "time", "photo", "system"] {
            s.act(Act::WidgetShow(k, true), &mut cx);
            assert!(clear(&mut s), "{k}: {:?}", s.cfg.v["desk"]["at"]);
        }
        // the clock in every typeface and layout: the same middle
        let was = lay(&mut s).clock;
        for (k, v) in [("clockf", json!("mono")), ("clockf", json!("wide")), ("clockl", json!("analog")), ("clockl", json!("stack")), ("clock", json!("small"))] {
            s.act(Act::Look("desk", k, v), &mut cx);
            let c = lay(&mut s).clock;
            assert_eq!(c.0 + c.2 / 2.0, was.0 + was.2 / 2.0, "{k}");
        }
        // a click opens the card's page
        let m = mid(thing(&s, "system"));
        s.take("system".into(), m.0, m.1);
        s.let_go(&mut cx);
        assert_eq!(s.page, Page::Widget("system"));
    }

    // the lock screen: the preview's clock and field are dragged to a side or the middle, never in between; a style,
    // a line of text, the desktop's clock, undo
    #[test]
    fn lock_page() {
        if !crate::text::has_ui_font() {
            return;
        }
        let mut cx = Cx::detached();
        let mut s = desk_page(Page::LockScreen, json!({ "lock": { "clock": "small" } }));
        let mut c = crate::gfx::Canvas::new(1120, 820);
        s.paint_win(&mut c);
        let mid = |t: (f32, f32, f32, f32)| (t.0 + t.2 / 2.0, t.1 + t.3 / 2.0);
        let start = s.cfg.v.clone();
        let (a, u) = (mid(thing(&s, "lock-clock")), mid(thing(&s, "lock-who")));
        let (px, py, k) = s.pv;
        for (to, side) in [(0.12, "left"), (0.45, "center"), (0.9, "right")] {
            let a = mid(thing(&s, "lock-clock"));
            s.take("lock-clock".into(), a.0, a.1);
            s.drag_to(px + 1920.0 * k * to, py + 1080.0 * k * 0.4, &mut cx);
            s.let_go(&mut cx);
            s.paint_win(&mut c);
            assert_eq!(s.cfg.s("lock", "align"), side);
        }
        let now = mid(thing(&s, "lock-clock"));
        assert!(now.0 > a.0 && (now.1 - py - 1080.0 * k * 0.4).abs() < 5.0, "{a:?} {now:?}");
        s.take("lock-who".into(), u.0, u.1);
        s.drag_to(px + 40.0, py + 1080.0 * k * 0.5, &mut cx);
        s.let_go(&mut cx);
        assert_eq!((s.cfg.s("lock", "walign"), s.cfg.s("lock", "whop")), ("left".into(), "middle".into()));
        // written; the desktop is untouched
        assert_eq!(crate::desktop::Cfg::load().v["lock"]["walign"], "left");
        assert!(s.cfg.v["desk"].is_null());
        for _ in 0..4 {
            s.act(Act::Undo, &mut cx);
        }
        assert_eq!(s.cfg.v, start);
        s.act(Act::LockPreset(2), &mut cx);
        assert_eq!(crate::locklook::preset_now(&s.cfg), Some(2));
        s.act(Act::LockExtra("weather"), &mut cx);
        s.act(Act::Look("lock", "note", json!("Mój komputer")), &mut cx);
        s.set_num("lock", "clock", 1.0);
        let l = crate::locklook::of(&s.cfg);
        assert_eq!((l.size, l.note.as_str(), l.extra.len()), (320.0, "Mój komputer", 1));
        s.cfg.v["desk"] = json!({ "clock": "small", "clockf": "mono", "clockw": "bold" });
        s.act(Act::LockFromDesk, &mut cx);
        let l = crate::locklook::of(&s.cfg);
        assert_eq!((l.size, l.weight, l.face.as_str(), l.note.as_str()), (96.0, 800.0, "mono", "Mój komputer"));
        s.act(Act::LockReset, &mut cx);
        assert!(s.cfg.v["lock"].is_null() && s.lock_note.text.is_empty());
        // every background and both states paint; asleep the field can be hidden
        for bg in ["wall", "photo", "color"] {
            s.act(Act::Look("lock", "bg", json!(bg)), &mut cx);
            s.act(Act::Look("lock", "whow", json!("wake")), &mut cx);
            for on in [true, false] {
                s.act(Act::LockAwake(on), &mut cx);
                s.paint_win(&mut c);
                assert_eq!(s.hits.iter().any(|h| h.4 == Hit::Thing("lock-who".into())), on);
            }
        }
    }

    // the look: one card's own, given to all, a preset over it, a slider, defaults
    #[test]
    fn desk_looks() {
        if !crate::text::has_ui_font() {
            return;
        }
        let mut cx = Cx::detached();
        let mut s = desk_page(Page::DeskStyle, cards(8));
        let look = |s: &Settings, k: &str| crate::desklook::look(&s.cfg, k);
        s.act(Act::OwnLook("music", true), &mut cx);
        assert_eq!(look(&s, "music"), look(&s, "desk"));
        s.set_num("music", "radius", 0.0);
        s.act(Act::Look("music", "body", json!("solid")), &mut cx);
        assert_eq!((look(&s, "music").radius, look(&s, "note").radius), (0.0, 26.0));
        s.act(Act::LookToAll("music"), &mut cx);
        assert_eq!((look(&s, "note").radius, s.cfg.v["music"]["skin"].is_null()), (0.0, true));
        s.act(Act::Preset(3), &mut cx);
        assert_eq!(crate::desklook::preset_now(&s.cfg), Some(3));
        assert!(look(&s, "note").dark);
        // an own colour, mixed and typed
        s.act(Act::Custom("desk", "tone"), &mut cx);
        s.hex.set("#123456");
        assert!(s.hex_typed(&mut cx));
        assert_eq!(s.cfg.s("desk", "tone"), "#123456");
        s.set_hsl(2, 0.5);
        assert_ne!(s.cfg.s("desk", "tone"), "#123456");
        s.act(Act::DeskReset, &mut cx);
        assert_eq!(crate::desklook::preset_now(&s.cfg), Some(0));
        assert_eq!(s.cfg.cards(), 8);
        // a ninth card replaces the last one, taking one off leaves the others in order
        s.act(Act::WidgetShow("astro", true), &mut cx);
        assert_eq!((s.cfg.cards(), s.cfg.shown()[7].as_str()), (8, "astro"));
        s.act(Act::WidgetShow("weather", false), &mut cx);
        assert_eq!(s.cfg.shown()[..3], ["calendar", "system", "clocks"]);
        // a set saved, the desktop changed, the set back
        let want = s.cfg.v.clone();
        s.set_name.set("Praca");
        s.act(Act::SetSave, &mut cx);
        s.act(Act::Preset(6), &mut cx);
        s.act(Act::SetLoad("Praca".into()), &mut cx);
        assert_eq!(s.cfg.v, want);
        for p in [Page::DeskSets, Page::DeskStyle, Page::DeskClock, Page::Widget("music")] {
            s.page = p;
            s.paint_win(&mut crate::gfx::Canvas::new(W0, H0));
            assert!(s.pin > 100.0);
        }
        s.act(Act::SetDelete("Praca".into()), &mut cx);
        assert!(s.dv.sets.is_empty());
        let _ = std::fs::remove_dir_all(crate::desktop::Cfg::dir());
    }
}
