// The desktop (was Desktop.qml), main monitor, under the windows. One centred composition like a lock screen:
// the date in caps, the big clock, the sun's path, then a bento row: Garmin | weather (wide, live sky) |
// running, all one height. Every card is liquid glass with a lighter inner step; hovering a part of a card
// explains it in the footer, the adjust button flips a card to its settings (~/.config/mist/widgets.json).
// Two surfaces on the Bottom layer: "mist-desktop" (blurred behind: date, clock, Garmin, running) and
// "mist-desktop-card" (no blur: the weather card's text over its sky, wxcard.rs). The sky itself is drawn
// by mist-wall in a Background surface under the card; this writes where ($XDG_RUNTIME_DIR/mist/sky.json).
use crate::anim::{Anim, Ease};
use crate::desklook::{acc, cur, ink, look, with, Body, Edge, Layout, Look};
use crate::gfx::{Canvas, Rgba};
use crate::glass::Glass;
use crate::text::{Style, Text};
use serde_json::{json, Value};
use smithay_client_toolkit::shell::wlr_layer::LayerSurface;
use std::collections::HashMap;
use std::time::Instant;
use tiny_skia::{FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, PixmapPaint, Point, RadialGradient, SpreadMode, Transform};

pub const STAGE_TOP: i32 = 118;
pub const BENTO_H: f32 = 312.0;
pub const WX_W: f32 = 548.0;
pub const COL_W: f32 = 308.0;
pub const BENTO_GAP: f32 = 16.0;
pub const BENTO_W: f32 = COL_W * 2.0 + WX_W + BENTO_GAP * 2.0; // 1196
pub const STAGE_W: u32 = BENTO_W as u32 + 80;
pub const PAD: f32 = 20.0;
pub const HERO_Y: f32 = 26.0;
pub const BAND_Y: f32 = 102.0;
pub const FOOT_Y: f32 = BENTO_H - 2.0 * PAD - 24.0;
pub const CARD_PAD: f32 = 40.0; // the weather card's window: room for its shadow

// card palette: shades of white + one accent (teal) + one warning (amber); red only when really bad
pub const FG: Rgba = Rgba(244.0 / 255.0, 247.0 / 255.0, 251.0 / 255.0, 0.97);
pub const FG2: Rgba = Rgba(222.0 / 255.0, 230.0 / 255.0, 242.0 / 255.0, 0.86);
pub const MUTED: Rgba = Rgba(206.0 / 255.0, 216.0 / 255.0, 232.0 / 255.0, 0.96);
pub const FAINT: Rgba = Rgba(196.0 / 255.0, 208.0 / 255.0, 226.0 / 255.0, 0.92);
pub const ACC: Rgba = Rgba::rgb8(0x8a, 0xd6, 0xd0, 1.0);
pub const WARN: Rgba = Rgba::rgb8(0xec, 0xc4, 0x8e, 1.0);
pub const BAD: Rgba = Rgba::rgb8(0xee, 0x95, 0xa3, 1.0);
pub const HAIR: Rgba = Rgba(200.0 / 255.0, 214.0 / 255.0, 236.0 / 255.0, 0.10);
pub const C_YELLOW: Rgba = Rgba::rgb8(0xec, 0xd4, 0x8e, 1.0);
pub const C_BLUE: Rgba = Rgba::rgb8(0x9d, 0xbd, 0xf0, 1.0);
pub const WHITE: Rgba = Rgba(1.0, 1.0, 1.0, 1.0);
const RAISED: Rgba = Rgba(3.0 / 255.0, 6.0 / 255.0, 12.0 / 255.0, 0.30);

