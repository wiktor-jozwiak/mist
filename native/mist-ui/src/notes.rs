// Mist Notes: a plain text editor. The list on the left is ~/Dokumenty/Notatki; those notes save themselves (when
// another is picked and on close). A file opened from elsewhere is saved with Ctrl+S, and closing it unsaved asks.
// Keys: Ctrl+N new, Ctrl+S save, Ctrl+A/C/X/V, Ctrl+Z, arrows, Home/End, PageUp/Down, Shift selects.
//   mist-ui-bin notes [file]  ·  notes --png out.png [file]
use crate::appwin::{Cx, Ev, LEFT};
use crate::edit::{clip_text, copy_text, paste_text};
use crate::gfx::Canvas;
use crate::mini::{self, acc, dim, fg, fill, Hits, Mini};
use crate::chrome::{self, TOP};
use crate::text::{Style, Text};
use smithay_client_toolkit::seat::keyboard::Keysym;
use smithay_client_toolkit::seat::pointer::CursorIcon;
use std::path::{Path, PathBuf};

const SIDE: f32 = 240.0;
const NOTES_TOP: f32 = 126.0;
const ROW: f32 = 48.0;
const LINE: f32 = 22.0;
const FOOT: f32 = 30.0;
// a note, not a log file: the whole text is in memory and measured line by line
const MAX: u64 = 512 * 1024;

// (line, byte column)
type Pos = (usize, usize);

#[derive(Default)]
pub struct Buffer {
    lines: Vec<String>,
    cur: Pos,
    anchor: Pos,
    undo: Vec<(Vec<String>, Pos)>,
    // the last change was typing: the next letter joins its undo step
    typing: bool,
    crlf: bool,
    dirty: bool,
}

impl Buffer {
    pub fn new(text: &str) -> Buffer {
        let crlf = text.contains("\r\n");
        let lines: Vec<String> = text.replace("\r\n", "\n").split('\n').map(String::from).collect();
        Buffer { lines, crlf, ..Default::default() }
    }
    pub fn text(&self) -> String {
        self.lines.join(if self.crlf { "\r\n" } else { "\n" })
    }
    fn sel(&self) -> (Pos, Pos) {
        (self.cur.min(self.anchor), self.cur.max(self.anchor))
    }
    pub fn selected(&self) -> String {
        let (a, b) = self.sel();
        if a.0 == b.0 {
            return self.lines[a.0][a.1..b.1].to_string();
        }
        let mut s = self.lines[a.0][a.1..].to_string();
        for l in &self.lines[a.0 + 1..b.0] {
            s.push('\n');
            s.push_str(l);
        }
        s.push('\n');
        s.push_str(&self.lines[b.0][..b.1]);
        s
    }
    fn remember(&mut self, typing: bool) {
        if !(typing && self.typing) {
            self.undo.push((self.lines.clone(), self.cur));
            if self.undo.len() > 40 {
                self.undo.remove(0);
            }
        }
        self.typing = typing;
        self.dirty = true;
    }
    fn remove_selection(&mut self) {
        let (a, b) = self.sel();
        if a != b {
            let tail = self.lines[b.0][b.1..].to_string();
            self.lines[a.0].truncate(a.1);
            self.lines[a.0].push_str(&tail);
            self.lines.drain(a.0 + 1..=b.0);
        }
        (self.cur, self.anchor) = (a, a);
    }
    /// Type or paste over the selection.
    pub fn insert(&mut self, s: &str) {
        if self.lines.iter().map(String::len).sum::<usize>() + s.len() > MAX as usize {
            return;
        }
        self.remember(s.chars().count() == 1 && s != "\n" && self.cur == self.anchor);
        self.remove_selection();
        let tail = self.lines[self.cur.0].split_off(self.cur.1);
        for (i, part) in s.replace("\r\n", "\n").split('\n').enumerate() {
            if i > 0 {
                self.cur = (self.cur.0 + 1, 0);
                self.lines.insert(self.cur.0, String::new());
            }
            self.lines[self.cur.0].push_str(part);
            self.cur.1 += part.len();
        }
        self.lines[self.cur.0].push_str(&tail);
        self.anchor = self.cur;
    }
    fn delete(&mut self, forward: bool) {
        if self.cur == self.anchor {
            self.anchor = if forward { self.right(self.cur) } else { self.left(self.cur) };
            if self.anchor == self.cur {
                return;
            }
        }
        self.remember(false);
        self.remove_selection();
    }
    fn left(&self, p: Pos) -> Pos {
        match self.lines[p.0][..p.1].chars().next_back() {
            Some(c) => (p.0, p.1 - c.len_utf8()),
            None if p.0 > 0 => (p.0 - 1, self.lines[p.0 - 1].len()),
            None => p,
        }
    }
    fn right(&self, p: Pos) -> Pos {
        match self.lines[p.0][p.1..].chars().next() {
            Some(c) => (p.0, p.1 + c.len_utf8()),
            None if p.0 + 1 < self.lines.len() => (p.0 + 1, 0),
            None => p,
        }
    }
    fn go(&mut self, p: Pos, select: bool) {
        self.cur = p;
        if !select {
            self.anchor = p;
        }
        self.typing = false;
    }
    fn undo(&mut self) {
        if let Some((lines, cur)) = self.undo.pop() {
            (self.lines, self.cur, self.anchor, self.dirty, self.typing) = (lines, cur, cur, true, false);
        }
    }
}

