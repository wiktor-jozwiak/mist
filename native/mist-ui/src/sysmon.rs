// Mist Monitor: processes, CPU and memory, read from /proc every 2 s while its window is open (nothing runs
// otherwise). Click a column to sort, type to filter, "Zakończ" asks the process to quit (SIGTERM), "Wymuś" kills
// it and needs a second click.
//   mist-ui-bin monitor [--png out.png]
use crate::chrome;
use crate::appwin::{self, Cmd, Cx, Ev, Logic, WinId, LEFT};
use crate::gfx::{Canvas, Rgba};
use crate::text::{Style, Text};
use smithay_client_toolkit::seat::keyboard::Keysym;
use smithay_client_toolkit::seat::pointer::CursorIcon;
use std::any::Any;
use std::collections::HashMap;
use std::time::{Duration, Instant};

const W0: u32 = 760;
const H0: u32 = 640;
const TILES: f32 = 116.0;
// under the heading and the two graphs
const LIST: f32 = 120.0 + TILES;
const COLS: f32 = 34.0;
const ROW: f32 = 36.0;
const FOOT: f32 = 56.0;
const HISTORY: usize = 60;
const EVERY: Duration = Duration::from_secs(2);

#[derive(Clone, Debug)]
pub struct Proc {
    pid: i32,
    // ticks since boot, to tell a reused pid from the same process
    start: u64,
    name: String,
    // percent of one core since the last sample
    cpu: f32,
    rss: u64,
}

#[derive(Default)]
struct Sampler {
    ticks: HashMap<(i32, u64), u64>,
    total: (u64, u64),
    at: Option<Instant>,
}

/// /proc/<pid>/stat: (name, utime + stime, start time, rss pages). The name may hold spaces and brackets.
fn parse_stat(s: &str) -> Option<(String, u64, u64, u64)> {
    let open = s.find('(')?;
    let close = s.rfind(')')?;
    let name = s.get(open + 1..close)?.to_string();
    let f: Vec<&str> = s.get(close + 1..)?.split_whitespace().collect();
    // f[0] is field 3 (state): utime is field 14, stime 15, starttime 22, rss 24
    let n = |i: usize| f.get(i).and_then(|v| v.parse::<u64>().ok());
    Some((name, n(11)? + n(12)?, n(19)?, n(21)?))
}

fn meminfo() -> (u64, u64) {
    let s = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let get = |k: &str| s.lines().find_map(|l| l.strip_prefix(k)?.trim_start_matches(':').split_whitespace().next()?.parse::<u64>().ok()).unwrap_or(0) * 1024;
    let total = get("MemTotal");
    (total.saturating_sub(get("MemAvailable")), total)
}

impl Sampler {
    // (processes, total CPU 0..1)
    fn sample(&mut self) -> (Vec<Proc>, f32) {
        let stat = std::fs::read_to_string("/proc/stat").unwrap_or_default();
        let v: Vec<u64> = stat.lines().next().unwrap_or("").split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
        let total: u64 = v.iter().take(8).sum();
        let idle = v.get(3).copied().unwrap_or(0) + v.get(4).copied().unwrap_or(0);
        let (dt, di) = (total.saturating_sub(self.total.0), idle.saturating_sub(self.total.1));
        let load = if self.total.0 == 0 || dt == 0 { 0.0 } else { 1.0 - di as f32 / dt as f32 };
        self.total = (total, idle);
        let now = Instant::now();
        let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) }.max(1) as f32;
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(1) as u64;
        let secs = self.at.map(|t| now.duration_since(t).as_secs_f32()).unwrap_or(0.0);
        self.at = Some(now);
        let mut seen = HashMap::new();
        let mut out = Vec::new();
        for e in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
            let Some(pid) = e.file_name().to_str().and_then(|n| n.parse::<i32>().ok()) else { continue };
            let Some((name, ticks, start, rss)) = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok().and_then(|s| parse_stat(&s)) else { continue };
            // kernel threads hold no memory of their own
            if rss == 0 {
                continue;
            }
            let cpu = match self.ticks.get(&(pid, start)) {
                Some(&p) if secs > 0.0 => ticks.saturating_sub(p) as f32 / hz / secs * 100.0,
                _ => 0.0,
            };
            // the kernel keeps 15 bytes of the name: the command line has the rest
            let name = if name.len() < 15 { name } else { full_name(pid, name) };
            seen.insert((pid, start), ticks);
            out.push(Proc { pid, start, name, cpu, rss: rss * page });
        }
        self.ticks = seen;
        (out, load)
    }
}

