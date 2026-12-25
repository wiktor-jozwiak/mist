// Text for mist-ui: SF Pro (variable: wght + opsz, like Txt.qml) and the tabler icon font, shaped and
// rasterised by swash on the CPU. Font files are mmap'ed (only the touched pages cost RAM), glyph bitmaps
// are cached per (font, glyph, size, weight, subpixel offset).
use std::collections::HashMap;
use swash::scale::{Render, ScaleContext, Source};
use swash::shape::ShapeContext;
use swash::zeno::{Format, Vector};
use swash::FontRef;

pub struct Mapped {
    ptr: *const u8,
    len: usize,
}
impl Mapped {
    pub fn open(path: &str) -> Option<Mapped> {
        use std::os::fd::AsRawFd;
        let f = std::fs::File::open(path).ok()?;
        let len = f.metadata().ok()?.len() as usize;
        let ptr = unsafe { libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ, libc::MAP_PRIVATE, f.as_raw_fd(), 0) };
        if ptr == libc::MAP_FAILED {
            return None;
        }
        Some(Mapped { ptr: ptr as *const u8, len })
    }
    pub fn bytes(&self) -> &'static [u8] {
        // the mapping lives for the whole process
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Face {
    Ui,
    Icons,
    // a fallback font for characters SF Pro lacks (FALLBACKS index)
    Fb(u8),
    // the UI font at another width (its wdth axis, percent; a font without the axis draws as usual)
    Wide(u8),
    // another typeface for the desktop clock: family (ALT index) * 16 + the file of its weight
    Alt(u8),
}
impl Face {
    // drawn from the UI font's file
    fn is_ui(self) -> bool {
        matches!(self, Face::Ui | Face::Wide(_))
    }
}

// the desktop clock's typefaces besides the UI font: key, the files by weight ("~" = the home directory). A variable
// font is one file. Only families found on this system are offered (alt_faces)
#[allow(clippy::type_complexity)]
pub const ALT: [(&str, &[(u16, &str)]); 7] = [
    ("rounded", &[
        (200, "~/.local/share/fonts/SF-Pro/SF-Pro-Rounded-Thin.otf"),
        (300, "~/.local/share/fonts/SF-Pro/SF-Pro-Rounded-Light.otf"),
        (400, "~/.local/share/fonts/SF-Pro/SF-Pro-Rounded-Regular.otf"),
        (500, "~/.local/share/fonts/SF-Pro/SF-Pro-Rounded-Medium.otf"),
        (600, "~/.local/share/fonts/SF-Pro/SF-Pro-Rounded-Semibold.otf"),
        (700, "~/.local/share/fonts/SF-Pro/SF-Pro-Rounded-Bold.otf"),
        (900, "~/.local/share/fonts/SF-Pro/SF-Pro-Rounded-Black.otf"),
    ]),
    ("serif", &[
        (100, "/usr/share/fonts/noto/NotoSerifDisplay-Thin.ttf"),
        (300, "/usr/share/fonts/noto/NotoSerifDisplay-Light.ttf"),
        (400, "/usr/share/fonts/noto/NotoSerifDisplay-Regular.ttf"),
        (500, "/usr/share/fonts/noto/NotoSerifDisplay-Medium.ttf"),
        (700, "/usr/share/fonts/noto/NotoSerifDisplay-Bold.ttf"),
        (900, "/usr/share/fonts/noto/NotoSerifDisplay-Black.ttf"),
    ]),
    ("slab", &[(400, "/usr/share/fonts/liberation/LiberationSerif-Regular.ttf"), (700, "/usr/share/fonts/liberation/LiberationSerif-Bold.ttf")]),
    ("mono", &[
        (100, "/usr/share/fonts/TTF/JetBrainsMono-Thin.ttf"),
        (300, "/usr/share/fonts/TTF/JetBrainsMono-Light.ttf"),
        (400, "/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf"),
        (500, "/usr/share/fonts/TTF/JetBrainsMono-Medium.ttf"),
        (600, "/usr/share/fonts/TTF/JetBrainsMono-SemiBold.ttf"),
        (800, "/usr/share/fonts/TTF/JetBrainsMono-ExtraBold.ttf"),
    ]),
    ("segoe", &[(400, "~/.local/share/fonts/SegUIVar.ttf")]),
    ("cantarell", &[(400, "/usr/share/fonts/cantarell/Cantarell-VF.otf")]),
    ("inter", &[(400, "/usr/share/fonts/inter/InterVariable.ttf")]),
];
fn alt_path(p: &str) -> String {
    match p.strip_prefix('~') {
        Some(r) => format!("{}{r}", std::env::var("HOME").unwrap_or_default()),
        None => p.to_string(),
    }
}
// the families of ALT this system has
#[allow(dead_code)]
pub fn alt_faces() -> Vec<&'static str> {
    ALT.iter().filter(|f| f.1.iter().any(|(_, p)| std::path::Path::new(&alt_path(p)).is_file())).map(|f| f.0).collect()
}
// the face of a clock typeface at a weight: the family's nearest file, the UI font for "sf" or a family that is not
// installed; "condensed" and "wide" are the UI font's own width axis
#[allow(dead_code)]
pub fn clock_face(key: &str, weight: f32) -> Face {
    match key {
        "condensed" => return Face::Wide(60),
        "wide" => return Face::Wide(140),
        _ => {}
    }
    let Some(i) = ALT.iter().position(|f| f.0 == key) else { return Face::Ui };
    let near = ALT[i].1.iter().enumerate().filter(|(_, (_, p))| std::path::Path::new(&alt_path(p)).is_file()).min_by_key(|(_, (w, _))| (*w as f32 - weight).abs() as i32);
    near.map(|(n, _)| Face::Alt((i * 16 + n) as u8)).unwrap_or(Face::Ui)
}

