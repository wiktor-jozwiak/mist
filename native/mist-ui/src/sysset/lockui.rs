// Mist Settings, the lock screen's page: a live preview over the scrolled rows, as on the desktop's pages. It is
// painted by the lock screen's own code (locklook.rs) at the monitor's size and shrunk; the pictures are made again
// only when what they show changed. The clock and the password field are dragged in it: the clock to any height, both
// to the left, the middle or the right, so they always stand even with the screen.
use super::deskui::{shrink, window, Held};
use super::pages::{Act, Block, Btn, Ctl, Page, Row, Thumb};
use super::paint::{gl, st, FG, FG2, HAIR, MUTED, WHITE};
use super::{Fid, Hit, Settings};
use crate::appwin::Cx;
use crate::desklook;
use crate::gfx::{stroke_rrect, Canvas};
use crate::locklook::{self, Blur, Look};
use serde_json::{json, Value};
use std::rc::Rc;
use tiny_skia::{Pixmap, PixmapPaint, Transform};

// a number setting: least, most, step, unit
pub fn range(key: &str) -> (f32, f32, f32, &'static str) {
    match key {
        "clock" => (40.0, 320.0, 2.0, " px"),
        "clockw" => (100.0, 900.0, 10.0, ""),
        "clocka" => (20.0, 100.0, 1.0, "%"),
        "pos" => (0.0, 100.0, 1.0, "%"),
        "dim" => (0.0, 80.0, 1.0, "%"),
        "blurs" => (5.0, 100.0, 1.0, "%"),
        "avs" => (40.0, 160.0, 2.0, " px"),
        "fieldw" => (180.0, 460.0, 4.0, " px"),
        "fieldr" => (0.0, 18.0, 1.0, " px"),
        _ => (12.0, 60.0, 1.0, " px"),
    }
}
// the clock's settings the desktop's has too (Zegar jak na pulpicie)
const SHARED: [&str; 10] = ["clock", "clockw", "clockc", "clocka", "clockf", "clockl", "clockg", "clocksh", "datep", "h12"];

// ------------------------------------------------------------------ pictures of its own
// ~/.local/share/mist/lock: copies no larger than a screen needs, turned the right way up. So the screen locks at
// once whatever was chosen, and the original can be moved, deleted or on a stick
const LONG_SIDE: u32 = 3840;
const STILL: &str = "scene-";
pub fn own_dir() -> String {
    let data = std::env::var("XDG_DATA_HOME").ok().filter(|d| !d.is_empty()).unwrap_or_else(|| format!("{}/.local/share", std::env::var("HOME").unwrap_or_default()));
    format!("{data}/mist/lock")
}
fn still_path(id: &str) -> String {
    format!("{}/{STILL}{}.jpg", own_dir(), id.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>())
}
fn own_pictures() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(own_dir()).into_iter().flatten().flatten().filter(|e| { let n = e.file_name().to_string_lossy().into_owned(); n.ends_with(".jpg") && !n.starts_with(STILL) && !n.starts_with('.') }).map(|e| e.path().to_string_lossy().into_owned()).collect();
    v.sort_by_key(|p| p.to_lowercase());
    v
}
fn save_jpg(rgb: &image::RgbImage, path: &str) -> Result<(), String> {
    let bad = || "Nie udało się zapisać zdjęcia".to_string();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 93).encode_image(rgb).map_err(|_| bad())?;
    let dir = std::path::Path::new(path).parent().ok_or_else(bad)?;
    std::fs::create_dir_all(dir).map_err(|_| bad())?;
    let tmp = format!("{}/.new-{}", dir.display(), std::process::id());
    std::fs::write(&tmp, out).and_then(|_| std::fs::rename(&tmp, path)).map_err(|_| bad())
}
pub fn import(from: &str, dir: &str) -> Result<String, String> {
    let pm = crate::img::decode_file(from, LONG_SIDE).ok_or("Tego pliku nie da się otworzyć jako zdjęcia")?;
    // see-through parts over black
    let rgb = image::RgbImage::from_fn(pm.width(), pm.height(), |x, y| {
        let i = ((y * pm.width() + x) * 4) as usize;
        let d = pm.data();
        image::Rgb([d[i], d[i + 1], d[i + 2]])
    });
    let stem = std::path::Path::new(from).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let stem: String = stem.chars().filter(|c| !c.is_control() && *c != '/').take(60).collect();
    let stem = stem.trim_start_matches('.').trim_start_matches(STILL).trim();
    let stem = if stem.is_empty() { "zdjecie" } else { stem };
    // another picture of this name stays
    let path = (1..).map(|n| if n == 1 { format!("{dir}/{stem}.jpg") } else { format!("{dir}/{stem} {n}.jpg") }).find(|p| !std::path::Path::new(p).exists()).unwrap_or_default();
    save_jpg(&rgb, &path)?;
    Ok(path)
}
// one frame of a live scene as a picture (mist-wall draws it once and leaves: nothing runs under the lock)
pub fn scene_still(id: &str, w: i32, h: i32) -> Result<String, String> {
    let bad = || "Nie udało się przygotować kadru sceny".to_string();
    let path = still_path(id);
    let exe = std::path::PathBuf::from(super::backend::bin()).with_file_name("mist-wall-bin");
    let tmp = format!("{}/mist-still-{}.ppm", std::env::var("XDG_RUNTIME_DIR").unwrap_or("/tmp".into()), std::process::id());
    let ok = std::process::Command::new(exe).args(["--png", &tmp, id, &w.to_string(), &h.to_string()]).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success());
    let data = std::fs::read(&tmp).unwrap_or_default();
    let _ = std::fs::remove_file(&tmp);
    let head = format!("P6\n{w} {h}\n255\n");
    if !ok || !data.starts_with(head.as_bytes()) {
        return Err(bad());
    }
    let im = image::RgbImage::from_raw(w as u32, h as u32, data[head.len()..].to_vec()).ok_or_else(bad)?;
    save_jpg(&im, &path)?;
    Ok(path)
}