fn full_name(pid: i32, short: String) -> String {
    let line = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
    let arg0 = String::from_utf8_lossy(line.split(|&b| b == 0).next().unwrap_or(&[])).into_owned();
    let base = arg0.rsplit('/').next().unwrap_or("");
    if base.starts_with(&short) { base.to_string() } else { short }
}

fn size(b: u64) -> String {
    let m = b as f64 / 1048576.0;
    if m >= 1024.0 { format!("{:.1} GB", m / 1024.0) } else { format!("{m:.0} MB") }
}

#[derive(Default)]
struct Mon {
    procs: Vec<Proc>,
    cpu: Vec<f32>,
    mem: Vec<f32>,
    used: (u64, u64),
    by_mem: bool,
    filter: String,
    selected: Option<(i32, u64)>,
    // "Wymuś" clicked once
    armed: bool,
    scroll: f32,
    hover: Option<usize>,
}

impl Mon {
    fn rows(&self) -> Vec<&Proc> {
        let f = self.filter.to_lowercase();
        let mut v: Vec<&Proc> = self.procs.iter().filter(|p| f.is_empty() || p.name.to_lowercase().contains(&f) || p.pid.to_string() == f).collect();
        v.sort_by(|a, b| {
            let k = |p: &Proc| if self.by_mem { p.rss as f64 } else { p.cpu as f64 * 1e12 + p.rss as f64 };
            k(b).total_cmp(&k(a)).then(a.pid.cmp(&b.pid))
        });
        v
    }
    fn take(&mut self, s: &mut Sampler) {
        let (procs, load) = s.sample();
        self.used = meminfo();
        self.procs = procs;
        for (h, v) in [(&mut self.cpu, load), (&mut self.mem, if self.used.1 == 0 { 0.0 } else { self.used.0 as f32 / self.used.1 as f32 })] {
            h.push(v);
            if h.len() > HISTORY {
                h.remove(0);
            }
        }
        if self.selected.is_some_and(|s| !self.procs.iter().any(|p| (p.pid, p.start) == s)) {
            self.selected = None;
            self.armed = false;
        }
    }
    // signal the selected process, if it is still the one that was picked
    fn signal(&self, sig: i32) {
        let Some((pid, start)) = self.selected else { return };
        let same = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok().and_then(|s| parse_stat(&s)).is_some_and(|s| s.2 == start);
        if same && pid > 1 {
            unsafe { libc::kill(pid, sig) };
        }
    }
}

fn list_rect(h: f32) -> (f32, f32) {
    let top = LIST + COLS;
    (top, (h - top - FOOT).max(ROW))
}

const END_W: f32 = 116.0;
// "end" and "force", at the right of the bottom line
fn buttons(w: f32, h: f32) -> [[f32; 4]; 2] {
    let (x, y) = (w - chrome::PAD, h - 45.0);
    [[x - 2.0 * END_W - 10.0, y, END_W, 34.0], [x - END_W, y, END_W, 34.0]]
}

