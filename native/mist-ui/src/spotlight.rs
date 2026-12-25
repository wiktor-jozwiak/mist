// Spotlight (was Spotlight.qml; Super+Space / S / R): a glass search capsule in the upper third, results
// drop out of it. Apps (ranked by ~/.config/mist/usage.json, shared with Start), open windows by title,
// calculator, units / currencies / time zones (quick.rs), commands, files in the user folders, emoji, web. Emoji mode (Super+.: popup "emoji", or a ":" prefix) -> an emoji grid, Enter copies.
// Keys: ↑↓ (←→ in the emoji grid), Enter, Esc.
use crate::anim::{Anim, Ease};
use crate::gfx::{Canvas, Rgba};
use crate::pane::*;
use crate::text::Style;
use crate::theme::*;
use serde_json::Value;
use smithay_client_toolkit::seat::keyboard::{KeyEvent, Keysym};

const SOFT: Rgba = Rgba(10.0 / 255.0, 132.0 / 255.0, 1.0, 0.18);

#[derive(Clone)]
enum Kind {
    Calc(String),
    // a quick answer (units, currency, time zone): Enter copies it
    Answer(String),
    // an open window: Enter focuses it (address, minimized)
    Win(String, bool),
    App(usize),
    Cmd(Vec<String>),
    Emoji(String),
    Web(String),
    // a file or folder in the user folders: Enter opens it
    File(String),
}
#[derive(Clone)]
struct Res {
    kind: Kind,
    title: String,
    sub: String,
    icon: String,
}

pub fn norm(s: &str) -> String {
    s.to_lowercase().chars().map(|c| match c {
        'ą' => 'a', 'ć' => 'c', 'ę' => 'e', 'ł' => 'l', 'ń' => 'n', 'ó' => 'o', 'ś' => 's', 'ź' | 'ż' => 'z',
        'á' | 'à' | 'â' | 'ä' => 'a', 'é' | 'è' | 'ê' | 'ë' => 'e', 'í' | 'ì' | 'î' | 'ï' => 'i', 'ú' | 'ù' | 'û' | 'ü' => 'u', 'ö' | 'ô' => 'o',
        c => c,
    }).collect()
}

// the calculator: + - * / % ^ ! and parentheses, "," as the decimal point; √ sin cos tan asin acos atan ln log, π, e
pub fn calc(src: &str) -> Option<String> {
    calc_in(src, true)
}

/// `calc` with the angles of the trigonometry in degrees or radians.
pub fn calc_in(src: &str, deg: bool) -> Option<String> {
    let s = src.trim();
    // the parser recurses per bracket/sign: a pasted wall of "(((" would overflow the stack
    if s.is_empty() || s.len() > 256 || !s.chars().all(|c| c.is_ascii_lowercase() || "0123456789+-*/().,%^!√π ".contains(c)) {
        return None;
    }
    let toks: Vec<char> = s.replace("pi", "π").replace(',', ".").chars().filter(|c| !c.is_whitespace()).collect();
    // something to compute: a number, and an operator or a function (an app's name is neither)
    let operator = toks.iter().any(|&c| "+-*/^%!√".contains(c)) || toks.windows(2).any(|w| w[0].is_ascii_lowercase() && w[1] == '(')
        // "2π" multiplies without saying so
        || toks.len() > 1 && toks.contains(&'π') && toks.iter().any(|c| c.is_ascii_digit());
    if !operator || !toks.iter().any(|&c| c.is_ascii_digit() || c == 'π') {
        return None;
    }
    struct P { t: Vec<char>, i: usize, deg: bool }
    impl P {
        fn peek(&self) -> Option<char> { self.t.get(self.i).copied() }
        fn expr(&mut self) -> Option<f64> {
            let mut v = self.term()?;
            while let Some(c) = self.peek() {
                if c == '+' { self.i += 1; v += self.term()?; } else if c == '-' { self.i += 1; v -= self.term()?; } else { break }
            }
            Some(v)
        }
        fn term(&mut self) -> Option<f64> {
            let mut v = self.pow()?;
            while let Some(c) = self.peek() {
                match c {
                    '*' => { self.i += 1; v *= self.pow()? }
                    '/' => { self.i += 1; v /= self.pow()? }
                    '%' => { self.i += 1; v %= self.pow()? }
                    // 2π, 3(4+1), 2√9
                    '(' | 'π' | '√' | 'a'..='z' => v *= self.pow()?,
                    _ => break,
                }
            }
            Some(v)
        }
        fn pow(&mut self) -> Option<f64> {
            let mut b = self.unary()?;
            while self.peek() == Some('!') {
                self.i += 1;
                if !(0.0..=170.0).contains(&b) || b.fract() != 0.0 {
                    return None;
                }
                b = (2..=b as u32).map(f64::from).product();
            }
            if self.peek() == Some('^') { self.i += 1; let e = self.pow()?; return Some(b.powf(e)); }
            Some(b)
        }
        fn unary(&mut self) -> Option<f64> {
            match self.peek() {
                Some('-') => { self.i += 1; Some(-self.unary()?) }
                Some('+') => { self.i += 1; self.unary() }
                Some('√') => { self.i += 1; Some(self.unary()?.sqrt()) }
                Some('π') => { self.i += 1; Some(std::f64::consts::PI) }
                Some('(') => { self.i += 1; let v = self.expr()?; if self.peek() == Some(')') { self.i += 1; } Some(v) }
                Some(c) if c.is_ascii_lowercase() => self.word(),
                _ => self.number(),
            }
        }
        fn number(&mut self) -> Option<f64> {
            let st = self.i;
            let digit = |t: &[char], i: usize| t.get(i).is_some_and(|c| c.is_ascii_digit());
            while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '.') { self.i += 1; }
            // a big result comes back as 1e15: an exponent only when digits follow at once
            if self.i > st && self.peek() == Some('e') && digit(&self.t, self.i + 1) {
                self.i += 1;
                while digit(&self.t, self.i) { self.i += 1; }
            }
            self.t[st..self.i].iter().collect::<String>().parse().ok()
        }
        fn word(&mut self) -> Option<f64> {
            let st = self.i;
            while self.peek().is_some_and(|c| c.is_ascii_lowercase()) { self.i += 1; }
            let name: String = self.t[st..self.i].iter().collect();
            if name == "e" {
                return Some(std::f64::consts::E);
            }
            if self.peek() != Some('(') {
                return None;
            }
            let x = self.unary()?;
            let k = if self.deg { std::f64::consts::PI / 180.0 } else { 1.0 };
            Some(match name.as_str() {
                "sqrt" => x.sqrt(),
                "sin" => (x * k).sin(),
                "cos" => (x * k).cos(),
                // at 90° there is no tangent, only a huge rounding error
                "tan" if (x * k).cos().abs() < 1e-12 => f64::NAN,
                "tan" => (x * k).tan(),
                "asin" => x.asin() / k,
                "acos" => x.acos() / k,
                "atan" => x.atan() / k,
                "ln" => x.ln(),
                "log" => x.log10(),
                _ => return None,
            })
        }
    }
    let mut p = P { t: toks, i: 0, deg };
    let v = p.expr()?;
    if p.i != p.t.len() || !v.is_finite() {
        return None;
    }
    // round to 8 places; a big number has none, and the round trip would disturb its last digits
    let r = if v.abs() >= 1e15 { v } else { (v * 1e8).round() / 1e8 };
    // past 1e15 an f64 no longer holds every integer (and `as i64` would stop at its limit)
    let text = if r.abs() >= 1e15 { format!("{r:e}") } else if r.fract() == 0.0 { format!("{}", r as i64) } else { format!("{r}") };
    Some(text.replace('.', crate::i18n::dec_sep()))
}