/// Where a line breaks to fit `width`: the byte where each of its rows starts.
fn wrap(line: &str, width: f32, mut measure: impl FnMut(char) -> f32) -> Vec<usize> {
    let mut starts = vec![0];
    let (mut used, mut space) = (0.0, None::<usize>);
    for (i, c) in line.char_indices() {
        let w = measure(c);
        let from = starts.last().copied().unwrap_or(0);
        if used + w > width && i > from {
            // after the last space, else in the middle of the word
            let at = space.filter(|&s| s > from).unwrap_or(i);
            starts.push(at);
            used = line[at..i].chars().map(&mut measure).sum();
            space = None;
        }
        used += w;
        if c == ' ' {
            space = Some(i + 1);
        }
    }
    starts
}

fn note_style() -> Style {
    Style::ui(14.0, 420.0).verbatim()
}

fn notes_dir() -> PathBuf {
    mini::user_dir(&["Dokumenty", "Documents"], &crate::i18n::tr("Notatki"))
}

fn list_notes(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "txt" || x == "md"))
        .filter_map(|p| Some((p.metadata().ok()?.modified().ok()?, p)))
        .collect();
    v.sort_by(|a, b| b.cmp(a));
    v.into_iter().map(|x| x.1).take(200).collect()
}

// the text of a file this editor can write back without losing anything
fn read(p: &Path) -> Option<String> {
    let m = std::fs::metadata(p).ok()?;
    if !m.is_file() || m.len() > MAX {
        return None;
    }
    String::from_utf8(std::fs::read(p).ok()?).ok()
}

// a temporary file and a rename: a full disk leaves the old note whole
fn write(p: &Path, text: &str) -> std::io::Result<()> {
    let tmp = p.with_extension("mist-tmp");
    std::fs::write(&tmp, text)?;
    if let Ok(m) = std::fs::metadata(p) {
        let _ = std::fs::set_permissions(&tmp, m.permissions());
    }
    std::fs::rename(&tmp, p)
}

#[derive(Clone, Copy, PartialEq)]
enum Hit {
    New,
    Note(usize),
}

pub struct Notes {
    buf: Buffer,
    // None: a new note, no file yet
    path: Option<PathBuf>,
    dir: PathBuf,
    notes: Vec<PathBuf>,
    // rows on screen: (line, start byte, end byte)
    rows: Vec<(usize, usize, usize)>,
    scroll: f32,
    side_scroll: f32,
    follow: bool,
    drag: bool,
    ptr: (f32, f32),
    size: (f32, f32),
    hits: Hits<Hit>,
    status: String,
    // closing was refused once
    warned: bool,
    widths: std::collections::HashMap<char, f32>,
    text: Text,
}

