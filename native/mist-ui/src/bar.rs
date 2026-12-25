// Top bar (TopBar.qml 1:1): transparent, icons and text only; the centre stays free for the Dynamic Island.
//   left   [Start] app name (bold) · window title
//   right  [CPU · RAM · download] [tray] [phone · Bluetooth · network · volume · notifications · adjust] [power]
// CPU / RAM / download, the phone and Bluetooth are there only while they have something to say (a busy machine, a
// low or charging phone, a connected device); the rest of the time they are in the control centre.
use crate::gfx::{Canvas, Rgba};
use crate::text::{Style, Text};
use crate::theme::*;

pub const HEIGHT: u32 = 34;

#[derive(Clone, Default)]
pub struct TrayItem {
    pub id: String,
}

#[derive(Clone, Default)]
pub struct BarState {
    pub primary: bool,
    pub app: String,
    pub title: String,
    pub show_win: bool,
    pub cpu: i32,
    pub mem: f32,
    pub mem_total: f32,
    pub rx: f64,
    pub tray: Vec<TrayItem>,
    pub phone: Option<Phone>,
    pub bt_on: bool,
    pub bt_dev: Option<Option<f32>>, // a connected device (its battery 0..1 when known)
    pub net: String,                 // ethernet | wifi | none
    pub vol: f32,
    pub muted: bool,
    pub dnd: bool,
    /// automatic Do Not Disturb on (schedule, fullscreen, screen sharing)
    pub dnd_auto: bool,
    pub control_open: bool,
    /// the shown workspace's name (settings.json "workspace_names"), "" = none given
    pub desk: String,
    /// the laptop battery (None: no battery)
    pub battery: Option<crate::sys::Bat>,
}

#[derive(Clone, Default)]
pub struct Phone {
    pub pair: bool,
    pub charging: bool,
    pub battery: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Hit {
    Start,
    Stats,
    Tray(String),
    Phone,
    Bluetooth,
    Network,
    Volume,
    Bell,
    Adjust,
    Battery,
    Power,
}

pub struct Item {
    pub hit: Hit,
    pub x: f32,
    pub w: f32,
}

pub fn bytes(b: f64) -> String {
    if b < 1024.0 {
        format!("{} B", b.round())
    } else if b < 1048576.0 {
        format!("{:.1} KB", b / 1024.0).replace('.', crate::i18n::dec_sep())
    } else {
        format!("{:.1} MB", b / 1048576.0).replace('.', crate::i18n::dec_sep())
    }
}

struct Btn {
    hit: Hit,
    icon: &'static str,
    text: String,
    tint: Rgba,
    icon_size: f32,
    fixed_w: Option<f32>,
}

// BarItem.qml: Row(icon, 5, text) centred, width = row + 12, opacity 0.85 at rest / 1 hovered / 0.6 pressed
fn btn_w(t: &mut Text, b: &Btn) -> f32 {
    if let Some(w) = b.fixed_w {
        return w;
    }
    let mut w = Canvas::icon_w(t, b.icon, b.icon_size);
    if !b.text.is_empty() {
        w += 5.0 + t.width(&b.text, &Style::ui(13.0, 550.0).tnum());
    }
    w + 12.0
}
fn draw_btn(c: &mut Canvas, t: &mut Text, b: &Btn, x: f32, w: f32, hover: bool, pressed: bool, fade: Option<f32>) {
    let op = fade.unwrap_or(if pressed { 0.6 } else if hover { 1.0 } else { 0.85 });
    let iw = Canvas::icon_w(t, b.icon, b.icon_size);
    let tw = if b.text.is_empty() { 0.0 } else { 5.0 + t.width(&b.text, &Style::ui(13.0, 550.0).tnum()) };
    let mut rx = x + (w - iw - tw) / 2.0;
    let cy = HEIGHT as f32 / 2.0;
    c.icon(t, rx + iw / 2.0, cy, b.icon, b.icon_size, b.tint.alpha(op));
    rx += iw + 5.0;
    if !b.text.is_empty() {
        c.text(t, rx, cy, &b.text, &Style::ui(13.0, 550.0).tnum(), b.tint.alpha(op));
    }
}

pub fn draw(c: &mut Canvas, t: &mut Text, s: &BarState, hover: Option<&Hit>, pressed: Option<&Hit>, stats_open: bool, tray_px: &dyn Fn(&mut Canvas, &TrayItem, f32, f32, f32)) -> Vec<Item> {
    draw_with(c, t, s, hover, pressed, stats_open, &mut |c, ti, x, y, o| tray_px(c, ti, x, y, o), &[])
}

/// The window title without the app name the bar already shows in bold ("Start — Zen Browser" -> "Start";
/// a title that is only the app name -> nothing).
pub fn short_title<'a>(title: &'a str, app: &str) -> &'a str {
    let t = title.trim();
    if app.is_empty() || t.eq_ignore_ascii_case(app) {
        return if app.is_empty() { t } else { "" };
    }
    for sep in [" — ", " – ", " - ", " | ", " · "] {
        if let Some(rest) = t.strip_suffix(app).and_then(|r| r.strip_suffix(sep)) {
            return rest.trim_end();
        }
    }
    t
}