fn bin() -> String {
    crate::paths::self_bin()
}
// saved window layouts (mist-comp `layout save|load`): "układ" lists them, "układ NAME" also saves one
fn layouts(raw: &str, q: &str) -> Vec<Res> {
    if std::env::var("XDG_CURRENT_DESKTOP").as_deref() != Ok("mist") {
        return vec![];
    }
    let Some(p) = ["uklad", "layout"].into_iter().find(|p| q.starts_with(p) || (q.len() >= 3 && p.starts_with(q))) else { return vec![] };
    // norm keeps the char count: the name as typed
    let name: String = raw.chars().skip(p.chars().count().min(raw.chars().count())).collect::<String>().trim().to_string();
    let name = if q.starts_with(p) { name } else { String::new() };
    let dir = format!("{}/.config/mist/layouts", std::env::var("HOME").unwrap_or_default());
    let mut saved: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".json").map(String::from)).collect();
    saved.sort();
    let hc = |a: &str, n: &str| vec!["hyprctl".to_string(), "dispatch".into(), "layout".into(), a.into(), n.into()];
    let mut out: Vec<Res> = saved
        .iter()
        .filter(|s| norm(s).starts_with(&norm(&name)))
        .map(|s| Res { kind: Kind::Cmd(hc("load", s)), title: format!("{} {s}", crate::i18n::tr("Przywróć układ:")), sub: crate::i18n::tr("Okna wracają na swoje pulpity i miejsca").into_owned(), icon: "layoutGrid".into() })
        .collect();
    if !name.is_empty() && !name.starts_with('.') && !name.contains('/') {
        let exists = saved.contains(&name);
        out.push(Res { kind: Kind::Cmd(hc("save", &name)), title: format!("{} „{name}”", crate::i18n::tr(if exists { "Nadpisz układ" } else { "Zapisz układ jako" })), sub: crate::i18n::tr("Otwarte okna, ich pulpity i miejsca").into_owned(), icon: "floppy".into() });
    } else if saved.is_empty() {
        out.push(Res { kind: Kind::Answer(String::new()), title: crate::i18n::tr("Wpisz nazwę, by zapisać układ okien").into_owned(), sub: crate::i18n::tr("np. „układ Praca”").into_owned(), icon: "layoutGrid".into() });
    }
    out
}