pub fn level(v: Option<f64>) -> Rgba {
    match v {
        None => MUTED,
        Some(v) if v >= 50.0 => acc(),
        Some(v) if v >= 25.0 => WARN,
        _ => BAD,
    }
}
pub fn km1(x: f64) -> String {
    format!("{:.1}", (x * 10.0).round() / 10.0).replace('.', crate::i18n::dec_sep())
}
pub fn runs_word(n: i64) -> &'static str {
    if n == 1 { "bieg" } else if (2..=4).contains(&(n % 10)) && !(10..20).contains(&(n % 100)) { "biegi" } else { "biegów" }
}
pub fn thousands(n: f64) -> String {
    let s = format!("{}", n.round() as i64);
    let (neg, d) = if let Some(x) = s.strip_prefix('-') { (true, x.to_string()) } else { (false, s) };
    let mut out = String::new();
    for (i, ch) in d.chars().enumerate() {
        if i > 0 && (d.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    if neg { format!("-{out}") } else { out }
}
pub fn num(v: &Value) -> Option<f64> {
    v.as_f64()
}
// "–" for a missing number, else the number as JS prints it
pub fn ns(v: &Value) -> String {
    match v.as_f64() {
        Some(x) if x.fract() == 0.0 => format!("{}", x as i64),
        Some(x) => format!("{x}"),
        None => "–".into(),
    }
}

// ------------------------------------------------------------------ text (CTxt / Txt)
pub fn st(size: f32, w: f32) -> Style {
    Style::ui(size, w)
}
// line box (QML Text implicitHeight) and ascent
pub fn line_h(t: &mut Text, s: &Style) -> f32 {
    let sh = t.shape("Hg", s);
    (sh.ascent + sh.descent).ceil()
}
pub fn ascent(t: &mut Text, s: &Style) -> f32 {
    t.shape("Hg", s).ascent
}
// a text whose line box starts at (x, y); `raised` = CTxt's 1 px shadow; `max` = width with elide
pub fn text(c: &mut Canvas, t: &mut Text, x: f32, y: f32, s: &str, sty: &Style, col: Rgba, raised: bool, max: Option<f32>) -> f32 {
    let fitted = max.map(|m| t.fit(s, sty, m));
    let sty = fitted.as_ref().unwrap_or(sty);
    let s = match max {
        Some(m) if t.width(s, sty) > m => crate::bar::elide(t, s, sty, m),
        _ => s.to_string(),
    };
    let sh = t.shape(&s, sty);
    let cy = y + (sh.ascent + sh.descent) / 2.0;
    // dark letters on a light card cast no shadow
    if raised && !cur().dark {
        c.text(t, x, cy + 1.0, &s, sty, RAISED.alpha(col.3.min(1.0)));
    }
    c.text(t, x, cy, &s, sty, col)
}
pub fn width(t: &mut Text, s: &str, sty: &Style) -> f32 {
    t.width(s, sty)
}

// ------------------------------------------------------------------ paint helpers
pub fn skia(c: Rgba) -> tiny_skia::Color {
    tiny_skia::Color::from_rgba(c.0.clamp(0.0, 1.0), c.1.clamp(0.0, 1.0), c.2.clamp(0.0, 1.0), c.3.clamp(0.0, 1.0)).unwrap()
}
pub fn stops(s: &[(f32, Rgba)]) -> Vec<GradientStop> {
    s.iter().map(|(p, c)| GradientStop::new(*p, skia(*c))).collect()
}
pub fn fill_lin(c: &mut Canvas, path: &tiny_skia::Path, p0: (f32, f32), p1: (f32, f32), s: &[(f32, Rgba)]) {
    let Some(sh) = LinearGradient::new(Point::from_xy(p0.0, p0.1), Point::from_xy(p1.0, p1.1), stops(s), SpreadMode::Pad, Transform::identity()) else { return };
    let paint = Paint { shader: sh, anti_alias: true, ..Default::default() };
    c.pm.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
}
pub fn fill_rad(c: &mut Canvas, path: &tiny_skia::Path, cx: f32, cy: f32, r: f32, s: &[(f32, Rgba)]) {
    let Some(sh) = RadialGradient::new(Point::from_xy(cx, cy), Point::from_xy(cx, cy), r, stops(s), SpreadMode::Pad, Transform::identity()) else { return };
    let paint = Paint { shader: sh, anti_alias: true, ..Default::default() };
    c.pm.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
}
pub fn rect(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, r: f32, col: Rgba) {
    c.rrect(x, y, w, h, r, ink(col));
}
pub fn border(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, r: f32, bw: f32, col: Rgba) {
    // a QML Rectangle border: inside the rect
    let (Some(o), Some(i)) = (crate::gfx::rrect_path(x, y, w, h, r), crate::gfx::rrect_path(x + bw, y + bw, w - 2.0 * bw, h - 2.0 * bw, (r - bw).max(0.0))) else { return };
    let mut pb = PathBuilder::new();
    pb.push_path(&o);
    pb.push_path(&i);
    let Some(p) = pb.finish() else { return };
    let mut paint = Paint::default();
    paint.set_color(skia(ink(col)));
    paint.anti_alias = true;
    c.pm.fill_path(&p, &paint, FillRule::EvenOdd, Transform::identity(), None);
}
pub fn circle(c: &mut Canvas, cx: f32, cy: f32, r: f32, col: Rgba) {
    rect(c, cx - r, cy - r, 2.0 * r, 2.0 * r, r, col);
}
pub fn stroke(c: &mut Canvas, p: &tiny_skia::Path, w: f32, col: Rgba, round: bool) {
    let mut paint = Paint::default();
    paint.set_color(skia(ink(col)));
    paint.anti_alias = true;
    let s = tiny_skia::Stroke { width: w, line_cap: if round { tiny_skia::LineCap::Round } else { tiny_skia::LineCap::Butt }, ..Default::default() };
    c.pm.stroke_path(p, &paint, &s, Transform::identity(), None);
}

// MultiEffect drop shadow of a layer: blurred alpha (3 box passes ~ gaussian `sigma`), tinted, offset
#[cfg(test)]
pub fn drop_shadow(src: &Pixmap, sigma: f32, col: Rgba, opacity: f32, dx: i32, dy: i32) -> Pixmap {
    let mut out = Pixmap::new(src.width(), src.height()).unwrap();
    if let Some((sh, x, y)) = shadow_part(src, sigma, col, opacity, dx, dy) {
        out.draw_pixmap(x, y, sh.as_ref(), &PixmapPaint { blend_mode: tiny_skia::BlendMode::Source, ..Default::default() }, Transform::identity(), None);
    }
    out
}
// the box around every pixel with any alpha (x, y, w, h); None: nothing there
pub fn alpha_box(p: &Pixmap) -> Option<(usize, usize, usize, usize)> {
    let w = p.width() as usize;
    let (mut x0, mut x1, mut y0, mut y1) = (usize::MAX, 0, usize::MAX, 0);
    for (y, row) in p.data().chunks_exact(w * 4).enumerate() {
        let Some(a) = row.chunks_exact(4).position(|p| p[3] > 0) else { continue };
        let b = row.chunks_exact(4).rposition(|p| p[3] > 0).unwrap_or(a);
        (x0, x1, y0, y1) = (x0.min(a), x1.max(b + 1), y0.min(y), y + 1);
    }
    (x1 > 0).then(|| (x0, y0, x1 - x0, y1 - y0))
}
// draw_pixmap without the empty part: a line of text lies on a layer as wide as the screen
pub fn put(c: &mut Pixmap, p: &Pixmap, x: i32, y: i32) {
    let Some((bx, by, bw, bh)) = alpha_box(p) else { return };
    let part = tiny_skia::IntRect::from_xywh(bx as i32, by as i32, bw as u32, bh as u32).and_then(|r| p.clone_rect(r));
    if let Some(part) = part {
        c.draw_pixmap(x + bx as i32, y + by as i32, part.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
}
// the shadow and where it goes in the layer: only the part it reaches is blurred (three passes of r each way)
fn shadow_part(src: &Pixmap, sigma: f32, col: Rgba, opacity: f32, dx: i32, dy: i32) -> Option<(Pixmap, i32, i32)> {
    let (fw, fh) = (src.width() as usize, src.height() as usize);
    let r = sigma.round().max(1.0) as usize;
    let (bx, by, bw, bh) = alpha_box(src)?;
    let (x0, y0) = (bx.saturating_sub(3 * r), by.saturating_sub(3 * r));
    let (w, h) = ((bx + bw + 3 * r).min(fw) - x0, (by + bh + 3 * r).min(fh) - y0);
    let data = src.data();
    let mut a: Vec<f32> = Vec::with_capacity(w * h);
    for y in y0..y0 + h {
        a.extend(data[(y * fw + x0) * 4..(y * fw + x0 + w) * 4].chunks_exact(4).map(|p| p[3] as f32));
    }
    let mut tmp = vec![0f32; w];
    let mut b = vec![0f32; w * h];
    for _ in 0..3 {
        for row in a.chunks_exact_mut(w) {
            box_line(row, 1, r, &mut tmp);
        }
        // the columns all at once, a row at a time
        let win = (2 * r + 1) as f32;
        tmp.iter_mut().for_each(|v| *v = 0.0);
        for row in a.chunks_exact(w).take(r + 1) {
            tmp.iter_mut().zip(row).for_each(|(s, v)| *s += v);
        }
        for y in 0..h {
            b[y * w..(y + 1) * w].iter_mut().zip(&tmp).for_each(|(o, s)| *o = s / win);
            if y + r + 1 < h {
                tmp.iter_mut().zip(&a[(y + r + 1) * w..]).for_each(|(s, v)| *s += v);
            }
            if y >= r {
                tmp.iter_mut().zip(&a[(y - r) * w..]).for_each(|(s, v)| *s -= v);
            }
        }
        std::mem::swap(&mut a, &mut b);
    }
    let mut out = Pixmap::new(w as u32, h as u32)?;
    let k = col.3 * opacity / 255.0;
    for (d, a) in out.data_mut().chunks_exact_mut(4).zip(&a) {
        let al = (a * k).clamp(0.0, 1.0);
        if al > 0.0 {
            d[0] = (col.0 * al * 255.0) as u8;
            d[1] = (col.1 * al * 255.0) as u8;
            d[2] = (col.2 * al * 255.0) as u8;
            d[3] = (al * 255.0) as u8;
        }
    }
    Some((out, x0 as i32 + dx, y0 as i32 + dy))
}
fn box_line(v: &mut [f32], _stride: usize, r: usize, tmp: &mut [f32]) {
    let n = v.len();
    if n == 0 {
        return;
    }
    let win = (2 * r + 1) as f32;
    let mut sum = 0.0f32;
    for i in 0..=r.min(n - 1) {
        sum += v[i];
    }
    for i in 0..n {
        tmp[i] = sum / win;
        let add = i + r + 1;
        if add < n {
            sum += v[add];
        }
        if i >= r {
            sum -= v[i - r];
        }
    }
    v.copy_from_slice(&tmp[..n]);
}
// layer + its shadow onto the canvas at (x, y)
pub fn put_with_shadow(c: &mut Canvas, layer: &Pixmap, x: i32, y: i32, sigma: f32, col: Rgba, opacity: f32, dy: i32) {
    // (the layer cuts its shadow off at its own edge)
    let Some((sh, sx, sy)) = shadow_part(layer, sigma, col, opacity, 0, dy) else { return };
    let cut = tiny_skia::IntRect::from_xywh(0, 0, sh.width(), (layer.height() as i32 - sy).clamp(1, sh.height() as i32) as u32).and_then(|r| sh.clone_rect(r)).unwrap_or(sh);
    c.pm.draw_pixmap(x + sx, y + sy, cut.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    put(&mut c.pm, layer, x, y);
}

// ------------------------------------------------------------------ hits
#[derive(Clone, PartialEq, Debug)]
pub enum Hit {
    Edit(&'static str),
    Move(&'static str, i32),
    Done(&'static str),
    Opt(&'static str, &'static str, Value),
    Sheet,                 // swallows the pointer
    // weather card
    Metric(&'static str),
    Hero,                  // the big number: the next thing to lead with
    Day(usize),
    Foot,
    Timeline,
    Sun,
    Moon,
    // the music card's buttons (prev / toggle / next)
    Media(&'static str),
    // the note card: open its file
    Note,
    // the focus card: its buttons (toggle / reset)
    Focus(&'static str),
}
pub type Hits = Vec<(f32, f32, f32, f32, Hit)>;
pub fn hit_at(h: &Hits, x: f32, y: f32) -> Option<Hit> {
    h.iter().rev().find(|r| x >= r.0 && x < r.0 + r.2 && y >= r.1 && y < r.1 + r.3).map(|r| r.4.clone())
}

// ------------------------------------------------------------------ settings (widgets.json)
// every widget that can take a place in the bento row (key, name); weather is the wide one
// the weather sky's landscapes, in the order mist-wall numbers them (sky.json "land")
pub const LANDS: [&str; 5] = ["fields", "lake", "mountains", "city", "sea"];
pub const WIDGETS: [(&str, &str); 15] = [("weather", "Pogoda"), ("garmin", "Garmin"), ("running", "Bieganie"), ("music", "Muzyka"), ("calendar", "Kalendarz"), ("system", "System"), ("clocks", "Zegary"), ("note", "Notatka"), ("time", "Czas"), ("astro", "Słońce i Księżyc"), ("photo", "Zdjęcie"), ("devices", "Urządzenia"), ("net", "Sieć"), ("focus", "Skupienie"), ("year", "Rok")];
pub fn widget_name(k: &str) -> &'static str {
    WIDGETS.iter().find(|w| w.0 == k).map(|w| w.1).unwrap_or("")
}
pub fn widget_icon(k: &str) -> &'static str {
    match k {
        "weather" => "cloudSun",
        "garmin" => "watch",
        "running" => "run",
        "music" => "music",
        "calendar" => "calendar",
        "system" => "cpu",
        "note" => "fileText",
        "time" => "hourglass",
        "astro" => "sunMoon",
        "photo" => "photo",
        "devices" => "battery",
        "net" => "activity",
        "focus" => "target",
        "year" => "grid",
        _ => "clock",
    }
}
pub fn widget_color(k: &str) -> Rgba {
    match k {
        "weather" => Rgba::rgb8(0x32, 0xad, 0xe6, 1.0),
        "garmin" => Rgba::rgb8(0x30, 0xd1, 0x58, 1.0),
        "running" => Rgba::rgb8(0xff, 0x9f, 0x0a, 1.0),
        "music" => Rgba::rgb8(0xff, 0x37, 0x5f, 1.0),
        "calendar" => Rgba::rgb8(0xff, 0x45, 0x3a, 1.0),
        "system" => Rgba::rgb8(0x8e, 0x8e, 0x93, 1.0),
        "note" => Rgba::rgb8(0xe0, 0xb0, 0x3c, 1.0),
        "time" => Rgba::rgb8(0x5e, 0x5c, 0xe6, 1.0),
        "astro" => Rgba::rgb8(0xbf, 0x5a, 0xf2, 1.0),
        "photo" => Rgba::rgb8(0x64, 0xd2, 0xff, 1.0),
        "devices" => Rgba::rgb8(0x34, 0xc7, 0x59, 1.0),
        "net" => Rgba::rgb8(0x0a, 0x84, 0xff, 1.0),
        "focus" => Rgba::rgb8(0xff, 0x6b, 0x5e, 1.0),
        "year" => Rgba::rgb8(0x8e, 0x7c, 0xf0, 1.0),
        _ => Rgba::rgb8(0xff, 0xcc, 0x00, 1.0),
    }
}
pub struct Group {
    pub label: &'static str,
    pub key: &'static str,
    pub multi: bool,
    pub max: usize,
    pub min: usize,
    pub opts: Vec<(Value, &'static str)>,
}
fn g(label: &'static str, key: &'static str, multi: bool, max: usize, min: usize, opts: &[(Value, &'static str)]) -> Group {
    Group { label, key, multi, max, min, opts: opts.to_vec() }
}
pub fn groups(card: &str) -> Vec<Group> {
    let s = |x: &str| Value::String(x.into());
    match card {
        // the desktop as a whole (DeskSettings, tab Układ); the cards in their places are picked there too
        "desk" => vec![
            g("Liczba kart", "cards", false, 0, 0, &[(json!(3), "Trzy"), (json!(2), "Dwie"), (json!(1), "Jedna"), (json!(0), "Bez kart")]),
            g("Zegar", "clock", false, 0, 0, &[(s("big"), "Duży"), (s("small"), "Mały"), (s("hide"), "Ukryty")]),
            g("Data", "date", false, 0, 0, &[(s("show"), "Pełna"), (s("year"), "Z rokiem"), (s("day"), "Sam dzień"), (s("short"), "Krótka"), (s("hide"), "Ukryta")]),
            g("Położenie daty", "datep", false, 0, 0, &[(s("top"), "Nad zegarem"), (s("bottom"), "Pod zegarem")]),
            g("Układ zegara", "clockl", false, 0, 0, &[(s("line"), "W jednej linii"), (s("stack"), "Piętrowy"), (s("analog"), "Wskazówki")]),
            g("Wypełnienie", "clockg", false, 0, 0, &[(s("solid"), "Jednolite"), (s("fade"), "Zanikające")]),
            g("Cień zegara", "clocksh", false, 0, 0, &[(s("off"), "Brak"), (s("normal"), "Standard"), (s("strong"), "Mocny")]),
            g("W poziomie", "align", false, 0, 0, &[(s("left"), "Do lewej"), (s("center"), "Środek"), (s("right"), "Do prawej")]),
            g("W pionie", "valign", false, 0, 0, &[(s("top"), "Góra"), (s("middle"), "Środek"), (s("bottom"), "Dół")]),
            g("Karta", "body", false, 0, 0, &[(s("glass"), "Szkło"), (s("solid"), "Jednolita"), (s("outline"), "Kontur"), (s("bare"), "Bez tła")]),
            g("Krawędź", "edge", false, 0, 0, &[(s("glass"), "Szklana"), (s("thin"), "Cienka"), (s("accent"), "Akcent"), (s("off"), "Brak")]),
            g("Litery", "ink", false, 0, 0, &[(s("auto"), "Same"), (s("light"), "Jasne"), (s("dark"), "Ciemne")]),
            g("Wschód i zachód słońca", "sun", false, 0, 0, &[(s("show"), "Pokaż"), (s("hide"), "Ukryj")]),
            g("Tło kart", "glass", false, 0, 0, &[(s("clear"), "Przejrzyste"), (s("light"), "Jaśniejsze"), (s("normal"), "Standard"), (s("dark"), "Ciemniejsze")]),
            g("Grubość zegara", "clockw", false, 0, 0, &[(s("thin"), "Cienki"), (s("regular"), "Standard"), (s("bold"), "Gruby")]),
            g("Kolor zegara", "clockc", false, 0, 0, &crate::desklook::CLOCKS.iter().map(|c| (s(c.0), c.1)).collect::<Vec<_>>()),
            g("Format godziny", "h12", false, 0, 0, &[(s("24"), "24 h"), (s("12"), "12 h")]),
            g("Przezroczystość zegara", "clocka", false, 0, 0, &[(s("full"), "Pełny"), (s("soft"), "Lżejszy"), (s("ghost"), "Ledwo widoczny")]),
            g("Poświata kart", "glow", false, 0, 0, &[(s("off"), "Wyłączona"), (s("soft"), "Delikatna"), (s("normal"), "Standard"), (s("strong"), "Mocna")]),
        ],
        "weather" => vec![
            g("Główna liczba", "hero", false, 0, 0, &[(s("temp"), "Temperatura"), (s("feels"), "Odczuwalna"), (s("rain"), "Szansa opadu"), (s("wind"), "Wiatr")]),
            g("Wykres", "metric", false, 0, 0, &[(s("temp"), "Temperatura"), (s("rain"), "Opady"), (s("wind"), "Wiatr")]),
            g("Krajobraz", "land", false, 0, 0, &[(s("fields"), "Pola"), (s("lake"), "Jezioro"), (s("mountains"), "Góry"), (s("city"), "Miasto"), (s("sea"), "Morze")]),
            g("Deszcz i śnieg", "fx", false, 0, 0, &[(s("off"), "Wyłączone"), (s("soft"), "Delikatne"), (s("full"), "Pełne")]),
            g("Żywe niebo", "sky", false, 0, 0, &[(s("show"), "Pokaż"), (s("hide"), "Ukryj")]),
            g("Słońce i księżyc", "astro", false, 0, 0, &[(s("show"), "Pokaż"), (s("hide"), "Ukryj")]),
            g("Oś czasu", "hours", false, 0, 0, &[(json!(12), "12 h"), (json!(24), "24 h"), (json!(48), "48 h")]),
            g("Prognoza dni", "days", false, 0, 0, &[(s("show"), "Pokaż"), (s("hide"), "Ukryj")]),
            g("Podpowiedzi w stopce", "insights", true, 0, 1, &[(s("rain"), "Opady"), (s("run"), "Okno na bieg"), (s("wear"), "Ubiór"), (s("wind"), "Porywy"), (s("light"), "Światło dnia"), (s("tomorrow"), "Jutro")]),
        ],
        "garmin" => vec![
            g("Główna liczba", "hero", false, 0, 0, &[(s("ready"), "Gotowość"), (s("bb"), "Body Battery"), (s("sleep"), "Sen"), (s("hrv"), "HRV")]),
            g("Wartości na dole", "vitals", true, 4, 1, &[(s("sleep"), "Sen"), (s("hrv"), "HRV"), (s("rhr"), "Tętno"), (s("stress"), "Stres"), (s("steps"), "Kroki"), (s("bb"), "Battery"), (s("ready"), "Gotowość")]),
            g("Stopka", "foot", false, 0, 0, &[(s("insight"), "Podpowiedź"), (s("hide"), "Tylko po najechaniu")]),
        ],
        "music" => vec![
            g("Styl", "style", false, 0, 0, &[(s("cover"), "Z okładką"), (s("minimal"), "Sam tytuł")]),
            g("Pokaż", "show", true, 0, 0, &[(s("progress"), "Postęp"), (s("controls"), "Przyciski"), (s("source"), "Odtwarzacz")]),
        ],
        "calendar" => vec![
            g("Widok", "view", false, 0, 0, &[(s("month"), "Miesiąc"), (s("agenda"), "Najbliższe")]),
            g("Tydzień od", "week", false, 0, 0, &[(s("mon"), "Poniedziałku"), (s("sun"), "Niedzieli")]),
            g("Następne wydarzenie", "next", false, 0, 0, &[(s("show"), "Pokaż"), (s("hide"), "Ukryj")]),
        ],
        "system" => vec![
            g("Styl", "style", false, 0, 0, &[(s("rings"), "Pierścienie"), (s("bars"), "Paski")]),
            g("Pokaż", "show", true, 4, 1, &[(s("cpu"), "Procesor"), (s("ram"), "Pamięć"), (s("disk"), "Dysk"), (s("net"), "Sieć")]),
        ],
        "clocks" => vec![
            g("Zegar", "style", false, 0, 0, &[(s("analog"), "Wskazówkowy"), (s("digital"), "Cyfrowy")]),
            g("Tarcza", "face", false, 0, 0, &[(s("ticks"), "Kreski"), (s("numbers"), "Cyfry"), (s("minimal"), "Gładka")]),
            g("Kolor", "accent", false, 0, 0, &[(s("accent"), "Akcent"), (s("warm"), "Ciepły"), (s("blue"), "Niebieski"), (s("white"), "Biały")]),
            g("Format godziny", "h12", false, 0, 0, &[(s("24"), "24 h"), (s("12"), "12 h")]),
            g("Miasta", "cities", true, 3, 0, &crate::deskwidgets::CITIES.iter().map(|c| (s(c.0), c.1)).collect::<Vec<_>>()),
        ],
        "note" => vec![
            g("Tekst", "size", false, 0, 0, &[(s("small"), "Mały"), (s("normal"), "Standard"), (s("large"), "Duży")]),
            g("Wygląd", "look", false, 0, 0, &[(s("glass"), "Szkło"), (s("paper"), "Kartka")]),
        ],
        "time" => vec![
            g("Pokaż", "show", true, 4, 1, &[(s("day"), "Dzień"), (s("week"), "Tydzień"), (s("month"), "Miesiąc"), (s("year"), "Rok")]),
            g("Odliczanie", "count", false, 0, 0, &[(s("event"), "Wydarzenie"), (s("weekend"), "Weekend"), (s("newyear"), "Nowy Rok"), (s("hide"), "Ukryj")]),
        ],
        // the lock screen (mist-ui-bin lock reads it when it starts; locklook.rs)
        "lock" => vec![
            g("Zegar", "clock", false, 0, 0, &[(s("big"), "Duży"), (s("small"), "Mały"), (s("hide"), "Ukryty")]),
            g("Układ zegara", "clockl", false, 0, 0, &[(s("line"), "W jednej linii"), (s("stack"), "Piętrowy"), (s("analog"), "Wskazówki")]),
            g("Wypełnienie", "clockg", false, 0, 0, &[(s("glass"), "Szkło"), (s("solid"), "Jednolite"), (s("fade"), "Zanikające")]),
            g("Cień zegara", "clocksh", false, 0, 0, &[(s("off"), "Brak"), (s("normal"), "Standard"), (s("strong"), "Mocny")]),
            g("Kolor zegara", "clockc", false, 0, 0, &crate::desklook::CLOCKS.iter().map(|c| (s(c.0), c.1)).collect::<Vec<_>>()),
            g("Format godziny", "h12", false, 0, 0, &[(s("24"), "24 h"), (s("12"), "12 h")]),
            g("Format daty", "datef", false, 0, 0, &[(s("full"), "Pełna"), (s("year"), "Z rokiem"), (s("day"), "Sam dzień"), (s("short"), "Krótka")]),
            g("Położenie daty", "datep", false, 0, 0, &[(s("top"), "Nad zegarem"), (s("bottom"), "Pod zegarem")]),
            g("W poziomie", "align", false, 0, 0, &[(s("left"), "Do lewej"), (s("center"), "Środek"), (s("right"), "Do prawej")]),
            g("Pole hasła w poziomie", "walign", false, 0, 0, &[(s("left"), "Do lewej"), (s("center"), "Środek"), (s("right"), "Do prawej")]),
            g("Pole hasła w pionie", "whop", false, 0, 0, &[(s("low"), "Dół"), (s("middle"), "Środek")]),
            g("Pole hasła widać", "whow", false, 0, 0, &[(s("always"), "Zawsze"), (s("wake"), "Po wybudzeniu")]),
            g("Styl pola", "field", false, 0, 0, &[(s("glass"), "Szkło"), (s("solid"), "Ciemne"), (s("light"), "Jasne"), (s("outline"), "Kontur"), (s("line"), "Linia")]),
            g("Kształt zdjęcia", "avsh", false, 0, 0, &[(s("round"), "Koło"), (s("square"), "Kwadrat")]),
            g("Rozmycie tapety", "blur", false, 0, 0, &[(s("wake"), "Po wybudzeniu"), (s("always"), "Zawsze"), (s("never"), "Nigdy")]),
            g("Kolory tapety", "sat", false, 0, 0, &[(s("full"), "Żywe"), (s("muted"), "Stonowane"), (s("gray"), "Czarno-białe")]),
            g("Tło", "bg", false, 0, 0, &[(s("wall"), "Jak pulpit"), (s("photo"), "Własne zdjęcie"), (s("color"), "Kolor")]),
        ],
        "photo" => vec![
            g("Zdjęcie", "pick", false, 0, 0, &[(s("daily"), "Codziennie inne"), (s("hourly"), "Co godzinę"), (s("file"), "Własny plik")]),
            g("Kadr", "fit", false, 0, 0, &[(s("fill"), "Wypełnij"), (s("fit"), "Dopasuj")]),
            g("Podpis", "caption", false, 0, 0, &[(s("show"), "Pokaż"), (s("hide"), "Ukryj")]),
        ],
        "devices" => vec![
            g("Pokaż", "show", true, 3, 1, &[(s("laptop"), "Komputer"), (s("phone"), "Telefon"), (s("bt"), "Bluetooth")]),
        ],
        "astro" => vec![
            g("Widok", "view", false, 0, 0, &[(s("both"), "Oba"), (s("sun"), "Słońce"), (s("moon"), "Księżyc")]),
        ],
        "net" => vec![
            g("Wykres", "style", false, 0, 0, &[(s("area"), "Linia"), (s("bars"), "Słupki")]),
            g("Stopka", "foot", false, 0, 0, &[(s("total"), "Pobrane dane"), (s("peak"), "Szczyt"), (s("hide"), "Ukryj")]),
        ],
        "focus" => vec![
            g("Praca", "work", false, 0, 0, &[(json!(15), "15 min"), (json!(25), "25 min"), (json!(45), "45 min"), (json!(60), "60 min")]),
            g("Przerwa", "rest", false, 0, 0, &[(json!(5), "5 min"), (json!(10), "10 min"), (json!(15), "15 min")]),
            g("Powiadomienie", "notify", false, 0, 0, &[(s("show"), "Pokaż"), (s("hide"), "Ukryj")]),
        ],
        "year" => vec![
            g("Układ", "view", false, 0, 0, &[(s("months"), "Miesiące"), (s("grid"), "Siatka")]),
            g("Zaznacz", "marks", true, 0, 0, &[(s("events"), "Wydarzenia"), (s("holidays"), "Święta"), (s("weekends"), "Weekendy")]),
        ],
        _ => vec![
            g("Główna liczba", "hero", false, 0, 0, &[(s("race"), "Do startu"), (s("week"), "Tydzień"), (s("year"), "Rok")]),
            g("Pokaż", "show", true, 0, 0, &[(s("strip"), "Dni do startu"), (s("workout"), "Trening dnia"), (s("p5"), "Prognoza 5 km")]),
            g("Stopka", "foot", false, 0, 0, &[(s("last"), "Ostatni bieg"), (s("week"), "Tydzień"), (s("year"), "Rok"), (s("hide"), "Ukryj")]),
        ],
    }
}
// built once: every setting a file does not have is read from here, dozens of times a frame
fn defaults() -> &'static Value {
    static D: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    D.get_or_init(|| json!({
        // a new install shows only the weather: Garmin and running need their integrations (docs/guides)
        "order": ["weather", "garmin", "running"],
        "desk": { "cards": 1, "clock": "big", "date": "show", "sun": "show", "glass": "normal", "clockw": "regular", "clockc": "white", "glow": "normal", "h12": "24", "clocka": "full",
            "clockf": "sf", "clockl": "line", "clockg": "solid", "clocksh": "normal", "datep": "top", "datesz": 22,
            "arrange": "auto", "align": "center", "valign": "top",
            "body": "glass", "tone": "theme", "glowc": "auto", "accent": "mist", "radius": 26, "edge": "glass", "shadow": 34, "ink": "auto", "alpha": 100 },
        "lock": { "clock": "big", "clockw": "regular", "clockc": "white", "date": "show", "h12": "24", "datef": "full", "pos": "top", "blur": "wake", "dim": "normal", "avatar": "show",
            "clockf": "sf", "clockl": "line", "clockg": "glass", "clocksh": "normal", "clocka": 100, "datep": "top", "datesz": 24, "align": "center", "extra": [], "note": "",
            "whop": "low", "walign": "center", "whow": "always", "avs": 72, "avsh": "round", "name": "show", "hint": "show", "power": "show",
            "field": "glass", "fieldw": 244, "fieldr": 18, "blurs": 40, "vig": "show", "sat": "full", "bg": "wall", "bgi": "", "bgc": "#10141c" },
        "photo": { "pick": "daily", "fit": "fill", "caption": "hide" },
        "devices": { "show": ["laptop", "phone", "bt"] },
        "music": { "style": "cover", "show": ["progress", "controls", "source"] },
        "calendar": { "view": "month", "week": "mon", "next": "show" },
        "system": { "style": "rings", "show": ["cpu", "ram", "disk", "net"] },
        "clocks": { "style": "analog", "face": "ticks", "accent": "accent", "h12": "24", "cities": ["london", "newyork", "tokyo"] },
        "note": { "size": "normal", "look": "glass" },
        "time": { "show": ["day", "week", "month", "year"], "count": "event" },
        "astro": { "view": "both" },
        "net": { "style": "area", "foot": "total" },
        "focus": { "work": 25, "rest": 5, "notify": "show" },
        "year": { "view": "months", "marks": ["events", "holidays", "weekends"] },
        "garmin": { "hero": "ready", "vitals": ["sleep", "hrv", "rhr", "stress"], "foot": "insight" },
        "weather": { "hero": "temp", "metric": "temp", "land": "fields", "fx": "soft", "sky": "show", "astro": "show", "hours": 24, "days": "show", "insights": ["rain", "run", "wear", "wind", "light", "tomorrow"] },
        "running": { "hero": "race", "show": ["strip", "workout", "p5"], "foot": "last" }
    }))
}

pub fn default_of(card: &str, key: &str) -> Value {
    defaults()[card][key].clone()
}

#[derive(Clone)]
pub struct Cfg {
    pub v: Value,
}
impl Cfg {
    pub fn path() -> String {
        format!("{}/widgets.json", Self::dir())
    }
    #[cfg(not(test))]
    pub fn dir() -> String {
        format!("{}/.config/mist", std::env::var("HOME").unwrap_or_default())
    }
    // a test never touches the desktop of whoever runs it
    #[cfg(test)]
    pub fn dir() -> String {
        let d = format!("{}/mist-test-{}-{:?}", std::env::temp_dir().display(), std::process::id(), std::thread::current().id()).replace(['(', ')'], "");
        let _ = std::fs::create_dir_all(&d);
        d
    }
    pub fn load() -> Cfg {
        Cfg { v: std::fs::read_to_string(Self::path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(json!({})) }
    }
    pub fn opt(&self, card: &str, key: &str) -> Value {
        let o = &self.v[card][key];
        if o.is_null() { defaults()[card][key].clone() } else { o.clone() }
    }
    // a look setting for a card: its own, else the one of all cards (desklook::look)
    pub fn look_opt(&self, card: &str, key: &str) -> Value {
        let o = &self.v[card]["skin"][key];
        if o.is_null() { self.opt("desk", key) } else { o.clone() }
    }
    // the clock and the cards stand where they were put (else: by themselves)
    pub fn free(&self) -> bool {
        self.v["desk"]["arrange"] == "free"
    }
    pub fn s(&self, card: &str, key: &str) -> String {
        self.opt(card, key).as_str().unwrap_or("").to_string()
    }
    pub fn list(&self, card: &str, key: &str) -> Vec<String> {
        self.opt(card, key).as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
    }
    pub fn order(&self) -> Vec<String> {
        let saved: Vec<String> = self.v["order"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
        // the saved order (known widgets, once each), then the ones it does not name (older files had 3)
        let mut o: Vec<String> = Vec::new();
        let base = if saved.is_empty() { vec!["garmin".to_string(), "weather".into(), "running".into()] } else { saved };
        for k in base.into_iter().chain(WIDGETS.iter().map(|w| w.0.to_string())) {
            if WIDGETS.iter().any(|w| w.0 == k) && !o.contains(&k) {
                o.push(k);
            }
        }
        // cards without a data source go last (in memory only), so the first `cards()` places are real ones
        o.sort_by_key(|k| !crate::data::available(k));
        o
    }
    pub fn set(&mut self, card: &str, key: &str, v: Value) {
        if !self.v.is_object() {
            self.v = json!({});
        }
        if card == "order" {
            self.v["order"] = v;
        } else {
            if !self.v[card].is_object() {
                self.v[card] = json!({});
            }
            self.v[card][key] = v;
        }
        self.save();
    }
    // written aside, then renamed over: the shell never reads half a file (it would show the defaults for a moment)
    pub fn save(&self) {
        let p = Self::path();
        // a widgets.json that is a link (a dotfiles repo) stays one
        let p = std::fs::canonicalize(&p).map(|x| x.to_string_lossy().into_owned()).unwrap_or(p);
        let tmp = format!("{p}.{}.tmp", std::process::id());
        let s = serde_json::to_string_pretty(&self.v).unwrap_or_default();
        if std::fs::write(&tmp, &s).is_err() || std::fs::rename(&tmp, &p).is_err() {
            let _ = std::fs::remove_file(&tmp);
            let _ = std::fs::write(&p, s);
        }
    }
    // how many places the bento row shows (the first n of the order)
    // (only cards with a data source: Garmin and running are optional, crate::data::available)
    pub fn cards(&self) -> usize {
        let have = WIDGETS.iter().filter(|k| crate::data::available(k.0)).count().min(crate::desklook::MAX_CARDS);
        (self.opt("desk", "cards").as_u64().unwrap_or(3) as usize).min(have)
    }
    pub fn shown(&self) -> Vec<String> {
        self.order().into_iter().take(self.cards()).collect()
    }
    // the widget `k` into place i: it swaps with what was there (the order stays a permutation)
    pub fn put_slot(&mut self, i: usize, k: &str) {
        let mut o = self.order();
        let Some(j) = o.iter().position(|x| x == k) else { return };
        if i < o.len() && i != j {
            o.swap(i, j);
            self.set("order", "", json!(o));
        }
    }
    pub fn mv(&mut self, card: &str, d: i32) {
        let mut o = self.order();
        let Some(i) = o.iter().position(|x| x == card) else { return };
        let j = i as i32 + d;
        if j < 0 || j >= o.len() as i32 {
            return;
        }
        o.swap(i, j as usize);
        self.set("order", "", json!(o));
    }
    // a chip of a group clicked
    pub fn click(&mut self, card: &str, gr: &Group, v: &Value) {
        if !gr.multi {
            self.set(card, gr.key, v.clone());
            return;
        }
        let cur = self.opt(card, gr.key);
        let mut a: Vec<Value> = cur.as_array().cloned().unwrap_or_default();
        if a.contains(v) {
            a.retain(|x| x != v);
        } else {
            a.push(v.clone());
            if gr.max > 0 && a.len() > gr.max {
                a.remove(0);
            }
        }
        if !a.is_empty() || gr.min == 0 {
            self.set(card, gr.key, Value::Array(a));
        }
    }
}

// ------------------------------------------------------------------ shared card parts
pub struct Fx {
    pub anims: HashMap<String, Anim>,
}
impl Fx {
    pub fn new() -> Fx {
        Fx { anims: HashMap::new() }
    }
    // a Behavior: the value moving to `to` over `dur` ms (starts at `to` the first time)
    pub fn v(&mut self, key: &str, to: f32, dur: f32, ease: Ease) -> f32 {
        let a = self.anims.entry(key.to_string()).or_insert_with(|| Anim::new(to));
        a.set(to, dur, ease);
        a.value()
    }
    pub fn from(&mut self, key: &str, from: f32, to: f32, dur: f32) {
        let mut a = Anim::new(from);
        a.set(to, dur, Ease::Linear);
        self.anims.insert(key.to_string(), a);
    }
    pub fn running(&self) -> bool {
        self.anims.values().any(|a| a.running())
    }
}

// hover intent: what changes a card's content under the pointer (a day's preview, the timeline's hour, a part
// explained in the footer, the sun's popover, the adjust button) waits until the pointer rested on the card: still
// (within REST_PX) for REST_MS. Passing over a card on the way elsewhere changes nothing; once engaged the pointer
// is followed live until it leaves that card. Button highlights and the cursor shape still follow it at once.
pub const REST_MS: u64 = 160;
const REST_PX: f32 = 6.0;
pub struct Intent {
    zone: String,
    anchor: Option<(f32, f32)>,
    since: Instant,
    pub engaged: bool,
}
impl Intent {
    pub fn new() -> Intent {
        Intent { zone: String::new(), anchor: None, since: Instant::now(), engaged: false }
    }
    // the pointer at p over `zone` (a card; "" = none): true when `engaged` changed
    pub fn feed(&mut self, p: Option<(f32, f32)>, zone: &str) -> bool {
        let was = self.engaged;
        if zone != self.zone || p.is_none() {
            self.zone = zone.to_string();
            self.engaged = false;
            self.anchor = p;
            self.since = Instant::now();
        } else if let (Some(p), Some(a)) = (p, self.anchor) {
            if !self.engaged && ((p.0 - a.0).powi(2) + (p.1 - a.1).powi(2)).sqrt() > REST_PX {
                self.anchor = Some(p);
                self.since = Instant::now();
            }
        }
        was != self.engaged
    }
    // when the pointer will have rested long enough
    pub fn due(&self) -> Option<Instant> {
        if self.engaged || self.zone.is_empty() || self.anchor.is_none() {
            return None;
        }
        Some(self.since + std::time::Duration::from_millis(REST_MS))
    }
    // true when it just engaged
    pub fn settle(&mut self) -> bool {
        if self.due().map(|d| Instant::now() >= d).unwrap_or(false) {
            self.engaged = true;
            return true;
        }
        false
    }
}

// round adjust button (shown while the card is hovered)
pub fn edit_btn(c: &mut Canvas, t: &mut Text, fx: &mut Fx, hits: &mut Hits, key: &str, x: f32, y: f32, shown: bool, hovered: bool, card: &'static str) {
    let o = fx.v(&format!("{key}.eb"), if shown { 1.0 } else { 0.0 }, 160.0, Ease::Linear);
    if o <= 0.0 {
        return;
    }
    rect(c, x, y, 26.0, 26.0, 13.0, WHITE.alpha((if hovered { 0.2 } else { 0.11 }) * o));
    border(c, x, y, 26.0, 26.0, 13.0, 1.0, WHITE.alpha(0.12 * o));
    c.icon(t, x + 13.0, y + 13.0, "adjust", 14.0, FG.alpha(FG.3 * o));
    if shown {
        hits.push((x, y, 26.0, 26.0, Hit::Edit(card)));
    }
}

// one choice chip; returns its width
pub fn chip(c: &mut Canvas, t: &mut Text, x: f32, y: f32, label: &str, on: bool, hovered: bool, o: f32) -> f32 {
    let sty = st(12.0, if on { 650.0 } else { 550.0 });
    let tw = width(t, label, &sty);
    let w = tw.round() + 20.0;
    rect(c, x, y, w, 26.0, 13.0, if on { acc().alpha(0.22 * o) } else { WHITE.alpha((if hovered { 0.1 } else { 0.05 }) * o) });
    border(c, x, y, w, 26.0, 13.0, 1.0, if on { acc().alpha(0.7 * o) } else { WHITE.alpha(0.08 * o) });
    let lh = line_h(t, &sty);
    let col = if on { FG } else { FG2 };
    text(c, t, x + (w - tw) / 2.0, y + (26.0 - lh) / 2.0, label, &sty, col.alpha(col.3 * o), true, None);
    w
}
pub fn chip_w(t: &mut Text, label: &str, on: bool) -> f32 {
    width(t, label, &st(12.0, if on { 650.0 } else { 550.0 })).round() + 20.0
}

pub fn caps_style() -> Style {
    st(11.0, 650.0).spaced(1.3)
}

// the back of a card: its options as chip groups, card order, done (drawn into its own layer, scaled in).
// The header stays; the groups scroll under it (`scroll` = offset, max; the wheel moves it, see sheet_wheel).
// A wide card puts the labels in a column left of the chips, a narrow one above them.
const SHEET_HEAD: f32 = 58.0;
#[allow(clippy::too_many_arguments)]
pub fn edit_sheet(c: &mut Canvas, t: &mut Text, fx: &mut Fx, hits: &mut Hits, cfg: &Cfg, card: &'static str, title: &str, x: f32, y: f32, w: f32, h: f32, open: bool, scroll: &mut (f32, f32), ptr: Option<(f32, f32)>) {
    // its own body is dark whatever the card's look is: light letters
    with(Look { dark: false, ..cur() }, || sheet(c, t, fx, hits, cfg, card, title, x, y, w, h, open, scroll, ptr));
}
#[allow(clippy::too_many_arguments)]
fn sheet(c: &mut Canvas, t: &mut Text, fx: &mut Fx, hits: &mut Hits, cfg: &Cfg, card: &'static str, title: &str, x: f32, y: f32, w: f32, h: f32, open: bool, scroll: &mut (f32, f32), ptr: Option<(f32, f32)>) {
    let o = fx.v(&format!("{card}.sheet.o"), if open { 1.0 } else { 0.0 }, 180.0, Ease::Linear);
    let s = fx.v(&format!("{card}.sheet.s"), if open { 1.0 } else { 0.97 }, 220.0, Ease::OutCubic);
    if o <= 0.0 {
        return;
    }
    let mut l = Canvas::new(w.ceil() as u32, h.ceil() as u32);
    let mut lh: Hits = Vec::new();
    let lp = ptr.map(|p| (p.0 - x, p.1 - y));
    let hov = |r: (f32, f32, f32, f32)| lp.map(|p| p.0 >= r.0 && p.0 < r.0 + r.2 && p.1 >= r.1 && p.1 < r.1 + r.3).unwrap_or(false);
    // opaque: the card's own content must not show through the options
    let r = cur().radius;
    rect(&mut l, 0.0, 0.0, w, h, r, Rgba(13.0 / 255.0, 17.0 / 255.0, 27.0 / 255.0, 1.0));
    border(&mut l, 0.0, 0.0, w, h, r, 1.0, WHITE.alpha(0.1));
    lh.push((0.0, 0.0, w, h, Hit::Sheet));
    // header: title · ‹ › · Gotowe (moves among the shown cards)
    let order = cfg.shown();
    let i = order.iter().position(|k| k == card).unwrap_or(0);
    let done_w = chip_w(t, "Gotowe", true);
    let mut rx = w - 20.0 - done_w;
    chip(&mut l, t, rx, 16.0, "Gotowe", true, hov((rx, 16.0, done_w, 26.0)), 1.0);
    lh.push((rx, 16.0, done_w, 26.0, Hit::Done(card)));
    for (icon, d) in [("chevron", 1), ("chevLeft", -1)] {
        rx -= 6.0 + 26.0;
        let can = if d < 0 { i > 0 } else { i + 1 < order.len() };
        let a = if can { 1.0 } else { 0.3 };
        rect(&mut l, rx, 16.0, 26.0, 26.0, 13.0, WHITE.alpha((if hov((rx, 16.0, 26.0, 26.0)) && can { 0.14 } else { 0.06 }) * a));
        l.icon(t, rx + 13.0, 29.0, icon, 14.0, FG.alpha(FG.3 * a));
        if can {
            lh.push((rx, 16.0, 26.0, 26.0, Hit::Move(card, d)));
        }
    }
    let cs = caps_style();
    let clh = line_h(t, &cs);
    text(&mut l, t, 20.0, 16.0 + (26.0 - clh) / 2.0, &title.to_uppercase(), &cs, FG2, true, Some(rx - 6.0 - 20.0));
    // the groups, into their own layer (body coords: 0 = just under the header)
    let wide = w >= 440.0;
    let (lx, ox) = (20.0, if wide { 176.0 } else { 20.0 });
    let ls = st(12.5, 600.0);
    let lsh = line_h(t, &ls);
    let hint_s = st(11.0, 500.0);
    let grs = groups(card);
    let mut body = Canvas::new(w.ceil() as u32, 1200);
    let mut bh: Vec<(f32, f32, f32, f32, Hit)> = Vec::new();
    let bp = lp.map(|p| (p.0, p.1 - SHEET_HEAD + scroll.0));
    let bhov = |r: (f32, f32, f32, f32)| bp.map(|p| p.1 >= 0.0 && p.0 >= r.0 && p.0 < r.0 + r.2 && p.1 >= r.1 && p.1 < r.1 + r.3).unwrap_or(false);
    let mut gy = 4.0;
    for (gi, gr) in grs.iter().enumerate() {
        if gi > 0 {
            rect(&mut body, lx, gy, w - 2.0 * lx, 1.0, 0.0, HAIR);
            gy += 12.0;
        }
        let cur = cfg.opt(card, gr.key);
        // label (+ "maks. N" under it, quieter), then the chips: beside it (wide) or below it
        let lw = if wide { ox - lx - 12.0 } else { w - 2.0 * lx };
        text(&mut body, t, lx, gy + if wide { (26.0 - lsh) / 2.0 } else { 0.0 }, gr.label, &ls, FG2, true, Some(lw));
        let mut ly = gy + if wide { (26.0 - lsh) / 2.0 } else { 0.0 } + lsh;
        if gr.multi && gr.max > 0 {
            let hint = format!("maks. {}", gr.max);
            if wide {
                text(&mut body, t, lx, ly + 1.0, &hint, &hint_s, FAINT, true, Some(lw));
                ly += line_h(t, &hint_s) + 1.0;
            } else {
                let tw = width(t, gr.label, &ls).min(lw);
                let hh = line_h(t, &hint_s);
                text(&mut body, t, lx + tw + 8.0, gy + (lsh - hh) / 2.0, &hint, &hint_s, FAINT, true, None);
            }
        }
        let mut cy = if wide { gy } else { ly + 8.0 };
        let mut cx = ox;
        for (v, lab) in &gr.opts {
            let on = if gr.multi { cur.as_array().map(|a| a.contains(v)).unwrap_or(false) } else { &cur == v };
            let cw = chip_w(t, lab, on);
            if cx > ox && cx + cw > w - 20.0 {
                cx = ox;
                cy += 26.0 + 6.0;
            }
            chip(&mut body, t, cx, cy, lab, on, bhov((cx, cy, cw, 26.0)), 1.0);
            bh.push((cx, cy, cw, 26.0, Hit::Opt(card, gr.key, v.clone())));
            cx += cw + 6.0;
        }
        gy = (cy + 26.0).max(if wide { ly } else { 0.0 }) + 14.0;
    }
    let content_h = gy + 4.0;
    let view = h - SHEET_HEAD;
    scroll.1 = (content_h - view).max(0.0);
    scroll.0 = scroll.0.clamp(0.0, scroll.1);
    // the body under the header: clipped to the card's rounded shape, edges faded where more is hidden
    if let (Some(p), Some(mut mask)) = (crate::gfx::rrect_path(0.0, 0.0, w, h, r), tiny_skia::Mask::new(l.pm.width(), l.pm.height())) {
        mask.fill_path(&p, FillRule::Winding, true, Transform::identity());
        let mw = l.pm.width() as usize;
        let (top, fade) = (SHEET_HEAD as usize, 16.0);
        for (row, line) in mask.data_mut().chunks_mut(mw).enumerate() {
            let ry = row as f32 - SHEET_HEAD;
            let k = if row < top {
                0.0
            } else {
                let a = if scroll.0 > 0.0 { (ry / fade).min(1.0) } else { 1.0 };
                let b = if scroll.0 < scroll.1 { ((view - ry) / fade).min(1.0) } else { 1.0 };
                a.min(b).max(0.0)
            };
            if k < 1.0 {
                for m in line.iter_mut() {
                    *m = (*m as f32 * k) as u8;
                }
            }
        }
        l.pm.draw_pixmap(0, (SHEET_HEAD - scroll.0).round() as i32, body.pm.as_ref(), &PixmapPaint::default(), Transform::identity(), Some(&mask));
    }
    // the header's hairline once something is under it; a thin scroll bar
    rect(&mut l, 20.0, SHEET_HEAD - 1.0, w - 40.0, 1.0, 0.0, if scroll.0 > 0.0 { WHITE.alpha(0.12) } else { HAIR });
    if scroll.1 > 0.0 {
        let track = view - 20.0;
        let bar = (track * view / content_h).max(24.0);
        let by = SHEET_HEAD + 8.0 + (track - bar) * (scroll.0 / scroll.1);
        rect(&mut l, w - 7.0, by, 3.0, bar, 1.5, WHITE.alpha(0.28));
    }
    for (bx, by, bw, bhh, hit) in bh {
        let ry = SHEET_HEAD + by - scroll.0.round();
        if ry >= SHEET_HEAD - 1.0 && ry + bhh <= h {
            lh.push((bx, ry, bw, bhh, hit));
        }
    }
    // scale about the centre, fade
    let tf = Transform::from_translate(x + w / 2.0, y + h / 2.0).pre_scale(s, s).pre_translate(-w / 2.0, -h / 2.0);
    let paint = PixmapPaint { opacity: o, quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
    c.pm.draw_pixmap(0, 0, l.pm.as_ref(), &paint, tf, None);
    if open {
        for r in lh {
            hits.push((x + r.0, y + r.1, r.2, r.3, r.4));
        }
    }
}

// card text row helpers
pub fn caps(c: &mut Canvas, t: &mut Text, x: f32, y: f32, s: &str, col: Rgba, max: Option<f32>) -> f32 {
    text(c, t, x, y, &s.to_uppercase(), &caps_style(), col, true, max)
}
pub fn hero_style() -> Style {
    st(58.0, 300.0).spaced(-2.5).tnum()
}

// Footer: hairline above, icon + one sentence
pub fn footer(c: &mut Canvas, t: &mut Text, x: f32, y: f32, w: f32, icon: &str, s: &str, col: Rgba) {
    rect(c, x, y - 11.0, w, 1.0, 0.0, HAIR);
    let sty = st(13.0, 600.0);
    let lh = line_h(t, &sty);
    let mut tx = x;
    if !icon.is_empty() {
        c.icon(t, x + 7.0, y + 12.0, icon, 14.0, col);
        tx += Canvas::icon_w(t, icon, 14.0).max(14.0) + 8.0;
    }
    text(c, t, tx, y + (24.0 - lh) / 2.0, s, &sty, FG, true, Some(w - 24.0));
}

// the time as the clocks show it: 24 h, or 12 h (no AM / PM: the sky says which)
pub fn clock_str(ts: i64, h12: bool) -> String {
    let t = crate::data::local(ts);
    format!("{}:{:02}", if h12 { (t.tm_hour + 11) % 12 + 1 } else { t.tm_hour }, t.tm_min)
}
// the clocks' colours (desk and lock: Kolor zegara)
pub fn clock_colour(k: &str) -> Rgba {
    match k {
        "accent" => ACC.alpha(0.92),
        "warm" => Rgba::rgb8(0xf6, 0xd9, 0xb0, 0.92),
        "blue" => Rgba::rgb8(0xb4, 0xd0, 0xff, 0.92),
        "pink" => Rgba::rgb8(0xff, 0xc2, 0xd6, 0.92),
        "white" => WHITE.alpha(0.86),
        _ => crate::desklook::colour(k).map(|c| c.alpha(0.92)).unwrap_or(WHITE.alpha(0.86)),
    }
}
// ------------------------------------------------------------------ the stage
pub struct Desk {
    pub stage: Option<LayerSurface>,
    pub stage_cfg: bool,
    pub card: Option<LayerSurface>,
    pub card_cfg: bool,
    pub out: (i32, i32),
    // where everything stands (desklook::layout), worked out by `relayout`
    pub lay: Layout,
    pub weather: Value,
    pub garmin: Value,
    pub running: Value,
    pub cfg: Cfg,
    pub fx: Fx,
    pub hits: Hits,
    pub ptr: Option<(f32, f32)>,
    pub editing: HashMap<&'static str, bool>,
    pub dirty: bool,
    pub card_dirty: bool,
    top: Option<(String, Pixmap, i32)>,
    pub wx: crate::wxcard::Wx,
    pub canvas: Canvas,
    pub card_canvas: Canvas,
    pub sky_written: String,
    pub cursor_hand: bool,
    pub intent: Intent,
    pub sheet_scroll: HashMap<&'static str, (f32, f32)>,
    // the extra widgets' data (deskwidgets.rs), set by app.rs from what it already has
    pub player: Option<crate::media::Player>,
    pub art: Option<(String, Option<Pixmap>, Rgba)>,
    pub cal: Value,
    pub stats: (i32, f32, f32, f64),
    pub media_req: Option<&'static str>,
    // Urządzenia: the laptop battery, the phone, Bluetooth on and its device (what the bar shows too)
    pub devs: (Option<crate::sys::Bat>, Option<crate::bar::Phone>, bool, Option<Option<f32>>),
    // Zdjęcie: what was picked (key, path, the decoded picture)
    pub photo: Option<(String, String, Option<Pixmap>)>,
    // Sieć: the download history; Skupienie: the timer
    pub net: crate::deskwidgets::NetHist,
    pub focus: crate::deskwidgets::Focus,
}

// the accent of the desktop's look (the clock's hands)
fn acc_of(cfg: &Cfg) -> Rgba {
    look(cfg, "desk").accent
}
// a rectangle of the picture at `k` of its opacity
pub fn fade(pm: &mut Pixmap, x: i32, y: i32, w: i32, h: i32, k: f32) {
    let (pw, ph) = (pm.width() as i32, pm.height() as i32);
    let (x0, x1) = (x.clamp(0, pw) as usize * 4, (x + w).clamp(0, pw) as usize * 4);
    let k = (k.clamp(0.0, 1.0) * 256.0) as u32;
    for line in pm.data_mut().chunks_mut(pw as usize * 4).take((y + h).clamp(0, ph) as usize).skip(y.max(0) as usize) {
        for v in &mut line[x0..x1] {
            *v = (*v as u32 * k >> 8) as u8;
        }
    }
}
// the desktop clock with hands: the hours ticked, the hands as heavy as the digits would be
#[allow(clippy::too_many_arguments)]
pub fn dial(c: &mut Canvas, cx: f32, cy: f32, r: f32, h: i32, m: i32, col: Rgba, accent: Rgba, weight: f32) {
    let k = r / 112.0;
    let heavy = 0.55 + weight / 900.0;
    circle(c, cx, cy, r, WHITE.alpha(0.07));
    border(c, cx - r, cy - r, 2.0 * r, 2.0 * r, r, (1.4 * k).max(1.0), col.alpha(0.42));
    let mut line = |a: f32, r0: f32, r1: f32, w: f32, col: Rgba| {
        let a = a * std::f32::consts::TAU;
        let mut pb = PathBuilder::new();
        pb.move_to(cx + a.sin() * r0, cy - a.cos() * r0);
        pb.line_to(cx + a.sin() * r1, cy - a.cos() * r1);
        if let Some(p) = pb.finish() {
            stroke(c, &p, w, col, true);
        }
    };
    for i in 0..12 {
        let q = i % 3 == 0;
        line(i as f32 / 12.0, r * if q { 0.80 } else { 0.86 }, r * 0.92, k * heavy * if q { 4.0 } else { 2.2 }, col.alpha(if q { 0.95 } else { 0.55 }));
    }
    let mins = m as f32;
    line(((h % 12) as f32 + mins / 60.0) / 12.0, -r * 0.08, r * 0.50, 8.0 * k * heavy, col);
    line(mins / 60.0, -r * 0.08, r * 0.76, 5.0 * k * heavy, col);
    circle(c, cx, cy, 7.0 * k, accent);
}

impl Desk {
    pub fn new() -> Desk {
        Desk {
            stage: None,
            stage_cfg: false,
            card: None,
            card_cfg: false,
            out: (1920, 1080),
            lay: Layout::default(),
            weather: Value::Null,
            garmin: Value::Null,
            running: Value::Null,
            cfg: Cfg::load(),
            fx: Fx::new(),
            hits: Vec::new(),
            ptr: None,
            editing: HashMap::new(),
            dirty: true,
            card_dirty: true,
            top: None,
            wx: crate::wxcard::Wx::new(),
            canvas: Canvas::new(1, 1),
            card_canvas: Canvas::new(1, 1),
            sky_written: String::new(),
            cursor_hand: false,
            intent: Intent::new(),
            sheet_scroll: HashMap::new(),
            player: None,
            art: None,
            cal: Value::Null,
            stats: (0, 0.0, 0.0, 0.0),
            media_req: None,
            devs: (None, None, false, None),
            photo: None,
            net: Default::default(),
            focus: crate::deskwidgets::Focus::load(),
        }
    }
    // the desktop as the settings' preview and the render hooks show it: the cached data, and a stand-in where
    // there is none on disk (the player, the network, the timer)
    pub fn sample(cfg: Cfg) -> Desk {
        let mut d = Desk::new();
        d.cfg = cfg;
        let rd = |n: &str| -> Value { std::fs::read_to_string(format!("{}/.cache/mist/{n}.json", std::env::var("HOME").unwrap_or_default())).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default() };
        d.weather = rd("weather");
        d.garmin = rd("garmin");
        d.running = rd("running");
        d.cal = rd("calendar");
        // the extra widgets: fixed stats and a demo player (cover = the first cached art), so checks are stable
        d.stats = (23, 9.4, 31.2, 2.4 * 1048576.0);
        // Sieć: a fixed two minutes; Skupienie: a session with 18 minutes to go, two done
        for i in 0..crate::deskwidgets::NET_CAP {
            let k = i as f64;
            d.net.push((1.6 + 1.2 * (k * 0.21).sin() + 0.9 * (k * 0.057 + 1.0).sin().max(0.0) * (k * 0.9).cos().abs()) * 1048576.0, 2.0);
        }
        // Urządzenia: a desktop (no battery), the phone charging, headphones on Bluetooth
        d.devs = (None, Some(crate::bar::Phone { pair: false, charging: true, battery: 64 }), true, Some(Some(0.82)));
        d.focus = crate::deskwidgets::Focus { phase: 1, end: crate::data::now() + 18 * 60, left: 0, done: 2, day: 0 };
        let art = std::fs::read_dir(format!("{}/.cache/mist", std::env::var("HOME").unwrap_or_default())).ok().and_then(|mut r| r.find_map(|e| e.ok().map(|e| e.path()).filter(|p| p.file_name().map(|n| n.to_string_lossy().starts_with("art-")).unwrap_or(false)).map(|p| p.to_string_lossy().to_string()))).unwrap_or_default();
        d.player = Some(crate::media::Player { identity: "Spotify".into(), playing: true, title: "Midnight City".into(), artist: "M83".into(), album: "Hurry Up, We're Dreaming".into(), art, length: 243.0, position: 97.0, can_next: true, can_prev: true, can_toggle: true, ..Default::default() });
        d
    }
    pub fn editing(&self, card: &str) -> bool {
        *self.editing.get(card).unwrap_or(&false)
    }
    // the wheel over a card turned to its settings: scroll them (false = nothing moved)
    pub fn sheet_wheel(&mut self, dy: f32) -> bool {
        let zone = self.zone();
        let Some(k) = WIDGETS.iter().map(|w| w.0).find(|k| *k != "weather" && *k == zone && self.editing(k)) else { return false };
        let s = self.sheet_scroll.entry(k).or_default();
        let n = (s.0 + dy).clamp(0.0, s.1);
        let moved = n != s.0;
        s.0 = n;
        moved
    }
    pub fn animating(&self) -> bool {
        self.fx.running() || self.wx.fx.running()
    }

    // the places again (the settings, the monitor or the clock's typeface changed): true when the stage window moved
    pub fn relayout(&mut self, t: &mut Text) -> bool {
        let l = crate::desklook::layout(&self.cfg, t, self.out.0, self.out.1);
        let moved = l.stage != self.lay.stage;
        self.lay = l;
        moved
    }
    // the shown cards in the stage window's coordinates: key, x, y, width
    pub fn slots(&self) -> Vec<(String, f32, f32, f32)> {
        let (sx, sy) = (self.lay.stage.0 as f32, self.lay.stage.1 as f32);
        self.lay.cards.iter().map(|s| (s.k.clone(), s.x - sx, s.y - sy, s.w)).collect()
    }
    // the date, clock and sun line in the stage window
    pub fn clock_box(&self) -> (f32, f32, f32, f32) {
        let c = self.lay.clock;
        (c.0 - self.lay.stage.0 as f32, c.1 - self.lay.stage.1 as f32, c.2, c.3)
    }
    pub fn weather_on(&self) -> bool {
        self.lay.slot("weather").is_some()
    }
    // the weather card stands on mist-wall's live sky (else on glass of its own, in the stage window: that one is
    // blurred behind)
    pub fn sky_on(&self) -> bool {
        self.weather_on() && self.cfg.s("weather", "sky") != "hide"
    }
    // the weather card on the monitor (top-left)
    pub fn card_at(&self) -> (i32, i32) {
        self.lay.slot("weather").map(|s| (s.x as i32, s.y as i32)).unwrap_or((CARD_PAD as i32, CARD_PAD as i32))
    }
    // tell mist-wall where the sky goes (only when it changed)
    pub fn write_sky(&mut self) {
        let (x, y) = self.card_at();
        // + the moment the card previews (an hour of the timeline, a day; 0 = now) and the landscape picked
        let land = LANDS.iter().position(|l| *l == self.cfg.s("weather", "land")).unwrap_or(0);
        let l = look(&self.cfg, "weather");
        let s = json!({ "show": self.sky_on(), "r": (l.radius - 1.0).max(0.0), "x": x + 1, "y": y + 1, "w": WX_W as i32 - 2, "h": BENTO_H as i32 - 2, "t": self.wx.sky_t, "land": land, "fx": match self.cfg.s("weather", "fx").as_str() { "off" => 0.0, "full" => 1.0, _ => 0.55 } }).to_string();
        if s != self.sky_written {
            let dir = format!("{}/mist", std::env::var("XDG_RUNTIME_DIR").unwrap_or("/tmp".into()));
            let tmp = format!("{dir}/.sky.json");
            if std::fs::write(&tmp, &s).is_ok() && std::fs::rename(&tmp, format!("{dir}/sky.json")).is_ok() {
                self.sky_written = s;
            }
        }
    }

    // ---------------------------------------------------------------- paint: the stage window
    // is this card one of the places on the desktop now (Urządzenia repaints on a battery, phone or Bluetooth change)
    pub fn shows(&self, card: &str) -> bool {
        self.stage_cfg && self.lay.slot(card).is_some()
    }
    pub fn paint_stage(&mut self, t: &mut Text) {
        let (w, h) = (self.lay.stage.2.max(1) as u32, self.lay.stage.3.max(1) as u32);
        if self.canvas.pm.width() != w || self.canvas.pm.height() != h {
            self.canvas = Canvas::new(w, h);
        }
        let mut c = std::mem::replace(&mut self.canvas, Canvas::new(1, 1));
        c.clear();
        self.hits.clear();
        // date, clock, sun path (cached per minute: their shadows are blurred)
        if self.lay.clock.2 > 0.0 {
            let (bx, by, _, _) = self.clock_box();
            let (pm, pad) = self.top_pm(t);
            c.pm.draw_pixmap(bx as i32 - pad, by as i32, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
        for (k, x, y, w) in self.slots() {
            if k == "weather" && self.sky_on() {
                continue;
            }
            self.paint_card(&mut c, t, &k, x, y, w);
        }
        self.canvas = c;
    }
    // one card in its look (the weather card: only its glass; what it says is wxcard's window)
    pub fn paint_card(&mut self, c: &mut Canvas, t: &mut Text, k: &str, x: f32, y: f32, w: f32) {
        let l = look(&self.cfg, k);
        with(l, || {
            match k {
                "garmin" => self.garmin_card(c, t, x, y, w),
                "running" => self.running_card(c, t, x, y, w),
                "music" => self.music_card(c, t, x, y, w),
                "calendar" => self.calendar_card(c, t, x, y, w),
                "system" => self.system_card(c, t, x, y, w),
                "clocks" => self.clocks_card(c, t, x, y, w),
                "note" => self.note_card(c, t, x, y, w),
                "time" => self.time_card(c, t, x, y, w),
                "astro" => self.astro_card(c, t, x, y, w),
                "photo" => self.photo_card(c, t, x, y, w),
                "devices" => self.devices_card(c, t, x, y, w),
                "net" => self.net_card(c, t, x, y, w),
                "focus" => self.focus_card(c, t, x, y, w),
                "year" => self.year_card(c, t, x, y, w),
                "weather" => {
                    Self::card_glass(c, x, y, w, BENTO_H, Some((widget_color("weather").alpha(0.18), 0.2, 0.15, 0.7)));
                    Self::card_rim(c, x, y, w, BENTO_H);
                }
                _ => {}
            }
        });
        // see-through as a whole (its shadow stays: it is under the card)
        if l.alpha < 1.0 {
            fade(&mut c.pm, x as i32, y as i32, w as i32, BENTO_H as i32, l.alpha);
        }
    }
    // the date, clock and sun line as painted, and how far left of their box the picture starts
    pub fn top_pm(&mut self, t: &mut Text) -> (&Pixmap, i32) {
        let key = format!("{}|{}|{}|{}|{:?}", crate::data::now() / 60, self.weather["sunrise"].as_str().unwrap_or(""), self.weather["sunset"].as_str().unwrap_or(""), self.cfg.v["desk"], crate::theme::accent());
        if self.top.as_ref().map(|t| t.0 != key).unwrap_or(true) {
            let (pm, pad) = self.paint_top(t);
            self.top = Some((key, pm, pad));
        }
        let top = self.top.as_ref().unwrap();
        (&top.1, top.2)
    }

    // the top of the stage: date, clock (MultiEffect shadows) and the sun's path
    fn paint_top(&mut self, t: &mut Text) -> (Pixmap, i32) {
        let m = crate::desklook::clock_m(&self.cfg, t);
        let half = (m.w / 2.0).ceil();
        let pad = crate::desklook::CLOCK_PAD;
        let w = 2.0 * (half + pad);
        let hh = m.block_h + 16.0 + 20.0 + 60.0;
        let mut out = Canvas::new(w as u32, hh as u32);
        // where a line of this width starts (the block follows the composition: left, middle, right)
        let align = crate::desklook::clock_align(&self.cfg);
        let at = |lw: f32| if align == 0.0 { pad } else if align == 1.0 { (w - pad - lw).round() } else { ((w - lw) / 2.0).round() };
        let now = crate::data::now();
        let tm = crate::data::local(now);
        const DAYS: [&str; 7] = ["Niedziela", "Poniedziałek", "Wtorek", "Środa", "Czwartek", "Piątek", "Sobota"];
        let day = DAYS[tm.tm_wday as usize];
        let date = match self.cfg.s("desk", "date").as_str() {
            "short" => format!("{}, {}.{:02}", crate::data::DAYS_SHORT[tm.tm_wday as usize], tm.tm_mday, tm.tm_mon + 1),
            "day" => day.to_string(),
            // put together in the UI language: the catalogue has the parts
            "year" => format!("{}, {} {} {}", crate::i18n::tr(day), tm.tm_mday, crate::i18n::tr(crate::data::MONTHS_GEN[tm.tm_mon as usize]), tm.tm_year + 1900),
            _ => format!("{}, {} {}", day, tm.tm_mday, crate::data::MONTHS_GEN[tm.tm_mon as usize]),
        };
        // DeskSettings: the clock big / small / hidden, the date and the sun path shown or not. What is hidden
        // leaves its room at the top (the cards stay where they are): the rest moves down by `dy`
        let below = self.cfg.s("desk", "datep") == "bottom";
        let (date_y, clock_y) = if below { (m.dy + m.clock_h + if m.analog { 14.0 } else { 0.0 }, m.dy) } else { (m.dy, m.dy + m.date_h) };
        let ccol = clock_colour(&self.cfg.s("desk", "clockc"));
        let ccol = ccol.alpha((crate::desklook::level_of("clocka", &self.cfg.opt("desk", "clocka")) / 100.0).clamp(0.05, 1.0));
        // the shadow under both: none, as designed, or much deeper (a bright photo)
        let depth = match self.cfg.s("desk", "clocksh").as_str() { "off" => 0.0, "strong" => 2.6, _ => 1.0 };
        let mut lay = |l: &Canvas, y: i32, sigma: f32, col: Rgba, opacity: f32, dy: i32| {
            if depth > 0.0 {
                put_with_shadow(&mut out, &l.pm, 0, y, sigma, col, (opacity * depth).min(0.9), dy);
            } else {
                out.pm.draw_pixmap(0, y, l.pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
        };
        // date: shadow black .25, blur .5 (of 32), 1 px down
        if m.date_h > 0.0 {
            let ds = m.date_style;
            let dh = line_h(t, &ds);
            let mut l = Canvas::new(w as u32, (dh + 40.0) as u32);
            let dw = width(t, &date, &ds);
            // the clock's black is for bright photos: the date goes with it
            let dcol = if self.cfg.s("desk", "clockc") == "#10141c" { ccol } else { WHITE };
            text(&mut l, t, at(dw), 20.0, &date, &ds, dcol.alpha(0.82), false, None);
            lay(&l, (date_y - 20.0) as i32, 6.4, Rgba(0.0, 0.0, 0.0, 1.0), 0.25, 1);
        }
        // clock: shadow rgb(2, 6, 16) .22, blur 1 (of 48), 6 px down
        let shade = Rgba(2.0 / 255.0, 6.0 / 255.0, 16.0 / 255.0, 1.0);
        if m.size > 0.0 && m.analog {
            let d = m.clock_h;
            let mut l = Canvas::new(w as u32, (d + 120.0) as u32);
            dial(&mut l, at(d) + d / 2.0, 60.0 + d / 2.0, d / 2.0, tm.tm_hour, tm.tm_min, ccol, acc_of(&self.cfg), m.style.weight);
            lay(&l, (clock_y - 60.0) as i32, 19.2 * m.size / 150.0, shade, 0.22, 6);
        } else if m.size > 0.0 {
            let cs = m.style;
            let s = clock_str(now, self.cfg.s("desk", "h12") == "12");
            // one over the other: 9:05 is 09 over 05
            let lines: Vec<String> = if m.stack { s.split(':').map(|p| format!("{p:0>2}")).collect() } else { vec![s] };
            let step = (m.size * 0.86).round();
            let lh = line_h(t, &cs);
            let mut l = Canvas::new(w as u32, (lh + step * (lines.len() as f32 - 1.0) + 120.0) as u32);
            for (i, s) in lines.iter().enumerate() {
                let cw = width(t, s, &cs);
                text(&mut l, t, at(cw), 60.0 + step * i as f32, s, &cs, ccol, false, None);
            }
            if self.cfg.s("desk", "clockg") == "fade" {
                // from full at the top of the digits to a third at their foot
                let (a, b) = (60.0 + m.pads.0, 60.0 + m.pads.0 + m.clock_h);
                let row = l.pm.width() as usize * 4;
                for (y, line) in l.pm.data_mut().chunks_mut(row).enumerate() {
                    let k = 1.0 - 0.72 * ((y as f32 - a) / (b - a)).clamp(0.0, 1.0);
                    if k < 1.0 {
                        line.iter_mut().for_each(|v| *v = (*v as f32 * k) as u8);
                    }
                }
            }
            lay(&l, (clock_y - m.pads.0 - 60.0) as i32, 19.2 * m.size / 150.0, shade, 0.22, 6);
        }
        // the sun's path: rise · line with a dot for now · set (at night: set -> next rise)
        let (rise, set) = (self.weather["sunrise"].as_str().unwrap_or(""), self.weather["sunset"].as_str().unwrap_or(""));
        if !rise.is_empty() && m.sun {
            let mins = |s: &str| -> i32 {
                let mut p = s.split(':');
                p.next().and_then(|x| x.parse::<i32>().ok()).unwrap_or(0) * 60 + p.next().and_then(|x| x.parse::<i32>().ok()).unwrap_or(0)
            };
            let (r0, s0) = (mins(rise), mins(set));
            let n0 = tm.tm_hour * 60 + tm.tm_min;
            let day = n0 >= r0 && n0 < s0;
            let p = if day { (n0 - r0) as f32 / (s0 - r0).max(1) as f32 } else { ((n0 - s0 + 1440) % 1440) as f32 / (1440 - (s0 - r0)).max(1) as f32 };
            let ts = st(13.0, 500.0).tnum();
            let t2 = Rgba(235.0 / 255.0, 235.0 / 255.0, 245.0 / 255.0, 0.6);
            let a = (if day { rise } else { set }).trim_start_matches('0').to_string();
            let b = (if day { set } else { rise }).trim_start_matches('0').to_string();
            let (aw, bw) = (width(t, &a, &ts), width(t, &b, &ts));
            let rw = aw + 12.0 + 120.0 + 12.0 + bw;
            let ay = m.block_h + 16.0;
            let x0 = at(rw);
            let lh = line_h(t, &ts);
            text(&mut out, t, x0, ay + (20.0 - lh) / 2.0, &a, &ts, t2, true, None);
            let lx = x0 + aw + 12.0;
            let ly = ay + 10.0;
            rect(&mut out, lx, ly - 0.5, 120.0, 1.0, 0.0, WHITE.alpha(0.22));
            rect(&mut out, lx, ly - 0.5, 120.0 * p, 1.0, 0.0, WHITE.alpha(0.7));
            circle(&mut out, lx + 120.0 * p, ly, 3.0, WHITE);
            text(&mut out, t, lx + 132.0, ay + (20.0 - lh) / 2.0, &b, &ts, t2, true, None);
        }
        (out.pm, pad as i32)
    }

    // CardGlass: glass, inner glow, (content), rim
    pub fn card_glass(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, glow: Option<(Rgba, f32, f32, f32)>) {
        let l = cur();
        let tint = match l.body {
            Body::Glass => l.bg,
            Body::Solid => 0.97,
            Body::Outline | Body::Bare => return,
        };
        Glass { radius: l.radius, tint, tone: l.tone.unwrap_or(crate::theme::tone()), rims: false, shadow: l.shadow > 0.0, shadow_opacity: l.shadow, ..Default::default() }.paint(c, x, y, w, h);
        let k = l.glow;
        if let Some((gc, gx, gy, gs)) = glow.filter(|_| k > 0.0) {
            let gc = l.glowc.map(|g| g.alpha(gc.3)).unwrap_or(gc);
            let gc = gc.alpha((gc.3 * k).min(0.6));
            if let Some(p) = crate::gfx::rrect_path(x + 1.0, y + 1.0, w - 2.0, h - 2.0, (l.radius - 1.0).max(0.0)) {
                let (cx, cy, r) = (x + w * gx, y + h * gy, w.max(h) * gs);
                fill_rad(c, &p, cx, cy, r, &[(0.0, gc), (0.45, gc.alpha(gc.3 * 0.35)), (1.0, gc.alpha(0.0))]);
            }
        }
    }
    pub fn card_rim(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
        let l = cur();
        let path = |i: f32| crate::glass::sq_path(x + i, y + i, w - 2.0 * i, h - 2.0 * i, (l.radius - i).max(0.0));
        match l.edge {
            // an outlined card needs its line to be seen all around
            Edge::Glass if l.body == Body::Outline => {
                if let Some(p) = path(0.75) {
                    stroke(c, &p, 1.5, WHITE.alpha(0.42), false);
                }
            }
            Edge::Glass if l.body == Body::Bare => {}
            Edge::Glass => Glass { radius: l.radius, rim_only: true, corners: true, ..Default::default() }.paint(c, x, y, w, h),
            Edge::Thin => {
                if let Some(p) = path(0.5) {
                    stroke(c, &p, 1.0, WHITE.alpha(0.22), false);
                }
            }
            Edge::Accent => {
                if let Some(p) = path(0.75) {
                    stroke(c, &p, 1.5, acc().alpha(0.85), false);
                }
            }
            Edge::Off => {}
        }
    }

    // the pointer once it rested on a card (hover intent): what changes the content follows this one
    pub(crate) fn inside(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        self.ptr.filter(|_| self.intent.engaged).map(|p| p.0 >= x && p.0 < x + w && p.1 >= y && p.1 < y + h).unwrap_or(false)
    }

    // ---------------- body (Garmin): how ready am I today? One number, the day's energy curve, four vitals
    fn garmin_card(&mut self, c: &mut Canvas, t: &mut Text, x: f32, y: f32, w: f32) {
        let g = self.garmin.clone();
        let editing = self.editing("garmin");
        let hov = self.inside(x, y, w, BENTO_H);
        let (cx, cy, cw) = (x + PAD, y + PAD, w - 2.0 * PAD);
        let bb = num(&g["bb"]);
        let bb_col = level(bb);
        let ready = num(&g["ready"]);
        let series: Vec<f64> = g["bbSeries"].as_array().map(|a| a.iter().filter_map(|v| v.as_f64()).collect()).unwrap_or_default();
        let hrv_delta = match (num(&g["hrv"]), num(&g["hrv7"])) { (Some(a), Some(b)) if a != 0.0 && b != 0.0 => a - b, _ => 0.0 };
        let sleep_sec = num(&g["sleepSec"]).unwrap_or(0.0);
        let sleep_h = sleep_sec / 3600.0;
        let sleep_txt = if sleep_sec > 0.0 { format!("{}:{:02}", (sleep_sec / 3600.0).floor() as i64, ((sleep_sec % 3600.0) / 60.0).floor() as i64) } else { "–".into() };
        let stress = num(&g["stress"]);
        let stress_word = match stress { None => "", Some(s) if s <= 25.0 => "spokój", Some(s) if s <= 50.0 => "niski", Some(s) if s <= 75.0 => "średni", _ => "wysoki" };
        let sleep_score = num(&g["sleepScore"]);
        let hero_key = self.cfg.s("garmin", "hero");
        let hero: (String, String, String, String, Rgba) = match hero_key.as_str() {
            "bb" => ("Body Battery".into(), ns(&g["bb"]), (if bb.unwrap_or(0.0) >= 50.0 { "naładowana" } else if bb.unwrap_or(0.0) >= 25.0 { "średnio" } else { "nisko" }).into(), "na 100".into(), bb_col),
            "sleep" => ("Sen".into(), sleep_txt.clone(), (if sleep_score.unwrap_or(0.0) >= 80.0 { "dobry" } else if sleep_score.unwrap_or(0.0) >= 60.0 { "przeciętny" } else { "słaby" }).into(), sleep_score.map(|s| format!("ocena {s}")).unwrap_or_default(), level(sleep_score)),
            "hrv" => ("HRV".into(), ns(&g["hrv"]), "ms".into(), format!("średnia 7 dni {}", ns(&g["hrv7"])), if hrv_delta >= -4.0 { acc() } else { WARN }),
            _ => ("Gotowość".into(), ns(&g["ready"]), g["level"].as_str().unwrap_or("").into(), "na 100".into(), level(ready)),
        };
        let steps = num(&g["steps"]);
        // today's plan is a hard one? (None: no plan) The footer's advice follows the plan, so the two cards agree
        let hard = g["workoutKind"].as_str().map(|k| matches!(k, "tempo" | "intervals" | "race"));
        let vital = |k: &str| -> Option<(&'static str, String, &'static str, &'static str, bool)> {
            Some(match k {
                "sleep" => ("sen", sleep_txt.clone(), "", "sen", sleep_sec > 0.0 && sleep_h < 6.5),
                "hrv" => ("hrv", ns(&g["hrv"]), "ms", "HRV", hrv_delta <= -5.0),
                "rhr" => ("hr", ns(&g["rhr"]), "bpm", "tętno", false),
                "stress" => ("st", ns(&g["stress"]), "", "stres", stress.unwrap_or(0.0) > 50.0),
                "steps" => ("steps", steps.map(|s| if s >= 10000.0 { format!("{:.1}k", s / 1000.0).replace('.', crate::i18n::dec_sep()) } else { thousands(s) }).unwrap_or("–".into()), "", "kroki", false),
                "bb" => ("bb", ns(&g["bb"]), "", "battery", bb.map(|b| b < 25.0).unwrap_or(false)),
                "ready" => ("ready", ns(&g["ready"]), "", "gotowość", ready.map(|r| r < 40.0).unwrap_or(false)),
                _ => return None,
            })
        };
        let vitals: Vec<_> = self.cfg.list("garmin", "vitals").iter().filter_map(|k| vital(k)).collect();
        // the part under the pointer -> the footer explains it
        let mut hot = String::new();
        if !editing {
            if self.inside(cx, cy + BAND_Y - 14.0, cw, 70.0) {
                hot = "bb".into();
            }
            let vw = cw / vitals.len().max(1) as f32;
            for (i, v) in vitals.iter().enumerate() {
                if self.inside(cx + i as f32 * vw, cy + BAND_Y + 72.0, vw, 44.0) {
                    hot = v.0.into();
                }
            }
        }
        let insight: (&str, Rgba, String) = match hot.as_str() {
            "bb" => ("bolt", bb_col, if series.len() > 1 { format!("Body Battery {} · 24 h: maks {}, min {}", ns(&g["bb"]), series.iter().cloned().fold(f64::MIN, f64::max), series.iter().cloned().fold(f64::MAX, f64::min)) } else { format!("Body Battery {}", ns(&g["bb"])) }),
            "sen" => ("zzz", level(sleep_score), format!("Sen {}{}", sleep_txt.replace(':', " h "), sleep_score.map(|s| format!(" · ocena {s}")).unwrap_or_default())),
            "hrv" => ("activity", if hrv_delta >= 0.0 { acc() } else { WARN }, format!("HRV {} ms · średnia 7 dni {}", ns(&g["hrv"]), ns(&g["hrv7"]))),
            "hr" => ("heart", acc(), format!("Tętno spoczynkowe {} bpm", ns(&g["rhr"]))),
            "steps" => ("walk", acc(), format!("Kroki dziś: {}", thousands(steps.unwrap_or(0.0)))),
            "ready" => ("gauge", hero.4, format!("Gotowość {} · {}", ns(&g["ready"]), g["level"].as_str().unwrap_or(""))),
            "st" => ("leaf", if stress.unwrap_or(0.0) > 50.0 { WARN } else { acc() }, format!("Stres {} · {}", ns(&g["stress"]), stress_word)),
            _ if !g["error"].is_null() => ("alert", WARN, "Brak połączenia z Garmin".into()),
            _ if bb.map(|b| b < 25.0).unwrap_or(false) => ("bolt", BAD, "Mało energii — odpuść intensywność".into()),
            _ if hrv_delta <= -5.0 => ("activity", WARN, format!("HRV {} ms poniżej średniej 7 dni", hrv_delta.abs())),
            _ if sleep_sec > 0.0 && sleep_h < 6.5 => ("zzz", WARN, format!("Krótka noc: {}", sleep_txt.replace(':', " h "))),
            _ if stress.unwrap_or(0.0) > 50.0 && hard != Some(true) => ("leaf", WARN, "Podwyższony stres — zwolnij".into()),
            _ if ready.unwrap_or(0.0) >= 70.0 && hard != Some(false) => ("check", acc(), "Gotowy na mocny trening".into()),
            _ => ("leaf", acc(), "Dzień na spokojne tempo".into()),
        };
        Self::card_glass(c, x, y, w, BENTO_H, Some((hero.4.alpha(0.20), 0.18, 0.22, 0.7)));
        // header: caps title · steps (fades out while hovered: the adjust button sits there)
        caps(c, t, cx, cy, &hero.0, FAINT, None);
        let ro = self.fx.v("garmin.hdr", if hov && !editing { 0.0 } else { 1.0 }, 160.0, Ease::Linear);
        let right = if g["stale"].as_bool().unwrap_or(false) { format!("dane z {}", crate::data::hm(g["at"].as_i64().unwrap_or(0))) } else { steps.filter(|s| *s > 0.0).map(|s| format!("{} kroków", thousands(s))).unwrap_or_default() };
        if ro > 0.0 && !right.is_empty() {
            let rs = st(11.0, 550.0);
            let rw = width(t, &right, &rs);
            text(c, t, cx + cw - rw, cy, &right, &rs, MUTED.alpha(MUTED.3 * ro), true, None);
        }
        let ptr = self.ptr;
        let eb_hov = ptr.map(|p| p.0 >= cx + cw - 26.0 && p.0 < cx + cw && p.1 >= cy - 6.0 && p.1 < cy + 20.0).unwrap_or(false);
        edit_btn(c, t, &mut self.fx, &mut self.hits, "garmin", cx + cw - 26.0, cy - 6.0, hov && !editing, eb_hov, "garmin");
        // hero + qualifier
        let hs = hero_style();
        let hw = text(c, t, cx, cy + HERO_Y, &hero.1, &hs, FG, true, None);
        let base = cy + HERO_Y + ascent(t, &hs);
        let q1 = st(15.0, 650.0);
        text(c, t, cx + hw + 10.0, base - 20.0, &hero.2, &q1, hero.4, true, None);
        if !hero.3.is_empty() {
            { let q1h = line_h(t, &q1); text(c, t, cx + hw + 10.0, base - 20.0 + q1h, &hero.3, &st(11.0, 500.0), MUTED, true, None); }
        }
        // Body Battery, the last 24 h
        {
            let (bx, by) = (cx, cy + BAND_Y - 14.0);
            let ls = st(11.0, 550.0);
            let vs = st(13.0, 650.0).tnum();
            let now_v = series.last().map(|v| format!("{}", *v as i64)).unwrap_or_default();
            let vw = width(t, &now_v, &vs);
            let lw = width(t, "Body Battery", &ls);
            let up = ascent(t, &vs) - ascent(t, &ls);
            text(c, t, bx + cw - vw - 5.0 - lw, by, "Body Battery", &ls, MUTED, true, None);
            text(c, t, bx + cw - vw, by - up, &now_v, &vs, bb_col, true, None);
            let (ox, oy, ch) = (bx, by + 16.0, 42.0);
            let n = series.len();
            if n >= 2 {
                let (pw, ph) = (cw - 9.0, ch - 8.0);
                let px = |i: usize| ox + i as f32 / (n - 1) as f32 * pw + 2.0;
                let py = |v: f64| oy + 4.0 + ph - v as f32 / 100.0 * ph;
                let mut pb = PathBuilder::new();
                pb.move_to(px(0), py(series[0]));
                for i in 1..n {
                    let xm = (px(i - 1) + px(i)) / 2.0;
                    pb.cubic_to(xm, py(series[i - 1]), xm, py(series[i]), px(i), py(series[i]));
                }
                let line = pb.clone().finish();
                pb.line_to(px(n - 1), oy + ch);
                pb.line_to(px(0), oy + ch);
                pb.close();
                if let Some(area) = pb.finish() {
                    fill_lin(c, &area, (0.0, oy), (0.0, oy + ch), &[(0.0, bb_col.alpha(0.22)), (1.0, bb_col.alpha(0.0))]);
                }
                if let Some(l) = line {
                    stroke(c, &l, 2.0, bb_col.alpha(0.95), true);
                }
                // the last value: a lit dot (its number is next to the title)
                let (lx, ly) = (px(n - 1), py(series[n - 1]));
                for (r, a) in [(6.5, 0.12), (5.0, 0.22), (4.0, 0.35)] {
                    circle(c, lx, ly, r, bb_col.alpha(a * 0.8));
                }
                circle(c, lx, ly, 3.2, WHITE);
                // the time axis: how far back the curve goes, and now; clock times when the watch has not synced
                // for a while (the last reading is not "now")
                let now = crate::data::now();
                let (from, to) = (g["bbFrom"].as_i64(), g["bbTo"].as_i64());
                let (a, b) = match (from, to) {
                    (Some(a), Some(b)) if now - b > 2700 => {
                        let day = |ts: i64| { let t = crate::data::local(ts); (t.tm_year, t.tm_yday) };
                        let from = if day(a) == day(now) { crate::data::hm(a) } else { format!("{} {}", crate::i18n::tr("wczoraj"), crate::data::hm(a)) };
                        (from, format!("sync {}", crate::data::hm(b)))
                    }
                    _ => (format!("{} godz. temu", from.map(|a| ((now - a) as f64 / 3600.0).round().clamp(1.0, 24.0)).unwrap_or(24.0)), "teraz".to_string()),
                };
                let ts = st(10.0, 550.0);
                text(c, t, ox, oy + ch + 1.0, &a, &ts, FAINT, true, None);
                let nw = width(t, &b, &ts);
                text(c, t, ox + cw - nw, oy + ch + 1.0, &b, &ts, FAINT, true, None);
            }
        }
        // four vitals in one quiet strip; the one that is off has its value in amber
        {
            let vw = cw / vitals.len().max(1) as f32;
            let vy = cy + BAND_Y + 72.0;
            for (i, v) in vitals.iter().enumerate() {
                let vx = cx + i as f32 * vw;
                let vs = st(18.0, 550.0).tnum();
                let w1 = text(c, t, vx, vy, &v.1, &vs, if hot == v.0 { acc() } else if v.4 { WARN } else { FG }, true, None);
                if !v.2.is_empty() {
                    let us = st(11.0, 500.0);
                    let b = vy + ascent(t, &vs) - ascent(t, &us);
                    text(c, t, vx + w1 + 2.0, b, v.2, &us, MUTED, true, None);
                }
                let ls = st(11.0, 550.0);
                text(c, t, vx, vy + 25.0, v.3, &ls, MUTED, true, None);
            }
        }
        if self.cfg.s("garmin", "foot") == "insight" || !hot.is_empty() {
            footer(c, t, cx, cy + FOOT_Y, cw, insight.0, &insight.2, insight.1);
        }
        Self::card_rim(c, x, y, w, BENTO_H);
        edit_sheet(c, t, &mut self.fx, &mut self.hits, &self.cfg, "garmin", "Garmin", x, y, w, BENTO_H, editing, self.sheet_scroll.entry("garmin").or_default(), ptr);
    }

    // ---------------- training: the race countdown, the days left, today's session, the last run
    fn running_card(&mut self, c: &mut Canvas, t: &mut Text, x: f32, y: f32, w: f32) {
        let r = self.running.clone();
        let g = self.garmin.clone();
        let editing = self.editing("running");
        let hov = self.inside(x, y, w, BENTO_H);
        let (cx, cy, cw) = (x + PAD, y + PAD, w - 2.0 * PAD);
        let race_days = r["raceDays"].as_i64();
        let race = race_days.is_some();
        let week: Vec<f64> = r["week"].as_array().map(|a| a.iter().map(|v| v.as_f64().unwrap_or(0.0)).collect()).unwrap_or(vec![0.0; 7]);
        let now = crate::data::now();
        let tm = crate::data::local(now);
        let year = tm.tm_year + 1900;
        let show = self.cfg.list("running", "show");
        let hk = self.cfg.s("running", "hero");
        let hero_key = if race || hk != "race" { hk } else { "week".into() };
        let foot = self.cfg.s("running", "foot");
        let year_n = r["yearN"].as_i64().unwrap_or(0);
        let hero: (String, String, String, String) = match hero_key.as_str() {
            "year" => (format!("Rok {year}"), km1(r["yearKm"].as_f64().unwrap_or(0.0)), "km".into(), format!("{year_n} {}", runs_word(year_n))),
            "week" => (format!("Tydzień {}", r["isoWeek"].as_i64().map(|w| w.to_string()).unwrap_or_default()), km1(r["weekKm"].as_f64().unwrap_or(0.0)), "km".into(), format!("poprzedni {} km", km1(r["prevKm"].as_f64().unwrap_or(0.0)))),
            _ => ("Start · 5 km".into(), race_days.map(|d| d.to_string()).unwrap_or_default(), (if race_days == Some(1) { "dzień" } else { "dni" }).into(), "do startu".into()),
        };
        let insight: (&str, Rgba, String) = match foot.as_str() {
            "year" => ("trophy", acc(), format!("Rok {year}: {} km · {year_n} {}", km1(r["yearKm"].as_f64().unwrap_or(0.0)), runs_word(year_n))),
            "week" => ("calendar", acc(), format!("Tydzień {} km · poprzedni {}", km1(r["weekKm"].as_f64().unwrap_or(0.0)), km1(r["prevKm"].as_f64().unwrap_or(0.0)))),
            _ => match r["last"].as_object() {
                None => ("run", MUTED, "Brak biegów w historii".into()),
                Some(l) => ("run", MUTED, format!("Ostatni bieg {} km · {}", km1(l.get("km").and_then(|v| v.as_f64()).unwrap_or(0.0)), l.get("ago").and_then(|v| v.as_str()).unwrap_or(""))),
            },
        };
        // the previous week was that one last run: the footer has it already
        let mut hero = hero;
        let last_km = r["last"]["km"].as_f64().unwrap_or(-1.0);
        if hero_key == "week" && !matches!(foot.as_str(), "year" | "week" | "hide") && km1(last_km) == km1(r["prevKm"].as_f64().unwrap_or(0.0)) {
            hero.3.clear();
        }
        let workout = g["workout"].as_str().filter(|s| !s.is_empty() && show.iter().any(|x| x == "workout"));
        let p5 = r["p5"].as_str().filter(|s| !s.is_empty() && show.iter().any(|x| x == "p5"));
        // nothing run this week yet: today's session leads, the empty week goes below
        let plan_first = hero_key == "week" && r["weekKm"].as_f64().unwrap_or(0.0) < 0.05 && workout.is_some();
        Self::card_glass(c, x, y, w, BENTO_H, Some((Rgba(157.0 / 255.0, 189.0 / 255.0, 240.0 / 255.0, 0.16), 0.15, 0.2, 0.75)));
        if plan_first { caps(c, t, cx, cy, "Dziś", acc(), None) } else { caps(c, t, cx, cy, &hero.0, FAINT, None) };
        if r["yearKm"].as_f64().is_some() {
            let ro = self.fx.v("running.hdr", if hov && !editing { 0.0 } else { 1.0 }, 160.0, Ease::Linear);
            let right = if hero_key == "year" || foot == "year" {
                if race && hero_key != "race" { format!("start za {} d", race_days.unwrap_or(0)) } else { format!("tydzień {}", r["isoWeek"].as_i64().map(|w| w.to_string()).unwrap_or_default()) }
            } else {
                format!("rok {} km", km1(r["yearKm"].as_f64().unwrap_or(0.0)))
            };
            if ro > 0.0 {
                let rs = st(11.0, 550.0);
                let rw = width(t, &right, &rs);
                text(c, t, cx + cw - rw, cy, &right, &rs, MUTED.alpha(MUTED.3 * ro), true, None);
            }
        }
        let ptr = self.ptr;
        let eb_hov = ptr.map(|p| p.0 >= cx + cw - 26.0 && p.0 < cx + cw && p.1 >= cy - 6.0 && p.1 < cy + 20.0).unwrap_or(false);
        edit_btn(c, t, &mut self.fx, &mut self.hits, "running", cx + cw - 26.0, cy - 6.0, hov && !editing, eb_hov, "running");
        if let Some(wk) = workout.filter(|_| plan_first) {
            let ts = st(22.0, 600.0);
            text(c, t, cx, cy + HERO_Y, wk, &ts, FG, true, Some(cw));
            let ds = st(12.0, 500.0);
            let top = cy + HERO_Y + line_h(t, &ts) + 4.0;
            let lh = line_h(t, &ds) * 1.1;
            for (i, l) in crate::gfx::wrap(t, g["workoutDetail"].as_str().unwrap_or(""), &ds, cw, 2).iter().enumerate() {
                text(c, t, cx, top + i as f32 * lh, l, &ds, MUTED, true, None);
            }
        } else {
        let hs = hero_style();
        let hw = text(c, t, cx, cy + HERO_Y, &hero.1, &hs, FG, true, None);
        let base = cy + HERO_Y + ascent(t, &hs);
        let q1 = st(15.0, 650.0);
        text(c, t, cx + hw + 10.0, base - 20.0, &hero.2, &q1, acc(), true, None);
        { let q1h = line_h(t, &q1); text(c, t, cx + hw + 10.0, base - 20.0 + q1h, &hero.3, &st(11.0, 500.0), MUTED, true, None); }
        if let Some(p5) = p5 {
            let ps = st(24.0, 400.0).tnum();
            let pw = width(t, p5, &ps);
            // next to the unit, what it is above it: alone in the corner it read as a time of day. The line under
            // the unit keeps its room
            let py = base - 36.0;
            text(c, t, cx + cw - pw, py, p5, &ps, FG, true, None);
            let ls = st(11.0, 500.0);
            // what the time is for; the short form when the line next to the hero needs the room
            let sub_w = width(t, &hero.3, &ls);
            let room = cw - hw - 10.0 - sub_w - 8.0;
            let lab = if width(t, "prognoza 5 km", &ls) <= room { "prognoza 5 km" } else { "5 km" };
            let lw = width(t, lab, &ls);
            let lab_h = line_h(t, &ls);
            text(c, t, cx + cw - lw, py - lab_h + 3.0, lab, &ls, MUTED, true, None);
        }
        }
        // the days that are left (today ringed, race day flagged), else this week
        let strip_on = show.iter().any(|x| x == "strip");
        if strip_on {
            let ti = r["today"].as_i64().unwrap_or(((tm.tm_wday + 6) % 7) as i64);
            let n = if race { (race_days.unwrap_or(0) + 1).min(10) } else { 7 };
            let cwid = cw / n.max(1) as f32;
            let sy = cy + BAND_Y + 12.0;
            for i in 0..n {
                let off = if race { i } else { i - ti };
                let wd = ((tm.tm_wday as i64 + off).rem_euclid(7)) as usize;
                let wi = ti + off;
                let today = off == 0;
                let is_race = race && i == n - 1 && Some(off) == race_days;
                let km = if wi >= 0 && wi < 7 && off <= 0 { week.get(wi as usize).copied().unwrap_or(0.0) } else { 0.0 };
                let ccx = cx + i as f32 * cwid + cwid / 2.0;
                let ls = st(11.0, if today { 700.0 } else { 550.0 });
                // the weekday's initial in the UI language (N P W Ś C P S, S M T W T F S ...)
                let l = crate::i18n::day_initial(wd);
                let lw = width(t, &l, &ls);
                text(c, t, (ccx - lw / 2.0).round(), sy, &l, &ls, if today { acc() } else if is_race { WARN } else { MUTED }, true, None);
                let (rx, ry) = (ccx - 10.0, sy + 18.0);
                let fillc = if km > 0.0 { Some(acc().alpha(0.7)) } else if is_race { Some(WARN.alpha(0.18)) } else { None };
                if let Some(f) = fillc {
                    rect(c, rx, ry, 20.0, 20.0, 10.0, f);
                }
                if today {
                    border(c, rx, ry, 20.0, 20.0, 10.0, 1.5, acc());
                }
                if !today && !is_race && km <= 0.0 {
                    circle(c, ccx, ry + 10.0, 2.0, WHITE.alpha(0.28));
                }
                if is_race {
                    c.icon(t, ccx, ry + 10.0, "flag", 12.0, WARN);
                }
            }
        }
        // today's session (Garmin plan)
        if plan_first {
            // the week so far and the 5 km prediction, side by side
            let wy = if strip_on { cy + BAND_Y + 64.0 } else { cy + BAND_Y + 10.0 };
            let vs = st(20.0, 550.0).tnum();
            let ls = st(11.0, 500.0);
            let unit = |c: &mut Canvas, t: &mut Text, x: f32, s: &str| {
                let y = wy + 16.0 + ascent(t, &vs) - ascent(t, &ls);
                text(c, t, x, y, s, &ls, MUTED, true, None)
            };
            caps(c, t, cx, wy, &hero.0, FAINT, None);
            let vw = text(c, t, cx, wy + 16.0, &hero.1, &vs, FG, true, None);
            let sub = if hero.3.is_empty() { hero.2.clone() } else { format!("{} · {}", hero.2, hero.3) };
            unit(c, t, cx + vw + 4.0, &sub);
            if let Some(p5) = p5 {
                let lw = width(t, "prognoza 5 km", &ls);
                text(c, t, cx + cw - lw, wy, "prognoza 5 km", &ls, MUTED, true, None);
                let pw = width(t, p5, &vs);
                text(c, t, cx + cw - pw, wy + 16.0, p5, &vs, FG, true, None);
            }
        } else if let Some(wk) = workout {
            let wy = if strip_on { cy + BAND_Y + 60.0 } else { cy + BAND_Y + 10.0 };
            caps(c, t, cx, wy, "Dziś", acc(), None);
            text(c, t, cx, wy + 16.0, wk, &st(16.0, 650.0), FG, true, Some(cw));
            let ds = st(11.0, 500.0);
            let lines = crate::gfx::wrap(t, g["workoutDetail"].as_str().unwrap_or(""), &ds, cw, 2);
            let lh = line_h(t, &ds) * 1.1;
            for (i, l) in lines.iter().enumerate() {
                text(c, t, cx, wy + 38.0 + i as f32 * lh, l, &ds, MUTED, true, None);
            }
        }
        if foot != "hide" {
            footer(c, t, cx, cy + FOOT_Y, cw, insight.0, &insight.2, insight.1);
        }
        Self::card_rim(c, x, y, w, BENTO_H);
        edit_sheet(c, t, &mut self.fx, &mut self.hits, &self.cfg, "running", "Bieganie", x, y, w, BENTO_H, editing, self.sheet_scroll.entry("running").or_default(), ptr);
    }

    // what the pointer is over (a change = repaint)
    pub fn sig(&self) -> String {
        let Some(p) = self.ptr else { return String::new() };
        let mut s = format!("{:?}", hit_at(&self.hits, p.0, p.1));
        if !self.intent.engaged {
            return s;
        }
        for (k, cx, by, w) in self.slots() {
            if p.0 >= cx && p.0 < cx + w && p.1 >= by && p.1 < by + BENTO_H {
                s += &k;
                if k == "garmin" && !self.editing("garmin") {
                    let (ix, iw) = (cx + PAD, w - 2.0 * PAD);
                    if p.0 >= ix && p.0 < ix + iw {
                        let yy = p.1 - by - PAD;
                        if (BAND_Y - 14.0..BAND_Y + 56.0).contains(&yy) {
                            s += ":bb";
                        }
                        if (BAND_Y + 72.0..BAND_Y + 116.0).contains(&yy) {
                            let n = self.cfg.list("garmin", "vitals").len().max(1) as f32;
                            s += &format!(":v{}", ((p.0 - ix) / (iw / n)).floor());
                        }
                    }
                }
            }
        }
        s
    }

    // ---------------------------------------------------------------- input (stage)
    // returns true when something changed (repaint)
    pub fn stage_motion(&mut self, p: Option<(f32, f32)>) -> bool {
        self.ptr = p;
        let hand = p.and_then(|p| hit_at(&self.hits, p.0, p.1)).map(|h| !matches!(h, Hit::Sheet)).unwrap_or(false);
        self.cursor_hand = hand;
        let zone = self.zone();
        self.intent.feed(p, &zone);
        true
    }
    // the card under the pointer ("" = none), for the hover intent
    pub fn zone(&self) -> String {
        let Some(p) = self.ptr else { return String::new() };
        // the last one drawn is on top
        self.slots().into_iter().rev().find(|(_, x, y, w)| p.0 >= *x && p.0 < x + w && p.1 >= *y && p.1 < y + BENTO_H).map(|s| s.0).unwrap_or_default()
    }
    pub fn stage_click(&mut self) -> bool {
        let Some(p) = self.ptr else { return false };
        match hit_at(&self.hits, p.0, p.1) {
            Some(Hit::Edit(card)) => {
                self.editing.insert(card, true);
            }
            Some(Hit::Done(card)) => {
                self.editing.insert(card, false);
            }
            Some(Hit::Move(card, d)) => self.cfg.mv(card, d),
            Some(Hit::Media(cmd)) => {
                self.media_req = Some(cmd);
                return false;
            }
            Some(Hit::Focus(cmd)) => {
                if cmd == "reset" {
                    self.focus.reset();
                } else {
                    self.focus.toggle(crate::data::now(), self.cfg.opt("focus", "work").as_i64().unwrap_or(25) * 60);
                }
                self.focus.save();
            }
            Some(Hit::Note) => {
                // the note is a plain file: the system's editor opens it (made on the first click)
                let p = crate::deskwidgets::note_path();
                if !std::path::Path::new(&p).exists() {
                    let _ = std::fs::write(&p, "");
                }
                let _ = std::process::Command::new("setsid").args(["-f", "xdg-open", &p]).status();
                return false;
            }
            Some(Hit::Opt(card, key, v)) => {
                if let Some(gr) = groups(card).into_iter().find(|g| g.key == key) {
                    self.cfg.click(card, &gr, &v);
                }
            }
            _ => return false,
        }
        self.card_dirty = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    // the rest is backdated instead of slept
    fn age(i: &mut Intent, ms: u64) {
        i.since -= Duration::from_millis(ms);
    }

    #[test]
    fn intent_passing_over_never_engages() {
        let mut i = Intent::new();
        i.feed(Some((0.0, 50.0)), "garmin");
        for k in 1..40 {
            age(&mut i, 15); // 15 ms between motion events, 8 px apart: a pass, not a rest
            i.feed(Some((k as f32 * 8.0, 50.0)), "garmin");
            assert!(!i.settle(), "engaged while moving at step {k}");
        }
    }

    #[test]
    fn intent_rest_engages_and_leaving_drops_it() {
        let mut i = Intent::new();
        i.feed(Some((10.0, 10.0)), "wx");
        i.feed(Some((13.0, 12.0)), "wx"); // jitter within REST_PX keeps the rest
        assert!(!i.settle());
        age(&mut i, REST_MS);
        assert!(i.settle() && i.engaged);
        assert!(i.due().is_none());
        // engaged: followed live while on the card
        i.feed(Some((200.0, 80.0)), "wx");
        assert!(i.engaged);
        // another card or away: content back at once
        assert!(i.feed(Some((400.0, 80.0)), "running"));
        assert!(!i.engaged);
        age(&mut i, REST_MS);
        assert!(i.settle());
        assert!(i.feed(None, ""));
        assert!(i.due().is_none());
    }
}
