// Mist Recorder: the default microphone to ~/Muzyka/Nagrania as WAV (parec; 48 kHz mono, 5.8 MB a minute). The
// header is kept true while recording, so a killed app leaves a file that still plays. Nothing runs while stopped.
//   mist-ui-bin recorder [--png out.png]
use crate::appwin::{self, Cx, Ev, LEFT};
use crate::edit::clip_text;
use crate::gfx::Canvas;
use crate::mini::{self, acc, dim, fg, fill, Hits, Mini};
use crate::chrome::{self, TOP};
use crate::text::{Style, Text};
use smithay_client_toolkit::seat::keyboard::Keysym;
use std::any::Any;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::time::Instant;

const RATE: u32 = 48000;
const ROW: f32 = 56.0;
const LIST_TOP: f32 = 396.0;
const BARS: usize = 64;

/// The 44 bytes before `data` bytes of 16 bit mono samples.
fn wav_header(data: u32) -> [u8; 44] {
    let mut h = [0u8; 44];
    let parts: [(usize, &[u8]); 4] = [(0, b"RIFF"), (8, b"WAVE"), (12, b"fmt "), (36, b"data")];
    for (at, s) in parts {
        h[at..at + s.len()].copy_from_slice(s);
    }
    for (at, v) in [(4, data.saturating_add(36)), (16, 16), (24, RATE), (28, RATE * 2), (40, data)] {
        h[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }
    for (at, v) in [(20, 1u16), (22, 1), (32, 2), (34, 16)] {
        h[at..at + 2].copy_from_slice(&v.to_le_bytes());
    }
    h
}

fn seconds(p: &std::path::Path) -> u64 {
    p.metadata().map(|m| m.len().saturating_sub(44) / (RATE as u64 * 2)).unwrap_or(0)
}
fn clock(s: u64) -> String {
    format!("{:02}:{:02}", s / 60, s % 60)
}

enum Msg {
    // the loudest sample of the last tenth of a second, 0..1
    Level(f32),
    Ended,
}

struct Take {
    child: std::process::Child,
    writer: std::thread::JoinHandle<()>,
    since: Instant,
}

#[derive(Clone, Copy, PartialEq)]
enum Hit {
    Record,
    Play(usize),
    Delete(usize),
}

pub struct Recorder {
    dir: PathBuf,
    files: Vec<PathBuf>,
    take: Option<Take>,
    levels: Vec<f32>,
    armed: Option<usize>,
    error: &'static str,
    scroll: f32,
    ptr: (f32, f32),
    height: f32,
    hits: Hits<Hit>,
}

fn list(dir: &std::path::Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "wav")).collect();
    // the names carry the date
    v.sort_by(|a, b| b.cmp(a));
    v
}

