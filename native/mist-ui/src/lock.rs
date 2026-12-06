// The session lock (was Lock.qml + lock/MacLock.qml, removed; see git history): `mist-ui-bin lock [preview N]`, its own process that
// lives only while the screen is locked (ext-session-lock; if it dies the compositor keeps the session
// locked and the next `mist-ui-bin lock` takes over). PAM "login" checks the password in a thread.
// macOS look: the photo wallpaper, blurred and dimmed once awake (first key / mouse move, back after 30 s
// idle with an empty field), the date above big glass numerals at the top, avatar + name + password
// capsule at the bottom of the main monitor; a wrong password shakes the capsule and clears it.
use crate::gfx::{Canvas, Rgba};
use crate::text::{Style, Text};
use calloop::timer::{TimeoutAction, Timer};
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState},
    delegate_compositor, delegate_keyboard, delegate_output, delegate_pointer, delegate_registry, delegate_seat, delegate_session_lock, delegate_shm,
    output::{OutputHandler, OutputState},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{
        keyboard::{KeyEvent, KeyboardHandler, Keysym, Modifiers, RawModifiers},
        pointer::{PointerEvent, PointerEventKind, PointerHandler},
        Capability, SeatHandler, SeatState,
    },
    session_lock::{SessionLock, SessionLockHandler, SessionLockState, SessionLockSurface, SessionLockSurfaceConfigure},
    shm::{slot::SlotPool, Shm, ShmHandler},
};
use std::time::{Duration, Instant};
use tiny_skia::{Pixmap, PixmapPaint, Transform};
use wayland_client::{globals::registry_queue_init, protocol::{wl_keyboard, wl_output, wl_pointer, wl_seat, wl_shm, wl_surface}, Connection, QueueHandle};
use wayland_protocols::wp::cursor_shape::v1::client::{wp_cursor_shape_device_v1, wp_cursor_shape_manager_v1};

use crate::paths::primary_monitor;

// ------------------------------------------------------------------ secrets
// Zero a buffer's whole capacity before it is freed or reused (bytes past len keep what pop() removed).
// Volatile stores + fence so the compiler cannot drop them as dead writes.
fn wipe_vec(v: &mut Vec<u8>) {
    let p = v.as_mut_ptr();
    for i in 0..v.capacity() {
        unsafe { std::ptr::write_volatile(p.add(i), 0) };
    }
    std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
    v.clear();
}
fn wipe(s: &mut String) {
    // all zero bytes stay valid UTF-8
    wipe_vec(unsafe { s.as_mut_vec() });
}
// every string in a JSON value (the greetd request carrying the password)
fn wipe_json(v: &mut serde_json::Value) {
    use serde_json::Value;
    match v {
        Value::String(s) => wipe(s),
        Value::Array(a) => a.iter_mut().for_each(wipe_json),
        Value::Object(o) => o.values_mut().for_each(wipe_json),
        _ => {}
    }
}
// the typed password lives in one buffer this big, so typing does not reallocate and leave copies behind
const PW_CAP: usize = 256;

// ------------------------------------------------------------------ the password being typed
// One fixed buffer, a caret (byte index on a char boundary) and "all selected" (Ctrl+A: the next key replaces
// or deletes everything). Every removal zeroes the bytes past the end, so no cut character stays in the spare
// capacity; input that would not fit is refused rather than reallocating (a moved buffer leaves a copy).
struct Pw {
    s: String,
    caret: usize,
    all: bool,
}
impl Pw {
    fn new() -> Pw {
        Pw { s: String::with_capacity(PW_CAP), caret: 0, all: false }
    }
    fn is_empty(&self) -> bool {
        self.s.is_empty()
    }
    fn chars(&self) -> usize {
        self.s.chars().count()
    }
    fn caret_chars(&self) -> usize {
        self.s[..self.caret].chars().count()
    }
    fn clear(&mut self) {
        wipe(&mut self.s);
        self.caret = 0;
        self.all = false;
    }
    // out to the checking thread; a fresh buffer takes what is typed meanwhile
    fn take(&mut self) -> String {
        self.caret = 0;
        self.all = false;
        std::mem::replace(&mut self.s, String::with_capacity(PW_CAP))
    }
    fn zero_tail(&mut self) {
        let v = unsafe { self.s.as_mut_vec() };
        let p = v.as_mut_ptr();
        for i in v.len()..v.capacity() {
            unsafe { std::ptr::write_volatile(p.add(i), 0) };
        }
        std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
    }
    fn insert(&mut self, t: &str) {
        if self.all {
            self.clear();
        }
        if self.s.len() + t.len() > self.s.capacity() {
            return;
        }
        self.s.insert_str(self.caret, t);
        self.caret += t.len();
    }
    fn prev(&self) -> usize {
        self.s[..self.caret].char_indices().next_back().map(|(i, _)| i).unwrap_or(0)
    }
    fn next(&self) -> usize {
        self.s[self.caret..].chars().next().map(|c| self.caret + c.len_utf8()).unwrap_or(self.caret)
    }
    fn cut(&mut self, a: usize, b: usize) {
        if a < b {
            self.s.replace_range(a..b, "");
            self.zero_tail();
        }
        self.caret = a;
    }
    // an editing key (Ctrl held: `ctrl`); false when it is not one
    fn key(&mut self, k: Keysym, ctrl: bool) -> bool {
        let (c, end) = (self.caret, self.s.len());
        match k {
            Keysym::BackSpace if self.all => self.clear(),
            // a hidden password has no words: Ctrl+Backspace takes everything before the caret
            Keysym::BackSpace if ctrl => self.cut(0, c),
            Keysym::BackSpace => {
                let p = self.prev();
                self.cut(p, c)
            }
            Keysym::Delete | Keysym::KP_Delete if self.all => self.clear(),
            Keysym::Delete | Keysym::KP_Delete if ctrl => self.cut(c, end),
            Keysym::Delete | Keysym::KP_Delete => {
                let n = self.next();
                self.cut(c, n)
            }
            Keysym::Left | Keysym::KP_Left => self.caret = if self.all || ctrl { 0 } else { self.prev() },
            Keysym::Right | Keysym::KP_Right => self.caret = if self.all || ctrl { end } else { self.next() },
            Keysym::Home | Keysym::KP_Home | Keysym::Up => self.caret = 0,
            Keysym::End | Keysym::KP_End | Keysym::Down => self.caret = end,
            Keysym::a | Keysym::A if ctrl => {
                self.all = !self.s.is_empty();
                return true;
            }
            Keysym::u | Keysym::U if ctrl => self.clear(),
            _ => return false,
        }
        self.all = false;
        true
    }
}

// the power menu of the lock / login screen (bottom right, like Windows)
#[derive(Clone, Copy, PartialEq, Debug)]
enum Power {
    Suspend,
    Reboot,
    Off,
    Firmware,
    Tty,
}
fn power_items() -> Vec<(u32, &'static str, Power)> {
    let mut v = vec![(0xf228, "Uśpij", Power::Suspend), (0xeb13, "Uruchom ponownie", Power::Reboot), (0xeb0d, "Wyłącz", Power::Off)];
    if std::path::Path::new("/sys/firmware/efi").exists() {
        v.push((0xef8e, "Uruchom ponownie do UEFI", Power::Firmware));
    }
    v.push((0xebdc, "Terminal (Ctrl+Alt+F2)", Power::Tty));
    v
}
// the command for an item, run off the UI thread; Err: the line to show
fn power_run(p: Power) -> Result<(), String> {
    let args: &[&str] = match p {
        Power::Suspend => &["suspend"],
        Power::Reboot => &["reboot"],
        Power::Off => &["poweroff"],
        Power::Firmware => &["reboot", "--firmware-setup"],
        Power::Tty => {
            // mist-comp (session and login screen) switches the VT on its IPC; elsewhere the keys do it
            return match crate::sysset::backend::comp_ipc("action vt 2") {
                Some(r) if r.starts_with("ok") => Ok(()),
                _ => Err("Naciśnij Ctrl+Alt+F2, aby przejść do terminala".into()),
            };
        }
    };
    let o = std::process::Command::new("systemctl").args(args).output().map_err(|e| e.to_string())?;
    if o.status.success() {
        Ok(())
    } else {
        let e = String::from_utf8_lossy(&o.stderr);
        Err(e.lines().last().filter(|l| !l.trim().is_empty()).map(|l| l.trim().to_string()).unwrap_or("Nie udało się".into()))
    }
}

// what the pointer is over on the main monitor
#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    None,
    Go,
    Eye,
    Power,
    Item(usize),
}
const PB_R: f32 = 20.0; // the power button's radius
const PB_M: f32 = 28.0; // its margin from the corner
const MENU_W: f32 = 268.0;
const ITEM_H: f32 = 40.0;