fn paint(m: &Mon, c: &mut Canvas, t: &mut Text, ptr: (f32, f32)) {
    let (ww, h) = (c.w(), c.h());
    let (fg, dim, accent) = (chrome::fg(), chrome::faint(), chrome::acc());
    let pad = chrome::PAD;
    let w = ww - 2.0 * pad;
    chrome::background(c);
    // ---- the list first: what sticks out of it is taken back after
    let rows = m.rows();
    let (top, height) = list_rect(h);
    let first = (m.scroll / ROW) as usize;
    let st = Style::ui(14.0, 500.0).verbatim();
    let num = Style::ui(13.0, 450.0).tnum().verbatim();
    let right_edge = pad + w;
    for (i, p) in rows.iter().enumerate().skip(first).take((height / ROW) as usize + 2) {
        let y = top + i as f32 * ROW - m.scroll;
        chrome::row_bg(c, [pad - 12.0, y + 2.0, w + 24.0, ROW - 4.0], m.selected == Some((p.pid, p.start)), m.hover == Some(i));
        chrome::hair(c, pad, y + ROW, w);
        let cy = y + ROW / 2.0;
        crate::edit::clip_text(c, t, pad, cy, pad, w - 270.0, &p.name, &st, fg);
        let right = |c: &mut Canvas, t: &mut Text, x: f32, s: &str, col: Rgba| {
            let tw = t.width(s, &num);
            c.text(t, x - tw, cy, s, &num, col);
        };
        right(c, t, right_edge - 184.0, &p.pid.to_string(), dim);
        right(c, t, right_edge - 92.0, &format!("{:.1} %", p.cpu), if p.cpu >= 50.0 { Rgba::rgb8(255, 159, 10, 1.0) } else { fg });
        right(c, t, right_edge, &size(p.rss), fg);
    }
    chrome::restore(c, [0.0, 0.0, ww, top]);
    chrome::restore(c, [0.0, h - FOOT, ww, FOOT]);
    // ---- column names
    let cy = LIST + COLS / 2.0;
    let head = Style::ui(11.5, 650.0);
    c.text(t, pad, cy, "Proces", &head, dim);
    for (x, label, on) in [(right_edge - 184.0, "PID", false), (right_edge - 92.0, "CPU", !m.by_mem), (right_edge, "Pamięć", m.by_mem)] {
        let tw = t.width(label, &head);
        c.text(t, x - tw, cy, label, &head, if on { accent } else { dim });
    }
    chrome::hair(c, pad, top, w);
    // ---- heading and search
    chrome::heading(c, t, pad, 82.0, "Monitor systemu");
    let sx = ww - pad - 220.0;
    c.rrect(sx, 66.0, 220.0, 34.0, 17.0, chrome::white(0.06));
    c.icon(t, sx + 18.0, 83.0, "search", 13.0, dim);
    if m.filter.is_empty() {
        c.text(t, sx + 34.0, 83.0, "Szukaj", &Style::ui(13.0, 450.0), dim);
    } else {
        crate::edit::clip_text(c, t, sx + 34.0, 83.0, sx + 34.0, 172.0, &m.filter, &Style::ui(13.0, 450.0).verbatim(), fg);
    }
    // ---- two graphs, side by side
    let gw = (w - 32.0) / 2.0;
    for (k, (label, hist, now)) in [
        ("Procesor", &m.cpu, format!("{:.0} %", m.cpu.last().copied().unwrap_or(0.0) * 100.0)),
        ("Pamięć", &m.mem, format!("{} / {}", size(m.used.0), size(m.used.1))),
    ]
    .into_iter()
    .enumerate()
    {
        let (x, y) = (pad + k as f32 * (gw + 32.0), 116.0);
        c.text(t, x, y + 14.0, label, &Style::ui(12.5, 550.0), dim);
        c.text(t, x, y + 42.0, &now, &Style::ui(28.0, 250.0).tnum().verbatim(), fg);
        let (by, bh) = (y + 64.0, 40.0);
        let step = gw / HISTORY as f32;
        for (i, v) in hist.iter().enumerate() {
            let vh = (v.clamp(0.0, 1.0) * bh).max(1.0);
            c.rrect(x + (HISTORY - hist.len() + i) as f32 * step, by + bh - vh, (step - 1.5).max(1.0), vh, 1.0, accent);
        }
        chrome::hair(c, x, by + bh, gw);
    }
    // ---- bottom line
    c.text(t, pad, h - FOOT / 2.0, &format!("Procesy: {}", rows.len()), &Style::ui(12.5, 450.0), dim);
    if m.selected.is_some() {
        let [end, force] = buttons(ww, h);
        for (r, label, col) in [(end, "Zakończ", chrome::white(0.08)), (force, if m.armed { "Na pewno?" } else { "Wymuś" }, Rgba::rgb8(255, 69, 58, if m.armed { 0.9 } else { 0.3 }))] {
            c.rrect(r[0], r[1], r[2], r[3], 17.0, col);
            if chrome::inside(r, ptr) {
                c.rrect(r[0], r[1], r[2], r[3], 17.0, chrome::white(0.07));
            }
            let bs = Style::ui(13.0, 600.0);
            let tw = t.width(&crate::i18n::tr(label), &bs);
            c.text(t, r[0] + (r[2] - tw) / 2.0, r[1] + 17.0, label, &bs, fg);
        }
    }
    chrome::lights(c, t, ptr);
}