impl Notes {
    pub fn new() -> Notes {
        let dir = notes_dir();
        let notes = list_notes(&dir);
        let mut n = Notes { buf: Buffer::new(""), path: None, notes, dir, rows: Vec::new(), scroll: 0.0, side_scroll: 0.0, follow: false, drag: false, ptr: (-1.0, -1.0), size: (820.0, 560.0), hits: Default::default(), status: String::new(), warned: false, widths: Default::default(), text: Text::new() };
        if let Some(p) = n.notes.first().cloned() {
            n.load(p);
        }
        n
    }
    fn own(&self) -> bool {
        self.path.as_ref().is_none_or(|p| p.parent() == Some(self.dir.as_path()))
    }
    fn save(&mut self) -> bool {
        if !self.buf.dirty {
            return true;
        }
        let path = self.path.clone().unwrap_or_else(|| self.dir.join(format!("{} {}.txt", crate::i18n::tr("Notatka"), mini::stamp())));
        match write(&path, &self.buf.text()) {
            Ok(()) => {
                self.buf.dirty = false;
                self.path = Some(path);
                self.notes = list_notes(&self.dir);
                self.status = "Zapisano".into();
                true
            }
            Err(_) => {
                self.status = "Nie udało się zapisać".into();
                false
            }
        }
    }
    // leave the current text: notes of the list save themselves; another file must be saved by hand first
    fn leave(&mut self) -> bool {
        if !self.buf.dirty || (self.path.is_none() && self.buf.text().trim().is_empty()) {
            return true;
        }
        if self.own() {
            return self.save();
        }
        let twice = std::mem::replace(&mut self.warned, true);
        self.status = "Niezapisane zmiany: Ctrl+S zapisuje, jeszcze raz porzuca".into();
        twice
    }
    fn load(&mut self, p: PathBuf) {
        match read(&p) {
            Some(text) => {
                self.buf = Buffer::new(&text);
                self.path = Some(p);
                self.status.clear();
            }
            None => self.status = "Nie da się otworzyć: to nie jest mały plik tekstowy".into(),
        }
        (self.scroll, self.warned) = (0.0, false);
    }
    fn area(&self) -> (f32, f32, f32, f32) {
        (SIDE + 28.0, TOP + 8.0, (self.size.0 - SIDE - 52.0).max(80.0), (self.size.1 - TOP - FOOT - 20.0).max(LINE))
    }
    fn layout(&mut self) {
        let (width, st) = (self.area().2, note_style());
        let (widths, text) = (&mut self.widths, &mut self.text);
        self.rows.clear();
        for (i, line) in self.buf.lines.iter().enumerate() {
            let starts = wrap(line, width, |c| *widths.entry(c).or_insert_with(|| text.width(c.encode_utf8(&mut [0; 4]), &st)));
            for (k, &from) in starts.iter().enumerate() {
                self.rows.push((i, from, starts.get(k + 1).copied().unwrap_or(line.len())));
            }
        }
    }
    fn cursor_row(&self) -> usize {
        let (l, c) = self.buf.cur;
        self.rows.iter().position(|r| r.0 == l && c >= r.1 && (c < r.2 || r.2 == self.buf.lines[l].len())).unwrap_or(0)
    }
    // the place in the text nearest to (x, row)
    fn pos_in(&mut self, row: usize, x: f32) -> Pos {
        let Some(&(l, from, to)) = self.rows.get(row) else { return (self.buf.lines.len() - 1, self.buf.lines.last().map_or(0, String::len)) };
        let (ax, st) = (self.area().0, note_style());
        let line = &self.buf.lines[l];
        let mut best = (from, f32::MAX);
        for i in line[from..to].char_indices().map(|x| from + x.0).chain([to]) {
            let d = (ax + self.text.width(&line[from..i], &st) - x).abs();
            if d < best.1 {
                best = (i, d);
            }
        }
        (l, best.0)
    }
    fn at(&mut self, x: f32, y: f32) -> Pos {
        let row = ((y - self.area().1 + self.scroll) / LINE).max(0.0) as usize;
        self.pos_in(row, x)
    }
    fn vertical(&mut self, rows: i32, select: bool) {
        let row = self.cursor_row();
        let (l, from, _) = self.rows[row];
        let x = self.area().0 + self.text.width(&self.buf.lines[l][from..self.buf.cur.1], &note_style());
        let to = (row as i32 + rows).clamp(0, self.rows.len() as i32 - 1) as usize;
        let p = self.pos_in(to, x);
        self.buf.go(p, select);
    }
    fn clamp(&mut self) {
        let height = self.area().3;
        if std::mem::take(&mut self.follow) {
            let y = self.cursor_row() as f32 * LINE;
            self.scroll = self.scroll.min(y).max(y + LINE - height);
        }
        self.scroll = self.scroll.clamp(0.0, (self.rows.len() as f32 * LINE - height).max(0.0));
    }
    fn key(&mut self, k: Keysym, s: Option<String>, ctrl: bool, shift: bool) {
        self.follow = true;
        let b = &mut self.buf;
        let cur = b.cur;
        match k {
            Keysym::s if ctrl => {
                self.save();
            }
            Keysym::n if ctrl => self.new_note(),
            Keysym::a if ctrl => (b.anchor, b.cur) = ((0, 0), (b.lines.len() - 1, b.lines.last().map_or(0, String::len))),
            Keysym::c if ctrl => copy_text(&b.selected()),
            Keysym::x if ctrl && b.cur != b.anchor => {
                copy_text(&b.selected());
                b.delete(false);
            }
            Keysym::v if ctrl => {
                let p = paste_text();
                if !p.is_empty() {
                    b.insert(&p);
                }
            }
            Keysym::z if ctrl => b.undo(),
            Keysym::Left => {
                let p = b.left(cur);
                b.go(p, shift)
            }
            Keysym::Right => {
                let p = b.right(cur);
                b.go(p, shift)
            }
            Keysym::Up => self.vertical(-1, shift),
            Keysym::Down => self.vertical(1, shift),
            Keysym::Page_Up => self.vertical(-((self.area().3 / LINE) as i32), shift),
            Keysym::Page_Down => self.vertical((self.area().3 / LINE) as i32, shift),
            Keysym::Home => {
                let p = if ctrl { (0, 0) } else { (cur.0, 0) };
                b.go(p, shift)
            }
            Keysym::End => {
                let l = if ctrl { b.lines.len() - 1 } else { cur.0 };
                let p = (l, b.lines[l].len());
                b.go(p, shift)
            }
            Keysym::BackSpace => b.delete(false),
            Keysym::Delete => b.delete(true),
            Keysym::Return | Keysym::KP_Enter => b.insert("\n"),
            Keysym::Tab => b.insert("    "),
            _ if !ctrl => {
                let typed: String = s.unwrap_or_default().chars().filter(|c| !c.is_control()).collect();
                if !typed.is_empty() {
                    b.insert(&typed);
                }
            }
            _ => {}
        }
    }
    fn new_note(&mut self) {
        if self.leave() {
            (self.buf, self.path, self.scroll, self.warned) = (Buffer::new(""), None, 0.0, false);
            self.status.clear();
        }
    }
}