// ------------------------------------------------------------------ PAM
mod pam {
    use std::ffi::{CStr, CString};
    use std::os::raw::{c_char, c_int, c_void};
    #[repr(C)]
    struct Message {
        style: c_int,
        msg: *const c_char,
    }
    #[repr(C)]
    struct Response {
        resp: *mut c_char,
        retcode: c_int,
    }
    #[repr(C)]
    struct Conv {
        conv: extern "C" fn(c_int, *mut *const Message, *mut *mut Response, *mut c_void) -> c_int,
        data: *mut c_void,
    }
    #[link(name = "pam")]
    unsafe extern "C" {
        fn pam_start(service: *const c_char, user: *const c_char, conv: *const Conv, h: *mut *mut c_void) -> c_int;
        fn pam_authenticate(h: *mut c_void, flags: c_int) -> c_int;
        fn pam_end(h: *mut c_void, status: c_int) -> c_int;
    }
    struct Data {
        password: CString,
        info: String,
    }
    extern "C" fn conv(n: c_int, msg: *mut *const Message, resp: *mut *mut Response, data: *mut c_void) -> c_int {
        unsafe {
            let d = &mut *(data as *mut Data);
            let out = libc::calloc(n as usize, std::mem::size_of::<Response>()) as *mut Response;
            if out.is_null() {
                return 5; // PAM_BUF_ERR
            }
            for i in 0..n as isize {
                let m = &**msg.offset(i);
                match m.style {
                    1 | 2 => (*out.offset(i)).resp = libc::strdup(d.password.as_ptr()), // PROMPT_ECHO_OFF / ON
                    _ => {
                        if !m.msg.is_null() {
                            let t = CStr::from_ptr(m.msg).to_string_lossy();
                            if !d.info.is_empty() {
                                d.info.push(' ');
                            }
                            d.info.push_str(t.trim());
                        }
                    }
                }
            }
            *resp = out;
            0
        }
    }
    // Ok(()) or the message to show
    pub fn check(user: &str, password: &str) -> Result<(), String> {
        let mut d = Data { password: CString::new(password).unwrap_or_default(), info: String::new() };
        let c = Conv { conv, data: &mut d as *mut Data as *mut c_void };
        let (svc, u) = (CString::new("login").unwrap(), CString::new(user).unwrap_or_default());
        let mut h: *mut c_void = std::ptr::null_mut();
        unsafe {
            let r = pam_start(svc.as_ptr(), u.as_ptr(), &c, &mut h);
            if r != 0 {
                return Err("Nie można uruchomić PAM".into());
            }
            let r = pam_authenticate(h, 0);
            pam_end(h, r);
            // wipe the copy of the password
            let b = d.password.as_bytes().len();
            std::ptr::write_bytes(d.password.as_ptr() as *mut u8, 0, b);
            match r {
                0 => Ok(()),
                _ if super::lockout(&d.info).is_some() => Err(super::lockout(&d.info).unwrap()),
                11 => Err("Zbyt wiele prób, poczekaj chwilę".into()), // PAM_MAXTRIES
                7 => Err("Nieprawidłowe hasło".into()),               // PAM_AUTH_ERR
                _ if !d.info.is_empty() => Err(d.info),
                _ => Err("Nieprawidłowe hasło".into()),
            }
        }
    }
}

// ------------------------------------------------------------------ greetd (`mist-ui-bin greeter`)
// IPC: u32 length (native endian) + JSON. create_session -> answer the auth prompts -> start_session.
// Without GREETD_SOCK (dry run, tests) the password "test" logs in.
mod greetd {
    use serde_json::{json, Value};
    use std::{
        io::{Read, Write},
        os::unix::net::UnixStream,
    };

    // the request may carry the password: both it and its serialized copy are wiped once sent
    fn rpc(s: &mut UnixStream, mut v: Value) -> Result<Value, String> {
        let mut b = Vec::with_capacity(1024);
        let _ = serde_json::to_writer(&mut b, &v);
        super::wipe_json(&mut v);
        let io = |e: std::io::Error| format!("greetd: {e}");
        let sent = s.write_all(&(b.len() as u32).to_ne_bytes()).and_then(|_| s.write_all(&b));
        super::wipe_vec(&mut b);
        sent.map_err(io)?;
        let mut l = [0u8; 4];
        s.read_exact(&mut l).map_err(io)?;
        let mut r = vec![0u8; u32::from_ne_bytes(l) as usize];
        s.read_exact(&mut r).map_err(io)?;
        serde_json::from_slice(&r).map_err(|e| format!("greetd: {e}"))
    }

    fn fail(s: &mut UnixStream, r: &Value, said: &str) -> String {
        let _ = rpc(s, json!({ "type": "cancel_session" }));
        if let Some(m) = super::lockout(said) {
            return m;
        }
        match r["error_type"].as_str() {
            Some("auth_error") => "Nieprawidłowe hasło".into(),
            _ => r["description"].as_str().unwrap_or("Błąd greetd").to_string(),
        }
    }

    pub fn login(user: &str, pw: &str, cmd: &[String], env: &[String]) -> Result<(), String> {
        let Ok(sock) = std::env::var("GREETD_SOCK") else {
            return if pw == "test" { Ok(()) } else { Err("Nieprawidłowe hasło".into()) };
        };
        let mut s = UnixStream::connect(sock).map_err(|e| format!("greetd: {e}"))?;
        let mut r = rpc(&mut s, json!({ "type": "create_session", "username": user }))?;
        // PAM's info / error lines (pam_faillock says here that the account is locked)
        let mut said = String::new();
        loop {
            match r["type"].as_str() {
                Some("auth_message") => {
                    let answer = match r["auth_message_type"].as_str() {
                        Some("secret") | Some("visible") => json!(pw),
                        _ => {
                            said.push_str(r["auth_message"].as_str().unwrap_or(""));
                            said.push(' ');
                            Value::Null
                        }
                    };
                    r = rpc(&mut s, json!({ "type": "post_auth_message_response", "response": answer }))?;
                }
                Some("success") => break,
                _ => return Err(fail(&mut s, &r, &said)),
            }
        }
        r = rpc(&mut s, json!({ "type": "start_session", "cmd": cmd, "env": env }))?;
        if r["type"] == "success" {
            Ok(())
        } else {
            Err(fail(&mut s, &r, &said))
        }
    }
}

// pam_faillock's "account locked" (English or Polish PAM text) as one line for the field, with the minutes
// left when PAM gives them. Without it a locked account looked like a wrong password: three typos at boot
// locked the account for 10 min and the right password kept "failing" until a reboot emptied /run/faillock.
pub(crate) fn lockout(said: &str) -> Option<String> {
    let l = said.to_lowercase();
    if !(l.contains("locked") || l.contains("zablokowan")) {
        return None;
    }
    // "(9 minutes left to unlock)" / "(pozostało 9 minut do odblokowania)": the first number after the "("
    let mins = said.rsplit_once('(').and_then(|(_, r)| r.split(|c: char| !c.is_ascii_digit()).find(|x| !x.is_empty())?.parse::<u32>().ok());
    Some(match mins {
        Some(m) => format!("Konto zablokowane po błędnych hasłach, spróbuj za {} min", m.max(1)),
        None => "Konto zablokowane po błędnych hasłach, spróbuj za kilka minut".into(),
    })
}

/// greeter.json (install-greeter.sh): { user, name, avatar, wallpaper, session: [cmd...], env: [K=V...] },
/// avatar / wallpaper relative to the file.
struct Greeter {
    session: Vec<String>,
    env: Vec<String>,
}

// ------------------------------------------------------------------ pictures
fn home() -> String {
    std::env::var("HOME").unwrap_or_default()
}
fn photo_path() -> String {
    let c: serde_json::Value = std::fs::read_to_string(format!("{}/.config/mist/wallpaper.json", home())).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    c["image"].as_str().filter(|s| !s.is_empty()).map(String::from).unwrap_or(format!("{}/glow-ember.png", crate::paths::wallpaper_dir()))
}
// the photo cropped to w x h, premultiplied RGBA (opaque)
fn photo(path: &str, w: u32, h: u32) -> Pixmap {
    let mut pm = Pixmap::new(w, h).unwrap();
    pm.fill(tiny_skia::Color::from_rgba8(0x0b, 0x0f, 0x18, 255));
    if let Some(im) = image::ImageReader::open(path).ok().and_then(|r| r.with_guessed_format().ok()).and_then(|r| r.decode().ok()) {
        let im = im.resize_to_fill(w, h, image::imageops::FilterType::Triangle).to_rgba8();
        for (d, s) in pm.data_mut().chunks_exact_mut(4).zip(im.pixels()) {
            d[0] = s[0];
            d[1] = s[1];
            d[2] = s[2];
            d[3] = 255;
        }
    }
    pm
}
fn box_blur(buf: &mut [f32], w: usize, h: usize, r: usize) {
    let mut tmp = vec![0f32; w.max(h)];
    let win = (2 * r + 1) as f32;
    for pass in 0..2 {
        let (n_lines, len) = if pass == 0 { (h, w) } else { (w, h) };
        for l in 0..n_lines {
            let idx = |i: usize| if pass == 0 { l * w + i } else { i * w + l };
            // clamped edges (MultiEffect does not darken the borders)
            let get = |i: isize, b: &[f32]| b[idx(i.clamp(0, len as isize - 1) as usize)];
            let mut sum = 0.0;
            for i in -(r as isize)..=(r as isize) {
                sum += get(i, buf);
            }
            for i in 0..len {
                tmp[i] = sum / win;
                sum += get(i as isize + r as isize + 1, buf) - get(i as isize - r as isize, buf);
            }
            for i in 0..len {
                buf[idx(i)] = tmp[i];
            }
        }
    }
}
// MultiEffect blur .85 (of 64), saturation +.12, brightness -.08: at half size, 3 box passes, back up
fn frosted(src: &Pixmap) -> Pixmap {
    let (w, h) = (src.width(), src.height());
    let (hw, hh) = ((w / 2).max(1), (h / 2).max(1));
    let mut small = Pixmap::new(hw, hh).unwrap();
    small.draw_pixmap(0, 0, src.as_ref(), &PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() }, Transform::from_scale(0.5, 0.5), None);
    let n = (hw * hh) as usize;
    let mut ch: Vec<Vec<f32>> = (0..3).map(|c| small.data().chunks_exact(4).map(|p| p[c] as f32).collect()).collect();
    for c in ch.iter_mut() {
        for _ in 0..3 {
            box_blur(c, hw as usize, hh as usize, 9);
        }
    }
    let d = small.data_mut();
    for i in 0..n {
        let (r, g, b) = (ch[0][i] / 255.0, ch[1][i] / 255.0, ch[2][i] / 255.0);
        let l = 0.299 * r + 0.587 * g + 0.114 * b;
        let s = 1.12;
        let f = |v: f32| ((l + (v - l) * s) - 0.08).clamp(0.0, 1.0) * 255.0;
        d[i * 4] = f(r) as u8;
        d[i * 4 + 1] = f(g) as u8;
        d[i * 4 + 2] = f(b) as u8;
        d[i * 4 + 3] = 255;
    }
    let mut out = Pixmap::new(w, h).unwrap();
    out.draw_pixmap(0, 0, small.as_ref(), &PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() }, Transform::from_scale(w as f32 / hw as f32, h as f32 / hh as f32), None);
    out
}