struct App {
    ptr: (f32, f32),
    m: Mon,
    sampler: Sampler,
    win: Option<WinId>,
    size: (f32, f32),
    text: Text,
    next: Instant,
}

impl App {
    fn redraw(&self, cx: &mut Cx) {
        if let Some(id) = self.win {
            cx.redraw(id);
        }
    }
    fn clamp(&mut self) {
        let max = (self.m.rows().len() as f32 * ROW - list_rect(self.size.1).1).max(0.0);
        self.m.scroll = self.m.scroll.clamp(0.0, max);
    }
    fn row_at(&self, y: f32) -> Option<usize> {
        let (top, height) = list_rect(self.size.1);
        (y >= top && y < top + height).then(|| ((y - top + self.m.scroll) / ROW) as usize).filter(|&i| i < self.m.rows().len())
    }
}

impl Logic for App {
    fn app_id(&self) -> &str {
        "mist-monitor"
    }
    fn opened(&mut self, id: WinId, _token: u64, cx: &mut Cx) {
        self.win = Some(id);
        self.next = Instant::now() + Duration::from_millis(500);
        cx.wake_at(self.next);
    }
    fn paint(&mut self, _id: WinId, c: &mut Canvas, _cx: &mut Cx) {
        self.size = (c.w(), c.h());
        paint(&self.m, c, &mut self.text, self.ptr);
    }
    fn event(&mut self, id: WinId, ev: Ev, cx: &mut Cx) {
        let (w, h) = self.size;
        match ev {
            Ev::Motion(x, y) => {
                let [end, force] = buttons(w, h);
                let at = |p| (chrome::light_at(p), chrome::inside(end, p), chrome::inside(force, p));
                if at(self.ptr) != at((x, y)) {
                    self.redraw(cx);
                }
                self.ptr = (x, y);
                let over = self.row_at(y);
                if over != self.m.hover {
                    self.m.hover = over;
                    cx.cursor(if over.is_some() { CursorIcon::Pointer } else { CursorIcon::Default });
                    self.redraw(cx);
                }
            }
            Ev::Leave => {
                self.m.hover = None;
                self.redraw(cx);
            }
            Ev::Press(x, y, LEFT, _) => {
                let [end, force] = buttons(w, h);
                let chosen = self.m.selected.is_some();
                if let Some(k) = chrome::light_at((x, y)) {
                    if k == 0 {
                        self.close_requested(id, cx);
                    } else {
                        chrome::light_cmd(k, id, cx);
                    }
                    return;
                } else if chosen && chrome::inside(end, (x, y)) {
                    self.m.signal(libc::SIGTERM);
                    self.m.armed = false;
                } else if chosen && chrome::inside(force, (x, y)) {
                    if self.m.armed {
                        self.m.signal(libc::SIGKILL);
                    }
                    self.m.armed = !self.m.armed;
                } else if y < chrome::TOP {
                    cx.cmds.push(Cmd::Move(id));
                    return;
                } else if (LIST..LIST + COLS).contains(&y) {
                    if x > w - 90.0 {
                        self.m.by_mem = true;
                    } else if x > w - 190.0 {
                        self.m.by_mem = false;
                    }
                    self.m.scroll = 0.0;
                } else if let Some(i) = self.row_at(y) {
                    self.m.selected = self.m.rows().get(i).map(|p| (p.pid, p.start));
                    self.m.armed = false;
                }
                self.redraw(cx);
            }
            Ev::Scroll(_, _, dy) => {
                self.m.scroll += dy;
                self.clamp();
                self.redraw(cx);
            }
            Ev::Key(k, s) => {
                match k {
                    Keysym::Escape if self.m.filter.is_empty() => return self.close_requested(id, cx),
                    Keysym::Escape => self.m.filter.clear(),
                    Keysym::BackSpace => {
                        self.m.filter.pop();
                    }
                    _ if !cx.mods.ctrl => self.m.filter.extend(s.unwrap_or_default().chars().filter(|c| !c.is_control()).take(64)),
                    _ => return,
                }
                self.m.scroll = 0.0;
                self.redraw(cx);
            }
            Ev::Resized => {
                self.clamp();
                self.redraw(cx);
            }
            _ => {}
        }
    }
    fn close_requested(&mut self, id: WinId, cx: &mut Cx) {
        cx.cmds.push(Cmd::Close(id));
        cx.cmds.push(Cmd::Exit);
    }
    fn tick(&mut self, cx: &mut Cx) {
        if Instant::now() >= self.next {
            self.m.take(&mut self.sampler);
            self.clamp();
            self.redraw(cx);
            self.next = Instant::now() + EVERY;
        }
        cx.wake_at(self.next);
    }
    fn message(&mut self, _args: Vec<String>, cx: &mut Cx) {
        if self.win.is_none() {
            self.m.take(&mut self.sampler);
            cx.new_window(&crate::i18n::tr("Monitor systemu"), W0, H0, (640, 480));
        }
    }
    fn async_msg(&mut self, _m: Box<dyn Any + Send>, _cx: &mut Cx) {}
}

