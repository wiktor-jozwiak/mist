// Mist Mirror: the camera as a mirror, and a photo of it (saved the right way round, to ~/Obrazy/Lusterko). The
// picture comes from ffmpeg as raw 640×480 frames, 15 a second, only while the window is open.
// MIST_CAMERA=/dev/videoN picks the camera; MIST_CAMERA=test draws ffmpeg's test card (checks without a camera).
//   mist-ui-bin mirror [--png out.png]
use crate::appwin::{Cx, Ev, LEFT};
use crate::gfx::Canvas;
use crate::mini::{self, dim, Hits, Mini};
use crate::chrome::{self, TOP};
use crate::text::{Style, Text};
use smithay_client_toolkit::seat::keyboard::Keysym;
use std::any::Any;
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tiny_skia::{IntSize, Pixmap, PixmapPaint, Transform};

const FW: u32 = 640;
const FH: u32 = 480;
const BAR: f32 = 64.0;

fn ffmpeg(frames: Option<u32>) -> std::process::Command {
    let device = std::env::var("MIST_CAMERA").unwrap_or_else(|_| "/dev/video0".into());
    let mut c = std::process::Command::new("ffmpeg");
    c.args(["-hide_banner", "-loglevel", "quiet", "-nostdin"]);
    if device == "test" {
        c.args(["-re", "-f", "lavfi", "-i", "testsrc=size=640x480:rate=15"]);
    } else {
        c.args(["-f", "v4l2", "-i", &device]);
    }
    // the whole picture in the frame, bars beside it when the camera is wider
    c.args(["-vf", "fps=15,scale=640:480:force_original_aspect_ratio=decrease,pad=640:480:(ow-iw)/2:(oh-ih)/2,format=rgba"]);
    if let Some(n) = frames {
        c.args(["-frames:v", &n.to_string()]);
    }
    c.args(["-f", "rawvideo", "-"]);
    c.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null());
    c
}

fn frame(data: Vec<u8>) -> Option<Pixmap> {
    // opaque RGBA is its own premultiplied form
    Pixmap::from_vec(data, IntSize::from_wh(FW, FH)?)
}

enum Msg {
    Frame(Vec<u8>),
    Ended,
}

#[derive(Clone, Copy, PartialEq)]
enum Hit {
    Shoot,
}

pub struct Mirror {
    child: Option<std::process::Child>,
    // a frame is on its way to the window: the reader drops those it cannot draw
    busy: Arc<AtomicBool>,
    last: Option<Pixmap>,
    failed: bool,
    status: String,
    ptr: (f32, f32),
    hits: Hits<Hit>,
}

impl Mirror {
    pub fn new() -> Mirror {
        Mirror { child: None, busy: Default::default(), last: None, failed: false, status: String::new(), ptr: (-1.0, -1.0), hits: Default::default() }
    }
    fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
    fn shoot(&mut self) {
        let Some(pm) = &self.last else { return };
        let dir = mini::user_dir(&["Obrazy", "Pictures"], &crate::i18n::tr("Lusterko"));
        let path = dir.join(format!("{} {}.png", crate::i18n::tr("Zdjęcie"), mini::stamp()));
        self.status = match pm.save_png(&path) {
            Ok(()) => format!("Zapisano: {}", path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()),
            Err(_) => "Nie udało się zapisać".into(),
        };
    }
}

impl Drop for Mirror {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Mini for Mirror {
    fn about(&self) -> (&'static str, &'static str, &'static str, (u32, u32), (u32, u32)) {
        ("mirror", "mist-mirror", "Lusterko", (FW + 32, TOP as u32 + 16 + FH + BAR as u32), (360, 340))
    }
    fn open(&mut self, _args: Vec<String>, cx: &mut Cx) {
        if self.child.is_some() {
            return;
        }
        self.failed = false;
        let Ok(mut child) = ffmpeg(None).spawn() else {
            self.failed = true;
            return;
        };
        let Some(mut out) = child.stdout.take() else { return };
        let (tx, busy) = (cx.tx.clone(), self.busy.clone());
        std::thread::spawn(move || {
            let mut buf = vec![0u8; (FW * FH * 4) as usize];
            while out.read_exact(&mut buf).is_ok() {
                if !busy.swap(true, Ordering::AcqRel) && tx.send(Box::new(Msg::Frame(buf.clone()))).is_err() {
                    return;
                }
            }
            let _ = tx.send(Box::new(Msg::Ended));
        });
        self.child = Some(child);
    }
    fn closing(&mut self) -> bool {
        self.stop();
        true
    }
    fn message(&mut self, m: Box<dyn Any + Send>) -> bool {
        match m.downcast::<Msg>().map(|m| *m) {
            Ok(Msg::Frame(data)) => {
                self.busy.store(false, Ordering::Release);
                self.last = frame(data);
                true
            }
            Ok(Msg::Ended) => {
                self.stop();
                self.failed = true;
                true
            }
            Err(_) => false,
        }
    }
    fn grabbable(&self, p: (f32, f32)) -> bool {
        p.1 < TOP
    }
    fn paint(&mut self, c: &mut Canvas, t: &mut Text) {
        self.hits.clear();
        let (w, h) = (c.w(), c.h());
        let (aw, ah) = (w - 32.0, (h - TOP - BAR - 16.0).max(1.0));
        match &self.last {
            Some(pm) if !self.failed => {
                let k = (aw / FW as f32).min(ah / FH as f32);
                let (x, y) = (16.0 + (aw - FW as f32 * k) / 2.0, TOP + 8.0 + (ah - FH as f32 * k) / 2.0);
                // drawn right to left: a mirror
                let q = PixmapPaint { quality: if (k - 1.0).abs() < 0.001 { tiny_skia::FilterQuality::Nearest } else { tiny_skia::FilterQuality::Bilinear }, ..Default::default() };
                c.pm.draw_pixmap(0, 0, pm.as_ref(), &q, Transform::from_row(-k, 0.0, 0.0, k, x + FW as f32 * k, y), None);
            }
            _ => {
                let msg = if self.failed { "Nie widzę kamery (potrzebne ffmpeg i wolna kamera)" } else { "Uruchamiam kamerę…" };
                let st = Style::ui(14.0, 500.0);
                let tw = t.width(msg, &st);
                c.text(t, (w - tw) / 2.0, TOP + 8.0 + ah / 2.0, msg, &st, dim());
            }
        }
        let cy = h - BAR / 2.0;
        c.rrect(w / 2.0 - 22.0, cy - 22.0, 44.0, 44.0, 22.0, chrome::acc());
        c.icon(t, w / 2.0, cy, "camera", 20.0, chrome::ink());
        self.hits.add(w / 2.0 - 22.0, cy - 22.0, 44.0, 44.0, Hit::Shoot);
        chrome::title(c, t, "Lusterko");
        c.text(t, 16.0, cy, &self.status, &Style::ui(11.5, 450.0), dim());
    }
    fn event(&mut self, ev: Ev, _cx: &mut Cx) -> bool {
        match ev {
            Ev::Motion(x, y) => {
                self.ptr = (x, y);
                false
            }
            Ev::Press(x, y, LEFT, _) => {
                if self.hits.at((x, y)) == Some(Hit::Shoot) {
                    self.shoot();
                }
                true
            }
            Ev::Key(k, _) => {
                if matches!(k, Keysym::space | Keysym::Return) {
                    self.shoot();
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
        let mut m = Mirror::new();
        m.last = ffmpeg(Some(1)).output().ok().and_then(|o| frame(o.stdout));
        return mini::png(m, out);
    }
    mini::run(Mirror::new(), args)
}
