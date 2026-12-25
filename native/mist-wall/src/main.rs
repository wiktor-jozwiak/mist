// mist-wall: everything Mist draws on the GPU, in one process (the only one with a GL context: ~160 MB on
// NVIDIA). Started (and restarted) by mist-ui, one instance (flock).
//  - the wallpaper of every monitor (was LiveWallpaper.qml + LiveWall.qml): ~/.config/mist/wallpaper.json
//    {"live": id | "", "image", "tempo", "music"}. A live scene: shaders/live|fx|toon|scenic.frag (GLSL 150 in
//    shaders/glsl, made from the .qsb Qt used), presets from native/assets/live-presets.js; 30 fps (24 for calm scenes), at the
//    preset's render scale `res`, 5 behind windows (only their
//    blur shows it), paused under a fullscreen window or while the wallpaper gallery covers the monitor; the
//    music level lifts it gently. A photo: one texture per monitor size, cross-faded 600 ms, drawn only when
//    it changes. The desktop vignette (shaders/vignette.frag) over both on the main monitor.
//  - the weather sky of the desktop weather card (was components/Sky.qml): shaders/clouds.frag at half
//    resolution into a texture (every 2nd frame), shaders/sky.frag over it (on the wallpaper's ticks, 20 fps alone), in a Background
//    surface at the card's place ($XDG_RUNTIME_DIR/mist/sky.json, written by mist-ui, which draws the card's
//    text above it on the Bottom layer).
// std's println!/eprintln! panic when the write fails (a full disk under the log file, a closed pipe): with
// panic = "abort" one log line took the whole process down. These drop the error instead; being defined
// before the modules, they shadow the std macros in the whole crate.
macro_rules! eprintln {
    ($($t:tt)*) => {{ use std::io::Write as _; let _ = writeln!(std::io::stderr(), $($t)*); }};
}
#[allow(unused_macros)]
macro_rules! println {
    ($($t:tt)*) => {{ use std::io::Write as _; let _ = writeln!(std::io::stdout(), $($t)*); }};
}
#[path = "../../common/astro.rs"]
mod astro;
#[path = "../../common/paths.rs"]
mod paths;
#[path = "../../common/presets.rs"]
mod presets;
#[path = "../../common/sky.rs"]
mod sky;

use glow::HasContext;
use serde_json::Value;
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState, Region},
    delegate_compositor, delegate_layer, delegate_output, delegate_registry,
    output::{OutputHandler, OutputState},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    shell::{
        wlr_layer::{Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure},
        WaylandSurface,
    },
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use wayland_client::{globals::registry_queue_init, protocol::{wl_output, wl_surface}, Connection, Proxy, QueueHandle};

type Egl = khronos_egl::Instance<khronos_egl::Static>;

use paths::primary_monitor;
const FADE_MS: f32 = 600.0;
// the main monitor's scene is visible: only then is the music measured
static SHOWN: AtomicBool = AtomicBool::new(true);
static MUSIC_ON: AtomicBool = AtomicBool::new(false);
// mist-comp announces what windows cover (mistcover events): no window queries, no 8 s check
static COMP_COVER: AtomicBool = AtomicBool::new(false);
// a shader compiled: malloc_trim at this time (ms since the epoch, 0 = none)
static TRIM_AT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
// a shader compiled without the driver's cache at this time (0 = all cached)
static COLD_AT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
// software GL (llvmpipe: NVIDIA's kernel module older than its libraries until a reboot, no GPU): the live
// scene at half size and fewer frames (llvmpipe, 30 fps at full size: 457 % CPU); MIST_WALL_SOFT=1 forces it
static SOFT: AtomicBool = AtomicBool::new(false);
// on battery (no mains online, a battery discharging): the live scene at the software rates (10 / 5 / 1 fps);
// read every 30 s by its own thread from /sys/class/power_supply (machines without one: never)
static ON_BATTERY: AtomicBool = AtomicBool::new(false);

fn on_battery(dir: &std::path::Path) -> bool {
    let Ok(rd) = std::fs::read_dir(dir) else { return false };
    let mut discharging = false;
    for e in rd.flatten() {
        let rd = |f: &str| std::fs::read_to_string(e.path().join(f)).map(|s| s.trim().to_string()).unwrap_or_default();
        match rd("type").as_str() {
            "Mains" | "USB" if rd("online") == "1" => return false,
            "Battery" if rd("status") == "Discharging" => discharging = true,
            _ => {}
        }
    }
    discharging
}
fn watch_power() {
    let dir = std::path::Path::new("/sys/class/power_supply");
    if !dir.exists() {
        return;
    }
    let _ = std::thread::Builder::new().name("power".into()).stack_size(64 * 1024).spawn(move || loop {
        let b = on_battery(dir);
        if ON_BATTERY.swap(b, Ordering::Relaxed) != b {
            eprintln!("mist-wall: {}", if b { "on battery: the live scene at a third of its rate" } else { "on mains: full rate" });
        }
        std::thread::sleep(Duration::from_secs(30));
    });
}

#[derive(PartialEq, Clone, Copy, Debug)]
enum Kind {
    Wall,
    Sky,
    Preview,
}

struct Surf {
    kind: Kind,
    output: wl_output::WlOutput,
    name: String,
    layer: LayerSurface,
    w: i32,
    h: i32,
    egl_win: Option<wayland_egl::WlEglSurface>,
    egl_surf: Option<khronos_egl::Surface>,
    last: Instant,
    dirty: bool,
}

struct Prog {
    prog: glow::Program,
    loc: HashMap<String, glow::UniformLocation>,
}

// one monitor's windows (Cover.qml)
#[derive(Clone, Default)]
struct Mon {
    name: String,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    reserved: [f64; 4],
    rects: Vec<(f64, f64, f64, f64)>,
    fs: bool,
}

struct LiveUniforms {
    shader: &'static str,
    time: [f32; 1],
    mode: [f32; 1],
    size: [f32; 2],
    c0: [f32; 4],
    c1: [f32; 4],
    c2: [f32; 4],
    c3: [f32; 4],
    opt: [f32; 4],
    sun: [f32; 4],
    wind_k: f32,
}

impl LiveUniforms {
    fn as_slice(&self) -> [(&'static str, &[f32]); 9] {
        [
            ("time", &self.time),
            ("mode", &self.mode),
            ("size", &self.size),
            ("c0", &self.c0),
            ("c1", &self.c1),
            ("c2", &self.c2),
            ("c3", &self.c3),
            ("opt", &self.opt),
            ("sun", &self.sun),
        ]
    }
}

struct CloudsUniforms {
    time: [f32; 1],
    fov: [f32; 1],
    pitch: [f32; 1],
    size: [f32; 2],
    sun_dir: [f32; 4],
    scene: [f32; 4],
    wx: [f32; 4],
    wx2: [f32; 4],
    bolt: [f32; 4],
    fx: [f32; 4],
}

impl CloudsUniforms {
    fn as_slice(&self) -> [(&'static str, &[f32]); 10] {
        [
            ("time", &self.time),
            ("fov", &self.fov),
            ("pitch", &self.pitch),
            ("size", &self.size),
            ("sunDir", &self.sun_dir),
            ("scene", &self.scene),
            ("wx", &self.wx),
            ("wx2", &self.wx2),
            ("bolt", &self.bolt),
            ("fx", &self.fx),
        ]
    }
}

struct SkyUniforms {
    time: [f32; 1],
    radius: [f32; 1],
    size: [f32; 2],
    sun: [f32; 4],
    moon: [f32; 4],
    moon_lit: [f32; 4],
    wx: [f32; 4],
    wx2: [f32; 4],
    fx: [f32; 4],
    bolt: [f32; 4],
    life: [f32; 4],
    env: [f32; 4],
    env2: [f32; 4],
    env3: [f32; 4],
    env4: [f32; 4],
    env5: [f32; 4],
}

impl SkyUniforms {
    fn as_slice(&self) -> [(&'static str, &[f32]); 16] {
        [
            ("time", &self.time),
            ("radius", &self.radius),
            ("size", &self.size),
            ("sun", &self.sun),
            ("moon", &self.moon),
            ("moonLit", &self.moon_lit),
            ("wx", &self.wx),
            ("wx2", &self.wx2),
            ("fx", &self.fx),
            ("bolt", &self.bolt),
            ("life", &self.life),
            ("env", &self.env),
            ("env2", &self.env2),
            ("env3", &self.env3),
            ("env4", &self.env4),
            ("env5", &self.env5),
        ]
    }
}

// a value that glides to a new target (QML Behavior: NumberAnimation, linear or InOutSine)
#[derive(Clone, Copy)]
struct Smooth {
    from: f32,
    to: f32,
    start: Instant,
    dur: f32,
    sine: bool,
}
impl Smooth {
    fn new(v: f32, dur_ms: f32, sine: bool) -> Smooth {
        Smooth { from: v, to: v, start: Instant::now(), dur: dur_ms / 1000.0, sine }
    }
    fn get(&self) -> f32 {
        let t = (self.start.elapsed().as_secs_f32() / self.dur).min(1.0);
        let e = if self.sine { -((std::f32::consts::PI * t).cos() - 1.0) / 2.0 } else { t };
        self.from + (self.to - self.from) * e
    }
    fn set(&mut self, v: f32) {
        if (v - self.to).abs() > 1e-6 {
            self.from = self.get();
            self.to = v;
            self.start = Instant::now();
        }
    }
}

struct Photo {
    path: String,
    tex: HashMap<(i32, i32), glow::Texture>,
    old: HashMap<(i32, i32), glow::Texture>,
    fade: Option<Instant>,
    asked: Vec<(String, i32, i32)>,
}

// the wallpaper gallery's full-screen preview (mist-ui writes $XDG_RUNTIME_DIR/mist/preview.json
// {"screen", "key": "live:<id>" | "photo:<path>"}): a Top-layer surface under mist-ui's gallery pane; the scene
// renders into fbo[cur], cross-faded 420 ms from the frozen fbo[1 - cur]
struct Prev {
    screen: String,
    key: String,
    shown: String,
    fbo: [Option<(glow::Framebuffer, glow::Texture)>; 2],
    size: (i32, i32),
    cur: usize,
    fade: Option<Instant>,
    photo: Option<(String, glow::Texture)>,
    asked: String,
    t: f64,
}
const PREV_FADE_MS: f32 = 420.0;

struct SkyState {
    rect: Option<(i32, i32, i32, i32)>, // on the primary monitor
    model: sky::Model,
    model_at: i64,
    off_x: f64,
    evo: f64,
    ct: f64,
    c_off: f64,
    c_evo: f64,
    tick: u32,
    last: Instant,
    last_bolt: [f64; 4],
    // smoothed inputs: cover, rain, snow, fog, haze, slant, frost, mist, heat, ground snow
    sm: [Smooth; 10],
    fbo: Option<(glow::Framebuffer, glow::Texture, i32, i32)>,
    hidden: bool,
    // the landscape under the sky (sky.json "land": 0 fields, 1 lake, 2 mountains, 3 city, 4 sea)
    land: i32,
    // the sky's corner radius: the card's less its 1 px rim (sky.json "r")
    sky_r: f32,
    // how strong falling rain and snow are drawn (sky.json "fx": 0 none, 0.55 soft, 1 full)
    fxk: f32,
    // the moment the card previews (sky.json "t", unix ms; 0 = now) and the glide of the shown moment to it:
    // from, to, since. The Sun and the Moon travel there in GLIDE_S instead of jumping
    pv: f64,
    glide: Option<(f64, f64, Instant)>,
    shown: f64,
}
const GLIDE_S: f64 = 0.7;

struct App {
    registry: RegistryState,
    outputs: OutputState,
    compositor: CompositorState,
    layer_shell: LayerShell,
    qh: QueueHandle<App>,
    surfs: Vec<Surf>,
    egl: Egl,
    display: khronos_egl::Display,
    config: khronos_egl::Config,
    ctx: khronos_egl::Context,
    gl: Option<glow::Context>,
    vao: Option<glow::VertexArray>,
    progs: HashMap<String, Option<Prog>>,
    // wallpaper
    presets: Vec<Value>,
    live: String,
    image: String,
    tempo: String,
    weather: Value,
    t: f64,
    t_last: Instant,
    energy: f32,
    energy_to: f32,
    gallery: (bool, String), // the wallpaper gallery is open on that monitor
    asleep: bool,            // nobody sees it: the monitors are off or the session is locked (screen.json)
    waiting: HashMap<wayland_client::backend::ObjectId, Instant>, // drawn, the compositor has not shown it yet
    prev: Prev,
    prev_tx: std::sync::mpsc::Sender<(String, i32, i32, Vec<u8>)>,
    prev_rx: std::sync::mpsc::Receiver<(String, i32, i32, Vec<u8>)>,
    hidden: HashMap<String, bool>,
    fs: HashMap<String, bool>,
    mons: Vec<Mon>,
    photo: Photo,
    photo_tx: std::sync::mpsc::Sender<(String, i32, i32, Vec<u8>)>,
    photo_rx: std::sync::mpsc::Receiver<(String, i32, i32, Vec<u8>)>,
    sky: SkyState,
    idle_since: Option<Instant>, // nothing of ours to draw since (ONDEMAND)
    preview_due: bool,
    target_fb: Option<glow::Framebuffer>, // None = the window; an FBO for --png
    low: HashMap<(i32, i32), (glow::Framebuffer, glow::Texture, i32, i32)>, // the live scene below window size (preset `res`, software GL), by window size
}

const SLACK: f32 = 0.008;
// started by mist-ui (MIST_WALL_ONDEMAND): with a photo, no weather card and the gallery closed nothing here
// needs a GL context; mist-ui draws the photo itself and this process leaves (exit 5) after IDLE_EXIT
static ONDEMAND: AtomicBool = AtomicBool::new(false);
static UP: AtomicBool = AtomicBool::new(false);
const IDLE_EXIT: Duration = Duration::from_secs(4);

fn home() -> String {
    std::env::var("HOME").unwrap_or_default()
}
// a check: while $XDG_RUNTIME_DIR/mist/wall-fps exists, the frames each surface drew go to stderr every 5 s
fn fps_note(name: &str, kind: Kind) {
    thread_local!(static N: std::cell::RefCell<(Instant, bool, Instant, HashMap<String, u32>)> =
        std::cell::RefCell::new((Instant::now(), false, Instant::now(), HashMap::new())));
    N.with(|n| {
        let mut n = n.borrow_mut();
        if n.0.elapsed() >= Duration::from_secs(1) {
            n.0 = Instant::now();
            n.1 = std::path::Path::new(&format!("{}/wall-fps", run_dir())).exists();
        }
        if !n.1 {
            return;
        }
        *n.3.entry(format!("{name}/{kind:?}")).or_default() += 1;
        if n.2.elapsed() >= Duration::from_secs(5) {
            let mut v: Vec<String> = n.3.iter().map(|(k, c)| format!("{k} {:.1}", *c as f32 / 5.0)).collect();
            v.sort();
            eprintln!("mist-wall fps: {}", v.join(", "));
            n.3.clear();
            n.2 = Instant::now();
        }
    });
}

fn run_dir() -> String {
    format!("{}/mist", std::env::var("XDG_RUNTIME_DIR").unwrap_or("/tmp".into()))
}
fn read_json(p: &str) -> Value {
    std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null)
}
fn now_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0)
}