/// The system figures the main bar shows now (icon, text, colour): the busy ones, or all three under the pointer.
/// Also what decides whether new readings repaint the bar.
pub fn figures(s: &BarState, open: bool) -> Vec<(&'static str, String, Rgba)> {
    let mem = if s.mem_total > 0.0 { s.mem / s.mem_total } else { 0.0 };
    let mut g = Vec::new();
    if open || s.cpu > 40 {
        g.push(("cpu", format!("{}%", s.cpu), if s.cpu > 85 { DANGER } else if s.cpu > 55 { YELLOW } else { T2 }));
    }
    if open || mem > 0.75 {
        g.push(("ram", format!("{:.1} GB", s.mem).replace('.', crate::i18n::dec_sep()), if mem > 0.85 { DANGER } else { T2 }));
    }
    if open || s.rx > 1048576.0 {
        g.push(("down", bytes(s.rx) + "/s", T2));
    }
    g
}

// fades: opacity of items in the middle of a hover / press transition
pub fn draw_with(c: &mut Canvas, t: &mut Text, s: &BarState, hover: Option<&Hit>, pressed: Option<&Hit>, stats_open: bool, tray_px: &mut dyn FnMut(&mut Canvas, &TrayItem, f32, f32, f32), fades: &[(Hit, f32)]) -> Vec<Item> {
    c.clear();
    let fade = |x: &Hit| fades.iter().find(|f| &f.0 == x).map(|f| f.1);
    let mut items = Vec::new();
    let cy = HEIGHT as f32 / 2.0;
    let h = |x: &Hit| hover == Some(x);
    let p = |x: &Hit| pressed == Some(x);

    // ---------------- left: Start, app name, title (spacing 14)
    let start = Btn { hit: Hit::Start, icon: "apps", text: String::new(), tint: T1, icon_size: 16.0, fixed_w: Some(26.0) };
    let mut x = 10.0;
    draw_btn(c, t, &start, x, 26.0, h(&start.hit), p(&start.hit), fade(&start.hit));
    items.push(Item { hit: Hit::Start, x, w: 26.0 });
    x += 26.0 + 14.0;
    // no window: the workspace's own name, if it has one
    let name = if s.show_win { s.app.as_str() } else { s.desk.as_str() };
    if !name.is_empty() {
        x += c.text(t, x, cy, name, &Style::ui(13.0, 700.0), T1) + 14.0;
    }
    let shown = short_title(&s.title, &s.app);
    if s.show_win && !shown.is_empty() {
        let st = Style::ui(13.0, 500.0);
        let title = elide(t, shown, &st, 420.0);
        c.text(t, x, cy, &title, &st, T2);
    }

    // ---------------- right (anchored 8 px from the edge), groups with 2 px between items
    let mut groups: Vec<Vec<Btn>> = Vec::new();
    if s.primary {
        let g: Vec<Btn> = figures(s, stats_open).into_iter().map(|(icon, text, tint)| Btn { hit: Hit::Stats, icon, text, tint, icon_size: 15.0, fixed_w: None }).collect();
        if !g.is_empty() {
            groups.push(g);
        }
    }
    let tray_start = groups.len();
    if !s.tray.is_empty() {
        groups.push(s.tray.iter().map(|ti| Btn { hit: Hit::Tray(ti.id.clone()), icon: "", text: String::new(), tint: T1, icon_size: 16.0, fixed_w: Some(26.0) }).collect());
    }
    let mut g = Vec::new();
    if let Some(ph) = s.phone.as_ref().filter(|p| phone_news(p)) {
        let tint = if ph.pair { YELLOW } else { phone_color(ph) };
        let text = if ph.battery >= 0 && (ph.battery <= 30 || ph.charging) { format!("{}%", ph.battery) } else { String::new() };
        g.push(Btn { hit: Hit::Phone, icon: if ph.pair { "mobileShare" } else if ph.charging { "charging" } else { "mobile" }, text, tint, icon_size: 15.0, fixed_w: None });
    }
    if let Some(b) = s.bt_dev.filter(|_| s.bt_on) {
        let text = b.filter(|v| *v <= 0.3).map(|v| format!("{}%", (v * 100.0).round())).unwrap_or_default();
        g.push(Btn { hit: Hit::Bluetooth, icon: "btOn", text, tint: accent(), icon_size: 15.0, fixed_w: None });
    }
    g.push(Btn {
        hit: Hit::Network,
        icon: match s.net.as_str() { "ethernet" => "ethernet", "wifi" => "wifi", _ => "worldOff" },
        text: String::new(),
        tint: if s.net == "none" { DANGER } else { T1 },
        icon_size: 15.0,
        fixed_w: None,
    });
    g.push(Btn {
        hit: Hit::Volume,
        icon: if s.muted || s.vol == 0.0 { "volumeOff" } else if s.vol < 0.4 { "volLow" } else { "volume" },
        text: String::new(),
        tint: if s.muted { T3 } else { T1 },
        icon_size: 15.0,
        fixed_w: None,
    });
    if let Some(b) = s.battery {
        let (icon, tint) = bat_look(&b);
        g.push(Btn { hit: Hit::Battery, icon, text: format!("{}%", b.pct.round()), tint, icon_size: 15.0, fixed_w: None });
    }
    let quiet = s.dnd || s.dnd_auto;
    g.push(Btn { hit: Hit::Bell, icon: if quiet { "bellOff" } else { "bell" }, text: String::new(), tint: if quiet { T3 } else { T1 }, icon_size: 15.0, fixed_w: None });
    g.push(Btn { hit: Hit::Adjust, icon: "adjust", text: String::new(), tint: if s.control_open { accent() } else { T1 }, icon_size: 15.0, fixed_w: None });
    groups.push(g);
    groups.push(vec![Btn { hit: Hit::Power, icon: "power", text: String::new(), tint: if h(&Hit::Power) || p(&Hit::Power) { DANGER } else { T1 }, icon_size: 15.0, fixed_w: Some(24.0) }]);

    // widths right to left
    let mut layout: Vec<(usize, Vec<f32>)> = Vec::new();
    let mut total = 0.0;
    for (gi, g) in groups.iter().enumerate() {
        let ws: Vec<f32> = g.iter().map(|b| btn_w(t, b)).collect();
        let gw: f32 = ws.iter().sum::<f32>() + 2.0 * (ws.len().saturating_sub(1)) as f32;
        total += gw;
        layout.push((gi, ws));
    }
    let mut x = c.w() - 8.0 - total;
    for (gi, ws) in layout {
        for (b, w) in groups[gi].iter().zip(ws.iter()) {
            if gi == tray_start && !s.tray.is_empty() {
                if let Hit::Tray(id) = &b.hit {
                    if let Some(ti) = s.tray.iter().find(|t| &t.id == id) {
                        let op = fade(&b.hit).unwrap_or(if h(&b.hit) { 1.0 } else { 0.85 });
                        tray_px(c, ti, x + w / 2.0, cy, op);
                    }
                }
            } else {
                draw_btn(c, t, b, x, *w, h(&b.hit), p(&b.hit), fade(&b.hit));
            }
            items.push(Item { hit: b.hit.clone(), x, w: *w });
            x += w + 2.0;
        }
        x -= 2.0;
    }
    items
}

