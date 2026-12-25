// Mist Disk Usage: what takes the space. One walk of the home folder (or the folder given) on a thread, staying on
// its filesystem and not following links; click a folder to look inside, Backspace goes up.
//   mist-ui-bin disk [folder]  ·  disk --png out.png [folder]
use crate::appwin::{self, Cx, Ev, LEFT};
use crate::edit::clip_text;
use crate::gfx::Canvas;
use crate::mini::{self, acc, dim, fg, fill, Hits, Mini};
use crate::chrome;
use crate::text::{Style, Text};
use smithay_client_toolkit::seat::keyboard::Keysym;
use std::any::Any;
use std::collections::HashSet;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const ROW: f32 = 48.0;
const TOP: f32 = 140.0;
const FOOT: f32 = 52.0;
// smaller files are summed into one line: a home holds millions, and nobody picks them one by one
const SMALL: u64 = 1 << 20;

#[derive(Default, Debug)]
pub struct Node {
    name: String,
    size: u64,
    dir: bool,
    // the sum of the small files (no path of its own)
    rest: bool,
    kids: Vec<Node>,
}

pub fn scan(path: &Path, name: String, dev: u64, seen: &mut HashSet<u64>, count: &AtomicU64, depth: u32) -> Node {
    let mut node = Node { name, dir: true, ..Default::default() };
    let mut small = 0;
    for e in std::fs::read_dir(path).into_iter().flatten().flatten() {
        let Ok(m) = e.metadata() else { continue };
        // (metadata of an entry is the link's own, so links are never followed)
        if m.dev() != dev || (!m.is_dir() && m.nlink() > 1 && !seen.insert(m.ino())) {
            continue;
        }
        count.fetch_add(1, Ordering::Relaxed);
        let bytes = m.blocks() * 512;
        if m.is_dir() {
            let child = if depth < 64 { scan(&e.path(), e.file_name().to_string_lossy().into_owned(), dev, seen, count, depth + 1) } else { Node::default() };
            node.size += child.size + bytes;
            if child.size >= SMALL {
                node.kids.push(child);
            } else {
                small += child.size + bytes;
            }
        } else {
            node.size += bytes;
            if bytes >= SMALL {
                node.kids.push(Node { name: e.file_name().to_string_lossy().into_owned(), size: bytes, ..Default::default() });
            } else {
                small += bytes;
            }
        }
    }
    if small > 0 {
        node.kids.push(Node { name: "Drobne pliki i foldery".into(), size: small, rest: true, ..Default::default() });
    }
    node.kids.sort_by_key(|k| std::cmp::Reverse(k.size));
    node
}

pub fn size(b: u64) -> String {
    let b = b as f64;
    if b >= 1e9 { format!("{:.1} GB", b / 1e9) } else if b >= 1e6 { format!("{:.0} MB", b / 1e6) } else { format!("{:.0} kB", b / 1e3) }
}

// (free, total) bytes of the filesystem holding `p`
fn space(p: &Path) -> (u64, u64) {
    let Ok(c) = std::ffi::CString::new(p.as_os_str().as_encoded_bytes()) else { return (0, 0) };
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(c.as_ptr(), &mut s) } != 0 {
        return (0, 0);
    }
    (s.f_bavail * s.f_frsize, s.f_blocks * s.f_frsize)
}

#[derive(Clone, Copy, PartialEq)]
enum Hit {
    Up,
    Again,
    Row(usize),
    Open,
    Trash,
    // 0: the home folder, 1: the whole system disk
    Place(u8),
}

struct Done(Node);

pub struct Disk {
    root: PathBuf,
    tree: Option<Node>,
    // the indexes down from the root to the folder shown
    at: Vec<usize>,
    selected: Option<usize>,
    armed: bool,
    count: Arc<AtomicU64>,
    scanning: bool,
    free: (u64, u64),
    status: String,
    scroll: f32,
    ptr: (f32, f32),
    size: (f32, f32),
    hits: Hits<Hit>,
}

