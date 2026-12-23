// Mist Calculator: a small window on appwin. The arithmetic is Spotlight's (spotlight::calc), so both give the
// same answer. "fx" (or Tab) opens the scientific keys. Keys: digits, letters and + - * / % ^ ! ( ) , . · Enter = ·
// Backspace · Delete or Escape clears · Ctrl+C copies.
//   mist-ui-bin calculator [--png out.png [expression] [sci]]
use crate::chrome;
use crate::appwin::{self, Cmd, Cx, Ev, Logic, WinId, LEFT};
use crate::gfx::Canvas;
use crate::text::{Style, Text};
use smithay_client_toolkit::seat::keyboard::Keysym;
use smithay_client_toolkit::seat::pointer::CursorIcon;
use std::any::Any;

const W0: u32 = 320;
const W_SCI: u32 = 560;
const H0: u32 = 512;
const HEAD: f32 = chrome::TOP;
const DISPLAY: f32 = 120.0;
const KEYS: [[&str; 4]; 6] = [["C", "(", ")", "⌫"], ["%", "^", "±", "÷"], ["7", "8", "9", "×"], ["4", "5", "6", "−"], ["1", "2", "3", "+"], ["00", "0", ",", "="]];
// the first key shows the angle unit
const SCI: [[&str; 3]; 6] = [["deg", "π", "e"], ["sin", "cos", "tan"], ["asin", "acos", "atan"], ["ln", "log", "√"], ["x²", "1/x", "!"], ["10ˣ", "eˣ", "x³"]];

#[derive(Default)]
struct Calc {
    expr: String,
    // the last "expression = result" lines, newest last
    past: Vec<String>,
    // the expression is a result just computed: a digit starts over
    done: bool,
    hover: Option<usize>,
    sci: bool,
    rad: bool,
}

impl Calc {
    fn value(&self) -> Option<String> {
        let deg = !self.rad;
        // a lone constant has nothing to compute: add zero
        crate::spotlight::calc_in(&self.expr, deg).or_else(|| self.expr.contains(['π', 'e']).then(|| crate::spotlight::calc_in(&format!("{}+0", self.expr), deg)).flatten())
    }
    fn press(&mut self, key: &str) {
        match key {
            "C" => {
                self.expr.clear();
                self.done = false;
            }
            "⌫" => {
                // "sin(" goes as one piece
                if self.expr.pop() == Some('(') {
                    while self.expr.ends_with(|c: char| c.is_ascii_lowercase() || c == '√') {
                        self.expr.pop();
                    }
                }
                self.done = false;
            }
            "=" => {
                if let Some(v) = self.value() {
                    self.past.push(format!("{} = {v}", pretty(&self.expr)));
                    if self.past.len() > 20 {
                        self.past.remove(0);
                    }
                    self.expr = v;
                    self.done = true;
                }
            }
            // negate the whole expression
            "±" => {
                self.expr = match self.expr.strip_prefix("-(").and_then(|e| e.strip_suffix(')')) {
                    Some(inner) => inner.to_string(),
                    None if self.expr.is_empty() => "-".into(),
                    None => format!("-({})", self.expr),
                };
                self.done = false;
            }
            "deg" => self.rad = !self.rad,
            "1/x" => {
                if !self.expr.is_empty() {
                    self.expr = format!("1/({})", self.expr);
                    self.done = false;
                }
            }
            k => {
                let k = match k {
                    "÷" => "/",
                    "×" => "*",
                    "−" => "-",
                    "x²" => "^2",
                    "x³" => "^3",
                    "10ˣ" => "10^",
                    "eˣ" => "e^",
                    "sin" => "sin(",
                    "cos" => "cos(",
                    "tan" => "tan(",
                    "asin" => "asin(",
                    "acos" => "acos(",
                    "atan" => "atan(",
                    "ln" => "ln(",
                    "log" => "log(",
                    "√" => "√(",
                    k => k,
                };
                // after a result a new number or function starts over, an operator goes on
                if self.done && !k.starts_with(['+', '-', '*', '/', '%', '^', '!', ')']) {
                    self.expr.clear();
                }
                self.done = false;
                // the parser takes 256 bytes at most
                if self.expr.len() + k.len() <= 256 {
                    self.expr.push_str(k);
                }
            }
        }
    }
}