fn commands() -> Vec<(&'static str, &'static str, &'static str, Vec<String>)> {
    let m = |a: &[&str]| -> Vec<String> { let mut v = vec![bin(), "msg".into()]; v.extend(a.iter().map(|s| s.to_string())); v };
    vec![
        ("zablokuj lock ekran", "Zablokuj ekran", "lock", vec![bin(), "lock".into()]),
        ("wylacz uruchom ponownie restart reboot shutdown uspij sleep wyloguj logout sesja", "Wyłącz / uruchom ponownie…", "power", m(&["mist", "toggle", "session"])),
        ("tapeta wallpaper tlo", "Zmień tapetę", "photo", m(&["mist", "toggle", "wallpaper"])),
        ("schowek clipboard historia", "Historia schowka", "clipboard", m(&["mist", "toggle", "clipboard"])),
        ("schowek telefon wyslij clipboard phone send kde connect", "Wyślij schowek na telefon", "phone", m(&["phone", "send", r#"{"c":"clip"}"#])),
        ("zrzut ekranu screenshot", "Zrzut ekranu", "screenshot", m(&["shot", "toolbar"])),
        ("nagraj nagrywanie ekranu record screen video wideo", "Nagraj ekran", "rec", vec![crate::paths::mist_path("scripts/record.sh").into(), "region".into()]),
        ("tekst z ekranu ocr rozpoznaj text recognition", "Tekst z ekranu (OCR)", "textScan", vec![crate::paths::mist_path("scripts/ocr.sh").into()]),
        ("kolor probnik pipeta color picker hex", "Próbnik koloru", "colorPicker", vec![crate::paths::mist_path("scripts/pick.sh").into()]),
        ("powiadomienia notifications", "Centrum powiadomień", "bell", m(&["mist", "toggle", "notifications"])),
        ("ustawienia settings preferencje mist pulpit widzety desktop widgets", "Ustawienia Mist", "settings", m(&["mist", "toggle", "settings"])),
        ("ustawienia settings centrum sterowania control", "Centrum sterowania", "settings", m(&["mist", "toggle", "control"])),
        ("ustawienia settings wyglad qt motyw theme", "Wygląd aplikacji Qt", "settings", vec!["qt6ct".into()]),
        ("ustawienia settings wyglad gtk motyw theme", "Wygląd aplikacji GTK", "settings", vec!["nwg-look".into()]),
    ]
}

const CATEGORIES: &[(&str, &str, &str)] = &[
    ("Wszystkie", "", ""),
    ("😀", "people", "Ludzie i emocje"),
    ("🐱", "animals", "Zwierzęta i natura"),
    ("🍔", "food", "Jedzenie i napoje"),
    ("⚽", "activity", "Aktywności"),
    ("✈️", "travel", "Podróże i miejsca"),
    ("💡", "objects", "Przedmioty"),
    ("🔣", "symbols", "Symbole"),
    ("🚩", "flags", "Flagi"),
];

pub struct Spotlight {
    field: crate::edit::LineEdit,
    sel: usize,
    cat_sel: usize,
    cat_rows: Vec<((f32, f32, f32, f32), usize)>,
    usage: Value,
    emoji: Vec<Value>,
    h: Anim,
    ptr: (f32, f32),
    rows: Vec<((f32, f32, f32, f32), usize)>,
    card: (f32, f32, f32, f32),
    pressed_outside: bool,
    etop: usize,
    // opened as "emoji" (Super+.): the same name toggles it closed
    as_emoji: bool,
    // the open windows (address, class, title, workspace), read on the first search
    wins: std::cell::OnceCell<Vec<(String, String, String, String)>>,
}

// Files and folders under the user folders (XDG dirs: Desktop, Documents, ...), listed while Spotlight is open:
// one walk in a thread at the first query of 3+ characters (a few ms for a few thousand entries), dropped when
// Spotlight closes. No index on disk, nothing in the background; hidden entries, node_modules and target skipped.
type FileList = std::sync::Arc<std::sync::OnceLock<Vec<(String, String)>>>;
static FILES: std::sync::Mutex<Option<FileList>> = std::sync::Mutex::new(None);
const FILES_MAX: usize = 20_000;

fn user_dirs() -> Vec<std::path::PathBuf> {
    let home = std::env::var("HOME").unwrap_or_default();
    let conf = std::env::var("XDG_CONFIG_HOME").unwrap_or_else(|_| format!("{home}/.config"));
    let mut v: Vec<std::path::PathBuf> = std::fs::read_to_string(format!("{conf}/user-dirs.dirs"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.trim().strip_prefix("XDG_")?.split_once("_DIR=").map(|(_, p)| p.trim_matches('"').replace("$HOME", &home)))
        .filter(|p| p.trim_end_matches('/') != home.trim_end_matches('/'))
        .map(std::path::PathBuf::from)
        .collect();
    if v.is_empty() {
        v = ["Desktop", "Documents", "Downloads", "Music", "Pictures", "Videos"].iter().map(|d| std::path::Path::new(&home).join(d)).collect();
    }
    v.sort();
    v.dedup();
    v
}
fn walk(dir: &std::path::Path, depth: u32, out: &mut Vec<(String, String)>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        if out.len() >= FILES_MAX {
            return;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "node_modules" || name == "target" || name == "__pycache__" {
            continue;
        }
        let path = e.path();
        let is_dir = e.file_type().is_ok_and(|t| t.is_dir());
        out.push((norm(&name), path.to_string_lossy().into_owned()));
        if is_dir && depth > 0 {
            walk(&path, depth - 1, out);
        }
    }
}
fn files() -> FileList {
    let mut g = FILES.lock().unwrap();
    g.get_or_insert_with(|| {
        let l: FileList = Default::default();
        let w = l.clone();
        let _ = std::thread::Builder::new().name("spotlight-files".into()).spawn(move || {
            let mut out = Vec::new();
            for d in user_dirs() {
                walk(&d, 5, &mut out);
            }
            let _ = w.set(out);
        });
        l
    })
    .clone()
}
fn file_results(q: &str) -> Vec<Res> {
    let l = files();
    let Some(list) = l.get() else { return vec![] };
    let home = std::env::var("HOME").unwrap_or_default();
    let mut hits: Vec<(i32, &(String, String))> = list
        .iter()
        .filter_map(|f| {
            let s = if f.0.starts_with(q) { 3 } else if f.0.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(q)) { 2 } else if f.0.contains(q) { 1 } else { return None };
            Some((s, f))
        })
        .collect();
    // best match, then the shorter (nearer the top) path
    hits.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.1.len().cmp(&b.1.1.len())));
    hits.into_iter()
        .take(5)
        .map(|(_, (_, path))| {
            let p = std::path::Path::new(path);
            let dir = p.parent().map(|d| d.to_string_lossy().replacen(&home, "~", 1)).unwrap_or_default();
            let icon = if p.is_dir() { "folder" } else { "file" };
            Res { kind: Kind::File(path.clone()), title: p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), sub: dir, icon: icon.into() }
        })
        .collect()
}