impl Disk {
    pub fn new(root: PathBuf) -> Disk {
        Disk { root, tree: None, at: Vec::new(), selected: None, armed: false, count: Default::default(), scanning: false, free: (0, 0), status: String::new(), scroll: 0.0, ptr: (-1.0, -1.0), size: (640.0, 560.0), hits: Default::default() }
    }
    fn start(&mut self, cx: &mut Cx) {
        if self.scanning {
            return;
        }
        (self.tree, self.at, self.selected, self.scanning, self.scroll) = (None, Vec::new(), None, true, 0.0);
        self.count = Default::default();
        self.free = space(&self.root);
        let (root, count, tx) = (self.root.clone(), self.count.clone(), cx.tx.clone());
        std::thread::spawn(move || {
            let dev = std::fs::metadata(&root).map(|m| m.dev()).unwrap_or(0);
            let node = scan(&root, String::new(), dev, &mut HashSet::new(), &count, 0);
            let _ = tx.send(Box::new(Done(node)));
        });
    }
    // the folder shown and its path
    fn here(&self) -> Option<(&Node, PathBuf)> {
        let mut n = self.tree.as_ref()?;
        let mut p = self.root.clone();
        for &i in &self.at {
            n = n.kids.get(i)?;
            p.push(&n.name);
        }
        Some((n, p))
    }
    fn chosen(&self) -> Option<PathBuf> {
        let (n, p) = self.here()?;
        let k = n.kids.get(self.selected?)?;
        (!k.rest).then(|| p.join(&k.name))
    }
    fn up(&mut self) {
        if self.at.pop().is_some() {
            (self.selected, self.armed, self.scroll) = (None, false, 0.0);
        }
    }
    // take the deleted node and its size out of the tree
    fn forget(&mut self, i: usize) {
        let Some(tree) = &mut self.tree else { return };
        let mut n = tree;
        let mut gone = 0;
        // the size first, then the same walk again to take it off every parent
        {
            let mut m = &*n;
            for &k in &self.at {
                m = &m.kids[k];
            }
            if let Some(k) = m.kids.get(i) {
                gone = k.size;
            }
        }
        for &k in &self.at {
            n.size = n.size.saturating_sub(gone);
            n = &mut n.kids[k];
        }
        n.size = n.size.saturating_sub(gone);
        if i < n.kids.len() {
            n.kids.remove(i);
        }
    }
    fn act(&mut self, h: Hit, cx: &mut Cx) {
        let armed = std::mem::take(&mut self.armed);
        match h {
            Hit::Up => self.up(),
            Hit::Place(k) => {
                let root = if k == 0 { PathBuf::from(std::env::var("HOME").unwrap_or_default()) } else { PathBuf::from("/") };
                // a scan under way finishes first
                if !self.scanning && (root != self.root || !self.at.is_empty()) {
                    self.root = root;
                    self.start(cx);
                }
            }
            Hit::Again => self.start(cx),
            Hit::Row(i) => {
                let dir = self.here().and_then(|(n, _)| n.kids.get(i)).is_some_and(|k| k.dir);
                if self.selected == Some(i) && dir {
                    self.at.push(i);
                    (self.selected, self.scroll) = (None, 0.0);
                } else {
                    self.selected = Some(i);
                }
                self.status.clear();
            }
            Hit::Open => {
                if let Some(p) = self.chosen().or_else(|| self.here().map(|h| h.1)) {
                    appwin::spawn(&[&crate::paths::self_bin(), "files", &p.to_string_lossy()]);
                }
            }
            Hit::Trash => {
                let (Some(p), Some(i)) = (self.chosen(), self.selected) else { return };
                if !armed {
                    self.armed = true;
                } else if crate::files::fs::trash(&[p.to_string_lossy().into_owned()]).is_ok() {
                    self.forget(i);
                    self.selected = None;
                    self.status = "Przeniesiono do kosza".into();
                } else {
                    self.status = "Nie udało się przenieść do kosza".into();
                }
            }
        }
    }
    fn list_height(&self) -> f32 {
        (self.size.1 - TOP - FOOT).max(ROW)
    }
}

