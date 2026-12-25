// What the small apps share (Notes, Clock, Disk usage, Recorder, Mirror): one window on appwin with a title bar,
// the colours, and buttons that remember where they were drawn.
use crate::appwin::{self, Cmd, Cx, Ev, Logic, WinId, LEFT};
use crate::gfx::{Canvas, Rgba};
use crate::text::{Style, Text};
use smithay_client_toolkit::seat::pointer::CursorIcon;
use std::any::Any;
use std::time::Instant;

pub use crate::chrome::{acc, faint as dim, fg, white as fill};
use crate::chrome::{self, TOP};

// recording, stopping, deleting
pub fn red() -> Rgba {
    Rgba::rgb8(255, 69, 58, 1.0)
}

/// The clickable places of the last paint; the newest wins.
pub struct Hits<H: Copy>(Vec<([f32; 4], H)>);

impl<H: Copy + PartialEq> Default for Hits<H> {
    fn default() -> Self {
        Hits(Vec::new())
    }
}
impl<H: Copy + PartialEq> Hits<H> {
    pub fn clear(&mut self) {
        self.0.clear();
    }
    pub fn add(&mut self, x: f32, y: f32, w: f32, h: f32, hit: H) {
        self.0.push(([x, y, w, h], hit));
    }
    pub fn at(&self, p: (f32, f32)) -> Option<H> {
        self.0.iter().rev().find(|(r, _)| p.0 >= r[0] && p.0 < r[0] + r[2] && p.1 >= r[1] && p.1 < r[1] + r[3]).map(|h| h.1)
    }
    /// A rounded button with a centred label.
    pub fn button(&mut self, c: &mut Canvas, t: &mut Text, ptr: (f32, f32), r: [f32; 4], label: &str, colour: Rgba, hit: H) {
        let [x, y, w, h] = r;
        c.rrect(x, y, w, h, h / 2.0, colour);
        if ptr.0 >= x && ptr.0 < x + w && ptr.1 >= y && ptr.1 < y + h {
            c.rrect(x, y, w, h, h / 2.0, fill(0.07));
        }
        let st = Style::ui(13.0, 600.0);
        let tw = t.width(&crate::i18n::tr(label), &st);
        // the solid accent takes dark text
        c.text(t, x + (w - tw) / 2.0, y + h / 2.0, label, &st, if colour == acc() { chrome::ink() } else { fg() });
        self.add(x, y, w, h, hit);
    }
    /// A square button with an icon.
    pub fn icon(&mut self, c: &mut Canvas, t: &mut Text, ptr: (f32, f32), x: f32, y: f32, icon: &str, hit: H) {
        if ptr.0 >= x && ptr.0 < x + 30.0 && ptr.1 >= y && ptr.1 < y + 30.0 {
            c.rrect(x, y, 30.0, 30.0, 9.0, fill(0.09));
        }
        c.icon(t, x + 15.0, y + 15.0, icon, 15.0, chrome::fg2());
        self.add(x, y, 30.0, 30.0, hit);
    }
}

pub trait Mini: 'static {
    // (socket name, app id, window title in Polish, size, smallest size)
    fn about(&self) -> (&'static str, &'static str, &'static str, (u32, u32), (u32, u32));
    // an empty place that drags the window
    fn grabbable(&self, p: (f32, f32)) -> bool {
        p.1 < TOP
    }
    // the window over its backdrop; the runner draws the traffic lights afterwards
    fn paint(&mut self, c: &mut Canvas, t: &mut Text);
    // events; returns true when the window must be redrawn
    fn event(&mut self, ev: Ev, cx: &mut Cx) -> bool;
    // launch arguments, and those of later launches
    fn open(&mut self, _args: Vec<String>, _cx: &mut Cx) {}
    // false: stay open (something would be lost)
    fn closing(&mut self) -> bool {
        true
    }
    fn message(&mut self, _m: Box<dyn Any + Send>) -> bool {
        false
    }
    // called when the time asked for has come: returns (redraw, when again)
    fn tick(&mut self) -> (bool, Option<Instant>) {
        (false, None)
    }
}

struct Run<M: Mini> {
    app: M,
    win: Option<WinId>,
    text: Text,
    opening: bool,
    ptr: (f32, f32),
}

impl<M: Mini> Run<M> {
    fn redraw(&self, cx: &mut Cx) {
        if let Some(id) = self.win {
            cx.redraw(id);
        }
    }
    fn timers(&mut self, cx: &mut Cx) {
        let (dirty, next) = self.app.tick();
        if dirty {
            self.redraw(cx);
        }
        if let Some(at) = next {
            cx.wake_at(at);
        }
    }
}

