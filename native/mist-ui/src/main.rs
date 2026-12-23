// mist-ui: the Mist shell surfaces drawn on the CPU (no GPU context, so no NVIDIA driver in this process).
// Replaces the Quickshell (QML) surfaces one by one; see native/README.md.
//   mist-ui            run (bars on every monitor)
//   mist-ui --test     one bar on HDMI-A-1 in the Overlay layer, no exclusive zone (side by side check)
//   mist-ui --png <out.png> '<state json>'   render a bar into a PNG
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
mod anim;
mod app;
mod apps;
mod quit;
mod bar;
mod data;
mod dock;
mod glass;
mod img;
mod ipc;
mod island;
mod media;
mod notif;
mod phone;
mod popup;
mod gfx;
mod icons;
mod sys;
mod text;
mod i18n;
mod theme;
mod tray;
mod desktop;
mod lock;
mod appwin;
mod edit;
mod files;
mod share;
mod sysset;
mod player;
mod idle;
mod polkit;
mod btagent;
mod pane;
mod session;
mod keys;
mod quick;
mod calendar;
mod notifcenter;
mod switcher;
mod clipboard;
mod control;
mod crash;
mod phonepanel;
mod shot;
mod spotlight;
mod start;
mod snap;
mod wallpapers;
mod wxcard;
mod viewer;
mod calculator;
mod sysmon;
mod chrome;
mod mini;
mod notes;
mod clock;
mod diskuse;
mod recorder;
mod mirror;
mod wincap;
mod devtools;
mod winpick;
mod deskwidgets;
#[cfg(test)]
mod fuzz;
#[path = "../../common/astro.rs"]
mod astro;
#[path = "../../common/tokens.rs"]
mod tokens;
#[path = "../../common/paths.rs"]
mod paths;
#[path = "../../common/presets.rs"]
mod presets;
#[path = "../../common/sky.rs"]
mod sky;
mod wall;

use calloop::{channel, EventLoop};
use calloop_wayland_source::WaylandSource;
use wayland_client::{globals::registry_queue_init, Connection};