impl Mini for Disk {
    fn about(&self) -> (&'static str, &'static str, &'static str, (u32, u32), (u32, u32)) {
        ("disk", "mist-disk", "Analiza dysku", (720, 580), (600, 400))
    }
    fn open(&mut self, args: Vec<String>, cx: &mut Cx) {
        let dir = args.first().map(PathBuf::from).filter(|p| p.is_dir());
        let changed = dir.as_ref().is_some_and(|d| *d != self.root);
        if let Some(d) = dir {
            self.root = d;
        }
        if changed || self.tree.is_none() {
            self.scanning = false;
            self.start(cx);
        }
    }
    fn message(&mut self, m: Box<dyn Any + Send>) -> bool {
        let Ok(d) = m.downcast::<Done>() else { return false };
        (self.tree, self.scanning) = (Some(d.0), false);
        true
    }
    fn tick(&mut self) -> (bool, Option<Instant>) {
        (self.scanning, self.scanning.then(|| Instant::now() + Duration::from_millis(300)))
    }
    fn grabbable(&self, p: (f32, f32)) -> bool {
        p.1 < chrome::TOP && self.hits.at(p).is_none()
    }
    fn paint(&mut self, c: &mut Canvas, t: &mut Text) {
        self.size = (c.w(), c.h());
        self.hits.clear();
        let (ww, h) = self.size;
        let pad = chrome::PAD;
        let w = ww - 2.0 * pad;
        let ptr = self.ptr;
        let accent = acc();
        let height = self.list_height();
        let mut hits = std::mem::take(&mut self.hits);
        let mut path = self.root.clone();
        let mut total = 0;
        if let Some((n, p)) = self.here() {
            path = p;
            total = n.size;
            let biggest = n.kids.first().map_or(1, |k| k.size).max(1) as f32;
            let first = (self.scroll / ROW) as usize;
            for (i, k) in n.kids.iter().enumerate().skip(first).take((height / ROW) as usize + 2) {
                let y = TOP + i as f32 * ROW - self.scroll;
                let r = [pad - 12.0, y + 2.0, w + 24.0, ROW - 4.0];
                chrome::row_bg(c, r, self.selected == Some(i), chrome::inside(r, ptr));
                chrome::hair(c, pad, y + ROW, w);
                c.icon(t, pad + 8.0, y + ROW / 2.0, if k.dir { "folder" } else if k.rest { "files" } else { "file" }, 17.0, if k.dir { accent } else { dim() });
                let st = if k.rest { Style::ui(14.0, 500.0) } else { Style::ui(14.0, 500.0).verbatim() };
                clip_text(c, t, pad + 30.0, y + ROW / 2.0, pad + 30.0, w - 300.0, &k.name, &st, if k.rest { dim() } else { fg() });
                // its share of the biggest
                c.rrect(pad + w - 240.0, y + ROW / 2.0 - 2.0, 120.0, 4.0, 2.0, fill(0.08));
                c.rrect(pad + w - 240.0, y + ROW / 2.0 - 2.0, (120.0 * k.size as f32 / biggest).max(4.0), 4.0, 2.0, accent);
                let s = size(k.size);
                let num = Style::ui(14.0, 450.0).tnum().verbatim();
                let tw = t.width(&s, &num);
                c.text(t, pad + w - tw, y + ROW / 2.0, &s, &num, fg());
                let top = y.max(TOP);
                hits.add(r[0], top, r[2], (y + ROW).min(TOP + height) - top, Hit::Row(i));
            }
        }
        // the rows scrolled past the list's edges
        chrome::restore(c, [0.0, 0.0, ww, TOP]);
        chrome::restore(c, [0.0, h - FOOT, ww, FOOT]);
        chrome::hair(c, pad, TOP, w);
        // ---- where we are
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "/".into());
        let mut x = pad;
        if !self.at.is_empty() {
            hits.icon(c, t, ptr, pad - 8.0, 72.0, "chevLeft", Hit::Up);
            x += 30.0;
        }
        clip_text(c, t, x, 88.0, x, ww - x - pad - 226.0, &name, &Style::ui(30.0, 700.0).verbatim(), fg());
        clip_text(c, t, pad, 118.0, pad, w - 210.0, &path.to_string_lossy(), &Style::ui(12.5, 450.0).verbatim(), dim());
        hits.icon(c, t, ptr, ww - pad - 204.0, 73.0, "refresh", Hit::Again);
        hits.button(c, t, ptr, [ww - pad - 164.0, 70.0, 164.0, 36.0], "Otwórz w Plikach", fill(0.07), Hit::Open);
        if self.chosen().is_some() {
            hits.button(c, t, ptr, [ww - pad - 120.0, h - 44.0, 120.0, 34.0], if self.armed { "Na pewno?" } else { "Do kosza" }, mini::red().alpha(if self.armed { 0.9 } else { 0.3 }), Hit::Trash);
        }
        let on = if self.root == Path::new("/") { 1 } else { 0 };
        for (k, r) in chrome::segments(c, t, ptr, &["Katalog domowy", "Dysk systemowy"], on).into_iter().enumerate() {
            hits.add(r[0], r[1], r[2], r[3], Hit::Place(k as u8));
        }
        // ---- status
        let info = if self.scanning {
            format!("{}: {}", crate::i18n::tr("Liczę"), self.count.load(Ordering::Relaxed))
        } else {
            format!("{} · {} {} / {}", size(total), crate::i18n::tr("wolne"), size(self.free.0), size(self.free.1))
        };
        let fy = h - FOOT / 2.0;
        let x = pad + c.text(t, pad, fy, &info, &Style::ui(12.0, 450.0).tnum().verbatim(), dim()) + 18.0;
        c.text(t, x, fy, &self.status, &Style::ui(12.0, 450.0), fg());
        self.hits = hits;
    }
    fn event(&mut self, ev: Ev, cx: &mut Cx) -> bool {
        match ev {
            Ev::Motion(x, y) => {
                let before = self.hits.at(self.ptr);
                self.ptr = (x, y);
                before != self.hits.at(self.ptr)
            }
            Ev::Press(x, y, LEFT, _) => {
                if let Some(h) = self.hits.at((x, y)) {
                    self.act(h, cx);
                }
                true
            }
            Ev::Scroll(_, _, dy) => {
                let rows = self.here().map_or(0, |(n, _)| n.kids.len());
                self.scroll = (self.scroll + dy).clamp(0.0, (rows as f32 * ROW - self.list_height()).max(0.0));
                true
            }
            Ev::Key(k, _) => {
                if k == Keysym::BackSpace {
                    self.up();
                }
                true
            }
            _ => false,
        }
    }
}