// GLSL 150: shaders/glsl (generated once from the .qsb, see shaders/glsl/regen.sh), else taken from the Qt
// .qsb with qsb (cached by mtime in $XDG_RUNTIME_DIR/mist/shaders)
fn shader_src(name: &str) -> Option<String> {
    if name == "photo" {
        return Some(PHOTO.to_string());
    }
    if name == "scrim" {
        return Some(SCRIM.to_string());
    }
    if let Ok(src) = std::fs::read_to_string(paths::mist_path(&format!("shaders/glsl/{name}.frag"))) {
        return Some(src);
    }
    let qsb = paths::mist_path(&format!("shaders/{name}.frag.qsb"));
    let m = std::fs::metadata(&qsb).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    let dir = format!("{}/shaders", run_dir());
    let _ = std::fs::create_dir_all(&dir);
    let out = format!("{dir}/{name}.{m}.frag");
    if !std::path::Path::new(&out).exists() {
        std::process::Command::new("/usr/lib/qt6/bin/qsb").args(["-x", "glsl,150", "-o", &out, &qsb]).status().ok()?;
    }
    std::fs::read_to_string(out).ok()
}

// qt_TexCoord0 has its origin top-left; `mist_flip` renders into a texture the way Qt's layers do
const VERT: &str = "#version 150\nin vec2 pos;\nout vec2 qt_TexCoord0;\nuniform float mist_flip;\nvoid main() { qt_TexCoord0 = vec2(pos.x * 0.5 + 0.5, mix(0.5 - pos.y * 0.5, 0.5 + pos.y * 0.5, mist_flip)); gl_Position = vec4(pos, 0.0, 1.0); }\n";
// the photo (already cropped to the monitor), cross-fading from the previous one
const PHOTO: &str = "#version 150\nin vec2 qt_TexCoord0;\nout vec4 fragColor;\nuniform sampler2D a;\nuniform sampler2D b;\nuniform float mixk;\nvoid main() { fragColor = vec4(mix(texture(a, qt_TexCoord0).rgb, texture(b, qt_TexCoord0).rgb, mixk), 1.0); }\n";

// the gallery's scrim under the shelf and the title (Wallpapers.qml): bottom 55 %, black 0 -> .35 at 55 % -> .62,
// premultiplied (drawn here, not in mist-ui's pane, so Hyprland's blur behind the pane skips it)
const SCRIM: &str = "#version 150\nin vec2 qt_TexCoord0;\nout vec4 fragColor;\nvoid main() { float s = clamp((qt_TexCoord0.y - 0.45) / 0.55, 0.0, 1.0); float a = s < 0.55 ? 0.35 * s / 0.55 : 0.35 + 0.27 * (s - 0.55) / 0.45; fragColor = vec4(0.0, 0.0, 0.0, a); }\n";

// the photo cropped to w x h (PreserveAspectCrop) as RGBA, rows top first
fn decode_photo(path: &str, w: i32, h: i32) -> Vec<u8> {
    let im = image::ImageReader::open(path).ok().and_then(|r| r.with_guessed_format().ok()).and_then(|r| r.decode().ok());
    match im {
        Some(im) => im.resize_to_fill(w as u32, h as u32, image::imageops::FilterType::Triangle).to_rgba8().into_raw(),
        None => {
            let mut v = vec![0u8; (w * h * 4) as usize];
            v.chunks_exact_mut(4).for_each(|p| p[3] = 255);
            v
        }
    }
}

// `int m = int(_1920.mode + 0.5);` -> `int m = 3;`
fn fix_mode(src: &str, mode: &str) -> String {
    let Some(e) = src.find(".mode + 0.5)") else { return src.to_string() };
    let Some(s) = src[..e].rfind("int(") else { return src.to_string() };
    format!("{}{mode}{}", &src[..s], &src[e + ".mode + 0.5)".len()..])
}