fn glyph(c: &mut Canvas, t: &mut Text, cx: f32, cy: f32, cp: u32, size: f32, col: Rgba) {
    let s = char::from_u32(cp).unwrap_or(' ').to_string();
    let st = Style::icon(size);
    let w = t.width(&s, &st);
    c.text(t, cx - w / 2.0, cy, &s, &st, col);
}

// ------------------------------------------------------------------ the locker
// the password capsule
const FIELD_W: f32 = 244.0;
const FIELD_H: f32 = 36.0;
struct LSurf {
    output: wl_output::WlOutput,
    name: String,
    surface: SessionLockSurface,
    w: u32,
    h: u32,
    sharp: Option<Pixmap>,
    blurred: Option<Pixmap>,
    clock: Option<(i64, Pixmap)>, // date + glass time, per minute
    // (sharp, frosted), each with the vignette: a frame mixes the two by the awake level, then the clock and the
    // field (was the whole screen of every monitor per key, ~27 ms each); sharp/blurred are dropped once built
    base: Option<(Pixmap, Pixmap)>,
    drawn_aw: u16, // the awake level (of 256) the last frame mixed
    drawn_min: i64,
    canvas: Canvas,
    dirty: bool,
}

struct L {
    registry: RegistryState,
    outputs: OutputState,
    compositor: CompositorState,
    shm: Shm,
    seats: SeatState,
    lock_state: SessionLockState,
    lock: Option<SessionLock>,
    surfs: Vec<LSurf>,
    pool: SlotPool,
    text: Text,
    qh: QueueHandle<L>,
    keyboard: Option<wl_keyboard::WlKeyboard>,
    pointer: Option<wl_pointer::WlPointer>,
    // the arrow on every lock surface (without it the compositor keeps the last app's cursor, hidden if a video hid it)
    cursor_mgr: Option<wp_cursor_shape_manager_v1::WpCursorShapeManagerV1>,
    cursor_dev: Option<wp_cursor_shape_device_v1::WpCursorShapeDeviceV1>,
    // state
    user: String,
    full_name: String,
    face: Option<Pixmap>,
    pw: Pw,
    busy: bool,
    // Enter pressed while the last password was being checked: try what was typed meanwhile when it failed
    queued: bool,
    // the eye in the field: the password as text
    show: bool,
    mods: Modifiers,
    hover: Hit,
    // the power menu: open, its keyboard row
    menu: bool,
    menu_sel: Option<usize>,
    // the loop, for the keyboard's own key repeat (the compositors here send none)
    lh: Option<calloop::LoopHandle<'static, L>>,
    // a power command's failure comes back here
    ptx: calloop::channel::Sender<String>,
    message: String,
    awake: crate::anim::Anim,
    hint: crate::anim::Anim,
    go: crate::anim::Anim,
    last_input: Instant,
    last_ptr: (f64, f64),
    shake: Option<Instant>,
    spin: Instant,
    blink: Instant,
    blink_on: bool, // the cursor's phase last drawn (hard on/off like macOS: a repaint only per flip)
    unlocked: bool,
    exit: bool,
    tx: calloop::channel::Sender<Result<(), String>>,
    pending_len: usize,
    wall: String,
    greeter: Option<std::sync::Arc<Greeter>>,
}

// Ustawienia > Ekran blokady: one read of widgets.json ("lock") for this lock's life
fn lo(key: &str) -> String {
    static C: std::sync::OnceLock<crate::desktop::Cfg> = std::sync::OnceLock::new();
    C.get_or_init(crate::desktop::Cfg::load).s("lock", key)
}