impl Mini for Notes {
    fn about(&self) -> (&'static str, &'static str, &'static str, (u32, u32), (u32, u32)) {
        ("notes", "mist-notes", "Notatnik", (820, 560), (520, 320))
    }
    fn open(&mut self, args: Vec<String>, _cx: &mut Cx) {
        if let Some(p) = args.first().map(PathBuf::from) {
            if self.leave() {
                self.load(p);
            }
        }
    }
    fn closing(&mut self) -> bool {
        self.leave()
    }
    fn grabbable(&self, p: (f32, f32)) -> bool {
        p.1 < TOP && self.hits.at(p).is_none()
    }
    fn paint(&mut self, c: &mut Canvas, t: &mut Text) {
        self.size = (c.w(), c.h());
        self.hits.clear();
        self.layout();
        self.clamp();
        let (ax, ay, aw, ah) = self.area();
        let st = note_style();
        let accent = acc();
        // ---- the text
        let (a, b) = self.buf.sel();
        let first = (self.scroll / LINE) as usize;
        let cursor_row = self.cursor_row();
        for (n, &(l, from, to)) in self.rows.iter().enumerate().skip(first).take((ah / LINE) as usize + 2) {
            let y = ay + n as f32 * LINE - self.scroll;
            let line = &self.buf.lines[l];
            if a != b && (a.0, a.1) <= (l, to) && (b.0, b.1) >= (l, from) {
                let s = if a.0 == l { a.1.clamp(from, to) } else { from };
                let e = if b.0 == l { b.1.clamp(from, to) } else { to };
                let x0 = self.text.width(&line[from..s], &st);
                // a selected line break shows as a little more
                let x1 = self.text.width(&line[from..e], &st) + if l < b.0 && to == line.len() { 6.0 } else { 0.0 };
                c.rrect(ax + x0, y, (x1 - x0).max(0.0), LINE, 3.0, accent.alpha(0.45));
            }
            clip_text(c, t, ax, y + LINE / 2.0, ax, aw + 12.0, &line[from..to], &st, fg());
            if n == cursor_row {
                let x = ax + self.text.width(&line[from..self.buf.cur.1.max(from)], &st);
                c.rrect(x, y + 2.0, 2.0, LINE - 4.0, 1.0, accent);
            }
        }
        // the lines scrolled past the text's edges
        chrome::restore(c, [SIDE, 0.0, c.w() - SIDE, ay]);
        chrome::restore(c, [SIDE, ay + ah, c.w() - SIDE, c.h() - ay - ah]);
        c.rrect(SIDE, 0.0, 1.0, c.h(), 0.0, fill(0.07));
        let name = self.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        clip_text(c, t, ax, 24.0, ax, aw, &name, &Style::ui(13.0, 600.0).verbatim(), dim());
        // ---- the list
        chrome::heading(c, t, 24.0, 90.0, "Notatki");
        let r = chrome::fab(c, t, self.ptr, SIDE - 32.0, 90.0, "plus");
        self.hits.add(r[0], r[1], r[2], r[3], Hit::New);
        let bottom = c.h() - 8.0;
        self.side_scroll = self.side_scroll.clamp(0.0, (self.notes.len() as f32 * ROW - (bottom - NOTES_TOP)).max(0.0));
        for (i, p) in self.notes.iter().enumerate() {
            let y = NOTES_TOP + i as f32 * ROW - self.side_scroll;
            if y < NOTES_TOP - 1.0 || y + ROW > bottom + 1.0 {
                continue;
            }
            let r = [14.0, y + 2.0, SIDE - 28.0, ROW - 4.0];
            chrome::row_bg(c, r, self.path.as_deref() == Some(p.as_path()), chrome::inside(r, self.ptr));
            chrome::hair(c, 24.0, y + ROW, SIDE - 48.0);
            let name = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            clip_text(c, t, 24.0, y + ROW / 2.0, 24.0, SIDE - 48.0, &name, &Style::ui(14.0, 550.0).verbatim(), fg());
            self.hits.add(r[0], r[1], r[2], r[3], Hit::Note(i));
        }
        // ---- status
        let fy = c.h() - FOOT / 2.0 - 2.0;
        let small = Style::ui(12.0, 450.0);
        let mut x = SIDE + 28.0;
        if !self.own() {
            let name = self.path.as_ref().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
            x += c.text(t, x, fy, &name, &Style::ui(12.0, 450.0).verbatim(), dim()) + 12.0;
        }
        let state = if !self.status.is_empty() && (!self.buf.dirty || self.warned) { self.status.as_str() } else if self.buf.dirty { "Niezapisane" } else { "" };
        c.text(t, x, fy, state, &small, dim());
    }
    fn event(&mut self, ev: Ev, cx: &mut Cx) -> bool {
        match ev {
            Ev::Motion(x, y) => {
                self.ptr = (x, y);
                cx.cursor(if x > SIDE && y > TOP { CursorIcon::Text } else { CursorIcon::Default });
                if self.drag {
                    let p = self.at(x, y);
                    self.buf.go(p, true);
                    self.follow = true;
                    return true;
                }
                x < SIDE || y < TOP
            }
            Ev::Press(x, y, LEFT, clicks) => {
                match self.hits.at((x, y)) {
                    Some(Hit::New) => self.new_note(),
                    Some(Hit::Note(i)) => {
                        if let Some(p) = self.notes.get(i).cloned() {
                            if self.path.as_deref() != Some(p.as_path()) && self.leave() {
                                self.load(p);
                            }
                        }
                    }
                    None if x > SIDE && y > TOP => {
                        let p = self.at(x, y);
                        self.buf.go(p, cx.mods.shift);
                        if clicks >= 3 {
                            let len = self.buf.lines[p.0].len();
                            (self.buf.anchor, self.buf.cur) = ((p.0, 0), (p.0, len));
                        } else if clicks == 2 {
                            let word = |c: char| c.is_alphanumeric() || c == '_';
                            let line = &self.buf.lines[p.0];
                            let from = line[..p.1].trim_end_matches(word).len();
                            let to = line.len() - line[p.1..].trim_start_matches(word).len();
                            (self.buf.anchor, self.buf.cur) = ((p.0, from), (p.0, to));
                        }
                        self.drag = clicks == 1;
                    }
                    None => {}
                }
                true
            }
            Ev::Release(..) => {
                self.drag = false;
                false
            }
            Ev::Scroll(x, _, dy) => {
                if x < SIDE {
                    self.side_scroll += dy;
                } else {
                    self.scroll += dy;
                }
                true
            }
            Ev::Key(k, s) => {
                self.key(k, s, cx.mods.ctrl, cx.mods.shift);
                self.layout();
                self.clamp();
                true
            }
            Ev::Drop(_, _, uris) => {
                if let Some(p) = uris.iter().filter_map(|u| u.strip_prefix("file://")).map(PathBuf::from).find(|p| p.is_file()) {
                    if self.leave() {
                        self.load(p);
                    }
                }
                true
            }
            _ => false,
        }
    }
}