impl Recorder {
    pub fn new() -> Recorder {
        let dir = mini::user_dir(&["Muzyka", "Music"], &crate::i18n::tr("Nagrania"));
        Recorder { files: list(&dir), dir, take: None, levels: Vec::new(), armed: None, error: "", scroll: 0.0, ptr: (-1.0, -1.0), height: 520.0, hits: Default::default() }
    }
    fn start(&mut self, cx: &mut Cx) {
        let path = self.dir.join(format!("{} {}.wav", crate::i18n::tr("Nagranie"), mini::stamp()));
        let child = std::process::Command::new("parec")
            .args(["--format=s16le", &format!("--rate={RATE}"), "--channels=1", "--latency-msec=100", "--client-name=Mist"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .spawn();
        let file = std::fs::File::create_new(&path);
        let (Ok(mut child), Ok(mut file)) = (child, file) else {
            self.error = "Nie udało się nagrywać (potrzebne parec i mikrofon)";
            return;
        };
        let Some(mut out) = child.stdout.take() else { return };
        let tx = cx.tx.clone();
        let writer = std::thread::spawn(move || {
            let _ = file.write_all(&wav_header(0));
            let mut buf = [0u8; RATE as usize / 5];
            let (mut data, mut saved) = (0u32, 0u32);
            // a whole tenth of a second each time (an odd read would split a sample)
            while out.read_exact(&mut buf).is_ok() {
                if file.write_all(&buf).is_err() || data > u32::MAX - 1_000_000 {
                    break;
                }
                data += buf.len() as u32;
                if data - saved >= RATE * 2 {
                    saved = data;
                    let _ = file.seek(SeekFrom::Start(0)).and_then(|_| file.write_all(&wav_header(data))).and_then(|_| file.seek(SeekFrom::End(0)));
                }
                let peak = buf.chunks_exact(2).map(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs()).max().unwrap_or(0);
                let _ = tx.send(Box::new(Msg::Level(peak as f32 / 32768.0)));
            }
            let _ = file.seek(SeekFrom::Start(0)).and_then(|_| file.write_all(&wav_header(data)));
            let _ = tx.send(Box::new(Msg::Ended));
        });
        self.take = Some(Take { child, writer, since: Instant::now() });
        (self.error, self.levels) = ("", Vec::new());
    }
    fn stop(&mut self) {
        if let Some(mut take) = self.take.take() {
            let _ = take.child.kill();
            let _ = take.child.wait();
            let _ = take.writer.join();
            self.files = list(&self.dir);
        }
    }
    fn act(&mut self, h: Hit, cx: &mut Cx) {
        let armed = std::mem::take(&mut self.armed);
        match h {
            Hit::Record if self.take.is_some() => self.stop(),
            Hit::Record => self.start(cx),
            Hit::Play(i) => {
                if let Some(p) = self.files.get(i) {
                    appwin::spawn(&[&crate::paths::self_bin(), "player", &p.to_string_lossy()]);
                }
            }
            Hit::Delete(i) if armed == Some(i) => {
                if let Some(p) = self.files.get(i) {
                    if crate::files::fs::trash(&[p.to_string_lossy().into_owned()]).is_err() {
                        self.error = "Nie udało się przenieść do kosza";
                    }
                    self.files = list(&self.dir);
                }
            }
            Hit::Delete(i) => self.armed = Some(i),
        }
    }
}

impl Mini for Recorder {
    fn about(&self) -> (&'static str, &'static str, &'static str, (u32, u32), (u32, u32)) {
        ("recorder", "mist-recorder", "Dyktafon", (460, 620), (380, 480))
    }
    // closing ends the recording and keeps it
    fn closing(&mut self) -> bool {
        self.stop();
        true
    }
    fn message(&mut self, m: Box<dyn Any + Send>) -> bool {
        match m.downcast::<Msg>().map(|m| *m) {
            Ok(Msg::Level(v)) => {
                self.levels.push(v);
                if self.levels.len() > BARS {
                    self.levels.remove(0);
                }
                true
            }
            Ok(Msg::Ended) => {
                // parec died on its own
                if self.take.is_some() {
                    self.stop();
                    self.error = "Nagrywanie przerwane";
                }
                true
            }
            Err(_) => false,
        }
    }
    fn grabbable(&self, p: (f32, f32)) -> bool {
        p.1 < TOP && self.hits.at(p).is_none()
    }
    fn paint(&mut self, c: &mut Canvas, t: &mut Text) {
        self.hits.clear();
        self.height = c.h();
        let ptr = self.ptr;
        let accent = acc();
        let (w, h) = (c.w(), c.h());
        // ---- the recordings
        let num = Style::ui(12.0, 450.0).tnum().verbatim();
        for (i, p) in self.files.iter().enumerate() {
            let y = LIST_TOP + i as f32 * ROW - self.scroll;
            if y < LIST_TOP - 1.0 || y + ROW > h - 6.0 {
                continue;
            }
            chrome::hair(c, chrome::PAD, y, w - 2.0 * chrome::PAD);
            let name = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            clip_text(c, t, chrome::PAD, y + 20.0, chrome::PAD, w - 140.0, &name, &Style::ui(14.0, 550.0).verbatim(), fg());
            c.text(t, chrome::PAD, y + 40.0, &clock(seconds(p)), &num, dim());
            self.hits.icon(c, t, ptr, w - 96.0, y + 13.0, "playF", Hit::Play(i));
            if self.armed == Some(i) {
                c.rrect(w - 60.0, y + 13.0, 30.0, 30.0, 15.0, mini::red().alpha(0.8));
            }
            self.hits.icon(c, t, ptr, w - 60.0, y + 13.0, "trash", Hit::Delete(i));
        }
        // ---- the time, the level, the button
        let secs = self.take.as_ref().map(|r| r.since.elapsed().as_secs()).unwrap_or(0);
        let st = Style::ui(68.0, 200.0).tnum().verbatim();
        let s = clock(secs);
        let tw = t.width(&s, &st);
        c.text(t, (w - tw) / 2.0, 160.0, &s, &st, fg());
        let step = (w - 2.0 * chrome::PAD) / BARS as f32;
        for i in 0..BARS {
            let v = (i + self.levels.len()).checked_sub(BARS).and_then(|k| self.levels.get(k)).copied().unwrap_or(0.0);
            let bh = (v.sqrt() * 56.0).max(2.0);
            c.rrect(chrome::PAD + i as f32 * step, 236.0 - bh / 2.0, (step - 2.0).max(1.0), bh, 1.0, if self.take.is_some() { accent } else { fill(0.16) });
        }
        let (cx, cy) = (w / 2.0, 318.0);
        c.rrect(cx - 34.0, cy - 34.0, 68.0, 68.0, 34.0, fill(0.10));
        if self.take.is_some() {
            c.rrect(cx - 13.0, cy - 13.0, 26.0, 26.0, 6.0, mini::red());
        } else {
            c.rrect(cx - 26.0, cy - 26.0, 52.0, 52.0, 26.0, mini::red());
        }
        self.hits.add(cx - 34.0, cy - 34.0, 68.0, 68.0, Hit::Record);
        let note = if !self.error.is_empty() { self.error } else if self.files.is_empty() && self.take.is_none() { "Nagrania pojawią się tutaj" } else { "" };
        let st = Style::ui(12.5, 450.0);
        let tw = t.width(note, &st);
        c.text(t, (w - tw) / 2.0, 374.0, note, &st, if self.error.is_empty() { dim() } else { mini::red() });
        chrome::heading(c, t, chrome::PAD, 90.0, "Dyktafon");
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
                self.scroll = (self.scroll + dy).clamp(0.0, (self.files.len() as f32 * ROW - (self.height - LIST_TOP - 6.0)).max(0.0));
                true
            }
            Ev::Key(k, _) => {
                if k == Keysym::space {
                    self.act(Hit::Record, cx);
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
        return mini::png(Recorder::new(), out);
    }
    mini::run(Recorder::new(), args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header() {
        let h = wav_header(96000);
        assert_eq!(&h[..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(h[4..8].try_into().unwrap()), 96036);
        assert_eq!(u32::from_le_bytes(h[24..28].try_into().unwrap()), 48000);
        assert_eq!(u32::from_le_bytes(h[40..44].try_into().unwrap()), 96000);
    }
}