impl Drop for Spotlight {
    fn drop(&mut self) {
        *FILES.lock().unwrap() = None;
    }
}

fn open_windows() -> Vec<(String, String, String, String)> {
    let out = std::process::Command::new("hyprctl").args(["clients", "-j"]).output().map(|o| o.stdout).unwrap_or_default();
    let v: Value = serde_json::from_slice(&out).unwrap_or_default();
    v.as_array()
        .map(|a| {
            a.iter()
                .filter(|c| c["mapped"].as_bool().unwrap_or(true) && !c["title"].as_str().unwrap_or("").is_empty())
                .map(|c| (c["address"].as_str().unwrap_or("").to_string(), c["class"].as_str().unwrap_or("").to_string(), c["title"].as_str().unwrap_or("").to_string(), c["workspace"]["name"].as_str().unwrap_or("").to_string()))
                .collect()
        })
        .unwrap_or_default()
}

fn usage_path() -> String {
    format!("{}/.config/mist/usage.json", std::env::var("HOME").unwrap_or_default())
}

impl Spotlight {
    pub fn new(emoji_mode: bool) -> Spotlight {
        let usage = std::fs::read_to_string(usage_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let emoji = std::fs::read_to_string(crate::paths::mist_path("native/assets/emoji.json")).or_else(|_| std::fs::read_to_string("/usr/share/noctalia/assets/emoji.json")).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()).and_then(|v| v.as_array().cloned()).unwrap_or_default();
        Spotlight { field: crate::edit::LineEdit::new(if emoji_mode { ":" } else { "" }), sel: 0, cat_sel: 0, cat_rows: Vec::new(), usage, emoji, h: Anim::new(60.0), ptr: (-1.0, -1.0), rows: Vec::new(), card: (0.0, 0.0, 0.0, 0.0), pressed_outside: false, etop: 0, as_emoji: emoji_mode, wins: std::cell::OnceCell::new() }
    }
    fn emoji_mode(&self) -> bool {
        self.field.text.starts_with(':')
    }
    fn results(&self, apps: &crate::apps::Apps) -> Vec<Res> {
        let raw = self.field.text.trim();
        if raw.is_empty() || self.emoji_mode() {
            return vec![];
        }
        let q = norm(raw);
        let mut out = Vec::new();
        if let Some(v) = calc(raw) {
            out.push(Res { kind: Kind::Calc(v.clone()), title: v, sub: format!("{raw} ="), icon: "calc".into() });
        }
        if let Some((v, how)) = crate::quick::units(raw) {
            out.push(Res { kind: Kind::Answer(v.clone()), title: v, sub: how, icon: "ruler".into() });
        } else if let Some(c) = crate::quick::currency(raw, crate::quick::rates().as_ref()) {
            match c {
                Some((v, how)) => out.push(Res { kind: Kind::Answer(v.clone()), title: v, sub: how, icon: "coin".into() }),
                None => out.push(Res { kind: Kind::Answer(String::new()), title: "Pobieram kursy walut…".into(), sub: "EBC, raz dziennie".into(), icon: "coin".into() }),
            }
        } else if let Some((v, how)) = crate::quick::time_zone(raw) {
            out.push(Res { kind: Kind::Answer(v.clone()), title: v, sub: how, icon: "clock".into() });
        }
        let mut scored: Vec<(f64, usize)> = Vec::new();
        for (i, a) in apps.entries.iter().enumerate() {
            if a.no_display || a.exec.is_empty() {
                continue;
            }
            let (n, g, k, id) = (norm(&a.name), norm(&a.generic), norm(&a.keywords), norm(&a.id));
            let s = if n.starts_with(&q) { 100.0 } else if n.split_whitespace().any(|w| w.starts_with(&q)) { 80.0 } else if n.contains(&q) { 60.0 } else if g.contains(&q) || id.contains(&q) { 40.0 } else if k.contains(&q) { 30.0 } else { 0.0 };
            if s > 0.0 {
                let u = self.usage[&a.id]["n"].as_f64().unwrap_or(0.0);
                scored.push((s - n.chars().count() as f64 / 100.0 + (u * 2.5).min(25.0), i));
            }
        }
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (_, i) in scored.into_iter().take(7) {
            let a = &apps.entries[i];
            let sub = if !a.generic.is_empty() { a.generic.clone() } else if !a.comment.is_empty() { a.comment.clone() } else { "Aplikacja".into() };
            out.push(Res { kind: Kind::App(i), title: a.name.clone(), sub, icon: a.icon.clone() });
        }
        // open windows whose title or app matches (five terminals: the one with that folder in its title)
        if q.chars().count() >= 2 {
            let wins = self.wins.get_or_init(open_windows);
            for (addr, class, title, ws) in wins.iter().filter(|w| norm(&w.2).contains(&q) || norm(&w.1).contains(&q)).take(4) {
                let lc = class.to_lowercase();
                let icon = apps
                    .lookup(class)
                    .or_else(|| apps.entries.iter().find(|e| !lc.is_empty() && e.id.to_lowercase().contains(&lc)))
                    .map(|e| e.icon.clone())
                    .unwrap_or_else(|| "window".into());
                let wsl = if ws.starts_with("special:") { crate::i18n::tr("zminimalizowane").into_owned() } else { format!("{} {ws}", crate::i18n::tr("Pulpit")) };
                out.push(Res { kind: Kind::Win(addr.clone(), ws == "special:minimized"), title: title.clone(), sub: format!("{} · {wsl}", crate::i18n::tr("Okno")), icon });
            }
        }
        for (k, title, icon, cmd) in commands() {
            if k.split(' ').any(|w| w.starts_with(&q)) {
                out.push(Res { kind: Kind::Cmd(cmd), title: title.into(), sub: "Polecenie".into(), icon: icon.into() });
            }
        }
        out.extend(layouts(raw, &q));
        if q.chars().count() >= 3 {
            out.extend(file_results(&q));
        }
        if q.chars().count() >= 2 {
            // an exact name first ("fire" -> 🔥, not 🧑‍🚒 firefighter), then a prefix / keyword
            let exact = self.emoji.iter().find(|e| norm(e["name"].as_str().unwrap_or("")) == q);
            if let Some(e) = exact.or_else(|| self.emoji.iter().find(|e| norm(e["name"].as_str().unwrap_or("")).starts_with(&q) || e["keywords"].as_array().map(|a| a.iter().any(|w| norm(w.as_str().unwrap_or("")) == q)).unwrap_or(false))) {
                let g = e["emoji"].as_str().unwrap_or("").to_string();
                out.push(Res { kind: Kind::Emoji(g.clone()), title: format!("{g}  {}", e["name"].as_str().unwrap_or("")), sub: "Emoji · Enter kopiuje".into(), icon: g });
            }
        }
        out.push(Res { kind: Kind::Web(raw.into()), title: format!("Szukaj w sieci: {raw}"), sub: "Google".into(), icon: "world".into() });
        out
    }
    fn emoji_results(&self) -> Vec<&Value> {
        if !self.emoji_mode() {
            return vec![];
        }
        let q = norm(self.field.text[1..].trim());
        let cat_key = CATEGORIES.get(self.cat_sel).map(|c| c.1).unwrap_or("");
        self.emoji
            .iter()
            .filter(|e| {
                if !cat_key.is_empty() {
                    let ec = e["category"].as_str().unwrap_or("");
                    let matches_cat = if cat_key == "animals" {
                        ec == "animals" || ec == "nature"
                    } else {
                        ec == cat_key
                    };
                    if !matches_cat {
                        return false;
                    }
                }
                if q.is_empty() {
                    return true;
                }
                norm(e["name"].as_str().unwrap_or("")).contains(&q)
                    || e["keywords"]
                        .as_array()
                        .map(|a| a.iter().any(|w| norm(w.as_str().unwrap_or("")).starts_with(&q)))
                        .unwrap_or(false)
            })
            .collect()
    }
    fn count(&self, apps: &crate::apps::Apps) -> usize {
        if self.emoji_mode() { self.emoji_results().len() } else { self.results(apps).len() }
    }
    fn activate(&mut self, i: usize, apps: &crate::apps::Apps) -> Act {
        let copy = |t: &str| Act::Run(vec!["wl-copy".into(), "--".into(), t.into()]);
        let type_emoji = |t: &str| {
            let script = format!(
                "wl-copy --type text/plain -- '{t}'; sleep 0.05; cls=$(hyprctl activewindow -j 2>/dev/null | jq -r .class 2>/dev/null); case \"$cls\" in kitty|alacritty|foot|wezterm|konsole|gnome-terminal|xterm) m=\"CTRL SHIFT\" ;; *) m=\"CTRL\" ;; esac; hyprctl dispatch \"hl.dsp.send_shortcut({{ mods = \\\"$m\\\", key = \\\"V\\\", window = \\\"activewindow\\\" }})\""
            );
            Act::Run(vec!["sh".into(), "-c".into(), script])
        };
        if self.emoji_mode() {
            return self.emoji_results().get(i).map(|e| type_emoji(e["emoji"].as_str().unwrap_or(""))).unwrap_or(Act::None);
        }
        let Some(r) = self.results(apps).get(i).cloned() else { return Act::None };
        match r.kind {
            Kind::App(ix) => {
                let a = &apps.entries[ix];
                // usage, shared with Start
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
                if !self.usage.is_object() {
                    self.usage = serde_json::json!({});
                }
                let n = self.usage[&a.id]["n"].as_i64().unwrap_or(0) + 1;
                self.usage[&a.id] = serde_json::json!({ "n": n, "t": now });
                let _ = std::fs::write(usage_path(), self.usage.to_string());
                Act::Launch(ix)
            }
            Kind::Calc(v) => copy(&v),
            Kind::Answer(v) if v.is_empty() => Act::None,
            Kind::Answer(v) => copy(&v),
            // back from the minimized drawer onto the active workspace (windows-like.lua), like the switcher
            Kind::Win(addr, true) => Act::Run(vec!["sh".into(), "-c".into(), format!("hyprctl eval \"MistRestore('0x{}', $(hyprctl activeworkspace -j | jq .id))\"", addr.trim_start_matches("0x"))]),
            Kind::Win(addr, false) => Act::Run(crate::switcher::hypr(&format!("hl.dispatch(hl.dsp.focus({{ window = \"address:0x{}\" }})); hl.dispatch(hl.dsp.window.bring_to_top())", addr.trim_start_matches("0x")))),
            Kind::Emoji(g) => type_emoji(&g),
            Kind::Cmd(c) => Act::Run(c),
            Kind::File(p) => Act::Run(vec!["xdg-open".into(), p]),
            Kind::Web(q) => {
                let enc: String = q.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
                Act::Run(vec!["xdg-open".into(), format!("https://www.google.com/search?q={enc}")])
            }
        }
    }
}