// every key with its place: the scientific three columns (when open) left of the basic four
fn keys(sci: bool, w: f32, h: f32) -> Vec<(&'static str, (f32, f32, f32, f32))> {
    let top = HEAD + DISPLAY;
    let (gap, pad) = (8.0, 12.0);
    let extra = if sci { 3 } else { 0 };
    let cols = 4 + extra;
    let bw = (w - 2.0 * pad - (cols - 1) as f32 * gap) / cols as f32;
    let bh = (h - top - pad - 5.0 * gap) / 6.0;
    let at = |col: usize, row: usize| (pad + col as f32 * (bw + gap), top + row as f32 * (bh + gap), bw, bh);
    let mut out = Vec::new();
    for row in 0..6 {
        if sci {
            out.extend(SCI[row].iter().enumerate().map(|(col, &k)| (k, at(col, row))));
        }
        out.extend(KEYS[row].iter().enumerate().map(|(col, &k)| (k, at(extra + col, row))));
    }
    out
}

fn key_at(x: f32, y: f32, keys: &[(&str, (f32, f32, f32, f32))]) -> Option<usize> {
    keys.iter().position(|&(_, (bx, by, bw, bh))| x >= bx && x < bx + bw && y >= by && y < by + bh)
}

fn paint(s: &Calc, c: &mut Canvas, t: &mut Text, ptr: (f32, f32)) {
    let (w, h) = (c.w(), c.h());
    let fg = chrome::fg();
    chrome::background(c);
    chrome::lights(c, t, ptr);
    c.rrect(FX[0], FX[1], FX[2], FX[3], 15.0, if s.sci { chrome::acc().alpha(0.30) } else { chrome::white(0.07) });
    let st = Style::ui(13.0, 650.0).verbatim();
    let tw = t.width("fx", &st);
    c.text(t, FX[0] + (FX[2] - tw) / 2.0, 24.0, "fx", &st, fg);
    if s.sci {
        c.text(t, FX[0] + FX[2] + 10.0, 24.0, if s.rad { "RAD" } else { "DEG" }, &Style::ui(11.5, 600.0).verbatim(), chrome::faint());
    }
    let right = |c: &mut Canvas, t: &mut Text, y: f32, text: &str, size: f32, weight: f32, a: f32| {
        let mut st = Style::ui(size, weight).tnum().verbatim();
        let tw = t.width(text, &st);
        if tw > w - 48.0 {
            st.size *= (w - 48.0) / tw;
        }
        let tw = t.width(text, &st);
        c.text(t, w - 24.0 - tw, y, text, &st, fg.alpha(a));
    };
    if let Some(p) = s.past.last() {
        right(c, t, HEAD + 18.0, p, 13.0, 450.0, 0.45);
    }
    let shown = if s.expr.is_empty() { "0".to_string() } else { pretty(&s.expr) };
    right(c, t, HEAD + 56.0, &shown, 52.0, 200.0, 1.0);
    if let (false, Some(v)) = (s.done, s.value()) {
        right(c, t, HEAD + 92.0, &format!("= {v}"), 17.0, 500.0, 0.6);
    }
    let accent = chrome::acc();
    for (i, (key, (x, y, bw, bh))) in keys(s.sci, w, h).into_iter().enumerate() {
        let digit = key.starts_with(|c: char| c.is_ascii_digit() && key != "10ˣ" && key != "1/x") || key == ",";
        let base = if key == "=" {
            accent
        } else if digit {
            chrome::white(0.03)
        } else {
            chrome::white(0.08)
        };
        let r = (bw.min(bh)) / 2.0;
        c.rrect(x, y, bw, bh, r, base);
        if s.hover == Some(i) {
            c.rrect(x, y, bw, bh, r, chrome::white(0.07));
        }
        let label = match key {
            "deg" if s.rad => "RAD",
            "deg" => "DEG",
            k => k,
        };
        let st = Style::ui(if label.chars().count() > 2 { 16.0 } else { 20.0 }, 500.0).verbatim();
        let tw = t.width(label, &st);
        let col = if key == "=" { chrome::ink() } else if ["÷", "×", "−", "+"].contains(&key) { accent } else { fg };
        c.text(t, x + (bw - tw) / 2.0, y + bh / 2.0, label, &st, col);
    }
}