// what Qt's font fallback would find on this system: colour emoji, symbols, Latin / Greek / Cyrillic, CJK
pub const FALLBACKS: [&str; 6] = [
    "/usr/share/fonts/noto/NotoColorEmoji.ttf",
    "/usr/share/fonts/noto/NotoSansSymbols2-Regular.ttf",
    "/usr/share/fonts/noto/NotoSansSymbols-Regular.ttf",
    "/usr/share/fonts/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
];

#[derive(Clone, Copy)]
pub struct Style {
    pub face: Face,
    pub size: f32,
    pub weight: f32,
    pub tnum: bool,
    pub spacing: f32, // font.letterSpacing (px)
    // drawn as given, never translated (what the user typed)
    pub verbatim: bool,
}
impl Style {
    pub fn ui(size: f32, weight: f32) -> Style {
        Style { face: Face::Ui, size, weight, tnum: false, spacing: 0.0, verbatim: false }
    }
    pub fn icon(size: f32) -> Style {
        Style { face: Face::Icons, size, weight: 400.0, tnum: false, spacing: 0.0, verbatim: false }
    }
    pub fn spaced(mut self, s: f32) -> Style {
        self.spacing = s;
        self
    }
    pub fn tnum(mut self) -> Style {
        self.tnum = true;
        self
    }
    #[allow(dead_code)]
    pub fn face(mut self, f: Face) -> Style {
        self.face = f;
        self
    }
    pub fn verbatim(mut self) -> Style {
        self.verbatim = true;
        self
    }
}

// Accessibility text size (settings.json "text_scale"): every UI and emoji glyph is shaped and rasterised this
// much larger; icons keep their size. 1.0 unless the program that includes this file sets it (mist-ui does).
static SCALE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3f80_0000);
pub fn set_scale(k: f32) {
    let k = if k.is_finite() { k.clamp(0.8, 1.3) } else { 1.0 };
    SCALE.store(k.to_bits(), std::sync::atomic::Ordering::Relaxed);
}
pub fn scale() -> f32 {
    f32::from_bits(SCALE.load(std::sync::atomic::Ordering::Relaxed))
}
// how much of the text scale a style of this size gets: all of it up to 17 px, none from 28 px. Big numbers
// and titles are readable already, and growing them is what pushes rows into each other
fn factor(size: f32, scale: f32) -> f32 {
    1.0 + (scale - 1.0) * ((28.0 - size) / 11.0).clamp(0.0, 1.0)
}
// the pixel size a style is drawn at
fn px_size(face: Face, size: f32) -> f32 {
    if face == Face::Icons {
        size
    } else {
        size * factor(size, scale())
    }
}

pub struct Glyph {
    pub left: i32,
    pub top: i32,
    pub w: u32,
    pub h: u32,
    pub data: Vec<u8>,
    pub color: bool, // data is premultiplied RGBA (colour emoji), else coverage
}

pub struct Shaped {
    pub glyphs: Vec<(u16, f32)>, // glyph id, pen x
    pub faces: Vec<Face>,        // the font of each glyph
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
}

pub struct Text {
    ui: &'static [u8],
    icons: &'static [u8],
    fb: Vec<Option<&'static [u8]>>, // mapped on first use
    fb_tried: Vec<bool>,
    alt: HashMap<u8, Option<&'static [u8]>>, // the clock's typefaces, mapped on first use
    scale: ScaleContext,
    shape: ShapeContext,
    cache: HashMap<(Face, u16, u32, u32, u8), Glyph>,
    shaped: HashMap<(String, Face, u32, u32, u8), std::rc::Rc<Shaped>>,
    lang_gen: u32,
}