impl App {
    fn gl(&self) -> &glow::Context {
        self.gl.as_ref().unwrap()
    }
    fn compile(&self, name: &str) -> Option<Prog> {
        // "toon#3": the shader with its mode fixed, so the driver compiles one scene, not all of them
        // (toon: 0.7 s, not 7.8 s)
        let src = match name.split_once('#') {
            Some((file, mode)) => fix_mode(&shader_src(file)?, mode),
            None => shader_src(name)?,
        };
        // the uniform block instance name SPIRV-Cross picked ("uniform buf _339;") and its fields
        let inst = src.lines().find_map(|l| l.trim().strip_prefix("uniform buf ").map(|r| r.trim_end_matches(';').trim().to_string())).unwrap_or_default();
        let mut names: Vec<(String, String)> = Vec::new();
        if let Some(s) = src.find("struct buf") {
            let e = src[s..].find("};").map(|e| e + s).unwrap_or(s);
            for l in src[s..e].lines() {
                if let Some(f) = l.trim().strip_suffix(';').and_then(|x| x.split_whitespace().nth(1)) {
                    names.push((f.to_string(), format!("{inst}.{f}")));
                }
            }
        }
        // plain uniforms (samplers, the photo's) and the vertex shader's flip
        for l in src.lines() {
            let l = l.trim();
            if l.starts_with("uniform ") && !l.starts_with("uniform buf ") {
                if let Some(n) = l.trim_end_matches(';').split_whitespace().last() {
                    names.push((n.to_string(), n.to_string()));
                }
            }
        }
        names.push(("mist_flip".into(), "mist_flip".into()));
        unsafe {
            let gl = self.gl();
            let vs = gl.create_shader(glow::VERTEX_SHADER).ok()?;
            gl.shader_source(vs, VERT);
            gl.compile_shader(vs);
            let fs = gl.create_shader(glow::FRAGMENT_SHADER).ok()?;
            gl.shader_source(fs, &src);
            gl.compile_shader(fs);
            if !gl.get_shader_compile_status(fs) {
                eprintln!("{}", gl.get_shader_info_log(fs));
                return None;
            }
            let p = gl.create_program().ok()?;
            gl.attach_shader(p, vs);
            gl.attach_shader(p, fs);
            gl.bind_attrib_location(p, 0, "pos");
            gl.link_program(p);
            if !gl.get_program_link_status(p) {
                eprintln!("{}", gl.get_program_info_log(p));
                return None;
            }
            // detached first: an attached shader (its source and the compiler's IR) lives as long as the program
            gl.detach_shader(p, vs);
            gl.detach_shader(p, fs);
            gl.delete_shader(vs);
            gl.delete_shader(fs);
            let mut loc = HashMap::new();
            for (k, n) in names {
                if let Some(l) = gl.get_uniform_location(p, &n) {
                    loc.insert(k, l);
                }
            }
            Some(Prog { prog: p, loc })
        }
    }
    fn ensure_prog(&mut self, name: &str) {
        if !self.progs.contains_key(name) {
            let t0 = Instant::now();
            let p = self.compile(name);
            if p.is_none() {
                eprintln!("mist-wall: shader {name} failed");
            }
            self.progs.insert(name.to_string(), p);
            // what the driver's compiler leaves on the heap back to the OS once it is done (it may compile while
            // drawing): ~5 MB of it
            TRIM_AT.store(now_ms() as u64 + 2000, Ordering::Relaxed);
            // not from the driver's shader cache (after a driver update, a changed shader): the driver keeps the
            // compiler's work as long as the process lives (NVIDIA: 88 MB PSS, 35 MB from the cache), so a
            // restart from the cache follows when nobody sees it (tick)
            if t0.elapsed() > Duration::from_millis(25) && COLD_AT.load(Ordering::Relaxed) == 0 && !SOFT.load(Ordering::Relaxed) {
                eprintln!("mist-wall: shader {name} compiled in {} ms (not cached)", t0.elapsed().as_millis());
                COLD_AT.store(now_ms() as u64, Ordering::Relaxed);
            }
        }
    }
    // use a program and set its uniforms (1, 2 or 4 floats; 16 = a matrix)
    fn run(&mut self, name: &str, u: &[(&str, &[f32])], samplers: &[(&str, glow::Texture)], flip: bool) {
        let key = match u.iter().find(|(k, _)| *k == "mode") {
            Some((_, m)) if matches!(name, "live" | "fx" | "toon" | "scenic" | "vivid") => format!("{name}#{}", (m[0] + 0.5) as i32),
            _ => name.to_string(),
        };
        let name = key.as_str();
        self.ensure_prog(name);
        let Some(Some(p)) = self.progs.get(name) else { return };
        let prog = p.prog;
        let loc = &p.loc;
        let gl = self.gl.as_ref().unwrap();
        unsafe {
            gl.use_program(Some(prog));
            for (k, v) in u {
                if let Some(l) = loc.get(*k) {
                    match v.len() {
                        1 => gl.uniform_1_f32(Some(l), v[0]),
                        2 => gl.uniform_2_f32(Some(l), v[0], v[1]),
                        4 => gl.uniform_4_f32(Some(l), v[0], v[1], v[2], v[3]),
                        16 => gl.uniform_matrix_4_f32_slice(Some(l), false, v),
                        _ => {}
                    }
                }
            }
            if let Some(l) = loc.get("qt_Matrix") {
                gl.uniform_matrix_4_f32_slice(Some(l), false, &[1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
            }
            if let Some(l) = loc.get("qt_Opacity") {
                gl.uniform_1_f32(Some(l), 1.0);
            }
            if let Some(l) = loc.get("mist_flip") {
                gl.uniform_1_f32(Some(l), if flip { 1.0 } else { 0.0 });
            }
            for (i, (k, t)) in samplers.iter().enumerate() {
                gl.active_texture(glow::TEXTURE0 + i as u32);
                gl.bind_texture(glow::TEXTURE_2D, Some(*t));
                if let Some(l) = loc.get(*k) {
                    gl.uniform_1_i32(Some(l), i as i32);
                }
            }
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }

    fn add_output(&mut self, o: wl_output::WlOutput) {
        let Some(info) = self.outputs.info(&o) else { return };
        let name = info.name.clone().unwrap_or_default();
        if self.surfs.iter().any(|s| s.name == name && s.kind == Kind::Wall) {
            return;
        }
        let surface = self.compositor.create_surface(&self.qh);
        let layer = self.layer_shell.create_layer_surface(&self.qh, surface, Layer::Background, Some("mist-live"), Some(&o));
        layer.set_anchor(Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT);
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        if let Ok(r) = Region::new(&self.compositor) {
            layer.wl_surface().set_input_region(Some(r.wl_region()));
        }
        layer.commit();
        self.surfs.push(Surf { kind: Kind::Wall, output: o, name: name.clone(), layer, w: 0, h: 0, egl_win: None, egl_surf: None, last: Instant::now(), dirty: true });
        // the sky must stay above this monitor's wallpaper: surfaces stack in creation order
        if name == primary_monitor() {
            self.place_sky(true);
        }
    }

    // the weather card's sky surface at sky.rect (re-created when `force` or the rect moved)
    fn place_sky(&mut self, force: bool) {
        let cur = self.surfs.iter().position(|s| s.kind == Kind::Sky);
        let Some((x, y, w, h)) = self.sky.rect else {
            if let Some(i) = cur {
                self.drop_surf(i);
            }
            return;
        };
        if let Some(i) = cur {
            if !force {
                let s = &self.surfs[i];
                s.layer.set_margin(y, 0, 0, x);
                s.layer.set_size(w as u32, h as u32);
                s.layer.commit();
                return;
            }
            self.drop_surf(i);
        }
        let Some(o) = self.outputs.outputs().find(|o| self.outputs.info(o).and_then(|i| i.name.clone()).as_deref() == Some(primary_monitor())) else { return };
        let surface = self.compositor.create_surface(&self.qh);
        let layer = self.layer_shell.create_layer_surface(&self.qh, surface, Layer::Background, Some("mist-sky"), Some(&o));
        layer.set_anchor(Anchor::TOP | Anchor::LEFT);
        layer.set_margin(y, 0, 0, x);
        layer.set_size(w as u32, h as u32);
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        if let Ok(r) = Region::new(&self.compositor) {
            layer.wl_surface().set_input_region(Some(r.wl_region()));
        }
        layer.commit();
        self.surfs.push(Surf { kind: Kind::Sky, output: o, name: primary_monitor().into(), layer, w: 0, h: 0, egl_win: None, egl_surf: None, last: Instant::now(), dirty: true });
    }

    fn drop_surf(&mut self, i: usize) {
        let s = self.surfs.remove(i);
        if let Some(es) = s.egl_surf {
            let _ = self.egl.make_current(self.display, None, None, Some(self.ctx));
            let _ = self.egl.destroy_surface(self.display, es);
        }
    }

    fn preset(&self) -> &Value {
        presets::get(&self.presets, &self.live).or_else(|| self.presets.first()).unwrap_or(&Value::Null)
    }

    // uniforms of LiveWall.qml for the current preset, time, weather and sun
    fn uniforms(&self, w: f32, h: f32) -> LiveUniforms {
        self.uniforms_of(self.preset(), w, h, self.t)
    }
    fn uniforms_of(&self, p: &Value, w: f32, h: f32, t: f64) -> LiveUniforms {
        let wx = &self.weather;
        let lat = wx["lat"].as_f64().unwrap_or(51.48);
        let lon = wx["lon"].as_f64().unwrap_or(0.0);
        let auto = p["auto"].as_bool().unwrap_or(false);
        // Data.now ticks per minute; MIST_WALL_NOW=ms: the sun and moon of that moment (checks)
        let now = std::env::var("MIST_WALL_NOW").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or_else(now_ms);
        let now_min = (now / 60000.0).floor() * 60000.0;
        let code = wx["code"].as_i64().unwrap_or(3);
        let cloud = ((wx["cloud"].as_f64().unwrap_or(if code >= 3 { 90.0 } else { 20.0 })) / 100.0).clamp(0.0, 1.0) as f32;
        let wet = wx["precip"].as_f64().unwrap_or(0.0) > 0.0 || code >= 51;
        // above the clouds the sky is always clear
        let (cloud, wet) = if p["shader"].as_str() == Some("scenic") && !p["weather"].as_bool().unwrap_or(false) { (0.0, false) } else { (cloud, wet) };
        let sun_p = if auto { Some(astro::sun(now_min, lat, lon)) } else { None };
        let mut shader = match p["shader"].as_str() { Some("toon") => "toon", Some("fx") => "fx", Some("scenic") => "scenic", Some("vivid") => "vivid", _ => "live" };
        let mut mode = p["mode"].as_f64().unwrap_or(0.0) as i64;
        if p["weather"].as_bool().unwrap_or(false) {
            // snow, rain on the glass, forest in the mist, a clear night, else the mountains
            (shader, mode) = if (71..=77).contains(&code) || code == 85 || code == 86 { ("scenic", 7) } else if wet { ("scenic", 6) } else if code == 45 || code == 48 { ("scenic", 5) } else if sun_p.map(|s| s.alt < -6.0).unwrap_or(false) && cloud < 0.5 { ("scenic", 0) } else { ("live", 14) };
        }
        // scenes that draw the real sun or moon
        let sky = match shader { "live" => mode == 5 || mode == 14, "scenic" => mode == 13, _ => false };
        let moon_p = if auto && sky { Some(astro::moon(now_min, lat, lon)) } else { None };
        let (cols, stars) = match (auto, sun_p) {
            (true, Some(s)) => {
                let (c, st) = presets::day(s.alt, cloud, wet);
                (c, st * if sky { 0.8 } else { 0.5 })
            }
            _ => {
                let c = p["c"].as_array();
                let mut out = [[0f32; 3]; 4];
                if let Some(arr) = c {
                    for (i, v) in arr.iter().take(4).enumerate() {
                        out[i] = presets::hex(v.as_str().unwrap_or("#000000"));
                    }
                }
                (out, p["stars"].as_f64().unwrap_or(0.0) as f32)
            }
        };
        let place = |az: f64, alt: f64, strength: f32| -> [f32; 4] { [(0.5 + (az - 180.0) / 140.0).clamp(0.08, 0.92) as f32, (0.64 - alt.max(-5.0) / 60.0 * 0.6) as f32, 0.026, strength] };
        let none = [0.5f32, 2.0, 0.02, 0.0];
        let sun_v = if !sky {
            [0.0f32; 4]
        } else if !auto {
            p["sun"].as_array().and_then(|a| {
                if a.len() >= 4 {
                    Some([a[0].as_f64().unwrap_or(0.0) as f32, a[1].as_f64().unwrap_or(0.0) as f32, a[2].as_f64().unwrap_or(0.0) as f32, a[3].as_f64().unwrap_or(0.0) as f32])
                } else {
                    None
                }
            }).unwrap_or(none)
        } else {
            match (sun_p, moon_p) {
                (Some(s), _) if s.alt > -3.0 => place(s.az, s.alt, 1.0 - 0.75 * cloud),
                (_, Some(m)) if m.alt > 0.0 => place(m.az, m.alt, -(0.25 + 0.6 * m.fraction as f32) * (1.0 - 0.8 * cloud)),
                _ => none,
            }
        };
        let wind_k = if auto { (0.8 + wx["wind"].as_f64().unwrap_or(0.0) / 25.0).min(2.2) as f32 } else { 1.0 };
        let c = |i: usize| [cols[i][0], cols[i][1], cols[i][2], 1.0];
        LiveUniforms {
            shader,
            time: [t as f32],
            mode: [mode as f32],
            size: [w, h],
            c0: c(0),
            c1: c(1),
            c2: c(2),
            c3: c(3),
            opt: [stars, p["vig"].as_f64().unwrap_or(0.5) as f32, p["bright"].as_f64().unwrap_or(1.0) as f32, self.energy],
            sun: sun_v,
            wind_k,
        }
    }

    fn make_current(&self, i: usize) -> bool {
        match self.surfs[i].egl_surf {
            Some(es) => self.egl.make_current(self.display, Some(es), Some(es), Some(self.ctx)).is_ok(),
            None => false,
        }
    }

    fn draw(&mut self, i: usize) {
        // one frame at a time: the next waits for the compositor's frame callback (none while the output is off
        // or the surface is not shown), 1 s at most
        let id = self.surfs[i].layer.wl_surface().id();
        if self.waiting.get(&id).map(|t| t.elapsed() < Duration::from_secs(1)).unwrap_or(false) {
            return;
        }
        if !self.make_current(i) {
            return;
        }
        let (w, h, kind) = (self.surfs[i].w, self.surfs[i].h, self.surfs[i].kind);
        let vao = self.vao;
        unsafe {
            self.gl().bind_framebuffer(glow::FRAMEBUFFER, self.target_fb);
            self.gl().viewport(0, 0, w, h);
            self.gl().bind_vertex_array(vao);
            self.gl().disable(glow::BLEND);
        }
        match kind {
            Kind::Wall => {
                let primary = self.surfs[i].name == primary_monitor();
                self.wall_frame(w, h, primary);
            }
            Kind::Sky => self.sky_scene(w, h),
            Kind::Preview => self.preview_scene(w, h),
        }
        let es = self.surfs[i].egl_surf.unwrap();
        let s = self.surfs[i].layer.wl_surface().clone();
        s.frame(&self.qh, s.clone());
        self.waiting.insert(s.id(), Instant::now());
        let _ = self.egl.swap_buffers(self.display, es);
        self.surfs[i].last = Instant::now();
        self.surfs[i].dirty = false;
        // the first wallpaper frame: mist-ui may drop the photo it showed meanwhile
        if kind == Kind::Wall && !UP.swap(true, Ordering::Relaxed) {
            let _ = std::fs::write(format!("{}/wall.up", run_dir()), "");
        }
        fps_note(&self.surfs[i].name, kind);
    }

    fn wall_frame(&mut self, w: i32, h: i32, primary: bool) {
        let k = self.render_scale();
        if !self.live.is_empty() && k < 0.99 {
            self.wall_scene_low(w, h, primary, k);
        } else {
            self.wall_scene(w, h, primary);
        }
    }
    // the live scene's render scale: the preset's `res` (soft scenes at 0.5 / 0.75, sharp ones at 1), at most
    // half size on software GL (llvmpipe, 30 fps at full size: 457 % CPU)
    fn render_scale(&self) -> f32 {
        let r = (self.preset()["res"].as_f64().unwrap_or(1.0) as f32).clamp(0.25, 1.0);
        if SOFT.load(Ordering::Relaxed) { r.min(0.5) } else { r }
    }
    // the scene into a texture at k x the window size, stretched (linear) over the window
    fn wall_scene_low(&mut self, w: i32, h: i32, primary: bool, k: f32) {
        let (lw, lh) = (((w as f32 * k).round() as i32).max(1), ((h as f32 * k).round() as i32).max(1));
        // a stale size (another preset's `res`): free it before making the new one
        if let Some(&(fb, tex, ow, oh)) = self.low.get(&(w, h)) {
            if (ow, oh) != (lw, lh) {
                self.low.remove(&(w, h));
                unsafe {
                    self.gl().delete_framebuffer(fb);
                    self.gl().delete_texture(tex);
                }
            }
        }
        let gl = self.gl.as_ref().unwrap();
        let (fb, _, _, _) = *self.low.entry((w, h)).or_insert_with(|| unsafe {
            let tex = gl.create_texture().unwrap();
            gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, lw, lh, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
            let fb = gl.create_framebuffer().unwrap();
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
            (fb, tex, lw, lh)
        });
        unsafe {
            self.gl().bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
            self.gl().viewport(0, 0, lw, lh);
        }
        self.wall_scene(lw, lh, primary);
        unsafe {
            let gl = self.gl();
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(fb));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, self.target_fb);
            gl.blit_framebuffer(0, 0, lw, lh, 0, 0, w, h, glow::COLOR_BUFFER_BIT, glow::LINEAR);
            gl.bind_framebuffer(glow::FRAMEBUFFER, self.target_fb);
            gl.viewport(0, 0, w, h);
        }
    }

    fn wall_scene(&mut self, w: i32, h: i32, primary: bool) {
        if self.live.is_empty() {
            let key = (w, h);
            match self.photo.tex.get(&key).copied() {
                Some(b) => {
                    let a = self.photo.old.get(&key).copied().unwrap_or(b);
                    let t = self.photo.fade.map(|f| (f.elapsed().as_secs_f32() * 1000.0 / FADE_MS).min(1.0)).unwrap_or(1.0);
                    let e = if t < 0.5 { 2.0 * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(2) / 2.0 }; // InOutQuad
                    let mixk = [e];
                    self.run("photo", &[("mixk", &mixk)], &[("a", a), ("b", b)], false);
                }
                None => unsafe {
                    self.gl().clear_color(0.0, 0.0, 0.0, 1.0);
                    self.gl().clear(glow::COLOR_BUFFER_BIT);
                },
            }
        } else {
            let u = self.uniforms(w as f32, h as f32);
            self.run(u.shader, &u.as_slice(), &[], false);
        }
        // the vignette under the desktop cards (main monitor), premultiplied over the scene
        if primary {
            unsafe {
                self.gl().enable(glow::BLEND);
                self.gl().blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            }
            let sz = [w as f32, h as f32];
            self.run("vignette", &[("size", &sz)], &[], false);
            unsafe { self.gl().disable(glow::BLEND) };
        }
    }

    // Sky.qml: pass A (clouds, half resolution, into a texture) when due, pass B (details, corners) on top
    fn sky_scene(&mut self, w: i32, h: i32) {
        let m = self.sky.model.clone();
        // MIST_SKY_T=s: the sky's clock held there (checks: a lightning strike, the same frame twice)
        let t = std::env::var("MIST_SKY_T").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or_else(sky::sky_time);
        let b = sky::bolt(t, m.storm_k);
        let bolt = [b[0] as f32, b[1] as f32, b[2] as f32, b[3] as f32];
        let sm: [f32; 10] = std::array::from_fn(|i| self.sky.sm[i].get());
        let (cov, rain, snow, fog, haze, slant, frost, mist, heat, gsnow) = (sm[0], sm[1], sm[2], sm[3], sm[4], sm[5], sm[6], sm[7], sm[8], sm[9]);
        let wx = [cov, rain, snow, fog];
        let (tw, th) = ((w + 1) / 2, (h + 1) / 2);
        // clouds every 2nd tick (10 to 15 fps), every tick behind windows (5 fps) and while lightning changes
        self.sky.tick = self.sky.tick.wrapping_add(1);
        let need = self.sky.fbo.map(|f| f.2 != tw || f.3 != th).unwrap_or(true);
        let bolt_changed = b != self.sky.last_bolt;
        self.sky.last_bolt = b;
        if need {
            unsafe {
                let gl = self.gl.as_ref().unwrap();
                if let Some((fb, tex, _, _)) = self.sky.fbo.take() {
                    gl.delete_framebuffer(fb);
                    gl.delete_texture(tex);
                }
                let tex = gl.create_texture().unwrap();
                gl.bind_texture(glow::TEXTURE_2D, Some(tex));
                gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, tw, th, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
                let fb = gl.create_framebuffer().unwrap();
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
                self.sky.fbo = Some((fb, tex, tw, th));
            }
        }
        // (and every tick while the moment travels: clouds lit by a sun half a step behind flicker)
        if need || self.sky.hidden || self.sky.tick % 2 == 0 || bolt_changed || self.sky.glide.is_some() {
            self.sky.ct = t;
            self.sky.c_off = self.sky.off_x;
            self.sky.c_evo = self.sky.evo;
            let d = m.dir(m.sun.az, m.sun.alt);
            let fb = self.sky.fbo.unwrap().0;
            unsafe {
                self.gl().bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                self.gl().viewport(0, 0, tw, th);
            }
            let u = CloudsUniforms {
                time: [self.sky.ct as f32],
                fov: [sky::FOV as f32],
                pitch: [m.pitch as f32],
                size: [w as f32, h as f32],
                sun_dir: [d.x as f32, d.y as f32, d.z as f32, m.sun.alt as f32],
                scene: [0.0, 0.0, self.sky.c_off as f32, self.sky.c_evo as f32],
                wx,
                wx2: [m.storm_k as f32, m.moon_light as f32, m.aurora_k as f32, haze],
                bolt,
                fx: [m.bow_k as f32, sky::HOR as f32, gsnow, 0.0],
            };
            self.run("clouds", &u.as_slice(), &[], true);
            unsafe {
                self.gl().bind_framebuffer(glow::FRAMEBUFFER, self.target_fb);
                self.gl().viewport(0, 0, w, h);
            }
        }
        let (sx, sy) = m.sun_s(w as f64, h as f64);
        let (mx, my) = m.moon_s(w as f64, h as f64);
        let (i, z) = (m.moon.inc, m.moon.limb_zenith);
        let u = SkyUniforms {
            time: [t as f32],
            radius: [self.sky.sky_r],
            size: [w as f32, h as f32],
            sun: [sx as f32, sy as f32, m.sun.alt as f32, m.wet_k as f32],
            moon: [mx as f32, my as f32, m.moon.alt as f32, m.moon.fraction as f32],
            moon_lit: [(-z.sin() * i.sin()) as f32, (-z.cos() * i.sin()) as f32, i.cos() as f32, m.moon.pa as f32],
            wx,
            wx2: [m.storm_k as f32, m.hail_k as f32, if m.rate < 0.5 { 1.0 } else { 0.0 }, m.wind_k as f32],
            fx: [slant, m.gfog_k as f32, m.meteor_k as f32, haze],
            bolt,
            life: [1.0, m.leaf_k as f32, m.bird_k as f32, m.ray_k as f32],
            env: [self.sky.land as f32, (m.hum / 100.0) as f32, frost, heat],
            env2: [gsnow, m.firefly_k as f32, m.mote_k as f32, sky::HOR as f32],
            env3: [m.halo_k as f32, mist, m.curtain_k as f32, m.glass_snow_k as f32],
            env4: [m.blizzard_k as f32, m.glaze_k as f32, m.gale_k as f32, m.diamond_k as f32],
            env5: [self.sky.fxk, (m.sun.az < 180.0) as u8 as f32, m.temp as f32, m.wind as f32],
        };
        let tex = self.sky.fbo.unwrap().1;
        unsafe {
            self.gl().clear_color(0.0, 0.0, 0.0, 0.0);
            self.gl().clear(glow::COLOR_BUFFER_BIT);
        }
        self.run("sky", &u.as_slice(), &[("src", tex)], false);
    }

    // the weather reading / minute changed: new sky model, smoothed inputs glide to it
    fn sky_model(&mut self) {
        // MIST_SKY_NOW=unix ms: the sky of that moment (checks: any hour and season with a weather.json to match)
        let now = std::env::var("MIST_SKY_NOW").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or_else(now_ms);
        let now_min = (now / 60000.0).floor() * 60000.0;
        self.sky.model_at = (now_ms() / 60000.0) as i64;
        // where the shown moment is headed: the hour the card previews, else now
        let target = if self.sky.pv > 0.0 { self.sky.pv } else { now_min };
        if self.sky.shown == 0.0 {
            self.sky.shown = target;
        }
        match self.sky.glide {
            Some((from, to, since)) => {
                let k = (since.elapsed().as_secs_f64() / GLIDE_S).min(1.0);
                let e = -((std::f64::consts::PI * k).cos() - 1.0) / 2.0;
                self.sky.shown = from + (to - from) * e;
                if k >= 1.0 {
                    self.sky.glide = None;
                }
            }
            // a minute's step is drawn at once; anything longer (a preview, back from one) is travelled
            None if (target - self.sky.shown).abs() > 90e3 => self.sky.glide = Some((self.sky.shown, target, Instant::now())),
            None => self.sky.shown = target,
        }
        self.sky.model = if self.sky.pv > 0.0 || self.sky.glide.is_some() {
            sky::Model::at(&self.weather, self.sky.shown, if self.sky.pv > 0.0 { self.sky.pv } else { now_min })
        } else {
            sky::Model::new(&self.weather, now_min)
        };
        let m = &self.sky.model;
        let v = [m.cover_pct / 100.0, m.rain_k, m.snow_k, m.fog_k, m.haze_k, m.slant, m.frost_k, m.mist_k, m.heat_k, m.gsnow_k];
        for (s, x) in self.sky.sm.iter_mut().zip(v) {
            s.set(x as f32);
        }
    }

    fn cur_fps(&self, name: &str) -> f32 {
        // the other monitors at half rate: the eye is on the main one, half the GPU work there
        let soft = SOFT.load(Ordering::Relaxed) || ON_BATTERY.load(Ordering::Relaxed);
        // slow scenes (the calm presets, the calm tempo) move a few pixels a second: 24 fps looks the same as 30
        let calm = self.tempo == "calm" || self.preset()["cat"].as_str() == Some("calm");
        if *self.hidden.get(name).unwrap_or(&false) { if soft { 1.0 } else { 2.0 } } else if name != primary_monitor() { if soft { 5.0 } else if calm { 12.0 } else { 15.0 } } else if soft { 10.0 } else if calm { 24.0 } else { 30.0 }
    }
    fn animate(&self, name: &str) -> bool {
        !self.asleep && !*self.fs.get(name).unwrap_or(&false) && !(self.gallery.0 && self.gallery.1 == name)
    }

    // windows over a rect (global coords): 85 % covered = hidden (Cover.qml)
    fn covered(&self, mon: &str, x: f64, y: f64, w: f64, h: f64) -> bool {
        let Some(m) = self.mons.iter().find(|m| m.name == mon) else { return false };
        let mut n = 0;
        for i in 0..32 {
            let px = x + (i as f64 + 0.5) * w / 32.0;
            for j in 0..18 {
                let py = y + (j as f64 + 0.5) * h / 18.0;
                if m.rects.iter().any(|b| px >= b.0 && px < b.0 + b.2 && py >= b.1 && py < b.1 + b.3) {
                    n += 1;
                }
            }
        }
        n as f64 / 576.0 >= 0.85
    }
    // mist-comp's word on one layer: the wallpaper of an output, or the sky
    fn on_comp_cover(&mut self, out: String, ns: &str, covered: bool, full: bool) {
        match ns {
            "mist-live" => {
                self.hidden.insert(out.clone(), covered);
                self.fs.insert(out, full);
            }
            "mist-sky" => {
                let was = self.sky.hidden;
                self.sky.hidden = covered;
                if was && !covered {
                    if let Some(s) = self.surfs.iter_mut().find(|s| s.kind == Kind::Sky) {
                        s.dirty = true;
                    }
                }
            }
            _ => return,
        }
        SHOWN.store(self.animate(primary_monitor()) && !*self.hidden.get(primary_monitor()).unwrap_or(&false), Ordering::Relaxed);
    }
    fn on_cover(&mut self, mons: Vec<Mon>) {
        self.mons = mons;
        self.hidden.clear();
        self.fs.clear();
        for m in &self.mons {
            let r = m.reserved;
            self.hidden.insert(m.name.clone(), self.covered(&m.name, m.x + r[0], m.y + r[1], m.w - r[0] - r[2], m.h - r[1] - r[3]));
            self.fs.insert(m.name.clone(), m.fs);
        }
        let was_sky_hidden = self.sky.hidden;
        self.sky.hidden = match (self.sky.rect, self.mons.iter().find(|m| m.name == primary_monitor())) {
            (Some((x, y, w, h)), Some(m)) => self.covered(primary_monitor(), m.x + x as f64, m.y + y as f64, w as f64, h as f64),
            _ => false,
        };
        if was_sky_hidden && !self.sky.hidden {
            if let Some(s) = self.surfs.iter_mut().find(|s| s.kind == Kind::Sky) {
                s.dirty = true;
            }
        }
        SHOWN.store(self.animate(primary_monitor()) && !*self.hidden.get(primary_monitor()).unwrap_or(&false), Ordering::Relaxed);
    }

    // shaders compiled without the cache (COLD_AT): the same binary again (same pid, the cache now warm), once
    // 10 s on and while nobody sees the wallpaper (monitors off, locked, every monitor covered or fullscreen,
    // the gallery closed), so the surfaces coming back do not flash; once per process chain (MIST_WALL_REEXEC)
    fn restart_if_cold(&mut self) {
        let cold = COLD_AT.load(Ordering::Relaxed);
        if cold == 0 || (now_ms() as u64) < cold + 10_000 || std::env::var_os("MIST_WALL_REEXEC").is_some() || self.gallery.0 {
            return;
        }
        let unseen = |n: &str| *self.hidden.get(n).unwrap_or(&false) || *self.fs.get(n).unwrap_or(&false);
        let sky_unseen = self.sky.hidden || *self.fs.get(primary_monitor()).unwrap_or(&false) || !self.surfs.iter().any(|s| s.kind == Kind::Sky);
        if !self.asleep && !(sky_unseen && self.surfs.iter().filter(|s| s.kind == Kind::Wall).all(|s| unseen(&s.name))) {
            return;
        }
        use std::os::unix::process::CommandExt;
        eprintln!("mist-wall: restarting with the shader cache warm");
        // its own path (the process keeps its name for pgrep -x), /proc/self/exe if an install replaced the file
        // meanwhile; the lock file and the Wayland connection are close-on-exec
        let exe = std::env::current_exe().ok().filter(|p| p.exists()).unwrap_or_else(|| "/proc/self/exe".into());
        let e = std::process::Command::new(exe).args(std::env::args_os().skip(1)).env("MIST_WALL_REEXEC", "1").exec();
        eprintln!("mist-wall: restart failed: {e}");
        COLD_AT.store(0, Ordering::Relaxed);
    }

    // one tick: advance the clocks, draw what is due; returns how long to sleep. A surface due within SLACK of
    // this tick is drawn now: the monitors and the sky (24 / 12 / 24 fps) then share ticks instead of each
    // waking the process on its own schedule (61 wake-ups/s for 56 frames before)
    fn tick(&mut self) -> Duration {
        let dt = self.t_last.elapsed().as_secs_f64().min(0.25);
        self.t_last = Instant::now();
        let mut next = 1.0f32;
        let trim = TRIM_AT.load(Ordering::Relaxed);
        if trim > 0 && now_ms() as u64 >= trim {
            TRIM_AT.store(0, Ordering::Relaxed);
            unsafe { libc::malloc_trim(0) };
        }
        // the gallery may be what this process was started for: its preview.json was written before, and can
        // only be acted on now (the first tick: the monitors are known, GL is up)
        if std::mem::take(&mut self.preview_due) {
            self.load_preview();
        }
        self.restart_if_cold();
        if ONDEMAND.load(Ordering::Relaxed) {
            if !self.live.is_empty() || self.sky.rect.is_some() || self.gallery.0 || self.photo.fade.is_some() {
                self.idle_since = None;
            } else if self.idle_since.get_or_insert_with(Instant::now).elapsed() >= IDLE_EXIT {
                eprintln!("mist-wall: a photo, no sky, no gallery: nothing to draw here, leaving it to mist-ui");
                std::process::exit(5);
            }
        }
        // photos decoded meanwhile
        while let Ok((path, w, h, px)) = self.photo_rx.try_recv() {
            self.photo.asked.retain(|a| !(a.0 == path && a.1 == w && a.2 == h));
            if path != self.photo.path || self.gl.is_none() {
                continue;
            }
            unsafe {
                let gl = self.gl.as_ref().unwrap();
                let tex = gl.create_texture().unwrap();
                gl.bind_texture(glow::TEXTURE_2D, Some(tex));
                gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&px)));
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
                if let Some(prev) = self.photo.tex.insert((w, h), tex) {
                    if let Some(o2) = self.photo.old.insert((w, h), prev) {
                        gl.delete_texture(o2);
                    }
                }
                // fade from the photo shown before (none at start)
                if self.photo.old.contains_key(&(w, h)) {
                    self.photo.fade = Some(Instant::now());
                }
            }
            for s in &mut self.surfs {
                if s.kind == Kind::Wall && (s.w, s.h) == (w, h) {
                    s.dirty = true;
                }
            }
        }
        if self.live.is_empty() {
            // the photo: draw on change and while fading, then free the previous textures
            let fading = self.photo.fade.map(|f| f.elapsed().as_secs_f32() * 1000.0 < FADE_MS + 40.0).unwrap_or(false);
            if self.photo.fade.is_some() && !fading {
                self.photo.fade = None;
                let old: Vec<glow::Texture> = self.photo.old.drain().map(|(_, t)| t).collect();
                for s in &mut self.surfs {
                    if s.kind == Kind::Wall {
                        s.dirty = true;
                    }
                }
                if self.gl.is_some() {
                    for t in old {
                        unsafe { self.gl().delete_texture(t) };
                    }
                }
            }
            for i in 0..self.surfs.len() {
                if self.surfs[i].kind == Kind::Wall && (self.surfs[i].dirty || fading) && self.surfs[i].egl_surf.is_some() {
                    self.draw(i);
                }
            }
            if fading {
                next = next.min(1.0 / 60.0);
            }
        } else {
            self.energy += (self.energy_to - self.energy) * (dt as f32 * 4.0).min(1.0);
            let p = self.preset();
            let u = self.uniforms(1.0, 1.0);
            let speed = p["speed"].as_f64().unwrap_or(1.0) as f32 * presets::tempo(&self.tempo) * u.wind_k * (1.0 + 0.4 * self.energy);
            if self.animate(primary_monitor()) {
                self.t = wrap_t(self.t + speed as f64 * dt);
            }
            for i in 0..self.surfs.len() {
                if self.surfs[i].kind != Kind::Wall || self.surfs[i].egl_surf.is_none() {
                    continue;
                }
                let name = self.surfs[i].name.clone();
                if !self.animate(&name) && !self.surfs[i].dirty {
                    continue;
                }
                let due = 1.0 / self.cur_fps(&name);
                let left = due - self.surfs[i].last.elapsed().as_secs_f32();
                if left <= SLACK || self.surfs[i].dirty {
                    self.draw(i);
                    next = next.min(due);
                } else {
                    next = next.min(left);
                }
            }
        }
        // the gallery's preview: a live scene at 30 fps, a photo when it arrives, both while fading
        while let Ok((path, w, h, px)) = self.prev_rx.try_recv() {
            if self.gl.is_none() || self.prev.asked != path {
                continue;
            }
            unsafe {
                let gl = self.gl.as_ref().unwrap();
                let tex = gl.create_texture().unwrap();
                gl.bind_texture(glow::TEXTURE_2D, Some(tex));
                gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&px)));
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
                if let Some((_, old)) = self.prev.photo.replace((path, tex)) {
                    gl.delete_texture(old);
                }
            }
            // fade in from what was shown (black meanwhile would flash)
            self.prev.fade = Some(Instant::now());
            for s in &mut self.surfs {
                if s.kind == Kind::Preview {
                    s.dirty = true;
                }
            }
        }
        if let Some(i) = self.surfs.iter().position(|s| s.kind == Kind::Preview && s.egl_surf.is_some()) {
            let live = self.prev.key.strip_prefix("live:").and_then(|id| presets::get(&self.presets, id));
            if let Some(p) = live {
                let u = self.uniforms_of(p, 1.0, 1.0, 0.0);
                self.prev.t = wrap_t(self.prev.t + (p["speed"].as_f64().unwrap_or(1.0) as f32 * presets::tempo(&self.tempo) * u.wind_k) as f64 * dt);
            }
            let fading = self.prev_fading();
            if !fading && self.prev.fade.is_some() {
                self.prev.fade = None;
            }
            // the gallery is open: see the next pick within a frame (preview.json comes between ticks)
            next = next.min(1.0 / 30.0);
            if live.is_some() || fading || self.surfs[i].dirty || self.prev.key != self.prev.shown {
                let due = if fading { 1.0 / 60.0 } else { 1.0 / 30.0 };
                let left = due - self.surfs[i].last.elapsed().as_secs_f32();
                if left <= 0.002 || self.surfs[i].dirty {
                    self.draw(i);
                    next = next.min(due);
                } else {
                    next = next.min(left);
                }
            }
        }
        // the weather sky: at the live wallpaper's rate (20 fps alone), the clouds pass every 2nd frame, paused under windows (0 fps) or fullscreen window
        if let Some(i) = self.surfs.iter().position(|s| s.kind == Kind::Sky && s.egl_surf.is_some()) {
            if (now_ms() / 60000.0) as i64 != self.sky.model_at || self.sky.glide.is_some() {
                self.sky_model();
            }
            let fs = *self.fs.get(primary_monitor()).unwrap_or(&false) || self.asleep;
            let sdt = self.sky.last.elapsed().as_secs_f64().min(0.25);
            if (!fs && !self.sky.hidden) || self.surfs[i].dirty {
                // on the live wallpaper's ticks when one is drawn (one wake-up for both), 20 fps alone
                let wall_on = !self.live.is_empty() && self.animate(primary_monitor()) && !*self.hidden.get(primary_monitor()).unwrap_or(&false);
                // falling rain and snow at 30 fps: at 20 the streaks stepped
                let falling = self.sky.fxk > 0.0 && (self.sky.sm[1].get() > 0.01 || self.sky.sm[2].get() > 0.01);
                // while the shown moment travels (the card previews an hour, or comes back from one) the sun, the
                // light and the colours all move: 60 fps for those seconds (0.1 ms a frame), 20 looked like steps
                let due = if self.sky.glide.is_some() && !SOFT.load(Ordering::Relaxed) { 1.0 / 60.0 } else if wall_on { 1.0 / self.cur_fps(primary_monitor()) } else if SOFT.load(Ordering::Relaxed) { 1.0 / 10.0 } else if falling { 1.0 / 30.0 } else { 1.0 / 20.0 };
                let left = due - self.surfs[i].last.elapsed().as_secs_f32();
                if left <= SLACK || self.surfs[i].dirty {
                    self.sky.last = Instant::now();
                    if !fs {
                        self.sky.off_x = (self.sky.off_x + self.sky.model.cloud_speed * sdt) % 1e6;
                        self.sky.evo += (0.03 + self.sky.model.wind * 0.001) * sdt;
                    }
                    self.draw(i);
                    next = next.min(due);
                } else {
                    next = next.min(left);
                }
            } else {
                self.sky.last = Instant::now();
            }
        }
        Duration::from_secs_f32(next.max(0.004))
    }

    // wallpaper.json changed
    fn load_cfg(&mut self) {
        let c = read_json(&format!("{}/.config/mist/wallpaper.json", home()));
        // no wallpaper.json yet (a new install): a live scene, nothing to look for on disk
        let live = if c.is_null() { "dunes".to_string() } else { c["live"].as_str().unwrap_or("").to_string() };
        let def = format!("{}/glow-ember.png", paths::wallpaper_dir());
        self.image = c["image"].as_str().filter(|s| !s.is_empty()).unwrap_or(&def).to_string();
        self.tempo = c["tempo"].as_str().unwrap_or("normal").to_string();
        let music = c["music"].as_bool().unwrap_or(false) && !live.is_empty();
        MUSIC_ON.store(music, Ordering::Relaxed);
        if live != self.live {
            for s in &mut self.surfs {
                s.dirty = true;
            }
        }
        self.live = live;
        self.presets = presets::load();
        self.want_photo();
    }

    // preview.json changed: the gallery opened / closed / shows another wallpaper
    fn load_preview(&mut self) {
        let v = read_json(&format!("{}/preview.json", run_dir()));
        let (screen, key) = (v["screen"].as_str().unwrap_or("").to_string(), v["key"].as_str().unwrap_or("").to_string());
        let opened = !screen.is_empty() && self.prev.screen.is_empty();
        if screen != self.prev.screen {
            self.drop_preview();
            self.prev.screen = screen.clone();
        }
        self.gallery = (!screen.is_empty(), screen.clone());
        self.prev.key = key;
        if screen.is_empty() {
            return;
        }
        if opened {
            self.presets = presets::load();
            self.thumbs();
        }
        if !self.surfs.iter().any(|s| s.kind == Kind::Preview) {
            let Some(o) = self.outputs.outputs().find(|o| self.outputs.info(o).and_then(|i| i.name.clone()).as_deref() == Some(screen.as_str())) else { return };
            let surface = self.compositor.create_surface(&self.qh);
            let layer = self.layer_shell.create_layer_surface(&self.qh, surface, Layer::Top, Some("mist-wallpreview"), Some(&o));
            layer.set_anchor(Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT);
            layer.set_exclusive_zone(-1);
            layer.set_keyboard_interactivity(KeyboardInteractivity::None);
            if let Ok(r) = Region::new(&self.compositor) {
                layer.wl_surface().set_input_region(Some(r.wl_region()));
            }
            layer.commit();
            self.surfs.push(Surf { kind: Kind::Preview, output: o, name: screen, layer, w: 0, h: 0, egl_win: None, egl_surf: None, last: Instant::now(), dirty: true });
        }
        for s in &mut self.surfs {
            if s.kind == Kind::Preview {
                s.dirty = true;
            }
        }
    }
    fn drop_preview(&mut self) {
        if let Some(i) = self.surfs.iter().position(|s| s.kind == Kind::Preview) {
            self.drop_surf(i);
        }
        if self.gl.is_some() {
            let _ = self.egl.make_current(self.display, None, None, Some(self.ctx));
            let fbs: Vec<(glow::Framebuffer, glow::Texture)> = self.prev.fbo.iter_mut().filter_map(|f| f.take()).collect();
            unsafe {
                for (fb, tex) in fbs {
                    self.gl().delete_framebuffer(fb);
                    self.gl().delete_texture(tex);
                }
                if let Some((_, t)) = self.prev.photo.take() {
                    self.gl().delete_texture(t);
                }
            }
        }
        self.prev.shown.clear();
        self.prev.asked.clear();
        self.prev.fade = None;
        self.prev.size = (0, 0);
        // the decoded 4K photos (33 MB each, in the decode threads' arenas) back to the OS
        unsafe { libc::malloc_trim(0) };
    }
    fn prev_fading(&self) -> bool {
        self.prev.fade.map(|f| f.elapsed().as_secs_f32() * 1000.0 < PREV_FADE_MS + 40.0).unwrap_or(false)
    }
    fn preview_scene(&mut self, w: i32, h: i32) {
        let gl = self.gl.as_ref().unwrap();
        unsafe {
            if self.prev.size != (w, h) {
                for f in self.prev.fbo.iter_mut() {
                    if let Some((fb, tex)) = f.take() {
                        gl.delete_framebuffer(fb);
                        gl.delete_texture(tex);
                    }
                    let tex = gl.create_texture().unwrap();
                    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
                    gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
                    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
                    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
                    let fb = gl.create_framebuffer().unwrap();
                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                    gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
                    gl.clear_color(0.0, 0.0, 0.0, 1.0);
                    gl.clear(glow::COLOR_BUFFER_BIT);
                    *f = Some((fb, tex));
                }
                self.prev.size = (w, h);
                self.prev.shown.clear();
            }
        }
        // another wallpaper: freeze the one shown, fade to the new one
        if self.prev.key != self.prev.shown {
            if !self.prev.shown.is_empty() {
                self.prev.cur = 1 - self.prev.cur;
                self.prev.fade = Some(Instant::now());
            }
            self.prev.shown = self.prev.key.clone();
        }
        let key = self.prev.shown.clone();
        let (cur_fb, cur_tex) = self.prev.fbo[self.prev.cur].unwrap();
        let old_tex = self.prev.fbo[1 - self.prev.cur].unwrap().1;
        unsafe {
            self.gl().bind_framebuffer(glow::FRAMEBUFFER, Some(cur_fb));
            self.gl().viewport(0, 0, w, h);
        }
        if let Some(id) = key.strip_prefix("live:") {
            let p = presets::get(&self.presets, id).or_else(|| self.presets.first()).unwrap_or(&Value::Null);
            let u = self.uniforms_of(p, w as f32, h as f32, self.prev.t);
            self.run(u.shader, &u.as_slice(), &[], true);
        } else if let Some(path) = key.strip_prefix("photo:") {
            match self.prev.photo.as_ref().filter(|p| p.0 == path).map(|p| p.1) {
                Some(t) => {
                    let mixk = [1.0f32];
                    self.run("photo", &[("mixk", &mixk)], &[("a", t), ("b", t)], true);
                }
                None => {
                    if self.prev.asked != path {
                        self.prev.asked = path.to_string();
                        let (tx, path) = (self.prev_tx.clone(), path.to_string());
                        let _ = std::thread::Builder::new().name("prevphoto".into()).spawn(move || {
                            let px = decode_photo(&path, w, h);
                            let _ = tx.send((path, w, h, px));
                        });
                    }
                    unsafe {
                        self.gl().clear_color(0.0, 0.0, 0.0, 1.0);
                        self.gl().clear(glow::COLOR_BUFFER_BIT);
                    }
                }
            }
        }
        let k = self.prev.fade.map(|f| (f.elapsed().as_secs_f32() * 1000.0 / PREV_FADE_MS).min(1.0)).unwrap_or(1.0);
        let e = if k < 0.5 { 2.0 * k * k } else { 1.0 - (-2.0 * k + 2.0).powi(2) / 2.0 }; // InOutQuad
        unsafe {
            self.gl().bind_framebuffer(glow::FRAMEBUFFER, self.target_fb);
            self.gl().viewport(0, 0, w, h);
        }
        let mixk = [e];
        self.run("photo", &[("mixk", &mixk)], &[("a", old_tex), ("b", cur_tex)], false);
        unsafe {
            self.gl().enable(glow::BLEND);
            self.gl().blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        }
        self.run("scrim", &[], &[], false);
        unsafe { self.gl().disable(glow::BLEND) };
    }

    // the gallery's still thumbnails (presets::thumb_path): live scenes rendered here, photos decoded in a
    // thread; only the missing / outdated ones (scenes that follow the sun: older than 10 min)
    fn thumbs(&mut self) {
        let dir = presets::thumb_dir();
        let _ = std::fs::create_dir_all(&dir);
        let mtime = |p: &str| std::fs::metadata(p).and_then(|m| m.modified()).ok();
        let src_m = mtime(&presets::path());
        let (tw, th) = (presets::THUMB_W, presets::THUMB_H);
        // scenes are drawn this many times larger and averaged down: stars and edges stay smooth
        const SS: i32 = 4;
        let fresh = |thumb: &str, src: Option<std::time::SystemTime>, max_age: Option<u64>| -> bool {
            let Some(t) = mtime(thumb) else { return false };
            if src.map(|s| s > t).unwrap_or(false) {
                return false;
            }
            max_age.map(|a| t.elapsed().map(|e| e.as_secs() < a).unwrap_or(false)).unwrap_or(true)
        };
        // one worker, one job at a time (a thread per thumbnail left ~130 MB in glibc arenas): rendered
        // scenes to encode, photos to decode (4K RGBA = 33 MB each) + encode
        enum Job {
            Save(String, Vec<u8>),
            Photo(String, String),
        }
        let mut jobs: Vec<Job> = Vec::new();
        let mut save = |path: String, px: Vec<u8>| jobs.push(Job::Save(path, px));
        let live: Vec<Value> = self.presets.iter().filter(|p| p.get("mode").is_some()).filter(|p| {
            let path = presets::thumb_path(&format!("live:{}", p["id"].as_str().unwrap_or("")));
            !fresh(&path, src_m, if p["auto"].as_bool().unwrap_or(false) || p["weather"].as_bool().unwrap_or(false) { Some(600) } else { None })
        }).cloned().collect();
        if !live.is_empty() && self.gl.is_some() && self.egl.make_current(self.display, None, None, Some(self.ctx)).is_ok() {
            unsafe {
                let gl = self.gl.as_ref().unwrap();
                let fb = gl.create_framebuffer().unwrap();
                let rb = gl.create_renderbuffer().unwrap();
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(rb));
                gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, tw * SS, th * SS);
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::RENDERBUFFER, Some(rb));
                let vao = self.vao;
                for p in &live {
                    let gl = self.gl.as_ref().unwrap();
                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                    gl.viewport(0, 0, tw * SS, th * SS);
                    gl.bind_vertex_array(vao);
                    gl.disable(glow::BLEND);
                    // a moment into the scene (t = 0 is often still empty)
                    let u = self.uniforms_of(p, (tw * SS) as f32, (th * SS) as f32, 40.0);
                    self.run(u.shader, &u.as_slice(), &[], false);
                    let mut px = vec![0u8; (tw * th * SS * SS * 4) as usize];
                    self.gl().read_pixels(0, 0, tw * SS, th * SS, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut px)));
                    // GL rows go bottom-up; opaque
                    let mut out = Vec::with_capacity((tw * th * 4) as usize);
                    for y in (0..th).rev() {
                        for x in 0..tw {
                            let mut sum = [0u32; 3];
                            for j in 0..SS {
                                for i in 0..SS {
                                    let o = (((y * SS + j) * tw * SS + x * SS + i) * 4) as usize;
                                    for (s, v) in sum.iter_mut().zip(&px[o..o + 3]) {
                                        *s += *v as u32;
                                    }
                                }
                            }
                            let n = (SS * SS) as u32;
                            out.extend_from_slice(&[(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, 255]);
                        }
                    }
                    save(presets::thumb_path(&format!("live:{}", p["id"].as_str().unwrap_or(""))), out);
                }
                let gl = self.gl.as_ref().unwrap();
                gl.bind_framebuffer(glow::FRAMEBUFFER, None);
                gl.delete_framebuffer(fb);
                gl.delete_renderbuffer(rb);
            }
        }
        for f in presets::photos() {
            let path = presets::thumb_path(&format!("photo:{f}"));
            if fresh(&path, mtime(&f), None) {
                continue;
            }
            jobs.push(Job::Photo(f, path));
        }
        if jobs.is_empty() {
            return;
        }
        let _ = std::thread::Builder::new().name("thumbs".into()).spawn(move || {
            for j in jobs {
                let (path, px) = match j {
                    Job::Save(path, px) => (path, px),
                    Job::Photo(src, path) => (path, decode_photo(&src, tw, th)),
                };
                let tmp = format!("{path}.tmp");
                if image::save_buffer_with_format(&tmp, &px, tw as u32, th as u32, image::ExtendedColorType::Rgba8, image::ImageFormat::Png).is_ok() {
                    let _ = std::fs::rename(&tmp, &path);
                }
            }
            unsafe { libc::malloc_trim(0) };
        });
    }

    // decode the photo for every monitor size that lacks it (threads)
    fn want_photo(&mut self) {
        if !self.live.is_empty() {
            return; // decoded when needed
        }
        if self.photo.path != self.image {
            self.photo.path = self.image.clone();
            // keep the shown textures as the fade's start
            let cur: Vec<((i32, i32), glow::Texture)> = self.photo.tex.drain().collect();
            for (k, t) in cur {
                if let Some(o) = self.photo.old.insert(k, t) {
                    if self.gl.is_some() {
                        unsafe { self.gl().delete_texture(o) };
                    }
                }
            }
        }
        let sizes: Vec<(i32, i32)> = self.surfs.iter().filter(|s| s.kind == Kind::Wall && s.w > 1).map(|s| (s.w, s.h)).collect();
        for (w, h) in sizes {
            if self.photo.tex.contains_key(&(w, h)) || self.photo.asked.iter().any(|a| a.0 == self.photo.path && a.1 == w && a.2 == h) {
                continue;
            }
            self.photo.asked.push((self.photo.path.clone(), w, h));
            let (tx, path) = (self.photo_tx.clone(), self.photo.path.clone());
            let _ = std::thread::Builder::new().name("photo".into()).spawn(move || {
                let px = decode_photo(&path, w, h);
                let _ = tx.send((path, w, h, px));
            });
        }
    }
}