// the battery glyph by level (tabler battery-1..4), green while charging, yellow / red when low
pub fn bat_look(b: &crate::sys::Bat) -> (&'static str, Rgba) {
    let icon = if b.charging {
        "charging"
    } else if b.pct > 80.0 {
        "battery4"
    } else if b.pct > 55.0 {
        "battery3"
    } else if b.pct > 30.0 {
        "battery2"
    } else if b.pct > 10.0 {
        "battery1"
    } else {
        "battery"
    };
    let tint = if b.charging || b.full {
        GREEN
    } else if b.pct <= 10.0 {
        DANGER
    } else if b.pct <= 20.0 {
        YELLOW
    } else {
        T1
    };
    (icon, tint)
}

// the phone has something to say: it asks to pair, charges or runs low
fn phone_news(p: &Phone) -> bool {
    p.pair || p.charging || (0..=30).contains(&p.battery)
}

pub fn phone_color(p: &Phone) -> Rgba {
    if p.charging {
        GREEN
    } else if p.battery >= 0 && p.battery <= 15 {
        DANGER
    } else if p.battery <= 30 {
        YELLOW
    } else {
        T1
    }
}

pub fn elide(t: &mut Text, s: &str, st: &Style, max: f32) -> String {
    if t.width(s, st) <= max {
        return s.to_string();
    }
    // cut the text as drawn (i18n.rs): a cut source string no longer matches its translation
    let tr = crate::i18n::tr(s);
    let chars: Vec<char> = tr.chars().collect();
    let (mut lo, mut hi) = (0, chars.len());
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let cand: String = chars[..mid].iter().collect::<String>() + "…";
        if t.width(&cand, st) <= max { lo = mid } else { hi = mid - 1 }
    }
    chars[..lo].iter().collect::<String>() + "…"
}

