// The screen sharing picker (`mist-ui-bin share-picker`): xdg-desktop-portal-hyprland runs it as its
// `custom_picker_binary` when Discord, a browser or OBS ask to share the screen (hyprland-share-picker, the one
// xdph ships, is a Hyprtoolkit window that does not start under mist-comp). Screens and windows as cards with a
// picture each, a click picks, a double click or Enter shares, Esc cancels. xdph hands the lists in
// XDPH_OUTPUT_SHARING_LIST (`id:name:x:y:w:h;`) and XDPH_WINDOW_SHARING_LIST (`handle[HC>]class[HT>]title[HE>]
// address[HA>]`) and reads `[SELECTION]<flags>/screen:NAME` or `/window:HANDLE` from stdout (flag r: the app
// asked for a restore token, --allow-token). An empty answer is a cancel. The pictures: grim for a screen (a
// fifth of its size), hyprland-toplevel-export for a window (wincap.rs), both on one thread each and only
// while the picker is open; nothing runs after it closes.
use crate::appwin::{self, Cmd, Cx, Ev, Logic, WinId};
use crate::desktop::{FAINT, FG, FG2, MUTED, WHITE};
use crate::gfx::{stroke_rrect, Canvas, Rgba};
use crate::text::{Style, Text};
use smithay_client_toolkit::seat::keyboard::Keysym;
use smithay_client_toolkit::seat::pointer::CursorIcon;
use std::any::Any;
use std::sync::Mutex;
use tiny_skia::Pixmap;

const W0: u32 = 760;
const H0: u32 = 560;
const PAD: f32 = 32.0;
const GAP: f32 = 12.0;
const HEAD: f32 = 138.0;
const FOOT: f32 = 84.0;
const THUMB_W: f32 = 208.0;
const THUMB_H: f32 = 117.0;
const CARD_W: f32 = THUMB_W + 16.0;
const CARD_H: f32 = THUMB_H + 16.0 + 44.0;

static RESULT: Mutex<Option<String>> = Mutex::new(None);

pub struct Screen {
    pub name: String,
    pub w: i32,
    pub h: i32,
}
pub struct Win {
    pub handle: String,
    pub class: String,
    pub title: String,
}

// "id:name:x:y:w:h;" per output
pub fn parse_outputs(s: &str) -> Vec<Screen> {
    s.split(';')
        .filter_map(|e| {
            let f: Vec<&str> = e.split(':').collect();
            if f.len() < 6 || f[1].is_empty() {
                return None;
            }
            Some(Screen { name: f[1].into(), w: f[4].parse().unwrap_or(0), h: f[5].parse().unwrap_or(0) })
        })
        .collect()
}
// "handle[HC>]class[HT>]title[HE>]address[HA>]" per window
pub fn parse_windows(s: &str) -> Vec<Win> {
    s.split("[HA>]")
        .filter_map(|e| {
            let (handle, rest) = e.split_once("[HC>]")?;
            let (class, rest) = rest.split_once("[HT>]")?;
            let (title, _) = rest.split_once("[HE>]")?;
            (!handle.is_empty()).then(|| Win { handle: handle.into(), class: class.into(), title: title.into() })
        })
        .collect()
}
// what goes on stdout for xdph
pub fn selection(token: bool, kind: &str, v: &str) -> String {
    format!("[SELECTION]{}/{kind}:{v}", if token { "r" } else { "" })
}

enum Res {
    Screen(usize, Pixmap),
    Win(usize, Pixmap),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Drag,
    Tab(u8),
    Card(u8, usize),
    Share,
    Cancel,
    List,
}

struct Share {
    win: Option<WinId>,
    text: Text,
    icons: crate::apps::Icons,
    apps: crate::apps::Apps,
    screens: Vec<Screen>,
    wins: Vec<Win>,
    sthumbs: Vec<Option<Pixmap>>,
    wthumbs: Vec<Option<Pixmap>>,
    token: bool,
    tab: u8,
    sel: [Option<usize>; 2],
    hover: Option<Hit>,
    scroll: f32,
    max_scroll: f32,
    hits: Vec<(f32, f32, f32, f32, Hit)>,
    started: bool,
    width: f32,
}