// date + glass numerals (MacLock clock column), cached per minute by the caller
// (`mist-ui --lock-clock-png file` writes it over a dark ground, for checks)
pub fn clock_pm(t: &mut crate::text::Text, w: u32) -> Pixmap {
    let now = crate::data::now();
    let tm = crate::data::local(now);
    const DAYS: [&str; 7] = ["Niedziela", "Poniedziałek", "Wtorek", "Środa", "Czwartek", "Piątek", "Sobota"];
    let date = format!("{}, {} {}", DAYS[tm.tm_wday as usize], tm.tm_mday, crate::data::MONTHS_GEN[tm.tm_mon as usize]);
    // Ustawienia > Ekran blokady: the clock's size, weight and colour, the date, 12 or 24 hours. The room it
    // takes stays that of the big clock, so the rest of the screen never moves
    let (size, wght, colour, date_on, h12) = (lo("clock"), lo("clockw"), lo("clockc"), lo("date"), lo("h12") == "12");
    let date = if lo("datef") == "short" { format!("{}, {}.{:02}", crate::data::DAYS_SHORT[tm.tm_wday as usize], tm.tm_mday, tm.tm_mon + 1) } else { date };
    let time = crate::desktop::clock_str(now, h12);
    let ds = Style::ui(24.0, 600.0);
    let dh = crate::desktop::line_h(t, &ds);
    let k = match size.as_str() { "small" => 0.62f32, "hide" => 0.0, _ => 1.0 };
    let th = crate::desktop::line_h(t, &Style::ui(176.0, 700.0).spaced(-5.0)) - 44.0;
    let ts = Style::ui((176.0 * k).max(1.0), match wght.as_str() { "thin" => 300.0, "bold" => 850.0, _ => 700.0 }).spaced(-5.0 * k);
    let th_k = th * k;
    let pad = 60.0;
    let mut out = Canvas::new(w, (dh + th + 2.0 * pad) as u32);
    // date: shadow black .25, blur .5, 1 px down
    let mut l = Canvas::new(w, (dh + 2.0 * pad) as u32);
    let dw = t.width(&date, &ds);
    if date_on != "hide" {
        crate::desktop::text(&mut l, t, ((w as f32 - dw) / 2.0).round(), pad, &date, &ds, Rgba(1.0, 1.0, 1.0, 0.92), false, None);
    }
    crate::desktop::put_with_shadow(&mut out, &l.pm, 0, 0, 6.4, Rgba(0.0, 0.0, 0.0, 1.0), 0.25, 1);
    // time: the glyphs' alpha painted with the glass gradient (glasstext.frag), shadow .16 blur 40, 6 px down
    let tw = t.width(&time, &ts);
    let mut g = Canvas::new(w, (th + 2.0 * pad) as u32);
    let ty = pad; // the item's top; the glyphs sit 20 px higher (topPadding -20)
    if k > 0.0 {
        crate::desktop::text(&mut g, t, ((w as f32 - tw) / 2.0).round(), ty - 20.0 * k, &time, &ts, Rgba(1.0, 1.0, 1.0, 1.0), false, None);
    }
    let tint = crate::desktop::clock_colour(&colour);
    let th = th_k.max(1.0);
    let (c_top, c_mid, c_bot) = ([1.0f32, 1.0, 1.0, 0.97], [1.0f32, 1.0, 1.0, 0.84], [220.0 / 255.0, 232.0 / 255.0, 1.0, 0.74]);
    let (gw, gh) = (g.pm.width() as usize, g.pm.height() as usize);
    let d = g.pm.data_mut();
    for y in 0..gh {
        let v = ((y as f32 - ty) / th).clamp(0.0, 1.0);
        let c = if v < 0.5 {
            let k = v / 0.5;
            [0, 1, 2, 3].map(|i| c_top[i] + (c_mid[i] - c_top[i]) * k)
        } else {
            let k = (v - 0.5) / 0.5;
            [0, 1, 2, 3].map(|i| c_mid[i] + (c_bot[i] - c_mid[i]) * k)
        };
        let c = [c[0] * tint.0, c[1] * tint.1, c[2] * tint.2, c[3]];
        for x in 0..gw {
            let i = (y * gw + x) * 4;
            let a = d[i + 3] as f32 / 255.0 * c[3];
            d[i] = (c[0] * a * 255.0) as u8;
            d[i + 1] = (c[1] * a * 255.0) as u8;
            d[i + 2] = (c[2] * a * 255.0) as u8;
            d[i + 3] = (a * 255.0) as u8;
        }
    }
    let sh = crate::desktop::drop_shadow(&g.pm, 16.0, Rgba(2.0 / 255.0, 6.0 / 255.0, 16.0 / 255.0, 1.0), 0.16, 0, 6);
    let oy = dh as i32;
    out.pm.draw_pixmap(0, oy, sh.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    out.pm.draw_pixmap(0, oy, g.pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    out.pm
}

impl L {
    fn wake(&mut self) {
        let was = self.awake.target();
        self.awake.set(1.0, 450.0, crate::anim::Ease::OutCubic);
        self.last_input = Instant::now();
        self.blink = Instant::now();
        if was < 0.5 {
            self.dirty_all();
        } else {
            self.dirty_field();
        }
    }
    fn dirty_all(&mut self) {
        for s in &mut self.surfs {
            s.dirty = true;
        }
    }
    // only the monitor with the password field
    fn dirty_field(&mut self) {
        let m = self.main_surf();
        if let Some(s) = self.surfs.get_mut(m) {
            s.dirty = true;
        }
    }
    // the surface with the avatar and the password field: the primary monitor, else the first one (a primary
    // named in the config but not connected must not leave the lock without a field)
    fn main_surf(&self) -> usize {
        self.surfs.iter().position(|s| s.name == primary_monitor()).unwrap_or(0)
    }
    fn animating(&self) -> bool {
        self.awake.running() || self.hint.running() || self.go.running() || self.shake.map(|s| s.elapsed().as_millis() < 400).unwrap_or(false) || self.busy
    }
    fn submit(&mut self) {
        if self.busy {
            self.queued = true;
            return;
        }
        if self.pw.is_empty() {
            return;
        }
        self.busy = true;
        self.message.clear();
        let (user, mut pw, tx) = (self.user.clone(), self.pw.take(), self.tx.clone());
        self.pending_len = pw.chars().count();
        let greeter = self.greeter.clone();
        std::thread::spawn(move || {
            let r = match greeter {
                Some(g) => greetd::login(&user, &pw, &g.session, &g.env),
                None => pam::check(&user, &pw),
            };
            wipe(&mut pw);
            let _ = tx.send(r);
        });
        self.dirty_all();
    }

    fn add_output(&mut self, o: wl_output::WlOutput) {
        let Some(lock) = &self.lock else { return };
        let name = self.outputs.info(&o).and_then(|i| i.name.clone()).unwrap_or_default();
        if self.surfs.iter().any(|s| s.output == o) {
            return;
        }
        let surface = self.compositor.create_surface(&self.qh);
        let ls = lock.create_lock_surface(surface, &o, &self.qh);
        self.surfs.push(LSurf { output: o, name, surface: ls, w: 0, h: 0, sharp: None, blurred: None, clock: None, base: None, drawn_aw: u16::MAX, drawn_min: 0, canvas: Canvas::new(1, 1), dirty: true });
    }

    fn draw(&mut self, i: usize) {
        let (w, h) = (self.surfs[i].w, self.surfs[i].h);
        if w == 0 {
            return;
        }
        self.surfs[i].dirty = false;
        if self.surfs[i].name.is_empty() {
            self.surfs[i].name = self.outputs.info(&self.surfs[i].output).and_then(|i| i.name.clone()).unwrap_or_default();
            // a newly named monitor may take the field from the one drawing it now
            if !self.surfs[i].name.is_empty() {
                self.dirty_all();
            }
        }
        if self.surfs[i].base.is_none() {
            let p = photo(&self.wall, w, h);
            self.surfs[i].blurred = Some(frosted(&p));
            self.surfs[i].sharp = Some(p);
        }
        let minute = crate::data::now() / 60;
        if self.surfs[i].clock.as_ref().map(|c| c.0 != minute).unwrap_or(true) {
            let pm = clock_pm(&mut self.text, w);
            self.surfs[i].clock = Some((minute, pm));
        }
        let t0 = Instant::now();
        let aw = self.awake.value();
        // Rozmycie tapety: sharp until woken (the default), always, never
        let k = match lo("blur").as_str() { "always" => 256, "never" => 0, _ => (aw.clamp(0.0, 1.0) * 256.0).round() as u16 };
        let s = &mut self.surfs[i];
        let rebuilt = s.base.as_ref().map(|b| b.0.width() != w || b.0.height() != h).unwrap_or(true);
        if rebuilt {
            // Przyciemnienie: the vignette's strength, and a veil over the whole photo
            let dim: (f32, f32) = match lo("dim").as_str() { "none" => (0.0, 0.0), "strong" => (1.0, 0.28), _ => (1.0, 0.0) };
            let layer = |bg: &Pixmap| {
                let mut c = Canvas::new(w, h);
                c.pm.draw_pixmap(0, 0, bg.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                // soft vignette top and bottom
                if let Some(p) = crate::gfx::rrect_path(0.0, 0.0, w as f32, h as f32, 0.0) {
                    let k = Rgba(0.0, 0.0, 0.0, 1.0);
                    crate::desktop::fill_lin(&mut c, &p, (0.0, 0.0), (0.0, h as f32), &[(0.0, k.alpha(0.22 * dim.0 + dim.1)), (0.32, k.alpha(dim.1)), (0.7, k.alpha(dim.1)), (1.0, k.alpha(0.30 * dim.0 + dim.1))]);
                }
                c.pm
            };
            let (a, b) = (layer(s.sharp.as_ref().unwrap()), layer(s.blurred.as_ref().unwrap()));
            s.base = Some((a, b));
            s.sharp = None;
            s.blurred = None;
        }
        let fresh = rebuilt || s.drawn_aw != k || s.drawn_min != minute;
        s.drawn_min = minute;
        s.drawn_aw = k;
        let field = i == self.main_surf();
        let s = &mut self.surfs[i];
        if s.canvas.pm.width() != w || s.canvas.pm.height() != h {
            s.canvas = Canvas::new(w, h);
        }
        let mut c = std::mem::replace(&mut s.canvas, Canvas::new(1, 1));
        let (a, b) = s.base.as_ref().unwrap();
        mix(c.pm.data_mut(), a.data(), b.data(), k);
        if let Some((_, pm)) = &s.clock {
            c.pm.draw_pixmap(0, (h as f32 * if lo("pos") == "middle" { 0.26 } else { 0.075 }).round() as i32 - 60, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
        if field {
            // the frosted layer behind the field's glass
            let bl = self.surfs[i].base.take();
            self.who(&mut c, w as f32, h as f32, bl.as_ref().map(|b| &b.1));
            self.surfs[i].base = bl;
            self.chrome(&mut c, w as f32, h as f32);
        }
        let Ok((buf, data)) = self.pool.create_buffer(w as i32, h as i32, w as i32 * 4, wl_shm::Format::Argb8888) else {
            self.surfs[i].canvas = c;
            return;
        };
        c.to_bgra(data);
        self.surfs[i].canvas = c;
        // the background unchanged: only the field's rows reach the compositor
        let mut y0 = if fresh || !field { 0 } else { (self.field_top(h as f32) as i32 - 40).max(0) };
        if field {
            let (_, my, _, _) = Self::menu_box(w as f32, h as f32, 5);
            y0 = y0.min(my as i32 - 10).max(0);
        }
        let surf = self.surfs[i].surface.wl_surface();
        surf.damage_buffer(0, y0, w as i32, h as i32 - y0);
        let _ = buf.attach_to(surf);
        surf.commit();
        if std::env::var_os("MIST_LOCK_MS").is_some() {
            dbg_ms(&format!("draw {} {}x{} {} {:.2} ms", self.surfs[i].name, w, h, if fresh { "full" } else { "field" }, t0.elapsed().as_secs_f32() * 1000.0));
        }
    }
    // the avatar's top (who)
    fn field_top(&mut self, h: f32) -> f32 {
        let t = &mut self.text;
        let nh = crate::desktop::line_h(t, &Style::ui(17.0, 600.0));
        let hh = crate::desktop::line_h(t, &Style::ui(13.0, 500.0));
        h - (h * 0.09).round() - (72.0 + 12.0 + nh + 14.0 + FIELD_H + 12.0 + hh) - 30.0
    }

    // avatar, name, password capsule, hint
    fn who(&mut self, c: &mut Canvas, w: f32, h: f32, frost: Option<&Pixmap>) {
        let dx = self.shake_x();
        let t = &mut self.text;
        let raised = Rgba(0.0, 0.0, 0.0, 0.18);
        let ns = Style::ui(17.0, 600.0);
        let hs = Style::ui(13.0, 500.0);
        let (nh, hh) = (crate::desktop::line_h(t, &ns), crate::desktop::line_h(t, &hs));
        let total = 72.0 + 12.0 + nh + 14.0 + FIELD_H + 12.0 + hh;
        let top = h - (h * 0.09).round() - total;
        let cx = w / 2.0;
        // avatar (picture or initials on the grey gradient), shadow .28 blur .6, 2 px down
        let mut a = Canvas::new(72 + 60, 72 + 60);
        match &self.face {
            Some(f) => {
                let mut m = tiny_skia::Mask::new(a.pm.width(), a.pm.height()).unwrap();
                let mut pb = tiny_skia::PathBuilder::new();
                pb.push_circle(66.0, 66.0, 36.0);
                if let Some(p) = pb.finish() {
                    m.fill_path(&p, tiny_skia::FillRule::Winding, true, Transform::identity());
                }
                let k = 72.0 / f.width().min(f.height()) as f32;
                let (fw, fh) = (f.width() as f32 * k, f.height() as f32 * k);
                a.pm.draw_pixmap(0, 0, f.as_ref(), &PixmapPaint { quality: tiny_skia::FilterQuality::Bicubic, ..Default::default() }, Transform::from_row(k, 0.0, 0.0, k, 30.0 + (72.0 - fw) / 2.0, 30.0 + (72.0 - fh) / 2.0), Some(&m));
            }
            None => {
                let mut pb = tiny_skia::PathBuilder::new();
                pb.push_circle(66.0, 66.0, 36.0);
                if let Some(p) = pb.finish() {
                    crate::desktop::fill_lin(&mut a, &p, (0.0, 30.0), (0.0, 102.0), &[(0.0, Rgba::hex("#a9b1be")), (1.0, Rgba::hex("#6c7482"))]);
                }
                let ini: String = self.full_name.split(' ').filter(|s| !s.is_empty()).take(2).filter_map(|s| s.chars().next()).flat_map(|c| c.to_uppercase()).collect();
                let is = Style::ui(28.0, 600.0);
                let iw = t.width(&ini, &is);
                let ih = crate::desktop::line_h(t, &is);
                crate::desktop::text(&mut a, t, 66.0 - iw / 2.0, 66.0 - ih / 2.0, &ini, &is, Rgba(1.0, 1.0, 1.0, 1.0), false, None);
            }
        }
        // hairline ring: the avatar stays apart from a light wallpaper
        crate::desktop::border(&mut a, 30.0, 30.0, 72.0, 72.0, 36.0, 1.0, Rgba(1.0, 1.0, 1.0, 0.22));
        if lo("avatar") != "hide" {
            crate::desktop::put_with_shadow(c, &a.pm, (cx - 66.0) as i32, (top - 30.0) as i32, 7.7, Rgba(0.0, 0.0, 0.0, 1.0), 0.28, 2);
        }
        // name
        let mut y = top + 72.0 + 12.0;
        let nw = t.width(&self.full_name, &ns);
        c.text(t, (cx - nw / 2.0).round(), y + nh / 2.0 + 1.0, &self.full_name, &ns, raised);
        crate::desktop::text(c, t, (cx - nw / 2.0).round(), y, &self.full_name, &ns, Rgba(1.0, 1.0, 1.0, 1.0), false, None);
        y += nh + 14.0;
        // password capsule (shakes on a wrong password)
        let (bx, by, bw, bh) = ((cx - FIELD_W / 2.0 + dx).round(), y.round(), FIELD_W, FIELD_H);
        let rr = bh / 2.0;
        // frosted glass: the blurred wallpaper inside the capsule (also while the screen behind is still sharp),
        // a darker tint so white text reads on a light photo, a hairline and a top highlight
        if let (Some(f), Some(p)) = (frost, crate::gfx::rrect_path(bx, by, bw, bh, rr)) {
            let mut paint = tiny_skia::Paint::default();
            paint.anti_alias = true;
            paint.shader = tiny_skia::Pattern::new(f.as_ref(), tiny_skia::SpreadMode::Pad, tiny_skia::FilterQuality::Nearest, 1.0, Transform::identity());
            c.pm.fill_path(&p, &paint, tiny_skia::FillRule::Winding, Transform::identity(), None);
        }
        crate::desktop::rect(c, bx, by, bw, bh, rr, Rgba(0.0, 0.0, 0.0, 0.10));
        crate::desktop::rect(c, bx, by, bw, bh, rr, Rgba(1.0, 1.0, 1.0, 0.16));
        crate::desktop::border(c, bx, by, bw, bh, rr, 1.0, Rgba(1.0, 1.0, 1.0, 0.30));
        crate::desktop::rect(c, bx + rr, by + 1.0, bw - 2.0 * rr, 1.0, 0.0, Rgba(1.0, 1.0, 1.0, 0.26));
        let n = if self.busy { self.pending_len } else { self.pw.chars() };
        let fx = bx + 16.0;
        // the text runs up to the eye (or the arrow when the field is empty)
        let avail = bw - 16.0 - if n > 0 && !self.busy { 62.0 } else { 35.0 };
        let mid = by + bh / 2.0;
        let mut caret_x = fx;
        if n == 0 {
            let ps = Style::ui(14.0, 450.0);
            let ph = crate::desktop::line_h(t, &ps);
            crate::desktop::text(c, t, fx, by + (bh - ph) / 2.0, "Wpisz hasło", &ps, Rgba(1.0, 1.0, 1.0, 0.68), false, None);
        } else {
            // the eye shows the text itself (drawn a character at a time: Text's shape cache keys on the whole
            // string and would keep the password); the dots otherwise, and while it is being checked
            let plain = self.show && !self.busy;
            let upto = if self.busy { n } else { self.pw.caret_chars() };
            let (st, tw, cw) = if plain {
                let st = Style::ui(14.0, 500.0).verbatim();
                (st, secret_width(t, &self.pw.s, &st), secret_width(t, &self.pw.s[..self.pw.caret], &st))
            } else {
                let st = DOTS();
                let (a, b) = (t.width(&"●".repeat(n), &st), t.width(&"●".repeat(upto), &st));
                (st, a, b)
            };
            // scrolled so the caret stays in the field
            let off = (cw - avail + 3.0).max(0.0);
            if self.pw.all && !self.busy {
                let sw = (tw - off).min(avail) + 4.0;
                crate::desktop::rect(c, fx - 2.0, mid - 11.0, sw, 22.0, 5.0, Rgba(0.30, 0.56, 1.0, 0.55));
            }
            if plain {
                secret_text(c, t, fx - off, mid, fx, avail, &self.pw.s, &st, Rgba(1.0, 1.0, 1.0, 1.0));
            } else {
                crate::edit::clip_text(c, t, fx - off, mid, fx, avail, &"●".repeat(n), &st, Rgba(1.0, 1.0, 1.0, 1.0));
            }
            caret_x = fx + cw - off + if plain { 1.0 } else { 2.0 };
        }
        // blinking cursor: on / off (a repaint per flip, not a fade at 10 fps that stuttered)
        self.blink_on = blink_phase(self.blink);
        if !self.busy && self.blink_on && !self.pw.all {
            crate::desktop::rect(c, caret_x.round(), by + 10.0, 1.5, 16.0, 0.0, Rgba(1.0, 1.0, 1.0, 0.9));
        }
        // the eye: show / hide the password
        if n > 0 && !self.busy {
            let ex = bx + bw - 17.0 - 28.0;
            if self.hover == Hit::Eye {
                crate::desktop::circle(c, ex, mid, 12.0, Rgba(1.0, 1.0, 1.0, 0.18));
            }
            glyph(c, t, ex, mid, if self.show { 0xecf0 } else { 0xea9a }, 16.0, Rgba(1.0, 1.0, 1.0, 0.86));
        }
        // arrow / spinner on the right
        let (gx, gy) = (bx + bw - 5.0 - 12.0, by + bh / 2.0);
        let go = self.go.value();
        if go > 0.0 {
            crate::desktop::circle(c, gx, gy, 12.0, Rgba(1.0, 1.0, 1.0, (if self.hover == Hit::Go { 0.34 } else { 0.24 }) * go));
            glyph(c, t, gx, gy, 0xea1f, 15.0, Rgba(1.0, 1.0, 1.0, go));
        }
        if self.busy {
            // loader glyph turning once per 900 ms
            let ang = (self.spin.elapsed().as_millis() % 900) as f32 / 900.0 * 360.0;
            let mut l = Canvas::new(40, 40);
            glyph(&mut l, t, 20.0, 20.0, 0xf226, 17.0, Rgba(1.0, 1.0, 1.0, 0.85));
            c.pm.draw_pixmap(0, 0, l.pm.as_ref(), &PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() }, Transform::from_translate(gx, gy).pre_rotate(ang).pre_translate(-20.0, -20.0), None);
        }
        y += bh + 12.0;
        // hint / message
        let msg = if !self.message.is_empty() {
            self.message.clone()
        } else if self.mods.caps_lock {
            "Caps Lock włączony".into()
        } else if self.greeter.is_some() {
            "Naciśnij Enter, aby się zalogować".into()
        } else {
            "Naciśnij Enter, aby odblokować".into()
        };
        let ho = self.hint.value();
        if ho > 0.0 {
            let mw = t.width(&msg, &hs);
            c.text(t, (cx - mw / 2.0).round(), y + hh / 2.0 + 1.0, &msg, &hs, raised.alpha(0.18 * ho));
            crate::desktop::text(c, t, (cx - mw / 2.0).round(), y, &msg, &hs, Rgba(1.0, 1.0, 1.0, ho), false, None);
        }
    }

    // the field's box (no shake) on a monitor w x h: the same sums as who()
    fn field_box(&mut self, w: f32, h: f32) -> (f32, f32) {
        let t = &mut self.text;
        let hh = crate::desktop::line_h(t, &Style::ui(13.0, 500.0));
        let by = (h - (h * 0.09).round() - (FIELD_H + 12.0 + hh)).round();
        ((w / 2.0 - FIELD_W / 2.0).round(), by)
    }
    fn menu_box(w: f32, h: f32, n: usize) -> (f32, f32, f32, f32) {
        let mh = n as f32 * ITEM_H + 12.0;
        (w - PB_M - MENU_W, h - PB_M - 2.0 * PB_R - 10.0 - mh, MENU_W, mh)
    }
    fn hit(&mut self, x: f32, y: f32, w: f32, h: f32) -> Hit {
        if self.menu {
            let items = power_items();
            let (mx, my, mw, mh) = Self::menu_box(w, h, items.len());
            if x >= mx && x <= mx + mw && y >= my + 6.0 && y < my + mh - 6.0 {
                return Hit::Item((((y - my - 6.0) / ITEM_H) as usize).min(items.len() - 1));
            }
        }
        let (pcx, pcy) = (w - PB_M - PB_R, h - PB_M - PB_R);
        if (x - pcx).hypot(y - pcy) <= PB_R + 2.0 {
            return Hit::Power;
        }
        let (bx, by) = self.field_box(w, h);
        if y >= by - 4.0 && y <= by + FIELD_H + 4.0 && !self.busy && !self.pw.is_empty() {
            let gx = bx + FIELD_W - 17.0;
            if (x - gx).abs() < 14.0 {
                return Hit::Go;
            }
            if (x - (gx - 28.0)).abs() < 13.0 {
                return Hit::Eye;
            }
        }
        Hit::None
    }
    // the power button (bottom right) and its menu, on the main monitor
    fn chrome(&mut self, c: &mut Canvas, w: f32, h: f32) {
        let aw = self.awake.value().clamp(0.0, 1.0);
        let t = &mut self.text;
        let (pcx, pcy) = (w - PB_M - PB_R, h - PB_M - PB_R);
        let on = self.hover == Hit::Power || self.menu;
        crate::desktop::circle(c, pcx, pcy, PB_R, Rgba(1.0, 1.0, 1.0, if on { 0.30 } else { 0.10 + 0.08 * aw }));
        glyph(c, t, pcx, pcy, 0xeb0d, 19.0, Rgba(1.0, 1.0, 1.0, 0.75 + 0.25 * aw));
        if !self.menu {
            return;
        }
        let items = power_items();
        let (mx, my, mw, mh) = Self::menu_box(w, h, items.len());
        crate::desktop::rect(c, mx, my, mw, mh, 14.0, Rgba(0.08, 0.09, 0.12, 0.78));
        crate::desktop::border(c, mx, my, mw, mh, 14.0, 1.0, Rgba(1.0, 1.0, 1.0, 0.16));
        let st = Style::ui(14.0, 500.0);
        let lh = crate::desktop::line_h(t, &st);
        for (i, (ic, label, _)) in items.iter().enumerate() {
            let iy = my + 6.0 + i as f32 * ITEM_H;
            if self.hover == Hit::Item(i) || self.menu_sel == Some(i) {
                crate::desktop::rect(c, mx + 6.0, iy, mw - 12.0, ITEM_H, 9.0, Rgba(1.0, 1.0, 1.0, 0.14));
            }
            glyph(c, t, mx + 28.0, iy + ITEM_H / 2.0, *ic, 17.0, Rgba(1.0, 1.0, 1.0, 0.9));
            crate::desktop::text(c, t, mx + 50.0, iy + (ITEM_H - lh) / 2.0, label, &st, Rgba(1.0, 1.0, 1.0, 0.95), false, None);
        }
    }
    fn power(&mut self, p: Power) {
        self.menu = false;
        self.menu_sel = None;
        self.message.clear();
        let tx = self.ptx.clone();
        std::thread::spawn(move || {
            if let Err(m) = power_run(p) {
                let _ = tx.send(m);
            }
        });
        self.dirty_field();
    }

    fn key(&mut self, ev: KeyEvent) {
        dbg_ms("key");
        self.wake();
        let ctrl = self.mods.ctrl;
        // the power menu takes the keys while open
        if self.menu {
            let n = power_items().len();
            match ev.keysym {
                Keysym::Escape => {
                    self.menu = false;
                    self.menu_sel = None;
                }
                Keysym::Up => self.menu_sel = Some(self.menu_sel.map(|i| (i + n - 1) % n).unwrap_or(n - 1)),
                Keysym::Down | Keysym::Tab => self.menu_sel = Some(self.menu_sel.map(|i| (i + 1) % n).unwrap_or(0)),
                Keysym::Return | Keysym::KP_Enter | Keysym::space => {
                    if let Some(i) = self.menu_sel {
                        let p = power_items()[i].2;
                        self.power(p);
                    }
                }
                _ => {}
            }
            self.dirty_field();
            return;
        }
        match ev.keysym {
            Keysym::Return | Keysym::KP_Enter => self.submit(),
            Keysym::Escape => self.pw.clear(),
            // Ctrl+Shift+P: the power menu from the keyboard
            Keysym::P | Keysym::p if ctrl && self.mods.shift => {
                self.menu = true;
                self.menu_sel = Some(0);
            }
            // Alt+F8 (as Windows) shows / hides the password
            Keysym::F8 if self.mods.alt => self.show = !self.show,
            k if self.pw.key(k, ctrl) => {}
            _ => {
                if let Some(t) = ev.utf8.as_deref() {
                    if !ctrl && !t.is_empty() && !t.chars().any(|c| c.is_control()) {
                        self.pw.insert(t);
                        if !self.message.is_empty() && !self.busy {
                            self.message.clear();
                        }
                    }
                }
            }
        }
        self.update_anims();
        self.dirty_field();
    }

    fn shake_x(&self) -> f32 {
        let Some(s) = self.shake else { return 0.0 };
        let ms = s.elapsed().as_millis() as f32;
        // -14 (55, OutQuad), 12 (80), -9 (75), 6 (70), -3 (60), 0 (55)
        let keys = [(0.0, 0.0), (55.0, -14.0), (135.0, 12.0), (210.0, -9.0), (280.0, 6.0), (340.0, -3.0), (395.0, 0.0)];
        for k in 1..keys.len() {
            if ms <= keys[k].0 {
                let (t0, v0) = keys[k - 1];
                let (t1, v1) = keys[k];
                let mut p = (ms - t0) / (t1 - t0);
                if k == 1 {
                    p = 1.0 - (1.0 - p) * (1.0 - p);
                }
                return v0 + (v1 - v0) * p;
            }
        }
        0.0
    }

    fn update_anims(&mut self) {
        let hint_to = if !self.message.is_empty() || (self.mods.caps_lock && self.awake.target() > 0.5) { 0.95 } else if self.awake.target() > 0.5 { 0.62 } else { 0.0 };
        self.hint.set(hint_to, 300.0, crate::anim::Ease::Linear);
        self.go.set(if !self.pw.is_empty() && !self.busy { 1.0 } else { 0.0 }, 160.0, crate::anim::Ease::Linear);
    }
}

// out = a + (b - a) * k / 256 per byte (both premultiplied: the mix stays valid)
fn mix(out: &mut [u8], a: &[u8], b: &[u8], k: u16) {
    match k {
        0 => out.copy_from_slice(a),
        256.. => out.copy_from_slice(b),
        _ => {
            let (k, j) = (k as u16, 256 - k as u16);
            for ((o, &x), &y) in out.iter_mut().zip(a).zip(b) {
                *o = ((x as u16 * j + y as u16 * k) >> 8) as u8;
            }
        }
    }
}

// MIST_LOCK_MS: when things happen, ms since start (never which key: the log may reach the journal)
fn dbg_ms(what: &str) {
    static T0: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    let t0 = *T0.get_or_init(Instant::now);
    if std::env::var_os("MIST_LOCK_MS").is_some() {
        eprintln!("lock: {:>6} ms {what}", t0.elapsed().as_millis());
    }
}

// the shown password, one character per shape (no cache entry holds more than one of its letters)
fn secret_width(t: &mut Text, s: &str, st: &Style) -> f32 {
    let mut b = [0u8; 4];
    s.chars().map(|ch| t.width(ch.encode_utf8(&mut b), st)).sum()
}
#[allow(clippy::too_many_arguments)]
fn secret_text(c: &mut Canvas, t: &mut Text, x: f32, cy: f32, cx0: f32, cw: f32, s: &str, st: &Style, col: Rgba) {
    let mut b = [0u8; 4];
    let mut x = x;
    for ch in s.chars() {
        let g = ch.encode_utf8(&mut b);
        let w = t.width(g, st);
        if x + w > cx0 && x < cx0 + cw {
            crate::edit::clip_text(c, t, x, cy, cx0, cw, g, st, col);
        }
        x += w;
    }
}

#[allow(non_snake_case)]
fn DOTS() -> Style {
    Style::ui(12.0, 500.0).spaced(3.0)
}
const BLINK_MS: u128 = 530;
fn blink_phase(t: Instant) -> bool {
    (t.elapsed().as_millis() / BLINK_MS) % 2 == 0
}

// `mist-ui-bin lock pam-check`: one deliberately wrong password through PAM (proves the conversation works)
pub fn pam_check() -> i32 {
    let user = std::env::var("USER").unwrap_or_default();
    match pam::check(&user, "\u{1}mist-wrong-password\u{1}") {
        Ok(()) => { println!("unexpected success"); 1 }
        Err(m) => { println!("rejected: {m}"); 0 }
    }
}

pub fn run(args: &[String]) -> i32 {
    if args.first().map(|a| a == "pam-check").unwrap_or(false) {
        return pam_check();
    }
    // `greeter [greeter.json]`: the login screen under greetd (inside `mist-comp --session`)
    let greeter_cfg: Option<(String, serde_json::Value)> = (args.first().map(|a| a.as_str()) == Some("greeter")).then(|| {
        let path = args.get(1).cloned().unwrap_or("/usr/share/mist-greeter/greeter.json".into());
        let v = std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        (path, v)
    });
    let rel = |path: &str, f: &str| -> String {
        if f.is_empty() || f.starts_with('/') {
            f.to_string()
        } else {
            std::path::Path::new(path).parent().map(|d| d.join(f).to_string_lossy().into_owned()).unwrap_or_default()
        }
    };
    if greeter_cfg.is_none() {
        // one locker at a time (the greeter has its own compositor)
        let dir = format!("{}/mist", std::env::var("XDG_RUNTIME_DIR").unwrap_or("/tmp".into()));
        let _ = std::fs::create_dir_all(&dir);
        let lf = std::fs::OpenOptions::new().create(true).write(true).truncate(false).open(format!("{dir}/lock.lock")).expect("lock file");
        if unsafe { libc::flock(std::os::fd::AsRawFd::as_raw_fd(&lf), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return 0; // already locked
        }
        std::mem::forget(lf);
        // mist-wall pauses while locked (no one sees it under the lock surface)
        crate::paths::screen_note(None, Some(true));
    }
    let preview: Option<u64> = if args.first().map(|a| a == "preview").unwrap_or(false) { Some(args.get(1).and_then(|s| s.parse().ok()).unwrap_or(8).clamp(2, 30)) } else { None };
    dbg_ms("start");
    let conn = Connection::connect_to_env().expect("wayland");
    let (globals, queue) = registry_queue_init::<L>(&conn).expect("registry");
    let qh = queue.handle();
    let shm = Shm::bind(&globals, &qh).expect("wl_shm");
    let pool = SlotPool::new(1920 * 1080 * 4, &shm).expect("pool");
    let gs = |k: &str| greeter_cfg.as_ref().and_then(|(_, v)| v[k].as_str()).unwrap_or("").to_string();
    let user = if greeter_cfg.is_some() { gs("user") } else { std::env::var("USER").unwrap_or_default() };
    // full name from GECOS, word case normalised
    let full_name = {
        let u = std::ffi::CString::new(user.clone()).unwrap_or_default();
        let pw = unsafe { libc::getpwnam(u.as_ptr()) };
        let g = if pw.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr((*pw).pw_gecos).to_string_lossy().split(',').next().unwrap_or("").trim().to_string() } };
        let g = if !gs("name").is_empty() { gs("name") } else if g.is_empty() { user.clone() } else { g };
        g.split(' ').map(|s| { let mut c = s.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase()).unwrap_or_default() }).collect::<Vec<_>>().join(" ")
    };
    // ~/.face when there is one, else the initials
    let avatar = greeter_cfg.as_ref().map(|(p, _)| rel(p, &gs("avatar"))).filter(|a| !a.is_empty());
    let face = avatar.into_iter().chain([format!("{}/.face", home()), format!("{}/.face.icon", home()), format!("/var/lib/AccountsService/icons/{user}")]).find(|f| std::fs::metadata(f).map(|m| m.len() > 0).unwrap_or(false)).and_then(|f| {
        let im = image::ImageReader::open(&f).ok()?.with_guessed_format().ok()?.decode().ok()?.thumbnail(144, 144).to_rgba8();
        let (w, h) = im.dimensions();
        let mut data = im.into_raw();
        for p in data.chunks_exact_mut(4) {
            let a = p[3] as u32;
            for c in 0..3 {
                p[c] = (p[c] as u32 * a / 255) as u8;
            }
        }
        Pixmap::from_vec(data, tiny_skia::IntSize::from_wh(w, h)?)
    });
    let mut ev: calloop::EventLoop<L> = calloop::EventLoop::try_new().unwrap();
    let lh = ev.handle();
    calloop_wayland_source::WaylandSource::new(conn.clone(), queue).insert(lh.clone()).unwrap();
    let (tx, rx) = calloop::channel::channel::<Result<(), String>>();
    let (ptx, prx) = calloop::channel::channel::<String>();
    let mut l = L {
        registry: RegistryState::new(&globals),
        outputs: OutputState::new(&globals, &qh),
        compositor: CompositorState::bind(&globals, &qh).expect("compositor"),
        shm,
        seats: SeatState::new(&globals, &qh),
        lock_state: SessionLockState::new(&globals, &qh),
        lock: None,
        surfs: Vec::new(),
        pool,
        text: Text::new(),
        qh: qh.clone(),
        keyboard: None,
        pointer: None,
        cursor_mgr: globals.bind::<wp_cursor_shape_manager_v1::WpCursorShapeManagerV1, _, _>(&qh, 1..=1, ()).ok(),
        cursor_dev: None,
        user,
        full_name,
        face,
        pw: Pw::new(),
        busy: false,
        queued: false,
        show: false,
        mods: Modifiers::default(),
        hover: Hit::None,
        menu: false,
        menu_sel: None,
        lh: None,
        ptx,
        message: String::new(),
        awake: crate::anim::Anim::new(0.0),
        hint: crate::anim::Anim::new(0.0),
        go: crate::anim::Anim::new(0.0),
        last_input: Instant::now(),
        last_ptr: (-100.0, -100.0),
        shake: None,
        spin: Instant::now(),
        blink: Instant::now(),
        blink_on: true,
        unlocked: false,
        exit: false,
        tx,
        pending_len: 0,
        wall: match &greeter_cfg {
            Some((p, _)) => rel(p, &gs("wallpaper")),
            None => photo_path(),
        },
        greeter: greeter_cfg.as_ref().map(|(_, v)| {
            let list = |k: &str| v[k].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            let session: Vec<String> = list("session");
            std::sync::Arc::new(Greeter { session: if session.is_empty() { vec!["start-mist".into()] } else { session }, env: list("env") })
        }),
    };
    match l.lock_state.lock(&qh) {
        Ok(lk) => l.lock = Some(lk),
        Err(_) => {
            eprintln!("lock: ext-session-lock is not available");
            crate::paths::screen_note(None, Some(false));
            return 1;
        }
    }
    l.lh = Some(lh.clone());
    lh.insert_source(prx, |e, _, l: &mut L| {
        if let calloop::channel::Event::Msg(m) = e {
            l.message = m;
            l.update_anims();
            l.dirty_field();
        }
    })
    .unwrap();
    let outs: Vec<wl_output::WlOutput> = l.outputs.outputs().collect();
    for o in outs {
        l.add_output(o);
    }
    lh.insert_source(rx, |e, _, l: &mut L| {
        let calloop::channel::Event::Msg(r) = e else { return };
        l.busy = false;
        match r {
            Ok(()) => l.unlock(),
            Err(m) => {
                l.message = m;
                l.shake = Some(Instant::now());
                l.wake();
                // what was typed while PAM answered stays (it used to be dropped: the retyped password lost
                // its first letters and failed again); Enter pressed meanwhile tries it now
                if std::mem::take(&mut l.queued) && !l.pw.is_empty() {
                    l.submit();
                }
            }
        }
        l.update_anims();
        l.dirty_all();
    })
    .unwrap();
    let started = Instant::now();
    let demo = std::env::var_os("MIST_LOCK_DEMO").is_some();
    lh.insert_source(Timer::from_duration(Duration::from_millis(16)), move |_, _, l: &mut L| {
        if let Some(p) = preview {
            if started.elapsed().as_secs() >= p && !l.unlocked {
                l.unlock();
            }
            // MIST_LOCK_DEMO=1 (preview only): wakes at 1 s, then types a character every 120 ms (8 of them)
            let ms = started.elapsed().as_millis();
            if demo && ms >= 1000 {
                if l.awake.target() < 0.5 {
                    l.wake();
                }
                if ms >= 1600 && l.pw.chars() < ((ms - 1600) / 120).min(8) as usize {
                    l.pw.insert("x");
                    l.wake();
                    l.update_anims();
                    l.dirty_field();
                }
            }
        }
        // back to the sharp wallpaper after 30 s without input (empty field)
        if l.awake.target() > 0.5 && l.pw.is_empty() && !l.busy && l.last_input.elapsed().as_secs() >= 30 {
            l.awake.set(0.0, 450.0, crate::anim::Ease::OutCubic);
            l.show = false;
            l.menu = false;
            l.dirty_all();
        }
        // a visible password does not stay on an unattended screen
        if l.show && l.last_input.elapsed().as_secs() >= 30 {
            l.show = false;
            l.dirty_field();
        }
        l.update_anims();
        let anim = l.animating();
        // the cursor flips (field only), the minute turns (all); drawn after dispatch (draw_dirty)
        if l.awake.running() {
            l.dirty_all();
        } else if anim || blink_phase(l.blink) != l.blink_on {
            l.dirty_field();
        }
        if l.surfs.iter().any(|s| s.clock.as_ref().map(|c| c.0 != crate::data::now() / 60).unwrap_or(false)) {
            l.dirty_all();
        }
        // wake at the next cursor flip (a fixed 100 ms beat made it uneven), at most 250 ms for the rest
        let flip = (BLINK_MS - l.blink.elapsed().as_millis() % BLINK_MS) as u64 + 2;
        TimeoutAction::ToDuration(Duration::from_millis(if anim { 16 } else { flip.min(250) }))
    })
    .unwrap();
    while !l.exit {
        if ev.dispatch(Some(Duration::from_millis(500)), &mut l).is_err() {
            break;
        }
        // requests made while dispatching (the keyboard, on the seat's first event) go out before drawing: the
        // first frame decodes and blurs the photo (long on a cold boot) and keys typed meanwhile reached no
        // wl_keyboard and were lost
        let _ = conn.flush();
        // right after the event (a key used to wait for the timer: up to 100 ms per character)
        l.draw_dirty();
        let _ = conn.flush();
    }
    let _ = conn.roundtrip();
    crate::paths::screen_note(None, Some(false));
    0
}

impl L {
    fn draw_dirty(&mut self) {
        for i in 0..self.surfs.len() {
            if self.surfs[i].dirty {
                self.draw(i);
            }
        }
    }
    fn unlock(&mut self) {
        if self.unlocked {
            return;
        }
        self.unlocked = true;
        self.pw.clear();
        if let Some(lk) = self.lock.take() {
            lk.unlock();
        }
        self.surfs.clear();
        self.exit = true;
    }
}

impl SessionLockHandler for L {
    fn locked(&mut self, _: &Connection, _: &QueueHandle<Self>, _: SessionLock) {}
    fn finished(&mut self, _: &Connection, _: &QueueHandle<Self>, _: SessionLock) {
        // the compositor refused (another locker): nothing to do
        self.exit = true;
    }
    fn configure(&mut self, _: &Connection, _: &QueueHandle<Self>, surface: SessionLockSurface, c: SessionLockSurfaceConfigure, _: u32) {
        let Some(i) = self.surfs.iter().position(|s| s.surface.wl_surface() == surface.wl_surface()) else { return };
        let (w, h) = c.new_size;
        if self.surfs[i].w != w || self.surfs[i].h != h {
            self.surfs[i].base = None;
            self.surfs[i].clock = None;
        }
        self.surfs[i].w = w;
        self.surfs[i].h = h;
        self.draw(i);
    }
}
impl CompositorHandler for L {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: i32) {}
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: wl_output::Transform) {}
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: u32) {}
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
}
impl OutputHandler for L {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.outputs
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, o: wl_output::WlOutput) {
        self.add_output(o);
    }
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, o: wl_output::WlOutput) {
        self.surfs.retain(|s| s.output != o);
    }
}
impl ShmHandler for L {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}
impl SeatHandler for L {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seats
    }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
    fn new_capability(&mut self, _: &Connection, qh: &QueueHandle<Self>, seat: wl_seat::WlSeat, cap: Capability) {
        if cap == Capability::Keyboard && self.keyboard.is_none() {
            dbg_ms("keyboard created");
            // our own repeat (held Backspace, arrows): neither mist-comp nor Hyprland repeats for the client
            self.keyboard = match self.lh.clone() {
                Some(lh) => self.seats.get_keyboard_with_repeat(qh, &seat, None, lh, Box::new(|l: &mut L, _, ev| l.key(ev))).ok(),
                None => self.seats.get_keyboard(qh, &seat, None).ok(),
            };
        }
        if cap == Capability::Pointer && self.pointer.is_none() {
            self.pointer = self.seats.get_pointer(qh, &seat).ok();
        }
    }
    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat, _: Capability) {}
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}
impl KeyboardHandler for L {
    fn enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: &wl_surface::WlSurface, _: u32, _: &[u32], _: &[Keysym]) {
        dbg_ms("keyboard enter");
    }
    fn leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: &wl_surface::WlSurface, _: u32) {}
    fn press_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, ev: KeyEvent) {
        self.key(ev);
    }
    fn repeat_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, ev: KeyEvent) {
        self.key(ev);
    }
    fn release_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, _: KeyEvent) {}
    fn update_modifiers(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, m: Modifiers, _: RawModifiers, _: u32) {
        let caps = m.caps_lock != self.mods.caps_lock;
        self.mods = m;
        if caps {
            self.update_anims();
            self.dirty_field();
        }
    }
}
impl PointerHandler for L {
    fn pointer_frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_pointer::WlPointer, events: &[PointerEvent]) {
        for e in events {
            match e.kind {
                PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. } => {
                    if let PointerEventKind::Enter { serial } = e.kind {
                        if let (Some(mgr), Some(p)) = (&self.cursor_mgr, &self.pointer) {
                            let d = self.cursor_dev.get_or_insert_with(|| mgr.get_pointer(p, &self.qh, ()));
                            d.set_shape(serial, wp_cursor_shape_device_v1::Shape::Default);
                        }
                    }
                    let (x, y) = e.position;
                    if (x - self.last_ptr.0).abs() + (y - self.last_ptr.1).abs() > 6.0 {
                        self.wake();
                    }
                    self.last_ptr = (x, y);
                    // buttons live on the monitor with the field
                    let m = self.main_surf();
                    let on = self.surfs.get(m).filter(|s| s.surface.wl_surface() == &e.surface).map(|s| (s.w as f32, s.h as f32));
                    let hit = on.map(|(w, h)| self.hit(x as f32, y as f32, w, h)).unwrap_or(Hit::None);
                    if hit != self.hover {
                        self.hover = hit;
                        self.dirty_field();
                    }
                }
                PointerEventKind::Press { .. } => {
                    self.wake();
                    match self.hover {
                        Hit::Item(i) => {
                            let p = power_items()[i].2;
                            self.power(p);
                        }
                        Hit::Power => {
                            self.menu = !self.menu;
                            self.menu_sel = None;
                        }
                        // a click anywhere else closes the menu
                        _ if self.menu => {
                            self.menu = false;
                            self.menu_sel = None;
                        }
                        Hit::Go => self.submit(),
                        Hit::Eye => self.show = !self.show,
                        Hit::None => {}
                    }
                    self.dirty_field();
                }
                _ => {}
            }
        }
    }
}
impl ProvidesRegistryState for L {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
    registry_handlers![OutputState, SeatState];
}
delegate_compositor!(L);
delegate_output!(L);
delegate_shm!(L);
delegate_seat!(L);
delegate_keyboard!(L);
delegate_pointer!(L);
delegate_session_lock!(L);
delegate_registry!(L);
wayland_client::delegate_noop!(L: ignore wp_cursor_shape_manager_v1::WpCursorShapeManagerV1);
wayland_client::delegate_noop!(L: ignore wp_cursor_shape_device_v1::WpCursorShapeDeviceV1);