impl Settings {
    fn lock_toggle(&self, key: &'static str, icon: &'static str, title: &str, sub: &str) -> Row {
        let on = self.cfg.s("lock", key) != "hide";
        Row::new(icon, title, sub, Ctl::Toggle(on, Act::Look("lock", key, json!(if on { "hide" } else { "show" }))))
    }
    pub fn lock_blocks(&self) -> Vec<Block> {
        let mut b: Vec<Block> = Vec::new();
        let l = locklook::of(&self.cfg);
        let on = l.size > 0.0;
        b.push(Block::Caption("Gotowe style".into()));
        b.push(Block::LockPresets);

        b.push(Block::Caption("Zegar".into()));
        let mut rows = vec![Row::new("eye", "Pokaż zegar", "", Ctl::Toggle(on, Act::Look("lock", "clock", json!(if on { "hide" } else { "big" }))))];
        if on {
            rows.push(self.look_seg("lock", "clockl", "clock", "Układ", ""));
            if !l.analog {
                let now = self.cfg.s("lock", "clockf");
                rows.push(Row::new("typography", "Krój pisma", "", Ctl::Chips(desklook::faces().into_iter().map(|(k, l)| (l.to_string(), k == now, Act::Look("lock", "clockf", json!(k)))).collect())));
            }
            rows.push(self.num("lock", "clock", "zoom-in", "Rozmiar", ""));
            rows.push(self.num("lock", "clockw", "typography", "Grubość", ""));
            rows.extend(self.colour_rows("lock", "clockc", "palette", "Kolor", ""));
            rows.push(self.num("lock", "clocka", "eye", "Krycie", ""));
            if !l.analog {
                rows.push(self.look_seg("lock", "clockg", "contrast", "Wypełnienie", ""));
                rows.push(self.look_seg("lock", "h12", "clock", "Format godziny", ""));
            }
            rows.push(self.look_seg("lock", "clocksh", "moon", "Cień", "Mocny pomaga na jasnej tapecie"));
        }
        rows.push(Row::new("copy", "Zegar jak na pulpicie", "Krój, rozmiar, kolor i układ", Ctl::Button("Użyj".into(), Act::LockFromDesk, Btn::Plain)));
        b.push(Block::Card(rows));

        b.push(Block::Caption("Położenie zegara".into()));
        b.push(Block::Card(vec![self.look_seg("lock", "align", "layout-dashboard", "W poziomie", ""), self.num("lock", "pos", "arrows-maximize", "W pionie", "0% góra, 100% dół ekranu")]));

        b.push(Block::Caption("Data i informacje".into()));
        let date = self.cfg.s("lock", "date") != "hide";
        let mut rows = vec![self.lock_toggle("date", "calendar", "Data", "")];
        if date {
            rows.push(self.look_seg("lock", "datef", "calendar", "Format daty", ""));
            rows.push(self.look_seg("lock", "datep", "selector", "Położenie daty", ""));
            rows.push(self.num("lock", "datesz", "typography", "Rozmiar daty", ""));
        }
        let has = locklook::battery().is_some();
        rows.push(Row::new("sun", "Pod zegarem", "", Ctl::Chips(locklook::EXTRAS.iter().filter(|e| e.0 != "battery" || has).map(|(k, n)| (n.to_string(), l.extra.iter().any(|x| x == k), Act::LockExtra(k))).collect())));
        rows.push(Row::new("pencil", "Własny napis", "Na przykład kontakt dla znalazcy. Enter zapisuje", Ctl::Field(Fid::LockNote, "Napis pod zegarem")));
        b.push(Block::Card(rows));

        b.push(Block::Caption("Użytkownik i hasło".into()));
        let mut rows = vec![self.look_seg("lock", "walign", "layout-dashboard", "W poziomie", ""), self.look_seg("lock", "whop", "selector", "W pionie", ""), self.look_seg("lock", "whow", "eye", "Kiedy widać", "Pisać hasło można od razu"), self.lock_toggle("avatar", "user-circle", "Zdjęcie użytkownika", "")];
        if l.avatar {
            rows.push(self.num("lock", "avs", "zoom-in", "Rozmiar zdjęcia", ""));
            rows.push(self.look_seg("lock", "avsh", "border-corners", "Kształt zdjęcia", ""));
        }
        rows.push(self.lock_toggle("name", "user", "Imię i nazwisko", ""));
        rows.push(self.look_seg("lock", "field", "brush", "Styl pola", ""));
        rows.push(self.num("lock", "fieldw", "arrows-maximize", "Szerokość pola", ""));
        if l.field != locklook::Field::Line {
            rows.push(self.num("lock", "fieldr", "border-corners", "Zaokrąglenie pola", ""));
        }
        rows.push(self.lock_toggle("hint", "info-circle", "Podpowiedź pod polem", "Błędy i Caps Lock widać zawsze"));
        rows.push(self.lock_toggle("power", "power", "Przycisk zasilania", "Menu otwiera też Ctrl+Shift+P"));
        b.push(Block::Card(rows));

        b.push(Block::Caption("Tło".into()));
        let mut rows = vec![self.look_seg("lock", "bg", "photo", "Obraz", "")];
        if l.plain.is_some() {
            rows.extend(self.colour_rows("lock", "bgc", "palette", "Kolor tła", ""));
        } else {
            rows.push(self.look_seg("lock", "blur", "photo", "Rozmycie tapety", ""));
            if l.blur != Blur::Never {
                rows.push(self.num("lock", "blurs", "contrast", "Siła rozmycia", ""));
            }
            rows.push(self.look_seg("lock", "sat", "palette", "Kolory tapety", ""));
        }
        rows.push(self.num("lock", "dim", "contrast", "Przyciemnienie", ""));
        let vig = l.dim.0 > 0.0;
        rows.push(Row::new("moon", "Cień u góry i u dołu", "Napisy są czytelniejsze", Ctl::Toggle(vig, Act::Look("lock", "vig", json!(if vig { "hide" } else { "show" })))));
        b.push(Block::Card(rows));
        if self.cfg.s("lock", "bg") == "photo" {
            let now = self.lock_photo(&l);
            let name = |p: &str| p.rsplit('/').next().unwrap_or(p).rsplit_once('.').map(|x| x.0).unwrap_or(p).replace(['-', '_'], " ");
            let mut rows = vec![Row::new("folder", "Zdjęcie z dysku", "PNG, JPG, WebP, BMP albo GIF. Mist zachowa własną kopię", Ctl::Button("Wybierz plik".into(), Act::LockPick, Btn::Primary))];
            let own = own_pictures();
            if own.contains(&now) {
                rows.push(Row::new("trash", "Usuń to zdjęcie", "Tylko kopię na ekran blokady, oryginał zostaje", Ctl::Button("Usuń".into(), Act::LockForget, Btn::Plain)));
            }
            b.push(Block::Card(rows));
            if !own.is_empty() {
                b.push(Block::Caption("Twoje zdjęcia".into()));
                b.push(Block::Thumbs(own.iter().map(|p| Thumb { key: format!("own:{p}"), path: p.clone(), name: name(p), on: *p == now, act: Act::Look("lock", "bgi", json!(p)) }).collect()));
            }
            b.push(Block::Caption("Tapety".into()));
            b.push(Block::Thumbs(
                crate::presets::photos().iter().map(|p| Thumb { key: format!("photo:{p}"), path: crate::presets::thumb_path(&format!("photo:{p}")), name: name(p), on: *p == now, act: Act::Look("lock", "bgi", json!(p)) }).collect(),
            ));
            b.push(Block::Caption("Kadry z żywych scen".into()));
            b.push(Block::Thumbs(
                self.presets
                    .iter()
                    .filter(|p| p.get("mode").is_some())
                    .filter_map(|p| {
                        let id = p["id"].as_str()?.to_string();
                        Some(Thumb { key: format!("live:{id}"), path: crate::presets::thumb_path(&format!("live:{id}")), name: p["name"].as_str().unwrap_or(&id).to_string(), on: now == still_path(&id), act: Act::LockScene(id) })
                    })
                    .collect(),
            ));
        }

        b.push(Block::Caption("Blokada".into()));
        b.push(Block::Card(vec![
            Row::new("eye", "Podgląd ekranu blokady", "Pokazuje go na kilka sekund, bez blokowania", Ctl::Button("Podgląd".into(), Act::LockPreview, Btn::Plain)),
            Row::new("lock", "Zablokuj teraz", "Super+L", Ctl::Button("Zablokuj".into(), Act::Lock, Btn::Plain)),
            Row::nav("clock", "Blokada po bezczynności", &format!("{} · {}", super::pages::mins(self.d.idle.0), Page::Power.title()), Page::Power),
            Row::new("refresh", "Domyślny ekran blokady", "", Ctl::Button("Przywróć".into(), Act::LockReset, Btn::Plain)),
        ]));
        b
    }
    pub fn lock_act(&mut self, a: Act) {
        match a {
            Act::LockPreset(i) => locklook::apply_preset(&mut self.cfg.v, i),
            Act::LockForget => {
                let p = self.cfg.s("lock", "bgi");
                // only ever a copy of ours
                if own_pictures().contains(&p) {
                    let _ = std::fs::remove_file(&p);
                    self.thumbs.retain(|k, _| !k.starts_with(&p));
                }
                self.put("lock", "bgi", json!(""));
            }
            Act::LockReset => {
                if let Some(o) = self.cfg.v.as_object_mut() {
                    o.remove("lock");
                }
                self.lock_note.set("");
            }
            Act::LockFromDesk => {
                for k in SHARED {
                    let v = self.cfg.opt("desk", k);
                    // the words mean other sizes here, and the lock has its own "full"
                    let v = if v.is_number() || !matches!(k, "clock" | "clockw" | "clocka") { v } else { json!(desklook::level_of(k, &v).round() as i64) };
                    self.put("lock", k, if k == "clock" && v == 0 { json!("hide") } else { v });
                }
            }
            Act::LockExtra(k) => {
                let mut v = self.cfg.list("lock", "extra");
                match v.iter().position(|x| x == k) {
                    Some(i) => drop(v.remove(i)),
                    None => v.push(k.into()),
                }
                self.put("lock", "extra", json!(v));
            }
            _ => {}
        }
    }