impl Share {
    fn new(screens: Vec<Screen>, wins: Vec<Win>, token: bool) -> Share {
        let tab = if screens.is_empty() && !wins.is_empty() { 1 } else { 0 };
        let sel = [if screens.len() == 1 { Some(0) } else { None }, None];
        Share {
            win: None,
            text: Text::new(),
            icons: crate::apps::Icons::new(),
            apps: crate::apps::Apps::load(),
            sthumbs: screens.iter().map(|_| None).collect(),
            wthumbs: wins.iter().map(|_| None).collect(),
            screens,
            wins,
            token,
            tab,
            sel,
            hover: None,
            scroll: 0.0,
            max_scroll: 0.0,
            hits: Vec::new(),
            started: false,
            width: W0 as f32,
        }
    }
    fn count(&self, tab: u8) -> usize {
        if tab == 0 { self.screens.len() } else { self.wins.len() }
    }
    fn redraw(&self, cx: &mut Cx) {
        if let Some(id) = self.win {
            cx.redraw(id);
        }
    }
    fn at(&self, x: f32, y: f32) -> Option<Hit> {
        self.hits.iter().rev().find(|h| x >= h.0 && x < h.0 + h.2 && y >= h.1 && y < h.1 + h.3).map(|h| h.4)
    }
    fn picked(&self) -> Option<String> {
        let i = self.sel[self.tab as usize]?;
        if self.tab == 0 {
            self.screens.get(i).map(|s| selection(self.token, "screen", &s.name))
        } else {
            self.wins.get(i).map(|w| selection(self.token, "window", &w.handle))
        }
    }
    fn finish(&mut self, ok: bool, cx: &mut Cx) {
        if ok {
            let Some(r) = self.picked() else { return };
            *RESULT.lock().unwrap() = Some(r);
        }
        if let Some(id) = self.win.take() {
            cx.cmds.push(Cmd::Close(id));
        }
        cx.cmds.push(Cmd::Exit);
    }
    fn cols(&self, w: f32) -> usize {
        (((w - 2.0 * PAD + GAP) / (CARD_W + GAP)).floor() as usize).max(1)
    }
    fn pictures(&mut self, cx: &mut Cx) {
        if self.started {
            return;
        }
        self.started = true;
        let names: Vec<String> = self.screens.iter().map(|s| s.name.clone()).collect();
        let tx = cx.tx.clone();
        std::thread::spawn(move || {
            for (i, n) in names.iter().enumerate() {
                let out = std::process::Command::new("grim").args(["-o", n, "-s", "0.2", "-t", "png", "-"]).output();
                if let Some(pm) = out.ok().filter(|o| o.status.success()).and_then(|o| Pixmap::decode_png(&o.stdout).ok()) {
                    let _ = tx.send(Box::new(Res::Screen(i, pm)));
                }
            }
        });
        // xdph's handle is not hyprctl's address: the windows are matched by class and title
        let ws: Vec<(String, String)> = self.wins.iter().map(|w| (w.class.to_lowercase(), w.title.clone())).collect();
        let tx = cx.tx.clone();
        std::thread::spawn(move || {
            let j = std::process::Command::new("hyprctl").args(["clients", "-j"]).output().ok().and_then(|o| serde_json::from_slice::<serde_json::Value>(&o.stdout).ok());
            let Some(list) = j.as_ref().and_then(|j| j.as_array()) else { return };
            let mut map: Vec<(String, usize)> = Vec::new();
            for (i, (class, title)) in ws.iter().enumerate() {
                let hit = list.iter().find(|c| c["class"].as_str().is_some_and(|k| k.to_lowercase() == *class) && c["title"].as_str() == Some(title.as_str()) && !map.iter().any(|m| Some(m.0.as_str()) == c["address"].as_str()));
                if let Some(a) = hit.and_then(|c| c["address"].as_str()) {
                    map.push((a.to_string(), i));
                }
            }
            let addrs = map.iter().map(|m| m.0.clone()).collect();
            crate::wincap::capture_with(addrs, THUMB_W as u32 * 2, THUMB_H as u32 * 2, move |a, pm| {
                if let Some(i) = map.iter().find(|m| m.0 == a).map(|m| m.1) {
                    let _ = tx.send(Box::new(Res::Win(i, pm)));
                }
            });
        });
    }
    fn step(&mut self, dx: i32, dy: i32, w: f32) {
        let n = self.count(self.tab);
        if n == 0 {
            return;
        }
        let cur = self.sel[self.tab as usize];
        let cols = self.cols(w) as i32;
        let i = match cur {
            None => 0,
            Some(i) => (i as i32 + dx + dy * cols).clamp(0, n as i32 - 1) as usize,
        };
        self.sel[self.tab as usize] = Some(i);
        // keep the card in view
        let (row, vh) = ((i / cols as usize) as f32, self.hits.iter().find(|h| h.4 == Hit::List).map(|h| h.3).unwrap_or(300.0));
        let (top, bot) = (row * (CARD_H + GAP), row * (CARD_H + GAP) + CARD_H);
        if top < self.scroll {
            self.scroll = top;
        } else if bot > self.scroll + vh - 8.0 {
            self.scroll = bot - vh + 8.0;
        }
    }
}

