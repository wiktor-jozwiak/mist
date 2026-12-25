// Dock (Dock.qml 1:1): light liquid-glass slab, radius 22, 46 px tiles, padding 8, gap 8;
// [Start] | pinned + running (grouped per app) | [Kosz]. Shown on the bare desktop; when windows are
// open it slides away and comes back from a 2 px strip at the bottom edge. Hover lifts a tile and shows
// its name in a glass pill; a dot marks running apps, a badge counts their windows. Dragging a tile reorders.
use crate::anim::{Anim, Ease};
use crate::apps::{Apps, Icons};
use crate::gfx::{Canvas, Rgba};
use crate::glass::Glass;
use crate::sys::{Client, Hypr};
use crate::text::{Style, Text};
use crate::theme::*;
use std::collections::HashMap;
use std::rc::Rc;

pub const SIZE: f32 = 46.0;
pub const PAD: f32 = 8.0;
pub const GAP: f32 = 8.0;
pub const WIN_H: u32 = 62 + 46 + 30;

#[derive(Clone)]
pub struct App {
    pub key: String,          // entry id (or the class when there is no entry)
    pub name: String,
    pub icon: String,
    pub exec: String,
    pub pinned: bool,
    pub wins: Vec<Client>,
}
impl App {
    // a window of it does not answer the compositor's ping
    pub fn hung(&self) -> bool {
        self.wins.iter().any(|w| w.hung)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Slot {
    Start,
    App(String),
    Trash,
    Sep,
}

/// A left press on an app tile; it turns into a drag once the pointer has moved DRAG_MIN away
pub struct Drag {
    key: String,
    from: (f32, f32), // where it was pressed
    grab: f32,        // pointer x inside the tile
    x: f32,           // pointer x now
    pub on: bool,
}
const DRAG_MIN: f32 = 6.0;
const STEP: f32 = SIZE + GAP;
const FIRST_APP: usize = 2; // slots before the apps: Start, Sep

pub struct Dock {
    pub pins: Vec<String>,
    pub apps: Vec<App>,
    pub slots: Vec<Slot>,
    pub hovered: bool,          // pointer on the dock (or the edge reveal fired)
    pub menu_open: bool,
    pub start_open: bool,
    pub bare: bool,
    pub y: Anim,                // slab top inside the window
    pub hover_slot: Option<usize>,
    pub pressed_slot: Option<usize>,
    pub lift: HashMap<String, (Anim, Anim)>, // per slot key: scale, translate y
    pub label: HashMap<String, Anim>,        // label pill opacity
    pub drag: Option<Drag>,
    shift: HashMap<String, Anim>,            // x offset of a tile from its slot (a drag makes room, a drop settles)
    tiles: HashMap<String, Option<Rc<Tile>>>,
    /// tells the shell that mistd has drawn a tile
    pub tx: Option<calloop::channel::Sender<crate::sys::Msg>>,
    pub asked: std::collections::HashSet<String>,
    glass_cache: Option<(u32, Canvas)>,
    label_cache: HashMap<String, Canvas>, // label pills (glass + text), by text: drawn every hover frame

}

pub struct Tile {
    img: tiny_skia::Pixmap,    // 92 px (sourceSize 2x)
    shadow: tiny_skia::Pixmap, // blurred alpha, same size + margin
    // both scaled to SIZE once: a tile at rest is a plain blit, only a hovered / pressed one is resampled
    rest: tiny_skia::Pixmap,
    rest_shadow: tiny_skia::Pixmap,
}
const SH_M: i32 = 12;

pub fn slot_key(s: &Slot) -> String {
    match s {
        Slot::Start => "@start".into(),
        Slot::Trash => "@trash".into(),
        Slot::App(k) => k.clone(),
        Slot::Sep => String::new(),
    }
}

impl Dock {
    pub fn new() -> Dock {
        let mut d = Dock { pins: Vec::new(), apps: Vec::new(), slots: Vec::new(), hovered: false, menu_open: false, start_open: false, bare: true, y: Anim::new(68.0), hover_slot: None, pressed_slot: None, lift: HashMap::new(), label: HashMap::new(), drag: None, shift: HashMap::new(), tiles: HashMap::new(), asked: Default::default(), tx: None, glass_cache: None, label_cache: HashMap::new() };
        d.load_pins();
        d
    }
    pub fn conf_path() -> String {
        format!("{}/.config/mist/apps.json", std::env::var("HOME").unwrap_or_default())
    }
    pub fn load_pins(&mut self) {
        let v: serde_json::Value = std::fs::read_to_string(Self::conf_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        self.pins = v["dock"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    }
    pub fn save_pins(&self, pins: &[String]) {
        let p = Self::conf_path();
        let mut v: serde_json::Value = std::fs::read_to_string(&p).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(serde_json::json!({}));
        v["dock"] = serde_json::json!(pins);
        let _ = std::fs::write(&p, serde_json::to_string_pretty(&v).unwrap_or_default());
    }
    pub fn shown(&self) -> bool {
        self.bare || self.hovered || self.menu_open || self.start_open || self.dragging()
    }

    // Dock.items: pinned apps in order (with their windows), then the other running apps
    pub fn rebuild(&mut self, h: &Hypr, apps: &Apps) {
        let mut groups: Vec<(String, Option<usize>, Vec<Client>)> = Vec::new();
        for c in &h.clients {
            let e = apps.lookup(&c.class).map(|e| apps.entries.iter().position(|x| x.id == e.id).unwrap());
            let key = e.map(|i| apps.entries[i].id.clone()).unwrap_or(c.class.clone());
            match groups.iter_mut().find(|g| g.0 == key) {
                Some(g) => g.2.push(c.clone()),
                None => groups.push((key, e, vec![c.clone()])),
            }
        }
        // the compositor lists clients in stacking order (focus / minimize reshuffle it): apps and their
        // windows keep the place they had in the dock, new ones go last (Windows taskbar)
        let old_pos = |k: &str| self.apps.iter().position(|a| a.key == k).unwrap_or(usize::MAX);
        groups.sort_by_key(|g| old_pos(&g.0));
        let old_wins: Vec<String> = self.apps.iter().flat_map(|a| a.wins.iter().map(|w| w.address.clone())).collect();
        for g in &mut groups {
            g.2.sort_by_key(|c| old_wins.iter().position(|a| *a == c.address).unwrap_or(usize::MAX));
        }
        let mut out: Vec<App> = Vec::new();
        for id in &self.pins {
            let Some(e) = apps.lookup(id) else { continue };
            if out.iter().any(|a| a.key == e.id) {
                continue;
            }
            let wins = groups.iter().find(|g| g.0 == e.id).map(|g| g.2.clone()).unwrap_or_default();
            out.push(App { key: e.id.clone(), name: e.name.clone(), icon: e.icon.clone(), exec: e.exec.clone(), pinned: true, wins });
        }
        for (key, e, wins) in groups {
            if out.iter().any(|a| a.key == key) {
                continue;
            }
            let (name, icon, exec) = e.map(|i| (apps.entries[i].name.clone(), apps.entries[i].icon.clone(), apps.entries[i].exec.clone())).unwrap_or((key.clone(), key.clone(), String::new()));
            out.push(App { key, name, icon, exec, pinned: false, wins });
        }
        self.apps = out;
        let mut s = vec![Slot::Start, Slot::Sep];
        s.extend(self.apps.iter().map(|a| Slot::App(a.key.clone())));
        s.push(Slot::Sep);
        s.push(Slot::Trash);
        self.slots = s;
        self.glass_cache = None;
        // the dragged app closed: nothing to drop
        if self.drag.as_ref().is_some_and(|g| self.app(&g.key).is_none()) {
            self.drag = None;
        }
        self.update_shift();
    }

    // ---------------------------------------------------------------- drag to reorder
    pub fn dragging(&self) -> bool {
        self.drag.as_ref().is_some_and(|g| g.on)
    }
    pub fn drag_press(&mut self, ww: f32, x: f32, y: f32) {
        self.drag = self.slot_at(ww, x, y).and_then(|i| match &self.slots[i] {
            Slot::App(k) => Some(Drag { key: k.clone(), from: (x, y), grab: x - self.slot_x(ww)[i], x, on: false }),
            _ => None,
        });
    }
    /// The pointer moved with the button down; true while a tile is being dragged
    pub fn drag_move(&mut self, x: f32, y: f32) -> bool {
        let Some(g) = &mut self.drag else { return false };
        g.x = x;
        g.on = g.on || (x - g.from.0).hypot(y - g.from.1) >= DRAG_MIN;
        if !g.on {
            return false;
        }
        self.pressed_slot = None;
        self.hover_slot = self.drag_slot();
        self.update_shift();
        true
    }
    pub fn drag_cancel(&mut self) {
        self.drag = None;
        self.update_shift();
    }
    fn drag_slot(&self) -> Option<usize> {
        let g = self.drag.as_ref()?;
        self.slots.iter().position(|s| matches!(s, Slot::App(k) if *k == g.key))
    }
    // x of the dragged tile: under the pointer, within the row of apps
    fn drag_x(&self, xs: &[f32]) -> Option<f32> {
        let g = self.drag.as_ref().filter(|g| g.on)?;
        let first = *xs.get(FIRST_APP)?;
        Some((g.x - g.grab).clamp(first, first + STEP * self.apps.len().saturating_sub(1) as f32))
    }
    // the dragged app's place now and the one it would drop into. Pinned apps stay first: a pinned one moves among
    // them, a running one dropped between them gets pinned there (one with no desktop entry cannot be)
    fn drag_places(&self) -> Option<(usize, usize)> {
        let g = self.drag.as_ref().filter(|g| g.on)?;
        let from = self.apps.iter().position(|a| a.key == g.key)?;
        let moved = ((g.x - g.from.0) / STEP).round() as i32;
        let pinned = self.apps.iter().filter(|a| a.pinned).count() as i32;
        let last = self.apps.len() as i32 - 1;
        let (lo, hi) = match &self.apps[from] {
            a if a.pinned => (0, pinned - 1),
            a if a.exec.is_empty() => (pinned, last),
            _ => (0, last),
        };
        Some((from, (from as i32 + moved).clamp(lo, hi) as usize))
    }
    // the other tiles make room for the dragged one
    fn update_shift(&mut self) {
        let places = self.drag_places();
        let shift = &mut self.shift;
        shift.retain(|k, _| self.apps.iter().any(|a| a.key == *k));
        for (i, a) in self.apps.iter().enumerate() {
            let to = match places {
                Some((from, to)) if i > from && i <= to => -STEP,
                Some((from, to)) if i < from && i >= to => STEP,
                _ => 0.0,
            };
            if to != 0.0 || shift.contains_key(&a.key) {
                shift.entry(a.key.clone()).or_insert(Anim::new(0.0)).set(to, 160.0, Ease::OutCubic);
            }
        }
    }
    /// The button is up: the new order, every tile glides from where it is drawn into its slot. None = it was no
    /// drag (a click); Some(true) = the pins changed (save them).
    pub fn drag_drop(&mut self, ww: f32, apps: &Apps) -> Option<bool> {
        if !self.dragging() {
            self.drag = None;
            return None;
        }
        let xs = self.slot_x(ww);
        let places = self.drag_places();
        let held = self.drag_x(&xs);
        self.drag = None;
        let (Some((from, to)), Some(held)) = (places, held) else { return Some(false) };
        let mut drawn: Vec<f32> = self.apps.iter().enumerate().map(|(i, a)| xs[FIRST_APP + i] + self.shift.get(&a.key).map(|s| s.value()).unwrap_or(0.0)).collect();
        drawn[from] = held;
        let mut app = self.apps.remove(from);
        let x = drawn.remove(from);
        drawn.insert(to, x);
        let was_pinned = app.pinned;
        app.pinned = was_pinned || self.apps.get(to).is_some_and(|a| a.pinned);
        let changed = app.pinned && (from != to || !was_pinned);
        let key = app.key.clone();
        self.apps.insert(to, app);
        if changed {
            self.move_pin(&key, to, apps);
        }
        for (i, a) in self.apps.iter().enumerate() {
            self.slots[FIRST_APP + i] = Slot::App(a.key.clone());
            let mut s = Anim::new(drawn[i] - xs[FIRST_APP + i]);
            s.set(0.0, 160.0, Ease::OutCubic);
            self.shift.insert(a.key.clone(), s);
        }
        Some(changed)
    }
    // self.pins after the app moved to place `to`; pins of apps that are not installed now keep theirs
    fn move_pin(&mut self, key: &str, to: usize, apps: &Apps) {
        let id = |p: &String| apps.lookup(p).map(|e| e.id.clone()).unwrap_or_default();
        let raw = self.pins.iter().find(|p| id(p) == key).cloned().unwrap_or(key.to_string());
        self.pins.retain(|p| id(p) != key);
        let place = |k: &str| self.pins.iter().position(|p| id(p) == k);
        let next = self.apps.get(to + 1).filter(|a| a.pinned).and_then(|a| place(&a.key));
        let prev = to.checked_sub(1).and_then(|i| place(&self.apps[i].key)).map(|i| i + 1);
        let at = next.or(prev).unwrap_or(self.pins.len());
        self.pins.insert(at, raw);
    }

    pub fn slab_w(&self) -> f32 {
        let w: f32 = self.slots.iter().map(|s| if *s == Slot::Sep { 1.0 } else { SIZE }).sum();
        w + GAP * (self.slots.len().saturating_sub(1)) as f32 + 2.0 * PAD
    }
    pub fn win_w(&self) -> u32 {
        (self.slab_w() + 88.0).ceil() as u32
    }
    // x of each slot inside the window
    pub fn slot_x(&self, win_w: f32) -> Vec<f32> {
        let mut x = (win_w - self.slab_w()) / 2.0 + PAD;
        self.slots.iter().map(|s| {
            let v = x;
            x += if *s == Slot::Sep { 1.0 } else { SIZE } + GAP;
            v
        }).collect()
    }
    pub fn app(&self, key: &str) -> Option<&App> {
        self.apps.iter().find(|a| a.key == key)
    }
    pub fn label_of(&self, s: &Slot) -> String {
        match s {
            Slot::Start => "Start".into(),
            Slot::Trash => "Kosz".into(),
            Slot::Sep => String::new(),
            Slot::App(k) => self.app(k).map(|a| {
                let n = if a.wins.len() == 1 && !a.pinned { a.wins[0].title.clone() } else { a.name.clone() };
                if a.hung() { format!("{n} — nie odpowiada") } else { n }
            }).unwrap_or_default(),
        }
    }
    pub fn icon_of(&self, s: &Slot) -> String {
        match s {
            Slot::App(k) => self.app(k).map(|a| if a.icon.is_empty() { a.key.clone() } else { a.icon.clone() }).unwrap_or_default(),
            other => slot_key(other),
        }
    }

    pub fn animating(&self) -> bool {
        self.y.running() || self.lift.values().any(|(a, b)| a.running() || b.running()) || self.label.values().any(|a| a.running()) || self.shift.values().any(|a| a.running())
    }

    // hover / press: scale 1.07 / 0.96, lift -3 / -1 (200 ms OutCubic); label opacity (140 ms)
    pub fn update_lift(&mut self) {
        let dragging = self.dragging();
        for (i, s) in self.slots.iter().enumerate() {
            if *s == Slot::Sep {
                continue;
            }
            let k = slot_key(s);
            let hov = self.hover_slot == Some(i);
            let pr = self.pressed_slot == Some(i);
            let e = self.lift.entry(k.clone()).or_insert((Anim::new(1.0), Anim::new(0.0)));
            e.0.set(if pr { 0.96 } else if hov { 1.07 } else { 1.0 }, 200.0, Ease::OutCubic);
            e.1.set(if pr { -1.0 } else if hov { -3.0 } else { 0.0 }, 200.0, Ease::OutCubic);
            let l = self.label.entry(k).or_insert(Anim::new(0.0));
            l.set(if hov && !self.menu_open && !dragging { 1.0 } else { 0.0 }, 140.0, Ease::Linear);
        }
    }
    pub fn update_y(&mut self) {
        let to = if self.shown() { WIN_H as f32 - (SIZE + 2.0 * PAD) - 8.0 } else { WIN_H as f32 + 4.0 };
        self.y.set(to, 240.0, Ease::OutCubic);
    }

    fn tile(&mut self, name: &str, icons: &mut Icons) -> Option<Rc<Tile>> {
        if let Some(t) = self.tiles.get(name) {
            return t.clone();
        }
        let key: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || "._@-".contains(c) { c } else { '_' }).collect();
        let path = format!("{}/.cache/mist/tiles/{}.png", std::env::var("HOME").unwrap_or_default(), key);
        let from_file = tiny_skia::Pixmap::load_png(&path).ok().map(|p| scale_to(&p, 92));
        let cached = from_file.is_some();
        let img = from_file.or_else(|| {
            // no tile yet: ask mistd once, show the theme icon meanwhile (IconImage, margins 2)
            if !name.starts_with('@') && self.asked.insert(name.to_string()) {
                let bin = crate::paths::mistd();
                if let Ok(mut ch) = std::process::Command::new(bin).args(["tiles", name]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() {
                    // done: the dock is drawn again with it (and the process does not stay as a zombie)
                    let tx = self.tx.clone();
                    let _ = std::thread::Builder::new().name("tile".into()).stack_size(64 * 1024).spawn(move || {
                        let _ = ch.wait();
                        if let Some(tx) = tx {
                            let _ = tx.send(crate::sys::Msg::Tile);
                        }
                    });
                }
            }
            let im = icons.image(if name.starts_with('@') { "application-x-executable" } else { name }, 84).or_else(|| icons.image("application-x-executable", 84))?;
            let mut pm = tiny_skia::Pixmap::new(92, 92)?;
            let src = tiny_skia::Pixmap::from_vec(im.rgba.clone(), tiny_skia::IntSize::from_wh(im.w, im.h)?)?;
            pm.draw_pixmap(4, 4, src.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
            Some(pm)
        });
        let t = img.map(|img| {
            let shadow = drop_shadow(&img);
            let k = SIZE / 92.0;
            let rest = scaled(&img, k, tiny_skia::FilterQuality::Bicubic);
            let rest_shadow = scaled(&shadow, k, tiny_skia::FilterQuality::Bilinear);
            Rc::new(Tile { img, shadow, rest, rest_shadow })
        });
        // only a tile read from the file is kept: the theme-icon stand-in is looked up again next time, even when
        // mistd wrote the file while it was being drawn (that race kept the small stand-in for the whole session)
        if t.is_some() && cached || name.starts_with('@') {
            self.tiles.insert(name.to_string(), t.clone());
        }
        t
    }
    pub fn forget_tiles(&mut self) {
        self.tiles.clear();
    }

    pub fn draw(&mut self, c: &mut Canvas, t: &mut Text, icons: &mut Icons) {
        c.clear();
        let ww = c.w();
        let slab_w = self.slab_w();
        let slab_h = SIZE + 2.0 * PAD;
        let sx = (ww - slab_w) / 2.0;
        let sy = self.y.value();
        // glass slab (cached: it only changes with its width)
        let gw = (slab_w + 80.0).ceil() as u32;
        let gh = (slab_h + 80.0).ceil() as u32;
        if self.glass_cache.as_ref().map(|g| g.0 != gw).unwrap_or(true) {
            let mut gc = Canvas::new(gw, gh);
            Glass { radius: 22.0, tone: Rgba::rgb8(96, 104, 126, 1.0), tint: 0.30, shine: 1.4, shadow_opacity: 0.30, ..Default::default() }.paint(&mut gc, 40.0, 40.0 - 0.0, slab_w, slab_h);
            self.glass_cache = Some((gw, gc));
        }
        if let Some((_, gc)) = &self.glass_cache {
            c.pm.draw_pixmap((sx - 40.0).round() as i32, (sy - 40.0).round() as i32, gc.pm.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
        }
        let mut xs = self.slot_x(ww);
        let slots = self.slots.clone();
        let held = self.drag_x(&xs);
        let held_slot = held.and_then(|_| self.drag_slot());
        for (i, s) in slots.iter().enumerate() {
            if let Slot::App(k) = s {
                xs[i] += self.shift.get(k).map(|a| a.value()).unwrap_or(0.0);
            }
        }
        if let (Some(i), Some(x)) = (held_slot, held) {
            xs[i] = x;
        }
        let iy = sy + PAD;
        // the dragged tile last, over the others
        let order = (0..slots.len()).filter(|i| Some(*i) != held_slot).chain(held_slot);
        for i in order {
            let s = &slots[i];
            let x = xs[i];
            if *s == Slot::Sep {
                c.rrect(x, iy + SIZE * 0.2, 1.0, SIZE * 0.6, 0.0, Rgba(1.0, 1.0, 1.0, 0.18));
                continue;
            }
            let k = slot_key(s);
            let (sc, ty) = self.lift.get(&k).map(|(a, b)| (a.value(), b.value())).unwrap_or((1.0, 0.0));
            let name = self.icon_of(s);
            if let Some(tile) = self.tile(&name, icons) {
                // scale about the tile centre, then lift
                let k2 = SIZE / 92.0 * sc;
                let cx = x + SIZE / 2.0;
                let cy = iy + SIZE / 2.0 + ty;
                let ox = cx - 46.0 * k2;
                let oy = cy - 46.0 * k2;
                if (sc - 1.0).abs() < 1e-3 {
                    let (bx, by) = (ox.round() as i32, oy.round() as i32);
                    let m = (SH_M as f32 * k2).round() as i32;
                    c.pm.draw_pixmap(bx - m, by - m + 3, tile.rest_shadow.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
                    c.pm.draw_pixmap(bx, by, tile.rest.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
                } else {
                    let sp = tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
                    c.pm.draw_pixmap(0, 0, tile.shadow.as_ref(), &sp, tiny_skia::Transform::from_row(k2, 0.0, 0.0, k2, ox - SH_M as f32 * k2, oy - SH_M as f32 * k2 + 3.0), None);
                    let ip = tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bicubic, ..Default::default() };
                    c.pm.draw_pixmap(0, 0, tile.img.as_ref(), &ip, tiny_skia::Transform::from_row(k2, 0.0, 0.0, k2, ox, oy), None);
                }
            }
            if let Slot::App(key) = s {
                if let Some(a) = self.app(key) {
                    if !a.wins.is_empty() {
                        let focused = a.wins.iter().any(|w| w.focus == 0);
                        let dot = if a.hung() { DANGER } else { Rgba(1.0, 1.0, 1.0, if focused { 0.9 } else { 0.6 }) };
                        c.rrect(x + SIZE / 2.0 - 2.0, iy + SIZE + PAD / 2.0 - 2.0, 4.0, 4.0, 2.0, dot);
                    }
                    // not responding: a red "!" badge top left (the window count keeps the right corner)
                    if a.hung() {
                        let st = Style::ui(11.0, 700.0);
                        let bx = x - 4.0;
                        c.rrect(bx, iy - 4.0, 16.0, 16.0, 8.0, DANGER);
                        let tw = t.width("!", &st);
                        c.text(t, bx + (16.0 - tw) / 2.0, iy + 4.0, "!", &st, Rgba(1.0, 1.0, 1.0, 1.0));
                    }
                    if a.wins.len() > 1 {
                        let txt = a.wins.len().to_string();
                        let st = Style::ui(10.0, 600.0);
                        let bw = (t.width(&txt, &st) + 9.0).max(16.0);
                        let bx = x + SIZE - bw * 0.75;
                        c.rrect(bx, iy + SIZE - 20.0, bw, 16.0, 8.0, Rgba::rgb8(58, 64, 78, 0.95));
                        let tw = t.width(&txt, &st);
                        c.text(t, bx + (bw - tw) / 2.0, iy + SIZE - 12.0, &txt, &st, Rgba(1.0, 1.0, 1.0, 1.0));
                    }
                }
            }
        }
        // label pills on top
        for (i, s) in slots.iter().enumerate() {
            if *s == Slot::Sep {
                continue;
            }
            let op = self.label.get(&slot_key(s)).map(|a| a.value()).unwrap_or(0.0);
            if op <= 0.01 {
                continue;
            }
            let txt = self.label_of(s);
            let st = Style::ui(12.0, 500.0);
            let tw = t.width(&txt, &st);
            let pw = (tw + 20.0).min(260.0);
            let px = xs[i] + SIZE / 2.0 - pw / 2.0;
            let py = iy - PAD - 26.0 - 10.0;
            if !self.label_cache.contains_key(&txt) {
                if self.label_cache.len() > 32 {
                    self.label_cache.clear();
                }
                let mut pc = Canvas::new((pw + 80.0) as u32, 26 + 80);
                Glass { radius: 10.0, tint: 0.86, shadow_opacity: 0.25, ..Default::default() }.paint(&mut pc, 40.0, 40.0, pw, 26.0);
                let label = crate::bar::elide(t, &txt, &st, pw - 20.0);
                let lw = t.width(&label, &st);
                pc.text(t, 40.0 + (pw - lw) / 2.0, 40.0 + 13.0, &label, &st, T1);
                self.label_cache.insert(txt.clone(), pc);
            }
            let pc = &self.label_cache[&txt];
            let paint = tiny_skia::PixmapPaint { opacity: op, ..Default::default() };
            c.pm.draw_pixmap((px - 40.0).round() as i32, (py - 40.0).round() as i32, pc.pm.as_ref(), &paint, tiny_skia::Transform::identity(), None);
        }
    }

    // slot under x (window coordinates), only over the slab
    pub fn slot_at(&self, ww: f32, x: f32, y: f32) -> Option<usize> {
        let sy = self.y.value();
        if y < sy - 6.0 || y > sy + SIZE + 2.0 * PAD + 14.0 {
            return None;
        }
        let xs = self.slot_x(ww);
        self.slots.iter().enumerate().position(|(i, s)| *s != Slot::Sep && x >= xs[i] && x < xs[i] + SIZE)
    }
}

fn scaled(p: &tiny_skia::Pixmap, k: f32, quality: tiny_skia::FilterQuality) -> tiny_skia::Pixmap {
    let (w, h) = (((p.width() as f32) * k).ceil() as u32, ((p.height() as f32) * k).ceil() as u32);
    let mut o = tiny_skia::Pixmap::new(w.max(1), h.max(1)).unwrap();
    o.draw_pixmap(0, 0, p.as_ref(), &tiny_skia::PixmapPaint { quality, ..Default::default() }, tiny_skia::Transform::from_scale(k, k), None);
    o
}

fn scale_to(p: &tiny_skia::Pixmap, size: u32) -> tiny_skia::Pixmap {
    if p.width() == size && p.height() == size {
        return p.clone();
    }
    let mut o = tiny_skia::Pixmap::new(size, size).unwrap();
    let k = size as f32 / p.width().max(p.height()) as f32;
    o.draw_pixmap(0, 0, p.as_ref(), &tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bicubic, ..Default::default() }, tiny_skia::Transform::from_scale(k, k), None);
    o
}

// MultiEffect shadow (blur 0.5 of blurMax 32, colour rgba(2,5,10,.45)): the tile's alpha, blurred
fn drop_shadow(img: &tiny_skia::Pixmap) -> tiny_skia::Pixmap {
    let (w, h) = (img.width() as i32 + 2 * SH_M, img.height() as i32 + 2 * SH_M);
    let mut a = vec![0f32; (w * h) as usize];
    for y in 0..img.height() as i32 {
        for x in 0..img.width() as i32 {
            a[((y + SH_M) * w + x + SH_M) as usize] = img.data()[((y * img.width() as i32 + x) * 4 + 3) as usize] as f32 / 255.0;
        }
    }
    // three box blurs ~ gaussian (radius in the 92 px tile: 2x the 46 px one)
    for _ in 0..3 {
        box_blur(&mut a, w, h, 5);
    }
    let mut o = tiny_skia::Pixmap::new(w as u32, h as u32).unwrap();
    let col = (2.0f32, 5.0f32, 10.0f32);
    for (i, px) in o.data_mut().chunks_exact_mut(4).enumerate() {
        let al = a[i] * 0.45;
        px[0] = (col.0 * al) as u8;
        px[1] = (col.1 * al) as u8;
        px[2] = (col.2 * al) as u8;
        px[3] = (al * 255.0) as u8;
    }
    o
}
fn box_blur(a: &mut [f32], w: i32, h: i32, r: i32) {
    let mut t = vec![0f32; a.len()];
    let n = (2 * r + 1) as f32;
    for y in 0..h {
        let mut s = 0.0;
        for x in -r..=r {
            s += a[(y * w + x.clamp(0, w - 1)) as usize];
        }
        for x in 0..w {
            t[(y * w + x) as usize] = s / n;
            s += a[(y * w + (x + r + 1).min(w - 1)) as usize] - a[(y * w + (x - r).max(0)) as usize];
        }
    }
    for x in 0..w {
        let mut s = 0.0;
        for y in -r..=r {
            s += t[(y.clamp(0, h - 1) * w + x) as usize];
        }
        for y in 0..h {
            a[(y * w + x) as usize] = s / n;
            s += t[((y + r + 1).min(h - 1) * w + x) as usize] - t[((y - r).max(0) * w + x) as usize];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cl(addr: &str, class: &str) -> Client {
        Client { address: addr.into(), class: class.into(), ..Default::default() }
    }

    #[test]
    fn hung_label() {
        let mut d = Dock::new();
        let mut w = cl("0x1", "kitty");
        w.title = "~".into();
        d.apps = vec![App { key: "kitty".into(), name: "kitty".into(), icon: String::new(), exec: String::new(), pinned: true, wins: vec![w.clone()] }];
        assert_eq!(d.label_of(&Slot::App("kitty".into())), "kitty");
        w.hung = true;
        d.apps[0].wins = vec![w];
        assert!(d.apps[0].hung());
        assert_eq!(d.label_of(&Slot::App("kitty".into())), "kitty — nie odpowiada");
    }

    #[test]
    fn running_apps_keep_their_place() {
        let apps = Apps { entries: Vec::new(), lang: "en" };
        let mut d = Dock::new();
        d.pins.clear();
        let order = |d: &Dock| d.apps.iter().map(|a| a.key.clone()).collect::<Vec<_>>();
        d.rebuild(&Hypr { clients: vec![cl("1", "a"), cl("2", "b"), cl("3", "c")], ..Default::default() }, &apps);
        assert_eq!(order(&d), ["a", "b", "c"]);
        // focus / minimize reorder the compositor's list, a new app appears
        d.rebuild(&Hypr { clients: vec![cl("3", "c"), cl("4", "d"), cl("1", "a"), cl("2", "b")], ..Default::default() }, &apps);
        assert_eq!(order(&d), ["a", "b", "c", "d"]);
        d.rebuild(&Hypr { clients: vec![cl("5", "a"), cl("2", "b"), cl("1", "a")], ..Default::default() }, &apps);
        assert_eq!(order(&d), ["a", "b"]);
        assert_eq!(d.apps[0].wins.iter().map(|w| w.address.as_str()).collect::<Vec<_>>(), ["1", "5"]);
    }

    fn entry(id: &str) -> crate::apps::Entry {
        crate::apps::Entry { id: id.into(), name: id.into(), exec: id.into(), ..Default::default() }
    }
    // pins a, gone (not installed), b, c; running d (installed) and x (no desktop entry)
    fn drag_dock() -> (Dock, Apps) {
        let apps = Apps { entries: ["a", "b", "c", "d"].iter().map(|i| entry(i)).collect(), lang: "en" };
        let mut d = Dock::new();
        d.pins = ["a", "gone", "b", "c"].map(String::from).to_vec();
        d.rebuild(&Hypr { clients: vec![cl("1", "d"), cl("2", "x")], ..Default::default() }, &apps);
        d.y = Anim::new(68.0);
        (d, apps)
    }
    // press app `from`, move by `dx`, release: what drag_drop said, the order, the pins
    fn drag(from: usize, dx: f32) -> (Option<bool>, String, String) {
        let (mut d, apps) = drag_dock();
        let ww = d.win_w() as f32;
        let x = d.slot_x(ww)[FIRST_APP + from] + 20.0;
        d.drag_press(ww, x, 100.0);
        d.drag_move(x + dx, 100.0);
        let r = d.drag_drop(ww, &apps);
        let order = |d: &Dock| d.apps.iter().map(|a| a.key.as_str()).collect::<Vec<_>>().join(" ");
        let now = order(&d);
        // a rebuild (a window opened, a focus change) keeps it
        d.rebuild(&Hypr { clients: vec![cl("2", "x"), cl("1", "d")], ..Default::default() }, &apps);
        assert_eq!(order(&d), now);
        (r, now, d.pins.join(" "))
    }

    #[test]
    fn drag_reorders() {
        let t = |r, o: &str, p: &str| (r, o.to_string(), p.to_string());
        // a click with a shaky hand is no drag
        assert_eq!(drag(0, 4.0), t(None, "a b c d x", "a gone b c"));
        assert_eq!(drag(0, 20.0), t(Some(false), "a b c d x", "a gone b c"));
        assert_eq!(drag(0, STEP), t(Some(true), "b a c d x", "gone b a c"));
        assert_eq!(drag(2, -2.0 * STEP), t(Some(true), "c a b d x", "c a gone b"));
        // a pinned app stops at the last pin
        assert_eq!(drag(0, 9.0 * STEP), t(Some(true), "b c a d x", "gone b c a"));
        // running apps: among themselves no pin; between the pins one is pinned, unless it has no entry
        assert_eq!(drag(3, STEP), t(Some(false), "a b c x d", "a gone b c"));
        assert_eq!(drag(3, -STEP), t(Some(true), "a b d c x", "a gone b d c"));
        assert_eq!(drag(4, -9.0 * STEP), t(Some(false), "a b c x d", "a gone b c"));
    }

    #[test]
    fn dragged_app_closes() {
        let (mut d, apps) = drag_dock();
        let ww = d.win_w() as f32;
        let x = d.slot_x(ww)[FIRST_APP + 3] + 20.0;
        d.drag_press(ww, x, 100.0);
        assert!(d.drag_move(x - STEP, 100.0));
        d.rebuild(&Hypr { clients: vec![cl("2", "x")], ..Default::default() }, &apps);
        assert!(!d.dragging());
        assert_eq!(d.drag_drop(ww, &apps), None);
    }
}