fn coverage(refresh_monitors: bool) -> Vec<Mon> {
    static MONITORS: std::sync::Mutex<Option<Value>> = std::sync::Mutex::new(None);
    let req = |cmd: &str| -> Value {
        use std::io::{Read, Write};
        let p = format!("{}/hypr/{}/.socket.sock", std::env::var("XDG_RUNTIME_DIR").unwrap_or_default(), std::env::var("HYPRLAND_INSTANCE_SIGNATURE").unwrap_or_default());
        let Ok(mut s) = std::os::unix::net::UnixStream::connect(p) else { return Value::Null };
        let _ = s.write_all(cmd.as_bytes());
        let mut o = String::new();
        let _ = s.read_to_string(&mut o);
        serde_json::from_str(&o).unwrap_or(Value::Null)
    };
    let mons = {
        let mut lock = MONITORS.lock().unwrap();
        if refresh_monitors || lock.is_none() {
            let m = req("j/monitors");
            if !m.is_null() {
                *lock = Some(m.clone());
                m
            } else {
                lock.clone().unwrap_or(Value::Null)
            }
        } else {
            lock.clone().unwrap_or(Value::Null)
        }
    };
    let clients = req("j/clients");
    let mut out = Vec::new();
    for m in mons.as_array().cloned().unwrap_or_default() {
        let ws = m["activeWorkspace"]["name"].as_str().unwrap_or("").to_string();
        let sp = m["specialWorkspace"]["name"].as_str().filter(|s| !s.is_empty()).unwrap_or("-").to_string();
        let r = m["reserved"].as_array().map(|a| a.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect::<Vec<_>>()).unwrap_or(vec![0.0; 4]);
        let mut mon = Mon {
            name: m["name"].as_str().unwrap_or("").to_string(),
            x: m["x"].as_f64().unwrap_or(0.0),
            y: m["y"].as_f64().unwrap_or(0.0),
            w: m["width"].as_f64().unwrap_or(1.0),
            h: m["height"].as_f64().unwrap_or(1.0),
            reserved: [r.first().copied().unwrap_or(0.0), r.get(1).copied().unwrap_or(0.0), r.get(2).copied().unwrap_or(0.0), r.get(3).copied().unwrap_or(0.0)],
            ..Default::default()
        };
        for c in clients.as_array().cloned().unwrap_or_default() {
            let wn = c["workspace"]["name"].as_str().unwrap_or("");
            if c["hidden"].as_bool().unwrap_or(false) || c["mapped"].as_bool() == Some(false) || (wn != ws && wn != sp) {
                continue;
            }
            // a fullscreen window on the workspace or on a special workspace shown over it
            if c["fullscreen"].as_i64().unwrap_or(0) > 0 {
                mon.fs = true;
            }
            let at = c["at"].as_array().map(|a| (a[0].as_f64().unwrap_or(0.0), a[1].as_f64().unwrap_or(0.0))).unwrap_or((0.0, 0.0));
            let sz = c["size"].as_array().map(|a| (a[0].as_f64().unwrap_or(0.0), a[1].as_f64().unwrap_or(0.0))).unwrap_or((0.0, 0.0));
            mon.rects.push((at.0, at.1, sz.0, sz.1));
        }
        out.push(mon);
    }
    out
}