pub fn run(args: &[String]) -> i32 {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/".into()));
    if args.first().map(String::as_str) == Some("--png") {
        let Some(out) = args.get(1) else { return 2 };
        let root = args.get(2).map(PathBuf::from).unwrap_or(home);
        let mut d = Disk::new(root.clone());
        let dev = std::fs::metadata(&root).map(|m| m.dev()).unwrap_or(0);
        d.tree = Some(scan(&root, String::new(), dev, &mut HashSet::new(), &d.count, 0));
        d.free = space(&root);
        return mini::png(d, out);
    }
    mini::run(Disk::new(home), args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walk() {
        let dir = std::env::temp_dir().join(format!("mist-disk-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("sub/big"), vec![1u8; 3 << 20]).unwrap();
        std::fs::write(dir.join("small"), b"x").unwrap();
        // a second name of the same file is not counted again, a link is not followed
        std::fs::hard_link(dir.join("sub/big"), dir.join("again")).unwrap();
        std::os::unix::fs::symlink("/usr", dir.join("link")).unwrap();
        let dev = std::fs::metadata(&dir).unwrap().dev();
        let n = scan(&dir, String::new(), dev, &mut HashSet::new(), &AtomicU64::new(0), 0);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(n.size >= 3 << 20 && n.size < 4 << 20, "{}", n.size);
        assert!(n.kids.iter().any(|k| k.rest));
    }
}
