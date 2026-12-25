// How the desktop's cards look and where they and the clock stand (widgets.json).
//
// The look: `desk` holds it for every card (body, glass, tone, glow, glowc, accent, radius, edge, shadow, ink, alpha);
// a widget with a "skin" object of its own overrides it key by key. While a card is painted its look is the current
// one (`with`), which the shared parts (card_glass, card_rim, the text and rectangle helpers) read.
//
// The places: "auto" keeps the composition of old, the clock over rows of cards in their order, aligned as asked;
// "free" puts the clock and each card where desk.at says (the settings' preview is where they are dragged). `layout`
// is the one place that works it out: the shell, the settings' preview and the tests all ask it.
use crate::desktop::{line_h, st, width, Cfg, ACC, BENTO_GAP, BENTO_H, BENTO_W, COL_W, STAGE_TOP, STAGE_W, WIDGETS, WX_W};
use crate::gfx::Rgba;
use crate::text::{Style, Text};
use serde_json::{json, Value};
use std::cell::Cell;

// ------------------------------------------------------------------ the look
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Body {
    Glass,
    Solid,
    Outline,
    Bare,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Edge {
    Glass,
    Thin,
    Accent,
    Off,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look {
    pub body: Body,
    pub bg: f32,
    pub tone: Option<Rgba>,
    pub glow: f32,
    pub glowc: Option<Rgba>,
    pub accent: Rgba,
    pub radius: f32,
    pub edge: Edge,
    pub shadow: f32,
    // dark letters (a light card)
    pub dark: bool,
    pub alpha: f32,
}
pub const PLAIN: Look = Look { body: Body::Glass, bg: 0.34, tone: None, glow: 1.0, glowc: None, accent: ACC, radius: 26.0, edge: Edge::Glass, shadow: 0.34, dark: false, alpha: 1.0 };
thread_local! {
    static CUR: Cell<Look> = const { Cell::new(PLAIN) };
}
pub fn cur() -> Look {
    CUR.with(|c| c.get())
}
// paint something in a look (the one before comes back after)
pub fn with<R>(l: Look, f: impl FnOnce() -> R) -> R {
    let was = CUR.with(|c| c.replace(l));
    let r = f();
    CUR.with(|c| c.set(was));
    r
}
// the current card's accent (was the ACC constant)
pub fn acc() -> Rgba {
    cur().accent
}
// a card's own colours on a light card: white and the light greys turn into ink, a colour gets darker
pub fn ink(c: Rgba) -> Rgba {
    if !cur().dark {
        return c;
    }
    let (hi, lo) = (c.0.max(c.1).max(c.2), c.0.min(c.1).min(c.2));
    if hi - lo < 0.22 {
        // black stays black, white becomes ink
        let v = 1.0 - lum(c);
        Rgba(0.09 * v.max(0.6), 0.11 * v.max(0.6), 0.16 * v.max(0.6), c.3)
    } else {
        Rgba(c.0 * 0.52, c.1 * 0.52, c.2 * 0.52, c.3)
    }
}
// drawing that brings its own background (a white dial, a photo, a badge): no ink there
pub fn raw<R>(f: impl FnOnce() -> R) -> R {
    with(Look { dark: false, ..cur() }, f)
}
// what is drawn on a WHITE disc: near-black, and white on a light card, where the disc turns into ink
pub fn on_white() -> Rgba {
    if cur().dark { Rgba(1.0, 1.0, 1.0, 0.98) } else { Rgba(0.04, 0.06, 0.1, 1.0) }
}
fn lum(c: Rgba) -> f32 {
    0.2126 * c.0 + 0.7152 * c.1 + 0.0722 * c.2
}

// a number a setting stands for: the words older files hold, or the number itself
pub fn level_of(key: &str, v: &Value) -> f32 {
    if let Some(n) = v.as_f64() {
        return n as f32;
    }
    let w = v.as_str().unwrap_or("");
    match (key, w) {
        ("glass", "clear") => 8.0,
        ("glass", "light") => 20.0,
        ("glass", "dark") => 52.0,
        ("glass", _) => 34.0,
        ("glow", "off") => 0.0,
        ("glow", "soft") => 50.0,
        ("glow", "strong") => 180.0,
        ("glow", _) => 100.0,
        ("clock", "small") => 96.0,
        ("clock", "hide") => 0.0,
        ("clock", _) => 150.0,
        ("clockw", "thin") => 250.0,
        ("clockw", "bold") => 800.0,
        ("clockw", _) => 620.0,
        ("clocka", "soft") => 53.0,
        ("clocka", "ghost") => 29.0,
        // "full" was drawn a little see-through: the opacity went in twice
        ("clocka", _) => 86.0,
        _ => 0.0,
    }
}
// a colour setting: "#rrggbb", "system" (Mist's accent), "mist" (the cards' teal); None for "auto" and "theme"
pub fn colour(v: &str) -> Option<Rgba> {
    match v {
        "system" => Some(crate::theme::accent()),
        "mist" => Some(ACC),
        h if h.len() == 7 && h.starts_with('#') && h[1..].chars().all(|c| c.is_ascii_hexdigit()) => Some(Rgba::hex(h)),
        _ => None,
    }
}
// the colours offered for a card's body, its accent and its glow (the first ones are words, see `colour`)
pub const TONES: [(&str, &str); 9] = [("theme", "Z motywu"), ("#0b0d12", "Czarny"), ("#2b2f38", "Grafit"), ("#12233f", "Granat"), ("#12322b", "Butelkowa zieleń"), ("#3a1522", "Bordo"), ("#2b1c47", "Śliwka"), ("#f4f1ea", "Kremowy"), ("#ffffff", "Biały")];
pub const ACCENTS: [(&str, &str); 9] = [("mist", "Morski"), ("system", "Akcent systemu"), ("#7db7ff", "Niebieski"), ("#b79bff", "Fioletowy"), ("#ff9ac2", "Różowy"), ("#ff8a7a", "Koralowy"), ("#ffc46b", "Bursztynowy"), ("#9be08a", "Zielony"), ("#f4f7fb", "Biały")];
pub const GLOWS: [(&str, &str); 9] = [("auto", "Własny każdej karty"), ("system", "Akcent systemu"), ("#7db7ff", "Niebieski"), ("#b79bff", "Fioletowy"), ("#ff6fa8", "Różowy"), ("#ff7a5c", "Koralowy"), ("#ffb340", "Bursztynowy"), ("#6fdc7a", "Zielony"), ("#ffffff", "Biały")];
pub const CLOCKS: [(&str, &str); 11] = [("white", "Biały"), ("accent", "Morski"), ("system", "Akcent systemu"), ("warm", "Ciepły"), ("blue", "Niebieski"), ("pink", "Różowy"), ("#c9b6ff", "Fioletowy"), ("#ffb59a", "Koralowy"), ("#ffd98a", "Złoty"), ("#b9efc4", "Zielony"), ("#10141c", "Czarny")];
// the clock's typefaces by name (text::ALT; the ones not installed are left out)
pub const FACES: [(&str, &str); 10] = [("sf", "Mist"), ("rounded", "Zaokrąglony"), ("condensed", "Wąski"), ("wide", "Szeroki"), ("serif", "Elegancki"), ("slab", "Klasyczny"), ("mono", "Techniczny"), ("segoe", "Segoe"), ("cantarell", "Cantarell"), ("inter", "Inter")];
pub fn faces() -> Vec<(&'static str, &'static str)> {
    let have = crate::text::alt_faces();
    FACES.into_iter().filter(|f| matches!(f.0, "sf" | "condensed" | "wide") || have.contains(&f.0)).collect()
}
// the keys that make a look, and the ones that make the clock's
pub const LOOK_KEYS: [&str; 11] = ["body", "glass", "tone", "glow", "glowc", "accent", "radius", "edge", "shadow", "ink", "alpha"];
pub const CLOCK_KEYS: [&str; 10] = ["clock", "clockw", "clockc", "clocka", "clockf", "clockl", "clockg", "clocksh", "datep", "datesz"];

pub fn look(cfg: &Cfg, card: &str) -> Look {
    let o = |k: &str| cfg.look_opt(card, k);
    let n = |k: &str| level_of(k, &o(k));
    let s = |k: &str| o(k).as_str().unwrap_or("").to_string();
    let body = match s("body").as_str() {
        "solid" => Body::Solid,
        "outline" => Body::Outline,
        "bare" => Body::Bare,
        _ => Body::Glass,
    };
    let tone = colour(&s("tone"));
    let bg = (n("glass") / 100.0).clamp(0.0, 1.0);
    // dark letters by themselves only where the card is light enough to need them
    let light = tone.is_some_and(|t| lum(t) > 0.6) && (body == Body::Solid || body == Body::Glass && bg >= 0.5);
    Look {
        body,
        bg,
        tone,
        glow: (n("glow") / 100.0).clamp(0.0, 3.0),
        glowc: colour(&s("glowc")),
        accent: colour(&s("accent")).unwrap_or(ACC),
        radius: n("radius").clamp(0.0, 48.0),
        edge: match s("edge").as_str() {
            "thin" => Edge::Thin,
            "accent" => Edge::Accent,
            "off" => Edge::Off,
            _ => Edge::Glass,
        },
        shadow: (n("shadow") / 100.0).clamp(0.0, 1.0),
        dark: match s("ink").as_str() {
            "dark" => true,
            "light" => false,
            _ => light,
        },
        alpha: (n("alpha") / 100.0).clamp(0.2, 1.0),
    }
}

// ------------------------------------------------------------------ ready looks
// what each changes from the defaults; the cards, their order and their places stay
pub const PRESETS: [(&str, &str); 10] = [
    ("Standard", "{}"),
    ("Mrożone szkło", r##"{"glass":14,"glow":0,"edge":"glass","radius":30,"shadow":20,"clockw":300,"clocka":90}"##),
    ("Noc", r##"{"body":"solid","tone":"#0b0d12","glow":60,"edge":"thin","radius":20,"clockw":800}"##),
    ("Papier", r##"{"body":"solid","tone":"#f4f1ea","glow":0,"edge":"off","radius":18,"shadow":45,"accent":"#ff8a7a","clockf":"serif","clockw":500}"##),
    ("Kontur", r##"{"body":"outline","glow":0,"edge":"thin","radius":22,"shadow":0,"clockw":200}"##),
    ("Bez tła", r##"{"body":"bare","glow":0,"edge":"off","shadow":0,"clockf":"rounded","clockw":600}"##),
    ("Neon", r##"{"body":"solid","tone":"#0b0d12","glow":220,"glowc":"#b79bff","accent":"#ff9ac2","edge":"accent","radius":14,"clockc":"#c9b6ff","clockf":"condensed","clockw":700}"##),
    ("Granat", r##"{"glass":72,"tone":"#12233f","glow":120,"glowc":"#7db7ff","accent":"#7db7ff","radius":28,"clockc":"blue"}"##),
    ("Zachód", r##"{"glass":46,"tone":"#3a1522","glow":170,"glowc":"#ff7a5c","accent":"#ffc46b","radius":32,"clockc":"#ffb59a","clockf":"rounded","clockw":700,"clockg":"fade"}"##),
    ("Terminal", r##"{"body":"solid","tone":"#0b0d12","glow":0,"accent":"#9be08a","edge":"thin","radius":4,"shadow":10,"clockf":"mono","clockw":300,"clockc":"#b9efc4"}"##),
];
pub fn preset(i: usize) -> Value {
    PRESETS.get(i).and_then(|p| serde_json::from_str(p.1).ok()).unwrap_or(json!({}))
}
// the whole look and clock of a preset over what is there: the rest of `desk` stays, the cards' own looks go
pub fn apply_preset(cfg: &mut Value, i: usize) {
    let p = preset(i);
    if !cfg["desk"].is_object() {
        cfg["desk"] = json!({});
    }
    // a clock that is hidden stays hidden: the preset is a look
    let hidden = cfg["desk"]["clock"] == "hide";
    if let Some(d) = cfg["desk"].as_object_mut() {
        for k in LOOK_KEYS.iter().chain(CLOCK_KEYS.iter()).filter(|k| **k != "clock" || !hidden) {
            match p.get(*k) {
                Some(v) => d.insert(k.to_string(), v.clone()),
                None => d.remove(*k),
            };
        }
    }
    for (k, _) in WIDGETS {
        if let Some(o) = cfg[k].as_object_mut() {
            o.remove("skin");
        }
    }
}
// which preset the settings are at (None: something was changed by hand)
pub fn preset_now(cfg: &Cfg) -> Option<usize> {
    if WIDGETS.iter().any(|w| cfg.v[w.0]["skin"].is_object()) {
        return None;
    }
    let keys = || LOOK_KEYS.iter().chain(CLOCK_KEYS.iter()).filter(|k| **k != "clock");
    let def = |k: &str| crate::desktop::default_of("desk", k);
    (0..PRESETS.len()).find(|i| {
        let p = preset(*i);
        keys().all(|k| {
            let want = p.get(*k).cloned().unwrap_or(def(k));
            let now = cfg.opt("desk", k);
            want == now || (level_of(k, &want) != 0.0 && level_of(k, &want) == level_of(k, &now))
        })
    })
}

// ------------------------------------------------------------------ the places
#[derive(Clone, PartialEq, Debug)]
pub struct Slot {
    pub k: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
}
// everything in the monitor's logical pixels
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Layout {
    // the stage window: what it has to cover
    pub stage: (i32, i32, i32, i32),
    // the date, clock and sun line (x, y, w, h); no width: nothing of it is shown
    pub clock: (f32, f32, f32, f32),
    pub cards: Vec<Slot>,
    // asked for but without room on this monitor
    pub left_out: usize,
}
impl Layout {
    pub fn slot(&self, k: &str) -> Option<&Slot> {
        self.cards.iter().find(|s| s.k == k)
    }
}
pub const MAX_CARDS: usize = 8;
// room around the clock's pixmap for its blurred shadow
pub const CLOCK_PAD: f32 = 60.0;

// the clock's measures: shared by the layout and the painter
pub struct ClockM {
    pub style: Style,
    pub size: f32,
    pub stack: bool,
    pub analog: bool,
    pub pads: (f32, f32),
    pub clock_h: f32,
    pub date_h: f32,
    pub date_style: Style,
    // the block without the sun line, and how far down in it the date and clock start
    pub block_h: f32,
    pub dy: f32,
    pub sun: bool,
    pub w: f32,
}
// the block's height the composition is built on: the 22 px date over the 150 px clock
pub fn std_h(t: &mut Text) -> f32 {
    line_h(t, &st(22.0, 600.0)) + line_h(t, &st(150.0, 620.0)) - 34.0
}
pub fn clock_m(cfg: &Cfg, t: &mut Text) -> ClockM {
    let size = level_of("clock", &cfg.opt("desk", "clock"));
    let size = if size <= 0.0 { 0.0 } else { size.clamp(40.0, 260.0) };
    let weight = level_of("clockw", &cfg.opt("desk", "clockw")).clamp(100.0, 900.0);
    let kind = cfg.s("desk", "clockl");
    let (stack, analog) = (kind == "stack", kind == "analog");
    let sp = if size == 96.0 { -2.6 } else { -4.0 * size / 150.0 };
    let face = crate::text::clock_face(&cfg.s("desk", "clockf"), weight);
    let style = st(size, weight).spaced(sp).tnum().face(face);
    let pads = ((size * 14.0 / 150.0).round(), (size * 20.0 / 150.0).round());
    let clock_h = if size <= 0.0 {
        0.0
    } else if analog {
        (size * 1.5).round()
    } else {
        line_h(t, &style) - pads.0 - pads.1 + if stack { (size * 0.86).round() } else { 0.0 }
    };
    let dsz = level_of("datesz", &cfg.opt("desk", "datesz")).clamp(12.0, 60.0);
    let date_style = st(dsz, 600.0).face(match face {
        crate::text::Face::Ui => face,
        _ => crate::text::clock_face(&cfg.s("desk", "clockf"), 600.0),
    });
    let date_h = if cfg.s("desk", "date") != "hide" { line_h(t, &date_style) } else { 0.0 };
    // a dial needs air under the date
    let gap = if analog && date_h > 0.0 && clock_h > 0.0 { 14.0 } else { 0.0 };
    // what is hidden or smaller leaves its room at the top (the cards stay where they are)
    let free = cfg.free();
    let need = date_h + clock_h + gap;
    let block_h = if free { need } else { std_h(t).max(need) };
    let sun = cfg.s("desk", "sun") != "hide";
    let clock_w = if size <= 0.0 {
        0.0
    } else if analog {
        clock_h
    } else {
        width(t, if stack { "00" } else { "00:00" }, &style)
    };
    let date_w = if date_h > 0.0 { width(t, "Poniedziałek, 30 października", &date_style) } else { 0.0 };
    let w = clock_w.max(date_w).max(if sun { 240.0 } else { 0.0 }).ceil();
    ClockM { style, size, stack, analog, pads, clock_h, date_h: date_h + gap, date_style, block_h, dy: block_h - need, sun, w }
}

pub fn card_w(cfg: &Cfg, k: &str) -> f32 {
    if k == "weather" {
        return WX_W;
    }
    match cfg.v[k]["w"].as_str() {
        Some("l") => 428.0,
        Some("xl") => WX_W,
        _ => COL_W,
    }
}

pub fn layout(cfg: &Cfg, t: &mut Text, ow: i32, oh: i32) -> Layout {
    let shown = cfg.shown();
    let m = clock_m(cfg, t);
    let (fw, fh) = (ow as f32, oh as f32);
    let has_clock = m.size > 0.0 || m.date_h > 0.0 || m.sun;
    // the sun line hangs under the block: 16 px of air, 20 px of line
    let clock_h = m.block_h + if m.sun { 36.0 } else { 0.0 };
    let align = cfg.s("desk", "align");
    // ---- by itself: rows under the clock
    let mut rows: Vec<Vec<(String, f32)>> = Vec::new();
    for k in &shown {
        let w = card_w(cfg, k);
        match rows.last_mut() {
            Some(r) if r.iter().map(|c| c.1 + BENTO_GAP).sum::<f32>() + w <= fw - 40.0 => r.push((k.clone(), w)),
            _ => rows.push(vec![(k.clone(), w)]),
        }
    }
    let head = m.block_h + 76.0;
    let top = STAGE_TOP as f32;
    let step = BENTO_H + BENTO_GAP;
    // rows that would end under the screen's edge are left out (the first one always shows)
    while rows.len() > 1 && (if cfg.free() { 0.0 } else { top.min(60.0) }) + head + rows.len() as f32 * step - BENTO_GAP > fh - 8.0 {
        rows.pop();
    }
    let total = if rows.is_empty() { clock_h } else { head + rows.len() as f32 * step - BENTO_GAP };
    let y0 = match cfg.s("desk", "valign").as_str() {
        "middle" => ((fh - total) / 2.0).round().max(60.0),
        "bottom" => (fh - total - 110.0).round().max(60.0),
        _ => top.min((fh - 8.0 - total).max(60.0)),
    };
    let stage_x = ((ow - STAGE_W as i32) / 2) as f32;
    let mut cards = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        let row: f32 = r.iter().map(|c| c.1).sum::<f32>() + BENTO_GAP * (r.len() as f32 - 1.0);
        let mut x = match align.as_str() {
            "left" => 40.0,
            "right" => fw - 40.0 - row,
            _ => stage_x + 40.0 + ((BENTO_W - row) / 2.0).round(),
        };
        for (k, w) in r {
            cards.push(Slot { k: k.clone(), x, y: y0 + head + i as f32 * step, w: *w });
            x += w + BENTO_GAP;
        }
    }
    let half = (m.w / 2.0).ceil();
    let cx = match align.as_str() {
        "left" => 40.0,
        "right" => fw - 40.0 - 2.0 * half,
        _ => stage_x + STAGE_W as f32 / 2.0 - half,
    };
    let mut clock = (cx, y0, if has_clock { 2.0 * half } else { 0.0 }, clock_h);
    // ---- free: where they were put, on the screen; one without a place takes the first free spot
    if cfg.free() {
        let at = |k: &str| -> Option<(f32, f32)> {
            let p = &cfg.v["desk"]["at"][k];
            Some((p[0].as_f64()? as f32, p[1].as_f64()? as f32))
        };
        // the clock is held by a point of its box (0 left / top, 0.5 middle, 1 right / bottom): another typeface or
        // size grows around it. Without one (older files) by the corner
        let hold = |i: usize| cfg.v["desk"]["at"]["clock"][i].as_f64().unwrap_or(0.0) as f32;
        let keep = |p: (f32, f32), w: f32, h: f32| (p.0.clamp(0.0, (fw - w).max(0.0)).round(), p.1.clamp(0.0, (fh - h).max(0.0)).round());
        if let Some(p) = at("clock") {
            (clock.0, clock.1) = keep((p.0 - hold(2) * clock.2, p.1 - hold(3) * clock.3), clock.2, clock.3);
        }
        let mut put: Vec<Slot> = Vec::new();
        for k in &shown {
            if let Some(p) = at(k) {
                let w = card_w(cfg, k);
                let p = keep(p, w, BENTO_H);
                put.push(Slot { k: k.clone(), x: p.0, y: p.1, w });
            }
        }
        for k in shown.iter().filter(|k| at(k).is_none()) {
            let w = card_w(cfg, k);
            let p = spot(&around(&put, clock, ""), (w, BENTO_H), beside(&put, clock, w, fw), (fw, fh));
            put.push(Slot { k: k.clone(), x: p.0, y: p.1, w });
        }
        // in the cards' order: the last one is on top
        put.sort_by_key(|s| shown.iter().position(|k| *k == s.k));
        cards = put;
    }
    // ---- the window that holds it: the clock with its shadow's room at the sides, the cards with theirs
    let mut b: Option<(f32, f32, f32, f32)> = None;
    let mut grow = |x0: f32, y0: f32, x1: f32, y1: f32| {
        b = Some(b.map(|b| (b.0.min(x0), b.1.min(y0), b.2.max(x1), b.3.max(y1))).unwrap_or((x0, y0, x1, y1)));
    };
    if has_clock {
        grow(clock.0 - CLOCK_PAD, clock.1, clock.0 + clock.2 + CLOCK_PAD, clock.1 + clock.3 + 40.0);
    }
    for s in &cards {
        grow(s.x - 40.0, s.y - 40.0, s.x + s.w + 40.0, s.y + BENTO_H + 60.0);
    }
    let b = b.unwrap_or((0.0, 0.0, 1.0, 1.0));
    let (x0, y0) = (b.0.max(0.0) as i32, b.1.max(0.0) as i32);
    let (x1, y1) = ((b.2.min(fw).ceil() as i32).max(x0 + 1), (b.3.min(fh).ceil() as i32).max(y0 + 1));
    let left_out = shown.len() - cards.len();
    Layout { stage: (x0, y0, x1 - x0, y1 - y0), clock, cards, left_out }
}

fn hits(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32), gap: f32) -> bool {
    a.0 < b.0 + b.2 + gap && b.0 < a.0 + a.2 + gap && a.1 < b.1 + b.3 + gap && b.1 < a.1 + a.3 + gap
}
// what stands around the thing `k`: the other cards and the clock
pub fn around(cards: &[Slot], clock: (f32, f32, f32, f32), k: &str) -> Vec<(f32, f32, f32, f32)> {
    let mut v: Vec<_> = cards.iter().filter(|s| s.k != k).map(|s| (s.x, s.y, s.w, BENTO_H)).collect();
    if k != "clock" && clock.2 > 0.0 {
        v.push(clock);
    }
    v
}
// where a card nobody placed yet would go: after the last one, or under the clock
fn beside(put: &[Slot], clock: (f32, f32, f32, f32), w: f32, fw: f32) -> (f32, f32) {
    match put.last() {
        Some(s) => (s.x + s.w + BENTO_GAP, s.y),
        None if clock.2 > 0.0 => (clock.0 + (clock.2 - w) / 2.0, clock.1 + clock.3 + CLOCK_GAP),
        None => ((fw - w) / 2.0, STAGE_TOP as f32),
    }
}
// how far a guide line may be from the side it stands for (beside a card it runs in the middle of the gap)
pub const SIDE: f32 = BENTO_GAP / 2.0 + 1.0;
// the air between the clock and the cards under it
const CLOCK_GAP: f32 = 40.0;
// the free place nearest to `near` that is level with something: the other things' edges and middles, the usual gap
// beside them, the screen's margins. A place in the same row is nearer than one above or below
pub fn spot(others: &[(f32, f32, f32, f32)], size: (f32, f32), near: (f32, f32), screen: (f32, f32)) -> (f32, f32) {
    let axis = |len: f32, full: f32, near: f32, rs: &mut dyn Iterator<Item = (f32, f32)>| -> Vec<f32> {
        let mut c = vec![40.0, full - 40.0 - len, ((full - len) / 2.0).round()];
        if others.is_empty() {
            c.push(near.round());
        }
        for (a, l) in rs {
            c.extend([a, a + l - len, (a + (l - len) / 2.0).round(), a + l + BENTO_GAP, a - len - BENTO_GAP, a + l + CLOCK_GAP]);
        }
        c.retain(|v| *v >= 20.0 && v + len <= full - 20.0);
        c
    };
    let xs = axis(size.0, screen.0, near.0, &mut others.iter().map(|o| (o.0, o.2)));
    let ys = axis(size.1, screen.1, near.1, &mut others.iter().map(|o| (o.1, o.3)));
    let mut best: Option<(f32, (f32, f32))> = None;
    for y in &ys {
        for x in &xs {
            let d = (x - near.0).hypot((y - near.1) * 2.0);
            if best.is_none_or(|b| d < b.0) && !others.iter().any(|o| hits((*x, *y, size.0, size.1), *o, BENTO_GAP - 1.0)) {
                best = Some((d, (*x, *y)));
            }
        }
    }
    // no room at all: where it was meant to be, on the screen
    best.map(|b| b.1).unwrap_or((near.0.clamp(0.0, (screen.0 - size.0).max(0.0)).round(), near.1.clamp(0.0, (screen.1 - size.1).max(0.0)).round()))
}
// a thing lies on another one (the clock's box is as wide as its longest date: touching its edge is no overlap)
pub fn covered(l: &Layout, k: &str) -> bool {
    let me = if k == "clock" { l.clock } else { l.slot(k).map(|s| (s.x, s.y, s.w, BENTO_H)).unwrap_or_default() };
    me.2 > 0.0 && around(&l.cards, l.clock, k).iter().any(|o| hits(me, *o, if k == "clock" || *o == l.clock { -24.0 } else { 0.0 }))
}
// the clock's entry in desk.at: held by its left, middle or right (hx), and by its foot when a card stands under it
// or it is low on the screen, so the air between them stays
pub fn clock_place(c: (f32, f32, f32, f32), cards: &[Slot], hx: f32, fh: f32) -> Value {
    let foot = c.1 + c.3;
    let under = cards.iter().any(|s| s.x < c.0 + c.2 && c.0 < s.x + s.w && s.y >= foot - 24.0 && s.y < foot + 200.0);
    let hy = if under || c.1 + c.3 / 2.0 > fh * 0.6 { 1 } else { 0 };
    let hx = if hx == 0.5 { json!(0.5) } else { json!(hx as i64) };
    json!([(c.0 + hx.as_f64().unwrap_or(0.0) as f32 * c.2).round() as i64, (c.1 + hy as f32 * c.3).round() as i64, hx, hy])
}
// which way the date, clock and sun line are set in their box: free, towards the side they are held by
pub fn clock_align(cfg: &Cfg) -> f32 {
    if let (true, Some(h)) = (cfg.free(), cfg.v["desk"]["at"]["clock"][2].as_f64()) {
        return if h < 0.25 { 0.0 } else if h > 0.75 { 1.0 } else { 0.5 };
    }
    match cfg.s("desk", "align").as_str() {
        "left" => 0.0,
        "right" => 1.0,
        _ => 0.5,
    }
}

// a dragged thing at (x, y) lines up with the screen's middle and margins, the other things' edges and the usual gap
// beside them, when it is within `near` px; else it stands on a grid of 10 px (near 0: exactly where it is).
// Returns the place and the lines it met (x, then y)
#[allow(clippy::type_complexity)]
pub fn snap(p: (f32, f32), size: (f32, f32), others: &[(f32, f32, f32, f32)], screen: (f32, f32), near: f32) -> ((f32, f32), (Option<f32>, Option<f32>)) {
    let axis = |v: f32, len: f32, full: f32, rs: &mut dyn Iterator<Item = (f32, f32)>| -> (f32, Option<f32>) {
        // (where the thing would start, the line to draw)
        let mut c = vec![(40.0, 40.0), (full - 40.0 - len, full - 40.0), ((full - len) / 2.0, full / 2.0)];
        for (a, l) in rs {
            c.extend([(a, a), (a + l - len, a + l), (a + (l - len) / 2.0, a + l / 2.0), (a + l + BENTO_GAP, a + l + BENTO_GAP / 2.0), (a - len - BENTO_GAP, a - BENTO_GAP / 2.0)]);
        }
        let best = c.into_iter().map(|c| ((c.0 - v).abs(), c)).filter(|c| c.0 <= near).min_by(|a, b| a.0.total_cmp(&b.0));
        let v = best.map(|b| b.1 .0).unwrap_or(if near > 0.0 { (v / 10.0).round() * 10.0 } else { v }).clamp(0.0, (full - len).max(0.0)).round();
        (v, best.map(|b| b.1 .1))
    };
    let (x, gx) = axis(p.0, size.0, screen.0, &mut others.iter().map(|o| (o.0, o.2)));
    let (y, gy) = axis(p.1, size.1, screen.1, &mut others.iter().map(|o| (o.1, o.3)));
    ((x, y), (gx, gy))
}
// every thing's place as it stands now, for desk.at (turning "free" on, a widget added while it is on)
pub fn places(cfg: &Cfg, l: &Layout, fh: f32) -> Value {
    let mut o = serde_json::Map::new();
    if l.clock.2 > 0.0 {
        o.insert("clock".into(), clock_place(l.clock, &l.cards, clock_align(cfg), fh));
    }
    for s in &l.cards {
        o.insert(s.k.clone(), json!([s.x as i64, s.y as i64]));
    }
    Value::Object(o)
}

// ------------------------------------------------------------------ saved arrangements
// ~/.config/mist/desks/<name>.json: widgets.json without the lock screen's part
pub fn sets_dir() -> String {
    format!("{}/desks", Cfg::dir())
}
pub fn sets(dir: &str) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".json").map(String::from)).filter(|n| !n.starts_with('.')).collect();
    v.sort_by_key(|n| n.to_lowercase());
    v
}
// a name as a file name: no path parts
fn file_of(dir: &str, name: &str) -> Option<String> {
    let n: String = name.trim().chars().filter(|c| !c.is_control() && *c != '/').take(60).collect();
    let n = n.trim_start_matches('.').trim().to_string();
    (!n.is_empty()).then(|| format!("{dir}/{n}.json"))
}
pub fn set_save(dir: &str, name: &str, cfg: &Value) -> bool {
    let Some(p) = file_of(dir, name) else { return false };
    let mut v = cfg.clone();
    if let Some(o) = v.as_object_mut() {
        o.remove("lock");
    }
    std::fs::create_dir_all(dir).is_ok() && std::fs::write(p, serde_json::to_string_pretty(&v).unwrap_or_default()).is_ok()
}
// the saved arrangement over the current settings (the lock screen's stay)
pub fn set_load(dir: &str, name: &str, cfg: &Value) -> Option<Value> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(file_of(dir, name)?).ok()?).ok()?;
    let mut o = v.as_object()?.clone();
    o.remove("lock");
    if let Some(l) = cfg.get("lock") {
        o.insert("lock".into(), l.clone());
    }
    Some(Value::Object(o))
}
pub fn set_delete(dir: &str, name: &str) -> bool {
    file_of(dir, name).is_some_and(|p| std::fs::remove_file(p).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cfg(v: Value) -> Cfg {
        Cfg { v }
    }
    fn overlap(l: &Layout) -> bool {
        l.cards.iter().enumerate().any(|(i, a)| l.cards[i + 1..].iter().any(|b| hits((a.x, a.y, a.w, BENTO_H), (b.x, b.y, b.w, BENTO_H), 0.0)))
    }

    // three cards on a 1080p monitor stand exactly where they always did
    #[test]
    fn default_place_is_the_old_one() {
        if !crate::text::has_ui_font() {
            return;
        }
        let mut t = Text::new();
        let c = cfg(json!({ "order": ["calendar", "weather", "system"], "desk": { "cards": 3 } }));
        let l = layout(&c, &mut t, 1920, 1080);
        let y = STAGE_TOP as f32 + std_h(&mut t) + 76.0;
        assert_eq!(l.stage, (322, STAGE_TOP, STAGE_W as i32, (std_h(&mut t) + 76.0 + BENTO_H + 60.0) as i32));
        assert_eq!(l.cards.iter().map(|s| (s.k.as_str(), s.x, s.y)).collect::<Vec<_>>(), [("calendar", 362.0, y), ("weather", 686.0, y), ("system", 1250.0, y)]);
    }

    // any number of cards: on the screen, not over each other; what has no room is counted, not drawn outside
    #[test]
    fn rows_fit_the_screen() {
        if !crate::text::has_ui_font() {
            return;
        }
        let mut t = Text::new();
        let order = ["calendar", "weather", "system", "clocks", "music", "note", "time", "photo"];
        for (w, h) in [(1366, 768), (1920, 1080), (2560, 1440), (3440, 1440)] {
            for n in 0..=MAX_CARDS {
                for al in ["left", "center", "right"] {
                    for va in ["top", "middle", "bottom"] {
                        let c = cfg(json!({ "order": order, "desk": { "cards": n, "align": al, "valign": va }, "music": { "w": "xl" } }));
                        let l = layout(&c, &mut t, w, h);
                        assert_eq!(l.cards.len() + l.left_out, n);
                        assert!(!overlap(&l), "{w}x{h} {n} {al} {va}");
                        assert!(l.cards.iter().all(|s| s.x >= 0.0 && s.x + s.w <= w as f32 && s.y + BENTO_H <= h as f32), "{w}x{h} {n} {al} {va}: {l:?}");
                        assert!(l.stage.0 >= 0 && l.stage.1 >= 0 && l.stage.0 + l.stage.2 <= w && l.stage.1 + l.stage.3 <= h);
                    }
                }
            }
        }
        // 1080p holds two rows
        let c = cfg(json!({ "order": order, "desk": { "cards": 6 } }));
        assert_eq!(layout(&c, &mut t, 1920, 1080).left_out, 0);
    }

    // turning "free" on moves nothing; a new card takes a free spot; a place off the screen comes back on it
    #[test]
    fn free_places() {
        if !crate::text::has_ui_font() {
            return;
        }
        let mut t = Text::new();
        let mut c = cfg(json!({ "order": ["calendar", "weather", "system", "note"], "desk": { "cards": 3 } }));
        let a = layout(&c, &mut t, 1920, 1080);
        c.v["desk"]["at"] = places(&c, &a, 1080.0);
        c.v["desk"]["arrange"] = json!("free");
        let b = layout(&c, &mut t, 1920, 1080);
        assert_eq!(a.cards, b.cards);
        c.v["desk"]["cards"] = json!(4);
        let l = layout(&c, &mut t, 1920, 1080);
        assert!(l.cards.len() == 4 && !overlap(&l), "{l:?}");
        c.v["desk"]["at"]["note"] = json!([5000, -80]);
        let l = layout(&c, &mut t, 1920, 1080);
        assert_eq!(l.slot("note").map(|s| (s.x, s.y)), Some((1920.0 - COL_W, 0.0)));
    }

    // another size, typeface, date or layout of the clock: its middle and the air over the cards stay
    #[test]
    fn free_clock_stays_put() {
        if !crate::text::has_ui_font() {
            return;
        }
        let mut t = Text::new();
        let mut c = cfg(json!({ "order": ["calendar", "weather", "system"], "desk": { "cards": 3 } }));
        let a = layout(&c, &mut t, 1920, 1080);
        c.v["desk"]["at"] = places(&c, &a, 1080.0);
        c.v["desk"]["arrange"] = json!("free");
        let base = c.v.clone();
        let looks = [json!({ "clock": 60 }), json!({ "clock": 190 }), json!({ "clockf": "mono" }), json!({ "clockf": "wide", "clockw": 900 }), json!({ "date": "hide" }), json!({ "datesz": 50 }), json!({ "clockl": "analog", "clock": 90 }), json!({ "clockl": "stack", "clock": 80 })];
        for look in looks {
            c.v = base.clone();
            for (k, v) in look.as_object().unwrap() {
                c.v["desk"][k] = v.clone();
            }
            let l = layout(&c, &mut t, 1920, 1080);
            assert_eq!(l.clock.0 + l.clock.2 / 2.0, a.clock.0 + a.clock.2 / 2.0, "{look}");
            assert!((l.clock.1 + l.clock.3 - a.clock.1 - a.clock.3).abs() <= 1.0, "{look}: {:?} {:?}", l.clock, a.clock);
            assert_eq!(l.cards, a.cards);
        }
        // held by its left it stays level with what is above and below it
        c.v = base;
        c.v["desk"]["at"]["clock"] = json!([40, 60, 0, 0]);
        for s in [60, 200] {
            c.v["desk"]["clock"] = json!(s);
            let l = layout(&c, &mut t, 1920, 1080);
            assert_eq!((l.clock.0, l.clock.1, clock_align(&c)), (40.0, 60.0, 0.0));
        }
    }

    // a free place is level with its neighbours, never on them
    #[test]
    fn free_spots() {
        let screen = (1920.0, 1080.0);
        let row = [(40.0, 300.0, 308.0, BENTO_H), (40.0 + 2.0 * (308.0 + BENTO_GAP), 300.0, 308.0, BENTO_H)];
        // the hole in the row
        assert_eq!(spot(&row, (308.0, BENTO_H), (500.0, 340.0), screen), (40.0 + 308.0 + BENTO_GAP, 300.0));
        // dropped on a card: beside it, in its row
        let p = spot(&row[..1], (308.0, BENTO_H), (60.0, 310.0), screen);
        assert!(p.1 == 300.0 || p.0 == 40.0, "{p:?}");
        assert!(!hits((p.0, p.1, 308.0, BENTO_H), row[0], 0.0));
        // a full screen: still on it
        let p = spot(&[(0.0, 0.0, 1920.0, 1080.0)], (308.0, BENTO_H), (5000.0, -50.0), screen);
        assert_eq!(p, (1920.0 - 308.0, 0.0));
    }

    #[test]
    fn snapping() {
        let others = [(100.0, 200.0, 308.0, 312.0)];
        // beside the other card, one gap away and level with it
        let (p, g) = snap((430.0, 206.0), (308.0, 312.0), &others, (1920.0, 1080.0), 10.0);
        assert_eq!(p, (424.0, 200.0));
        assert_eq!(g, (Some(416.0), Some(200.0)));
        // nothing near: the grid of 10 px, or as it is without snapping
        assert_eq!(snap((903.0, 638.0), (308.0, 312.0), &others, (1920.0, 1080.0), 6.0).0, (900.0, 640.0));
        assert_eq!(snap((903.0, 638.0), (308.0, 312.0), &others, (1920.0, 1080.0), 0.0).0, (903.0, 638.0));
        assert_eq!(snap((900.0, 640.0), (308.0, 312.0), &others, (1920.0, 1080.0), 6.0).0, (900.0, 640.0));
        // the screen's middle
        assert_eq!(snap((801.0, 640.0), (308.0, 312.0), &others, (1920.0, 1080.0), 10.0).0 .0, 806.0);
    }

    // old files' words and new numbers mean the same thing; a card's own look wins key by key
    #[test]
    fn looks() {
        let c = cfg(json!({ "desk": { "glass": "dark", "glow": "off" }, "note": { "skin": { "radius": 8, "tone": "#ffffff", "glass": 80 } } }));
        assert_eq!((look(&c, "system").bg, look(&c, "system").glow, look(&c, "system").radius), (0.52, 0.0, 26.0));
        let n = look(&c, "note");
        assert_eq!((n.bg, n.radius, n.glow, n.dark), (0.8, 8.0, 0.0, true));
        assert_eq!(look(&cfg(json!({})), "system"), PLAIN);
        // text on the light card is dark, on the others it is as it was
        with(n, || assert!(ink(Rgba(1.0, 1.0, 1.0, 0.9)).0 < 0.2));
        assert_eq!(ink(Rgba(1.0, 1.0, 1.0, 0.9)), Rgba(1.0, 1.0, 1.0, 0.9));
    }

    #[test]
    fn presets_apply_and_are_recognised() {
        for i in 0..PRESETS.len() {
            assert!(serde_json::from_str::<Value>(PRESETS[i].1).is_ok(), "{}", PRESETS[i].0);
            let mut v = json!({ "desk": { "cards": 5, "h12": "12", "glass": 77 }, "note": { "size": "large", "skin": { "radius": 1 } } });
            apply_preset(&mut v, i);
            assert!(v["note"]["skin"].is_null() && v["note"]["size"] == "large" && v["desk"]["cards"] == 5 && v["desk"]["h12"] == "12");
            assert_eq!(preset_now(&cfg(v)), Some(i), "{}", PRESETS[i].0);
        }
        assert_eq!(preset_now(&cfg(json!({ "desk": { "glass": 77 } }))), None);
        // words that mean the default are the default
        assert_eq!(preset_now(&cfg(json!({ "desk": { "glass": "normal", "clockw": "regular", "clocka": "full" } }))), Some(0));
    }

    #[test]
    fn saved_sets() {
        let dir = format!("{}/mist-desks-{}", std::env::temp_dir().display(), std::process::id());
        let v = json!({ "desk": { "cards": 2 }, "lock": { "dim": "strong" } });
        assert!(set_save(&dir, "../Praca", &v));
        assert_eq!(sets(&dir), ["Praca"]);
        let back = set_load(&dir, "Praca", &json!({ "desk": { "cards": 7 }, "lock": { "dim": "none" } })).unwrap();
        assert_eq!(back, json!({ "desk": { "cards": 2 }, "lock": { "dim": "none" } }));
        assert!(!set_save(&dir, " / ", &v) && set_load(&dir, "nie ma", &v).is_none());
        assert!(set_delete(&dir, "Praca") && sets(&dir).is_empty());
        let _ = std::fs::remove_dir(&dir);
    }
}