enum Ev {
    Config,
    Weather,
    Preview,
    Sky,
    Cover(Vec<Mon>),
    // mistcover>>OUTPUT,NAMESPACE,COVERED,FULLSCREEN
    CompCover(String, String, bool, bool),
    Screen,
    Level(f32),
}

// the corner radius the card asks for (25 before the card could change it)
fn read_sky_r() -> f32 {
    read_json(&format!("{}/sky.json", run_dir()))["r"].as_f64().unwrap_or(25.0).clamp(0.0, 60.0) as f32
}

// what the card asks of the sky besides its place: the moment it previews (unix ms, 0 = now), the landscape
fn read_sky_extra() -> (f64, i32, f32) {
    let v = read_json(&format!("{}/sky.json", run_dir()));
    let land = std::env::var("MIST_SKY_LAND").ok().and_then(|l| l.parse().ok()).unwrap_or(v["land"].as_i64().unwrap_or(0) as i32);
    let fx = std::env::var("MIST_SKY_FX").ok().and_then(|l| l.parse().ok()).unwrap_or(v["fx"].as_f64().unwrap_or(0.55) as f32);
    (v["t"].as_f64().unwrap_or(0.0) * 1000.0, land, fx)
}

fn read_sky() -> Option<(i32, i32, i32, i32)> {
    let v = read_json(&format!("{}/sky.json", run_dir()));
    if !v["show"].as_bool().unwrap_or(false) {
        return None;
    }
    Some((v["x"].as_i64()? as i32, v["y"].as_i64()? as i32, v["w"].as_i64()? as i32, v["h"].as_i64()? as i32))
}