// the scientific keys' button, after the traffic lights
const FX: [f32; 4] = [88.0, 9.0, 40.0, 30.0];

fn pretty(e: &str) -> String {
    e.replace('*', "×").replace('/', "÷").replace('-', "−").replace("pi", "π")
}

struct App {
    ptr: (f32, f32),
    calc: Calc,
    win: Option<WinId>,
    size: (f32, f32),
    text: Text,
}

impl App {
    fn redraw(&self, cx: &mut Cx) {
        if let Some(id) = self.win {
            cx.redraw(id);
        }
    }
    fn toggle_sci(&mut self, id: WinId, cx: &mut Cx) {
        self.calc.sci = !self.calc.sci;
        self.calc.hover = None;
        cx.cmds.push(Cmd::Resize(id, if self.calc.sci { W_SCI } else { W0 }, self.size.1 as u32));
        cx.redraw(id);
    }
}

impl Logic for App {
    fn app_id(&self) -> &str {
        "mist-calculator"
    }
    fn opened(&mut self, id: WinId, _token: u64, _cx: &mut Cx) {
        self.win = Some(id);
    }
    fn paint(&mut self, _id: WinId, c: &mut Canvas, _cx: &mut Cx) {
        self.size = (c.w(), c.h());
        paint(&self.calc, c, &mut self.text, self.ptr);
    }
    fn event(&mut self, id: WinId, ev: Ev, cx: &mut Cx) {
        let (w, h) = self.size;
        match ev {
            Ev::Motion(x, y) => {
                if chrome::light_at(self.ptr) != chrome::light_at((x, y)) {
                    self.redraw(cx);
                }
                self.ptr = (x, y);
                let over = key_at(x, y, &keys(self.calc.sci, w, h));
                if over != self.calc.hover {
                    self.calc.hover = over;
                    cx.cursor(if over.is_some() { CursorIcon::Pointer } else { CursorIcon::Default });
                    self.redraw(cx);
                }
            }
            Ev::Leave => {
                self.calc.hover = None;
                self.redraw(cx);
            }
            Ev::Press(x, y, LEFT, _) => {
                if y < HEAD {
                    if let Some(k) = chrome::light_at((x, y)) {
                        if k == 0 {
                            self.close_requested(id, cx);
                        } else {
                            chrome::light_cmd(k, id, cx);
                        }
                    } else if chrome::inside(FX, (x, y)) {
                        self.toggle_sci(id, cx);
                    } else {
                        cx.cmds.push(Cmd::Move(id));
                    }
                } else {
                    let keys = keys(self.calc.sci, w, h);
                    let Some(i) = key_at(x, y, &keys) else { return };
                    self.calc.press(keys[i].0);
                    self.redraw(cx);
                }
            }
            Ev::Key(k, s) => {
                if cx.mods.ctrl {
                    if k == Keysym::c {
                        let v = self.calc.value().unwrap_or_else(|| self.calc.expr.clone());
                        appwin::spawn(&["wl-copy", "--", &v]);
                    }
                    return;
                }
                match k {
                    Keysym::Return | Keysym::KP_Enter => self.calc.press("="),
                    Keysym::BackSpace => self.calc.press("⌫"),
                    Keysym::Delete => self.calc.press("C"),
                    Keysym::Escape if self.calc.expr.is_empty() => return self.close_requested(id, cx),
                    Keysym::Escape => self.calc.press("C"),
                    Keysym::Tab => return self.toggle_sci(id, cx),
                    _ => {
                        for ch in s.unwrap_or_default().chars() {
                            match ch {
                                '=' => self.calc.press("="),
                                '0'..='9' | '+' | '-' | '*' | '/' | '%' | '^' | '(' | ')' | '!' | 'a'..='z' | 'π' | '√' => self.calc.press(&ch.to_string()),
                                ',' | '.' => self.calc.press(","),
                                _ => {}
                            }
                        }
                    }
                }
                self.redraw(cx);
            }
            Ev::Resized => self.redraw(cx),
            _ => {}
        }
    }
    fn close_requested(&mut self, id: WinId, cx: &mut Cx) {
        cx.cmds.push(Cmd::Close(id));
        cx.cmds.push(Cmd::Exit);
    }
    fn tick(&mut self, _cx: &mut Cx) {}
    fn message(&mut self, _args: Vec<String>, cx: &mut Cx) {
        if self.win.is_none() {
            cx.new_window(&crate::i18n::tr("Kalkulator"), W0, H0, (280, 420));
        }
    }
    fn async_msg(&mut self, _m: Box<dyn Any + Send>, _cx: &mut Cx) {}
}

