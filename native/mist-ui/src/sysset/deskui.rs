// Mist Settings, the desktop's pages: Układ (which widgets, where), Karty (how they look), Zegar, Zestawy (saved
// arrangements) and each widget's own page. A live preview stands over the scrolled part of all of them: the real
// desktop (`Desk::sample` with the settings as they are now), every card and the clock painted by the shell's own
// code into a picture and shrunk. The pictures are made again only when what they show changed, and all of it is
// freed when these pages are left. In the preview a card is dragged to another place: among the others when the
// desktop arranges itself, anywhere (with guide lines) when the places are free.
use super::pages::{Act, Block, Btn, Ctl, Page, Row};
use super::paint::{gl, right_text, st, FAINT, FG, FG2, HAIR, MUTED, WHITE};
use super::{Fid, Hit, Settings, Sl};
use crate::appwin::Cx;
use crate::desklook::{self, Body, Layout, Look, CLOCK_KEYS, LOOK_KEYS, MAX_CARDS};
use crate::desktop::{groups, widget_color, widget_icon, widget_name, Cfg, Desk, BENTO_H, CARD_PAD, WIDGETS, WX_W};
use crate::gfx::{rrect_path, stroke_rrect, Canvas, Rgba};
use crate::text::Text;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};
use tiny_skia::{FillRule, FilterQuality, Paint, Pattern, Pixmap, PixmapPaint, SpreadMode, Transform};

pub const TABS: [(Page, &str); 4] = [(Page::Desktop, "Układ"), (Page::DeskStyle, "Karty"), (Page::DeskClock, "Zegar"), (Page::DeskSets, "Zestawy")];
// how often a dragged slider or card reaches the file and the shell
const WRITE_MS: u64 = 150;
const UNDO_MAX: usize = 60;
// room around a card's picture for its shadow (left / top, and below)
const ROOM: f32 = 40.0;
const TABS_H: f32 = 46.0;

pub fn is_desk(p: Page) -> bool {
    matches!(p, Page::Desktop | Page::DeskStyle | Page::DeskClock | Page::DeskSets | Page::Widget(_))
}

// the pages with a preview over their rows
pub fn has_pin(p: Page) -> bool {
    is_desk(p) || p == Page::LockScreen
}