#[cfg(test)]
mod title_tests {
    use super::{phone_news, short_title, Phone};
    #[test]
    fn quiet_phone_is_not_on_the_bar() {
        let p = |battery, charging, pair| phone_news(&Phone { battery, charging, pair });
        assert!(!p(80, false, false) && !p(-1, false, false));
        assert!(p(30, false, false) && p(80, true, false) && p(80, false, true));
    }
    #[test]
    fn strips_app_suffix() {
        assert_eq!(short_title("Start — Zen Browser", "Zen Browser"), "Start");
        assert_eq!(short_title("README.md - Visual Studio Code", "Visual Studio Code"), "README.md");
        assert_eq!(short_title("Zen Browser", "Zen Browser"), "");
        assert_eq!(short_title("Zen Browser — notes", "Zen Browser"), "Zen Browser — notes");
        assert_eq!(short_title("kitty", ""), "kitty");
    }
}

#[cfg(test)]
mod figure_tests {
    use super::*;
    #[test]
    fn only_shown_figures_repaint() {
        let s = |cpu, mem, rx| BarState { cpu, mem, mem_total: 32.0, rx, ..Default::default() };
        // quiet readings: nothing on the bar, whatever they are
        assert_eq!(figures(&s(3, 8.0, 0.0), false), figures(&s(38, 20.0, 9e5), false));
        // crossing a limit, both ways, and a change of a shown figure
        assert_ne!(figures(&s(3, 8.0, 0.0), false), figures(&s(41, 8.0, 0.0), false));
        assert_ne!(figures(&s(50, 8.0, 0.0), false), figures(&s(51, 8.0, 0.0), false));
        assert_ne!(figures(&s(3, 25.0, 0.0), false), figures(&s(3, 8.0, 0.0), false));
        // under the pointer all three are shown
        assert_eq!(figures(&s(3, 8.0, 0.0), true).len(), 3);
        assert_ne!(figures(&s(3, 8.0, 0.0), true), figures(&s(4, 8.0, 0.0), true));
    }
}