pub fn run(args: &[String]) -> i32 {
    if args.first().map(|s| s.as_str()) == Some("--png") {
        let Some(out) = args.get(1) else { return 2 };
        let mut s = Calc::default();
        if let Some(e) = args.get(2) {
            s.expr = e.clone();
        }
        s.sci = args.get(3).is_some_and(|a| a == "sci");
        let mut c = Canvas::new(if s.sci { W_SCI } else { W0 }, H0);
        paint(&s, &mut c, &mut Text::new(), (-1.0, -1.0));
        return c.pm.save_png(out).map(|_| 0).unwrap_or(1);
    }
    if appwin::forward("calculator", args) {
        return 0;
    }
    appwin::run("calculator", Box::new(App { ptr: (-1.0, -1.0), calc: Calc::default(), win: None, size: (W0 as f32, H0 as f32), text: Text::new() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys() {
        let mut c = Calc::default();
        for k in ["1", "2", "×", "(", "3", "+", "1", ")", "="] {
            c.press(k);
        }
        assert_eq!(c.expr, "48");
        assert_eq!(c.past.len(), 1);
        // a digit after a result starts over, an operator goes on
        c.press("+");
        c.press("2");
        assert_eq!(c.value().as_deref(), Some("50"));
        c.press("=");
        c.press("7");
        assert_eq!(c.expr, "7");
        c.press("±");
        c.press("±");
        assert_eq!(c.expr, "7");
        // dividing by zero gives nothing to keep
        for k in ["÷", "0", "="] {
            c.press(k);
        }
        assert_eq!(c.expr, "7/0");
    }

    #[test]
    fn scientific() {
        let v = |e: &str| crate::spotlight::calc(e).map(|v| v.replace(',', "."));
        for (e, want) in [("sin(30)", "0.5"), ("√9+1", "4"), ("2π", "6.28318531"), ("5!", "120"), ("log(1000)", "3"), ("ln(e^2)", "2"), ("asin(1)", "90"), ("2(3+1)", "8"), ("1e15*2", "2e15"), ("sin(180)", "0")] {
            assert_eq!(v(e).as_deref(), Some(want), "{e}");
        }
        // no tangent at 90°, no factorial of a half; names of programs are not sums
        for e in ["tan(90)", "2,5!", "√-1", "7zip", "gimp-2", "vlc", "e", "pi", "sin"] {
            assert_eq!(v(e), None, "{e}");
        }
        let mut c = Calc::default();
        for k in ["sin", "3", "0", ")", "=", "x²", "="] {
            c.press(k);
        }
        assert_eq!(c.value(), None);
        assert_eq!(c.expr.replace(',', "."), "0.25");
        c.press("ln");
        assert_eq!(c.expr, "ln(");
        c.press("⌫");
        assert_eq!(c.expr, "");
        c.press("π");
        assert!(c.value().is_some());
        c.press("deg");
        assert!(c.rad);
    }
}