fn fit(t: &mut Text, s: &str, st: &Style, max: f32) -> String {
    if t.width(s, st) <= max {
        return s.to_string();
    }
    let mut v: Vec<char> = s.chars().collect();
    while !v.is_empty() {
        v.pop();
        let c: String = v.iter().collect::<String>() + "…";
        if t.width(&c, st) <= max {
            return c;
        }
    }
    String::new()
}

fn win_bg() -> [(f32, Rgba); 2] {
    let (t, b) = crate::theme::window_tokens();
    let (a0, a1) = if crate::theme::high_contrast() { (0.97, 0.98) } else { (0.78, 0.86) };
    [(0.0, Rgba::rgb8(t.0, t.1, t.2, a0)), (1.0, Rgba::rgb8(b.0, b.1, b.2, a1))]
}

// the picture letterboxed in (x, y, w, h), corners rounded
fn picture(c: &mut Canvas, pm: &Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let k = (w / pm.width() as f32).min(h / pm.height() as f32);
    let (iw, ih) = (pm.width() as f32 * k, pm.height() as f32 * k);
    let (ix, iy) = (x + (w - iw) / 2.0, y + (h - ih) / 2.0);
    let Some(path) = crate::gfx::rrect_path(ix, iy, iw, ih, r) else { return };
    let pat = tiny_skia::Pattern::new(pm.as_ref(), tiny_skia::SpreadMode::Pad, tiny_skia::FilterQuality::Bilinear, 1.0, tiny_skia::Transform::from_row(k, 0.0, 0.0, k, ix, iy));
    let paint = tiny_skia::Paint { shader: pat, anti_alias: true, ..Default::default() };
    c.pm.fill_path(&path, &paint, tiny_skia::FillRule::Winding, tiny_skia::Transform::identity(), None);
}

