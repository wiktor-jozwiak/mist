// How the lock screen looks (widgets.json, "lock"): the clock with its date and lines, where it and the password
// stand, the avatar, the field, the background. Only drawing and measuring: the locker itself (lock.rs) and the
// preview in Mist Settings both paint with this, so what is set is what is seen. The defaults are the look the lock
// screen always had.
use crate::desklook::colour;
use crate::desktop::{clock_colour, line_h, put_with_shadow, Cfg};
use crate::gfx::{rrect_path, Canvas, Rgba};
use crate::text::{Style, Text};
use serde_json::{json, Value};
use tiny_skia::{FillRule, FilterQuality, Paint, Pattern, Pixmap, PixmapPaint, SpreadMode, Transform};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fill {
    Glass,
    Solid,
    Fade,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Field {
    Glass,
    Solid,
    Light,
    Outline,
    Line,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Blur {
    Wake,
    Always,
    Never,
}
#[derive(Clone, PartialEq, Debug)]
pub struct Look {
    pub size: f32,
    pub weight: f32,
    pub stack: bool,
    pub analog: bool,
    pub face: String,
    pub fill: Fill,
    pub tint: Rgba,
    pub alpha: f32,
    // the shadow's strength against the usual one
    pub depth: f32,
    pub h12: bool,
    // full, year, day, short, hide
    pub date: String,
    pub date_below: bool,
    pub date_size: f32,
    pub extra: Vec<String>,
    pub note: String,
    // the clock's top in percent of the screen (100: as low as it goes); 0 left, 0.5 middle, 1 right
    pub pos: f32,
    pub align: f32,
    // the avatar and the field: at the foot of the screen or in its middle
    pub who_mid: bool,
    pub who_align: f32,
    pub who_wake: bool,
    pub avatar: bool,
    pub avatar_size: f32,
    pub square: bool,
    pub name: bool,
    pub hint: bool,
    pub power: bool,
    pub field: Field,
    pub field_w: f32,
    pub field_r: f32,
    pub blur: Blur,
    pub blur_r: usize,
    // the vignette's strength, a veil over everything
    pub dim: (f32, f32),
    // the photo's colours, 1: as they are
    pub sat: f32,
    // a photo of its own; a plain colour; neither: the desktop's photo
    pub photo: Option<String>,
    pub plain: Option<Rgba>,
}

pub const FIELD_H: f32 = 36.0;
// from the screen's side to what stands at it
const SIDE: f32 = 80.0;
// room around the clock's lines for their shadows
pub const PAD: f32 = 60.0;

// the keys a ready look sets; what is shown (lines, note, 12 h, the background) stays
pub const STYLE_KEYS: [&str; 27] = [
    "clock", "clockw", "clockc", "clocka", "clockf", "clockl", "clockg", "clocksh", "datep", "datesz", "pos", "align", "whop", "walign", "avatar", "avs", "avsh", "name", "field", "fieldw", "fieldr", "blur", "blurs", "dim", "vig", "sat", "whow",
];
pub const PRESETS: [(&str, &str); 10] = [
    ("Standard", "{}"),
    ("Minimalny", r##"{"clock":88,"clockw":250,"clockg":"solid","align":"left","pos":100,"avatar":"hide","name":"hide","whow":"wake","datep":"bottom","datesz":20}"##),
    ("Plakat", r##"{"clock":240,"clockw":900,"clockl":"stack","clockf":"condensed","pos":8,"avs":56}"##),
    ("Wskazówki", r##"{"clock":190,"clockl":"analog","clockw":500,"pos":9,"datep":"bottom"}"##),
    ("Elegancki", r##"{"clock":170,"clockf":"serif","clockw":400,"clockc":"warm","clockg":"solid","datep":"bottom","pos":14,"field":"line"}"##),
    ("Noc", r##"{"clock":150,"clockw":200,"sat":"gray","dim":45,"blur":"always","field":"outline"}"##),
    ("Neon", r##"{"clock":210,"clockf":"condensed","clockw":700,"clockc":"#c9b6ff","clockg":"fade","dim":35,"field":"outline","pos":12}"##),
    ("Papier", r##"{"clock":150,"clockf":"slab","clockw":500,"clockg":"solid","sat":"muted","field":"light","fieldr":8,"avsh":"square"}"##),
    ("Terminal", r##"{"clock":120,"clockf":"mono","clockw":300,"clockc":"#b9efc4","clockg":"solid","align":"left","walign":"left","dim":50,"sat":"gray","field":"solid","fieldr":3,"avsh":"square","avs":56}"##),
    ("Z boku", r##"{"clock":130,"clockl":"stack","clockw":800,"align":"left","pos":12,"walign":"left"}"##),
];
pub fn apply_preset(cfg: &mut Value, i: usize) {
    let p: Value = PRESETS.get(i).and_then(|p| serde_json::from_str(p.1).ok()).unwrap_or(json!({}));
    if !cfg["lock"].is_object() {
        cfg["lock"] = json!({});
    }
    if let Some(o) = cfg["lock"].as_object_mut() {
        for k in STYLE_KEYS {
            match p.get(k) {
                Some(v) => o.insert(k.into(), v.clone()),
                None => o.remove(k),
            };
        }
    }
}
pub fn preset_now(cfg: &Cfg) -> Option<usize> {
    let me = of(cfg);
    (0..PRESETS.len()).find(|i| {
        let mut v = cfg.v.clone();
        apply_preset(&mut v, *i);
        of(&Cfg { v }) == me
    })
}

// a number a setting stands for: the words older files hold, or the number itself
pub fn level(key: &str, v: &Value) -> f32 {
    if let Some(n) = v.as_f64() {
        return n as f32;
    }
    match (key, v.as_str().unwrap_or("")) {
        ("clock", "small") => 109.12,
        ("clock", "hide") => 0.0,
        ("clock", _) => 176.0,
        ("clockw", "thin") => 300.0,
        ("clockw", "bold") => 850.0,
        ("clockw", _) => 700.0,
        ("pos", "middle") => 26.0,
        ("pos", "bottom") => 100.0,
        ("pos", _) => 7.5,
        ("dim", "strong") => 28.0,
        _ => 0.0,
    }
}
fn side(s: &str) -> f32 {
    match s {
        "left" => 0.0,
        "right" => 1.0,
        _ => 0.5,
    }
}

pub fn of(cfg: &Cfg) -> Look {
    let s = |k: &str| cfg.s("lock", k);
    let n = |k: &str| level(k, &cfg.opt("lock", k));
    let size = n("clock");
    let kind = s("clockl");
    Look {
        size: if size <= 0.0 { 0.0 } else { size.clamp(40.0, 320.0) },
        weight: n("clockw").clamp(100.0, 900.0),
        stack: kind == "stack",
        analog: kind == "analog",
        face: s("clockf"),
        fill: match s("clockg").as_str() {
            "solid" => Fill::Solid,
            "fade" => Fill::Fade,
            _ => Fill::Glass,
        },
        tint: clock_colour(&s("clockc")),
        alpha: (n("clocka") / 100.0).clamp(0.1, 1.0),
        depth: match s("clocksh").as_str() {
            "off" => 0.0,
            "strong" => 2.6,
            _ => 1.0,
        },
        h12: s("h12") == "12",
        date: if s("date") == "hide" { "hide".into() } else { s("datef") },
        date_below: s("datep") == "bottom",
        date_size: n("datesz").clamp(12.0, 60.0),
        extra: cfg.list("lock", "extra"),
        note: s("note").chars().filter(|c| !c.is_control()).take(120).collect(),
        pos: n("pos").clamp(0.0, 100.0),
        align: side(&s("align")),
        who_mid: s("whop") == "middle",
        who_align: side(&s("walign")),
        who_wake: s("whow") == "wake",
        avatar: s("avatar") != "hide",
        avatar_size: n("avs").clamp(40.0, 160.0).round(),
        square: s("avsh") == "square",
        name: s("name") != "hide",
        hint: s("hint") != "hide",
        power: s("power") != "hide",
        field: match s("field").as_str() {
            "solid" => Field::Solid,
            "light" => Field::Light,
            "outline" => Field::Outline,
            "line" => Field::Line,
            _ => Field::Glass,
        },
        field_w: n("fieldw").clamp(180.0, 460.0).round(),
        field_r: n("fieldr").clamp(0.0, FIELD_H / 2.0),
        blur: match s("blur").as_str() {
            "always" => Blur::Always,
            "never" => Blur::Never,
            _ => Blur::Wake,
        },
        // 40 % is the 9 px (of the half size picture) it was drawn with
        blur_r: ((n("blurs") * 9.0 / 40.0).round() as usize).clamp(1, 24),
        dim: {
            // "none" meant no vignette either
            let v = &cfg.v["lock"]["vig"];
            let on = if v.is_null() { cfg.s("lock", "dim") != "none" } else { v != "hide" };
            (if on { 1.0 } else { 0.0 }, (n("dim") / 100.0).clamp(0.0, 0.9))
        },
        sat: match s("sat").as_str() {
            "gray" => 0.0,
            "muted" => 0.5,
            _ => 1.0,
        },
        photo: (s("bg") == "photo").then(|| s("bgi")).filter(|p| !p.is_empty()),
        plain: (s("bg") == "color").then(|| colour(&s("bgc")).unwrap_or(Rgba::hex("#10141c"))),
    }
}

// ------------------------------------------------------------------ where things stand
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Who {
    pub cx: f32,
    pub top: f32,
    pub name_y: f32,
    // the field's corner, not rounded
    pub field: (f32, f32),
    pub hint_y: f32,
    pub end: f32,
}
pub fn who(t: &mut Text, l: &Look, w: f32, h: f32) -> Who {
    let (nh, hh) = (line_h(t, &Style::ui(17.0, 600.0)), line_h(t, &Style::ui(13.0, 500.0)));
    let av = if l.avatar { l.avatar_size + 12.0 } else { 0.0 };
    let name = if l.name { nh + 14.0 } else { 0.0 };
    let total = av + name + FIELD_H + 12.0 + hh;
    let top = if l.who_mid { (h * 0.6 - total / 2.0).round() } else { h - (h * 0.09).round() - total };
    let half = l.field_w / 2.0;
    let cx = if l.who_align == 0.0 { SIDE + half } else if l.who_align == 1.0 { w - SIDE - half } else { w / 2.0 };
    let fy = top + av + name;
    Who { cx, top, name_y: top + av, field: (cx - half, fy), hint_y: fy + FIELD_H + 12.0, end: top + total }
}

// the clock's lines, measured
struct Clock {
    k: f32,
    style: Style,
    date_style: Style,
    date: String,
    lines: Vec<String>,
    step: f32,
    date_h: f32,
    clock_h: f32,
    extra: Vec<String>,
    w: f32,
    h: f32,
}
const EXTRA_H: f32 = 26.0;
fn extra_style() -> Style {
    Style::ui(17.0, 560.0)
}
fn measure(t: &mut Text, l: &Look, size: f32) -> Clock {
    let now = crate::data::now();
    let tm = crate::data::local(now);
    const DAYS: [&str; 7] = ["Niedziela", "Poniedziałek", "Wtorek", "Środa", "Czwartek", "Piątek", "Sobota"];
    let (day, month) = (DAYS[tm.tm_wday as usize], crate::data::MONTHS_GEN[tm.tm_mon as usize]);
    let date = match l.date.as_str() {
        "hide" => String::new(),
        "short" => format!("{}, {}.{:02}", crate::data::DAYS_SHORT[tm.tm_wday as usize], tm.tm_mday, tm.tm_mon + 1),
        "day" => day.to_string(),
        "year" => format!("{}, {} {} {}", crate::i18n::tr(day), tm.tm_mday, crate::i18n::tr(month), tm.tm_year + 1900),
        _ => format!("{}, {} {}", day, tm.tm_mday, month),
    };
    let k = size / 176.0;
    let face = crate::text::clock_face(&l.face, l.weight);
    let style = Style::ui(size.max(1.0), l.weight).spaced(-5.0 * k).face(face);
    let date_style = Style::ui(l.date_size, 600.0).face(if face == crate::text::Face::Ui { face } else { crate::text::clock_face(&l.face, 600.0) });
    let time = crate::desktop::clock_str(now, l.h12);
    let lines: Vec<String> = if size <= 0.0 || l.analog { vec![] } else if l.stack { time.split(':').map(|p| format!("{p:0>2}")).collect() } else { vec![time] };
    let step = (size * 0.86).round();
    let clock_h = if size <= 0.0 {
        0.0
    } else if l.analog {
        (size * 1.5).round() + 14.0
    } else {
        line_h(t, &style) - 44.0 * k + step * (lines.len() as f32 - 1.0)
    };
    let date_h = if date.is_empty() { 0.0 } else { line_h(t, &date_style) };
    let extra = extra_lines(l);
    let mut w = if l.analog && size > 0.0 { (size * 1.5).round() } else { 0.0 };
    for s in &lines {
        w = w.max(t.width(s, &style));
    }
    if !date.is_empty() {
        w = w.max(t.width(&date, &date_style));
    }
    for s in &extra {
        w = w.max(t.width(s, &extra_style()));
    }
    let h = date_h + clock_h + if extra.is_empty() { 0.0 } else { 10.0 + EXTRA_H * extra.len() as f32 };
    Clock { k, style, date_style, date, lines, step, date_h, clock_h, extra, w, h }
}
// the clock as it fits over the field (smaller when it would run into it), and its top
fn fit(t: &mut Text, l: &Look, w: f32, h: f32) -> (Clock, f32) {
    let u = who(t, l, w, h);
    let mut m = measure(t, l, l.size);
    let x = line_x(l, m.w, w);
    let half = l.field_w / 2.0;
    let meets = x < u.cx + half + 40.0 && u.cx - half - 40.0 < x + m.w;
    let foot = if meets { u.top - 28.0 } else { (h * 0.91).round() };
    let least = (h * 0.03).round();
    for _ in 0..8 {
        if m.h <= foot - least || m.style.size <= 40.0 || m.clock_h <= 0.0 {
            break;
        }
        let size = m.style.size * ((foot - least - (m.h - m.clock_h)) / m.clock_h).clamp(0.3, 0.97);
        m = measure(t, l, size.max(40.0));
    }
    let y = (h * l.pos / 100.0).round().min((foot - m.h).round()).max(least);
    (m, y)
}
fn line_x(l: &Look, lw: f32, w: f32) -> f32 {
    if l.align == 0.0 { SIDE } else if l.align == 1.0 { (w - SIDE - lw).round() } else { ((w - lw) / 2.0).round() }
}
// the clock's box on a screen w x h (the settings' preview takes it there)
pub fn clock_box(t: &mut Text, l: &Look, w: f32, h: f32) -> (f32, f32, f32, f32) {
    let (m, y) = fit(t, l, w, h);
    (line_x(l, m.w, w), y, m.w, m.h)
}

// ------------------------------------------------------------------ the lines under the clock
pub const EXTRAS: [(&str, &str); 3] = [("weather", "Pogoda"), ("sun", "Wschód i zachód słońca"), ("battery", "Bateria")];
pub fn battery() -> Option<(u32, bool)> {
    std::fs::read_dir("/sys/class/power_supply").ok()?.flatten().find_map(|e| {
        let rd = |f: &str| std::fs::read_to_string(e.path().join(f)).unwrap_or_default().trim().to_string();
        // a mouse or a pad has a battery too, with the scope "Device"
        (rd("type") == "Battery" && rd("scope") != "Device").then(|| rd("capacity").parse().ok().map(|n| (n, rd("status") == "Charging")))?
    })
}
fn extra_lines(l: &Look) -> Vec<String> {
    use crate::i18n::tr;
    let has = |k: &str| l.extra.iter().any(|x| x == k);
    let mut parts: Vec<String> = Vec::new();
    if has("weather") || has("sun") {
        let v: Value = std::fs::read_to_string(format!("{}/.cache/mist/weather.json", std::env::var("HOME").unwrap_or_default())).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let age = crate::data::now() - v["at"].as_i64().unwrap_or(0);
        // hours old weather says nothing
        if let (true, Some(d)) = (has("weather") && age < 6 * 3600, v["temp"].as_f64()) {
            let desc = v["desc"].as_str().unwrap_or("");
            parts.push(format!("{}°{}{}", d.round(), if desc.is_empty() { "" } else { " " }, tr(desc)));
        }
        if let (true, Some(a), Some(b)) = (has("sun") && age < 48 * 3600, v["sunrise"].as_str(), v["sunset"].as_str()) {
            let short = |s: &str| s.trim_start_matches('0').to_string();
            parts.push(format!("{} {}  {} {}", tr("Wschód"), short(a), tr("Zachód"), short(b)));
        }
    }
    if let (true, Some((p, on))) = (has("battery"), battery()) {
        parts.push(format!("{} {p}%{}", tr("Bateria"), if on { " +" } else { "" }));
    }
    let mut v = Vec::new();
    if !parts.is_empty() {
        v.push(parts.join("  ·  "));
    }
    if !l.note.trim().is_empty() {
        v.push(l.note.trim().to_string());
    }
    v
}

// ------------------------------------------------------------------ painting
// date + glass numerals + the lines under them on a picture as wide as the screen, and where its top goes
pub fn clock_pm(t: &mut Text, l: &Look, w: u32, h: u32) -> (Pixmap, i32) {
    let (m, top) = fit(t, l, w as f32, h as f32);
    let (wf, pad, k) = (w as f32, PAD, m.k);
    let mut out = Canvas::new(w, (m.h + 2.0 * pad).ceil() as u32);
    let place = |out: &mut Canvas, l: &Look, p: &Pixmap, y: i32, sigma: f32, col: Rgba, o: f32, dy: i32| {
        if l.depth > 0.0 {
            put_with_shadow(out, p, 0, y, sigma, col, (o * l.depth).min(0.9), dy);
        } else {
            crate::desktop::put(&mut out.pm, p, 0, y);
        }
    };
    let black = Rgba(0.0, 0.0, 0.0, 1.0);
    // black digits are for bright photos: the lines go with them
    let ink = if l.tint.0.max(l.tint.1).max(l.tint.2) < 0.3 { l.tint.alpha(1.0) } else { Rgba(1.0, 1.0, 1.0, 1.0) };
    let (date_y, clock_y) = if l.date_below { (m.clock_h, 0.0) } else { (0.0, m.date_h) };
    // date: shadow black .25, blur .5, 1 px down
    if !m.date.is_empty() {
        let mut c = Canvas::new(w, (m.date_h + 2.0 * pad) as u32);
        let dw = t.width(&m.date, &m.date_style);
        crate::desktop::text(&mut c, t, line_x(l, dw, wf), pad, &m.date, &m.date_style, ink.alpha(0.92), false, None);
        place(&mut out, l, &c.pm, date_y as i32, 6.4, black, 0.25, 1);
    }
    if m.clock_h > 0.0 {
        let mut g = Canvas::new(w, (m.clock_h + 2.0 * pad) as u32);
        // the item's top; the glyphs sit 20 px higher (topPadding -20)
        let ty = pad;
        if l.analog {
            let d = m.clock_h - 14.0;
            let tm = crate::data::local(crate::data::now());
            // the air goes between the dial and the date, whichever is on top
            let dy = if l.date_below { 0.0 } else { 14.0 };
            crate::desktop::dial(&mut g, line_x(l, d, wf) + d / 2.0, ty + dy + d / 2.0, d / 2.0, tm.tm_hour, tm.tm_min, l.tint.alpha(0.95), crate::theme::accent(), l.weight);
            if l.alpha < 1.0 {
                g.pm.data_mut().iter_mut().for_each(|v| *v = (*v as f32 * l.alpha) as u8);
            }
        } else {
            for (i, s) in m.lines.iter().enumerate() {
                let tw = t.width(s, &m.style);
                crate::desktop::text(&mut g, t, line_x(l, tw, wf), ty - 20.0 * k + m.step * i as f32, s, &m.style, Rgba(1.0, 1.0, 1.0, 1.0), false, None);
            }
            // the glyphs' alpha painted with the fill, the glass one a gradient (glasstext.frag)
            let th = m.clock_h.max(1.0);
            let (c_top, c_mid, c_bot) = match l.fill {
                Fill::Glass => ([1.0f32, 1.0, 1.0, 0.97], [1.0f32, 1.0, 1.0, 0.84], [220.0 / 255.0, 232.0 / 255.0, 1.0, 0.74]),
                Fill::Solid => ([1.0, 1.0, 1.0, 0.97], [1.0, 1.0, 1.0, 0.97], [1.0, 1.0, 1.0, 0.97]),
                Fill::Fade => ([1.0, 1.0, 1.0, 1.0], [1.0, 1.0, 1.0, 0.64], [1.0, 1.0, 1.0, 0.24]),
            };
            let gw = g.pm.width() as usize;
            for (y, row) in g.pm.data_mut().chunks_exact_mut(gw * 4).enumerate() {
                let v = ((y as f32 - ty) / th).clamp(0.0, 1.0);
                let c = if v < 0.5 {
                    let k = v / 0.5;
                    [0, 1, 2, 3].map(|i| c_top[i] + (c_mid[i] - c_top[i]) * k)
                } else {
                    let k = (v - 0.5) / 0.5;
                    [0, 1, 2, 3].map(|i| c_mid[i] + (c_bot[i] - c_mid[i]) * k)
                };
                let c = [c[0] * l.tint.0, c[1] * l.tint.1, c[2] * l.tint.2, c[3] * l.alpha];
                for p in row.chunks_exact_mut(4).filter(|p| p[3] > 0) {
                    let a = p[3] as f32 / 255.0 * c[3];
                    p[0] = (c[0] * a * 255.0) as u8;
                    p[1] = (c[1] * a * 255.0) as u8;
                    p[2] = (c[2] * a * 255.0) as u8;
                    p[3] = (a * 255.0) as u8;
                }
            }
        }
        // shadow .16 blur 40, 6 px down
        place(&mut out, l, &g.pm, clock_y as i32, 16.0, Rgba(2.0 / 255.0, 6.0 / 255.0, 16.0 / 255.0, 1.0), 0.16, 6);
    }
    if !m.extra.is_empty() {
        let es = extra_style().verbatim();
        let eh = line_h(t, &es);
        let mut c = Canvas::new(w, (EXTRA_H * m.extra.len() as f32 + 2.0 * pad) as u32);
        for (i, s) in m.extra.iter().enumerate() {
            let lw = t.width(s, &es).min(wf - 2.0 * SIDE);
            crate::desktop::text(&mut c, t, line_x(l, lw, wf), pad + i as f32 * EXTRA_H + (EXTRA_H - eh) / 2.0, s, &es, ink.alpha(0.86), false, Some(wf - 2.0 * SIDE));
        }
        place(&mut out, l, &c.pm, (m.date_h + m.clock_h + 10.0) as i32, 5.0, black, 0.35, 1);
    }
    (out.pm, top as i32 - pad as i32)
}

// the avatar (picture or initials on the grey gradient) and the name under it
pub fn person(c: &mut Canvas, t: &mut Text, l: &Look, u: &Who, face: Option<&Pixmap>, name: &str) {
    if l.avatar {
        let d = l.avatar_size;
        let (r, mid) = (d / 2.0, 30.0 + d / 2.0);
        // shadow .28 blur .6, 2 px down
        let mut a = Canvas::new(d as u32 + 60, d as u32 + 60);
        let rad = if l.square { (d * 0.26).round() } else { r };
        let shape = || {
            if l.square {
                return rrect_path(30.0, 30.0, d, d, rad);
            }
            let mut pb = tiny_skia::PathBuilder::new();
            pb.push_circle(mid, mid, r);
            pb.finish()
        };
        match face {
            Some(f) => {
                let mut m = tiny_skia::Mask::new(a.pm.width(), a.pm.height()).unwrap();
                if let Some(p) = shape() {
                    m.fill_path(&p, FillRule::Winding, true, Transform::identity());
                }
                let k = d / f.width().min(f.height()) as f32;
                let (fw, fh) = (f.width() as f32 * k, f.height() as f32 * k);
                a.pm.draw_pixmap(0, 0, f.as_ref(), &PixmapPaint { quality: FilterQuality::Bicubic, ..Default::default() }, Transform::from_row(k, 0.0, 0.0, k, 30.0 + (d - fw) / 2.0, 30.0 + (d - fh) / 2.0), Some(&m));
            }
            None => {
                if let Some(p) = shape() {
                    crate::desktop::fill_lin(&mut a, &p, (0.0, 30.0), (0.0, 30.0 + d), &[(0.0, Rgba::hex("#a9b1be")), (1.0, Rgba::hex("#6c7482"))]);
                }
                let ini: String = name.split(' ').filter(|s| !s.is_empty()).take(2).filter_map(|s| s.chars().next()).flat_map(|c| c.to_uppercase()).collect();
                let is = Style::ui(28.0 * d / 72.0, 600.0);
                let iw = t.width(&ini, &is);
                let ih = line_h(t, &is);
                crate::desktop::text(&mut a, t, mid - iw / 2.0, mid - ih / 2.0, &ini, &is, Rgba(1.0, 1.0, 1.0, 1.0), false, None);
            }
        }
        // hairline ring: the avatar stays apart from a light wallpaper
        crate::desktop::border(&mut a, 30.0, 30.0, d, d, rad, 1.0, Rgba(1.0, 1.0, 1.0, 0.22));
        put_with_shadow(c, &a.pm, (u.cx - mid) as i32, (u.top - 30.0) as i32, 7.7, Rgba(0.0, 0.0, 0.0, 1.0), 0.28, 2);
    }
    if l.name {
        let ns = Style::ui(17.0, 600.0);
        let nh = line_h(t, &ns);
        let nw = t.width(name, &ns);
        c.text(t, (u.cx - nw / 2.0).round(), u.name_y + nh / 2.0 + 1.0, name, &ns, Rgba(0.0, 0.0, 0.0, 0.18));
        crate::desktop::text(c, t, (u.cx - nw / 2.0).round(), u.name_y, name, &ns, Rgba(1.0, 1.0, 1.0, 1.0), false, None);
    }
}

// what is written in the field: white, dark on the light one
pub fn field_ink(l: &Look, a: f32) -> Rgba {
    if l.field == Field::Light { Rgba(0.06, 0.08, 0.12, a) } else { Rgba(1.0, 1.0, 1.0, a) }
}
// the password field, empty; `frost`: the blurred wallpaper as large as the canvas
pub fn field(c: &mut Canvas, l: &Look, bx: f32, by: f32, frost: Option<&Pixmap>) {
    use crate::desktop::{border, rect};
    let (bw, bh, rr) = (l.field_w, FIELD_H, l.field_r);
    let (black, white) = (Rgba(0.0, 0.0, 0.0, 1.0), Rgba(1.0, 1.0, 1.0, 1.0));
    match l.field {
        // frosted glass: the blurred wallpaper inside the capsule (also while the screen behind is still sharp),
        // a darker tint so white text reads on a light photo, a hairline and a top highlight
        Field::Glass => {
            if let (Some(f), Some(p)) = (frost, rrect_path(bx, by, bw, bh, rr)) {
                let mut paint = Paint::default();
                paint.anti_alias = true;
                paint.shader = Pattern::new(f.as_ref(), SpreadMode::Pad, FilterQuality::Nearest, 1.0, Transform::identity());
                c.pm.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
            }
            rect(c, bx, by, bw, bh, rr, black.alpha(0.10));
            rect(c, bx, by, bw, bh, rr, white.alpha(0.16));
            border(c, bx, by, bw, bh, rr, 1.0, white.alpha(0.30));
            rect(c, bx + rr, by + 1.0, bw - 2.0 * rr, 1.0, 0.0, white.alpha(0.26));
        }
        Field::Solid => {
            rect(c, bx, by, bw, bh, rr, Rgba(0.05, 0.06, 0.09, 0.82));
            border(c, bx, by, bw, bh, rr, 1.0, white.alpha(0.14));
        }
        Field::Light => {
            rect(c, bx, by, bw, bh, rr, white.alpha(0.90));
            border(c, bx, by, bw, bh, rr, 1.0, black.alpha(0.12));
        }
        // a little shade inside: white text on a light photo
        Field::Outline => {
            rect(c, bx, by, bw, bh, rr, black.alpha(0.16));
            border(c, bx, by, bw, bh, rr, 1.5, white.alpha(0.66));
        }
        Field::Line => {
            rect(c, bx, by, bw, bh, 4.0, black.alpha(0.10));
            rect(c, bx, by + bh - 2.0, bw, 2.0, 1.0, white.alpha(0.80));
        }
    }
}
pub fn placeholder(c: &mut Canvas, t: &mut Text, l: &Look, bx: f32, by: f32) {
    let ps = Style::ui(14.0, 450.0);
    let ph = line_h(t, &ps);
    crate::desktop::text(c, t, bx + 16.0, by + (FIELD_H - ph) / 2.0, "Wpisz hasło", &ps, field_ink(l, 0.68), false, None);
}
pub fn hint(c: &mut Canvas, t: &mut Text, u: &Who, msg: &str, o: f32) {
    let hs = Style::ui(13.0, 500.0);
    let hh = line_h(t, &hs);
    let mw = t.width(msg, &hs);
    c.text(t, (u.cx - mw / 2.0).round(), u.hint_y + hh / 2.0 + 1.0, msg, &hs, Rgba(0.0, 0.0, 0.0, 0.18 * o));
    crate::desktop::text(c, t, (u.cx - mw / 2.0).round(), u.hint_y, msg, &hs, Rgba(1.0, 1.0, 1.0, o), false, None);
}
// the power button (bottom right): its radius, its margin from the corner
pub const PB_R: f32 = 20.0;
pub const PB_M: f32 = 28.0;
pub fn power_button(c: &mut Canvas, t: &mut Text, w: f32, h: f32, back: f32, ink: f32) {
    let (x, y) = (w - PB_M - PB_R, h - PB_M - PB_R);
    crate::desktop::circle(c, x, y, PB_R, Rgba(1.0, 1.0, 1.0, back));
    crate::lock::glyph(c, t, x, y, 0xeb0d, 19.0, Rgba(1.0, 1.0, 1.0, ink));
}

// the photo's colours (Kolory tapety), and the plain background
pub fn tone(pm: &mut Pixmap, l: &Look) {
    if let Some(p) = l.plain {
        return pm.fill(tiny_skia::Color::from_rgba(p.0, p.1, p.2, 1.0).unwrap_or(tiny_skia::Color::BLACK));
    }
    if l.sat < 1.0 {
        for p in pm.data_mut().chunks_exact_mut(4) {
            let y = 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32;
            for v in &mut p[..3] {
                *v = (y + (*v as f32 - y) * l.sat).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}
// Przyciemnienie: a soft vignette top and bottom, and the veil over the whole photo
pub fn shade(c: &mut Canvas, l: &Look) {
    let (w, h) = (c.pm.width() as f32, c.pm.height() as f32);
    let (v, dim) = l.dim;
    let k = Rgba(0.0, 0.0, 0.0, 1.0);
    if let Some(p) = rrect_path(0.0, 0.0, w, h, 0.0) {
        crate::desktop::fill_lin(c, &p, (0.0, 0.0), (0.0, h), &[(0.0, k.alpha((0.22 * v + dim).min(1.0))), (0.32, k.alpha(dim)), (0.7, k.alpha(dim)), (1.0, k.alpha((0.30 * v + dim).min(1.0)))]);
    }
}
// everything over the background as it stands with an empty field, for the preview; `awake`: someone is there
pub fn front(c: &mut Canvas, t: &mut Text, l: &Look, face: Option<&Pixmap>, name: &str, awake: bool) {
    let (w, h) = (c.pm.width(), c.pm.height());
    let (pm, y) = clock_pm(t, l, w, h);
    crate::desktop::put(&mut c.pm, &pm, 0, y);
    let u = who(t, l, w as f32, h as f32);
    if awake || !l.who_wake {
        person(c, t, l, &u, face, name);
        let (bx, by) = (u.field.0.round(), u.field.1.round());
        field(c, l, bx, by, None);
        placeholder(c, t, l, bx, by);
        if awake && l.hint {
            hint(c, t, &u, "Naciśnij Enter, aby odblokować", 0.62);
        }
    }
    if l.power {
        power_button(c, t, w as f32, h as f32, if awake { 0.18 } else { 0.10 }, if awake { 1.0 } else { 0.75 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn look(v: Value) -> Look {
        of(&Cfg { v: json!({ "lock": v }) })
    }

    // the words of older files mean what they meant
    #[test]
    fn old_files() {
        let d = look(json!({}));
        assert_eq!((d.size, d.weight, d.pos, d.dim, d.field_w, d.field_r, d.avatar_size, d.blur_r, d.sat, d.alpha), (176.0, 700.0, 7.5, (1.0, 0.0), 244.0, 18.0, 72.0, 9, 1.0, 1.0));
        assert_eq!(look(json!({ "clock": "big", "clockw": "regular", "dim": "normal", "pos": "top", "blur": "wake", "datef": "full" })), d);
        assert_eq!(look(json!({ "dim": "none" })).dim, (0.0, 0.0));
        assert_eq!(look(json!({ "dim": "strong" })).dim, (1.0, 0.28));
        assert_eq!((look(json!({ "pos": "middle" })).pos, look(json!({ "clock": "hide" })).size), (26.0, 0.0));
        // nonsense stays in range
        let n = look(json!({ "clock": 9000, "fieldw": -4, "avs": 1e9, "pos": -3, "blurs": 0, "note": "a\u{7}\nb" }));
        assert_eq!((n.size, n.field_w, n.avatar_size, n.pos, n.blur_r, n.note.as_str()), (320.0, 180.0, 160.0, 0.0, 1, "ab"));
    }

    // whatever is set, on any screen: the clock is on it and never on the password field, the field is on it whole
    #[test]
    fn nothing_overlaps() {
        if !crate::text::has_ui_font() {
            return;
        }
        let mut t = Text::new();
        let mut all: Vec<Value> = PRESETS.iter().map(|p| serde_json::from_str(p.1).expect(p.0)).collect();
        for kind in ["line", "stack", "analog"] {
            for a in ["left", "center", "right"] {
                for b in ["left", "center", "right"] {
                    for (whop, pos) in [("low", 0), ("low", 100), ("middle", 26), ("middle", 100)] {
                        all.push(json!({ "clock": 320, "clockl": kind, "align": a, "walign": b, "whop": whop, "pos": pos, "avs": 160, "note": "Znalazca proszony o kontakt", "datesz": 60 }));
                    }
                }
            }
        }
        for (w, h) in [(1280.0, 720.0), (1920.0, 1080.0), (2560.0, 1440.0), (1080.0, 1920.0)] {
            for v in &all {
                let l = look(v.clone());
                let u = who(&mut t, &l, w, h);
                let c = clock_box(&mut t, &l, w, h);
                assert!(u.top >= 0.0 && u.end <= h && u.field.0 >= 0.0 && u.field.0 + l.field_w <= w, "{w}x{h} {v}: {u:?}");
                assert!(c.0 >= 0.0 && c.0 + c.2 <= w && c.1 >= 0.0 && c.1 + c.3 <= h, "{w}x{h} {v}: {c:?}");
                let beside = c.0 >= u.field.0 + l.field_w || c.0 + c.2 <= u.field.0;
                assert!(beside || c.1 + c.3 <= u.top, "{w}x{h} {v}: {c:?} {u:?}");
            }
        }
    }

    #[test]
    fn presets_apply_and_are_recognised() {
        for i in 0..PRESETS.len() {
            let mut v = json!({ "lock": { "h12": "12", "note": "x", "clock": 77, "bg": "color" } });
            apply_preset(&mut v, i);
            assert!(v["lock"]["h12"] == "12" && v["lock"]["note"] == "x" && v["lock"]["bg"] == "color");
            assert_eq!(preset_now(&Cfg { v }), Some(i), "{}", PRESETS[i].0);
        }
        assert_eq!(preset_now(&Cfg { v: json!({ "lock": { "clock": 77 } }) }), None);
        assert_eq!(preset_now(&Cfg { v: json!({}) }), Some(0));
    }
}