// SF Pro (variable, wght + opsz) is not shipped: without it the UI falls back to Inter, then Noto Sans
pub const UI_FONT: &str = ".local/share/fonts/SF-Pro/SF-Pro.ttf";
const UI_FALLBACKS: [&str; 14] = [
    "/usr/share/fonts/OTF/SF-Pro.ttf",
    "/usr/share/fonts/inter/InterVariable.ttf",
    "/usr/share/fonts/TTF/InterVariable.ttf",
    "/usr/share/fonts/noto/NotoSans-Regular.ttf",
    // Debian / Ubuntu / Fedora layouts
    "/usr/share/fonts/opentype/inter/Inter-Regular.otf",
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/google-noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/google-noto-vf/NotoSans[wght].ttf",
    // what a minimal system has
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf",
    "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
];
pub const ICON_FONT: &str = "/usr/share/noctalia/assets/fonts/noctalia-tabler.ttf";

// a UI font is installed (render tests are skipped without one: a bare build machine)
#[allow(dead_code)]
pub fn has_ui_font() -> bool {
    let home = std::env::var("HOME").unwrap_or_default();
    let first = std::env::var("MIST_FONT_DIR").map(|d| format!("{d}/SF-Pro.ttf")).unwrap_or_else(|_| format!("{home}/{UI_FONT}"));
    std::fs::File::open(first).is_ok() || UI_FALLBACKS.iter().any(|p| std::fs::File::open(p).is_ok())
}