impl Pane for Spotlight {
    fn name(&self) -> &'static str {
        if self.as_emoji { "emoji" } else { "spotlight" }
    }
    fn namespace(&self) -> &'static str {
        "mist-spotlight"
    }
    // the currency rates arrive: one repaint a second while they are fetched
    fn slow(&mut self) -> bool {
        crate::quick::fetching()
    }
    fn animating(&self) -> bool {
        self.h.running()
    }
    fn seed(&mut self, q: &str) {
        self.field.set(q);
    }
    fn paint(&mut self, c: &mut Canvas, cx: &mut Ctx) {
        let t = &mut *cx.t;
        c.clear();
        self.rows.clear();
        let emode = self.emoji_mode();
        let res = self.results(cx.apps);
        let ems: Vec<Value> = self.emoji_results().into_iter().cloned().collect();
        let n = if emode { ems.len() } else { res.len() };
        let w = 680.0;
        let x0 = ((c.w() - w) / 2.0).round();
        let y0 = (c.h() * 0.31).round();
        let cell = ((w - 16.0 - 8.0) / 10.0).floor();
        let cat_bar_h = if emode { 38.0 } else { 0.0 };
        let grid_max_h = 340.0;
        let grid_h = if emode {
            if n > 0 {
                (((n + 9) / 10) as f32 * cell).min(grid_max_h).max(cell)
            } else {
                cell
            }
        } else {
            0.0
        };
        let body_h = if emode {
            cat_bar_h + grid_h + 8.0
        } else {
            n as f32 * 48.0 + 4.0
        };
        let want = 60.0 + if n > 0 || emode { body_h + 9.0 } else { 0.0 };
        if (self.h.target() - want).abs() > 0.5 {
            self.h.set(want, 160.0, Ease::OutCubic);
        }
        let h = self.h.value();
        self.card = (x0, y0, w, h);
        glass(c, x0, y0, w, h, 30.0, 0.74);
        // the capsule
        c.icon(t, x0 + 22.0 + 11.0, y0 + 30.0, "search", 22.0, T2);
        let fs = Style::ui(24.0, 400.0);
        let fx = x0 + 22.0 + 22.0 + 14.0;
        let fw = w - (fx - x0) - 22.0;
        // caret, selection, scroll (the typed text as typed, never translated; the placeholder translated)
        self.field.paint(c, t, fx, y0, fw, 60.0, &fs, T1, "Szukaj w Spotlight", true, false);
        if (n > 0 || emode) && h > 62.0 {
            crate::desktop::rect(c, x0 + 16.0, y0 + 60.0, w - 32.0, 1.0, 0.0, HAIR);
        }
        // the body, clipped to the animated sheet
        let mut l = Canvas::new((w - 16.0) as u32, body_h.max(1.0) as u32);
        let (bx, by) = (x0 + 8.0, y0 + 65.0);
        let lp = (self.ptr.0 - bx, self.ptr.1 - by);
        if emode {
            self.cat_rows.clear();
            let n_cats = CATEGORIES.len();
            let pad = 4.0;
            let tab_gap = 4.0;
            let avail_w = w - 16.0 - pad * 2.0;
            let tab_w = ((avail_w - (n_cats as f32 - 1.0) * tab_gap) / n_cats as f32).floor();
            let tab_h = 28.0;
            for (ci, (label, _, _)) in CATEGORIES.iter().enumerate() {
                let tx = pad + ci as f32 * (tab_w + tab_gap);
                let ty = 4.0;
                let is_sel = ci == self.cat_sel;
                let is_hov = inside(lp, (tx, ty, tab_w, tab_h));
                if is_sel {
                    crate::desktop::rect(&mut l, tx, ty, tab_w, tab_h, 8.0, SOFT);
                } else if is_hov {
                    crate::desktop::rect(&mut l, tx, ty, tab_w, tab_h, 8.0, FILL);
                }
                if ci == 0 {
                    let ts = Style::ui(11.0, 500.0);
                    let tw = t.width(label, &ts);
                    let th = crate::desktop::line_h(t, &ts);
                    crate::desktop::text(&mut l, t, tx + (tab_w - tw) / 2.0, ty + (tab_h - th) / 2.0, label, &ts, if is_sel { T1 } else { T2 }, false, None);
                } else {
                    let ts = Style::ui(16.0, 400.0);
                    let tw = t.width(label, &ts);
                    let th = crate::desktop::line_h(t, &ts);
                    crate::desktop::text(&mut l, t, tx + (tab_w - tw) / 2.0, ty + (tab_h - th) / 2.0, label, &ts, Rgba(1.0, 1.0, 1.0, 1.0), false, None);
                }
                self.cat_rows.push(((bx + tx, by + ty, tab_w, tab_h), ci));
            }
            crate::desktop::rect(&mut l, 4.0, cat_bar_h - 2.0, w - 24.0, 1.0, 0.0, HAIR);

            let cols = 10usize;
            let grid_top = cat_bar_h + 4.0;
            let rows_vis = ((grid_h) / cell).floor().max(1.0) as usize;
            let row_sel = self.sel / cols;
            if row_sel < self.etop {
                self.etop = row_sel;
            }
            if row_sel >= self.etop + rows_vis {
                self.etop = row_sel + 1 - rows_vis;
            }
            for (i, e) in ems.iter().enumerate() {
                let (r, col) = (i / cols, i % cols);
                if r < self.etop || r >= self.etop + rows_vis {
                    continue;
                }
                let (ex, ey) = (4.0 + col as f32 * cell, grid_top + (r - self.etop) as f32 * cell);
                let hov = inside(lp, (ex, ey, cell - 4.0, cell - 4.0));
                if i == self.sel {
                    crate::desktop::rect(&mut l, ex, ey, cell - 4.0, cell - 4.0, 12.0, SOFT);
                } else if hov {
                    crate::desktop::rect(&mut l, ex, ey, cell - 4.0, cell - 4.0, 12.0, FILL);
                }
                let g = e["emoji"].as_str().unwrap_or("");
                let es = Style::ui(30.0, 400.0);
                let gw = t.width(g, &es);
                let gh = crate::desktop::line_h(t, &es);
                crate::desktop::text(&mut l, t, ex + (cell - 4.0 - gw) / 2.0, ey + (cell - 4.0 - gh) / 2.0, g, &es, Rgba(1.0, 1.0, 1.0, 1.0), false, None);
                self.rows.push(((bx + ex, by + ey, cell - 4.0, cell - 4.0), i));
            }
        } else {
            for (i, r) in res.iter().enumerate() {
                let ry = i as f32 * 48.0;
                let on = i == self.sel;
                let rw = w - 16.0;
                if on {
                    crate::desktop::rect(&mut l, 0.0, ry, rw, 48.0, 12.0, SOFT);
                } else if inside(lp, (0.0, ry, rw, 48.0)) {
                    crate::desktop::rect(&mut l, 0.0, ry, rw, 48.0, 12.0, FILL);
                }
                let (ix, iy) = (10.0, ry + 8.0);
                match &r.kind {
                    Kind::App(_) => {
                        let pm = cx.imgs.get(&r.icon, 32, cx.icons).or_else(|| cx.imgs.get("application-x-executable", 32, cx.icons));
                        if let Some(pm) = pm {
                            crate::img::draw(&mut l, &pm, ix, iy, 32.0, 32.0, 0.0, false, 1.0);
                        }
                    }
                    // a window: its app's icon, else a window glyph
                    Kind::Win(..) => match cx.imgs.get(&r.icon, 32, cx.icons) {
                        Some(pm) => crate::img::draw(&mut l, &pm, ix, iy, 32.0, 32.0, 0.0, false, 1.0),
                        None => {
                            crate::desktop::rect(&mut l, ix, iy, 32.0, 32.0, 9.0, FILL2);
                            l.icon(t, ix + 16.0, iy + 16.0, "window", 18.0, T1);
                        }
                    },
                    Kind::Emoji(g) => {
                        crate::desktop::rect(&mut l, ix, iy, 32.0, 32.0, 9.0, FILL2);
                        let es = Style::ui(20.0, 400.0);
                        let gw = t.width(g, &es);
                        let gh = crate::desktop::line_h(t, &es);
                        crate::desktop::text(&mut l, t, ix + 16.0 - gw / 2.0, iy + 16.0 - gh / 2.0, g, &es, Rgba(1.0, 1.0, 1.0, 1.0), false, None);
                    }
                    Kind::Calc(_) => {
                        crate::desktop::rect(&mut l, ix, iy, 32.0, 32.0, 9.0, Rgba(236.0 / 255.0, 212.0 / 255.0, 142.0 / 255.0, 0.18));
                        l.icon(t, ix + 16.0, iy + 16.0, &r.icon, 18.0, YELLOW);
                    }
                    _ => {
                        crate::desktop::rect(&mut l, ix, iy, 32.0, 32.0, 9.0, FILL2);
                        l.icon(t, ix + 16.0, iy + 16.0, &r.icon, 18.0, T1);
                    }
                }
                let ts = Style::ui(if matches!(r.kind, Kind::Calc(_)) { 18.0 } else { 15.0 }, 560.0);
                let ss = Style::ui(12.0, 450.0);
                let (h1, h2) = (crate::desktop::line_h(t, &ts), crate::desktop::line_h(t, &ss));
                let ty = ry + (48.0 - h1 - h2) / 2.0;
                let tx = ix + 32.0 + 12.0;
                let maxw = rw - tx - 14.0 - 24.0;
                crate::desktop::text(&mut l, t, tx, ty, &r.title, &ts, T1, false, Some(maxw));
                crate::desktop::text(&mut l, t, tx, ty + h1, &r.sub, &ss, T3, false, Some(maxw));
                if on {
                    let hs = Style::ui(15.0, 450.0);
                    let hw = t.width("↵", &hs);
                    let hh = crate::desktop::line_h(t, &hs);
                    crate::desktop::text(&mut l, t, rw - 14.0 - hw, ry + (48.0 - hh) / 2.0, "↵", &hs, T3, false, None);
                }
                self.rows.push(((bx, by + ry, rw, 48.0), i));
            }
        }
        let clip_h = (h - 65.0).max(0.0);
        if clip_h > 0.0 {
            if let Some(rect) = tiny_skia::Rect::from_xywh(bx, by, w - 16.0, clip_h) {
                let mut mask = tiny_skia::Mask::new(c.pm.width(), c.pm.height()).unwrap();
                mask.fill_path(&tiny_skia::PathBuilder::from_rect(rect), tiny_skia::FillRule::Winding, false, tiny_skia::Transform::identity());
                c.pm.draw_pixmap(bx as i32, by as i32, l.pm.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), Some(&mask));
            }
        }
        glass_rim(c, x0, y0, w, h, 30.0);
        // the selected emoji's name under the grid
        if emode {
            if let Some(e) = ems.get(self.sel) {
                let lh13 = lh(t, 13.0, 450.0);
                let _ = lh13;
                let name = e["name"].as_str().unwrap_or("");
                let cat_name = CATEGORIES.get(self.cat_sel).map(|c| c.2).unwrap_or("");
                let label = if cat_name.is_empty() {
                    name.to_string()
                } else {
                    format!("{name}  ·  {cat_name}")
                };
                txt_c(c, t, x0 + w / 2.0, y0 + h + 10.0, &label, 13.0, 450.0, T2, w);
            }
        }
    }
    fn pointer(&mut self, ev: Ptr, x: f32, y: f32, cx: &mut Ctx) -> Act {
        self.ptr = (x, y);
        let cat_hit = self.cat_rows.iter().find(|r| inside((x, y), r.0)).map(|r| r.1);
        let row = self.rows.iter().find(|r| inside((x, y), r.0)).map(|r| r.1);
        match ev {
            Ptr::Motion => {
                if let Some(r) = row {
                    if !self.emoji_mode() && r != self.sel {
                        self.sel = r;
                    }
                }
                Act::Redraw
            }
            Ptr::Press(_) => {
                self.pressed_outside = !inside((x, y), self.card);
                Act::None
            }
            Ptr::Release(_) => {
                if let Some(ci) = cat_hit {
                    if self.cat_sel != ci {
                        self.cat_sel = ci;
                        self.sel = 0;
                        self.etop = 0;
                        return Act::Redraw;
                    }
                }
                match row {
                    Some(r) => self.activate(r, cx.apps),
                    None if self.pressed_outside => Act::Close,
                    _ => Act::None,
                }
            }
            Ptr::Wheel(dy) if self.emoji_mode() => {
                let n = self.count(cx.apps);
                self.sel = ((self.sel as i32 + 10 * dy.signum() as i32).max(0) as usize).min(n.saturating_sub(1));
                Act::Redraw
            }
            _ => Act::None,
        }
    }
    fn key(&mut self, ev: &KeyEvent, cx: &mut Ctx) -> Act {
        let n = self.count(cx.apps);
        let cols = if self.emoji_mode() { 10 } else { 1 };
        match ev.keysym {
            Keysym::Escape => Act::Close,
            Keysym::Tab if self.emoji_mode() => {
                self.cat_sel = (self.cat_sel + 1) % CATEGORIES.len();
                self.sel = 0;
                self.etop = 0;
                Act::Redraw
            }
            Keysym::ISO_Left_Tab if self.emoji_mode() => {
                self.cat_sel = if self.cat_sel == 0 { CATEGORIES.len() - 1 } else { self.cat_sel - 1 };
                self.sel = 0;
                self.etop = 0;
                Act::Redraw
            }
            Keysym::Down => {
                self.sel = (self.sel + cols).min(n.saturating_sub(1));
                Act::Redraw
            }
            Keysym::Up => {
                self.sel = self.sel.saturating_sub(cols);
                Act::Redraw
            }
            Keysym::Right if self.emoji_mode() => {
                self.sel = (self.sel + 1).min(n.saturating_sub(1));
                Act::Redraw
            }
            Keysym::Left if self.emoji_mode() => {
                self.sel = self.sel.saturating_sub(1);
                Act::Redraw
            }
            Keysym::Return | Keysym::KP_Enter => self.activate(self.sel, cx.apps),
            _ => {
                match search_key(&mut self.field, ev, cx.ctrl, cx.shift) {
                    (_, true) => {
                        self.sel = 0;
                        self.etop = 0;
                        Act::Redraw
                    }
                    (true, false) => Act::Redraw,
                    _ => Act::None,
                }
            }
        }
    }
}

