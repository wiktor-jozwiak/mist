// Mist Photos, Mist Documents and Mist Markup: one window type on appwin (CPU drawn, no GPU context).
//   mist-ui-bin view [photos|docs|markup] [file...]
//   mist-ui-bin view --png out.png [WxH] [photos|docs|markup] [marks=demo] [file]    offscreen check
// Pictures are decoded and PDF pages rendered (poppler's pdftoppm, one page at a time) on a thread; nothing runs
// while the window sits still. Editing never touches the original: Save writes "<name> (edytowany).png" next to it.
use crate::chrome;
use crate::appwin::{self, Cmd, Cx, Ev, Logic, WinId, LEFT};
use crate::gfx::{Canvas, Rgba};
use crate::text::{Style, Text};
use smithay_client_toolkit::seat::keyboard::Keysym;
use smithay_client_toolkit::seat::pointer::CursorIcon;
use std::any::Any;
use std::path::{Path, PathBuf};
use tiny_skia::{Paint, PathBuilder, Pixmap, PixmapPaint, Stroke, Transform};

const HEAD: f32 = chrome::TOP;
const TOOLS: f32 = 48.0;
const W0: u32 = 960;
const H0: u32 = 640;
const COLOURS: [(u8, u8, u8); 5] = [(255, 69, 58), (255, 159, 10), (48, 209, 88), (10, 132, 255), (255, 255, 255)];
const IMAGES: [&str; 7] = ["png", "jpg", "jpeg", "webp", "gif", "bmp", "svg"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Photos,
    Docs,
    Markup,
}
impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Photos => "photos",
            Kind::Docs => "docs",
            Kind::Markup => "markup",
        }
    }
    fn title(self) -> &'static str {
        match self {
            Kind::Photos => "Zdjęcia",
            Kind::Docs => "Dokumenty",
            Kind::Markup => "Edycja",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tool {
    Arrow,
    Frame,
    Pen,
    Label,
    Blur,
    Cover,
    Crop,
}
const TOOL_LIST: [(Tool, &str); 7] = [
    (Tool::Arrow, "Strzałka"),
    (Tool::Frame, "Ramka"),
    (Tool::Pen, "Pisak"),
    (Tool::Label, "Napis"),
    (Tool::Blur, "Rozmyj"),
    (Tool::Cover, "Zakryj"),
    (Tool::Crop, "Przytnij"),
];

/// One edit, in the coordinates of the picture as it was when it was made (a crop moves the origin).
#[derive(Clone)]
pub struct Mark {
    tool: Tool,
    colour: usize,
    width: f32,
    pts: Vec<(f32, f32)>,
    text: String,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Close,
    Prev,
    Next,
    Out,
    In,
    Fit,
    Rotate,
    Edit,
    Undo,
    Copy,
    Save,
    Tool(usize),
    Colour(usize),
}

enum Loaded {
    Image(PathBuf, Option<Pixmap>),
    Page(PathBuf, u32, u32, Option<Pixmap>),
    Saved(String),
}

struct View {
    id: WinId,
    token: u64,
    kind: Kind,
    path: PathBuf,
    siblings: Vec<PathBuf>,
    base: Option<Pixmap>,
    // base with the marks applied (None: no marks, draw base)
    edited: Option<Pixmap>,
    marks: Vec<Mark>,
    drawing: Option<Mark>,
    loading: bool,
    page: u32,
    pages: u32,
    // None: fit the window
    zoom: Option<f32>,
    pan: (f32, f32),
    grab: Option<(f32, f32)>,
    editing: bool,
    tool: usize,
    colour: usize,
    ptr: (f32, f32),
    size: (f32, f32),
    hits: Vec<(f32, f32, f32, f32, Hit)>,
    note: String,
}

impl View {
    fn new(kind: Kind, path: PathBuf) -> View {
        View {
            id: 0,
            token: 0,
            kind,
            siblings: siblings(&path),
            path,
            base: None,
            edited: None,
            marks: Vec::new(),
            drawing: None,
            loading: false,
            page: 1,
            pages: 1,
            zoom: None,
            pan: (0.0, 0.0),
            grab: None,
            editing: kind == Kind::Markup,
            tool: 0,
            colour: 0,
            ptr: (-1.0, -1.0),
            size: (W0 as f32, H0 as f32),
            hits: Vec::new(),
            note: String::new(),
        }
    }
    fn pdf(&self) -> bool {
        is_pdf(&self.path)
    }
    fn shown(&self) -> Option<&Pixmap> {
        self.edited.as_ref().or(self.base.as_ref())
    }
    // the area the picture is shown in
    fn area(&self) -> (f32, f32, f32, f32) {
        let bottom = if self.editing { TOOLS } else { 0.0 };
        (8.0, HEAD, self.size.0 - 16.0, (self.size.1 - HEAD - bottom - 8.0).max(1.0))
    }
    fn fit_scale(&self) -> f32 {
        let (_, _, w, h) = self.area();
        self.shown().map(|p| (w / p.width() as f32).min(h / p.height() as f32).min(1.0)).unwrap_or(1.0)
    }
    // scale and top left corner of the picture in the window
    fn place(&self) -> (f32, f32, f32) {
        let (ax, ay, aw, ah) = self.area();
        let k = self.zoom.unwrap_or_else(|| self.fit_scale());
        let (w, h) = self.shown().map(|p| (p.width() as f32 * k, p.height() as f32 * k)).unwrap_or((0.0, 0.0));
        (k, (ax + (aw - w) / 2.0 + self.pan.0).round(), (ay + (ah - h) / 2.0 + self.pan.1).round())
    }
    fn to_image(&self, x: f32, y: f32) -> (f32, f32) {
        let (k, ox, oy) = self.place();
        ((x - ox) / k, (y - oy) / k)
    }
    fn zoom_by(&mut self, f: f32, at: (f32, f32)) {
        let (k, ox, oy) = self.place();
        let n = (k * f).clamp(0.05, 16.0);
        let (ix, iy) = ((at.0 - ox) / k, (at.1 - oy) / k);
        self.zoom = Some(n);
        self.pan = (0.0, 0.0);
        let (_, nx, ny) = self.place();
        self.pan = (at.0 - ix * n - nx, at.1 - iy * n - ny);
    }
    fn recompose(&mut self, t: &mut Text) {
        self.edited = match (&self.base, self.marks.is_empty()) {
            (Some(b), false) => Some(compose(b, &self.marks, t)),
            _ => None,
        };
    }
}

fn ext(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}
fn is_pdf(p: &Path) -> bool {
    ext(p) == "pdf"
}
fn is_image(p: &Path) -> bool {
    IMAGES.contains(&ext(p).as_str())
}
// the other pictures of the folder, by name
fn siblings(p: &Path) -> Vec<PathBuf> {
    if !is_image(p) {
        return Vec::new();
    }
    let Some(dir) = p.parent() else { return Vec::new() };
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|r| r.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| is_image(p) && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))).take(5000).collect())
        .unwrap_or_default();
    v.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    v
}
// an argument as an absolute path (a file:// URL from a launcher or a drop, or a plain path)
fn arg_path(a: &str) -> Option<PathBuf> {
    let s = match a.strip_prefix("file://") {
        Some(u) => unescape(u),
        None => a.to_string(),
    };
    std::fs::canonicalize(s).ok().filter(|p| p.is_file())
}
fn unescape(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = (b[i] == b'%' && i + 2 < b.len()).then(|| std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok())).flatten();
        match hex {
            Some(v) => {
                out.push(v);
                i += 3;
            }
            None => {
                out.push(b[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn pdf_pages(p: &Path) -> u32 {
    let out = std::process::Command::new("pdfinfo").arg(p).output();
    out.ok().and_then(|o| String::from_utf8_lossy(&o.stdout).lines().find_map(|l| l.strip_prefix("Pages:").and_then(|n| n.trim().parse().ok()))).unwrap_or(0)
}
fn pdf_page(p: &Path, page: u32, px: u32) -> Option<Pixmap> {
    let n = page.to_string();
    let out = std::process::Command::new("pdftoppm").args(["-png", "-f", &n, "-l", &n, "-scale-to", &px.to_string()]).arg(p).output().ok()?;
    Pixmap::decode_png(&out.stdout).ok()
}

fn rgba(c: usize) -> (u8, u8, u8) {
    COLOURS[c % COLOURS.len()]
}

/// Draw one mark onto `pm`; its points are scaled by `k` and moved by (ox, oy) (1, 0, 0 on the picture itself).
fn draw_mark(pm: &mut Pixmap, m: &Mark, k: f32, ox: f32, oy: f32) {
    let at = |p: (f32, f32)| (p.0 * k + ox, p.1 * k + oy);
    let (Some(&a), Some(&b)) = (m.pts.first(), m.pts.last()) else { return };
    let (a, b) = (at(a), at(b));
    let (r, g, bl) = rgba(m.colour);
    let mut paint = Paint::default();
    paint.set_color_rgba8(r, g, bl, 255);
    paint.anti_alias = true;
    let st = Stroke { width: (m.width * k).max(1.0), line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Default::default() };
    let mut pb = PathBuilder::new();
    let rect = tiny_skia::Rect::from_ltrb(a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1));
    match m.tool {
        Tool::Arrow => {
            pb.move_to(a.0, a.1);
            pb.line_to(b.0, b.1);
            let ang = (b.1 - a.1).atan2(b.0 - a.0);
            let head = st.width * 4.0;
            for d in [2.6f32, -2.6] {
                pb.move_to(b.0, b.1);
                pb.line_to(b.0 + head * (ang + d).cos(), b.1 + head * (ang + d).sin());
            }
        }
        Tool::Frame => {
            if let Some(r) = rect {
                pb.push_rect(r);
            }
        }
        Tool::Pen => {
            for (i, &p) in m.pts.iter().enumerate() {
                let p = at(p);
                if i == 0 { pb.move_to(p.0, p.1) } else { pb.line_to(p.0, p.1) }
            }
        }
        Tool::Cover => {
            paint.set_color_rgba8(12, 12, 14, 255);
            if let Some(r) = rect {
                pm.fill_rect(r, &paint, Transform::identity(), None);
            }
            return;
        }
        // on screen while dragging: the outline of what will be blurred or kept
        Tool::Blur | Tool::Crop => {
            paint.set_color_rgba8(255, 255, 255, 220);
            if let Some(r) = rect {
                pb.push_rect(r);
                if let Some(p) = pb.finish() {
                    let dash = Stroke { width: 1.5, dash: tiny_skia::StrokeDash::new(vec![6.0, 4.0], 0.0), ..Default::default() };
                    pm.stroke_path(&p, &paint, &dash, Transform::identity(), None);
                }
            }
            return;
        }
        Tool::Label => return,
    }
    if let Some(p) = pb.finish() {
        pm.stroke_path(&p, &paint, &st, Transform::identity(), None);
    }
}

// the box of a two point mark, cut to the picture
fn mark_box(m: &Mark, w: u32, h: u32) -> Option<(u32, u32, u32, u32)> {
    let (&a, &b) = (m.pts.first()?, m.pts.last()?);
    let c = |v: f32, max: u32| v.round().clamp(0.0, max as f32) as u32;
    let (x0, y0, x1, y1) = (c(a.0.min(b.0), w), c(a.1.min(b.1), h), c(a.0.max(b.0), w), c(a.1.max(b.1), h));
    (x1 > x0 + 1 && y1 > y0 + 1).then(|| (x0, y0, x1 - x0, y1 - y0))
}

// big blocks of the average colour: text under it cannot be read back
fn pixelate(pm: &mut Pixmap, (x, y, w, h): (u32, u32, u32, u32)) {
    let block = (w.min(h) / 4).clamp(16, 48);
    let stride = pm.width() as usize * 4;
    let data = pm.data_mut();
    for by in (y..y + h).step_by(block as usize) {
        for bx in (x..x + w).step_by(block as usize) {
            let (x1, y1) = ((bx + block).min(x + w), (by + block).min(y + h));
            let mut sum = [0u64; 4];
            let n = ((x1 - bx) * (y1 - by)) as u64;
            for row in by..y1 {
                let o = row as usize * stride;
                for px in data[o + bx as usize * 4..o + x1 as usize * 4].chunks_exact(4) {
                    (0..4).for_each(|i| sum[i] += px[i] as u64);
                }
            }
            let avg = sum.map(|s| (s / n.max(1)) as u8);
            for row in by..y1 {
                let o = row as usize * stride;
                data[o + bx as usize * 4..o + x1 as usize * 4].chunks_exact_mut(4).for_each(|px| px.copy_from_slice(&avg));
            }
        }
    }
}

fn label_style(width: f32) -> Style {
    Style::ui((width * 6.0).max(14.0), 650.0).verbatim()
}

/// The picture with every mark applied, in order.
pub fn compose(base: &Pixmap, marks: &[Mark], t: &mut Text) -> Pixmap {
    let mut pm = base.clone();
    for m in marks {
        match m.tool {
            Tool::Blur => {
                if let Some(b) = mark_box(m, pm.width(), pm.height()) {
                    pixelate(&mut pm, b);
                }
            }
            Tool::Crop => {
                if let Some((x, y, w, h)) = mark_box(m, pm.width(), pm.height()) {
                    if let Some(cut) = tiny_skia::IntRect::from_xywh(x as i32, y as i32, w, h).and_then(|r| pm.clone_rect(r)) {
                        pm = cut;
                    }
                }
            }
            Tool::Label => {
                if let Some(&(x, y)) = m.pts.first() {
                    let (r, g, b) = rgba(m.colour);
                    let mut c = Canvas { pm };
                    c.text(t, x, y, &m.text, &label_style(m.width), Rgba::rgb8(r, g, b, 1.0));
                    pm = c.pm;
                }
            }
            _ => draw_mark(&mut pm, m, 1.0, 0.0, 0.0),
        }
    }
    pm
}

fn edited_name(p: &Path) -> PathBuf {
    let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "obraz".into());
    let dir = p.parent().unwrap_or(Path::new("."));
    let mut out = dir.join(format!("{stem} (edytowany).png"));
    let mut i = 2;
    while out.exists() {
        out = dir.join(format!("{stem} (edytowany {i}).png"));
        i += 1;
    }
    out
}

struct Viewer {
    kind: Kind,
    views: Vec<View>,
    text: Text,
}

impl Viewer {
    fn view(&mut self, id: WinId) -> Option<usize> {
        self.views.iter().position(|v| v.id == id)
    }
    fn open(&mut self, path: PathBuf, cx: &mut Cx) {
        let title = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| crate::i18n::tr(self.kind.title()).into_owned());
        let mut v = View::new(self.kind, path);
        v.token = cx.new_window(&title, W0, H0, (520, 360));
        self.views.push(v);
    }
    // decode the picture or render the page on a thread; the answer comes back through async_msg
    fn load(v: &mut View, cx: &mut Cx) {
        if v.path.as_os_str().is_empty() {
            return;
        }
        v.loading = true;
        v.base = None;
        v.edited = None;
        v.marks.clear();
        v.drawing = None;
        v.zoom = None;
        v.pan = (0.0, 0.0);
        v.note.clear();
        let (path, page, tx) = (v.path.clone(), v.page, cx.tx.clone());
        std::thread::spawn(move || {
            let r = if is_pdf(&path) {
                let pages = pdf_pages(&path);
                let pm = pdf_page(&path, page, 1800);
                Loaded::Page(path, page, pages, pm)
            } else {
                let pm = crate::img::decode_file(&path.to_string_lossy(), 8192);
                Loaded::Image(path, pm)
            };
            let _ = tx.send(Box::new(r));
        });
        cx.redraw(v.id);
    }
    fn step(v: &mut View, d: i32, cx: &mut Cx) {
        if v.pdf() {
            let n = (v.page as i32 + d).clamp(1, v.pages.max(1) as i32) as u32;
            if n != v.page {
                v.page = n;
                Self::load(v, cx);
            }
        } else if let Some(i) = v.siblings.iter().position(|p| *p == v.path) {
            let n = v.siblings.len() as i32;
            let j = (i as i32 + d).rem_euclid(n) as usize;
            if j != i {
                v.path = v.siblings[j].clone();
                cx.cmds.push(Cmd::Title(v.id, v.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
                Self::load(v, cx);
            }
        }
    }
    fn export(v: &mut View, t: &mut Text, copy: bool, cx: &mut Cx) {
        let Some(base) = &v.base else { return };
        let pm = compose(base, &v.marks, t);
        let (path, tx) = (v.path.clone(), cx.tx.clone());
        std::thread::spawn(move || {
            let msg = if copy {
                let ok = pm.encode_png().ok().and_then(|png| {
                    use std::io::Write;
                    let mut c = std::process::Command::new("wl-copy").args(["--type", "image/png"]).stdin(std::process::Stdio::piped()).spawn().ok()?;
                    c.stdin.take()?.write_all(&png).ok()?;
                    c.wait().ok().filter(|s| s.success())
                });
                if ok.is_some() { "Skopiowano".into() } else { "Nie udało się skopiować".into() }
            } else {
                let out = edited_name(&path);
                match pm.save_png(&out) {
                    Ok(()) => format!("Zapisano: {}", out.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()),
                    Err(_) => "Nie udało się zapisać".into(),
                }
            };
            let _ = tx.send(Box::new(Loaded::Saved(msg)));
        });
    }
    fn act(&mut self, i: usize, h: Hit, cx: &mut Cx) {
        let t = &mut self.text;
        let v = &mut self.views[i];
        let centre = {
            let (x, y, w, h) = v.area();
            (x + w / 2.0, y + h / 2.0)
        };
        match h {
            Hit::Close => {
                let id = v.id;
                return self.close_requested(id, cx);
            }
            Hit::Prev => Self::step(v, -1, cx),
            Hit::Next => Self::step(v, 1, cx),
            Hit::Out => v.zoom_by(0.8, centre),
            Hit::In => v.zoom_by(1.25, centre),
            Hit::Fit => {
                v.zoom = None;
                v.pan = (0.0, 0.0);
            }
            Hit::Rotate => {
                // a quarter turn of what is shown (not saved unless the person saves in the editor)
                if let Some(b) = &v.base {
                    if let Some(mut r) = Pixmap::new(b.height(), b.width()) {
                        r.draw_pixmap(0, 0, b.as_ref(), &PixmapPaint::default(), Transform::from_row(0.0, 1.0, -1.0, 0.0, b.height() as f32, 0.0), None);
                        v.base = Some(r);
                        v.marks.clear();
                        v.edited = None;
                        v.zoom = None;
                        v.pan = (0.0, 0.0);
                    }
                }
            }
            Hit::Edit => {
                v.editing = !v.editing;
                v.drawing = None;
                v.zoom = None;
                v.pan = (0.0, 0.0);
            }
            Hit::Undo => {
                if v.drawing.take().is_none() {
                    v.marks.pop();
                    v.recompose(t);
                }
            }
            Hit::Copy => Self::export(v, t, true, cx),
            Hit::Save => Self::export(v, t, false, cx),
            Hit::Tool(n) => {
                Self::commit(v, t);
                v.tool = n;
            }
            Hit::Colour(n) => {
                v.colour = n;
                if let Some(m) = &mut v.drawing {
                    m.colour = n;
                }
            }
        }
        cx.redraw(v.id);
    }
    // the mark being made joins the list (a label with no text, or a click without a drag, does not)
    fn commit(v: &mut View, t: &mut Text) {
        let Some(m) = v.drawing.take() else { return };
        let ok = match m.tool {
            Tool::Label => !m.text.trim().is_empty(),
            _ => m.pts.len() > 1,
        };
        if ok {
            let crop = m.tool == Tool::Crop;
            v.marks.push(m);
            v.recompose(t);
            if crop {
                v.zoom = None;
                v.pan = (0.0, 0.0);
            }
        }
    }

    fn paint_view(v: &mut View, c: &mut Canvas, t: &mut Text) {
        v.size = (c.w(), c.h());
        v.hits.clear();
        let (w, h) = v.size;
        let fill = chrome::white(0.07);
        let fill2 = chrome::acc().alpha(0.30);
        let fg = chrome::fg();
        let dim = chrome::faint();
        chrome::background(c);
        let (ax, ay, aw, ah) = v.area();
        let (k, ox, oy) = v.place();
        if let Some(pm) = v.shown() {
            let q = if (k - 1.0).abs() < 0.001 { tiny_skia::FilterQuality::Nearest } else { tiny_skia::FilterQuality::Bilinear };
            c.pm.draw_pixmap(0, 0, pm.as_ref(), &PixmapPaint { quality: q, ..Default::default() }, Transform::from_row(k, 0.0, 0.0, k, ox, oy), None);
        } else {
            let msg = if v.loading {
                "Wczytywanie…"
            } else if v.path.as_os_str().is_empty() {
                "Przeciągnij plik tutaj"
            } else if v.pdf() {
                "Nie udało się otworzyć (potrzebny pakiet poppler)"
            } else {
                "Nie udało się otworzyć"
            };
            let st = Style::ui(15.0, 500.0);
            let tw = t.width(msg, &st);
            c.text(t, (w - tw) / 2.0, h / 2.0, msg, &st, dim);
        }
        if let Some(m) = &v.drawing {
            if m.tool == Tool::Label {
                if let Some(&p) = m.pts.first() {
                    let (r, g, b) = rgba(m.colour);
                    let mut st = label_style(m.width);
                    st.size *= k;
                    let s = format!("{}|", m.text);
                    c.text(t, p.0 * k + ox, p.1 * k + oy, &s, &st, Rgba::rgb8(r, g, b, 1.0));
                }
            } else {
                draw_mark(&mut c.pm, m, k, ox, oy);
            }
        }

        // what a zoomed picture pushes out of the panel
        for r in [[0.0, 0.0, w, ay], [0.0, ay + ah, w, h - ay - ah], [0.0, ay, ax, ah], [ax + aw, ay, w - ax - aw, ah]] {
            chrome::restore(c, r);
        }

        // ---- header: name, navigation, zoom
        chrome::lights(c, t, v.ptr);
        let ptr = v.ptr;
        let button = |c: &mut Canvas, t: &mut Text, hits: &mut Vec<(f32, f32, f32, f32, Hit)>, x: f32, y: f32, bw: f32, hit: Hit, on: bool| {
            let over = ptr.0 >= x && ptr.0 < x + bw && ptr.1 >= y && ptr.1 < y + 32.0;
            if over || on {
                c.rrect(x, y, bw, 32.0, 16.0, if on { fill2 } else { fill });
            }
            let _ = t;
            hits.push((x, y, bw, 32.0, hit));
        };
        let mut x = w;
        let mut items: Vec<(Hit, &str)> = Vec::new();
        if v.base.is_some() {
            if !v.pdf() && v.kind != Kind::Markup {
                items.push((Hit::Edit, "tool"));
            }
            if !v.pdf() && !v.editing {
                items.push((Hit::Rotate, "refresh"));
            }
            items.extend([(Hit::In, "plus"), (Hit::Fit, "layoutGrid"), (Hit::Out, "minus")]);
        }
        let many = if v.pdf() { v.pages > 1 } else { v.siblings.len() > 1 && !v.editing };
        if many {
            items.extend([(Hit::Next, "chevron"), (Hit::Prev, "chevLeft")]);
        }
        for (hit, icon) in items {
            x -= 36.0;
            button(c, t, &mut v.hits, x, 8.0, 32.0, hit, hit == Hit::Edit && v.editing);
            c.icon(t, x + 16.0, 24.0, icon, 15.0, fg);
        }
        let name = v.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| v.kind.title().into());
        let st = Style::ui(14.0, 600.0).verbatim();
        let info = if v.pdf() {
            format!("{} / {}", v.page, v.pages.max(1))
        } else {
            v.shown().map(|p| format!("{} × {}", p.width(), p.height())).unwrap_or_default()
        };
        let sub = Style::ui(12.0, 450.0).tnum();
        let max = (x - 88.0 - 16.0).max(40.0);
        let mut short = name.clone();
        while t.width(&short, &st) > max - t.width(&info, &sub) - 14.0 && short.chars().count() > 4 {
            short = short.chars().take(short.chars().count().saturating_sub(4)).collect::<String>() + "…";
        }
        let nw = c.text(t, 88.0, 24.0, &short, &st, fg);
        c.text(t, 88.0 + nw + 12.0, 24.0, &info, &sub, dim);

        // ---- the editor's tools
        if v.editing {
            let y = h - TOOLS - 4.0;
            let mut x = 12.0;
            let st = Style::ui(12.5, 550.0);
            for (n, (_, label)) in TOOL_LIST.iter().enumerate() {
                let tw = t.width(label, &st);
                let bw = tw + 18.0;
                button(c, t, &mut v.hits, x, y + 10.0, bw, Hit::Tool(n), v.tool == n);
                c.text(t, x + 9.0, y + 26.0, label, &st, if v.tool == n { fg } else { dim });
                x += bw + 2.0;
            }
            x += 8.0;
            for (n, &(r, g, b)) in COLOURS.iter().enumerate() {
                if v.colour == n {
                    c.rrect(x - 3.0, y + 15.0, 22.0, 22.0, 11.0, fg);
                    c.rrect(x - 1.0, y + 17.0, 18.0, 18.0, 9.0, Rgba::rgb8(36, 40, 50, 1.0));
                }
                c.rrect(x + 1.0, y + 19.0, 14.0, 14.0, 7.0, Rgba::rgb8(r, g, b, 1.0));
                v.hits.push((x - 3.0, y + 13.0, 22.0, 26.0, Hit::Colour(n)));
                x += 24.0;
            }
            let mut x = w - 12.0;
            for (hit, icon) in [(Hit::Save, "floppy"), (Hit::Copy, "copy"), (Hit::Undo, "reload")] {
                x -= 36.0;
                button(c, t, &mut v.hits, x, y + 10.0, 32.0, hit, false);
                c.icon(t, x + 16.0, y + 26.0, icon, 16.0, fg);
            }
        }
        if !v.note.is_empty() {
            let st = Style::ui(12.5, 550.0);
            let tw = t.width(&v.note, &st);
            let y = h - if v.editing { TOOLS } else { 0.0 } - 44.0;
            c.rrect((w - tw) / 2.0 - 14.0, y, tw + 28.0, 32.0, 16.0, Rgba::rgb8(0, 0, 0, 0.75));
            c.text(t, (w - tw) / 2.0, y + 16.0, &v.note, &st, fg);
        }
    }
}

impl Logic for Viewer {
    fn app_id(&self) -> &str {
        match self.kind {
            Kind::Photos => "mist-photos",
            Kind::Docs => "mist-docs",
            Kind::Markup => "mist-markup",
        }
    }
    fn opened(&mut self, id: WinId, token: u64, cx: &mut Cx) {
        if let Some(v) = self.views.iter_mut().find(|v| v.token == token) {
            v.id = id;
            Self::load(v, cx);
        }
    }
    fn paint(&mut self, id: WinId, c: &mut Canvas, _cx: &mut Cx) {
        if let Some(i) = self.view(id) {
            Self::paint_view(&mut self.views[i], c, &mut self.text);
        }
    }
    fn event(&mut self, id: WinId, ev: Ev, cx: &mut Cx) {
        let Some(i) = self.view(id) else { return };
        let hit_at = |v: &View, x: f32, y: f32| v.hits.iter().find(|h| x >= h.0 && x < h.0 + h.2 && y >= h.1 && y < h.1 + h.3).map(|h| h.4);
        match ev {
            Ev::Motion(x, y) => {
                let v = &mut self.views[i];
                let before = hit_at(v, v.ptr.0, v.ptr.1);
                v.ptr = (x, y);
                if let Some((gx, gy)) = v.grab {
                    v.pan = (v.pan.0 + x - gx, v.pan.1 + y - gy);
                    v.grab = Some((x, y));
                    return cx.redraw(id);
                }
                if v.drawing.as_ref().is_some_and(|m| m.tool != Tool::Label) && v.grab.is_none() {
                    let p = v.to_image(x, y);
                    if let Some(m) = &mut v.drawing {
                        if m.tool != Tool::Pen {
                            m.pts.truncate(1);
                        }
                        m.pts.push(p);
                    }
                    return cx.redraw(id);
                }
                let now = hit_at(v, x, y);
                if y < HEAD {
                    cx.redraw(id);
                }
                if now != before {
                    cx.cursor(if now.is_some() { CursorIcon::Pointer } else if v.editing { CursorIcon::Crosshair } else { CursorIcon::Default });
                    cx.redraw(id);
                }
            }
            Ev::Leave => {
                self.views[i].ptr = (-1.0, -1.0);
                cx.redraw(id);
            }
            Ev::Press(x, y, LEFT, clicks) => {
                let v = &mut self.views[i];
                v.ptr = (x, y);
                v.note.clear();
                if let Some(k) = chrome::light_at((x, y)) {
                    if k == 0 {
                        return self.act(i, Hit::Close, cx);
                    }
                    return chrome::light_cmd(k, id, cx);
                }
                if let Some(h) = hit_at(v, x, y) {
                    return self.act(i, h, cx);
                }
                let (_, ay, _, ah) = v.area();
                if y < ay {
                    cx.cmds.push(if clicks == 2 { Cmd::Maximize(id) } else { Cmd::Move(id) });
                    return;
                }
                if y >= ay + ah || v.base.is_none() {
                    return;
                }
                if v.editing {
                    Self::commit(v, &mut self.text);
                    let (tool, colour) = (TOOL_LIST[v.tool].0, v.colour);
                    let p = v.to_image(x, y);
                    // the line keeps its look whatever the picture's size
                    let width = (v.shown().map(|p| p.width().max(p.height())).unwrap_or(1000) as f32 / 300.0).clamp(3.0, 14.0);
                    v.drawing = Some(Mark { tool, colour, width, pts: vec![p], text: String::new() });
                } else if clicks == 2 {
                    v.zoom = if v.zoom.is_some() { None } else { Some(1.0) };
                    v.pan = (0.0, 0.0);
                } else {
                    v.grab = Some((x, y));
                }
                cx.redraw(id);
            }
            Ev::Release(_, _, LEFT) => {
                let v = &mut self.views[i];
                v.grab = None;
                if v.drawing.as_ref().is_some_and(|m| m.tool != Tool::Label) {
                    Self::commit(v, &mut self.text);
                }
                cx.redraw(id);
            }
            Ev::Scroll(x, y, dy) => {
                let v = &mut self.views[i];
                if v.base.is_some() {
                    v.zoom_by(if dy < 0.0 { 1.12 } else { 1.0 / 1.12 }, (x, y));
                    cx.redraw(id);
                }
            }
            Ev::Key(k, s) => {
                let ctrl = cx.mods.ctrl;
                let v = &mut self.views[i];
                // typing a label: the keys are its text
                if v.drawing.as_ref().is_some_and(|m| m.tool == Tool::Label) && !ctrl {
                    match k {
                        Keysym::Return | Keysym::KP_Enter => Self::commit(v, &mut self.text),
                        Keysym::Escape => v.drawing = None,
                        Keysym::BackSpace => {
                            v.drawing.as_mut().map(|m| m.text.pop());
                        }
                        _ => {
                            if let (Some(m), Some(s)) = (v.drawing.as_mut(), s) {
                                m.text.extend(s.chars().filter(|c| !c.is_control()));
                            }
                        }
                    }
                    return cx.redraw(id);
                }
                let h = match k {
                    Keysym::Escape if v.drawing.is_some() => {
                        v.drawing = None;
                        return cx.redraw(id);
                    }
                    Keysym::Escape => Hit::Close,
                    Keysym::Left | Keysym::Page_Up => Hit::Prev,
                    Keysym::Right | Keysym::Page_Down | Keysym::space => Hit::Next,
                    Keysym::plus | Keysym::equal | Keysym::KP_Add => Hit::In,
                    Keysym::minus | Keysym::KP_Subtract => Hit::Out,
                    Keysym::_0 => Hit::Fit,
                    Keysym::z if ctrl && v.editing => Hit::Undo,
                    Keysym::s if ctrl && v.editing => Hit::Save,
                    Keysym::c if ctrl && !v.pdf() => Hit::Copy,
                    Keysym::r if !ctrl && !v.editing && !v.pdf() => Hit::Rotate,
                    Keysym::e if !ctrl && !v.pdf() => Hit::Edit,
                    Keysym::f if !ctrl => {
                        cx.cmds.push(Cmd::Maximize(id));
                        return;
                    }
                    _ => return,
                };
                self.act(i, h, cx);
            }
            Ev::Drop(_, _, uris) => {
                let v = &mut self.views[i];
                if let Some(p) = uris.iter().find_map(|u| arg_path(u)) {
                    v.siblings = siblings(&p);
                    v.path = p;
                    v.page = 1;
                    Self::load(v, cx);
                }
            }
            Ev::Resized | Ev::Fullscreen(_) => cx.redraw(id),
            _ => {}
        }
    }
    fn close_requested(&mut self, id: WinId, cx: &mut Cx) {
        self.views.retain(|v| v.id != id);
        cx.cmds.push(Cmd::Close(id));
        if self.views.is_empty() {
            cx.cmds.push(Cmd::Exit);
        }
    }
    fn tick(&mut self, _cx: &mut Cx) {}
    fn message(&mut self, args: Vec<String>, cx: &mut Cx) {
        let files: Vec<PathBuf> = args.iter().filter_map(|a| arg_path(a)).collect();
        if files.is_empty() {
            // no file: an empty window to drop one on (Photos starts at the newest picture of ~/Obrazy)
            let first = (self.kind == Kind::Photos).then(newest_picture).flatten().unwrap_or_default();
            return self.open(first, cx);
        }
        for f in files.into_iter().take(12) {
            self.open(f, cx);
        }
    }
    fn async_msg(&mut self, m: Box<dyn Any + Send>, cx: &mut Cx) {
        let Ok(m) = m.downcast::<Loaded>() else { return };
        match *m {
            Loaded::Image(path, pm) => {
                for v in self.views.iter_mut().filter(|v| v.path == path && v.loading) {
                    v.loading = false;
                    v.base = pm.clone();
                    cx.redraw(v.id);
                }
            }
            Loaded::Page(path, page, pages, pm) => {
                for v in self.views.iter_mut().filter(|v| v.path == path && v.page == page && v.loading) {
                    v.loading = false;
                    v.pages = pages;
                    v.base = pm.clone();
                    cx.redraw(v.id);
                }
            }
            Loaded::Saved(msg) => {
                for v in &mut self.views {
                    v.note = msg.clone();
                    cx.redraw(v.id);
                }
            }
        }
    }
}

fn newest_picture() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    ["Obrazy", "Pictures"].iter().find_map(|d| {
        std::fs::read_dir(format!("{home}/{d}")).ok()?.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.is_file() && is_image(p)).max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
    })
}