pub fn run(args: &[String]) -> i32 {
    if args.first().map(|s| s.as_str()) == Some("--png") {
        let Some(out) = args.get(1) else { return 2 };
        let (mut m, mut s) = (Mon::default(), Sampler::default());
        m.take(&mut s);
        std::thread::sleep(Duration::from_millis(400));
        m.take(&mut s);
        m.selected = m.rows().first().map(|p| (p.pid, p.start));
        let mut c = Canvas::new(W0, H0);
        paint(&m, &mut c, &mut Text::new(), (-1.0, -1.0));
        return c.pm.save_png(out).map(|_| 0).unwrap_or(1);
    }
    if appwin::forward("monitor", args) {
        return 0;
    }
    appwin::run("monitor", Box::new(App { ptr: (-1.0, -1.0), m: Mon::default(), sampler: Sampler::default(), win: None, size: (W0 as f32, H0 as f32), text: Text::new(), next: Instant::now() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stat_line_with_odd_name() {
        let tail = "S 1 1 1 0 -1 4194304 1 0 0 0 7 5 0 0 20 0 1 0 999 1000000 42 18446744073709551615";
        let (name, ticks, start, rss) = parse_stat(&format!("12 (a) (b c)) {tail}")).unwrap();
        assert_eq!((name.as_str(), ticks, start, rss), ("a) (b c)", 12, 999, 42));
        assert!(parse_stat("garbage").is_none());
    }

    #[test]
    fn sees_itself() {
        let mut s = Sampler::default();
        let (p, _) = s.sample();
        let me = std::process::id() as i32;
        assert!(p.iter().any(|p| p.pid == me && p.rss > 0));
    }
}
