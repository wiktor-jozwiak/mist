// Mist Settings pages as data: a page is a list of blocks (section captions, cards of rows, the wallpaper
// grid, colour swatches...), each row a title, a subtitle and one control. The pages are built from the
// current state on every paint (cheap: a few hundred small strings), so a change shows at once and the
// search can read every row of every page.
use super::backend::{self, MIME_CATS};
use super::{Fid, Settings, Sl};
use crate::desktop::{groups, widget_icon, widget_name, WIDGETS};
use crate::files::smart::fold;
use crate::gfx::Rgba;
use serde_json::{json, Value};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Page {
    Home,
    Network,
    Bluetooth,
    Display,
    Sound,
    // the mouse, the touchpad and the keyboard
    Mouse,
    Power,
    Wallpaper,
    Colors,
    Desktop,
    // its other tabs (deskui.rs): the cards' look, the clock, the saved arrangements
    DeskStyle,
    DeskClock,
    DeskSets,
    // one desktop widget's settings (its key in desktop::WIDGETS)
    Widget(&'static str),
    LockScreen,
    Multitask,
    Notif,
    Apps,
    Installed,
    Keys,
    // the language, the clock and the time zone
    Time,
    Access,
    Storage,
    Updates,
    About,
    Accounts,
}
use Page::*;

// The sidebar, in groups by what one is after. No page exists only to link to others.
pub const SIDEBAR: [&[Page]; 6] = [
    &[Home],
    &[Network, Bluetooth],
    &[Display, Sound, Mouse, Power],
    &[Wallpaper, Colors, Desktop, LockScreen],
    &[Multitask, Notif, Apps],
    &[Time, Access, Updates, About],
];
pub const ALL: [Page; 25] = [Home, Network, Bluetooth, Display, Sound, Mouse, Power, Wallpaper, Colors, Desktop, DeskStyle, DeskClock, DeskSets, LockScreen, Multitask, Notif, Apps, Installed, Keys, Time, Access, Storage, Updates, About, Accounts];
// names of pages that were merged into another one: old links and scripts still open the right place
const ALIASES: [(&str, Page); 7] = [("personalization", Colors), ("widgets", Desktop), ("language", Time), ("default-apps", Apps), ("keyboard", Mouse), ("multitask", Multitask), ("general", Home)];

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Home => "Strona główna",
            Network => "Sieć i Internet",
            Bluetooth => "Bluetooth",
            Display => "Ekran",
            Sound => "Dźwięk",
            Mouse => "Mysz i klawiatura",
            Power => "Zasilanie i blokada",
            Wallpaper => "Tapeta",
            Colors => "Motyw i kolory",
            Desktop => "Pulpit i widżety",
            DeskStyle => "Wygląd kart",
            DeskClock => "Zegar i data",
            DeskSets => "Zestawy pulpitu",
            Widget(k) => widget_name(k),
            LockScreen => "Ekran blokady",
            Multitask => "Okna i pulpity",
            Notif => "Powiadomienia",
            Apps => "Aplikacje",
            Installed => "Zainstalowane aplikacje",
            Keys => "Skróty klawiszowe",
            Time => "Język i czas",
            Access => "Dostępność",
            Storage => "Dyski",
            Updates => "Aktualizacje",
            About => "Informacje",
            Accounts => "Konta",
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Home => "home",
            Network => "network",
            Bluetooth => "bluetooth",
            Display => "display",
            Sound => "sound",
            Mouse => "mouse",
            Power => "power",
            Wallpaper => "wallpaper",
            Colors => "colors",
            Desktop => "desktop",
            DeskStyle => "desk-style",
            DeskClock => "desk-clock",
            DeskSets => "desk-sets",
            Widget(k) => k,
            LockScreen => "lockscreen",
            Multitask => "multitasking",
            Notif => "notifications",
            Apps => "apps",
            Installed => "installed",
            Keys => "shortcuts",
            // not "time": that is a desktop widget's key
            Time => "datetime",
            Access => "accessibility",
            Storage => "storage",
            Updates => "updates",
            About => "about",
            Accounts => "accounts",
        }
    }
    pub fn from_id(s: &str) -> Option<Page> {
        ALL.iter().copied().find(|p| p.id() == s).or_else(|| WIDGETS.iter().find(|w| w.0 == s).map(|w| Widget(w.0))).or_else(|| ALIASES.iter().find(|a| a.0 == s).map(|a| a.1))
    }
    pub fn icon(self) -> &'static str {
        match self {
            Home => "home",
            Network => "world",
            Bluetooth => "bluetooth",
            Display => "device-desktop",
            Sound => "volume",
            Mouse => "mouse",
            Power => "power",
            Wallpaper => "photo",
            Colors => "palette",
            Desktop => "layout-dashboard",
            DeskStyle => "palette",
            DeskClock => "clock",
            DeskSets => "star",
            Widget(k) => widget_icon(k),
            LockScreen => "lock",
            Multitask => "app-window",
            Notif => "bell",
            Apps | Installed => "apps",
            Keys => "keyboard",
            Time => "language",
            Access => "accessible",
            Storage => "database",
            Updates => "refresh",
            About => "info-circle",
            Accounts => "user-circle",
        }
    }
    // the sidebar tile colour
    pub fn tint(self) -> Rgba {
        let h = match self {
            Home => "#5b8def",
            Network => "#1ea7e8",
            Bluetooth => "#0a84ff",
            Display => "#3d7bf7",
            Sound => "#ff375f",
            Mouse => "#8a7f74",
            Power => "#30b454",
            Wallpaper => "#40b8c8",
            Colors => "#b44fe8",
            Desktop | DeskStyle | DeskClock | DeskSets | Widget(_) => "#5e5ce6",
            LockScreen => "#4a5fc1",
            Multitask => "#3d7bf7",
            Notif => "#ff453a",
            Apps | Installed => "#f5870a",
            Keys => "#7d8ba3",
            Time => "#1fb5a3",
            Access => "#0a84ff",
            Storage => "#6b7486",
            Updates => "#5e5ce6",
            _ => "#7d8ba3",
        };
        Rgba::hex(h)
    }
    pub fn parent(self) -> Option<Page> {
        match self {
            Widget(_) | DeskStyle | DeskClock | DeskSets => Some(Desktop),
            Installed => Some(Apps),
            Keys => Some(Mouse),
            Storage => Some(About),
            _ => None,
        }
    }
    // the sidebar entry it belongs to
    pub fn top(self) -> Page {
        self.parent().map(Page::top).unwrap_or(self)
    }
    // other words people search for, Polish and English (no diacritics: the search folds them)
    pub fn words(self) -> &'static str {
        match self {
            Network => "wifi wi-fi internet lan ethernet vpn ip dns samolot network airplane",
            Bluetooth => "sluchawki pad parowanie urzadzenia headphones pairing devices",
            Display => "monitor rozdzielczosc skala hz odswiezanie jasnosc noc hdr screen resolution scale refresh night",
            Sound => "glosnosc glosniki mikrofon audio volume speakers microphone",
            Mouse => "touchpad kursor wskaznik uklad klawiatury numlock pointer keyboard layout",
            Power => "bateria uspienie wygaszanie blokada wydajnosc battery sleep idle performance shutdown",
            Wallpaper => "tlo zdjecie scena background photo live",
            Colors => "akcent wyglad ciemny personalizacja theme accent dark personalization",
            Desktop => "zegar karty widgety pogoda uklad widgets clock cards weather layout",
            DeskStyle => "styl kolor szklo przezroczystosc poswiata rogi krawedz cien style glass transparency glow corners edge shadow preset",
            DeskClock => "czcionka kroj godzina font typeface size",
            DeskSets => "zapisz uklad profil save layout profile",
            LockScreen => "blokada zegar lock",
            Multitask => "gesty rogi przyciaganie workspace snap corners gestures",
            Notif => "nie przeszkadzac cisza dnd quiet disturb",
            Apps => "domyslne przegladarka default browser",
            Keys => "skroty bind hotkeys shortcuts",
            Time => "data godzina strefa zegar jezyk language timezone date clock",
            Access => "lupa kontrast animacje rozmiar tekstu kursor zoom contrast text size motion",
            Storage => "miejsce pamiec dysk disk space",
            Updates => "pakiety wersja pacman upgrade packages version",
            About => "specyfikacja procesor karta kernel jadro system specs",
            Accounts => "haslo uzytkownik awatar password user",
            _ => "",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Act {
    Nav(Page),
    // a search result: the page, scrolled to the row with this title and lit for a moment
    Goto(Page, String),
    Back,
    Lang(&'static str),
    Accent(u32),
    Theme(String),
    Contrast(bool),
    Motion(bool),
    TextScale(u32),
    Night(bool),
    Airplane(bool),
    Vpn(String, bool),
    Output(String, bool),
    Dnd(bool),
    NotifClear,
    WallLive(String),
    WallPhoto(String),
    WallMusic(bool),
    WallTempo(&'static str),
    Gallery,
    // widgets.json: an option set, a chip of a multi-choice group flipped, a widget into a place, shown / hidden
    Desk(&'static str, &'static str, Value),
    DeskChip(&'static str, &'static str, Value),
    DeskSlot(usize, &'static str),
    WidgetShow(&'static str, bool),
    // the desktop's pages (deskui.rs). A look or clock setting: "desk" for all cards, or a card with its own look
    Look(&'static str, &'static str, Value),
    // the sliders of an own colour open / closed for that setting
    Custom(&'static str, &'static str),
    // a card's look: its own / like the others, given to all; the defaults of the cards, the clock, all, one widget
    OwnLook(&'static str, bool),
    LookToAll(&'static str),
    LookReset,
    ClockReset,
    DeskReset,
    WidgetReset(&'static str),
    Preset(usize),
    // the lock screen (lockui.rs): a ready look, the defaults, the desktop's clock, a line under the clock, the
    // preview with somebody there
    LockPreset(usize),
    LockReset,
    LockFromDesk,
    LockExtra(&'static str),
    LockAwake(bool),
    // its background: a file from the disk, a live scene's still, the shown own picture removed
    LockPick,
    LockScene(String),
    LockForget,
    Width(&'static str, &'static str),
    // the places: free (true) or by themselves; free ones lined up again
    Arrange(bool),
    Tidy,
    Undo,
    Redo,
    // the saved arrangements: the typed name, a set's name; ask before deleting
    SetSave,
    SetLoad(String),
    SetAsk(Option<String>),
    SetDelete(String),
    // the weather place: a search result picked
    Place(usize),
    // the weather place from the IP address, on / off
    PlaceAuto,
    Primary(String),
    Restart,
    Sink(String),
    Source(String),
    SinkMute,
    SourceMute,
    AppMute(usize),
    BtPower(bool),
    BtScan(bool),
    BtConn(String, bool),
    BtPair(String),
    Wifi(String),
    WifiOn(bool),
    NetEditor,
    Idle(&'static str, u32),
    Profile(String),
    // a settings.json key (the shell re-reads it)
    Setting(&'static str, Value),
    // the battery charge limit: 80 % on, 100 % off
    ChargeLimit(bool),
    SessionMenu,
    Lock,
    LockPreview,
    Scale(String, f64),
    Comp(&'static str, String),
    DefApp(usize, String),
    Launch(String),
    Ntp(bool),
    Tz(String),
    Passwd,
    Update,
    CheckUpdates,
    // install the newest Mist release / restart the shell and Settings on it
    MistUpdate,
    MistRestart,
    Open(String),
    EditComp,
    // record a shortcut for this bind (keys, action) / a new one (None) for the typed command
    KeyGrab(Option<(String, String)>),
    KeysReset,
    CopyInfo,
    Zoom(&'static str),
    Url(String),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Btn {
    Plain,
    Primary,
}

pub enum Ctl {
    None,
    Text(String),
    Toggle(bool, Act),
    Seg(Vec<(String, bool, Act)>),
    // one of many: the current one on a button that opens a list
    Pick(Vec<(String, bool, Act)>),
    // a row of a list to choose one from (a device): the whole row picks it
    Radio(bool, Act),
    // chips under the title (they wrap)
    Chips(Vec<(String, bool, Act)>),
    // colours to pick from, the chosen one's name on their left
    Dots(Vec<(Rgba, String, bool, Act)>),
    Slider(f32, Sl, bool, Act),
    // a number on a slider: the fraction, the value as text
    Num(Sl, f32, String),
    Button(String, Act, Btn),
    Buttons(Vec<(String, Act, Btn)>),
    Chev,
    Field(Fid, &'static str),
    // a usage bar: fraction, the text over it
    Bar(f32, String),
    Keys(Vec<String>),
}

pub struct Row {
    pub icon: &'static str,
    // an app icon (theme name) instead of the glyph
    pub app_icon: String,
    pub title: String,
    pub sub: String,
    pub ctl: Ctl,
    // the whole row is a button
    pub act: Option<Act>,
    // the search result the arrow keys are on
    pub lit: bool,
}
impl Row {
    pub fn new(icon: &'static str, title: &str, sub: &str, ctl: Ctl) -> Row {
        Row { icon, app_icon: String::new(), title: title.into(), sub: sub.into(), ctl, act: None, lit: false }
    }
    pub fn nav(icon: &'static str, title: &str, sub: &str, to: Page) -> Row {
        Row { icon, app_icon: String::new(), title: title.into(), sub: sub.into(), ctl: Ctl::Chev, act: Some(Act::Nav(to)), lit: false }
    }
    pub fn on(mut self, a: Act) -> Row {
        self.act = Some(a);
        self
    }
    fn app(mut self, icon: &str) -> Row {
        self.app_icon = icon.into();
        self
    }
}

pub struct Thumb {
    pub key: String,
    pub path: String,
    pub name: String,
    pub on: bool,
    pub act: Act,
}

pub struct Tile {
    // whose icon it shows
    pub page: Page,
    pub title: String,
    pub sub: String,
    pub act: Act,
}

pub enum Block {
    Caption(String),
    Card(Vec<Row>),
    // the page's hero: picture (a thumbnail path), title, lines, a button
    Hero { pic: String, initials: String, title: String, lines: Vec<String>, act: Option<(String, Act)> },
    Thumbs(Vec<Thumb>),
    Swatches(Vec<(u32, &'static str, bool)>),
    // the ready looks, the saved arrangements (deskui.rs)
    Presets,
    LockPresets,
    Sets,
    // the widgets as tiles: (key, on the desktop)
    Gallery { title: String, hint: String, items: Vec<(&'static str, bool)> },
    Tiles(Vec<Tile>),
    Note(String),
}

fn chips<T: Clone>(items: &[(T, &str)], cur: &T, act: impl Fn(T) -> Act) -> Vec<(String, bool, Act)>
where
    T: PartialEq,
{
    items.iter().map(|(v, l)| (l.to_string(), v == cur, act(v.clone()))).collect()
}

pub fn mins(s: u32) -> String {
    match s {
        0 => "Nigdy".into(),
        s if s < 3600 => format!("{} min", s / 60),
        s => format!("{} godz.", s / 3600),
    }
}

pub const ACCENTS: [(u32, &str); 10] = [
    (0x0a84ff, "Niebieski"),
    (0x5e5ce6, "Indygo"),
    (0xbf5af2, "Fioletowy"),
    (0xff375f, "Różowy"),
    (0xff453a, "Czerwony"),
    (0xff9f0a, "Pomarańczowy"),
    (0xffd60a, "Żółty"),
    (0x30d158, "Zielony"),
    (0x40c8b8, "Morski"),
    (0x8e8e93, "Grafitowy"),
];

const IDLE_OPTS: [u32; 8] = [60, 120, 300, 600, 900, 1800, 3600, 0];

const KB_LAYOUTS: [(&str, &str); 10] = [("pl", "Polski"), ("us", "Angielski (USA)"), ("gb", "Angielski (UK)"), ("de", "Niemiecki"), ("fr", "Francuski"), ("es", "Hiszpański"), ("it", "Włoski"), ("ua", "Ukraiński"), ("cz", "Czeski"), ("ru", "Rosyjski")];

// a widget option's row icon
fn opt_icon(key: &str) -> &'static str {
    match key {
        "hero" => "numbers",
        "metric" => "gauge",
        "hours" | "clock" => "clock",
        "days" | "week" | "view" => "calendar",
        "insights" => "info-circle",
        "vitals" | "show" => "eye",
        "foot" => "layout-dashboard",
        "style" => "palette",
        "next" => "bell",
        "cities" => "world",
        _ => "circle-check",
    }
}
pub fn place_label(v: &Value) -> String {
    let mut s = v["city"].as_str().unwrap_or("").to_string();
    for k in ["district", "region", "country"] {
        if let Some(x) = v[k].as_str().filter(|x| !x.is_empty() && *x != s) {
            s.push_str(", ");
            s.push_str(x);
        }
    }
    s
}

impl Settings {
    // a widgets.json group as one row: show / hide is a switch, a few short choices a segmented control,
    // the rest (and every multi-choice group) chips
    fn cfg_row(&self, card: &'static str, key: &'static str, icon: &'static str, title: &str, sub: &str) -> Row {
        let Some(gr) = groups(card).into_iter().find(|g| g.key == key) else { return Row::new(icon, title, sub, Ctl::None) };
        let cur = self.cfg.opt(card, key);
        let short = gr.opts.len() <= 4 && gr.opts.iter().map(|o| o.1.chars().count()).sum::<usize>() <= 40;
        let ctl = if key == "clockc" {
            Ctl::Dots(gr.opts.iter().map(|(v, l)| (crate::desktop::clock_colour(v.as_str().unwrap_or("")), l.to_string(), *v == cur, Act::Desk(card, key, v.clone()))).collect())
        } else if gr.multi {
            let on = cur.as_array().cloned().unwrap_or_default();
            Ctl::Chips(gr.opts.iter().map(|(v, l)| (l.to_string(), on.contains(v), Act::DeskChip(card, key, v.clone()))).collect())
        } else if gr.opts.len() == 2 && gr.opts.iter().any(|o| o.0 == "show") && gr.opts.iter().any(|o| o.0 == "hide") {
            let on = cur == "show";
            Ctl::Toggle(on, Act::Desk(card, key, json!(if on { "hide" } else { "show" })))
        } else if short {
            Ctl::Seg(gr.opts.iter().map(|(v, l)| (l.to_string(), *v == cur, Act::Desk(card, key, v.clone()))).collect())
        } else {
            Ctl::Chips(gr.opts.iter().map(|(v, l)| (l.to_string(), *v == cur, Act::Desk(card, key, v.clone()))).collect())
        };
        let sub = if sub.is_empty() && gr.multi && gr.max > 0 { format!("Najwyżej {}", gr.max) } else { sub.to_string() };
        Row::new(icon, title, &sub, ctl)
    }
    // the weather place: the field, then what `mistd geo` found for it
    fn place_blocks(&self, b: &mut Vec<Block>) {
        let d = &self.d;
        b.push(Block::Card(vec![
            Row::new("map-pin", "Miejsce pogody", if d.place.is_empty() { "Nie ustawiono" } else { &d.place }, Ctl::Field(Fid::Place, "Miasto lub 52.23, 21.01")),
            Row::new("world", "Wykrywaj z adresu IP", "Miasto z ipinfo.io, które widzi Twój adres IP; wybrane miasto to wyłącza", Ctl::Toggle(d.place_auto, Act::PlaceAuto)),
        ]));
        if self.place_q.text.trim().chars().count() >= 2 {
            if d.found.is_empty() {
                b.push(Block::Note(if d.geo_busy { "Szukam…" } else { "Nic nie znaleziono" }.into()));
            } else {
                b.push(Block::Card(d.found.iter().enumerate().map(|(i, v)| Row::new("map-pin", &place_label(v), "", Ctl::Button("Wybierz".into(), Act::Place(i), Btn::Plain))).collect()));
            }
        }
    }
    pub fn blocks(&self, p: Page) -> Vec<Block> {
        let d = &self.d;
        let mut b: Vec<Block> = Vec::new();
        match p {
            Home => {
                let host = d.info.iter().find(|i| i.0 == "Nazwa urządzenia").map(|i| i.1.clone()).unwrap_or_default();
                let os = d.info.iter().find(|i| i.0 == "System").map(|i| i.1.clone()).unwrap_or_default();
                let (pic, _) = self.wall_now();
                b.push(Block::Hero { pic, initials: String::new(), title: if host.is_empty() { "Mist".into() } else { host }, lines: vec![os, format!("{} · {}", d.user.1, d.user.0)], act: Some(("Zmień tapetę".into(), Act::Nav(Wallpaper))) });
                let net = d.net.as_ref().map(|n| if n.up { n.conn.clone() } else { "Brak połączenia".into() }).unwrap_or_else(|| "…".into());
                let bt = d.bt.as_ref().map(|b| if !b.on { "Wyłączony".to_string() } else { match b.devs.iter().filter(|x| x.connected).count() { 0 => "Włączony".into(), n => format!("Połączone: {n}") } }).unwrap_or_else(|| "…".into());
                let upd = match &d.updates {
                    Some(Ok(v)) if v.is_empty() => "System jest aktualny".to_string(),
                    Some(Ok(v)) => format!("Dostępne: {}", v.len()),
                    Some(Err(_)) => "Nie sprawdzono".into(),
                    None => "Sprawdzam…".into(),
                };
                let mist_new = d.mistver.as_ref().filter(|v| v.outdated());
                let upd = match mist_new {
                    Some(v) => format!("Nowy Mist {}", v.latest),
                    None => upd,
                };
                if let Some(v) = mist_new {
                    b.push(Block::Card(vec![mist_row(v, &d.mistup)]));
                }
                b.push(Block::Tiles(vec![
                    Tile { page: Network, title: "Internet".into(), sub: net, act: Act::Nav(Network) },
                    Tile { page: Bluetooth, title: "Bluetooth".into(), sub: bt, act: Act::Nav(Bluetooth) },
                    Tile { page: Updates, title: "Aktualizacje".into(), sub: upd, act: Act::Nav(Updates) },
                    Tile {
                        page: Storage,
                        title: "Dyski".into(),
                        sub: d.drives.first().map(|x| format!("wolne {} z {}", crate::files::fs::size(x.free), crate::files::fs::size(x.size))).unwrap_or_default(),
                        act: Act::Nav(Storage),
                    },
                ]));
                // what one changes several times a day, without opening a page
                b.push(Block::Caption("Szybkie ustawienia".into()));
                let mut quick = Vec::new();
                if let Some(x) = d.snd.as_ref().and_then(|s| s.sinks.iter().find(|x| x.name == s.sink)) {
                    quick.push(Row::new(if x.mute { "volume-off" } else { "volume" }, "Głośność", &x.desc, Ctl::Slider(x.vol, Sl::Sink, x.mute, Act::SinkMute)));
                }
                quick.push(Row::new("moon", "Nocne światło", "Cieplejsze barwy ekranu wieczorem", Ctl::Toggle(d.night, Act::Night(!d.night))));
                quick.push(Row::new("bell-off", "Nie przeszkadzać", "Powiadomienia trafiają tylko do centrum, bez dźwięku i dymków", Ctl::Toggle(d.dnd, Act::Dnd(!d.dnd))));
                b.push(Block::Card(quick));
            }
            Display => {
                let comp = backend::under_mist_comp();
                let mut rows = vec![Row::new("moon", "Nocne światło", "Cieplejsze barwy (ok. 4000 K) mniej męczą oczy", Ctl::Toggle(d.night, Act::Night(!d.night)))];
                if comp {
                    let vrr = backend::comp_get("vrr");
                    rows.push(Row::new("bolt", "Zmienna częstotliwość (VRR)", "Adaptive Sync dla gier i filmów na pełnym ekranie", Ctl::Toggle(vrr == "fullscreen", Act::Comp("vrr", if vrr == "fullscreen" { "off".into() } else { "fullscreen".into() }))));
                }
                let cur = crate::paths::primary_monitor();
                if d.mons.len() > 1 {
                    let saved = backend::read_json("settings.json")["primary"].as_str().unwrap_or(cur).to_string();
                    rows.push(Row::new("star", "Monitor główny", "Pulpit, dok, wyspa i powiadomienia", Ctl::Seg(d.mons.iter().map(|m| (m.name.clone(), m.name == saved, Act::Primary(m.name.clone()))).collect())));
                    if saved != cur {
                        rows.push(Row::new("refresh", "Zmiana zadziała po ponownym uruchomieniu powłoki", "Pasek, dok i pulpit wstaną od nowa po sekundzie", Ctl::Button("Uruchom ponownie".into(), Act::Restart, Btn::Primary)));
                    }
                }
                b.push(Block::Card(rows));
                if d.mons.is_empty() {
                    b.push(Block::Note("Brak informacji o monitorach (kompozytor nie odpowiada).".into()));
                }
                for m in &d.mons {
                    b.push(Block::Caption(if m.desc.is_empty() { m.name.clone() } else { format!("{} · {}", m.name, m.desc) }));
                    let scales: Vec<(String, bool, Act)> = [1.0, 1.25, 1.5, 1.75, 2.0].iter().map(|s| (format!("{}%", (s * 100.0) as i32), (m.scale - s).abs() < 0.01, Act::Scale(m.name.clone(), *s))).collect();
                    let mut rows = vec![
                        Row::new("zoom-in", "Skalowanie", if comp { "Rozmiar tekstu, aplikacji i elementów" } else { "Ustawiane w konfiguracji Hyprlanda" }, if comp { Ctl::Seg(scales) } else { Ctl::Text(format!("{}%", (m.scale * 100.0).round())) }),
                        Row::new("arrows-maximize", "Rozdzielczość", "Tryb ekranu ustawiony przez kompozytor", Ctl::Text(format!("{} × {} · {:.0} Hz", m.w, m.h, m.hz))),
                    ];
                    if d.mons.len() > 1 {
                        rows.push(Row::new("layout-grid", "Położenie", "Od lewej, w pikselach logicznych", Ctl::Text(format!("{}, {}", m.x, m.y))));
                        // not the shell's monitor: the dock and the island would go with it
                        if comp && m.name != cur {
                            rows.push(Row::new("device-desktop", "Obraz na tym monitorze", "Okna przejdą na inny monitor", Ctl::Button("Wyłącz monitor".into(), Act::Output(m.name.clone(), false), Btn::Plain)));
                        }
                    }
                    b.push(Block::Card(rows));
                }
                for name in &d.mons_off {
                    b.push(Block::Caption(name.clone()));
                    b.push(Block::Card(vec![Row::new("device-desktop", "Monitor wyłączony", "Zostaje wyłączony do odłączenia albo ponownego uruchomienia", Ctl::Button("Włącz monitor".into(), Act::Output(name.clone(), true), Btn::Plain))]));
                }
            }
            Sound => {
                if let Some(s) = &d.snd {
                    let sink = s.sinks.iter().find(|x| x.name == s.sink).cloned().unwrap_or_default();
                    let src = s.sources.iter().find(|x| x.name == s.source).cloned().unwrap_or_default();
                    b.push(Block::Caption("Wyjście".into()));
                    let mut rows = vec![Row::new(if sink.mute { "volume-off" } else { "volume" }, "Głośność", &sink.desc, Ctl::Slider(sink.vol, Sl::Sink, sink.mute, Act::SinkMute))];
                    rows.extend(s.sinks.iter().map(|x| Row::new("speakerphone", &x.desc, "", Ctl::Radio(x.name == s.sink, Act::Sink(x.name.clone())))));
                    b.push(Block::Card(rows));
                    b.push(Block::Caption("Wejście".into()));
                    let mut rows = vec![Row::new("microphone", "Mikrofon", &src.desc, Ctl::Slider(src.vol, Sl::Source, src.mute, Act::SourceMute))];
                    rows.extend(s.sources.iter().map(|x| Row::new("microphone", &x.desc, "", Ctl::Radio(x.name == s.source, Act::Source(x.name.clone())))));
                    b.push(Block::Card(rows));
                    if !s.apps.is_empty() {
                        b.push(Block::Caption("Aplikacje".into()));
                        b.push(Block::Card(s.apps.iter().enumerate().map(|(i, a)| Row::new("music", &a.name, &a.media, Ctl::Slider(a.vol, Sl::App(i), a.mute, Act::AppMute(i))).app(&a.icon)).collect()));
                    }
                } else {
                    b.push(Block::Note("Wczytuję urządzenia dźwięku…".into()));
                }
            }
            Notif => {
                b.push(Block::Card(vec![
                    Row::new("bell-off", "Nie przeszkadzać", "Powiadomienia trafiają tylko do centrum, bez dźwięku i dymków", Ctl::Toggle(d.dnd, Act::Dnd(!d.dnd))),
                    Row::new("history", "Historia powiadomień", &format!("W centrum powiadomień: {}", d.notif_count), Ctl::Button("Wyczyść".into(), Act::NotifClear, Btn::Plain)),
                ]));
                // automatic quiet: hours, fullscreen, screen sharing (settings.json "dnd_auto")
                let a = &d.dnd_auto;
                let hours = a["hours"].as_str().unwrap_or("").to_string();
                let fs = a["fullscreen"].as_bool().unwrap_or(true);
                let share = a["sharing"].as_bool().unwrap_or(true);
                let set = |k: &str, v: Value| {
                    let mut o = a.clone();
                    if !o.is_object() {
                        o = serde_json::json!({});
                    }
                    o[k] = v;
                    Act::Setting("dnd_auto", o)
                };
                b.push(Block::Caption("Automatycznie".into()));
                b.push(Block::Card(vec![
                    Row::new("moon", "W godzinach ciszy", "Bez dymków i dźwięku, powiadomienia czekają w centrum", Ctl::Pick([("", "Nigdy"), ("22:00-07:00", "22:00–7:00"), ("23:00-07:00", "23:00–7:00"), ("00:00-08:00", "0:00–8:00")].iter().map(|(v, l)| (l.to_string(), hours == *v, set("hours", Value::String(v.to_string())))).collect())),
                    Row::new("device-desktop", "Przy pełnym ekranie", "Gra lub film na pełnym ekranie", Ctl::Toggle(fs, set("fullscreen", Value::Bool(!fs)))),
                    Row::new("screen-share", "Gdy udostępniasz ekran", "Prezentacja, rozmowa wideo", Ctl::Toggle(share, set("sharing", Value::Bool(!share)))),
                ]));
                b.push(Block::Note("Pilne powiadomienia przychodzą zawsze. Centrum powiadomień otworzysz klawiszami Super+A.".into()));
            }
            Power => {
                let (lock, off) = (d.idle.0, d.idle.1);
                let opts = IDLE_OPTS;
                b.push(Block::Caption("Ekran i blokada".into()));
                b.push(Block::Card(vec![
                    Row::new("lock", "Zablokuj po bezczynności", "Filmy i muzyka w przeglądarce wstrzymują blokadę.", Ctl::Pick(opts.iter().map(|s| (mins(*s), *s == lock, Act::Idle("lock", *s))).collect())),
                    Row::new("device-desktop", "Wyłącz ekran po", "", Ctl::Pick(opts.iter().map(|s| (mins(*s), *s == off, Act::Idle("off", *s))).collect())),
                ]));
                if !d.profiles.is_empty() {
                    let name = |p: &str| match p {
                        "performance" => "Wydajność",
                        "balanced" => "Zrównoważony",
                        "power-saver" => "Oszczędzanie",
                        p => p,
                    }
                    .to_string();
                    b.push(Block::Caption("Zasilanie".into()));
                    b.push(Block::Card(vec![Row::new("gauge", "Profil zasilania", "", Ctl::Seg(d.profiles.iter().map(|p| (name(p), *p == d.profile, Act::Profile(p.clone()))).collect()))]));
                }
                // laptops whose battery takes a limit: stop at 80 % (longer battery life when mostly plugged in)
                if let Some((_, v)) = backend::charge_limit() {
                    let on = v < 100;
                    b.push(Block::Card(vec![Row::new("battery-charging", "Ładuj do 80%", &if on { format!("Ładowanie kończy się na {v}% · bateria starzeje się wolniej") } else { "Bateria starzeje się wolniej, gdy laptop zwykle jest podłączony".into() }, Ctl::Toggle(on, Act::ChargeLimit(!on)))]));
                }
                b.push(Block::Card(vec![Row::new("power", "Wyłącz, uruchom ponownie, uśpij", "Menu sesji (Super+Alt+C)", Ctl::Button("Otwórz".into(), Act::SessionMenu, Btn::Plain))]));
            }
            Storage => {
                let rows: Vec<Row> = d
                    .drives
                    .iter()
                    .map(|x| {
                        let used = if x.size > 0 { 1.0 - x.free as f32 / x.size as f32 } else { 0.0 };
                        Row::new(if x.removable { "usb" } else { "database" }, &x.name, &format!("{} · wolne {} z {}", x.path, crate::files::fs::size(x.free), crate::files::fs::size(x.size)), Ctl::Bar(used, format!("{}%", (used * 100.0).round()))).on(Act::Open(x.path.clone()))
                    })
                    .collect();
                b.push(Block::Card(rows));
                b.push(Block::Card(vec![Row::new("trash", "Pamięć podręczna pakietów", "Zostawia trzy ostatnie wersje każdego pakietu (paccache)", Ctl::Button("Wyczyść".into(), Act::Comp("__paccache", String::new()), Btn::Plain))]));
            }
            Multitask => {
                let comp = backend::under_mist_comp();
                let swipe = backend::comp_get("swipe");
                let swipe = if swipe.is_empty() { "3".to_string() } else { swipe };
                let sw = backend::comp_get("swallow") == "on";
                b.push(Block::Caption("Przyciąganie okien".into()));
                b.push(Block::Card(vec![
                    Row::new("layout-dashboard", "Układy przyciągania", "Super+Z lub najedź na przycisk maksymalizacji", Ctl::Keys(vec!["Super".into(), "Z".into()])),
                    Row::new("arrows-maximize", "Przyciągnij do krawędzi", "Przeciągnij okno do krawędzi lub rogu ekranu", Ctl::Keys(vec!["Super".into(), "←→↑↓".into()])),
                ]));
                if comp {
                    b.push(Block::Caption("Pulpity".into()));
                    b.push(Block::Card(vec![
                        Row::new("hand-finger", "Gest przełączania pulpitów", "Przesunięcie w poziomie na touchpadzie", Ctl::Seg(chips(&[("3".to_string(), "3 palce"), ("4".to_string(), "4 palce"), ("off".to_string(), "Wyłączony")], &swipe, |v| Act::Comp("swipe", v)))),
                        Row::new("layout-dashboard", "Pulpity pionowo", "Jak w niri: pulpity jeden pod drugim, przełączanie i gest w górę / w dół", {
                            let v = backend::comp_get("workspaces") == "vertical";
                            Ctl::Toggle(v, Act::Comp("workspaces", if v { "horizontal".into() } else { "vertical".into() }))
                        }),
                        Row::new("terminal", "Ukrywaj terminal", "Okno uruchomione z terminala zastępuje go, aż się zamknie", Ctl::Toggle(sw, Act::Comp("swallow", if sw { "off".into() } else { "on".into() }))),
                        Row::new("layout-grid", "Przegląd okien", "Wszystkie pulpity i ich okna; strzałki, Tab i Enter (Super+G)", Ctl::Button("Pokaż".into(), Act::Comp("__overview", String::new()), Btn::Plain)),
                    ]));
                    // hot corners: what pushing the pointer into a screen corner does
                    let spot = "exec mist-ui-bin msg mist toggle spotlight".to_string();
                    let opts = [("off".to_string(), "Nic"), ("overview".to_string(), "Przegląd"), (spot, "Spotlight"), ("showdesktop".to_string(), "Pulpit")];
                    let mut rows = Vec::new();
                    for (k, label) in [("tl", "Lewy górny róg"), ("tr", "Prawy górny róg"), ("bl", "Lewy dolny róg"), ("br", "Prawy dolny róg")] {
                        let key: &'static str = match k { "tl" => "corner tl", "tr" => "corner tr", "bl" => "corner bl", _ => "corner br" };
                        let cur = backend::comp_get(key);
                        let cur = if cur.is_empty() { "off".to_string() } else { cur };
                        rows.push(Row::new("border-corners", label, "", Ctl::Seg(chips(&opts, &cur, move |v| Act::Comp(key, v)))));
                    }
                    b.push(Block::Caption("Gorące rogi".into()));
                    b.push(Block::Card(rows));
                }
                // workspace names: the bar shows the name over an empty desktop (Enter saves)
                {
                    const NAMES: [&str; 6] = ["Pulpit 1", "Pulpit 2", "Pulpit 3", "Pulpit 4", "Pulpit 5", "Pulpit 6"];
                    b.push(Block::Caption("Nazwy pulpitów".into()));
                    b.push(Block::Card((0..6u8).map(|i| Row::new("layout-dashboard", NAMES[i as usize], "", Ctl::Field(super::Fid::WsName(i), "Np. Praca"))).collect()));
                }
            }
            About => {
                let icon = |k: &str| match k {
                    "Nazwa urządzenia" => "device-desktop",
                    "System" => "package",
                    "Jądro" => "terminal",
                    "Procesor" => "cpu",
                    "Karta graficzna" => "gauge",
                    "Pamięć RAM" => "database",
                    "Kompozytor" => "app-window",
                    _ => "info-circle",
                };
                b.push(Block::Card(d.info.iter().map(|(k, v)| Row::new(icon(k), k, "", Ctl::Text(v.clone()))).collect()));
                if let Some(v) = &d.mistver {
                    b.push(Block::Card(vec![mist_row(v, &d.mistup)]));
                }
                b.push(Block::Card(vec![
                    Row::nav("database", "Dyski", &d.drives.first().map(|x| format!("wolne {} z {}", crate::files::fs::size(x.free), crate::files::fs::size(x.size))).unwrap_or_default(), Storage),
                    Row::new("heart", "Wesprzyj projekt", "github.com/sponsors/wiktor-jozwiak", Ctl::Button("Sponsoruj".into(), Act::Url("https://github.com/sponsors/wiktor-jozwiak".into()), Btn::Plain)),
                    Row::new("copy", "Specyfikacja", "Kopiuj wszystkie dane do schowka", Ctl::Button("Kopiuj".into(), Act::CopyInfo, Btn::Plain)),
                    Row::new("brand-github", "Kod źródłowy", "github.com/wiktor-jozwiak/mist", Ctl::Button("Otwórz".into(), Act::Url("https://github.com/wiktor-jozwiak/mist".into()), Btn::Plain)),
                    Row::new("refresh", "Uruchom ponownie powłokę", "Pasek, dok i pulpit wstaną od nowa po sekundzie", Ctl::Button("Uruchom ponownie".into(), Act::Restart, Btn::Plain)),
                ]));
            }
            Bluetooth => match &d.bt {
                Some(bt) => {
                    let mut top = vec![Row::new("bluetooth", "Bluetooth", if bt.on { "Wykrywalny jako to urządzenie" } else { "Wyłączony" }, Ctl::Toggle(bt.on, Act::BtPower(!bt.on)))];
                    if bt.on {
                        top.push(Row::new("search", "Dodaj urządzenie", if bt.discovering { "Szukam urządzeń w pobliżu…" } else { "Ustaw urządzenie w tryb parowania" }, Ctl::Button(if bt.discovering { "Zatrzymaj".into() } else { "Szukaj".into() }, Act::BtScan(!bt.discovering), if bt.discovering { Btn::Plain } else { Btn::Primary })));
                    }
                    b.push(Block::Card(top));
                    // nearby ones first while searching: that is what one is waiting for
                    let near: Vec<Row> = bt.devs.iter().filter(|x| !x.paired && !x.name.is_empty()).map(bt_row).collect();
                    let con: Vec<Row> = bt.devs.iter().filter(|x| x.connected).map(bt_row).collect();
                    let paired: Vec<Row> = bt.devs.iter().filter(|x| x.paired && !x.connected).map(bt_row).collect();
                    let mut lists = vec![("Połączone", con), ("Sparowane", paired)];
                    lists.insert(if bt.discovering { 0 } else { 2 }, ("W pobliżu", near));
                    for (name, rows) in lists.into_iter().filter(|l| bt.on && !l.1.is_empty()) {
                        b.push(Block::Caption(name.into()));
                        b.push(Block::Card(rows));
                    }
                }
                None => b.push(Block::Note("Wczytuję Bluetooth…".into())),
            },
            Mouse => {
                if backend::under_mist_comp() {
                    let flat = backend::comp_get("pointer") == "flat";
                    let mcp = backend::comp_get("middle_click_paste") != "off";
                    b.push(Block::Caption("Mysz i touchpad".into()));
                    b.push(Block::Card(vec![
                        Row::new("pointer", "Przyspieszenie wskaźnika", "Płaskie: ruch wskaźnika zawsze taki sam jak ruch myszy", Ctl::Seg(vec![("Płaskie".into(), flat, Act::Comp("pointer", "flat".into())), ("Adaptacyjne".into(), !flat, Act::Comp("pointer", "adaptive".into()))])),
                        Row::new("mouse", "Wklejanie środkowym przyciskiem", "Zaznaczony tekst wkleja się kółkiem (po ponownym zalogowaniu)", Ctl::Toggle(mcp, Act::Comp("middle_click_paste", if mcp { "off".into() } else { "on".into() }))),
                    ]));
                    b.push(Block::Note("Przyspieszenie działa od następnego podłączenia urządzenia lub logowania.".into()));
                    let kb = backend::comp_get("keyboard");
                    let lay = kb.split_whitespace().next().unwrap_or("pl").to_string();
                    let nl = backend::comp_get("numlock") == "on";
                    b.push(Block::Caption("Klawiatura".into()));
                    b.push(Block::Card(vec![
                        Row::new("keyboard", "Układ klawiatury", "", Ctl::Pick(KB_LAYOUTS.iter().map(|(c, n)| (n.to_string(), *c == lay, Act::Comp("keyboard", c.to_string()))).collect())),
                        Row::new("numbers", "Num Lock po zalogowaniu", "Klawiatura numeryczna włączona od startu", Ctl::Toggle(nl, Act::Comp("numlock", if nl { "off".into() } else { "on".into() }))),
                    ]));
                } else {
                    b.push(Block::Note("Ustawienia myszy dla Hyprlanda są w ~/.config/hypr/config/inputs.lua.".into()));
                }
                b.push(Block::Card(vec![Row::nav("keyboard", "Skróty klawiszowe", "Zobacz, zmień i dodaj skróty", Keys), Row::nav("accessible", "Dostępność", "Rozmiar kursora, klawisze trwałe, lupa", Access)]));
            }
            Network => {
                match &d.net {
                    Some(n) => {
                        let kind = if n.kind == "wifi" { "Wi‑Fi" } else { "Ethernet" };
                        b.push(Block::Hero {
                            pic: String::new(),
                            initials: String::new(),
                            title: if n.up { n.conn.clone() } else { "Brak połączenia".into() },
                            lines: vec![match (n.up, n.speed) {
                                (true, s) if s > 0 => format!("{kind} · {} · połączono z Internetem · {s} Mb/s", n.dev),
                                (true, _) => format!("{kind} · {} · połączono z Internetem", n.dev),
                                _ => kind.to_string(),
                            }],
                            act: Some(("Zaawansowane".into(), Act::NetEditor)),
                        });
                        if n.has_wifi {
                            b.push(Block::Caption("Wi‑Fi".into()));
                            let mut rows = vec![Row::new("wifi", "Wi‑Fi", "", Ctl::Toggle(d.wifi_on, Act::WifiOn(!d.wifi_on)))];
                            for w in &d.wifi {
                                let sub = format!("{}{}{}", if w.on { "Połączono · " } else { "" }, if w.secure { "Zabezpieczona" } else { "Otwarta" }, if w.known && !w.on { " · zapisana" } else { "" });
                                if self.wifi_ask.as_deref() == Some(w.ssid.as_str()) {
                                    rows.push(Row::new("lock", &w.ssid, "Wpisz hasło sieci i naciśnij Enter", Ctl::Field(Fid::WifiPwd, "Hasło")));
                                } else {
                                    rows.push(Row::new("wifi", &w.ssid, &sub, if w.on { Ctl::Text(format!("{}%", w.signal)) } else { Ctl::Button("Połącz".into(), Act::Wifi(w.ssid.clone()), Btn::Plain) }));
                                }
                            }
                            b.push(Block::Card(rows));
                        }
                        if !d.wifi_err.is_empty() {
                            b.push(Block::Note(d.wifi_err.clone()));
                        }
                        b.push(Block::Card(vec![Row::new("plane", "Tryb samolotowy", "Wyłącza Wi‑Fi, dane komórkowe i Bluetooth; po wyłączeniu wraca to, co działało", Ctl::Toggle(d.airplane, Act::Airplane(!d.airplane)))]));
                        b.push(Block::Caption("VPN".into()));
                        if d.vpn.is_empty() {
                            b.push(Block::Note("Brak zapisanych profili VPN. Dodaj je w ustawieniach zaawansowanych (NetworkManager).".into()));
                        } else {
                            b.push(Block::Card(d.vpn.iter().map(|v| Row::new("shield", &v.name, if v.kind == "wireguard" { "WireGuard" } else { "VPN" }, Ctl::Toggle(v.on, Act::Vpn(v.name.clone(), !v.on)))).collect()));
                        }
                        if n.up {
                            b.push(Block::Caption("Szczegóły połączenia".into()));
                            b.push(Block::Card(vec![
                                Row::new("router", "Adres IPv4", "", Ctl::Text(n.ip.clone())),
                                Row::new("world", "Brama", "", Ctl::Text(n.gw.clone())),
                                Row::new("server", "DNS", "", Ctl::Text(n.dns.clone())),
                            ]));
                        }
                    }
                    None => b.push(Block::Note("Wczytuję sieć…".into())),
                }
            }
            Wallpaper => {
                let w = &d.wall;
                let live = w["live"].as_str().unwrap_or("").to_string();
                let music = w["music"].as_bool().unwrap_or(false);
                let tempo = w["tempo"].as_str().unwrap_or("normal").to_string();
                let (pic, name) = self.wall_now();
                b.push(Block::Hero { pic, initials: String::new(), title: name, lines: vec![if live.is_empty() { "Zdjęcie" } else { "Żywa scena" }.into()], act: Some(("Galeria tapet".into(), Act::Gallery)) });
                if !live.is_empty() {
                    b.push(Block::Card(vec![
                        Row::new("music", "Rytm muzyki", "Żywa scena reaguje na odtwarzaną muzykę", Ctl::Toggle(music, Act::WallMusic(!music))),
                        Row::new("gauge", "Tempo sceny", "", Ctl::Seg(vec![("Spokojnie".into(), tempo == "calm", Act::WallTempo("calm")), ("Normalnie".into(), tempo == "normal", Act::WallTempo("normal")), ("Dynamicznie".into(), tempo == "fast", Act::WallTempo("fast"))])),
                    ]));
                }
                let image = w["image"].as_str().unwrap_or("").to_string();
                let photos = crate::presets::photos();
                if !photos.is_empty() {
                    b.push(Block::Caption("Zdjęcia".into()));
                    b.push(Block::Thumbs(
                        photos
                            .iter()
                            .map(|p| Thumb { key: format!("photo:{p}"), path: crate::presets::thumb_path(&format!("photo:{p}")), name: p.rsplit('/').next().unwrap_or(p).rsplit_once('.').map(|x| x.0).unwrap_or(p).replace(['-', '_'], " "), on: live.is_empty() && *p == image, act: Act::WallPhoto(p.clone()) })
                            .collect(),
                    ));
                }
                b.push(Block::Caption("Żywe sceny".into()));
                b.push(Block::Thumbs(
                    self.presets
                        .iter()
                        .filter(|p| p.get("mode").is_some())
                        .filter_map(|p| {
                            let id = p["id"].as_str()?.to_string();
                            Some(Thumb { key: format!("live:{id}"), path: crate::presets::thumb_path(&format!("live:{id}")), name: p["name"].as_str().unwrap_or(&id).to_string(), on: id == live, act: Act::WallLive(id) })
                        })
                        .collect(),
                ));
            }
            Desktop | DeskStyle | DeskClock | DeskSets => return self.desk_blocks(p),
            Widget(k) => {
                b.push(self.widget_top(k));
                if k == "weather" {
                    self.place_blocks(&mut b);
                }
                // Pogoda has many options: three short cards by what they change, each row saying what it does
                if k == "weather" {
                    let row = |key: &'static str, icon: &'static str, sub: &str| {
                        let label = groups(k).into_iter().find(|g| g.key == key).map(|g| g.label).unwrap_or("");
                        self.cfg_row(k, key, icon, label, sub)
                    };
                    b.push(Block::Caption("Karta".into()));
                    b.push(Block::Card(vec![
                        row("hero", "numbers", "Duża liczba u góry karty"),
                        row("metric", "gauge", "Co rysuje wykres"),
                        row("hours", "clock", "Ile godzin naprzód"),
                        row("days", "calendar", "Pięć dni pod wykresem"),
                    ]));
                    b.push(Block::Caption("Niebo".into()));
                    b.push(Block::Card(vec![
                        row("sky", "sparkles", "Ruchomy widok za kartą; bez niego karta wygląda jak pozostałe"),
                        row("land", "photo", "Widok pod niebem"),
                        row("fx", "rain", "Jak mocno pada na karcie"),
                        row("astro", "sun", "Znaczniki wschodu, zachodu i fazy"),
                    ]));
                    b.push(Block::Caption("Stopka".into()));
                    b.push(Block::Card(vec![row("insights", "info-circle", "Krótkie wskazówki na dole karty")]));
                    self.widget_look(k, &mut b);
                    return b;
                }
                let rows: Vec<Row> = groups(k).iter().map(|g| self.cfg_row(k, g.key, opt_icon(g.key), g.label, "")).collect();
                if !rows.is_empty() {
                    b.push(Block::Caption("Co pokazuje".into()));
                    b.push(Block::Card(rows));
                }
                self.widget_look(k, &mut b);
            }
            Colors => {
                let theme = crate::theme::theme_id();
                let from_wall = self.d.accent_wall;
                b.push(Block::Card(vec![Row::new("palette", "Motyw", "Barwa szkła, okien i akcentu", Ctl::Chips(crate::theme::theme_list().into_iter().map(|(id, name)| (name, id == theme, Act::Theme(id))).collect()))]));
                b.push(Block::Caption("Kolor akcentu".into()));
                b.push(Block::Swatches(ACCENTS.iter().map(|(c, n)| (*c, *n, !from_wall && *c == self.accent_now())).collect()));
                b.push(Block::Card(vec![Row::new("photo", "Kolor z tapety", "Akcent dobiera się do zdjęcia na pulpicie", Ctl::Toggle(from_wall, if from_wall { Act::Accent(self.accent_now()) } else { Act::Setting("accent", Value::String("wallpaper".into())) }))]));
                b.push(Block::Note("Akcent barwi przełączniki, zaznaczenia, suwaki i aktywne elementy całej powłoki.".into()));
                b.push(Block::Note("Własny motyw: plik JSON w ~/.config/mist/themes (accent, tone, window_top, window_bottom).".into()));
            }
            LockScreen => return self.lock_blocks(),
            Apps => {
                b.push(Block::Card(vec![Row::nav("apps", "Zainstalowane aplikacje", &format!("{} aplikacji", self.app_list().len()), Installed)]));
                b.push(Block::Caption("Domyślne aplikacje".into()));
                if d.mime.is_empty() {
                    b.push(Block::Note("Sprawdzam skojarzenia plików…".into()));
                }
                let mut rows = Vec::new();
                for (i, (label, icon, _)) in MIME_CATS.iter().enumerate() {
                    let Some((cur, cands)) = d.mime.get(i) else { continue };
                    let name = |id: &str| self.app_name(id);
                    let shown: Vec<&String> = cands.iter().take(12).collect();
                    // two apps with one name (Files from GNOME and from Mist): the desktop id tells them apart
                    let label_of = |id: &str| {
                        let n = name(id);
                        if shown.iter().filter(|o| name(o) == n).count() > 1 { format!("{n} ({id})") } else { n }
                    };
                    let items: Vec<(String, bool, Act)> = shown.iter().map(|id| (label_of(id), *id == cur, Act::DefApp(i, (*id).clone()))).collect();
                    let none = if items.is_empty() { "Brak aplikacji dla tych plików" } else { "" };
                    rows.push(Row::new(icon, label, none, if items.is_empty() { Ctl::None } else { Ctl::Pick(items) }));
                }
                if !rows.is_empty() {
                    b.push(Block::Card(rows));
                }
            }
            Installed => {
                b.push(Block::Card(vec![Row::new("search", "Szukaj aplikacji", "", Ctl::Field(Fid::Apps, "Nazwa lub opis"))]));
                let q = fold(self.apps_q.text.trim());
                let rows: Vec<Row> = self.app_list().iter().filter(|a| q.is_empty() || fold(&a.1).contains(&q) || fold(&a.3).contains(&q)).map(|(id, name, icon, comment)| Row::new("apps", name, comment, Ctl::Button("Otwórz".into(), Act::Launch(id.clone()), Btn::Plain)).app(icon)).collect();
                b.push(if rows.is_empty() { Block::Note("Nic nie znaleziono".into()) } else { Block::Card(rows) });
            }
            Accounts => {
                b.push(Block::Hero { pic: d.face.clone(), initials: initials(&d.user.1), title: d.user.1.clone(), lines: vec![format!("{} · konto lokalne", d.user.0), if d.user.2.contains(&"wheel".to_string()) { "Administrator".into() } else { "Użytkownik standardowy".into() }], act: None });
                b.push(Block::Card(vec![
                    Row::new("key", "Hasło", "Zmień hasło logowania (w terminalu)", Ctl::Button("Zmień".into(), Act::Passwd, Btn::Plain)),
                    Row::new("user-shield", "Grupy", &d.user.2.join(", "), Ctl::None),
                ]));
            }
            Time => {
                let cur = crate::i18n::setting();
                let mut langs: Vec<(String, bool, Act)> = vec![("Automatycznie".into(), cur == "auto", Act::Lang("auto"))];
                langs.extend(crate::i18n::LANGS.iter().map(|(c, n)| (n.to_string(), cur == *c, Act::Lang(c))));
                b.push(Block::Card(vec![
                    Row::new("language", "Język interfejsu", "Mist i jego aplikacje", Ctl::Pick(langs)),
                    Row::nav("keyboard", "Układ klawiatury", Mouse.title(), Mouse),
                ]));
                b.push(Block::Caption("Data i godzina".into()));
                b.push(Block::Card(vec![
                    Row::new("clock", "Ustaw czas automatycznie", "Synchronizacja z serwerami czasu (NTP)", Ctl::Toggle(d.ntp, Act::Ntp(!d.ntp))),
                    Row::new("world", "Strefa czasowa", &d.tz, Ctl::Field(Fid::Tz, "Szukaj strefy…")),
                ]));
                let q = fold(self.tz_q.text.trim()).replace(' ', "_");
                if !q.is_empty() {
                    let m: Vec<Row> = d.tzs.iter().filter(|z| fold(z).contains(&q)).take(8).map(|z| Row::new("map-pin", z, "", Ctl::Radio(*z == d.tz, Act::Tz(z.clone())))).collect();
                    b.push(if m.is_empty() { Block::Note("Nic nie znaleziono".into()) } else { Block::Card(m) });
                }
                b.push(Block::Card(vec![Row::nav("map-pin", "Miejsce pogody", if d.place.is_empty() { "Nie ustawiono" } else { &d.place }, Widget("weather"))]));
            }
            Access => {
                let comp = backend::under_mist_comp();
                b.push(Block::Caption("Widzenie".into()));
                // the shell and Mist's own apps; other programs follow their toolkit's setting
                let size = (d.text_scale.max(1.0) * 100.0).round() as u32;
                let mut rows = vec![
                    Row::new("typography", "Rozmiar tekstu", "Powłoka i aplikacje Mist; pozostałe programy mają własne ustawienia", Ctl::Seg([100u32, 110, 125].iter().map(|k| (format!("{k}%"), *k == size, Act::TextScale(*k))).collect())),
                    Row::new("contrast", "Wysoki kontrast", "Nieprzezroczyste panele i wyraźniejszy tekst", Ctl::Toggle(d.contrast, Act::Contrast(!d.contrast))),
                ];
                if comp {
                    rows.push(Row::new("zoom-in", "Lupa", "Super + =  /  Super + −", Ctl::Buttons(vec![("−".into(), Act::Zoom("out"), Btn::Plain), ("Wyłącz".into(), Act::Zoom("off"), Btn::Plain), ("+".into(), Act::Zoom("in"), Btn::Plain)])));
                }
                // reduced motion: the shell's tweens (settings.json) and, under mist-comp, the compositor's
                rows.push(Row::new("gauge", "Animacje", "Wyłącz, aby okna, panele i pulpity pojawiały się bez ruchu", Ctl::Toggle(!d.reduced_motion, Act::Motion(!d.reduced_motion))));
                b.push(Block::Card(rows));
                if comp {
                    // comp.conf `cursor_size`; empty = the default (24 px)
                    let size = backend::comp_get("cursor_size").parse::<u32>().unwrap_or(24);
                    let sticky = backend::comp_get("sticky_keys") == "on";
                    b.push(Block::Caption("Mysz i klawiatura".into()));
                    b.push(Block::Card(vec![
                        Row::new("pointer", "Rozmiar kursora", "Od razu; część aplikacji po ponownym uruchomieniu", Ctl::Seg([24u32, 32, 48, 64].iter().map(|n| (format!("{n} px"), *n == size, Act::Comp("cursor_size", n.to_string()))).collect())),
                        Row::new("keyboard", "Klawisze trwałe", "Shift, Ctrl i Alt naciskane pojedynczo działają przy następnym klawiszu; dwa razy – zwalniają", Ctl::Toggle(sticky, Act::Comp("sticky_keys", if sticky { "off".into() } else { "on".into() }))),
                    ]));
                }
            }
            Keys => {
                b.push(Block::Card(vec![Row::new("search", "Szukaj skrótu", "", Ctl::Field(Fid::Keys, "Np. zrzut, pulpit, terminal…"))]));
                let q = self.keys_q.text.to_lowercase();
                let edit = backend::under_mist_comp();
                if edit {
                    b.push(Block::Note("Kliknij skrót, aby nagrać inny".into()));
                }
                let mut groups: Vec<(&'static str, Vec<Row>)> = Vec::new();
                for (keys, act) in backend::binds() {
                    let (group, label) = describe(&act);
                    if !q.is_empty() && !label.to_lowercase().contains(&q) && !crate::i18n::tr(&label).to_lowercase().contains(&q) && !keys.to_lowercase().contains(&q) {
                        continue;
                    }
                    let caps: Vec<String> = keys.split('+').map(key_name).collect();
                    // under mist-comp a click records another combination
                    let t = Some((keys.clone(), act.clone()));
                    let row = if !edit {
                        Row::new("keyboard", &label, "", Ctl::Keys(caps))
                    } else if self.grabbing.as_ref() == Some(&t) {
                        Row::new("keyboard", &label, "Esc anuluje · Backspace usuwa skrót", Ctl::Text("Naciśnij skrót…".into()))
                    } else {
                        Row::new("keyboard", &label, "", Ctl::Keys(caps)).on(Act::KeyGrab(t))
                    };
                    match groups.iter_mut().find(|g| g.0 == group) {
                        Some(g) => g.1.push(row),
                        None => groups.push((group, vec![row])),
                    }
                }
                let order = ["Mist", "Okna", "Pulpity", "Aplikacje", "Multimedia", "Dostępność", "System", "Inne"];
                groups.sort_by_key(|g| order.iter().position(|o| *o == g.0).unwrap_or(99));
                for (g, rows) in groups {
                    b.push(Block::Caption(g.into()));
                    b.push(Block::Card(rows));
                }
                if edit {
                    b.push(Block::Caption("Nowy skrót".into()));
                    let new = if self.grabbing == Some(None) {
                        Row::new("plus", "Naciśnij skrót…", "Esc anuluje", Ctl::None)
                    } else {
                        Row::new("plus", "Polecenie", "Np. kitty, firefox, ~/skrypt.sh", Ctl::Field(Fid::BindCmd, "Polecenie do uruchomienia"))
                    };
                    b.push(Block::Card(vec![new, Row::new("keyboard", "Klawisze", "", Ctl::Button("Nagraj".into(), Act::KeyGrab(None), Btn::Plain))]));
                    b.push(Block::Card(vec![
                        Row::new("terminal", "Własne skróty", "~/.config/mist/comp.conf: linie bind KLAWISZE akcja", Ctl::Button("Edytuj plik".into(), Act::EditComp, Btn::Plain)),
                        Row::new("refresh", "Domyślne skróty", "Usuwa zmienione i dodane skróty", Ctl::Button("Przywróć".into(), Act::KeysReset, Btn::Plain)),
                    ]));
                }
            }
            Updates => {
                let (title, sub) = match &d.updates {
                    _ if d.checking => ("Sprawdzam aktualizacje…".to_string(), String::new()),
                    Some(Ok(v)) if v.is_empty() => ("System jest aktualny".into(), String::new()),
                    Some(Ok(v)) => (format!("Dostępne aktualizacje: {}", v.len()), String::new()),
                    Some(Err(e)) => ("Nie udało się sprawdzić".into(), e.clone()),
                    None => ("Aktualizacje".into(), String::new()),
                };
                let last = if d.last_upgrade.is_empty() { String::new() } else { format!("Ostatnia aktualizacja: {}", d.last_upgrade) };
                b.push(Block::Hero { pic: String::new(), initials: String::new(), title, lines: vec![last, sub], act: Some(("Sprawdź".into(), Act::CheckUpdates)) });
                b.push(Block::Caption("Mist".into()));
                b.push(Block::Card(vec![match &d.mistver {
                    Some(v) => mist_row(v, &d.mistup),
                    None => Row::new("brand-github", "Mist", "Sprawdzam najnowsze wydanie…", Ctl::Text(env!("CARGO_PKG_VERSION").into())),
                }]));
                if let Some(Ok(v)) = &d.updates {
                    if !v.is_empty() {
                        b.push(Block::Caption("System".into()));
                        b.push(Block::Card(vec![Row::new("download", "Zainstaluj aktualizacje", "Otwiera terminal (pacman / yay pyta o hasło)", Ctl::Button("Aktualizuj teraz".into(), Act::Update, Btn::Primary))]));
                        b.push(Block::Caption("Pakiety".into()));
                        b.push(Block::Card(
                            v.iter()
                                .take(60)
                                .map(|l| {
                                    let mut it = l.split_whitespace();
                                    let name = it.next().unwrap_or("").to_string();
                                    let rest: Vec<&str> = it.collect();
                                    Row::new("package", &name, "", Ctl::Text(rest.join(" ")))
                                })
                                .collect(),
                        ));
                    }
                }
            }
        }
        b
    }
}

// Mist against its latest GitHub release: one row for Home (only when outdated), Updates and About
fn mist_row(v: &backend::MistVer, up: &backend::MistUp) -> Row {
    use backend::MistUp;
    if let MistUp::Busy(step) = up {
        let sub = match step.as_str() {
            "verify" => "Sprawdzam sumę SHA-256…",
            "install" => "Instaluję…",
            "terminal" => "Trwa w oknie terminala",
            _ => "Pobieram…",
        };
        return Row::new("download", &format!("Aktualizuję Mist do {}", v.latest), sub, Ctl::Text(String::new()));
    }
    if *up == MistUp::Done {
        let sub = if backend::under_mist_comp() { "Uruchom ponownie powłokę. Kompozytor zmieni się po ponownym zalogowaniu" } else { "Uruchom ponownie powłokę, żeby jej użyć" };
        return Row::new("circle-check", &format!("Zainstalowano Mist {}", v.latest), sub, Ctl::Button("Uruchom ponownie".into(), Act::MistRestart, Btn::Primary));
    }
    if v.outdated() {
        let url = if v.url.is_empty() { format!("https://github.com/{}/releases/latest", backend::MIST_REPO) } else { v.url.clone() };
        let title = format!("Dostępny Mist {}", v.latest);
        if !v.can_update() {
            let sub = if v.how == "git-dirty" { "Repozytorium ma lokalne zmiany lub inną gałąź: zaktualizuj je przez git".to_string() } else { format!("Masz wersję {} · zobacz, co nowego, i zaktualizuj", v.cur) };
            return Row::new("download", &title, &sub, Ctl::Button("Zobacz wydanie".into(), Act::Url(url), Btn::Primary));
        }
        let sub = match up {
            MistUp::Fail(e) => format!("Nie udało się zaktualizować · {e}"),
            _ if v.how == "release" => format!("Masz wersję {}", v.cur),
            _ => format!("Masz wersję {} · zbuduje się w terminalu", v.cur),
        };
        Row::new("download", &title, &sub, Ctl::Buttons(vec![("Co nowego".into(), Act::Url(url), Btn::Plain), ("Aktualizuj".into(), Act::MistUpdate, Btn::Primary)]))
    } else if v.latest.is_empty() {
        Row::new("brand-github", &format!("Mist {}", v.cur), if v.err.is_empty() { "Nie sprawdzono najnowszego wydania" } else { &v.err }, Ctl::Text(String::new()))
    } else {
        Row::new("circle-check", &format!("Mist {}", v.cur), if v.err.is_empty() { "Masz najnowszą wersję" } else { "Masz najnowszą wersję (sprawdzone wcześniej, teraz brak połączenia)" }, Ctl::Text(String::new()))
    }
}

fn bt_row(x: &crate::control::BtD) -> Row {
    let sub = match (x.connected, x.battery) {
        (true, Some(b)) => format!("Połączono · bateria {}%", (b * 100.0).round()),
        (true, None) => "Połączono".to_string(),
        (false, _) if x.paired => "Sparowane".to_string(),
        _ => x.address.clone(),
    };
    let ctl = if !x.paired {
        Ctl::Button("Paruj".into(), Act::BtPair(x.path.clone()), Btn::Primary)
    } else if x.connected {
        Ctl::Button("Rozłącz".into(), Act::BtConn(x.path.clone(), false), Btn::Plain)
    } else {
        Ctl::Button("Połącz".into(), Act::BtConn(x.path.clone(), true), Btn::Plain)
    };
    let mut r = Row::new("bluetooth", if x.name.is_empty() { &x.address } else { &x.name }, &sub, ctl);
    r.icon = match crate::control::bt_icon(x) {
        "headphones" => "headphones",
        "keyboard" => "keyboard",
        "mouse" => "mouse",
        "gamepad" => "device-gamepad-2",
        "mobile" => "mobile",
        "speaker" => "speakerphone",
        _ => "bluetooth",
    };
    r
}

pub fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect::<String>().to_uppercase()
}

pub fn key_name(k: &str) -> String {
    match k {
        "SUPER" => "Super".into(),
        "SHIFT" => "Shift".into(),
        "CTRL" => "Ctrl".into(),
        "ALT" => "Alt".into(),
        "Return" => "Enter".into(),
        "Escape" => "Esc".into(),
        "period" => ".".into(),
        "slash" => "/".into(),
        "equal" => "=".into(),
        "minus" => "−".into(),
        "grave" => "`".into(),
        "Space" | "space" => "Spacja".into(),
        "Left" => "←".into(),
        "Right" => "→".into(),
        "Up" => "↑".into(),
        "Down" => "↓".into(),
        "mouse_up" => "Kółko ↑".into(),
        "mouse_down" => "Kółko ↓".into(),
        "Super_L" => "Super".into(),
        "BackSpace" => "Backspace".into(),
        k if k.starts_with("XF86") => k[4..].into(),
        k => k.into(),
    }
}

// a bind's action in words, and its group
pub fn describe(act: &str) -> (&'static str, String) {
    let a = act.trim();
    let msg = |s: &str| a.contains(&format!("toggle {s}"));
    let s: (&str, &str) = if msg("spotlight") {
        ("Mist", "Wyszukiwanie (Spotlight)")
    } else if a.ends_with("toggle start") {
        ("Mist", "Menu Start")
    } else if msg("control") {
        ("Mist", "Centrum sterowania")
    } else if msg("phone") {
        ("Mist", "Telefon")
    } else if msg("emoji") {
        ("Mist", "Emoji")
    } else if msg("clipboard") {
        ("Mist", "Historia schowka")
    } else if msg("notifications") {
        ("Mist", "Centrum powiadomień")
    } else if msg("wallpaper") {
        ("Mist", "Galeria tapet")
    } else if msg("keys") {
        ("Mist", "Ściąga skrótów")
    } else if msg("session") {
        ("Mist", "Menu sesji")
    } else if a.contains("mist-ui-bin settings") {
        ("Mist", "Ustawienia")
    } else if a.contains("mist-ui-bin lock") {
        ("Mist", "Zablokuj ekran")
    } else if a.contains("switcher next") {
        ("Okna", "Przełącznik okien")
    } else if a.contains("switcher windows") {
        ("Okna", "Okna tej aplikacji")
    } else if a.contains("mist-ui-bin default-app") {
        ("Aplikacje", "Przeglądarka")
    } else if a.contains("switcher prev") {
        ("Okna", "Przełącznik okien wstecz")
    } else if a.contains("screenshot.sh region") {
        ("Aplikacje", "Zrzut zaznaczonego obszaru")
    } else if a.contains("screenshot.sh full") {
        ("Aplikacje", "Zrzut całego ekranu")
    } else if a.contains("record.sh") {
        ("Aplikacje", "Nagrywanie ekranu")
    } else if a.contains("ocr.sh") {
        ("Aplikacje", "Tekst z ekranu")
    } else if a.contains("pick.sh") || a.contains("hyprpicker") {
        ("Aplikacje", "Próbnik koloru")
    } else if a.contains("media toggle") {
        ("Multimedia", "Odtwarzaj / pauza")
    } else if a.contains("media next") {
        ("Multimedia", "Następny utwór")
    } else if a.contains("media prev") {
        ("Multimedia", "Poprzedni utwór")
    } else if a.contains("set-volume") && a.ends_with('+') {
        ("Multimedia", "Głośniej")
    } else if a.contains("set-volume") {
        ("Multimedia", "Ciszej")
    } else if a.contains("SINK@ toggle") {
        ("Multimedia", "Wycisz dźwięk")
    } else if a.contains("SOURCE@ toggle") {
        ("Multimedia", "Wycisz mikrofon")
    } else if a.contains("bright.sh up") {
        ("Multimedia", "Jaśniej")
    } else if a.contains("bright.sh down") {
        ("Multimedia", "Ciemniej")
    } else {
        let mut it = a.splitn(2, ' ');
        let (k, rest) = (it.next().unwrap_or(""), it.next().unwrap_or("").trim());
        return match k {
            "exec" => ("Aplikacje", format!("Uruchom {}", rest.split_whitespace().next().unwrap_or(rest).rsplit('/').next().unwrap_or(rest))),
            "close" => ("Okna", "Zamknij okno".into()),
            "kill" => ("Okna", "Wymuś zamknięcie".into()),
            "quit" => ("System", "Wyloguj (zakończ sesję)".into()),
            "reload" => ("System", "Przeładuj konfigurację".into()),
            "fullscreen" => ("Okna", "Pełny ekran".into()),
            "maximize" => ("Okna", "Maksymalizuj".into()),
            "float" => ("Okna", "Okno pływające".into()),
            "overview" => ("Okna", "Przegląd okien".into()),
            "showdesktop" => ("Okna", "Pokaż pulpit".into()),
            "pin" => ("Okna", "Zawsze na wierzchu".into()),
            "dropdown" => ("Aplikacje", "Terminal rozwijany".into()),
            "cycle" => ("Okna", "Następne okno".into()),
            "togglespecial" => ("Pulpity", "Notatnik (pulpit specjalny)".into()),
            "focus" => ("Okna", format!("Fokus: {}", dir(rest))),
            "snap" => ("Okna", match rest { "layouts" => "Układy przyciągania".into(), "stretch" => "Rozciągnij w pionie".into(), "unsnap" => "Odczep okno".into(), r => format!("Przyciągnij: {}", dir(r)) }),
            "zoom" => ("Dostępność", match rest { "in" => "Lupa: przybliż".into(), "out" => "Lupa: oddal".into(), _ => "Lupa: wyłącz".into() }),
            "workspace" => ("Pulpity", ws(rest, "Pulpit")),
            "movetoworkspace" => ("Pulpity", ws(rest, "Przenieś na pulpit")),
            "movetoworkspacesilent" => ("Pulpity", ws(rest, "Przenieś po cichu na pulpit")),
            "movetomonitor" => ("Okna", if rest.starts_with('-') { "Przenieś na poprzedni monitor".into() } else { "Przenieś na następny monitor".into() }),
            "vt" => ("System", format!("Konsola {rest}")),
            _ => ("Inne", a.to_string()),
        };
    };
    (s.0, s.1.to_string())
}

fn dir(d: &str) -> &'static str {
    match d {
        "left" => "w lewo",
        "right" => "w prawo",
        "up" => "w górę",
        "down" => "w dół",
        _ => "",
    }
}
fn ws(a: &str, what: &str) -> String {
    match a {
        "+1" | "m+1" | "r+1" => format!("{what}: następny"),
        "-1" | "m-1" | "r-1" => format!("{what}: poprzedni"),
        "empty" => "Nowy pusty pulpit".into(),
        "special" => format!("{what}: notatnik"),
        a => format!("{what} {}", a.trim_start_matches("m~")),
    }
}