#[path = "../../mist-ui/src/crash.rs"]
mod crash;

// scene time goes to the shaders as f32: unbounded it lost precision with uptime (a step of 1/64 s after
// 3 days, 1/16 s after 10, coarser than a 60 Hz frame: motion stuttered). Kept under 20000 s (steps under
// 2 ms); the wrap is one cut every few hours of visible animation, like the start at now % 10000.
fn wrap_t(t: f64) -> f64 {
    if t > 20000.0 { t - 10000.0 } else { t }
}

#[cfg(test)]
mod wrap_tests {
    #[test]
    fn time_stays_precise() {
        let mut t = 0.0;
        for _ in 0..(30 * 86400 * 60 / 1000) {
            t = super::wrap_t(t + 1000.0 / 60.0);
        }
        assert!(t <= 20000.0 && (t as f32 + 1.0 / 60.0) as f64 - t as f32 as f64 > 0.016);
    }
}

const EGL_LIST: &str = "__EGL_EXTERNAL_PLATFORM_CONFIG_FILENAMES";
/// NVIDIA ships two Wayland platforms for its EGL and the 580 driver takes the old one (egl-wayland): a thread per
/// surface, two wake-ups per frame more (126/s for two monitors, 26/s with egl-wayland2). Where the new one is
/// installed and nobody chose a platform, this process asks for it. Before any thread and before EGL is loaded.
fn prefer_egl_wayland2() -> bool {
    if ["MIST_WALL_EGL1", EGL_LIST, "__EGL_EXTERNAL_PLATFORM_CONFIG_DIRS"].iter().any(|k| std::env::var_os(k).is_some()) {
        // our own choice, kept over the restart with the warm shader cache
        return std::env::var_os("MIST_WALL_EGL2").is_some();
    }
    let dirs = ["/etc/egl/egl_external_platform.d", "/usr/share/egl/egl_external_platform.d"];
    let Some(f) = dirs.iter().map(|d| format!("{d}/09_nvidia_wayland2.json")).find(|f| std::path::Path::new(f).exists()) else { return false };
    unsafe {
        std::env::set_var(EGL_LIST, f);
        std::env::set_var("MIST_WALL_EGL2", "1");
    }
    true
}
/// EGL does not start with the platform chosen above: once more with the driver's own choice.
fn egl_default(what: &str) {
    use std::os::unix::process::CommandExt;
    eprintln!("mist-wall: no GPU ({what}) with egl-wayland2, trying the driver's default");
    let exe = std::env::current_exe().ok().filter(|p| p.exists()).unwrap_or_else(|| "/proc/self/exe".into());
    let e = std::process::Command::new(exe).args(std::env::args_os().skip(1)).env_remove(EGL_LIST).env_remove("MIST_WALL_EGL2").env("MIST_WALL_EGL1", "1").exec();
    eprintln!("mist-wall: restart failed: {e}");
}