pub fn run(args: &[String]) -> i32 {
    if args.first().map(String::as_str) == Some("--png") {
        let Some(out) = args.get(1) else { return 2 };
        let mut n = Notes::new();
        if let Some(p) = args.get(2) {
            n.load(PathBuf::from(p));
        }
        return mini::png(n, out);
    }
    mini::run(Notes::new(), args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editing() {
        let mut b = Buffer::new("zażółć\r\ngęślą");
        assert_eq!(b.text(), "zażółć\r\ngęślą");
        b.cur = (0, b.lines[0].len());
        b.anchor = b.cur;
        for c in [" ", "j", "a"] {
            b.insert(c);
        }
        assert_eq!(b.lines[0], "zażółć ja");
        b.undo();
        assert_eq!(b.lines[0], "zażółć");
        // a selection over two lines, then one undo brings it back
        (b.anchor, b.cur) = ((0, 2), (1, 1));
        assert_eq!(b.selected(), "żółć\ng");
        b.insert("X\nY");
        assert_eq!(b.text(), "zaX\r\nYęślą");
        b.undo();
        assert_eq!(b.text(), "zażółć\r\ngęślą");
        // backspace at a line's start joins it with the one before
        (b.anchor, b.cur) = ((1, 0), (1, 0));
        b.delete(false);
        assert_eq!(b.lines, ["zażółćgęślą"]);
    }

    #[test]
    fn wrapping() {
        let w = |_| 1.0;
        assert_eq!(wrap("aaa bbb ccc", 8.0, w), [0, 8]);
        assert_eq!(wrap("abcdefgh", 3.0, w), [0, 3, 6]);
        assert_eq!(wrap("", 3.0, w), [0]);
    }
}