impl Share {
    fn paint_all(&mut self, c: &mut Canvas) {
        let (ww, wh) = (c.w(), c.h());
        self.hits.clear();
        c.clear();
        let bg = |c: &mut Canvas, y: f32, h: f32, clear: bool| {
            if let Some(r) = tiny_skia::Rect::from_xywh(0.0, y, ww, h) {
                if clear {
                    let paint = tiny_skia::Paint { blend_mode: tiny_skia::BlendMode::Clear, ..Default::default() };
                    c.pm.fill_rect(r, &paint, tiny_skia::Transform::identity(), None);
                }
                let path = tiny_skia::PathBuilder::from_rect(r);
                crate::desktop::fill_lin(c, &path, (0.0, 0.0), (0.0, wh), &win_bg());
            }
        };
        bg(c, 0.0, wh, false);
        let acc = crate::theme::accent();
        self.hits.push((0.0, 0.0, ww, HEAD, Hit::Drag));

        // ---- the cards, scrolled between the header and the footer
        let (ly, lh) = (HEAD, wh - HEAD - FOOT);
        self.hits.push((0.0, ly, ww, lh, Hit::List));
        let cols = self.cols(ww);
        let n = self.count(self.tab);
        let content = n.div_ceil(cols) as f32 * (CARD_H + GAP) - GAP + 28.0;
        self.max_scroll = (content - lh).max(0.0);
        self.scroll = self.scroll.clamp(0.0, self.max_scroll);
        let x0 = ((ww - (cols as f32 * (CARD_W + GAP) - GAP)) / 2.0).floor();
        for i in 0..n {
            let (cx0, cy0) = (x0 + (i % cols) as f32 * (CARD_W + GAP), ly + 14.0 + (i / cols) as f32 * (CARD_H + GAP) - self.scroll);
            if cy0 + CARD_H < ly || cy0 > ly + lh {
                continue;
            }
            let sel = self.sel[self.tab as usize] == Some(i);
            let hov = self.hover == Some(Hit::Card(self.tab, i));
            c.rrect(cx0, cy0, CARD_W, CARD_H, 14.0, if sel { acc.alpha(0.16) } else if hov { WHITE.alpha(0.1) } else { WHITE.alpha(0.055) });
            if sel {
                stroke_rrect(c, cx0, cy0, CARD_W, CARD_H, 14.0, acc);
                stroke_rrect(c, cx0 + 1.0, cy0 + 1.0, CARD_W - 2.0, CARD_H - 2.0, 13.0, acc.alpha(0.6));
            }
            let (tx0, ty0) = (cx0 + 8.0, cy0 + 8.0);
            c.rrect(tx0, ty0, THUMB_W, THUMB_H, 8.0, Rgba(0.0, 0.0, 0.0, 0.28));
            let thumb = if self.tab == 0 { self.sthumbs[i].as_ref() } else { self.wthumbs[i].as_ref() };
            if let Some(pm) = thumb {
                picture(c, pm, tx0, ty0, THUMB_W, THUMB_H, 8.0);
            } else if self.tab == 0 {
                c.icon(&mut self.text, tx0 + THUMB_W / 2.0, ty0 + THUMB_H / 2.0, "desktop", 40.0, FAINT);
            } else if let Some(img) = self.app_icon(i, 48) {
                if let Some(ic) = tiny_skia::PixmapRef::from_bytes(&img.rgba, img.w, img.h) {
                    c.pm.draw_pixmap((tx0 + (THUMB_W - 48.0) / 2.0) as i32, (ty0 + (THUMB_H - 48.0) / 2.0) as i32, ic, &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
                }
            }
            let ly2 = ty0 + THUMB_H + 22.0;
            if self.tab == 0 {
                let s = &self.screens[i];
                let name = Style::ui(13.5, 640.0).verbatim();
                c.text(&mut self.text, cx0 + 14.0, ly2, &s.name, &name, FG);
                let dim = if s.w > 0 { format!("{}×{}", s.w, s.h) } else { String::new() };
                let nw = self.text.width(&s.name, &name);
                c.text(&mut self.text, cx0 + 14.0 + nw + 8.0, ly2, &dim, &Style::ui(12.0, 480.0).tnum().verbatim(), FAINT);
            } else {
                let title = self.wins[i].title.clone();
                let mut tx = cx0 + 14.0;
                if let Some(img) = self.app_icon(i, 18) {
                    if let Some(ic) = tiny_skia::PixmapRef::from_bytes(&img.rgba, img.w, img.h) {
                        c.pm.draw_pixmap(tx as i32, (ly2 - 9.0) as i32, ic, &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
                    }
                    tx += 26.0;
                }
                let st = Style::ui(13.0, 560.0).verbatim();
                let s = fit(&mut self.text, &title, &st, CARD_W - 28.0 - (tx - cx0 - 14.0));
                c.text(&mut self.text, tx, ly2, &s, &st, FG);
            }
            let (hy0, hy1) = (cy0.max(ly), (cy0 + CARD_H).min(ly + lh));
            self.hits.push((cx0, hy0, CARD_W, hy1 - hy0, Hit::Card(self.tab, i)));
        }
        if n == 0 {
            let st = Style::ui(14.0, 520.0);
            let w = self.text.width("Brak otwartych okien", &st);
            c.text(&mut self.text, (ww - w) / 2.0, ly + lh / 2.0, "Brak otwartych okien", &st, FAINT);
        }

        // ---- header and footer over the cards that scroll under them
        bg(c, 0.0, HEAD, true);
        bg(c, wh - FOOT, FOOT, true);
        let t = &mut self.text;
        c.text(t, PAD, 44.0, "Udostępnianie ekranu", &Style::ui(24.0, 720.0), FG);
        c.text(t, PAD, 74.0, "Wybierz, co chcesz pokazać", &Style::ui(13.5, 480.0), MUTED);
        let ts = Style::ui(13.0, 600.0);
        let mut x = PAD;
        for (k, label) in [(0u8, "Ekrany"), (1u8, "Okna")] {
            let lw = t.width(label, &ts) + 40.0;
            let on = self.tab == k;
            let hov = self.hover == Some(Hit::Tab(k));
            c.rrect(x, 96.0, lw, 30.0, 15.0, if on { acc.alpha(0.9) } else if hov { WHITE.alpha(0.1) } else { WHITE.alpha(0.05) });
            c.text(t, x + 20.0, 111.0, label, &ts, if on { WHITE } else { FG2 });
            self.hits.push((x, 96.0, lw, 30.0, Hit::Tab(k)));
            x += lw + 8.0;
        }
        c.rrect(PAD, HEAD - 1.0, ww - 2.0 * PAD, 1.0, 0.0, WHITE.alpha(0.07));
        c.rrect(PAD, wh - FOOT, ww - 2.0 * PAD, 1.0, 0.0, WHITE.alpha(0.07));
        let by = wh - FOOT + 22.0;
        let bs = Style::ui(13.5, 620.0);
        let (sw, cw) = (132.0, 110.0);
        let can = self.sel[self.tab as usize].is_some();
        let sx = ww - PAD - sw;
        let hov = self.hover == Some(Hit::Share);
        c.rrect(sx, by, sw, 40.0, 20.0, if can { if hov { acc } else { acc.alpha(0.92) } } else { WHITE.alpha(0.08) });
        let lw = t.width("Udostępnij", &bs);
        c.text(t, sx + (sw - lw) / 2.0, by + 20.0, "Udostępnij", &bs, if can { WHITE } else { FAINT });
        if can {
            self.hits.push((sx, by, sw, 40.0, Hit::Share));
        }
        let cx1 = sx - 10.0 - cw;
        let hov = self.hover == Some(Hit::Cancel);
        c.rrect(cx1, by, cw, 40.0, 20.0, WHITE.alpha(if hov { 0.16 } else { 0.09 }));
        let lw = t.width("Anuluj", &bs);
        c.text(t, cx1 + (cw - lw) / 2.0, by + 20.0, "Anuluj", &bs, FG);
        self.hits.push((cx1, by, cw, 40.0, Hit::Cancel));
        let hint = if can { "Enter – udostępnij · Esc – anuluj" } else { "Kliknij ekran lub okno, które chcesz pokazać" };
        c.text(t, PAD, by + 20.0, hint, &Style::ui(12.5, 480.0), FAINT);
        self.width = ww;
    }
    fn app_icon(&mut self, i: usize, size: u32) -> Option<std::rc::Rc<crate::apps::Image>> {
        let class = &self.wins.get(i)?.class;
        let name = self.apps.lookup(class).map(|e| e.icon.clone()).filter(|s| !s.is_empty()).unwrap_or_else(|| class.to_lowercase());
        self.icons.image(&name, size).or_else(|| self.icons.image("application-x-executable", size))
    }
}

impl Logic for Share {
    fn app_id(&self) -> &str {
        "mist-share"
    }
    fn opened(&mut self, id: WinId, _token: u64, cx: &mut Cx) {
        self.win = Some(id);
        self.pictures(cx);
    }
    fn paint(&mut self, _id: WinId, c: &mut Canvas, _cx: &mut Cx) {
        self.paint_all(c);
    }
    fn event(&mut self, id: WinId, ev: Ev, cx: &mut Cx) {
        match ev {
            Ev::Motion(x, y) => {
                let h = self.at(x, y);
                if h != self.hover {
                    self.hover = h;
                    cx.cursor(if matches!(h, Some(Hit::Tab(_) | Hit::Card(..) | Hit::Share | Hit::Cancel)) { CursorIcon::Pointer } else { CursorIcon::Default });
                    cx.redraw(id);
                }
            }
            Ev::Leave => {
                if self.hover.take().is_some() {
                    cx.redraw(id);
                }
            }
            Ev::Press(x, y, appwin::LEFT, clicks) => match self.at(x, y) {
                Some(Hit::Drag) => cx.cmds.push(Cmd::Move(id)),
                Some(Hit::Tab(k)) => {
                    self.tab = k;
                    self.scroll = 0.0;
                    cx.redraw(id);
                }
                Some(Hit::Card(t, i)) => {
                    self.sel[t as usize] = Some(i);
                    if clicks >= 2 {
                        self.finish(true, cx);
                    } else {
                        cx.redraw(id);
                    }
                }
                Some(Hit::Share) => self.finish(true, cx),
                Some(Hit::Cancel) => self.finish(false, cx),
                _ => {}
            },
            Ev::Scroll(_, _, dy) => {
                self.scroll = (self.scroll + dy).clamp(0.0, self.max_scroll);
                cx.redraw(id);
            }
            Ev::Key(k, _) => {
                let w = self.width;
                match k {
                    Keysym::Escape => return self.finish(false, cx),
                    Keysym::Return | Keysym::KP_Enter => return self.finish(true, cx),
                    Keysym::Left => self.step(-1, 0, w),
                    Keysym::Right => self.step(1, 0, w),
                    Keysym::Up => self.step(0, -1, w),
                    Keysym::Down => self.step(0, 1, w),
                    Keysym::Tab => {
                        self.tab = 1 - self.tab;
                        self.scroll = 0.0;
                    }
                    _ => return,
                }
                cx.redraw(id);
            }
            _ => {}
        }
    }
    fn close_requested(&mut self, _id: WinId, cx: &mut Cx) {
        self.finish(false, cx);
    }
    fn tick(&mut self, _cx: &mut Cx) {}
    fn message(&mut self, _args: Vec<String>, cx: &mut Cx) {
        if self.win.is_none() {
            cx.new_window(&crate::i18n::tr("Udostępnianie ekranu"), W0, H0, (560, 420));
        }
    }
    fn async_msg(&mut self, m: Box<dyn Any + Send>, cx: &mut Cx) {
        if let Ok(r) = m.downcast::<Res>() {
            match *r {
                Res::Screen(i, pm) => self.sthumbs[i] = Some(pm),
                Res::Win(i, pm) => self.wthumbs[i] = Some(pm),
            }
            self.redraw(cx);
        }
    }
}

// `share-picker [--allow-token]`: the answer on stdout, exit 0 with one, 1 without
pub fn run(args: &[String]) -> i32 {
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    let screens = parse_outputs(&env("XDPH_OUTPUT_SHARING_LIST"));
    let wins = parse_windows(&env("XDPH_WINDOW_SHARING_LIST"));
    let token = args.iter().any(|a| a == "--allow-token");
    let rc = appwin::run("share", Box::new(Share::new(screens, wins, token)));
    match RESULT.lock().unwrap().take() {
        Some(r) if rc == 0 => {
            println!("{r}");
            0
        }
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xdph_lists() {
        let o = parse_outputs("8:HDMI-A-1:1920:0:1280:800;9:DP-3:0:0:2560:1440;");
        assert_eq!(o.len(), 2);
        assert_eq!((o[1].name.as_str(), o[1].w, o[1].h), ("DP-3", 2560, 1440));
        let w = parse_windows("3076300560[HC>]kitty[HT>]~ : fish[HE>]0[HA>]17[HC>]zen[HT>]a[HC>]b[HE>]0[HA>]");
        assert_eq!(w.len(), 2);
        assert_eq!((w[0].handle.as_str(), w[0].class.as_str(), w[0].title.as_str()), ("3076300560", "kitty", "~ : fish"));
        assert!(parse_windows("").is_empty() && parse_outputs("").is_empty());
    }

    #[test]
    fn answer_format() {
        assert_eq!(selection(false, "screen", "DP-3"), "[SELECTION]/screen:DP-3");
        assert_eq!(selection(true, "window", "42"), "[SELECTION]r/window:42");
    }
}