// the kind asked for, else the one the files call for
fn kind_of(args: &[String]) -> (Kind, &[String]) {
    match args.first().map(|s| s.as_str()) {
        Some("photos") => (Kind::Photos, &args[1..]),
        Some("docs") => (Kind::Docs, &args[1..]),
        Some("markup") => (Kind::Markup, &args[1..]),
        _ => (if args.first().is_some_and(|a| is_pdf(Path::new(a))) { Kind::Docs } else { Kind::Photos }, args),
    }
}

// `view --png out.png [WxH] [kind] [marks=demo] [file]`
fn render_png(args: &[String]) -> i32 {
    let Some(out) = args.get(1) else { return 2 };
    let mut rest: Vec<String> = args[2..].to_vec();
    let size = rest.first().and_then(|s| s.split_once('x')).and_then(|(a, b)| Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?)));
    if size.is_some() {
        rest.remove(0);
    }
    let demo = rest.iter().any(|a| a == "marks=demo");
    rest.retain(|a| a != "marks=demo");
    let (kind, files) = kind_of(&rest);
    let path = files.first().and_then(|a| arg_path(a)).unwrap_or_default();
    let (w, h) = size.unwrap_or((W0, H0));
    let mut t = Text::new();
    let mut v = View::new(kind, path.clone());
    if is_pdf(&path) {
        v.pages = pdf_pages(&path);
        v.base = pdf_page(&path, 1, 1800);
    } else {
        v.base = crate::img::decode_file(&path.to_string_lossy(), 8192);
    }
    if demo {
        if let Some((bw, bh)) = v.base.as_ref().map(|b| (b.width() as f32, b.height() as f32)) {
            let width = (bw.max(bh) / 300.0).clamp(3.0, 14.0);
            let m = |tool, colour, a: (f32, f32), b: (f32, f32), text: &str| Mark { tool, colour, width, pts: vec![(a.0 * bw, a.1 * bh), (b.0 * bw, b.1 * bh)], text: text.into() };
            v.marks = vec![
                m(Tool::Blur, 0, (0.05, 0.05), (0.35, 0.25), ""),
                m(Tool::Cover, 0, (0.6, 0.08), (0.9, 0.16), ""),
                m(Tool::Frame, 2, (0.55, 0.55), (0.9, 0.9), ""),
                m(Tool::Arrow, 0, (0.2, 0.8), (0.5, 0.55), ""),
                m(Tool::Label, 3, (0.1, 0.9), (0.1, 0.9), "Mist Markup"),
            ];
            v.recompose(&mut t);
        }
    }
    let mut c = Canvas::new(w, h);
    Viewer::paint_view(&mut v, &mut c, &mut t);
    c.pm.save_png(out).map(|_| 0).unwrap_or(1)
}