#[cfg(test)]
mod file_tests {
    use super::*;
    #[test]
    fn files_walk_and_rank() {
        let d = std::env::temp_dir().join(format!("mist-spot-{}", std::process::id()));
        for p in ["Dokumenty/Raport roczny.pdf", "Dokumenty/stare/raport-2019.odt", "Dokumenty/.ukryty/raport.txt", "Dokumenty/node_modules/raport.js", "Obrazy/wakacje.jpg"] {
            let f = d.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(&f, "").unwrap();
        }
        let mut out = Vec::new();
        walk(&d, 5, &mut out);
        let names: Vec<&str> = out.iter().map(|f| f.0.as_str()).collect();
        assert!(names.contains(&"raport roczny.pdf") && names.contains(&"raport-2019.odt"), "{names:?}");
        assert!(!out.iter().any(|f| f.1.contains("/.ukryty/") || f.1.contains("node_modules")), "{names:?}");
        let l: FileList = Default::default();
        let _ = l.set(out);
        *FILES.lock().unwrap() = Some(l);
        let r = file_results(&norm("rapo"));
        assert_eq!(r.len(), 2);
        // a prefix of the name first, the nearer path first among equals
        assert_eq!(r[0].title, "Raport roczny.pdf");
        assert!(matches!(&r[0].kind, Kind::File(p) if p.ends_with("Raport roczny.pdf")));
        assert!(file_results("wakac").iter().all(|r| r.icon == "file"));
        *FILES.lock().unwrap() = None;
        let _ = std::fs::remove_dir_all(&d);
    }
}