// ------------------------------------------------------------------ numbers and colours
fn range_of(card: &str, key: &str) -> (f32, f32, f32, &'static str) {
    if card == "lock" { super::lockui::range(key) } else { range(key) }
}
// a number setting: least, most, step, unit
pub fn range(key: &str) -> (f32, f32, f32, &'static str) {
    match key {
        "glass" | "shadow" => (0.0, 100.0, 1.0, "%"),
        "glow" => (0.0, 250.0, 5.0, "%"),
        "alpha" | "clocka" => (20.0, 100.0, 1.0, "%"),
        "radius" => (0.0, 48.0, 1.0, " px"),
        "clock" => (40.0, 260.0, 2.0, " px"),
        "clockw" => (100.0, 900.0, 10.0, ""),
        _ => (12.0, 60.0, 1.0, " px"),
    }
}
pub fn to_hsl(c: Rgba) -> [f32; 3] {
    let (hi, lo) = (c.0.max(c.1).max(c.2), c.0.min(c.1).min(c.2));
    let (l, d) = ((hi + lo) / 2.0, hi - lo);
    if d < 1e-4 {
        return [0.0, 0.0, l];
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-4);
    let h = if hi == c.0 { ((c.1 - c.2) / d).rem_euclid(6.0) } else if hi == c.1 { (c.2 - c.0) / d + 2.0 } else { (c.0 - c.1) / d + 4.0 };
    [h / 6.0, s.min(1.0), l]
}
pub fn from_hsl(v: [f32; 3]) -> Rgba {
    let [h, s, l] = v;
    let a = s * l.min(1.0 - l);
    let f = |n: f32| {
        let k = (n + h * 12.0).rem_euclid(12.0);
        l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    Rgba(f(0.0), f(8.0), f(4.0), 1.0)
}
fn hex_of(c: Rgba) -> String {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", b(c.0), b(c.1), b(c.2))
}

// ------------------------------------------------------------------ the preview's pictures
#[derive(Default)]
pub struct View {
    desk: Option<Box<Desk>>,
    // a card's (or the clock's) picture: what it was made from, the picture
    pub pics: HashMap<String, (String, Rc<Pixmap>)>,
    // the wallpaper blurred, for under glass cards
    soft: Option<(String, Rc<Pixmap>)>,
    pub sets: Vec<(String, Cfg)>,
    // the lock screen's preview: the user's name and picture
    pub me: Option<(String, Option<Pixmap>)>,
    // wallpapers the worker is decoding
    loading: std::collections::HashSet<String>,
    // the ready-made styles' pictures are made after the page is up (late), in one go
    pub late: bool,
    pub go: bool,
    // what each of them was made from
    pub wants: HashMap<String, String>,
}
// the previews' wallpaper: its long side
pub const PHOTO: u32 = 960;
// something held in the preview
pub struct Held {
    pub k: String,
    // where in it, and where it is now (the monitor's pixels)
    grab: (f32, f32),
    pos: (f32, f32),
    from: (f32, f32),
    pub moved: bool,
    lines: (Option<f32>, Option<f32>),
}

// a picture k times its size, each pixel the average of what it covers
pub fn shrink(p: &Pixmap, k: f32) -> Pixmap {
    let (sw, sh) = (p.width() as usize, p.height() as usize);
    let (dw, dh) = (((sw as f32 * k).ceil() as usize).max(1), ((sh as f32 * k).ceil() as usize).max(1));
    // for each target pixel its first source pixel and the shares of it and the next ones
    let spans = |n: usize, full: usize| -> Vec<(usize, Vec<f32>)> {
        (0..n)
            .map(|i| {
                let (a, b) = (i as f32 / k, ((i + 1) as f32 / k).min(full as f32));
                let first = (a as usize).min(full - 1);
                let last = ((b.ceil() as usize).max(first + 1)).min(full);
                let w: Vec<f32> = (first..last).map(|j| (b.min((j + 1) as f32) - a.max(j as f32)).max(0.0) * k).collect();
                (first, w)
            })
            .collect()
    };
    let (sx, sy) = (spans(dw, sw), spans(dh, sh));
    let src = p.data();
    let mut mid = vec![0f32; dw * sh * 4];
    let (mut full, mut any) = (vec![false; sh], false);
    for y in 0..sh {
        let row = &src[y * sw * 4..(y + 1) * sw * 4];
        // most of a layer is empty: only the columns with something in them
        let Some(l) = row.chunks_exact(4).position(|p| p[3] > 0) else { continue };
        let r = row.chunks_exact(4).rposition(|p| p[3] > 0).unwrap_or(l);
        let (x0, x1) = (((l as f32 * k) as usize).saturating_sub(1), (((r + 1) as f32 * k).ceil() as usize + 1).min(dw));
        (full[y], any) = (true, true);
        for (x, (f, ws)) in sx.iter().enumerate().take(x1).skip(x0) {
            let o = (y * dw + x) * 4;
            for (j, w) in ws.iter().enumerate() {
                let s = &row[(f + j) * 4..(f + j) * 4 + 4];
                for c in 0..4 {
                    mid[o + c] += s[c] as f32 * w;
                }
            }
        }
    }
    let mut out = Pixmap::new(dw as u32, dh as u32).expect("size");
    if !any {
        return out;
    }
    let dst = out.data_mut();
    let mut acc = vec![0f32; dw * 4];
    for (y, (f, ws)) in sy.iter().enumerate() {
        if !full[*f..*f + ws.len()].contains(&true) {
            continue;
        }
        acc.iter_mut().for_each(|v| *v = 0.0);
        for (j, w) in ws.iter().enumerate() {
            for (a, m) in acc.iter_mut().zip(&mid[(f + j) * dw * 4..(f + j + 1) * dw * 4]) {
                *a += m * w;
            }
        }
        for (d, a) in dst[y * dw * 4..(y + 1) * dw * 4].chunks_mut(4).zip(acc.chunks(4)) {
            // premultiplied: no channel over the alpha
            let al = (a[3] + 0.5) as u8;
            for c in 0..3 {
                d[c] = ((a[c] + 0.5) as u8).min(al);
            }
            d[3] = al;
        }
    }
    out
}
// a picture covering the frame `f`, seen only through the rounded rectangle `r`
pub fn window(c: &mut Canvas, pm: &Pixmap, f: (f32, f32, f32, f32), r: (f32, f32, f32, f32), rad: f32) {
    let (iw, ih) = (pm.width() as f32, pm.height() as f32);
    let k = (f.2 / iw).max(f.3 / ih);
    let tf = Transform::from_row(k, 0.0, 0.0, k, f.0 + (f.2 - iw * k) / 2.0, f.1 + (f.3 - ih * k) / 2.0);
    // in its own size and on whole pixels there is nothing to interpolate
    let same = k == 1.0 && tf.tx.fract() == 0.0 && tf.ty.fract() == 0.0;
    let q = if same { FilterQuality::Nearest } else { FilterQuality::Bicubic };
    let paint = Paint { shader: Pattern::new(pm.as_ref(), SpreadMode::Pad, q, 1.0, tf), anti_alias: true, ..Default::default() };
    if let Some(p) = rrect_path(r.0, r.1, r.2, r.3, rad) {
        c.pm.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

impl View {
    pub fn clear(&mut self) {
        *self = View::default();
    }
    // the settings as they are now, on a monitor of this size
    pub fn sync(&mut self, cfg: &Cfg, out: (i32, i32), t: &mut Text) -> Layout {
        let d = self.desk.get_or_insert_with(|| Box::new(Desk::sample(cfg.clone())));
        if d.cfg.v != cfg.v {
            d.cfg = cfg.clone();
        }
        d.out = out;
        d.relayout(t);
        d.lay.clone()
    }
    // the card `k`, w wide, at `scale` with its shadow's room around it. "clock": the date, clock and sun line
    fn pic(&mut self, t: &mut Text, k: &str, w: f32, scale: f32) -> Option<Rc<Pixmap>> {
        let d = self.desk.as_mut()?;
        let env = format!("{scale:.4}|{w}|{}|{:?}|{:?}|{}", crate::data::now() / 60, crate::theme::accent(), crate::theme::tone(), crate::theme::high_contrast());
        let sig = if k == "clock" {
            let own: Vec<Value> = CLOCK_KEYS.iter().chain(["date", "h12", "sun", "accent", "align", "arrange"].iter()).map(|x| d.cfg.opt("desk", x)).collect();
            format!("{env}|{own:?}|{}", desklook::clock_align(&d.cfg))
        } else {
            let look: Vec<Value> = LOOK_KEYS.iter().map(|x| d.cfg.look_opt(k, x)).collect();
            format!("{env}|{look:?}|{}", d.cfg.v[k])
        };
        if let Some(p) = self.pics.get(k).filter(|p| p.0 == sig) {
            return Some(p.1.clone());
        }
        let pm = if k == "clock" {
            shrink(d.top_pm(t).0, scale)
        } else {
            let mut c = Canvas::new((w + 2.0 * ROOM) as u32, (BENTO_H + ROOM + 60.0) as u32);
            // no change in the middle of its animation
            d.fx = crate::desktop::Fx::new();
            d.hits.clear();
            let sky = k == "weather" && d.sky_on();
            if sky {
                let r = desklook::look(&d.cfg, k).radius;
                if let Some(p) = rrect_path(ROOM, ROOM, w, BENTO_H, r) {
                    crate::desktop::fill_lin(&mut c, &p, (0.0, ROOM), (0.0, ROOM + BENTO_H), &[(0.0, Rgba::hex("#1d3557")), (0.55, Rgba::hex("#3d6a96")), (1.0, Rgba::hex("#2c4a3c"))]);
                }
            } else {
                d.paint_card(&mut c, t, k, ROOM, ROOM, w);
            }
            if k == "weather" {
                let mut x = Canvas::new((WX_W + 2.0 * CARD_PAD) as u32, (BENTO_H + 2.0 * CARD_PAD) as u32);
                let (wx, g, cfg) = (d.weather.clone(), d.garmin.clone(), d.cfg.clone());
                d.wx.fx = crate::desktop::Fx::new();
                d.wx.paint(&mut x, t, &wx, &g, &cfg);
                let o = (ROOM - CARD_PAD) as i32;
                c.pm.draw_pixmap(o, o, x.pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
            shrink(&c.pm, scale)
        };
        let pm = Rc::new(pm);
        self.pics.insert(k.to_string(), (sig, pm.clone()));
        Some(pm)
    }
}

// ------------------------------------------------------------------ the pages
impl Settings {
    // the monitor the desktop is on, in its logical pixels
    pub fn screen(&self) -> (i32, i32) {
        let p = crate::paths::primary_monitor();
        self.d.mons.iter().find(|m| m.name == p).or(self.d.mons.first()).filter(|m| m.w > 0 && m.h > 0).map(|m| ((m.w as f64 / m.scale.max(0.5)).round() as i32, (m.h as f64 / m.scale.max(0.5)).round() as i32)).unwrap_or((1920, 1080))
    }
    fn opts(&self, card: &str, key: &str, now: Value, act: impl Fn(Value) -> Act) -> Vec<(String, bool, Act)> {
        groups(card).into_iter().find(|g| g.key == key).map(|g| g.opts.into_iter().map(|(v, l)| (l.to_string(), v == now, act(v))).collect()).unwrap_or_default()
    }
    // a look key as it stands for `card` ("desk": every card)
    pub fn look_val(&self, card: &str, key: &str) -> Value {
        if matches!(card, "desk" | "lock") { self.cfg.opt(card, key) } else { self.cfg.look_opt(card, key) }
    }
    pub fn num(&self, card: &'static str, key: &'static str, icon: &'static str, title: &str, sub: &str) -> Row {
        let v = self.look_val(card, key);
        let v = if card == "lock" { crate::locklook::level(key, &v) } else { desklook::level_of(key, &v) };
        let (lo, hi, _, unit) = range_of(card, key);
        Row::new(icon, title, sub, Ctl::Num(Sl::Cfg(card, key), ((v - lo) / (hi - lo)).clamp(0.0, 1.0), format!("{}{unit}", v.round())))
    }
    pub fn look_seg(&self, card: &'static str, key: &'static str, icon: &'static str, title: &str, sub: &str) -> Row {
        Row::new(icon, title, sub, Ctl::Seg(self.opts(if card == "lock" { "lock" } else { "desk" }, key, self.look_val(card, key), |v| Act::Look(card, key, v))))
    }
    // a colour as shown, for the words that stand for one
    fn shown_colour(&self, key: &str, v: &str) -> Rgba {
        match (key, v) {
            ("clockc", v) => crate::desktop::clock_colour(v).alpha(1.0),
            ("tone", "theme") => crate::theme::tone().alpha(1.0),
            (_, v) => desklook::colour(v).unwrap_or(crate::desktop::ACC),
        }
    }
    // the palette, then "a colour of one's own": it opens the sliders under the row
    pub fn colour_rows(&self, card: &'static str, key: &'static str, icon: &'static str, title: &str, sub: &str) -> Vec<Row> {
        let now = self.look_val(card, key).as_str().unwrap_or("").to_string();
        let pal: &[(&str, &str)] = match key {
            "tone" => &desklook::TONES,
            "accent" => &desklook::ACCENTS,
            "glowc" => &desklook::GLOWS,
            // the lock screen's plain background: the cards' colours without "from the theme"
            "bgc" => &desklook::TONES[1..],
            _ => &desklook::CLOCKS,
        };
        let mut dots: Vec<(Rgba, String, bool, Act)> = pal
            .iter()
            // "auto" has no one colour: drawn as many (see paint.rs, Dots)
            .map(|(v, l)| (if *v == "auto" { Rgba(0.0, 0.0, 0.0, 0.0) } else { self.shown_colour(key, v) }, l.to_string(), *v == now, Act::Look(card, key, json!(v))))
            .collect();
        let own = !pal.iter().any(|p| p.0 == now);
        let open = self.hex_for == Some((card, key));
        dots.push((if own { self.shown_colour(key, &now) } else { Rgba(1.0, 1.0, 1.0, -1.0) }, if own { now.clone() } else { "Własny".into() }, own, Act::Custom(card, key)));
        let mut rows = vec![Row::new(icon, title, sub, Ctl::Dots(dots))];
        if open {
            let [h, s, l] = self.hsl;
            let pct = |v: f32| format!("{}%", (v * 100.0).round());
            rows.push(Row::new("palette", "Odcień", "", Ctl::Num(Sl::Hsl(0), h, format!("{}°", (h * 360.0).round()))));
            rows.push(Row::new("contrast", "Nasycenie", "", Ctl::Num(Sl::Hsl(1), s, pct(s))));
            rows.push(Row::new("sun", "Jasność", "", Ctl::Num(Sl::Hsl(2), l, pct(l))));
            rows.push(Row::new("numbers", "Kod koloru", "Enter zapisuje", Ctl::Field(Fid::Hex, "#7db7ff")));
        }
        rows
    }
    // the look's rows, for every card ("desk") or for one with a look of its own
    fn look_blocks(&self, card: &'static str, b: &mut Vec<Block>) {
        let l = desklook::look(&self.cfg, card);
        // over the live sky a card has no body: the sky is it
        let sky = card == "weather" && self.cfg.s("weather", "sky") != "hide";
        let filled = matches!(l.body, Body::Glass | Body::Solid) && !sky;
        if !sky {
            let mut rows = vec![self.look_seg(card, "body", "app-window", "Rodzaj", "")];
            if l.body == Body::Glass {
                rows.push(self.num(card, "glass", "contrast", "Gęstość szkła", "Jak mocno karta zasłania tapetę"));
            }
            if filled {
                rows.extend(self.colour_rows(card, "tone", "brush", "Kolor tła", ""));
            }
            rows.push(self.look_seg(card, "ink", "typography", "Kolor napisów", "Ciemne pasują do jasnych kart"));
            rows.push(self.num(card, "alpha", "eye", "Krycie", "Cała karta razem z treścią"));
            b.push(Block::Caption("Tło".into()));
            b.push(Block::Card(rows));
        }
        let mut rows = self.colour_rows(card, "accent", "palette", "Akcent", "Wykresy, pierścienie, wyróżnienia");
        if filled {
            rows.push(self.num(card, "glow", "sparkles", "Poświata", "Kolorowy blask w tle karty"));
            if l.glow > 0.0 {
                rows.extend(self.colour_rows(card, "glowc", "bulb", "Kolor poświaty", ""));
            }
        }
        b.push(Block::Caption("Kolory".into()));
        b.push(Block::Card(rows));
        let mut rows = vec![self.num(card, "radius", "border-corners", "Zaokrąglenie rogów", ""), self.look_seg(card, "edge", "layout-grid", "Krawędź", "")];
        if filled {
            rows.push(self.num(card, "shadow", "contrast", "Cień", ""));
        }
        b.push(Block::Caption("Kształt".into()));
        b.push(Block::Card(rows));
    }
    pub fn desk_blocks(&self, p: Page) -> Vec<Block> {
        let mut b: Vec<Block> = Vec::new();
        let free = self.cfg.free();
        match p {
            Page::Desktop => {
                let shown = self.cfg.shown();
                if !self.side_room() {
                    b.push(Block::Card(vec![
                        Row::new("layout-dashboard", "Rozmieszczenie", "", Ctl::Seg(vec![("Automatyczne".into(), !free, Act::Arrange(false)), ("Swobodne".into(), free, Act::Arrange(true))])),
                        Row::new("history", "Ostatnia zmiana", "Ctrl+Z", Ctl::Buttons(vec![("Cofnij".into(), Act::Undo, Btn::Plain), ("Ponów".into(), Act::Redo, Btn::Plain)])),
                    ]));
                }
                // every widget as a tile: a tap adds or takes one off, its gear opens the widget's own settings
                let items: Vec<(&'static str, bool)> = WIDGETS.iter().map(|w| w.0).filter(|k| crate::data::available(k)).map(|k| (k, shown.iter().any(|s| s == k))).collect();
                let hint = if shown.len() >= MAX_CARDS { "Najwięcej, ile się zmieści: nowy zastąpi ostatni".to_string() } else { "Kliknij, aby dodać lub zdjąć".to_string() };
                b.push(Block::Gallery { title: "Widżety".into(), hint, items });
                if !free {
                    b.push(Block::Caption("Ułożenie na ekranie".into()));
                    b.push(Block::Card(vec![self.look_seg("desk", "align", "layout-dashboard", "W poziomie", ""), self.look_seg("desk", "valign", "arrows-maximize", "W pionie", "")]));
                } else {
                    b.push(Block::Card(vec![Row::new("layout-dashboard", "Ułóż od nowa", "Równe rzędy pod zegarem, jak w trybie automatycznym", Ctl::Button("Ułóż".into(), Act::Tidy, Btn::Plain))]));
                }
                if WIDGETS.iter().any(|w| !crate::data::available(w.0)) {
                    b.push(Block::Note("Garmin i Bieganie pojawią się po podłączeniu danych (docs/guides/garmin.md).".into()));
                }
                b.push(Block::Note("Prawy klik na karcie albo zegarze pulpitu otwiera jego ustawienia.".into()));
            }
            Page::DeskStyle => {
                b.push(Block::Caption("Gotowe style".into()));
                b.push(Block::Presets);
                self.look_blocks("desk", &mut b);
                let own: Vec<&str> = WIDGETS.iter().filter(|w| self.cfg.v[w.0]["skin"].is_object()).map(|w| w.0).collect();
                if !own.is_empty() {
                    b.push(Block::Caption("Karty z własnym wyglądem".into()));
                    b.push(Block::Card(own.into_iter().filter_map(|k| WIDGETS.iter().find(|w| w.0 == k)).map(|w| Row::nav(widget_icon(w.0), widget_name(w.0), "Zmiany powyżej jej nie dotyczą", Page::Widget(w.0))).collect()));
                }
                b.push(Block::Card(vec![Row::new("refresh", "Domyślny wygląd kart", "Zegar i układ zostają", Ctl::Button("Przywróć".into(), Act::LookReset, Btn::Plain))]));
            }
            Page::DeskClock => {
                let on = desklook::level_of("clock", &self.cfg.opt("desk", "clock")) > 0.0;
                let analog = self.cfg.s("desk", "clockl") == "analog";
                b.push(Block::Caption("Zegar".into()));
                let mut rows = vec![Row::new("eye", "Pokaż zegar", "", Ctl::Toggle(on, Act::Look("desk", "clock", json!(if on { "hide" } else { "big" }))))];
                // a hidden clock has no look to set
                if on {
                    rows.push(self.look_seg("desk", "clockl", "clock", "Układ", ""));
                    if !analog {
                        let now = self.cfg.s("desk", "clockf");
                        rows.push(Row::new("typography", "Krój pisma", "", Ctl::Chips(desklook::faces().into_iter().map(|(k, l)| (l.to_string(), k == now, Act::Look("desk", "clockf", json!(k)))).collect())));
                    }
                    rows.push(self.num("desk", "clock", "zoom-in", "Rozmiar", ""));
                    rows.push(self.num("desk", "clockw", "typography", "Grubość", ""));
                    if !analog {
                        rows.push(self.look_seg("desk", "h12", "clock", "Format godziny", ""));
                    }
                }
                b.push(Block::Card(rows));
                if on {
                    b.push(Block::Caption("Kolor".into()));
                    let mut rows = self.colour_rows("desk", "clockc", "palette", "Kolor zegara", "");
                    rows.push(self.num("desk", "clocka", "eye", "Krycie", ""));
                    if !analog {
                        rows.push(self.look_seg("desk", "clockg", "contrast", "Wypełnienie", ""));
                    }
                    rows.push(self.look_seg("desk", "clocksh", "moon", "Cień", "Mocny pomaga na jasnej tapecie"));
                    b.push(Block::Card(rows));
                }
                b.push(Block::Caption("Data i słońce".into()));
                let mut rows = vec![Row::new("calendar", "Data", "", Ctl::Chips(self.opts("desk", "date", self.cfg.opt("desk", "date"), |v| Act::Look("desk", "date", v))))];
                if self.cfg.s("desk", "date") != "hide" {
                    rows.push(self.look_seg("desk", "datep", "selector", "Położenie daty", ""));
                    rows.push(self.num("desk", "datesz", "typography", "Rozmiar daty", ""));
                }
                let sun = self.cfg.s("desk", "sun") != "hide";
                rows.push(Row::new("sun", "Linia dnia", "Wschód i zachód słońca pod zegarem", Ctl::Toggle(sun, Act::Look("desk", "sun", json!(if sun { "hide" } else { "show" })))));
                b.push(Block::Card(rows));
                b.push(Block::Card(vec![Row::new("refresh", "Domyślny zegar", "Karty i układ zostają", Ctl::Button("Przywróć".into(), Act::ClockReset, Btn::Plain))]));
            }
            Page::DeskSets => {
                b.push(Block::Card(vec![Row::new("star", "Zapisz obecny pulpit", "Widżety, układ, karty i zegar", Ctl::Field(Fid::SetName, "Nazwa zestawu"))]));
                if self.dv.sets.is_empty() {
                    b.push(Block::Note("Zapisany zestaw wraca jednym kliknięciem, na przykład osobny pulpit do pracy i na wieczór.".into()));
                } else {
                    b.push(Block::Caption("Zapisane zestawy".into()));
                    b.push(Block::Sets);
                    b.push(Block::Note("Zestawy to pliki w ~/.config/mist/desks. Ekran blokady zostaje bez zmian.".into()));
                }
            }
            _ => {}
        }
        b
    }
    // a widget's page: where it is and how wide, then (from pages.rs) its options, then its own look
    pub fn widget_top(&self, k: &'static str) -> Block {
        let shown = self.cfg.shown();
        let pos = shown.iter().position(|x| x == k);
        let mut top = vec![Row::new("eye", "Pokaż na pulpicie", "", Ctl::Toggle(pos.is_some(), Act::WidgetShow(k, pos.is_none())))];
        let n = shown.len();
        if let Some(p) = pos.filter(|_| n > 1 && !self.cfg.free()) {
            top.push(Row::new("layout-dashboard", "Miejsce", "Od lewej", Ctl::Seg((0..n).map(|i| ((i + 1).to_string(), i == p, Act::DeskSlot(i, k))).collect())));
        }
        if k != "weather" {
            let w = self.cfg.v[k]["w"].as_str().unwrap_or("m").to_string();
            top.push(Row::new("arrows-maximize", "Szerokość", "", Ctl::Seg([("m", "Zwykła"), ("l", "Szeroka"), ("xl", "Bardzo szeroka")].iter().map(|(v, l)| (l.to_string(), w == *v, Act::Width(k, v))).collect())));
        }
        Block::Card(top)
    }
    pub fn widget_look(&self, k: &'static str, b: &mut Vec<Block>) {
        let own = self.cfg.v[k]["skin"].is_object();
        b.push(Block::Caption("Wygląd tej karty".into()));
        let mut rows = vec![Row::new("palette", "Własny wygląd", if own { "Ta karta wygląda inaczej niż pozostałe" } else { "Teraz jak wszystkie karty" }, Ctl::Toggle(own, Act::OwnLook(k, !own)))];
        if own {
            rows.push(Row::new("copy", "Użyj na wszystkich kartach", "Ten wygląd stanie się wspólny", Ctl::Button("Użyj".into(), Act::LookToAll(k), Btn::Plain)));
        } else {
            rows.push(Row::nav("layout-dashboard", "Wygląd wszystkich kart", "", Page::DeskStyle));
        }
        b.push(Block::Card(rows));
        if own {
            self.look_blocks(k, b);
        }
        b.push(Block::Card(vec![Row::new("refresh", "Domyślne ustawienia karty", "Opcje, szerokość i wygląd", Ctl::Button("Przywróć".into(), Act::WidgetReset(k), Btn::Plain))]));
    }
}

// ------------------------------------------------------------------ changes
impl Settings {
    // before a change: Ctrl+Z comes back to here
    pub fn keep_undo(&mut self) {
        if self.undo.last() != Some(&self.cfg.v) {
            self.undo.push(self.cfg.v.clone());
            if self.undo.len() > UNDO_MAX {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
    }
    pub fn put(&mut self, card: &str, key: &str, v: Value) {
        if !self.cfg.v.is_object() {
            self.cfg.v = json!({});
        }
        let own = card != "desk" && LOOK_KEYS.contains(&key);
        if !self.cfg.v[card].is_object() {
            self.cfg.v[card] = json!({});
        }
        let o = &mut self.cfg.v[card];
        if own {
            if !o["skin"].is_object() {
                o["skin"] = json!({});
            }
            o["skin"][key] = v;
        } else {
            o[key] = v;
        }
    }
    // to the file and the shell: now, or soon (something is being dragged)
    pub fn write_cfg(&mut self) {
        self.cfg_at = None;
        self.cfg.save();
        self.tell_shell();
    }
    pub fn write_soon(&mut self, cx: &mut Cx) {
        if self.cfg_at.is_none() {
            let at = Instant::now() + Duration::from_millis(WRITE_MS);
            self.cfg_at = Some(at);
            cx.wake_at(at);
        }
    }
    pub fn write_waiting(&mut self) {
        if self.cfg_at.is_some() {
            self.write_cfg();
        }
    }
    // free places: a card without one gets it written down, so it stays there when others move
    fn fix_places(&mut self) {
        if !self.cfg.free() {
            return;
        }
        // two cards on the very same place (older versions put every new one there): the later one moves
        let shown = self.cfg.shown();
        for (i, k) in shown.iter().enumerate() {
            let p = self.cfg.v["desk"]["at"][k].clone();
            if p.is_array() && shown[..i].iter().any(|o| self.cfg.v["desk"]["at"][o] == p) {
                self.unplace(k);
            }
        }
        let (w, h) = self.screen();
        let l = desklook::layout(&self.cfg, &mut self.text, w, h);
        let mut at = self.cfg.v["desk"]["at"].as_object().cloned().unwrap_or_default();
        if let Some(o) = desklook::places(&self.cfg, &l, h as f32).as_object() {
            for (k, v) in o {
                at.entry(k.clone()).or_insert(v.clone());
            }
        }
        self.cfg.v["desk"]["at"] = Value::Object(at);
    }
    fn unplace(&mut self, k: &str) {
        if let Some(o) = self.cfg.v["desk"]["at"].as_object_mut() {
            o.remove(k);
        }
    }
    // before the clock changes: it is held by its middle (or the side it is set to) and not by a corner, which would
    // let every typeface and size put it somewhere else (files from before had only the corner)
    fn hold_clock(&mut self) {
        let p = &self.cfg.v["desk"]["at"]["clock"];
        if !self.cfg.free() || !p.is_array() || p.get(2).is_some() {
            return;
        }
        let (w, h) = self.screen();
        let l = desklook::layout(&self.cfg, &mut self.text, w, h);
        if l.clock.2 > 0.0 {
            self.cfg.v["desk"]["at"]["clock"] = desklook::clock_place(l.clock, &l.cards, desklook::clock_align(&self.cfg), h as f32);
        }
    }
    // free places: a thing that ended up on another one goes to the nearest free place level with the others
    fn settle(&mut self, k: &str) {
        if !self.cfg.free() {
            return;
        }
        let (w, h) = self.screen();
        let l = desklook::layout(&self.cfg, &mut self.text, w, h);
        if !desklook::covered(&l, k) {
            return;
        }
        let (at, size) = if k == "clock" { ((l.clock.0, l.clock.1), (l.clock.2, l.clock.3)) } else { l.slot(k).map(|s| ((s.x, s.y), (s.w, BENTO_H))).unwrap_or_default() };
        let p = desklook::spot(&desklook::around(&l.cards, l.clock, k), size, at, (w as f32, h as f32));
        self.place(k, p, size, None, &l);
    }
    // the thing's new corner into desk.at; `line`: the upright guide line it met, the clock is held by that side
    fn place(&mut self, k: &str, p: (f32, f32), size: (f32, f32), line: Option<f32>, l: &Layout) {
        let v = if k == "clock" {
            let near = |a: f32| line.is_some_and(|g| (g - a).abs() <= desklook::SIDE);
            let hx = if near(p.0 + size.0 / 2.0) { 0.5 } else if near(p.0) { 0.0 } else if near(p.0 + size.0) { 1.0 } else { desklook::clock_align(&self.cfg) };
            desklook::clock_place((p.0, p.1, size.0, size.1), &l.cards, hx, self.screen().1 as f32)
        } else {
            json!([p.0 as i64, p.1 as i64])
        };
        if !self.cfg.v["desk"]["at"].is_object() {
            self.put("desk", "at", desklook::places(&self.cfg, l, self.screen().1 as f32));
        }
        self.cfg.v["desk"]["at"][k] = v;
    }
    // the widget `k` to the place i among the shown ones, the rest close up
    fn order_to(&mut self, k: &str, i: usize) {
        let mut o = self.cfg.order();
        if let Some(j) = o.iter().position(|x| x == k) {
            let x = o.remove(j);
            o.insert(i.min(o.len()), x);
            self.cfg.v["order"] = json!(o);
        }
    }
    pub fn set_num(&mut self, card: &'static str, key: &'static str, f: f32) {
        let (lo, hi, step, _) = range_of(card, key);
        let v = lo + (((hi - lo) * f.clamp(0.0, 1.0)) / step).round() * step;
        self.hold_clock();
        self.put(card, key, json!(v as i64));
    }
    pub fn set_hsl(&mut self, i: u8, f: f32) {
        let Some((card, key)) = self.hex_for else { return };
        // a full turn is the start again: the slider's end stays a hair before it
        self.hsl[i as usize] = f.clamp(0.0, if i == 0 { 0.999 } else { 1.0 });
        let h = hex_of(from_hsl(self.hsl));
        self.hex.set(&h);
        self.put(card, key, json!(h));
    }
    // the typed colour, once it is one
    pub fn hex_typed(&mut self, cx: &mut Cx) -> bool {
        let s = self.hex.text.trim().trim_start_matches('#').to_lowercase();
        let Some((card, key)) = self.hex_for else { return false };
        if s.len() != 6 || !s.chars().all(|c| c.is_ascii_hexdigit()) {
            return false;
        }
        let h = format!("#{s}");
        self.hsl = to_hsl(Rgba::hex(&h));
        if self.look_val(card, key) != h.as_str() {
            self.keep_undo();
            self.put(card, key, json!(h));
            self.write_soon(cx);
        }
        true
    }
    pub fn read_sets(&mut self) {
        let dir = desklook::sets_dir();
        self.dv.sets = desklook::sets(&dir).into_iter().filter_map(|n| desklook::set_load(&dir, &n, &self.cfg.v).map(|v| (n, Cfg { v }))).collect();
        self.set_ask = None;
    }
    pub fn desk_act(&mut self, a: Act, cx: &mut Cx) {
        // the pages' own state first: nothing of the desktop changes
        match &a {
            Act::Custom(card, key) => {
                if self.hex_for.take() != Some((card, key)) {
                    let now = self.look_val(card, key).as_str().unwrap_or("").to_string();
                    let c = self.shown_colour(key, &now);
                    self.hsl = to_hsl(c);
                    self.hex.set(&hex_of(c));
                    self.hex_for = Some((card, key));
                }
                return;
            }
            Act::LockAwake(on) => {
                self.lock_awake = *on;
                return;
            }
            Act::SetAsk(n) => {
                self.set_ask = n.clone();
                return;
            }
            Act::SetDelete(n) => {
                desklook::set_delete(&desklook::sets_dir(), n);
                self.read_sets();
                self.say("Usunięto zestaw", cx);
                return;
            }
            Act::SetSave => {
                let typed = self.set_name.text.trim().to_string();
                let name = if typed.is_empty() { (1..).map(|i| format!("{} {i}", crate::i18n::tr("Zestaw"))).find(|n| !self.dv.sets.iter().any(|s| s.0 == *n)).unwrap_or_default() } else { typed };
                let ok = desklook::set_save(&desklook::sets_dir(), &name, &self.cfg.v);
                self.set_name.set("");
                self.field = None;
                self.read_sets();
                self.say(if ok { "Zapisano zestaw" } else { "Nie udało się zapisać zestawu" }, cx);
                return;
            }
            Act::Undo | Act::Redo => {
                let undo = a == Act::Undo;
                let from = if undo { &mut self.undo } else { &mut self.redo };
                // the newest one that is not what is there already
                let mut v = from.pop();
                while v.as_ref() == Some(&self.cfg.v) {
                    v = from.pop();
                }
                if let Some(v) = v {
                    let was = std::mem::replace(&mut self.cfg.v, v);
                    if undo { self.redo.push(was) } else { self.undo.push(was) };
                    let note = self.cfg.s("lock", "note");
                    self.lock_note.set(&note);
                    self.write_cfg();
                }
                return;
            }
            _ => {}
        }
        self.keep_undo();
        self.hold_clock();
        match a {
            Act::Look(card, key, v) => {
                self.put(card, key, v);
                // the open sliders follow a colour picked from the palette
                if self.hex_for == Some((card, key)) {
                    let now = self.look_val(card, key).as_str().unwrap_or("").to_string();
                    let c = self.shown_colour(key, &now);
                    self.hsl = to_hsl(c);
                    self.hex.set(&hex_of(c));
                }
            }
            Act::OwnLook(k, on) => {
                if on {
                    let skin: serde_json::Map<String, Value> = LOOK_KEYS.iter().map(|x| (x.to_string(), self.cfg.opt("desk", x))).collect();
                    if !self.cfg.v[k].is_object() {
                        self.cfg.v[k] = json!({});
                    }
                    self.cfg.v[k]["skin"] = Value::Object(skin);
                } else if let Some(o) = self.cfg.v[k].as_object_mut() {
                    o.remove("skin");
                }
            }
            Act::LookToAll(k) => {
                for x in LOOK_KEYS {
                    let v = self.cfg.look_opt(k, x);
                    self.put("desk", x, v);
                }
                self.drop_skins();
                self.say("Wszystkie karty wyglądają tak samo", cx);
            }
            Act::LookReset => {
                self.drop_keys("desk", &LOOK_KEYS);
                self.drop_skins();
            }
            Act::ClockReset => {
                self.drop_keys("desk", &CLOCK_KEYS);
                self.drop_keys("desk", &["date", "h12", "sun"]);
            }
            Act::DeskReset => {
                // the look, the clock and the places; the widgets that are shown and their options stay
                self.drop_keys("desk", &LOOK_KEYS);
                self.drop_keys("desk", &CLOCK_KEYS);
                self.drop_keys("desk", &["date", "h12", "sun", "arrange", "at", "align", "valign"]);
                self.drop_skins();
                self.say("Przywrócono domyślny pulpit", cx);
            }
            Act::WidgetReset(k) => {
                if let Some(o) = self.cfg.v.as_object_mut() {
                    o.remove(k);
                }
                self.settle(k);
            }
            Act::Preset(i) => desklook::apply_preset(&mut self.cfg.v, i),
            Act::Width(k, w) => {
                self.put(k, "w", json!(w));
                self.settle(k);
            }
            Act::Arrange(free) => {
                if free && !self.cfg.free() {
                    // everything stays where it stands now
                    let (w, h) = self.screen();
                    let l = desklook::layout(&self.cfg, &mut self.text, w, h);
                    self.put("desk", "at", desklook::places(&self.cfg, &l, h as f32));
                }
                self.put("desk", "arrange", json!(if free { "free" } else { "auto" }));
            }
            Act::Tidy => {
                self.put("desk", "arrange", json!("auto"));
                let (w, h) = self.screen();
                let l = desklook::layout(&self.cfg, &mut self.text, w, h);
                self.put("desk", "at", desklook::places(&self.cfg, &l, h as f32));
                self.put("desk", "arrange", json!("free"));
            }
            Act::WidgetShow(k, on) => {
                let n = self.cfg.cards();
                let at = self.cfg.shown().iter().position(|x| x == k);
                if on && at.is_none() {
                    // one more place, the widget into the last one; when all are taken it replaces the last
                    let gone = self.cfg.shown().last().cloned().filter(|_| n >= MAX_CARDS);
                    let n = (n + 1).min(MAX_CARDS);
                    self.order_to(k, n - 1);
                    self.put("desk", "cards", json!(n));
                    // free places: into the one it replaces; else back where it was, unless that is taken by now
                    if let Some(p) = gone.map(|g| self.cfg.v["desk"]["at"][g].clone()).filter(|p| p.is_array()) {
                        self.cfg.v["desk"]["at"][k] = p;
                        self.settle(k);
                    } else if self.cfg.v["desk"]["at"][k].is_array() {
                        let (w, h) = self.screen();
                        if desklook::covered(&desklook::layout(&self.cfg, &mut self.text, w, h), k) {
                            self.unplace(k);
                        }
                    }
                } else if let (false, Some(_)) = (on, at) {
                    // out of the shown places, one place less
                    self.order_to(k, usize::MAX);
                    self.put("desk", "cards", json!(n.saturating_sub(1)));
                }
            }
            Act::SetLoad(n) => {
                if let Some(v) = desklook::set_load(&desklook::sets_dir(), &n, &self.cfg.v) {
                    self.cfg.v = v;
                    self.say("Wczytano zestaw", cx);
                }
            }
            a @ (Act::LockPreset(_) | Act::LockReset | Act::LockFromDesk | Act::LockExtra(_) | Act::LockForget) => self.lock_act(a),
            _ => {}
        }
        self.fix_places();
        self.write_cfg();
    }
    fn drop_keys(&mut self, card: &str, keys: &[&str]) {
        if let Some(o) = self.cfg.v[card].as_object_mut() {
            for k in keys {
                o.remove(*k);
            }
        }
    }
    fn drop_skins(&mut self) {
        for w in WIDGETS {
            if let Some(o) = self.cfg.v[w.0].as_object_mut() {
                o.remove("skin");
            }
        }
    }
}

// ------------------------------------------------------------------ dragging in the preview
impl Settings {
    fn on_desk(&self, x: f32, y: f32) -> (f32, f32) {
        let (px, py, k) = self.pv;
        ((x - px) / k.max(0.01), (y - py) / k.max(0.01))
    }
    pub fn take(&mut self, k: String, x: f32, y: f32) {
        let (w, h) = self.screen();
        let l = self.dv.sync(&self.cfg, (w, h), &mut self.text);
        let p = self.on_desk(x, y);
        let at = if k.starts_with("lock-") { let b = self.lock_at(&k); (b.0, b.1) } else if k == "clock" { (l.clock.0, l.clock.1) } else { l.slot(&k).map(|s| (s.x, s.y)).unwrap_or(p) };
        self.held = Some(Held { k, grab: (p.0 - at.0, p.1 - at.1), pos: at, from: (x, y), moved: false, lines: (None, None) });
    }
    pub fn drag_to(&mut self, x: f32, y: f32, cx: &mut Cx) {
        let Some(mut h) = self.held.take() else { return };
        if !h.moved {
            if (x - h.from.0).hypot(y - h.from.1) < 4.0 {
                self.held = Some(h);
                return;
            }
            if h.k == "clock" && !self.cfg.free() {
                self.say("Zegar przesuniesz przy swobodnym rozmieszczeniu", cx);
                return self.redraw(cx);
            }
            self.keep_undo();
            h.moved = true;
        }
        let out = self.screen();
        let p = self.on_desk(x, y);
        let to = (p.0 - h.grab.0, p.1 - h.grab.1);
        if h.k.starts_with("lock-") {
            self.lock_drag(&h, to, cx);
            self.held = Some(h);
            return self.redraw(cx);
        }
        let l = self.dv.sync(&self.cfg, out, &mut self.text);
        if self.cfg.free() {
            let size = if h.k == "clock" { (l.clock.2, l.clock.3) } else { (desklook::card_w(&self.cfg, &h.k), BENTO_H) };
            let mut others: Vec<(f32, f32, f32, f32)> = l.cards.iter().filter(|s| s.k != h.k).map(|s| (s.x, s.y, s.w, BENTO_H)).collect();
            if h.k != "clock" && l.clock.2 > 0.0 {
                others.push(l.clock);
            }
            // Shift: exactly where it is let go
            let near = if cx.mods.shift { 0.0 } else { 7.0 / self.pv.2.max(0.01) };
            let (pos, lines) = desklook::snap(to, size, &others, (out.0 as f32, out.1 as f32), near);
            (h.pos, h.lines) = (pos, lines);
            self.place(&h.k.clone(), pos, size, lines.0, &l);
            self.write_soon(cx);
        } else {
            h.pos = to;
            // the place whose card would stand nearest to the held one
            let w = desklook::card_w(&self.cfg, &h.k);
            let mid = (to.0 + w / 2.0, to.1 + BENTO_H / 2.0);
            let was = self.cfg.v["order"].clone();
            let now = l.cards.iter().position(|s| s.k == h.k);
            let mut best: Option<(f32, usize)> = None;
            for i in 0..l.cards.len() {
                self.order_to(&h.k, i);
                let l = desklook::layout(&self.cfg, &mut self.text, out.0, out.1);
                if let Some(s) = l.slot(&h.k) {
                    let d = (s.x + s.w / 2.0 - mid.0).hypot(s.y + BENTO_H / 2.0 - mid.1);
                    if best.is_none_or(|b| d < b.0 - 0.5) {
                        best = Some((d, i));
                    }
                }
            }
            match best.map(|b| b.1).filter(|i| Some(*i) != now) {
                Some(i) => {
                    self.order_to(&h.k, i);
                    self.write_soon(cx);
                }
                None => self.cfg.v["order"] = was,
            }
        }
        self.held = Some(h);
        self.redraw(cx);
    }
    // let go: a click when it was not moved
    pub fn let_go(&mut self, cx: &mut Cx) {
        let Some(h) = self.held.take() else { return };
        if h.moved {
            // dropped on another one: beside it (Shift: it stays there)
            if !cx.mods.shift && !h.k.starts_with("lock-") {
                self.settle(&h.k);
                self.cfg_at = Some(Instant::now());
            }
            self.write_waiting();
        } else if h.k == "clock" {
            return self.go(Page::DeskClock, cx);
        } else if let Some(w) = WIDGETS.iter().find(|w| w.0 == h.k) {
            return self.go(Page::Widget(w.0), cx);
        }
        self.redraw(cx);
    }
}

// ------------------------------------------------------------------ painting
impl Settings {
    // the preview's frame and whether there is room for the column beside it
    pub fn frame(&self, cw: f32) -> (f32, f32, bool) {
        let (sw, sh) = self.screen();
        let r = sw as f32 / sh.max(1) as f32;
        let max_h = (self.h * 0.36).clamp(150.0, 420.0);
        let side = cw >= 640.0;
        let max_w = if side { cw - 216.0 } else { cw };
        let h = max_h.min(max_w / r);
        ((h * r).round(), h.round(), side)
    }
    pub fn side_room(&self) -> bool {
        self.frame(self.cw).2
    }
    // what stands over the scrolled part of the desktop's pages: its height
    pub fn pin_height(&self, cw: f32) -> f32 {
        match self.page {
            Page::Widget(_) => self.card_frame() + 16.0,
            Page::LockScreen => 16.0 + self.frame(cw).1 + 16.0,
            p if is_desk(p) => TABS_H + self.frame(cw).1 + 16.0,
            _ => 0.0,
        }
    }
    fn card_frame(&self) -> f32 {
        (self.h * 0.32).clamp(150.0, 290.0).round()
    }
    pub fn paint_pin(&mut self, c: &mut Canvas, x0: f32, y: f32, cw: f32) {
        if let Page::Widget(k) = self.page {
            return self.card_preview(c, k, x0, y, cw, self.card_frame());
        }
        if self.page == Page::LockScreen {
            return self.lock_pin(c, x0, y, cw);
        }
        let page = self.page;
        let tabs: Vec<(String, bool, Act)> = TABS.iter().map(|(p, l)| (l.to_string(), *p == page, Act::Nav(*p))).collect();
        self.seg(c, x0, y + 16.0, &tabs);
        let y = y + TABS_H;
        let (pw, ph, side) = self.frame(cw);
        let px = if side { x0 } else { (x0 + (cw - pw) / 2.0).round() };
        self.desk_preview(c, px, y, pw, ph);
        if side {
            self.side_column(c, x0 + pw + 16.0, y, cw - pw - 16.0, ph);
        }
    }
    // the gallery's small picture of a wallpaper, if there is one
    pub fn small_photo(&mut self, path: &str) -> Option<Rc<Pixmap>> {
        self.thumb(&crate::presets::thumb_path(&format!("photo:{path}")), 240)
    }
    // a wallpaper for a preview; true: in full. A large PNG takes 70 ms to decode, so the worker does it and the
    // small picture stands in for a moment. Without a worker (--png, tests) it is decoded here.
    pub fn photo(&mut self, path: &str) -> (Option<Rc<Pixmap>>, bool) {
        if self.photo_ready(path) {
            return (self.thumb(path, PHOTO), true);
        }
        if self.dv.loading.insert(path.to_string()) {
            self.send(super::backend::Req::Photo(path.to_string()));
        }
        (self.small_photo(path), false)
    }
    pub fn photo_ready(&self, path: &str) -> bool {
        !self.has_worker() || self.thumbs.contains_key(&format!("{path}#{PHOTO}"))
    }
    pub fn photo_came(&mut self, path: String, pm: Option<Pixmap>) {
        self.dv.loading.remove(&path);
        self.thumbs.insert(format!("{path}#{PHOTO}"), pm.map(Rc::new));
    }
    // the wallpaper in a frame; false: there is none, a gradient stands in
    fn backdrop(&mut self, c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Rc<Pixmap>> {
        let (pic, _) = self.wall_now();
        let (pm, ready) = self.photo(&pic);
        match pm {
            Some(pm) => {
                window(c, &pm, (x, y, w, h), (x, y, w, h), r);
                if self.dv.soft.as_ref().map(|s| s.0 != format!("{pic}#{ready}")).unwrap_or(true) {
                    let k = 28.0 / pm.width().max(28) as f32;
                    self.dv.soft = Some((format!("{pic}#{ready}"), Rc::new(shrink(&pm, k))));
                }
                self.dv.soft.as_ref().map(|s| s.1.clone())
            }
            None => {
                if let Some(p) = rrect_path(x, y, w, h, r) {
                    crate::desktop::fill_lin(c, &p, (x, y), (x + w, y + h), &[(0.0, Rgba::hex("#26324a")), (1.0, Rgba::hex("#141a26"))]);
                }
                None
            }
        }
    }
    fn desk_preview(&mut self, c: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
        let out = self.screen();
        let k = w / out.0 as f32;
        self.pv = (x, y, k);
        let soft = self.backdrop(c, x, y, w, h, 12.0);
        let lay = self.dv.sync(&self.cfg, out, &mut self.text);
        let held = self.held.as_ref().filter(|h| h.moved).map(|h| (h.k.clone(), h.pos, h.lines));
        let hot = |s: &Self, k: &str| s.hover == Some(Hit::Thing(k.to_string())) || WIDGETS.iter().any(|w| w.0 == k && s.hover == Some(Hit::A(Act::WidgetShow(w.0, false))));
        // drawn aside: a card held over the edge stays inside the frame
        let mut p = Canvas::new(w as u32, h as u32);
        if lay.clock.2 > 0.0 {
            let (bx, by, bw, bh) = lay.clock;
            if let Some(pm) = self.dv.pic(&mut self.text, "clock", 0.0, k) {
                p.pm.draw_pixmap(((bx - desklook::CLOCK_PAD) * k).round() as i32, (by * k).round() as i32, (*pm).as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
            self.hit(x + bx * k - 4.0, y + by * k - 4.0, bw * k + 8.0, bh * k + 8.0, Hit::Thing("clock".into()));
            if hot(self, "clock") || held.as_ref().is_some_and(|h| h.0 == "clock") {
                stroke_rrect(&mut p, bx * k - 4.0, by * k - 4.0, bw * k + 8.0, bh * k + 8.0, 8.0, WHITE.alpha(0.6));
            }
        }
        // the held one last, over the others
        let mut order: Vec<_> = lay.cards.iter().collect();
        order.sort_by_key(|s| held.as_ref().is_some_and(|h| h.0 == s.k));
        for s in order {
            let own = held.as_ref().filter(|h| h.0 == s.k);
            let (cx, cy) = own.map(|h| h.1).unwrap_or((s.x, s.y));
            let (rx, ry, rw, rh) = (cx * k, cy * k, s.w * k, BENTO_H * k);
            let l = desklook::look(&self.cfg, &s.k);
            let rad = l.radius * k;
            // under glass the wallpaper is blurred (the compositor does it on the desktop)
            if let (Some(sf), Body::Glass) = (&soft, l.body) {
                window(&mut p, sf, (0.0, 0.0, w, h), (rx, ry, rw, rh), rad);
            }
            if let Some(pm) = self.dv.pic(&mut self.text, &s.k, s.w, k) {
                p.pm.draw_pixmap(((cx - ROOM) * k).round() as i32, ((cy - ROOM) * k).round() as i32, (*pm).as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
            self.hit(x + rx, y + ry, rw, rh, Hit::Thing(s.k.clone()));
            let Some(key) = WIDGETS.iter().find(|w| w.0 == s.k).map(|w| w.0) else { continue };
            if own.is_some() || held.is_none() && hot(self, key) {
                stroke_rrect(&mut p, rx, ry, rw, rh, rad.max(3.0), if own.is_some() { crate::theme::accent() } else { WHITE.alpha(0.75) });
            }
            if held.is_none() && hot(self, key) {
                let ns = st(11.0, 640.0);
                let name = widget_name(key);
                let nw = self.text.width(name, &ns) + 16.0;
                let nx = (rx + (rw - nw) / 2.0).clamp(2.0, (w - nw - 2.0).max(2.0));
                p.rrect(nx, ry + rh - 24.0, nw, 19.0, 9.5, Rgba(0.05, 0.07, 0.1, 0.88));
                p.text(&mut self.text, nx + 8.0, ry + rh - 14.5, name, &ns, FG);
                let (mx, my) = (rx + rw - 13.0, ry + 13.0);
                let on = self.hit(x + mx - 11.0, y + my - 11.0, 22.0, 22.0, Hit::A(Act::WidgetShow(key, false)));
                p.rrect(mx - 9.0, my - 9.0, 18.0, 18.0, 9.0, if on { crate::theme::DANGER } else { Rgba(0.05, 0.07, 0.1, 0.88) });
                p.icon(&mut self.text, mx, my, "x", 11.0, WHITE);
            }
        }
        if let Some((_, _, (gx, gy))) = held {
            let a = crate::theme::accent();
            if let Some(v) = gx {
                p.rrect((v * k).round() - 0.5, 0.0, 1.0, h, 0.0, a);
            }
            if let Some(v) = gy {
                p.rrect(0.0, (v * k).round() - 0.5, w, 1.0, 0.0, a);
            }
        }
        let note = if lay.left_out > 0 { Some(format!("{}: {}", crate::i18n::tr("Bez miejsca na ekranie"), lay.left_out)) } else if lay.cards.is_empty() { Some("Brak kart. Wybierz widżety poniżej.".to_string()) } else { None };
        if let Some(s) = note {
            let ns = st(11.5, 600.0);
            let nw = self.text.width(&s, &ns) + 20.0;
            p.rrect((w - nw) / 2.0, h - 28.0, nw, 21.0, 10.5, Rgba(0.05, 0.07, 0.1, 0.82));
            p.text(&mut self.text, (w - nw) / 2.0 + 10.0, h - 17.5, &s, &ns, FG);
        }
        window(c, &p.pm, (x, y, w, h), (x, y, w, h), 12.0);
        stroke_rrect(c, x, y, w, h, 12.0, WHITE.alpha(0.16));
    }
    // beside the preview: how things are arranged, what one can do there, undo
    fn side_column(&mut self, c: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
        let free = self.cfg.free();
        c.text(&mut self.text, x + 2.0, y + 8.0, "Rozmieszczenie", &st(12.5, 640.0), FG2);
        let a = crate::theme::accent();
        for (i, (l, icon, on, act)) in [("Automatyczne", "layout-dashboard", !free, Act::Arrange(false)), ("Swobodne", "hand-finger", free, Act::Arrange(true))].into_iter().enumerate() {
            let by = y + 24.0 + i as f32 * 42.0;
            let hov = self.hit(x, by, w, 36.0, Hit::A(act));
            c.rrect(x, by, w, 36.0, 10.0, if on { a.alpha(0.20) } else { WHITE.alpha(if hov { 0.10 } else { 0.05 }) });
            stroke_rrect(c, x, by, w, 36.0, 10.0, if on { a.alpha(0.85) } else { HAIR });
            gl(c, &mut self.text, x + 20.0, by + 18.0, icon, 16.0, if on { FG } else { MUTED });
            c.text(&mut self.text, x + 38.0, by + 18.0, l, &st(13.0, if on { 640.0 } else { 540.0 }), if on { FG } else { FG2 });
        }
        let hint = if free { "Przeciągnij kartę lub zegar w dowolne miejsce. Linie pomagają wyrównać, Shift je wyłącza." } else { "Przeciągnij kartę, aby zmienić kolejność. Kliknij, aby otworzyć jej ustawienia." };
        let hs = st(12.0, 480.0);
        let mut hy = y + 24.0 + 84.0 + 12.0;
        for l in crate::gfx::wrap(&mut self.text, &crate::i18n::tr(hint), &hs, w - 4.0, 6) {
            if hy + 16.0 > y + h - 40.0 {
                break;
            }
            c.text(&mut self.text, x + 2.0, hy, &l, &hs, MUTED);
            hy += 17.0;
        }
        self.undo_buttons(c, x, y + h - 32.0);
        let bs = st(12.5, 560.0);
        let bw = self.text.width("Domyślne", &bs) + 24.0;
        if bw + 80.0 <= w {
            self.small(c, x + w - bw, y + h - 32.0, bw, "Domyślne", Act::DeskReset);
        }
    }
    pub fn small(&mut self, c: &mut Canvas, x: f32, y: f32, w: f32, l: &str, a: Act) {
        let hov = self.hit(x, y, w, 32.0, Hit::A(a));
        c.rrect(x, y, w, 32.0, 8.0, WHITE.alpha(if hov { 0.15 } else { 0.08 }));
        let s = st(12.5, 560.0);
        let tw = self.text.width(l, &s);
        c.text(&mut self.text, x + (w - tw) / 2.0, y + 16.0, l, &s, FG);
    }
    pub fn undo_buttons(&mut self, c: &mut Canvas, x: f32, y: f32) {
        for (i, (icon, on, act)) in [("arrow-back-up", !self.undo.is_empty(), Act::Undo), ("arrow-forward-up", !self.redo.is_empty(), Act::Redo)].into_iter().enumerate() {
            let bx = x + i as f32 * 38.0;
            let hov = on && self.hit(bx, y, 32.0, 32.0, Hit::A(act));
            c.rrect(bx, y, 32.0, 32.0, 8.0, WHITE.alpha(if hov { 0.15 } else if on { 0.08 } else { 0.03 }));
            gl(c, &mut self.text, bx + 16.0, y + 16.0, icon, 17.0, if on { FG } else { FAINT.alpha(0.5) });
        }
    }
    // one card, large, as it stands on the desktop
    fn card_preview(&mut self, c: &mut Canvas, key: &'static str, x: f32, y: f32, w: f32, h: f32) {
        let out = self.screen();
        let soft = self.backdrop(c, x, y, w, h, 12.0);
        self.dv.sync(&self.cfg, out, &mut self.text);
        let full = desklook::card_w(&self.cfg, key);
        let k = ((h - 30.0) / BENTO_H).min((w - 30.0) / full).min(1.0);
        let (rw, rh) = (full * k, BENTO_H * k);
        let (rx, ry) = ((x + (w - rw) / 2.0).round(), (y + (h - rh) / 2.0).round());
        let l = desklook::look(&self.cfg, key);
        if let (Some(sf), Body::Glass) = (&soft, l.body) {
            window(c, sf, (x, y, w, h), (rx, ry, rw, rh), l.radius * k);
        }
        if let Some(pm) = self.dv.pic(&mut self.text, key, full, k) {
            c.pm.draw_pixmap((rx - ROOM * k).round() as i32, (ry - ROOM * k).round() as i32, (*pm).as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
        stroke_rrect(c, x, y, w, h, 12.0, WHITE.alpha(0.16));
        if !self.undo.is_empty() || !self.redo.is_empty() {
            c.rrect(x + w - 86.0, y + 8.0, 78.0, 40.0, 11.0, Rgba(0.05, 0.07, 0.1, 0.72));
            self.undo_buttons(c, x + w - 82.0, y + 12.0);
        }
    }

    // ---- the ready looks: a small card and clock painted in each
    pub fn grid(cw: f32, min: f32, most: usize) -> (usize, f32) {
        let n = (((cw + 12.0) / (min + 12.0)).floor() as usize).clamp(2, most);
        (n, ((cw - 12.0 * (n as f32 - 1.0)) / n as f32).floor())
    }
    pub fn presets_block(&mut self, c: &mut Canvas, x0: f32, y: f32, cw: f32) -> f32 {
        let (n, tw) = Self::grid(cw, 136.0, 5);
        let th = (tw * 0.62).round();
        let now = desklook::preset_now(&self.cfg);
        let a = crate::theme::accent();
        for (i, (name, _)) in desklook::PRESETS.iter().enumerate() {
            let (tx, ty) = (x0 + (i % n) as f32 * (tw + 12.0), y + (i / n) as f32 * (th + 36.0));
            if ty > self.h || ty + th + 36.0 < 0.0 {
                continue;
            }
            let hov = self.hit(tx, ty, tw, th + 26.0, Hit::A(Act::Preset(i)));
            let on = now == Some(i);
            if on {
                stroke_rrect(c, tx - 3.0, ty - 3.0, tw + 6.0, th + 6.0, 13.0, a);
                stroke_rrect(c, tx - 2.0, ty - 2.0, tw + 4.0, th + 4.0, 12.0, a);
            }
            let soft = self.backdrop(c, tx, ty, tw, th, 10.0);
            self.preset_card(c, i, (tx, ty, tw, th), soft);
            stroke_rrect(c, tx, ty, tw, th, 10.0, WHITE.alpha(if hov { 0.6 } else { 0.14 }));
            let s = st(12.5, if on { 640.0 } else { 520.0 });
            let w = self.text.width(name, &s);
            c.text(&mut self.text, tx + (tw - w) / 2.0, ty + th + 15.0, name, &s, if on { FG } else { FG2 });
        }
        y + desklook::PRESETS.len().div_ceil(n) as f32 * (th + 36.0) + 2.0
    }
    fn preset_card(&mut self, c: &mut Canvas, i: usize, (x, y, w, h): (f32, f32, f32, f32), soft: Option<Rc<Pixmap>>) {
        let mut v = json!({});
        desklook::apply_preset(&mut v, i);
        let cfg = Cfg { v };
        let l = desklook::look(&cfg, "desk");
        // the clock
        let wt = desklook::level_of("clockw", &cfg.opt("desk", "clockw"));
        let cs = st(24.0, wt).spaced(-0.5).tnum().face(crate::text::clock_face(&cfg.s("desk", "clockf"), wt));
        let col = crate::desktop::clock_colour(&cfg.s("desk", "clockc"));
        let tw = self.text.width("9:41", &cs);
        c.text(&mut self.text, x + (w - tw) / 2.0, y + h * 0.2, "9:41", &cs, col);
        // the card: a title, a ring, three lines
        let (cx, cy, cw, ch) = (x + w * 0.16, y + h * 0.40, w * 0.68, h * 0.48);
        let small = Look { radius: l.radius * 0.42, ..l };
        if let (Some(sf), Body::Glass) = (&soft, l.body) {
            window(c, sf, (x, y, w, h), (cx, cy, cw, ch), small.radius);
        }
        desklook::with(small, || {
            use crate::desktop::rect;
            Desk::card_glass(c, cx, cy, cw, ch, Some((Rgba::hex("#6fdccf").alpha(0.2), 0.2, 0.15, 0.8)));
            let r = ch * 0.27;
            let (ox, oy) = (cx + ch * 0.5, cy + ch / 2.0);
            c.arc(ox, oy, r, 1.0, 3.5, desklook::ink(WHITE.alpha(0.16)));
            c.arc(ox, oy, r, 0.68, 3.5, desklook::acc());
            let lx = ox + r + 9.0;
            let lw = cx + cw - 10.0 - lx;
            rect(c, lx, oy - 11.0, lw * 0.7, 4.0, 2.0, FG);
            rect(c, lx, oy - 2.0, lw, 3.0, 1.5, MUTED);
            rect(c, lx, oy + 6.0, lw * 0.55, 3.0, 1.5, desklook::acc());
            Desk::card_rim(c, cx, cy, cw, ch);
        });
    }

    // ---- the saved arrangements: a sketch of each on the wallpaper
    pub fn sets_block(&mut self, c: &mut Canvas, x0: f32, y: f32, cw: f32) -> f32 {
        let (n, tw) = Self::grid(cw, 220.0, 4);
        let out = self.screen();
        let k = tw / out.0 as f32;
        let th = (out.1 as f32 * k).round();
        let sets = std::mem::take(&mut self.dv.sets);
        for (i, (name, cfg)) in sets.iter().enumerate() {
            let (tx, ty) = (x0 + (i % n) as f32 * (tw + 12.0), y + (i / n) as f32 * (th + 38.0));
            if ty > self.h || ty + th + 38.0 < 0.0 {
                continue;
            }
            let hov = self.hit(tx, ty, tw, th + 28.0, Hit::A(Act::SetLoad(name.clone())));
            self.backdrop(c, tx, ty, tw, th, 10.0);
            let l = desklook::layout(cfg, &mut self.text, out.0, out.1);
            if l.clock.2 > 0.0 {
                let col = crate::desktop::clock_colour(&cfg.s("desk", "clockc"));
                let cs = st((l.clock.3 * k * 0.62).clamp(8.0, 40.0), 640.0).face(crate::text::clock_face(&cfg.s("desk", "clockf"), 640.0));
                let w = self.text.width("9:41", &cs);
                c.text(&mut self.text, tx + (l.clock.0 + l.clock.2 / 2.0) * k - w / 2.0, ty + (l.clock.1 + l.clock.3 / 2.0) * k, "9:41", &cs, col);
            }
            for s in &l.cards {
                let lk = desklook::look(cfg, &s.k);
                let (rx, ry, rw, rh) = (tx + s.x * k, ty + s.y * k, s.w * k, BENTO_H * k);
                let base = lk.tone.unwrap_or(crate::theme::tone()).alpha(1.0);
                match lk.body {
                    Body::Glass => c.rrect(rx, ry, rw, rh, lk.radius * k, base.alpha((lk.bg + 0.2).min(0.9))),
                    Body::Solid => c.rrect(rx, ry, rw, rh, lk.radius * k, base.alpha(0.95)),
                    _ => stroke_rrect(c, rx, ry, rw, rh, lk.radius * k, WHITE.alpha(0.5)),
                }
                c.icon(&mut self.text, rx + rw / 2.0, ry + rh / 2.0, widget_icon(&s.k), (rh * 0.4).clamp(9.0, 20.0), if lk.dark { widget_color(&s.k) } else { widget_color(&s.k).mix(WHITE, 0.35) });
            }
            stroke_rrect(c, tx, ty, tw, th, 10.0, WHITE.alpha(if hov { 0.6 } else { 0.14 }));
            if self.set_ask.as_ref() == Some(name) {
                // sure? over the picture
                c.rrect(tx, ty, tw, th, 10.0, Rgba(0.03, 0.04, 0.06, 0.78));
                let s = st(13.0, 620.0);
                let w = self.text.width("Usunąć zestaw?", &s);
                c.text(&mut self.text, tx + (tw - w) / 2.0, ty + th / 2.0 - 20.0, "Usunąć zestaw?", &s, FG);
                self.hit(tx, ty, tw, th, Hit::Content);
                self.small(c, tx + tw / 2.0 - 78.0, ty + th / 2.0, 74.0, "Usuń", Act::SetDelete(name.clone()));
                self.small(c, tx + tw / 2.0 + 4.0, ty + th / 2.0, 74.0, "Zostaw", Act::SetAsk(None));
            } else {
                let (mx, my) = (tx + tw - 17.0, ty + 17.0);
                let on = self.hit(mx - 13.0, my - 13.0, 26.0, 26.0, Hit::A(Act::SetAsk(Some(name.clone()))));
                c.rrect(mx - 11.0, my - 11.0, 22.0, 22.0, 11.0, if on { crate::theme::DANGER } else { Rgba(0.05, 0.07, 0.1, 0.6) });
                c.icon(&mut self.text, mx, my, "trash", 12.0, WHITE);
            }
            let s = st(12.5, 560.0);
            let l = crate::bar::elide(&mut self.text, name, &s, tw - 8.0);
            let w = self.text.width(&l, &s);
            c.text(&mut self.text, tx + (tw - w) / 2.0, ty + th + 15.0, &l, &s, FG2);
        }
        let len = sets.len();
        self.dv.sets = sets;
        y + len.div_ceil(n) as f32 * (th + 38.0) + 2.0
    }
    // the field's "Zapisz" (Zestawy)
    pub fn save_button(&mut self, c: &mut Canvas, xr: f32, cy: f32) -> f32 {
        self.button(c, xr, cy, "Zapisz", Act::SetSave, Btn::Primary)
    }
    // a number with its slider: the value on the right
    pub fn num_ctl(&mut self, c: &mut Canvas, sl: Sl, v: f32, label: &str, xr: f32, cy: f32, cw: f32) {
        right_text(c, &mut self.text, xr, cy, label, &st(12.5, 560.0).tnum(), FG2);
        let tw = (cw * 0.36).clamp(120.0, 300.0);
        let tx = xr - 62.0 - tw;
        let a = crate::theme::accent();
        // the colour sliders show what they lead to
        if let Sl::Hsl(i) = sl {
            if let Some(p) = rrect_path(tx - 4.0, cy - 5.0, tw + 8.0, 10.0, 5.0) {
                let stops: Vec<(f32, Rgba)> = (0..=6)
                    .map(|j| {
                        let f = j as f32 / 6.0;
                        let mut h = self.hsl;
                        h[i as usize] = f.min(0.999);
                        if i == 0 {
                            (h[1], h[2]) = (0.85, 0.6);
                        }
                        (f, from_hsl(h))
                    })
                    .collect();
                crate::desktop::fill_lin(c, &p, (tx, cy), (tx + tw, cy), &stops);
            }
        } else {
            c.rrect(tx, cy - 2.0, tw, 4.0, 2.0, WHITE.alpha(0.16));
            c.rrect(tx, cy - 2.0, (tw * v).max(4.0), 4.0, 2.0, a);
        }
        let kx = tx + tw * v;
        crate::glass::shadow(c, kx - 9.0, cy - 8.0, 18.0, 18.0, 9.0, 4.0, 0.0, Rgba(0.0, 0.0, 0.0, 0.35));
        c.rrect(kx - 9.0, cy - 9.0, 18.0, 18.0, 9.0, WHITE);
        self.hit(tx - 9.0, cy - 14.0, tw + 18.0, 28.0, Hit::Slider(sl, tx, tw));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsl_and_back() {
        for h in ["#7db7ff", "#ff0000", "#10141c", "#ffffff", "#000000", "#9be08a", "#b79bff"] {
            assert_eq!(hex_of(from_hsl(to_hsl(Rgba::hex(h)))), h);
        }
    }
    #[test]
    fn shrinking_keeps_the_mean() {
        let mut p = Pixmap::new(90, 60).unwrap();
        p.fill(tiny_skia::Color::from_rgba8(200, 100, 50, 255));
        for k in [0.278, 0.5, 0.71, 1.0] {
            let s = shrink(&p, k);
            let m = s.pixels()[(s.width() * (s.height() / 2) + s.width() / 2) as usize];
            assert!((m.red() as i32 - 200).abs() <= 1 && (m.green() as i32 - 100).abs() <= 1 && m.alpha() >= 254, "{k} {m:?}");
        }
    }
}