pub fn run(args: &[String]) -> i32 {
    if args.first().map(|s| s.as_str()) == Some("--png") {
        return render_png(args);
    }
    let (kind, files) = kind_of(args);
    // absolute paths: a running instance has another working directory
    let files: Vec<String> = files.iter().filter_map(|a| arg_path(a)).map(|p| p.to_string_lossy().into_owned()).collect();
    if appwin::forward(kind.name(), &files) {
        return 0;
    }
    appwin::run(kind.name(), Box::new(Start { viewer: Viewer { kind, views: Vec::new(), text: Text::new() }, files: Some(files) }))
}

// appwin hands the launch arguments as typed (kind word, relative paths): the first message is replaced with the
// resolved ones
struct Start {
    viewer: Viewer,
    files: Option<Vec<String>>,
}
impl Logic for Start {
    fn app_id(&self) -> &str {
        self.viewer.app_id()
    }
    fn opened(&mut self, id: WinId, token: u64, cx: &mut Cx) {
        self.viewer.opened(id, token, cx)
    }
    fn paint(&mut self, id: WinId, c: &mut Canvas, cx: &mut Cx) {
        self.viewer.paint(id, c, cx)
    }
    fn event(&mut self, id: WinId, ev: Ev, cx: &mut Cx) {
        self.viewer.event(id, ev, cx)
    }
    fn close_requested(&mut self, id: WinId, cx: &mut Cx) {
        self.viewer.close_requested(id, cx)
    }
    fn tick(&mut self, cx: &mut Cx) {
        self.viewer.tick(cx)
    }
    fn message(&mut self, args: Vec<String>, cx: &mut Cx) {
        let args = self.files.take().unwrap_or(args);
        self.viewer.message(args, cx)
    }
    fn async_msg(&mut self, m: Box<dyn Any + Send>, cx: &mut Cx) {
        self.viewer.async_msg(m, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: u32, h: u32) -> Pixmap {
        let mut p = Pixmap::new(w, h).unwrap();
        p.fill(tiny_skia::Color::from_rgba8(10, 20, 30, 255));
        p
    }

    #[test]
    fn blur_averages_and_crop_cuts() {
        let mut base = solid(64, 64);
        // a white stripe inside the blurred box
        for x in 8..24 {
            base.pixels_mut()[20 * 64 + x] = tiny_skia::PremultipliedColorU8::from_rgba(255, 255, 255, 255).unwrap();
        }
        let m = |tool, a, b| Mark { tool, colour: 0, width: 3.0, pts: vec![a, b], text: String::new() };
        let mut t = Text::new();
        let out = compose(&base, &[m(Tool::Blur, (0.0, 0.0), (32.0, 32.0)), m(Tool::Crop, (0.0, 0.0), (40.0, 30.0))], &mut t);
        assert_eq!((out.width(), out.height()), (40, 30));
        // the stripe is gone into its block
        assert!(out.pixels()[20 * 40 + 10].red() < 40);
        // a box of no size changes nothing
        assert_eq!(compose(&base, &[m(Tool::Crop, (5.0, 5.0), (5.0, 5.0))], &mut t).width(), 64);
    }

    #[test]
    fn paths() {
        assert_eq!(unescape("/a%20b%zz%"), "/a b%zz%");
        assert_eq!(kind_of(&["x.PDF".to_string()]).0, Kind::Docs);
        assert_eq!(kind_of(&["markup".to_string(), "x.png".to_string()]).0, Kind::Markup);
        let n = edited_name(Path::new("/nonexistent/shot.png"));
        assert_eq!(n, Path::new("/nonexistent/shot (edytowany).png"));
    }
}