#[cfg(test)]
mod wipe_tests {
    use super::*;

    fn typed(s: &str) -> Pw {
        let mut p = Pw::new();
        p.insert(s);
        p
    }
    fn tail_zero(p: &Pw) -> bool {
        let v = p.s.as_bytes();
        let all = unsafe { std::slice::from_raw_parts(v.as_ptr(), p.s.capacity()) };
        all[v.len()..].iter().all(|&b| b == 0)
    }

    #[test]
    fn password_editing() {
        let mut p = typed("zażółć1");
        // caret moves by characters, inserts in the middle
        assert!(p.key(Keysym::Left, false));
        p.insert("X");
        assert_eq!(p.s, "zażółćX1");
        assert!(p.key(Keysym::Home, false));
        p.insert("_");
        assert_eq!(p.s, "_zażółćX1");
        // Backspace / Delete around the caret, zeroing what they cut
        assert!(p.key(Keysym::End, false));
        assert!(p.key(Keysym::BackSpace, false));
        assert_eq!(p.s, "_zażółćX");
        assert!(tail_zero(&p));
        assert!(p.key(Keysym::Home, false) && p.key(Keysym::Delete, false));
        assert_eq!(p.s, "zażółćX");
        // Ctrl+Backspace: everything before the caret
        assert!(p.key(Keysym::Right, false) && p.key(Keysym::Right, false) && p.key(Keysym::Right, false));
        assert!(p.key(Keysym::BackSpace, true));
        assert_eq!(p.s, "ółćX");
        assert!(tail_zero(&p));
        // Ctrl+A then a letter replaces, Ctrl+A then Backspace empties
        assert!(p.key(Keysym::a, true));
        assert!(p.all);
        p.insert("q");
        assert_eq!((p.s.as_str(), p.all, p.caret), ("q", false, 1));
        assert!(p.key(Keysym::a, true) && p.key(Keysym::BackSpace, false));
        assert!(p.is_empty() && tail_zero(&p));
        // Ctrl+A on nothing selects nothing; other keys are not ours
        assert!(p.key(Keysym::A, true));
        assert!(!p.all);
        assert!(!p.key(Keysym::Return, false));
        // never past the buffer: no reallocation
        let cap = p.s.capacity();
        for _ in 0..400 {
            p.insert("ż");
        }
        assert_eq!(p.s.capacity(), cap);
        assert!(p.s.len() <= cap);
        // take hands the text out and leaves a fresh buffer
        let mut t = p.take();
        assert!(p.is_empty() && p.caret == 0);
        wipe(&mut t);
    }

    #[test]
    fn lockout_messages() {
        assert_eq!(lockout("The account is locked due to 3 failed logins. (9 minutes left to unlock)").unwrap(), "Konto zablokowane po błędnych hasłach, spróbuj za 9 min");
        assert!(lockout("Konto zostało zablokowane").unwrap().contains("kilka minut"));
        assert!(lockout("Password: ").is_none());
        assert!(lockout("").is_none());
    }

    #[test]
    fn wipes_whole_capacity() {
        let mut s = String::with_capacity(PW_CAP);
        s.push_str("hunter2");
        s.pop(); // "2" stays past len
        let (p, cap) = (s.as_ptr(), s.capacity());
        wipe(&mut s);
        assert!(s.is_empty());
        assert_eq!((s.as_ptr(), s.capacity()), (p, cap)); // same buffer, still usable
        let raw = unsafe { std::slice::from_raw_parts(p, 7) };
        assert_eq!(raw, &[0u8; 7]);
    }

    #[test]
    fn wipes_json_strings() {
        let mut v = serde_json::json!({ "type": "post_auth_message_response", "response": "hunter2", "a": ["x"] });
        wipe_json(&mut v);
        assert_eq!(v, serde_json::json!({ "type": "", "response": "", "a": [""] }));
    }
}