impl<M: Mini> Logic for Run<M> {
    fn app_id(&self) -> &str {
        self.app.about().1
    }
    fn opened(&mut self, id: WinId, _token: u64, cx: &mut Cx) {
        self.win = Some(id);
        self.timers(cx);
    }
    fn paint(&mut self, _id: WinId, c: &mut Canvas, _cx: &mut Cx) {
        frame(&mut self.app, c, &mut self.text, self.ptr);
    }
    fn event(&mut self, id: WinId, ev: Ev, cx: &mut Cx) {
        match ev {
            Ev::Motion(x, y) => {
                if chrome::light_at(self.ptr) != chrome::light_at((x, y)) {
                    cx.redraw(id);
                }
                self.ptr = (x, y);
                if y < TOP {
                    cx.cursor(CursorIcon::Default);
                }
            }
            Ev::Leave => {
                self.ptr = (-1.0, -1.0);
                cx.redraw(id);
            }
            Ev::Press(x, y, LEFT, clicks) => {
                if let Some(k) = chrome::light_at((x, y)) {
                    if k == 0 {
                        self.close_requested(id, cx);
                    } else {
                        chrome::light_cmd(k, id, cx);
                    }
                    return;
                }
                if self.app.grabbable((x, y)) {
                    cx.cmds.push(if clicks == 2 { Cmd::Maximize(id) } else { Cmd::Move(id) });
                    return;
                }
            }
            _ => {}
        }
        let resized = matches!(ev, Ev::Resized | Ev::Fullscreen(_));
        if self.app.event(ev, cx) || resized {
            cx.redraw(id);
        }
        self.timers(cx);
    }
    fn close_requested(&mut self, id: WinId, cx: &mut Cx) {
        if self.app.closing() {
            cx.cmds.push(Cmd::Close(id));
            cx.cmds.push(Cmd::Exit);
        } else {
            cx.redraw(id);
        }
    }
    fn tick(&mut self, cx: &mut Cx) {
        self.timers(cx);
    }
    fn message(&mut self, args: Vec<String>, cx: &mut Cx) {
        // the first call carries the launch arguments as typed; a running instance gets another's
        self.app.open(args, cx);
        if self.opening {
            self.opening = false;
            let (_, _, title, size, min) = self.app.about();
            cx.new_window(&crate::i18n::tr(title), size.0, size.1, min);
        } else {
            self.redraw(cx);
        }
    }
    fn async_msg(&mut self, m: Box<dyn Any + Send>, cx: &mut Cx) {
        if self.app.message(m) {
            self.redraw(cx);
        }
    }
}

pub fn run<M: Mini>(app: M, args: &[String]) -> i32 {
    let name = app.about().0;
    // a running instance has another working directory
    let args: Vec<String> = args.iter().map(|a| std::fs::canonicalize(a).map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|_| a.clone())).collect();
    if appwin::forward(name, &args) {
        return 0;
    }
    appwin::run(name, Box::new(Run { app, win: None, text: Text::new(), opening: true, ptr: (-1.0, -1.0) }))
}

fn frame<M: Mini>(app: &mut M, c: &mut Canvas, t: &mut Text, ptr: (f32, f32)) {
    chrome::background(c);
    app.paint(c, t);
    chrome::lights(c, t, ptr);
}

/// `--png out.png`: the app's window drawn once, offscreen.
pub fn png<M: Mini>(mut app: M, out: &str) -> i32 {
    let (_, _, _, size, _) = app.about();
    let mut t = Text::new();
    let mut c = Canvas::new(size.0, size.1);
    frame(&mut app, &mut c, &mut t, (-1.0, -1.0));
    c.pm.save_png(out).map(|_| 0).unwrap_or(1)
}

/// "2026-12-23 20.15.04", for the names of new files.
pub fn stamp() -> String {
    let t = crate::data::local(crate::data::now());
    format!("{:04}-{:02}-{:02} {:02}.{:02}.{:02}", t.tm_year + 1900, t.tm_mon + 1, t.tm_mday, t.tm_hour, t.tm_min, t.tm_sec)
}

/// ~/<the first of `names` that exists, else the first>/<sub>, created.
pub fn user_dir(names: &[&str], sub: &str) -> std::path::PathBuf {
    let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let base = names.iter().map(|n| home.join(n)).find(|p| p.is_dir()).unwrap_or_else(|| home.join(names.first().copied().unwrap_or("")));
    let dir = base.join(sub);
    let _ = std::fs::create_dir_all(&dir);
    dir
}