    // ---- the preview
    fn lock_photo(&self, l: &Look) -> String {
        // under a live scene the lock shows the last photo
        let own = l.photo.clone().filter(|p| std::path::Path::new(p).is_file()).or_else(|| self.d.wall["image"].as_str().filter(|s| !s.is_empty()).map(String::from));
        own.unwrap_or(format!("{}/glow-ember.png", crate::paths::wallpaper_dir()))
    }
    // the screen as it looks, w x h small, on a monitor k times larger: the background and what is over it
    // small: a tile, for which the gallery's picture of the wallpaper is enough
    fn lock_pic(&mut self, key: &str, l: &Look, w: f32, h: f32, mon: (f32, f32), awake: bool, small: bool) -> Rc<Pixmap> {
        let photo = self.lock_photo(l);
        let (pm, ready) = if l.plain.is_some() {
            (None, true)
        } else if let Some(p) = self.small_photo(&photo).filter(|p| small && p.width() as f32 >= w) {
            (Some(p), true)
        } else {
            self.photo(&photo)
        };
        let k = w / mon.0;
        let sig = format!("{w}x{h}|{mon:?}|{awake}|{photo}|{ready}|{}|{:?}|{l:?}", crate::data::now() / 60, crate::theme::accent());
        if let Some(p) = self.dv.pics.get(key).filter(|p| p.0 == sig) {
            return p.1.clone();
        }
        let blurred = l.blur == Blur::Always || l.blur == Blur::Wake && awake;
        // the background is kept apart: a slider of the clock's does not blur it anew
        let bsig = format!("{w}x{h}|{photo}|{ready}|{blurred}|{:?}|{:?}|{}|{}", l.plain, l.dim, l.sat, l.blur_r);
        let bkey = format!("{key}-bg");
        let back = match self.dv.pics.get(&bkey).filter(|p| p.0 == bsig) {
            Some(p) => p.1.clone(),
            None => {
                let mut c = Canvas::new(w as u32, h as u32);
                c.pm.fill(tiny_skia::Color::from_rgba8(0x0b, 0x0f, 0x18, 255));
                if let Some(pm) = pm {
                    window(&mut c, &pm, (0.0, 0.0, w, h), (0.0, 0.0, w, h), 0.0);
                }
                locklook::tone(&mut c.pm, l);
                if blurred && l.plain.is_none() {
                    c.pm = crate::lock::frosted(&c.pm, ((l.blur_r as f32 * k).round() as usize).max(1));
                }
                locklook::shade(&mut c, l);
                let p = Rc::new(c.pm);
                self.dv.pics.insert(bkey, (bsig, p.clone()));
                p
            }
        };
        let (name, face) = self.dv.me.get_or_insert_with(|| {
            let user = std::env::var("USER").unwrap_or_default();
            (crate::lock::name_of(&user, ""), crate::lock::face_of(&user, None))
        });
        let mut c = Canvas::new(mon.0 as u32, mon.1 as u32);
        locklook::front(&mut c, &mut self.text, l, face.as_ref(), name, awake);
        let mut out = (*back).clone();
        out.draw_pixmap(0, 0, shrink(&c.pm, k).as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        let p = Rc::new(out);
        self.dv.pics.insert(key.to_string(), (sig, p.clone()));
        p
    }
    pub fn lock_pin(&mut self, c: &mut Canvas, x0: f32, y: f32, cw: f32) {
        let y = y + 16.0;
        let (w, h, side) = self.frame(cw);
        let x = if side { x0 } else { (x0 + (cw - w) / 2.0).round() };
        let (sw, sh) = self.screen();
        let mon = (sw as f32, sh as f32);
        let k = w / mon.0;
        self.pv = (x, y, k);
        let l = locklook::of(&self.cfg);
        let awake = self.lock_awake;
        let p = self.lock_pic("lock", &l, w, h, mon, awake, false);
        window(c, &p, (x, y, w, h), (x, y, w, h), 12.0);
        let held = self.held.as_ref().filter(|h| h.moved).map(|h| h.k.clone());
        let mut frame = |s: &mut Self, key: &str, r: (f32, f32, f32, f32)| {
            let (rx, ry, rw, rh) = (x + r.0 * k - 5.0, y + r.1 * k - 4.0, r.2 * k + 10.0, r.3 * k + 8.0);
            let hot = s.hit(rx, ry, rw, rh, Hit::Thing(key.into()));
            if held.as_deref() == Some(key) {
                stroke_rrect(c, rx, ry, rw, rh, 7.0, crate::theme::accent());
            } else if hot && held.is_none() {
                stroke_rrect(c, rx, ry, rw, rh, 7.0, WHITE.alpha(0.6));
            }
        };
        let cb = locklook::clock_box(&mut self.text, &l, mon.0, mon.1);
        if cb.3 > 0.0 {
            frame(self, "lock-clock", cb);
        }
        if awake || !l.who_wake {
            let u = locklook::who(&mut self.text, &l, mon.0, mon.1);
            frame(self, "lock-who", (u.field.0, u.top, l.field_w, u.end - u.top));
        }
        // where the held thing is lined up
        if let Some(a) = held.map(|k| if k == "lock-clock" { l.align } else { l.who_align }) {
            let gx = if a == 0.0 { 80.0 * k } else if a == 1.0 { w - 80.0 * k } else { w / 2.0 };
            c.rrect((x + gx).round() - 0.5, y, 1.0, h, 0.0, crate::theme::accent());
        }
        stroke_rrect(c, x, y, w, h, 12.0, WHITE.alpha(0.16));
        if side {
            self.lock_side(c, x0 + w + 16.0, y, cw - w - 16.0, h);
        }
    }
    fn lock_side(&mut self, c: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
        c.text(&mut self.text, x + 2.0, y + 8.0, "Podgląd", &st(12.5, 640.0), FG2);
        let a = crate::theme::accent();
        for (i, (l, icon, v)) in [("Po zablokowaniu", "lock", false), ("Przy wpisywaniu", "pencil", true)].into_iter().enumerate() {
            let (by, on) = (y + 24.0 + i as f32 * 42.0, self.lock_awake == v);
            let hov = self.hit(x, by, w, 36.0, Hit::A(Act::LockAwake(v)));
            c.rrect(x, by, w, 36.0, 10.0, if on { a.alpha(0.20) } else { WHITE.alpha(if hov { 0.10 } else { 0.05 }) });
            stroke_rrect(c, x, by, w, 36.0, 10.0, if on { a.alpha(0.85) } else { HAIR });
            gl(c, &mut self.text, x + 20.0, by + 18.0, icon, 16.0, if on { FG } else { MUTED });
            c.text(&mut self.text, x + 38.0, by + 18.0, l, &st(13.0, if on { 640.0 } else { 540.0 }), if on { FG } else { FG2 });
        }
        let hs = st(12.0, 480.0);
        let mut hy = y + 24.0 + 84.0 + 12.0;
        for l in crate::gfx::wrap(&mut self.text, &crate::i18n::tr("Przeciągnij zegar albo pole hasła. Zmiany działają od następnej blokady."), &hs, w - 4.0, 6) {
            if hy + 16.0 > y + h - 40.0 {
                break;
            }
            c.text(&mut self.text, x + 2.0, hy, &l, &hs, MUTED);
            hy += 17.0;
        }
        self.undo_buttons(c, x, y + h - 32.0);
        let bw = self.text.width("Domyślne", &st(12.5, 560.0)) + 24.0;
        if bw + 80.0 <= w {
            self.small(c, x + w - bw, y + h - 32.0, bw, "Domyślne", Act::LockReset);
        }
    }
    pub fn lock_presets_block(&mut self, c: &mut Canvas, x0: f32, y: f32, cw: f32) -> f32 {
        let (n, tw) = Self::grid(cw, 136.0, 5);
        let th = (tw * 0.5625).round();
        let now = locklook::preset_now(&self.cfg);
        let a = crate::theme::accent();
        for (i, (name, _)) in locklook::PRESETS.iter().enumerate() {
            let (tx, ty) = (x0 + (i % n) as f32 * (tw + 12.0), y + (i / n) as f32 * (th + 36.0));
            if ty > self.h || ty + th + 36.0 < 0.0 {
                continue;
            }
            let hov = self.hit(tx, ty, tw, th + 26.0, Hit::A(Act::LockPreset(i)));
            let on = now == Some(i);
            if on {
                stroke_rrect(c, tx - 3.0, ty - 3.0, tw + 6.0, th + 6.0, 13.0, a);
                stroke_rrect(c, tx - 2.0, ty - 2.0, tw + 4.0, th + 4.0, 12.0, a);
            }
            // with the photo, the lines and the hours as they are set; on a small monitor, so the clock can be read
            let mut v = json!({ "lock": self.cfg.v["lock"] });
            locklook::apply_preset(&mut v, i);
            let l = locklook::of(&crate::desktop::Cfg { v });
            let key = format!("lock-{i}");
            // not made in the window's first frame, nor while a slider is held: the last picture stays until then
            let photo = self.lock_photo(&l);
            let ready = l.plain.is_some() || self.small_photo(&photo).is_some_and(|p| p.width() as f32 >= tw) || self.photo_ready(&photo);
            let want = format!("{tw}x{th}|{photo}|{}|{:?}|{l:?}", crate::data::now() / 60, crate::theme::accent());
            let last = self.dv.pics.get(&key).map(|p| p.1.clone());
            let p = if self.has_worker() && !(self.dv.go && ready) {
                self.dv.late |= ready && (last.is_none() || self.dv.wants.get(&key) != Some(&want));
                last
            } else {
                self.dv.wants.insert(key.clone(), want);
                Some(self.lock_pic(&key, &l, tw.round(), th, (1200.0, 1200.0 * th / tw.round()), false, true))
            };
            match p {
                Some(p) => window(c, &p, (tx, ty, tw, th), (tx, ty, tw, th), 10.0),
                None => c.rrect(tx, ty, tw, th, 10.0, WHITE.alpha(0.05)),
            }
            stroke_rrect(c, tx, ty, tw, th, 10.0, WHITE.alpha(if hov { 0.6 } else { 0.14 }));
            let s = st(12.5, if on { 640.0 } else { 520.0 });
            let w = self.text.width(name, &s);
            c.text(&mut self.text, tx + (tw - w) / 2.0, ty + th + 15.0, name, &s, if on { FG } else { FG2 });
        }
        y + locklook::PRESETS.len().div_ceil(n) as f32 * (th + 36.0) + 2.0
    }

    // ---- dragging
    // where the held thing (the clock or the field) stands, on the monitor
    pub fn lock_at(&mut self, k: &str) -> (f32, f32, f32, f32) {
        let (sw, sh) = self.screen();
        let l = locklook::of(&self.cfg);
        if k == "lock-clock" {
            return locklook::clock_box(&mut self.text, &l, sw as f32, sh as f32);
        }
        let u = locklook::who(&mut self.text, &l, sw as f32, sh as f32);
        (u.field.0, u.top, l.field_w, u.end - u.top)
    }
    pub fn lock_drag(&mut self, h: &Held, to: (f32, f32), cx: &mut Cx) {
        let (sw, sh) = (self.screen().0 as f32, self.screen().1 as f32);
        let (_, _, bw, bh) = self.lock_at(&h.k);
        let mid = (to.0 + bw / 2.0) / sw;
        let side = if mid < 0.34 { "left" } else if mid > 0.66 { "right" } else { "center" };
        let set = |s: &mut Self, k: &str, v: Value| s.put("lock", k, v);
        if h.k == "lock-clock" {
            // whole percents; at the foot it stays at the foot whatever its size
            let pct = (to.1 / sh * 100.0).round().clamp(0.0, 100.0);
            set(self, "pos", json!(if to.1 + bh >= sh * 0.9 { 100 } else { pct as i64 }));
            set(self, "align", json!(side));
        } else {
            set(self, "whop", json!(if (to.1 + bh / 2.0) / sh < 0.70 { "middle" } else { "low" }));
            set(self, "walign", json!(side));
        }
        self.write_soon(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // a chosen picture becomes a copy of its own: never over another one, never outside its folder, small enough
    #[test]
    fn own_picture() {
        let dir = format!("{}/mist-lockimg-{}", std::env::temp_dir().display(), std::process::id());
        std::fs::create_dir_all(&dir).unwrap();
        let src = format!("{dir}/Morze 1.png");
        image::RgbaImage::from_pixel(4200, 60, image::Rgba([200, 40, 10, 255])).save(&src).unwrap();
        let out = format!("{dir}/lock");
        let a = import(&src, &out).unwrap();
        let b = import(&src, &out).unwrap();
        assert_eq!((a.as_str(), b.as_str()), (format!("{out}/Morze 1.jpg").as_str(), format!("{out}/Morze 1 2.jpg").as_str()));
        let im = image::open(&a).unwrap().to_rgb8();
        assert!(im.width() == LONG_SIDE && (im.get_pixel(9, 9)[0] as i32 - 200).abs() < 6);
        std::fs::write(format!("{dir}/x.png"), b"not a picture").unwrap();
        assert!(import(&format!("{dir}/x.png"), &out).is_err() && import("/nie/ma", &out).is_err());
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 2);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(still_path("../../a/b").ends_with("/lock/scene-ab.jpg"));
    }
}