impl Text {
    pub fn new() -> Text {
        Text::try_new().unwrap_or_else(|| {
            let missing = if has_ui_font() { format!("icon font: {} (is MIST_DIR the Mist checkout?)", crate::paths::mist_path("native/assets/tabler-icons.ttf")) } else { "UI font: install Inter, Noto Sans or DejaVu Sans".into() };
            panic!("no {missing}")
        })
    }
    /// None when no UI or icon font can be found (the compositor then draws without text instead of dying).
    pub fn try_new() -> Option<Text> {
        let home = std::env::var("HOME").unwrap_or_default();
        // MIST_FONT_DIR (the greeter: its user cannot read this home) holds SF-Pro.ttf + tabler-icons.ttf
        let dir = std::env::var("MIST_FONT_DIR").ok();
        let ui_path = dir.as_ref().map(|d| format!("{d}/SF-Pro.ttf")).unwrap_or_else(|| format!("{home}/{UI_FONT}"));
        let ui = Mapped::open(&ui_path).or_else(|| UI_FALLBACKS.iter().find_map(|p| Mapped::open(p)))?;
        // the repo's copy (native/assets), else Noctalia's
        let icons_path = dir.map(|d| format!("{d}/tabler-icons.ttf")).unwrap_or_else(|| crate::paths::mist_path("native/assets/tabler-icons.ttf"));
        let icons = Mapped::open(&icons_path).or_else(|| Mapped::open(ICON_FONT))?;
        let (ui, icons) = (ui.bytes(), icons.bytes());
        Some(Text { ui, icons, fb: vec![None; FALLBACKS.len()], fb_tried: vec![false; FALLBACKS.len()], alt: HashMap::new(), scale: ScaleContext::new(), shape: ShapeContext::new(), cache: HashMap::new(), shaped: HashMap::new(), lang_gen: crate::i18n::generation() })
    }
    fn font(&self, f: Face) -> FontRef<'static> {
        match f {
            Face::Ui | Face::Wide(_) => FontRef::from_index(self.ui, 0).unwrap(),
            Face::Alt(i) => self.alt.get(&i).copied().flatten().and_then(|b| FontRef::from_index(b, 0)).unwrap_or(FontRef::from_index(self.ui, 0).unwrap()),
            Face::Icons => FontRef::from_index(self.icons, 0).unwrap(),
            Face::Fb(i) => FontRef::from_index(self.fb[i as usize].unwrap_or(self.ui), 0).unwrap_or(FontRef::from_index(self.ui, 0).unwrap()),
        }
    }
    fn fallback(&mut self, i: usize) -> Option<FontRef<'static>> {
        if !self.fb_tried[i] {
            self.fb_tried[i] = true;
            self.fb[i] = Mapped::open(FALLBACKS[i]).map(|m| m.bytes());
        }
        self.fb[i].and_then(|b| FontRef::from_index(b, 0))
    }
    // the face that draws `ch`: SF Pro, else the first fallback that has it
    fn face_for(&mut self, base: Face, ch: char) -> Face {
        if base == Face::Icons || ch.is_control() || ch == ' ' {
            return base;
        }
        if let Face::Alt(i) = base {
            self.alt.entry(i).or_insert_with(|| ALT.get(i as usize / 16).and_then(|f| f.1.get(i as usize % 16)).and_then(|f| Mapped::open(&alt_path(f.1))).map(|m| m.bytes()));
            if self.font(base).charmap().map(ch) != 0 {
                return base;
            }
        }
        if self.font(Face::Ui).charmap().map(ch) != 0 {
            return if base.is_ui() { base } else { Face::Ui };
        }
        // variation selectors / joiners stay with what precedes them
        if matches!(ch as u32, 0xFE00..=0xFE0F | 0x200D | 0x20E3 | 0x1F3FB..=0x1F3FF) {
            return Face::Fb(0);
        }
        for i in 0..FALLBACKS.len() {
            if let Some(f) = self.fallback(i) {
                if f.charmap().map(ch) != 0 {
                    return Face::Fb(i as u8);
                }
            }
        }
        Face::Ui
    }
    // Txt.qml: wght = w, opsz = clamp(size, 8, 36)
    fn vars(face: Face, st: &Style) -> [(&'static str, f32); 3] {
        [("wght", st.weight), ("opsz", st.size.clamp(8.0, 36.0)), ("wdth", if let Face::Wide(w) = face { w as f32 } else { 100.0 })]
    }

    pub fn shape(&mut self, s: &str, st: &Style) -> std::rc::Rc<Shaped> {
        let px = px_size(st.face, st.size);
        let key = (s.to_string(), st.face, px.to_bits(), st.weight.to_bits() ^ st.spacing.to_bits().rotate_left(7), st.tnum as u8 | (st.verbatim as u8) << 1);
        // a new UI language: every cached string is in the old one
        if self.lang_gen != crate::i18n::generation() {
            self.shaped.clear();
            self.lang_gen = crate::i18n::generation();
        }
        if let Some(r) = self.shaped.get(&key) {
            return r.clone();
        }
        if self.shaped.len() > 2000 {
            self.shaped.clear();
        }
        // the UI language (i18n.rs): only on a miss, so a cached string costs nothing
        let tr = if st.face == Face::Icons || st.verbatim { std::borrow::Cow::Borrowed(s) } else { crate::i18n::tr(s) };
        let s: &str = &tr;
        let vars = Self::vars(st.face, st);
        // runs of one face each
        let mut runs: Vec<(Face, String)> = Vec::new();
        let mut prev = st.face;
        for ch in s.chars() {
            let mut f = self.face_for(st.face, ch);
            // a joiner / selector keeps the run it is in
            if matches!(ch as u32, 0xFE00..=0xFE0F | 0x200D | 0x20E3 | 0x1F3FB..=0x1F3FF) && !runs.is_empty() {
                f = prev;
            }
            match runs.last_mut() {
                Some((rf, rs)) if *rf == f => rs.push(ch),
                _ => runs.push((f, ch.to_string())),
            }
            prev = f;
        }
        let mut glyphs = Vec::new();
        let mut faces = Vec::new();
        let mut x = 0.0;
        let tn = [("tnum", 1u16)];
        for (f, rs) in &runs {
            let font = self.font(*f);
            let mut b = self.shape.builder(font).size(px);
            if f.is_ui() || matches!(f, Face::Alt(_)) {
                b = b.variations(vars.iter().copied());
            }
            if st.tnum && (f.is_ui() || matches!(f, Face::Alt(_))) {
                b = b.features(tn.iter().copied());
            }
            let mut sh = b.build();
            sh.add_str(rs);
            sh.shape_with(|c| {
                for g in c.glyphs {
                    glyphs.push((g.id, x + g.x));
                    faces.push(*f);
                    x += g.advance + st.spacing;
                }
            });
        }
        let font = self.font(if matches!(st.face, Face::Icons | Face::Alt(_)) { st.face } else { Face::Ui });
        let coords: Vec<i16> = if st.face != Face::Icons { font.variations().normalized_coords(vars.iter().copied()).collect() } else { Vec::new() };
        let m = font.metrics(&coords).scale(px);
        let r = std::rc::Rc::new(Shaped { glyphs, faces, width: x, ascent: m.ascent, descent: m.descent });
        self.shaped.insert(key, r.clone());
        r
    }

    pub fn width(&mut self, s: &str, st: &Style) -> f32 {
        self.shape(s, st).width
    }

    // a style for text that has `max` px: enlarged text that does not fit gives back some of the enlargement
    // (never below the designed size) before the caller has to cut it. No change at 100%
    pub fn fit(&mut self, s: &str, st: &Style, max: f32) -> Style {
        let f = factor(st.size, scale());
        if f <= 1.0 {
            return *st;
        }
        let w = self.width(s, st);
        if w <= max {
            return *st;
        }
        Style { size: st.size * (max / w).max(1.0 / f), ..*st }
    }

    // the coverage bitmap of one glyph at a quarter-pixel horizontal offset
    pub fn glyph_in(&mut self, face: Face, st: &Style, id: u16, sub: u8) -> &Glyph {
        let px = px_size(face, st.size);
        let key = (face, id, px.to_bits(), st.weight.to_bits(), sub);
        if !self.cache.contains_key(&key) {
            if self.cache.len() > 4000 {
                self.cache.clear();
            }
            let font = self.font(face);
            let vars = Self::vars(face, st);
            let mut b = self.scale.builder(font).size(px).hint(false);
            if face.is_ui() || matches!(face, Face::Alt(_)) {
                b = b.variations(vars.iter().copied());
            }
            let mut sc = b.build();
            let g = if face == Face::Fb(0) {
                // colour emoji (CBDT bitmaps): RGBA, scaled to the text size
                let img = Render::new(&[Source::ColorOutline(0), Source::ColorBitmap(swash::scale::StrikeWith::BestFit), Source::Outline]).format(Format::CustomSubpixel([0.0, 0.0, 0.0])).render(&mut sc, id);
                match img {
                    Some(i) if i.content == swash::scale::image::Content::Color => {
                        let (w, h) = (i.placement.width, i.placement.height);
                        let want = px * 1.17;
                        let k = if h as f32 > want * 1.2 { want / h as f32 } else { 1.0 };
                        let mut data = i.data.clone();
                        for p in data.chunks_exact_mut(4) {
                            let a = p[3] as u32;
                            for c in 0..3 {
                                p[c] = (p[c] as u32 * a / 255) as u8;
                            }
                        }
                        let (nw, nh) = (((w as f32 * k).round() as u32).max(1), ((h as f32 * k).round() as u32).max(1));
                        let mut out = vec![0u8; (nw * nh * 4) as usize];
                        if let (Some(src), Some(mut dst)) = (tiny_skia::Pixmap::from_vec(data, tiny_skia::IntSize::from_wh(w.max(1), h.max(1)).unwrap()), tiny_skia::Pixmap::new(nw, nh)) {
                            dst.draw_pixmap(0, 0, src.as_ref(), &tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bicubic, ..Default::default() }, tiny_skia::Transform::from_scale(nw as f32 / w as f32, nh as f32 / h as f32), None);
                            out = dst.take();
                        }
                        Glyph { left: (i.placement.left as f32 * k).round() as i32, top: (i.placement.top as f32 * k).round() as i32, w: nw, h: nh, data: out, color: true }
                    }
                    Some(i) => Glyph { left: i.placement.left, top: i.placement.top, w: i.placement.width, h: i.placement.height, data: i.data.chunks_exact(4).map(|p| p[3]).collect(), color: false },
                    None => Glyph { left: 0, top: 0, w: 0, h: 0, data: Vec::new(), color: false },
                }
            } else {
                let img = Render::new(&[Source::Outline])
                    .format(Format::Alpha)
                    .offset(Vector::new(sub as f32 / 4.0, 0.0))
                    .render(&mut sc, id);
                match img {
                    Some(i) => Glyph { left: i.placement.left, top: i.placement.top, w: i.placement.width, h: i.placement.height, data: i.data, color: false },
                    None => Glyph { left: 0, top: 0, w: 0, h: 0, data: Vec::new(), color: false },
                }
            };
            self.cache.insert(key, g);
        }
        &self.cache[&key]
    }
}

#[cfg(test)]
mod scale_tests {
    use super::factor;

    #[test]
    fn small_text_takes_the_whole_scale_big_text_none() {
        assert_eq!(factor(11.0, 1.25), 1.25);
        assert_eq!(factor(17.0, 1.25), 1.25);
        assert_eq!(factor(28.0, 1.25), 1.0);
        assert_eq!(factor(96.0, 1.25), 1.0);
        assert_eq!(factor(12.0, 1.0), 1.0);
        // a bigger style never comes out smaller than a smaller one
        for s in 8..60 {
            assert!((s + 1) as f32 * factor((s + 1) as f32, 1.3) > s as f32 * factor(s as f32, 1.3), "{s}");
        }
    }
}