fn main() {
    crash::install("mist-ui");
    // text size (and the other accessibility flags) before anything is shaped
    theme::reload_contrast();
    // ~35 threads, mostly asleep: glibc would give each one that allocates its own malloc arena (memory freed in
    // one is not reused by the others); two arenas are plenty for a shell
    unsafe {
        libc::mallopt(libc::M_ARENA_MAX, 2);
        // a decoded photo (1080p RGBA: 8 MB) is always mmapped and returned on free; glibc's dynamic threshold
        // would rise to it and keep such blocks on the heap (+10 MB with a photo wallpaper)
        libc::mallopt(libc::M_MMAP_THRESHOLD, 4 << 20);
    }
    let args: Vec<String> = std::env::args().collect();
    // `--wayland-globals`: the compositor's globals, one `interface version` per line (checks, CI)
    if args.get(1).map(|s| s.as_str()) == Some("--wayland-globals") {
        let Ok(conn) = Connection::connect_to_env() else { std::process::exit(1) };
        let Ok((globals, _queue)) = registry_queue_init::<app::App>(&conn) else { std::process::exit(1) };
        for g in globals.contents().clone_list() {
            println!("{} {}", g.interface, g.version);
        }
        return;
    }
    match (args.get(1).map(|s| s.as_str()), args.get(2), args.get(3)) {
        (Some("--wincap"), Some(a), Some(o)) => std::process::exit(devtools::wincap(a, o)),
        (Some("--global-shortcut"), Some(a), Some(i)) => std::process::exit(devtools::global_shortcut(a, i)),
        (Some("--present"), n, _) => std::process::exit(devtools::present(n.and_then(|s| s.parse().ok()).unwrap_or(30))),
        (Some("--inhibit"), a, _) => std::process::exit(devtools::inhibit(a.map(|s| s.as_str()).unwrap_or("mist"))),
        _ => {}
    }
    if args.get(1).map(|s| s.as_str()) == Some("msg") {
        // client of the running mist-ui: mist-ui-bin msg <target> <function> [args...]
        std::process::exit(ipc::call(&args[2..]));
    }
    if args.get(1).map(|s| s.as_str()) == Some("default-app") {
        // mist-ui-bin default-app [mime]: start the default app for a MIME type / URL scheme (the browser by
        // default), for binds that should follow the user's choice instead of naming one browser
        let mime = args.get(2).map(|s| s.as_str()).unwrap_or("x-scheme-handler/https");
        let apps = apps::Apps::load();
        let Some(e) = apps::default_handler(mime).and_then(|id| apps.entries.into_iter().find(|e| e.id == id)) else {
            eprintln!("no default app for {mime}");
            std::process::exit(1);
        };
        let argv: Vec<&str> = e.exec.split_whitespace().filter(|a| !(a.len() == 2 && a.starts_with('%'))).collect();
        let ok = std::os::unix::process::CommandExt::process_group(std::process::Command::new("sh").args(["-c", &argv.join(" ")]), 0).spawn().is_ok();
        std::process::exit(if ok { 0 } else { 1 });
    }
    if args.get(1).map(|s| s.as_str()) == Some("wallpaper-folder") {
        // "Zmień folder" in the wallpaper gallery (which closed for the dialog): pick a folder through the portal,
        // keep it in settings.json {"wallpapers": path}, open the gallery again on its photos
        let Some(dir) = files::portal::pick_folder(&i18n::tr("Wybierz folder z tapetami")) else { std::process::exit(1) };
        let p = format!("{}/.config/mist/settings.json", std::env::var("HOME").unwrap_or_default());
        let mut v: serde_json::Value = std::fs::read_to_string(&p).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(serde_json::json!({}));
        v["wallpapers"] = serde_json::Value::String(dir);
        let tmp = format!("{p}.tmp");
        if std::fs::write(&tmp, serde_json::to_string_pretty(&v).unwrap_or_default()).is_ok() {
            let _ = std::fs::rename(&tmp, &p);
        }
        std::process::exit(ipc::call(&["mist".into(), "toggle".into(), "wallpaper".into()]));
    }
    // `view [photos|docs|markup] [file...]`: Mist Photos, Documents and Markup
    if args.get(1).map(|s| s.as_str()) == Some("view") {
        std::process::exit(viewer::run(&args[2..]));
    }
    if args.get(1).map(|s| s.as_str()) == Some("calculator") {
        std::process::exit(calculator::run(&args[2..]));
    }
    let small: Option<fn(&[String]) -> i32> = match args.get(1).map(|s| s.as_str()) {
        Some("notes") => Some(notes::run),
        Some("clock") => Some(clock::run),
        Some("disk") => Some(diskuse::run),
        Some("recorder") => Some(recorder::run),
        Some("mirror") => Some(mirror::run),
        _ => None,
    };
    if let Some(run) = small {
        std::process::exit(run(&args[2..]));
    }
    if args.get(1).map(|s| s.as_str()) == Some("monitor") {
        std::process::exit(sysmon::run(&args[2..]));
    }
    if args.get(1).map(|s| s.as_str()) == Some("player") {
        std::process::exit(player::run(&args[2..]));
    }
    if args.get(1).map(|s| s.as_str()) == Some("settings") {
        std::process::exit(sysset::run(&args[2..]));
    }
    // `share-picker [--allow-token]`: the screen sharing picker xdph runs (share.rs)
    if args.get(1).map(|s| s.as_str()) == Some("share-picker") {
        std::process::exit(share::run(&args[2..]));
    }
    if args.get(1).map(|s| s.as_str()) == Some("files") {
        std::process::exit(files::run(&args[2..]));
    }
    // `lock [preview N]`: the session lock, its own process while locked
    if args.get(1).map(|s| s.as_str()) == Some("lock") {
        std::process::exit(lock::run(&args[2..]));
    }
    // `greeter [greeter.json]`: the same screen as the login under greetd
    if args.get(1).map(|s| s.as_str()) == Some("greeter") {
        std::process::exit(lock::run(&args[1..]));
    }
    // `--lock-clock-png file`: the lock screen's date and clock as Ustawienia > Ekran blokady set them, for checks
    if args.get(1).map(|s| s.as_str()) == Some("--lock-clock-png") {
        let mut t = text::Text::new();
        let pm = lock::clock_pm(&mut t, 1280);
        let mut bg = tiny_skia::Pixmap::new(pm.width(), pm.height()).expect("pixmap");
        bg.fill(tiny_skia::Color::from_rgba8(38, 48, 74, 255));
        bg.draw_pixmap(0, 0, pm.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
        bg.save_png(args.get(2).map(|s| s.as_str()).unwrap_or("lock-clock.png")).expect("png");
        return;
    }
    // `--desk-png dir`: the desktop stage and the weather card (cached data), for checks
    if args.get(1).map(|s| s.as_str()) == Some("--desk-png") {
        let mut t = text::Text::new();
        let mut d = desktop::Desk::new();
        let rd = |n: &str| -> serde_json::Value { std::fs::read_to_string(format!("{}/.cache/mist/{n}.json", std::env::var("HOME").unwrap_or_default())).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default() };
        d.weather = rd("weather");
        d.garmin = rd("garmin");
        d.running = rd("running");
        d.cal = rd("calendar");
        // the extra widgets: fixed stats and a demo player (cover = the first cached art), so checks are stable
        d.stats = (23, 9.4, 31.2, 2.4 * 1048576.0);
        // Sieć: a fixed two minutes; Skupienie: a session with 18 minutes to go, two done
        for i in 0..deskwidgets::NET_CAP {
            let k = i as f64;
            d.net.push((1.6 + 1.2 * (k * 0.21).sin() + 0.9 * (k * 0.057 + 1.0).sin().max(0.0) * (k * 0.9).cos().abs()) * 1048576.0, 2.0);
        }
        // Urządzenia: a desktop (no battery), the phone charging, headphones on Bluetooth
        d.devs = (None, Some(bar::Phone { pair: false, charging: true, battery: 64 }), true, Some(Some(0.82)));
        d.focus = deskwidgets::Focus { phase: 1, end: data::now() + 18 * 60, left: 0, done: 2, day: 0 };
        let art = std::fs::read_dir(format!("{}/.cache/mist", std::env::var("HOME").unwrap_or_default())).ok().and_then(|mut r| r.find_map(|e| e.ok().map(|e| e.path()).filter(|p| p.file_name().map(|n| n.to_string_lossy().starts_with("art-")).unwrap_or(false)).map(|p| p.to_string_lossy().to_string()))).unwrap_or_default();
        d.player = Some(media::Player { identity: "Spotify".into(), playing: true, title: "Midnight City".into(), artist: "M83".into(), album: "Hurry Up, We're Dreaming".into(), art, length: 243.0, position: 97.0, can_next: true, can_prev: true, can_toggle: true, ..Default::default() });
        // MIST_EDIT=garmin,running,weather: those cards turned to their settings (the backs settled)
        if let Ok(e) = std::env::var("MIST_EDIT") {
            for k in ["garmin", "running", "music", "calendar", "system", "clocks", "net", "focus", "year"] {
                if e.split(',').any(|x| x == k) {
                    d.editing.insert(k, true);
                }
            }
            d.wx.editing = e.split(',').any(|x| x == "weather");
            // MIST_SCROLL=px: the weather card's settings scrolled down by that much (clamped on paint)
            d.wx.sheet.0 = std::env::var("MIST_SCROLL").ok().and_then(|s| s.parse().ok()).unwrap_or(0.0);
            for _ in 0..30 {
                d.dirty = true;
                d.paint_stage(&mut t);
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
        let t0 = std::time::Instant::now();
        d.paint_stage(&mut t);
        eprintln!("stage {:?}", t0.elapsed());
        let t0 = std::time::Instant::now();
        d.dirty = true;
        d.paint_stage(&mut t);
        eprintln!("stage again {:?}", t0.elapsed());
        let t0 = std::time::Instant::now();
        for _ in 0..100 {
            wxcard::Wx::n_insights(&d.weather, &d.garmin, &d.cfg);
        }
        eprintln!("insights x100 {:?}", t0.elapsed());
        d.canvas.pm.save_png(format!("{}/stage.png", args[2])).unwrap();
        let p = desktop::CARD_PAD;
        let mut c = gfx::Canvas::new((desktop::WX_W + 2.0 * p) as u32, (desktop::BENTO_H + 2.0 * p) as u32);
        let (wx, g) = (d.weather.clone(), d.garmin.clone());
        // MIST_WX_DAY=n: that day picked; MIST_WX_HOUR=n: that hour of the timeline pinned
        let env = |k: &str| std::env::var(k).ok().and_then(|s| s.parse::<i32>().ok());
        if let Some(n) = env("MIST_WX_DAY") {
            d.wx.sel_day = n.max(0) as usize;
            d.wx.pinned = true;
        }
        // MIST_WX_POP=sun|moon: that body's details open (as after a click on its chip)
        if let Ok(k) = std::env::var("MIST_WX_POP") {
            d.wx.pin_pop(if k == "moon" { "moon" } else { "sun" });
        }
        if let Some(n) = env("MIST_WX_HOUR") {
            d.wx.pin_hour = n;
            d.wx.pinned = true;
        }
        let t0 = std::time::Instant::now();
        d.wx.paint(&mut c, &mut t, &wx, &g, &d.cfg);
        eprintln!("card {:?}", t0.elapsed());
        // MIST_WX_PTR=x,y (card px): the pointer resting there, the fades done
        if let Some((x, y)) = std::env::var("MIST_WX_PTR").ok().and_then(|s| s.split_once(',').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)))) {
            d.wx.motion(Some((x, y)));
            d.wx.intent.engaged = true;
            for _ in 0..2 {
                c = gfx::Canvas::new(c.pm.width(), c.pm.height());
                d.wx.paint(&mut c, &mut t, &wx, &g, &d.cfg);
                std::thread::sleep(std::time::Duration::from_millis(260));
            }
            c = gfx::Canvas::new(c.pm.width(), c.pm.height());
        }
        // warm (glyphs cached): what a hover repaint costs
        let t0 = std::time::Instant::now();
        d.wx.paint(&mut c, &mut t, &wx, &g, &d.cfg);
        eprintln!("card again {:?}", t0.elapsed());
        c.pm.save_png(format!("{}/card.png", args[2])).unwrap();
        // where the shell puts them on a 1920 px monitor (stage, card window, the sky under it), for docs/img
        let (cx, cy) = d.card_at(&mut t);
        let layout = serde_json::json!({
            "stage": [(d.out_w - desktop::STAGE_W as i32) / 2, desktop::STAGE_TOP],
            "card": [cx - p as i32, cy - p as i32],
            "sky": [cx + 1, cy + 1, desktop::WX_W as i32 - 2, desktop::BENTO_H as i32 - 2],
        });
        std::fs::write(format!("{}/layout.json", args[2]), layout.to_string()).unwrap();
        return;
    }
    // `--wall-ppm out.ppm`: the main monitor's photo wallpaper (with the vignette), for checks
    if args.get(1).map(|s| s.as_str()) == Some("--wall-ppm") {
        let (_, image) = wall::Wall::read_cfg();
        let px = wall::render(&image, 1920, 1080, true);
        let mut out = b"P6\n1920 1080\n255\n".to_vec();
        for p in px.chunks_exact(4) {
            out.extend_from_slice(&[p[2], p[1], p[0]]);
        }
        std::fs::write(&args[2], out).unwrap();
        return;
    }
    if args.get(1).map(|s| s.as_str()) == Some("--png") {
        return png(&args);
    }
    // `--island-states <dir> [state..]`: the idle pill settled in each state (island::demo_state names joined
    // with '+', "idle" = nothing live) over a plain backdrop, the top 48 px into <dir>/<state>.png
    if args.get(1).map(|s| s.as_str()) == Some("--island-states") {
        let dir = std::path::PathBuf::from(args.get(2).cloned().unwrap_or_else(|| ".".into()));
        let _ = std::fs::create_dir_all(&dir);
        let art = args.iter().find_map(|a| a.strip_prefix("--art=")).unwrap_or("/usr/share/pixmaps/archlinux-logo.png").to_string();
        let mut states: Vec<String> = args[3..].iter().filter(|a| !a.starts_with("--")).cloned().collect();
        if states.is_empty() {
            states = ["idle", "music", "paused", "timer", "timer+music", "music+mic", "timer+music+rec+caps", "soon", "soon+music", "submap+music", "timer-low+music"].map(String::from).to_vec();
        }
        let (mut t, mut ic, mut im, ph) = (text::Text::new(), apps::Icons::new(), img::Images::new(), phone::State::default());
        for st in states {
            let mut isl = island::Island::new();
            isl.armed = true;
            // "a>b": settle in a, then b comes on: the transition into <dir>/<a>b>.NN.png (every 33 ms)
            let (first, then) = st.split_once('>').map(|(a, b)| (a.to_string(), Some(b.to_string()))).unwrap_or((st.clone(), None));
            isl.demo_state(&first, &art);
            let mut c = gfx::Canvas::new(island::WIN_W, island::WIN_H);
            let start = std::time::Instant::now();
            loop {
                let mut cx = island::Ctx { t: &mut t, icons: &mut ic, imgs: &mut im, phone: &ph, now: data::now() };
                isl.clear_all();
                isl.draw(&mut c, &mut cx, false, false);
                if (!isl.animating() || isl.eq_only()) && start.elapsed().as_millis() > 400 || start.elapsed().as_secs() > 4 {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
            if let Some(then) = then {
                isl.demo_state(&then, &art);
                for i in 0..24 {
                    let mut cx = island::Ctx { t: &mut t, icons: &mut ic, imgs: &mut im, phone: &ph, now: data::now() };
                    isl.clear_all();
                    isl.draw(&mut c, &mut cx, false, false);
                    let mut out = gfx::Canvas::new(island::WIN_W, 48);
                    out.rrect(0.0, 0.0, island::WIN_W as f32, 48.0, 0.0, gfx::Rgba::hex("#3b4a63"));
                    out.pm.draw_pixmap(0, 0, c.pm.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
                    out.pm.save_png(dir.join(format!("{st}.{i:02}.png"))).unwrap();
                    std::thread::sleep(std::time::Duration::from_millis(33));
                }
            }
            let mut out = gfx::Canvas::new(island::WIN_W, 48);
            out.rrect(0.0, 0.0, island::WIN_W as f32, 48.0, 0.0, gfx::Rgba::hex("#3b4a63"));
            out.pm.draw_pixmap(0, 0, c.pm.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
            out.pm.save_png(dir.join(format!("{st}.png"))).unwrap();
            println!("{st}: w {:.0}", isl.w.cur);
        }
        return;
    }
    // `--island-bench <demo> [out.png]`: an island demo drawn every 16 ms for 1.5 s (frame cost, to_bgra cost),
    // the last frame into a PNG
    if matches!(args.get(1).map(|s| s.as_str()), Some("--island-bench" | "--island-frames")) {
        let (mut t, mut ic, mut im, ph) = (text::Text::new(), apps::Icons::new(), img::Images::new(), phone::State::default());
        let mut isl = island::Island::new();
        let mut c = gfx::Canvas::new(island::WIN_W, island::WIN_H);
        let now = data::now();
        let mut frame = |isl: &mut island::Island, c: &mut gfx::Canvas| {
            let mut cx = island::Ctx { t: &mut t, icons: &mut ic, imgs: &mut im, phone: &ph, now };
            let t0 = std::time::Instant::now();
            isl.draw(c, &mut cx, false, false);
            t0.elapsed().as_micros() as u64
        };
        frame(&mut isl, &mut c);
        let kind = args.get(2).map(|s| s.as_str()).unwrap_or("volume");
        // `eq`: a playing track at rest, frames of the equalizer alone against full frames drawn right after
        if kind == "eq" {
            isl.set_players(vec![media::Player { identity: "Bench".into(), title: "Track".into(), artist: "Artist".into(), playing: true, ..Default::default() }]);
            let start = std::time::Instant::now();
            while !isl.eq_only() && start.elapsed().as_secs() < 5 {
                frame(&mut isl, &mut c);
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
            let (mut n, mut fast_us, mut full_us, mut worst, mut off) = (0u64, 0u64, 0u64, 0u8, 0u64);
            let start = std::time::Instant::now();
            while start.elapsed().as_millis() < 1500 {
                std::thread::sleep(std::time::Duration::from_millis(16));
                let mut a = gfx::Canvas::new(island::WIN_W, island::WIN_H);
                a.pm.data_mut().copy_from_slice(c.pm.data());
                let t0 = std::time::Instant::now();
                if isl.eq_frame(&mut a).is_none() {
                    eprintln!("no eq spot");
                    break;
                }
                fast_us += t0.elapsed().as_micros() as u64;
                full_us += frame(&mut isl, &mut c);
                for (i, (p, q)) in a.pm.data().iter().zip(c.pm.data()).enumerate() {
                    let d = p.abs_diff(*q);
                    if d > 4 && std::env::var("MIST_DIFF").is_ok() {
                        eprintln!("px {} {} ch {} fast {p} full {q}", (i / 4) as u32 % island::WIN_W, (i / 4) as u32 / island::WIN_W, i % 4);
                    }
                    worst = worst.max(d);
                    off += (d > 0) as u64;
                }
                n += 1;
            }
            println!("eq frames {n}: fast {} us full {} us; vs full: {off} channel values differ, worst {worst}", fast_us / n.max(1), full_us / n.max(1));
            if let Some(p) = args.get(3) {
                c.pm.save_png(p).unwrap();
            }
            return;
        }
        isl.demo(kind);
        // `--island-frames <demo> <out> [n] [fps]`: the demo drawn in real time into <out>.000.png.. (README gifs)
        if args[1] == "--island-frames" {
            // the volume demo at 64 % (no audio state here: 0 %, muted)
            isl.audio = sys::Audio { vol: 0.64, sink_desc: "Speakers".into(), ..isl.audio.clone() };
            let n: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(60);
            let fps: f64 = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(30.0);
            for i in 0..n {
                isl.tick(false, false);
                frame(&mut isl, &mut c);
                c.pm.save_png(format!("{}.{i:03}.png", args[3])).unwrap();
                std::thread::sleep(std::time::Duration::from_secs_f64(1.0 / fps));
            }
            return;
        }
        let (start, mut n, mut us) = (std::time::Instant::now(), 0u64, 0u64);
        while start.elapsed().as_millis() < 1500 {
            us += frame(&mut isl, &mut c);
            n += 1;
            std::thread::sleep(std::time::Duration::from_millis(16));
        }
        let mut buf = vec![0u8; (island::WIN_W * island::WIN_H * 4) as usize];
        let t0 = std::time::Instant::now();
        for _ in 0..200 {
            c.to_bgra(&mut buf);
        }
        let bgra = t0.elapsed().as_micros() / 200;
        let mut sc = gfx::Canvas::new(island::WIN_W, island::WIN_H);
        let t0 = std::time::Instant::now();
        for _ in 0..200 {
            glass::shadow(&mut sc, 80.0, 13.0, 400.0, 110.0, 30.0, 24.0, -4.0, gfx::Rgba(0.0, 0.0, 0.0, 0.45));
        }
        println!("frames {n} draw {} us/frame to_bgra {bgra} us shadow(400x110) {} us", us / n.max(1), t0.elapsed().as_micros() / 200);
        if let Some(p) = args.get(3) {
            c.pm.save_png(p).unwrap();
        }
        return;
    }
    if args.get(1).map(|s| s.as_str()) == Some("--dock-png") {
        // the dock as it is now (hovering slot N when given) into a PNG
        let h = sys::hypr_now();
        let ap = apps::Apps::load();
        let mut ic = apps::Icons::new();
        let mut d = dock::Dock::new();
        d.rebuild(&h, &ap);
        d.bare = true;
        d.hover_slot = args.get(3).and_then(|s| s.parse().ok());
        d.update_lift();
        d.update_y();
        std::thread::sleep(std::time::Duration::from_millis(300));
        let mut t = text::Text::new();
        let mut c = gfx::Canvas::new(d.win_w(), dock::WIN_H);
        d.draw(&mut c, &mut t, &mut ic);
        // MIST_BENCH=n: the average frame
        if let Some(n) = std::env::var("MIST_BENCH").ok().and_then(|v| v.parse::<u32>().ok()) {
            let t0 = std::time::Instant::now();
            for _ in 0..n {
                d.draw(&mut c, &mut t, &mut ic);
            }
            eprintln!("dock frame {:.0} us", t0.elapsed().as_secs_f64() * 1e6 / n.max(1) as f64);
        }
        c.pm.save_png(&args[2]).unwrap();
        return;
    }
    if args.get(1).map(|s| s.as_str()) == Some("--pane-png") {
        // a popup on a transparent w x h canvas, settled: --pane-png <name> <w> <h> <out.png> [query]
        // MIST_PANE_LIVE=1: with the cached calendar and weather; MIST_PANE_PTR=x,y: the pointer there
        let (pn, pg) = args[2].split_once(':').unwrap_or((&args[2], ""));
        let Some(mut p) = pane::make(pn, pg) else { return eprintln!("no native pane {}", args[2]) };
        if let Some(q) = args.get(6) {
            p.seed(q);
        }
        let (w, h): (u32, u32) = (args[3].parse().unwrap(), args[4].parse().unwrap());
        let live = |f: &str| std::env::var_os("MIST_PANE_LIVE").and_then(|_| std::fs::read_to_string(format!("{}/.cache/mist/{f}", std::env::var("HOME").unwrap_or_default())).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(serde_json::Value::Null);
        let (ap, cal, wx) = (apps::Apps::load(), live("calendar.json"), live("weather.json"));
        let (mut t, mut ic, mut im, mut hid) = (text::Text::new(), apps::Icons::new(), img::Images::new(), std::collections::HashMap::new());
        let mut c = gfx::Canvas::new(w, h);
        let bst = bar::BarState { net: "ethernet".into(), ..Default::default() };
        loop {
            let mut cx = pane::Ctx { t: &mut t, cal: &cal, icons: &mut ic, imgs: &mut im, apps: &ap, notif_hidden: &mut hid, ctrl: false, shift: false, st: &bst, players: &[], phone_name: "", wx: &wx };
            p.paint(&mut c, &mut cx);
            if !p.animating() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(16));
        }
        if let Some((x, y)) = std::env::var("MIST_PANE_PTR").ok().and_then(|v| v.split_once(',').and_then(|(x, y)| Some((x.parse::<f32>().ok()?, y.parse::<f32>().ok()?)))) {
            let mut cx = pane::Ctx { t: &mut t, cal: &cal, icons: &mut ic, imgs: &mut im, apps: &ap, notif_hidden: &mut hid, ctrl: false, shift: false, st: &bst, players: &[], phone_name: "", wx: &wx };
            p.pointer(pane::Ptr::Motion, x, y, &mut cx);
            p.paint(&mut c, &mut cx);
        }
        // MIST_BENCH=n: the settled paint's average time
        if let Some(n) = std::env::var("MIST_BENCH").ok().and_then(|v| v.parse::<u32>().ok()) {
            let t0 = std::time::Instant::now();
            for _ in 0..n {
                let mut cx = pane::Ctx { t: &mut t, cal: &cal, icons: &mut ic, imgs: &mut im, apps: &ap, notif_hidden: &mut hid, ctrl: false, shift: false, st: &bst, players: &[], phone_name: "", wx: &wx };
                p.paint(&mut c, &mut cx);
            }
            eprintln!("paint {:.2} ms", t0.elapsed().as_secs_f64() * 1000.0 / n.max(1) as f64);
        }
        c.pm.save_png(&args[5]).unwrap();
        return;
    }
    if args.get(1).map(|s| s.as_str()) == Some("--tray-dump") {
        // list the tray items and their menus (checks the SNI host + dbusmenu parsing without a click)
        let (tx, rx) = channel::channel::<sys::Msg>();
        let (mtx, mrx) = channel::channel::<(String, Vec<tray::MenuEntry>)>();
        let (req_tx, req_rx) = std::sync::mpsc::channel::<tray::Req>();
        tray::spawn(tx, req_rx, mtx);
        let mut ev: EventLoop<()> = EventLoop::try_new().unwrap();
        let rt = req_tx.clone();
        ev.handle().insert_source(rx, move |e, _, _| {
            if let channel::Event::Msg(sys::Msg::Tray(items)) = e {
                for i in &items {
                    println!("item {} id={} icon={} pixmap={:?} menu={:?}", i.key, i.id, i.icon_name, i.pixmap.as_ref().map(|p| (p.0, p.1)), i.menu);
                    let _ = rt.send(tray::Req::Menu(i.key.clone()));
                }
            }
        }).unwrap();
        ev.handle().insert_source(mrx, |e, _, _| {
            if let channel::Event::Msg((k, entries)) = e {
                println!("menu of {k}:");
                fn pr(v: &[tray::MenuEntry], d: usize) { for e in v { println!("{}{} {:?}{}{}", "  ".repeat(d + 1), e.id, e.label, if e.separator { " ---" } else { "" }, if e.enabled { "" } else { " (off)" }); pr(&e.submenu, d + 1); } }
                pr(&entries, 0);

            }
        }).unwrap();
        let t0 = std::time::Instant::now();
        while t0.elapsed().as_secs() < 3 { ev.dispatch(Some(std::time::Duration::from_millis(100)), &mut ()).unwrap(); }
        return;
    }
    let test = args.iter().any(|a| a == "--test");
    // no compositor (it quit; the guard restarted us during logout): nothing to restart, exit 0 stops the guard
    let conn = match Connection::connect_to_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("mist-ui: no Wayland compositor ({e}), exiting");
            std::process::exit(0);
        }
    };
    let (globals, queue) = registry_queue_init::<app::App>(&conn).expect("registry");
    let qh = queue.handle();
    let mut ev: EventLoop<app::App> = EventLoop::try_new().expect("event loop");
    let lh = ev.handle();
    WaylandSource::new(conn.clone(), queue).insert(lh.clone()).expect("wayland source");

    let (tx, rx) = channel::channel::<sys::Msg>();
    let (mtx, mrx) = channel::channel::<(String, Vec<tray::MenuEntry>)>();
    let (req_tx, req_rx) = std::sync::mpsc::channel::<tray::Req>();
    let (ntx, nrx) = std::sync::mpsc::channel::<notif::Cmd>();
    let (mdtx, mdrx) = std::sync::mpsc::channel::<media::Cmd>();
    let native_services = std::env::var("MIST_UI_NO_SERVICES").is_err() && !test;
    // mist-try: its own session bus would start a second KDE Connect daemon next to the host's
    let phone = if native_services && !idle::try_mode() { phone::Phone::start(tx.clone()) } else { phone::Phone::start_idle() };
    // night light remembered across restarts (Control centre toggles it)
    if native_services && control::night_on() {
        let c = control::night_cmd(true);
        let _ = std::process::Command::new(&c[0]).args(&c[1..]).spawn();
    }
    if std::env::var("MIST_UI_DEBUG").is_ok() { eprintln!("dbg: before App::new"); }
    if !test {
        wallpapers::reset_preview();
    }
    let mut app = app::App::new(&globals, &qh, req_tx, test, phone, ntx, mdtx);
    app.tx = Some(tx.clone());
    lh.insert_source(rx, |e, _, app: &mut app::App| {
        if let channel::Event::Msg(m) = e {
            app.on_msg(m);
        }
    })
    .unwrap();
    lh.insert_source(mrx, |e, _, app: &mut app::App| {
        if let channel::Event::Msg((k, entries)) = e {
            app.open_tray_menu(k, entries);
        }
    })
    .unwrap();
    sys::hyprland(tx.clone());
    sys::network(tx.clone());
    sys::bluetooth(tx.clone());
    sys::audio(tx.clone());
    sys::stats(tx.clone());
    if std::env::var("MIST_UI_DEBUG").is_ok() { eprintln!("dbg: before state_files"); }
    // clipboard history, notifications (one-time codes), health data: only for this user, also where home
    // directories are readable by others (0755 on Debian/Ubuntu)
    {
        use std::os::unix::fs::PermissionsExt;
        let h = std::env::var("HOME").unwrap_or_default();
        for d in [".cache/mist", ".local/state/mist", ".config/mist", ".local/share/mist"] {
            let _ = std::fs::set_permissions(format!("{h}/{d}"), std::fs::Permissions::from_mode(0o700));
        }
    }
    sys::state_files(tx.clone());
    if native_services {
        // the services Quickshell ran: notifications, players, data, phone, the island's event sources
        notif::spawn(tx.clone(), nrx);
        // in a window on another desktop (mist-try) the host session keeps its own polkit agent
        if !idle::try_mode() {
            polkit::spawn(tx.clone());
            btagent::spawn(tx.clone());
        }
        idle::screensaver(tx.clone());
    }
    if native_services || std::env::var("MIST_UI_SOCK").is_ok() {
        if std::env::var("MIST_UI_DEBUG").is_ok() { eprintln!("dbg: ipc serve {}", ipc::path()); }
        ipc::serve(tx.clone());
    }
    media::spawn(tx.clone(), mdrx);
    data::spawn(tx.clone());
    sys::power_profile(tx.clone());
    sys::battery(tx.clone());
    app::wall_accent(Some(tx.clone()));
    sys::island_events(tx.clone());
    sys::nm_monitor(tx.clone());
    if !idle::try_mode() {
        idle::logind(tx.clone());
    }
    tray::spawn(tx, req_rx, mtx);

    // wait for events; draw what changed after each batch. The animation tick (16 ms) runs only while something
    // animates. The slow tick (island timers, the clock's minute, call timeouts) runs every 250 ms while
    // something it times is pending, else every 1 s; an event that makes something pending pulls it in
    let mut last_tick = std::time::Instant::now();
    let mut last_slow = std::time::Instant::now();
    loop {
        let slow_left = app.slow_period().saturating_sub(last_slow.elapsed());
        let timeout = if app.animating() { slow_left.min(app::tick_interval().saturating_sub(last_tick.elapsed())) } else { slow_left };
        let timeout = app.intent_due().map(|d| timeout.min(d.saturating_duration_since(std::time::Instant::now()))).unwrap_or(timeout);
        if let Err(e) = ev.dispatch(Some(timeout), &mut app) {
            // the compositor is gone (it quit or crashed): leave quietly, the session restarts us with it
            // exit 0: the guard (dist/mist-ui) restarts only a crash, a restart here would find no compositor
            eprintln!("mist-ui: wayland connection lost ({e}), exiting");
            std::process::exit(0);
        }
        app.intent_tick();
        if last_slow.elapsed() >= app.slow_period() {
            last_slow = std::time::Instant::now();
            app.slow_tick();
        }
        let t0 = std::time::Instant::now();
        if app.animating() && last_tick.elapsed() >= app::tick_interval() {
            last_tick = std::time::Instant::now();
            app.tick();
        }
        let t1 = std::time::Instant::now();
        app.draw_all();
        let _ = conn.flush();
        app::count("tick_us", (t1 - t0).as_micros() as u64);
        app::count("draw_us", t1.elapsed().as_micros() as u64);
    }
}

fn png(args: &[String]) {
    let st: serde_json::Value = serde_json::from_str(args.get(3).map(|s| s.as_str()).unwrap_or("{}")).unwrap();
    let g = |k: &str| st.get(k).cloned().unwrap_or(serde_json::Value::Null);
    let s = bar::BarState {
        primary: true,
        app: g("app").as_str().unwrap_or("").into(),
        title: g("title").as_str().unwrap_or("").into(),
        show_win: g("show").as_bool().unwrap_or(true),
        cpu: g("cpu").as_i64().unwrap_or(5) as i32,
        mem: g("mem").as_f64().unwrap_or(10.0) as f32,
        mem_total: 31.3,
        rx: g("rx").as_f64().unwrap_or(0.0),
        bt_on: g("bt").as_bool().unwrap_or(false),
        net: "ethernet".into(),
        vol: g("vol").as_f64().unwrap_or(0.5) as f32,
        desk: g("desk").as_str().unwrap_or("").into(),
        // "bat": [percent, charging]
        battery: g("bat").as_array().map(|a| sys::Bat { pct: a[0].as_f64().unwrap_or(0.0) as f32, charging: a.get(1).and_then(|v| v.as_bool()).unwrap_or(false), ..Default::default() }),
        ..Default::default()
    };
    let mut t = text::Text::new();
    let mut c = gfx::Canvas::new(g("w").as_u64().unwrap_or(1920) as u32, bar::HEIGHT);
    bar::draw(&mut c, &mut t, &s, None, None, false, &|_, _, _, _, _| {});
    c.pm.save_png(&args[2]).unwrap();
}