fn main() {
    crash::install("mist-wall");
    // decoded photos (4K RGBA = 33 MB) always mmapped and returned on free: glibc's dynamic threshold would
    // rise to them and keep them on the heap (+46 MB per photo previewed in the gallery)
    unsafe { libc::mallopt(libc::M_MMAP_THRESHOLD, 1 << 20) };
    // llvmpipe (SOFT) with a thread per core spends more on handing work out than on drawing: 4 threads draw the
    // live scene for 10.6 ms CPU a frame, 16 for 18.4 (only Mesa reads it; set before any thread starts)
    if std::env::var_os("LP_NUM_THREADS").is_none() {
        unsafe { std::env::set_var("LP_NUM_THREADS", "4") };
    }
    let forced_egl = prefer_egl_wayland2();
    let Ok(conn) = Connection::connect_to_env() else {
        eprintln!("mist-wall: no Wayland compositor, exiting");
        std::process::exit(0);
    };
    let (globals, queue) = registry_queue_init::<App>(&conn).expect("registry");
    let qh = queue.handle();
    // EGL + desktop GL 3.3 core (the GLSL 150 shaders of the .qsb files)
    let egl = Egl::new(khronos_egl::Static);
    // no usable EGL here (headless/nested test compositor, Mesa picked on NVIDIA): exit 4 = mist-ui shows the
    // photo at once instead of restarting us 5 times (each a panic + backtrace in ui.log)
    let no_gl = |what: &str| -> ! {
        if forced_egl {
            egl_default(what);
        }
        eprintln!("mist-wall: no EGL ({what}), the photo stays");
        std::process::exit(4)
    };
    let display = unsafe { egl.get_display(conn.backend().display_ptr() as *mut std::ffi::c_void) }.unwrap_or_else(|| no_gl("display"));
    egl.initialize(display).unwrap_or_else(|_| no_gl("init"));
    egl.bind_api(khronos_egl::OPENGL_API).unwrap_or_else(|_| no_gl("gl api"));
    let attrs = [khronos_egl::RED_SIZE, 8, khronos_egl::GREEN_SIZE, 8, khronos_egl::BLUE_SIZE, 8, khronos_egl::ALPHA_SIZE, 8, khronos_egl::SURFACE_TYPE, khronos_egl::WINDOW_BIT, khronos_egl::RENDERABLE_TYPE, khronos_egl::OPENGL_BIT, khronos_egl::NONE];
    let config = egl.choose_first_config(display, &attrs).ok().flatten().unwrap_or_else(|| no_gl("config"));
    let cattrs = [khronos_egl::CONTEXT_MAJOR_VERSION, 3, khronos_egl::CONTEXT_MINOR_VERSION, 3, khronos_egl::CONTEXT_OPENGL_PROFILE_MASK, khronos_egl::CONTEXT_OPENGL_CORE_PROFILE_BIT, khronos_egl::NONE];
    // low priority: a wallpaper frame (up to 10 ms at the clocks the GPU idles at) must not hold up the
    // compositor's or a window's; the default where the driver has no priorities or refuses
    let low = egl.query_string(Some(display), khronos_egl::EXTENSIONS).is_ok_and(|e| e.to_string_lossy().contains("EGL_IMG_context_priority"));
    const PRIORITY_LEVEL: i32 = 0x3100; // EGL_CONTEXT_PRIORITY_LEVEL_IMG
    const PRIORITY_LOW: i32 = 0x3103; // EGL_CONTEXT_PRIORITY_LOW_IMG
    let mut lattrs = cattrs[..cattrs.len() - 1].to_vec();
    lattrs.extend([PRIORITY_LEVEL, PRIORITY_LOW, khronos_egl::NONE]);
    let ctx = low.then(|| egl.create_context(display, config, None, &lattrs).ok()).flatten();
    let ctx = ctx.unwrap_or_else(|| egl.create_context(display, config, None, &cattrs).unwrap_or_else(|_| no_gl("context")));
    if std::env::var_os("MIST_WALL_BENCH").is_some() {
        eprintln!("mist-wall: context priority {:#x} (0x3103 low, 0x3102 default)", egl.query_context(display, ctx, PRIORITY_LEVEL).unwrap_or(0));
    }
    let (photo_tx, photo_rx) = std::sync::mpsc::channel();
    let (prev_tx, prev_rx) = std::sync::mpsc::channel();
    let sm = |d: f32, s: bool| Smooth::new(0.0, d, s);
    let mut app = App {
        registry: RegistryState::new(&globals),
        outputs: OutputState::new(&globals, &qh),
        compositor: CompositorState::bind(&globals, &qh).expect("compositor"),
        layer_shell: LayerShell::bind(&globals, &qh).expect("layer shell"),
        qh: qh.clone(),
        surfs: Vec::new(),
        egl,
        display,
        config,
        ctx,
        gl: None,
        vao: None,
        progs: HashMap::new(),
        presets: Vec::new(),
        live: String::new(),
        image: String::new(),
        tempo: "normal".into(),
        weather: read_json(&format!("{}/.cache/mist/weather.json", home())),
        // a wall-clock start keeps all monitors in step
        t: (now_ms() / 1000.0) % 10000.0,
        t_last: Instant::now(),
        energy: 0.0,
        energy_to: 0.0,
        gallery: (false, String::new()),
        asleep: paths::screen_asleep(),
        waiting: HashMap::new(),
        prev: Prev { screen: String::new(), key: String::new(), shown: String::new(), fbo: [None, None], size: (0, 0), cur: 0, fade: None, photo: None, asked: String::new(), t: 0.0 },
        prev_tx,
        prev_rx,
        hidden: HashMap::new(),
        fs: HashMap::new(),
        mons: Vec::new(),
        photo: Photo { path: String::new(), tex: HashMap::new(), old: HashMap::new(), fade: None, asked: Vec::new() },
        photo_tx,
        photo_rx,
        sky: SkyState {
            rect: read_sky(),
            model: sky::Model::default(),
            model_at: 0,
            off_x: 0.0,
            evo: 0.0,
            ct: 0.0,
            c_off: 0.0,
            c_evo: 0.0,
            tick: 0,
            last: Instant::now(),
            last_bolt: [0.0; 4],
            sm: [sm(4000.0, true), sm(3000.0, false), sm(3000.0, false), sm(4000.0, false), sm(4000.0, false), sm(3000.0, false), sm(5000.0, true), sm(4000.0, true), sm(3000.0, false), sm(4000.0, false)],
            fbo: None,
            hidden: false,
            land: read_sky_extra().1,
            fxk: read_sky_extra().2,
            sky_r: read_sky_r(),
            pv: 0.0,
            glide: None,
            shown: 0.0,
        },
        target_fb: None,
        low: HashMap::new(),
        idle_since: None,
        preview_due: true,
    };
    app.load_cfg();
    app.sky_model();
    // start without gliding from 0
    for s in app.sky.sm.iter_mut() {
        s.from = s.to;
    }

    // `mist-wall --png out.ppm <preset | photo | sky> [w h]`: one frame offscreen (surfaceless + FBO), for checks
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|a| a == "--png").unwrap_or(false) {
        let what = args.get(3).cloned().unwrap_or_default();
        let w: i32 = args.get(4).and_then(|x| x.parse().ok()).unwrap_or(1920);
        let h: i32 = args.get(5).and_then(|x| x.parse().ok()).unwrap_or(1080);
        app.egl.make_current(app.display, None, None, Some(app.ctx)).expect("surfaceless");
        init_gl(&mut app);
        let mut px = vec![0u8; (w * h * 4) as usize];
        unsafe {
            let fb = app.gl().create_framebuffer().unwrap();
            let rb = app.gl().create_renderbuffer().unwrap();
            app.gl().bind_renderbuffer(glow::RENDERBUFFER, Some(rb));
            app.gl().renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, w, h);
            app.gl().bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
            app.gl().framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::RENDERBUFFER, Some(rb));
            app.target_fb = Some(fb);
            let bind = |app: &App| {
                app.gl().bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                app.gl().viewport(0, 0, w, h);
            };
            if what == "thumbs" {
                // the gallery's thumbnails into ~/.cache/mist/thumbs (the threads save them)
                app.thumbs();
                std::thread::sleep(Duration::from_millis(1500));
                return;
            }
            if let Some(k) = what.strip_prefix("preview:") {
                // the gallery's preview of a live scene (FBO, cross-fade, scrim)
                app.prev.key = k.to_string();
                bind(&app);
                app.preview_scene(w, h);
            } else if what == "sky" {
                bind(&app);
                app.sky_scene(w, h);
            } else {
                if what == "photo" {
                    app.live.clear();
                    let p = decode_photo(&app.image, w, h);
                    let tex = app.gl().create_texture().unwrap();
                    app.gl().bind_texture(glow::TEXTURE_2D, Some(tex));
                    app.gl().tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&p)));
                    app.gl().tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
                    app.photo.tex.insert((w, h), tex);
                } else if !what.is_empty() {
                    app.live = what.clone();
                }
                // MIST_WALL_T=seconds: the scene's clock at that moment (a train halfway across, a burst open)
                if let Some(t) = std::env::var("MIST_WALL_T").ok().and_then(|t| t.parse::<f64>().ok()) {
                    app.t = t;
                }
                bind(&app);
                app.wall_frame(w, h, true);
            }
            // MIST_WALL_BENCH=N: N more frames of the same scene, the GPU time per frame to stderr
            if let Some(n) = std::env::var("MIST_WALL_BENCH").ok().and_then(|n| n.parse::<u32>().ok()) {
                app.gl().finish();
                let t0 = Instant::now();
                let paced = std::env::var("MIST_WALL_BENCH_FPS").ok().and_then(|f| f.parse::<f64>().ok());
                for _ in 0..if paced.is_some() { 0 } else { n } {
                    app.t += 1.0 / 30.0;
                    bind(&app);
                    match what.as_str() {
                        "sky" => app.sky_scene(w, h),
                        k if k.starts_with("preview:") => app.preview_scene(w, h),
                        _ => app.wall_frame(w, h, true),
                    }
                }
                app.gl().finish();
                if paced.is_none() {
                    eprintln!("bench {what} {w}x{h}: {:.3} ms/frame", t0.elapsed().as_secs_f64() * 1000.0 / n.max(1) as f64);
                }
                // MIST_WALL_BENCH_FPS=24: paced like the shell, so at the clocks the GPU idles at (flat out it
                // boosts: 5x faster than what the desktop gets)
                if let Some(fps) = paced {
                    // the clocks fall some 20 s after the last load
                    std::thread::sleep(Duration::from_secs(25));
                    let mut ms = Vec::new();
                    for _ in 0..n {
                        std::thread::sleep(Duration::from_secs_f64(1.0 / fps));
                        app.t += 1.0 / fps;
                        bind(&app);
                        let t0 = Instant::now();
                        if what == "sky" { app.sky_scene(w, h) } else { app.wall_frame(w, h, true) }
                        app.gl().finish();
                        ms.push(t0.elapsed().as_secs_f64() * 1000.0);
                    }
                    ms.sort_by(f64::total_cmp);
                    eprintln!("paced {what}: median {:.2} ms, p95 {:.2} ms", ms[ms.len() / 2], ms[ms.len() * 95 / 100]);
                }
            }
            // MIST_WALL_FRAMES=N [MIST_WALL_FPS=15]: N frames as <out>.000.ppm.. (the README's gifs), the scene's
            // clock moving as in the shell; the sky in real time (its particles follow the wall clock)
            if let Some(n) = std::env::var("MIST_WALL_FRAMES").ok().and_then(|n| n.parse::<u32>().ok()) {
                let dt = 1.0 / std::env::var("MIST_WALL_FPS").ok().and_then(|f| f.parse::<f64>().ok()).unwrap_or(15.0);
                for i in 0..n {
                    if what == "sky" {
                        std::thread::sleep(Duration::from_secs_f64(dt));
                        app.sky.off_x += app.sky.model.cloud_speed * dt;
                        app.sky.evo += (0.03 + app.sky.model.wind * 0.001) * dt;
                    } else {
                        let u = app.uniforms(1.0, 1.0);
                        app.t += app.preset()["speed"].as_f64().unwrap_or(1.0) * presets::tempo(&app.tempo) as f64 * u.wind_k as f64 * dt;
                    }
                    bind(&app);
                    match what.as_str() {
                        "sky" => app.sky_scene(w, h),
                        _ => app.wall_frame(w, h, true),
                    }
                    app.gl().read_pixels(0, 0, w, h, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut px)));
                    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
                    for y in (0..h).rev() {
                        for p in px[(y * w * 4) as usize..((y + 1) * w * 4) as usize].chunks_exact(4) {
                            out.extend_from_slice(&p[..3]);
                        }
                    }
                    std::fs::write(format!("{}.{i:03}.ppm", args[2]), out).unwrap();
                }
            }
            app.gl().read_pixels(0, 0, w, h, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut px)));
        }
        // GL rows go bottom-up; un-premultiply nothing (alpha shown over black)
        let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
        for y in (0..h).rev() {
            for p in px[(y * w * 4) as usize..((y + 1) * w * 4) as usize].chunks_exact(4) {
                out.extend_from_slice(&p[..3]);
            }
        }
        std::fs::write(&args[2], out).unwrap();
        return;
    }

    // one instance (mist-ui restarts spawn it again): exit 3 = already running
    let lock = format!("{}/wall.lock", run_dir());
    let _ = std::fs::create_dir_all(run_dir());
    let lf = std::fs::OpenOptions::new().create(true).write(true).truncate(false).open(&lock).expect("lock file");
    if unsafe { libc::flock(std::os::fd::AsRawFd::as_raw_fd(&lf), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        std::process::exit(3);
    }

    let mut ev: calloop::EventLoop<App> = calloop::EventLoop::try_new().unwrap();
    let lh = ev.handle();
    let wl_token = calloop_wayland_source::WaylandSource::new(conn.clone(), queue).insert(lh.clone()).unwrap();
    let (tx, rx) = calloop::channel::channel::<Ev>();
    ONDEMAND.store(std::env::var_os("MIST_WALL_ONDEMAND").is_some(), Ordering::Relaxed);
    let _ = std::fs::remove_file(format!("{}/wall.up", run_dir()));
    // config / weather / popup / sky files (inotify)
    {
        let tx = tx.clone();
        std::thread::spawn(move || unsafe {
            let fd = libc::inotify_init1(libc::IN_CLOEXEC);
            let dirs = [format!("{}/.config/mist", home()), format!("{}/.cache/mist", home()), run_dir()];
            for d in &dirs {
                let c = std::ffi::CString::new(d.as_str()).unwrap();
                libc::inotify_add_watch(fd, c.as_ptr(), libc::IN_CLOSE_WRITE | libc::IN_MOVED_TO);
            }
            let mut buf = [0u8; 4096];
            loop {
                let n = libc::read(fd, buf.as_mut_ptr() as *mut libc::c_void, buf.len());
                if n <= 0 {
                    return;
                }
                let mut i = 0usize;
                while i < n as usize {
                    let e = &*(buf.as_ptr().add(i) as *const libc::inotify_event);
                    let name = std::ffi::CStr::from_ptr(buf.as_ptr().add(i + std::mem::size_of::<libc::inotify_event>()) as *const libc::c_char).to_string_lossy().to_string();
                    let m = match name.as_str() { "wallpaper.json" => Some(Ev::Config), "weather.json" => Some(Ev::Weather), "preview.json" => Some(Ev::Preview), "sky.json" => Some(Ev::Sky), "screen.json" => Some(Ev::Screen), _ => None };
                    if let Some(m) = m {
                        let _ = tx.send(m);
                    }
                    i += std::mem::size_of::<libc::inotify_event>() + e.len as usize;
                }
            }
        });
    }
    // windows over the monitors: on Hyprland events and fallback check every 8 s
    {
        let tx1 = tx.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(8));
            if COMP_COVER.load(Ordering::Relaxed) {
                return;
            }
            if tx1.send(Ev::Cover(coverage(true))).is_err() {
                return;
            }
        });
        let tx2 = tx.clone();
        std::thread::spawn(move || {
            use std::io::BufRead;
            let p = format!("{}/hypr/{}/.socket2.sock", std::env::var("XDG_RUNTIME_DIR").unwrap_or_default(), std::env::var("HYPRLAND_INSTANCE_SIGNATURE").unwrap_or_default());
            let Ok(s) = std::os::unix::net::UnixStream::connect(p) else { return };
            for l in std::io::BufReader::new(s).lines().map_while(Result::ok) {
                let (e, d) = l.split_once(">>").unwrap_or((&l, ""));
                if e == "mistcover" {
                    if !COMP_COVER.swap(true, Ordering::Relaxed) {
                        eprintln!("mist-wall: coverage from mist-comp (mistcover), no window queries");
                    }
                    let f: Vec<&str> = d.split(',').collect();
                    if f.len() == 4 && tx2.send(Ev::CompCover(f[0].into(), f[1].into(), f[2] == "1", f[3] == "1")).is_err() {
                        return;
                    }
                    continue;
                }
                if COMP_COVER.load(Ordering::Relaxed) {
                    continue;
                }
                if matches!(e, "openwindow" | "closewindow" | "movewindow" | "movewindowv2" | "changefloatingmode" | "fullscreen" | "activewindow" | "activewindowv2") {
                    std::thread::sleep(Duration::from_millis(100));
                    if tx2.send(Ev::Cover(coverage(false))).is_err() {
                        return;
                    }
                } else if matches!(e, "workspace" | "workspacev2" | "focusedmon" | "focusedmonv2" | "activespecial" | "activespecialv2" | "monitoradded" | "monitorremoved") {
                    // the monitors' active (special) workspace changed: the cached j/monitors is stale (Win+D on an
                    // empty workspace counted the old one's windows: 2 fps on a bare desktop)
                    std::thread::sleep(Duration::from_millis(100));
                    if tx2.send(Ev::Cover(coverage(true))).is_err() {
                        return;
                    }
                }
            }
        });
    }
    // music: the default output's loudness while a player plays (LiveCfg.qml: parec | RMS, slow envelope)
    {
        let tx = tx.clone();
        std::thread::spawn(move || music_loop(tx));
    }
    lh.insert_source(rx, |e, _, app: &mut App| {
        let calloop::channel::Event::Msg(m) = e else { return };
        match m {
            Ev::Config => app.load_cfg(),
            Ev::Weather => {
                app.weather = read_json(&format!("{}/.cache/mist/weather.json", home()));
                app.sky_model();
            }
            Ev::Preview => app.load_preview(),
            Ev::Screen => app.asleep = paths::screen_asleep(),
            Ev::Sky => {
                let r = read_sky();
                if r != app.sky.rect {
                    app.sky.rect = r;
                    app.place_sky(false);
                }
                let sky_r = read_sky_r();
                let (pv, land, fxk) = read_sky_extra();
                if sky_r != app.sky.sky_r || pv != app.sky.pv || land != app.sky.land || fxk != app.sky.fxk {
                    app.sky.sky_r = sky_r;
                    app.sky.fxk = fxk;
                    app.sky.pv = pv;
                    app.sky.land = land;
                    app.sky_model();
                    if let Some(s) = app.surfs.iter_mut().find(|s| s.kind == Kind::Sky) {
                        s.dirty = true;
                    }
                }
            }
            Ev::Cover(m) => app.on_cover(m),
            Ev::CompCover(o, ns, c, f) => app.on_comp_cover(o, &ns, c, f),
            Ev::Level(l) => app.energy_to = l,
        }
    })
    .unwrap();
    // The ticks are this loop's own deadline, not a calloop timer: while a scene animates (a tick every 60 ms or
    // less) the Wayland socket is taken out of the poll set and read at each tick, before drawing. The
    // compositor's answers to a frame (frame callback, buffer release) arrive between two ticks and nothing
    // here needs them sooner; polled, they woke the process once more per frame (2 wake-ups a frame, now 1).
    // Slower than that (a photo, covered monitors, software GL) the socket is polled as usual.
    let lost = |e: calloop::Error| -> ! {
        // the compositor is gone (logout, crash): leave quietly
        eprintln!("mist-wall: wayland connection lost ({e}), exiting");
        std::process::exit(0);
    };
    let mut next_tick = Instant::now() + Duration::from_millis(33);
    let mut wl_polled = true;
    loop {
        let wait = next_tick.saturating_duration_since(Instant::now());
        if !wait.is_zero() {
            if let Err(e) = ev.dispatch(Some(wait), &mut app) {
                lost(e);
            }
            let _ = conn.flush();
        }
        if Instant::now() < next_tick {
            continue;
        }
        if !wl_polled {
            // what the compositor sent since the last tick
            wl_polled = lh.enable(&wl_token).is_ok();
            if let Err(e) = ev.dispatch(Some(Duration::ZERO), &mut app) {
                lost(e);
            }
        }
        let next = if app.gl.is_some() { app.tick() } else { Duration::from_millis(100) };
        let _ = conn.flush();
        if wl_polled && next <= Duration::from_millis(60) && std::env::var_os("MIST_WALL_POLL").is_none() {
            wl_polled = lh.disable(&wl_token).is_err();
        }
        next_tick = Instant::now() + next;
    }
}

fn init_gl(app: &mut App) {
    let gl = unsafe { glow::Context::from_loader_function(|n| app.egl.get_proc_address(n).map(|p| p as *const _).unwrap_or(std::ptr::null())) };
    unsafe {
        // one fullscreen triangle
        let vao = gl.create_vertex_array().ok();
        gl.bind_vertex_array(vao);
        let vbo = gl.create_buffer().unwrap();
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
        let v: [f32; 6] = [-1.0, -1.0, 3.0, -1.0, -1.0, 3.0];
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, std::slice::from_raw_parts(v.as_ptr() as *const u8, 24), glow::STATIC_DRAW);
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
        app.vao = vao;
    }
    // llvmpipe / softpipe: the software path (SOFT)
    let r = unsafe { gl.get_parameter_string(glow::RENDERER) };
    let soft = ["llvmpipe", "softpipe", "SWR"].iter().any(|k| r.contains(k));
    // the platform we asked for does not work with this compositor and EGL fell to Mesa on the CPU: the driver's
    // own choice may still reach the GPU
    if soft && std::env::var_os("MIST_WALL_EGL2").is_some() {
        egl_default(&r);
    }
    let soft = soft || std::env::var_os("MIST_WALL_SOFT").is_some();
    if soft {
        eprintln!("mist-wall: software GL ({r}): the live scene at half size, 10 fps");
    }
    SOFT.store(soft, Ordering::Relaxed);
    watch_power();
    app.gl = Some(gl);
}

fn is_mpris_playing(c: &zbus::blocking::Connection) -> bool {
    let Ok(names) = c
        .call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "ListNames", &())
        .and_then(|m| m.body().deserialize::<Vec<String>>())
    else {
        return false;
    };
    for n in names {
        if n.starts_with("org.mpris.MediaPlayer2.") {
            if let Ok(m) = c.call_method(Some(n.as_str()), "/org/mpris/MediaPlayer2", Some("org.freedesktop.DBus.Properties"), "Get", &("org.mpris.MediaPlayer2.Player", "PlaybackStatus")) {
                if let Ok(val) = m.body().deserialize::<zbus::zvariant::OwnedValue>() {
                    if let Ok(s) = String::try_from(val) {
                        if s == "Playing" {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

// parec on the default sink monitor -> RMS with automatic gain -> slow envelope (0..1), only while a live
// scene shows on the main monitor, music is on and a player plays
fn music_loop(tx: calloop::channel::Sender<Ev>) {
    use std::io::Read;
    let mut dbus = zbus::blocking::Connection::session().ok();
    loop {
        let on = MUSIC_ON.load(Ordering::Relaxed) && SHOWN.load(Ordering::Relaxed);
        if !on {
            let _ = tx.send(Ev::Level(0.0));
            std::thread::sleep(Duration::from_secs(3));
            continue;
        }
        if dbus.is_none() {
            dbus = zbus::blocking::Connection::session().ok();
        }
        let playing = dbus.as_ref().map(|c| is_mpris_playing(c)).unwrap_or(false);
        if !playing {
            let _ = tx.send(Ev::Level(0.0));
            std::thread::sleep(Duration::from_secs(3));
            continue;
        }
        let Ok(mut ch) = std::process::Command::new("parec").args(["-d", "@DEFAULT_MONITOR@", "--raw", "--format=s16le", "--rate=8000", "--channels=1", "--latency-msec=40"]).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn() else { return };
        let mut out = ch.stdout.take().unwrap();
        let mut buf = [0u8; 532];
        let (mut pk, mut e) = (400.0f32, 0.0f32);
        let start = Instant::now();
        while out.read_exact(&mut buf).is_ok() {
            let n = buf.len() / 2;
            let s: f32 = buf.chunks_exact(2).map(|c| { let v = i16::from_le_bytes([c[0], c[1]]) as f32; v * v }).sum();
            let r = (s / n as f32).sqrt();
            pk = (pk * 0.996).max(r).max(400.0);
            e += (r / pk - e) * 0.1;
            if tx.send(Ev::Level(e.min(1.0))).is_err() {
                let _ = ch.kill();
                return;
            }
            if start.elapsed().as_secs() >= 10 || !SHOWN.load(Ordering::Relaxed) || !MUSIC_ON.load(Ordering::Relaxed) {
                break; // re-check the player / config every 10 s
            }
        }
        let _ = ch.kill();
        let _ = ch.wait();
    }
}

impl CompositorHandler for App {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: i32) {}
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: wl_output::Transform) {}
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, s: &wl_surface::WlSurface, _: u32) {
        self.waiting.remove(&s.id());
    }
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
}
impl OutputHandler for App {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.outputs
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, o: wl_output::WlOutput) {
        self.add_output(o);
    }
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, o: wl_output::WlOutput) {
        while let Some(i) = self.surfs.iter().position(|s| s.output == o) {
            self.drop_surf(i);
        }
    }
}
impl LayerShellHandler for App {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, l: &LayerSurface) {
        if let Some(i) = self.surfs.iter().position(|s| &s.layer == l) {
            self.drop_surf(i);
        }
    }
    fn configure(&mut self, _: &Connection, _: &QueueHandle<Self>, l: &LayerSurface, c: LayerSurfaceConfigure, _: u32) {
        let Some(i) = self.surfs.iter().position(|s| &s.layer == l) else { return };
        let (w, h) = (c.new_size.0.max(1) as i32, c.new_size.1.max(1) as i32);
        let s = &mut self.surfs[i];
        s.w = w;
        s.h = h;
        s.dirty = true;
        if let Some(win) = &s.egl_win {
            win.resize(w, h, 0, 0);
        } else {
            let Ok(win) = wayland_egl::WlEglSurface::new(s.layer.wl_surface().id(), w, h) else { return };
            let es = unsafe { self.egl.create_window_surface(self.display, self.config, win.ptr() as khronos_egl::NativeWindowType, None) };
            // before the first frame only: later the platform is known to work
            if es.is_err() && self.gl.is_none() && std::env::var_os("MIST_WALL_EGL2").is_some() {
                egl_default("surface");
            }
            s.egl_surf = es.ok();
            s.egl_win = Some(win);
        }
        if self.make_current(i) {
            let _ = self.egl.swap_interval(self.display, 0);
            if self.gl.is_none() {
                init_gl(self);
            }
            self.want_photo();
            // a photo not decoded yet: black until it is (no flash of the old one)
            self.draw(i);
        }
    }
}
impl ProvidesRegistryState for App {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
    registry_handlers![OutputState];
}
delegate_compositor!(App);
delegate_output!(App);
delegate_layer!(App);
delegate_registry!(App);

#[cfg(test)]
mod power_tests {
    #[test]
    fn battery_from_sysfs() {
        let d = std::env::temp_dir().join(format!("mist-power-{}", std::process::id()));
        let w = |n: &str, f: &str, v: &str| {
            std::fs::create_dir_all(d.join(n)).unwrap();
            std::fs::write(d.join(n).join(f), v).unwrap();
        };
        assert!(!super::on_battery(&d.join("none")));
        w("BAT0", "type", "Battery\n");
        w("BAT0", "status", "Discharging\n");
        assert!(super::on_battery(&d));
        w("AC", "type", "Mains\n");
        w("AC", "online", "1\n");
        assert!(!super::on_battery(&d));
        w("AC", "online", "0\n");
        assert!(super::on_battery(&d));
        let _ = std::fs::remove_dir_all(&d);
    }
}
