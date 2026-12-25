// Mist Clock: world clock, stopwatch, timer, alarms. The timer and the alarms are systemd user timers, so they ring
// with the window closed (an alarm does not wake a suspended computer). Alarms are unit files in
// ~/.config/systemd/user/mist-alarm-N.*; the rest is in ~/.config/mist/clock.json.
//   mist-ui-bin clock [--png out.png [tab]]
use crate::appwin::{Cx, Ev, LEFT};
use crate::edit::LineEdit;
use crate::gfx::Canvas;
use crate::chrome;
use crate::mini::{self, dim, fg, fill, Hits, Mini};
use crate::text::{Style, Text};
use smithay_client_toolkit::seat::keyboard::Keysym;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const TABS: [&str; 4] = ["Świat", "Stoper", "Minutnik", "Alarmy"];
// under the heading
const TOP: f32 = 128.0;
const ROW: f32 = 76.0;
const REPEATS: [(&str, &str); 3] = [("Raz", "*-*-*"), ("Codziennie", "*-*-*"), ("Dni robocze", "Mon..Fri")];

#[derive(Clone, Copy, PartialEq)]
enum Hit {
    Tab(usize),
    Remove(usize),
    City,
    AddCity,
    StartStop,
    LapReset,
    Minutes(i32),
    Preset(u32),
    Timer,
    Hour(i32),
    Minute(i32),
    Repeat,
    AddAlarm,
    Toggle(usize),
    Delete(usize),
}

#[derive(Clone, Debug, PartialEq)]
struct Alarm {
    id: u32,
    hour: u32,
    minute: u32,
    repeat: usize,
    on: bool,
}

fn unit_dir() -> PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| format!("{}/.config", std::env::var("HOME").unwrap_or_default()));
    PathBuf::from(base).join("systemd/user")
}

fn sound() -> String {
    let system = "/usr/share/sounds/freedesktop/stereo/alarm-clock-elapsed.oga";
    if std::path::Path::new(system).is_file() {
        system.into()
    } else {
        format!("{}/sounds/urgent.wav", crate::paths::mist_dir())
    }
}

// what rings: a notification (the shell translates Mist's own) and the sound three times
fn ring(title: &str, body: &str) -> String {
    // inside single quotes for sh: the texts are ours and hold none
    format!("notify-send -a Mist -u critical '{title}' '{body}'; for i in 1 2 3; do paplay '{}'; done", sound().replace('\'', ""))
}

/// The (service, timer) pair of one alarm.
fn units(a: &Alarm) -> (String, String) {
    let time = format!("{:02}:{:02}", a.hour, a.minute);
    let once = if a.repeat == 0 { format!("ExecStartPost=-systemctl --user disable --now mist-alarm-{}.timer\n", a.id) } else { String::new() };
    // systemd reads % and $ itself
    let cmd = ring("Alarm", &time).replace('%', "%%").replace('$', "$$");
    let service = format!("[Unit]\nDescription=Mist alarm {time}\n\n[Service]\nType=oneshot\nExecStart=/bin/sh -c \"{cmd}\"\n{once}");
    let timer = format!(
        "# mist-repeat={}\n[Unit]\nDescription=Mist alarm {time}\n\n[Timer]\nOnCalendar={} {time}:00\nAccuracySec=1s\n\n[Install]\nWantedBy=timers.target\n",
        a.repeat, REPEATS[a.repeat].1
    );
    (service, timer)
}

fn parse_timer(id: u32, text: &str, on: bool) -> Option<Alarm> {
    let repeat = text.lines().find_map(|l| l.strip_prefix("# mist-repeat="))?.trim().parse().ok().filter(|&r: &usize| r < REPEATS.len())?;
    let time = text.lines().find_map(|l| l.strip_prefix("OnCalendar="))?.split_whitespace().nth(1)?;
    let mut it = time.split(':');
    Some(Alarm { id, hour: it.next()?.parse().ok()?, minute: it.next()?.parse().ok()?, repeat, on })
}

fn alarms() -> Vec<Alarm> {
    let dir = unit_dir();
    let mut v: Vec<Alarm> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let id = name.strip_prefix("mist-alarm-")?.strip_suffix(".timer")?.parse().ok()?;
            let on = dir.join("timers.target.wants").join(&name).exists();
            parse_timer(id, &std::fs::read_to_string(e.path()).ok()?, on)
        })
        .collect();
    v.sort_by_key(|a| (a.hour, a.minute, a.id));
    v
}

fn systemctl(args: &[&str]) -> bool {
    std::process::Command::new("systemctl").arg("--user").args(args).stdin(std::process::Stdio::null()).output().is_ok_and(|o| o.status.success())
}

fn state_path() -> String {
    format!("{}/.config/mist/clock.json", std::env::var("HOME").unwrap_or_default())
}

// minutes east of UTC in a zone, now
fn offset(zone: &str) -> Option<i64> {
    let o = std::process::Command::new("date").arg("+%z").env("TZ", zone).output().ok()?;
    let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
    let n: i64 = s.get(1..)?.parse().ok()?;
    let m = n / 100 * 60 + n % 100;
    Some(if s.starts_with('-') { -m } else { m })
}

fn span(d: Duration) -> String {
    let t = d.as_millis() / 100;
    let (s, tenth) = (t / 10, t % 10);
    if s >= 3600 { format!("{}:{:02}:{:02}.{tenth}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}.{tenth}", s / 60, s % 60) }
}

pub struct Clock {
    tab: usize,
    // (city as typed, zone, minutes east of UTC)
    cities: Vec<(String, String, i64)>,
    city: LineEdit,
    city_focus: bool,
    bad_city: bool,
    run_since: Option<Instant>,
    ran: Duration,
    laps: Vec<Duration>,
    minutes: u32,
    // unix second the running timer ends at
    ends: i64,
    alarms: Vec<Alarm>,
    hour: u32,
    minute: u32,
    repeat: usize,
    error: bool,
    ptr: (f32, f32),
    hits: Hits<Hit>,
    scroll: f32,
}

impl Clock {
    pub fn new() -> Clock {
        let v: serde_json::Value = std::fs::read_to_string(state_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let names: Vec<String> = match v["cities"].as_array() {
            Some(a) => a.iter().filter_map(|x| x.as_str().map(String::from)).collect(),
            None => ["London", "New York", "Tokyo"].map(String::from).to_vec(),
        };
        let cities = names.into_iter().filter_map(|n| {
            let z = crate::quick::zone(&n)?;
            let o = offset(&z)?;
            Some((n, z, o))
        });
        Clock {
            tab: 0,
            cities: cities.collect(),
            city: LineEdit::new(""),
            city_focus: false,
            bad_city: false,
            run_since: None,
            ran: Duration::ZERO,
            laps: Vec::new(),
            minutes: v["minutes"].as_u64().unwrap_or(5).clamp(1, 600) as u32,
            ends: v["ends"].as_i64().unwrap_or(0),
            alarms: alarms(),
            hour: 7,
            minute: 0,
            repeat: 0,
            error: false,
            ptr: (-1.0, -1.0),
            hits: Default::default(),
            scroll: 0.0,
        }
    }
    fn save(&self) {
        let v = serde_json::json!({ "cities": self.cities.iter().map(|c| c.0.clone()).collect::<Vec<_>>(), "minutes": self.minutes, "ends": self.ends });
        let p = state_path();
        if let Some(d) = std::path::Path::new(&p).parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(p, v.to_string());
    }
    fn elapsed(&self) -> Duration {
        self.ran + self.run_since.map(|s| s.elapsed()).unwrap_or_default()
    }
    fn left(&self) -> i64 {
        (self.ends - crate::data::now()).max(0)
    }
    fn add_city(&mut self) {
        let name = self.city.text.trim().to_string();
        match crate::quick::zone(&name).and_then(|z| offset(&z).map(|o| (z, o))) {
            Some((z, o)) if self.cities.len() < 12 => {
                self.cities.push((name, z, o));
                self.city.set("");
                self.bad_city = false;
                self.save();
            }
            _ => self.bad_city = !name.is_empty(),
        }
    }
    fn toggle_timer(&mut self) {
        systemctl(&["stop", "mist-timer.timer"]);
        systemctl(&["reset-failed", "mist-timer.service", "mist-timer.timer"]);
        if self.left() > 0 {
            self.ends = 0;
        } else {
            let secs = self.minutes * 60;
            let ok = std::process::Command::new("systemd-run")
                .args(["--user", "--unit=mist-timer", "--collect", "--timer-property=AccuracySec=1s", &format!("--on-active={secs}"), "/bin/sh", "-c", &ring("Minutnik", "Czas minął")])
                .output()
                .is_ok_and(|o| o.status.success());
            self.error = !ok;
            self.ends = if ok { crate::data::now() + secs as i64 } else { 0 };
        }
        self.save();
    }
    fn write_alarm(&mut self, a: &Alarm) {
        let (service, timer) = units(a);
        let dir = unit_dir();
        let _ = std::fs::create_dir_all(&dir);
        let name = format!("mist-alarm-{}", a.id);
        let ok = std::fs::write(dir.join(format!("{name}.service")), service).is_ok() && std::fs::write(dir.join(format!("{name}.timer")), timer).is_ok();
        systemctl(&["daemon-reload"]);
        let timer = format!("{name}.timer");
        let ok = ok && systemctl(&[if a.on { "enable" } else { "disable" }, "--now", &timer]);
        self.error = !ok;
    }
    fn delete_alarm(&mut self, id: u32) {
        let name = format!("mist-alarm-{id}");
        systemctl(&["disable", "--now", &format!("{name}.timer")]);
        for ext in ["service", "timer"] {
            let _ = std::fs::remove_file(unit_dir().join(format!("{name}.{ext}")));
        }
        systemctl(&["daemon-reload"]);
    }
    fn act(&mut self, h: Hit) {
        match h {
            Hit::Tab(i) => (self.tab, self.scroll, self.error) = (i, 0.0, false),
            Hit::Remove(i) if i < self.cities.len() => {
                self.cities.remove(i);
                self.save();
            }
            Hit::City => {}
            Hit::AddCity => self.add_city(),
            Hit::StartStop => match self.run_since.take() {
                Some(s) => self.ran += s.elapsed(),
                None => self.run_since = Some(Instant::now()),
            },
            Hit::LapReset => {
                if self.run_since.is_some() {
                    self.laps.insert(0, self.elapsed());
                    self.laps.truncate(99);
                } else {
                    (self.ran, self.laps) = (Duration::ZERO, Vec::new());
                }
            }
            Hit::Minutes(d) => self.minutes = (self.minutes as i32 + d).clamp(1, 600) as u32,
            Hit::Preset(m) => self.minutes = m,
            Hit::Timer => self.toggle_timer(),
            Hit::Hour(d) => self.hour = (self.hour as i32 + d).rem_euclid(24) as u32,
            Hit::Minute(d) => self.minute = (self.minute as i32 + d).rem_euclid(60) as u32,
            Hit::Repeat => self.repeat = (self.repeat + 1) % REPEATS.len(),
            Hit::AddAlarm => {
                let id = self.alarms.iter().map(|a| a.id).max().unwrap_or(0) + 1;
                self.write_alarm(&Alarm { id, hour: self.hour, minute: self.minute, repeat: self.repeat, on: true });
                self.alarms = alarms();
            }
            Hit::Toggle(i) => {
                if let Some(mut a) = self.alarms.get(i).cloned() {
                    a.on = !a.on;
                    self.write_alarm(&a);
                    self.alarms = alarms();
                }
            }
            Hit::Delete(i) => {
                if let Some(id) = self.alarms.get(i).map(|a| a.id) {
                    self.delete_alarm(id);
                    self.alarms = alarms();
                }
            }
            _ => {}
        }
    }
}

fn big(c: &mut Canvas, t: &mut Text, x0: f32, w: f32, y: f32, s: &str, size: f32) {
    let st = Style::ui(size, 250.0).tnum().verbatim();
    let tw = t.width(s, &st);
    c.text(t, x0 + (w - tw) / 2.0, y, s, &st, fg());
}

impl Mini for Clock {
    fn about(&self) -> (&'static str, &'static str, &'static str, (u32, u32), (u32, u32)) {
        ("clock", "mist-clock", "Zegar", (640, 540), (520, 500))
    }
    fn grabbable(&self, p: (f32, f32)) -> bool {
        p.1 < chrome::TOP && self.hits.at(p).is_none()
    }
    fn paint(&mut self, c: &mut Canvas, t: &mut Text) {
        self.hits.clear();
        // everything below is laid out from `x0`, `w` wide
        let x0 = chrome::PAD - 14.0;
        let (w, h) = (c.w() - 2.0 * x0, c.h());
        let accent = chrome::acc();
        let ptr = self.ptr;
        let row = Style::ui(14.0, 500.0);
        match self.tab {
            0 => {
                let utc = crate::data::now();
                let here = crate::data::local(utc).tm_gmtoff / 60;
                let top = TOP;
                for (i, (name, _, off)) in self.cities.iter().enumerate() {
                    let y = top + i as f32 * ROW - self.scroll;
                    // only whole rows: nothing to clip under the city field
                    if y < top - 1.0 || y + ROW > h - 8.0 {
                        continue;
                    }
                    chrome::hair(c, chrome::PAD, y + ROW, w - 28.0);
                    c.text(t, x0 + 14.0, y + ROW / 2.0 - 10.0, name, &Style::ui(18.0, 600.0).verbatim(), fg());
                    let d = off - here;
                    let diff = format!("{}{} h{}", if d < 0 { "−" } else { "+" }, d.abs() / 60, if d % 60 != 0 { format!(" {} min", d.abs() % 60) } else { String::new() });
                    c.text(t, x0 + 14.0, y + ROW / 2.0 + 14.0, &diff, &Style::ui(12.5, 450.0).verbatim(), dim());
                    let s = (utc + off * 60).rem_euclid(86400);
                    let time = format!("{:02}:{:02}", s / 3600, s / 60 % 60);
                    let st = Style::ui(48.0, 200.0).tnum().verbatim();
                    let tw = t.width(&time, &st);
                    c.text(t, x0 + w - 58.0 - tw, y + ROW / 2.0, &time, &st, fg());
                    self.hits.icon(c, t, ptr, x0 + w - 46.0, y + 23.0, "x", Hit::Remove(i));
                }
                let fx = x0 + w - 14.0 - 38.0 - 208.0;
                c.rrect(fx, 76.0, 196.0, 34.0, 17.0, fill(if self.city_focus { 0.12 } else { 0.06 }));
                self.city.paint(c, t, fx + 14.0, 76.0, 172.0, 34.0, &Style::ui(13.0, 450.0).verbatim(), fg(), &crate::i18n::tr("Miasto"), self.city_focus, false);
                self.hits.add(fx, 76.0, 196.0, 34.0, Hit::City);
                let r = chrome::fab(c, t, ptr, x0 + w - 33.0, 93.0, "plus");
                self.hits.add(r[0], r[1], r[2], r[3], Hit::AddCity);
                if self.bad_city {
                    c.text(t, x0 + 18.0, h - 22.0, "Nie znam takiego miasta", &row, mini::red());
                }
            }
            1 => {
                big(c, t, x0, w, TOP + 50.0, &span(self.elapsed()), 60.0);
                let bw = (w - 44.0) / 2.0;
                let running = self.run_since.is_some();
                self.hits.button(c, t, ptr, [x0 + 14.0, TOP + 120.0, bw, 40.0], if running { "Okrążenie" } else { "Wyzeruj" }, fill(0.10), Hit::LapReset);
                self.hits.button(c, t, ptr, [x0 + 30.0 + bw, TOP + 120.0, bw, 40.0], if running { "Zatrzymaj" } else { "Start" }, if running { mini::red().alpha(0.7) } else { accent }, Hit::StartStop);
                let num = Style::ui(14.0, 450.0).tnum().verbatim();
                for (i, lap) in self.laps.iter().enumerate() {
                    let y = TOP + 184.0 + i as f32 * 32.0;
                    chrome::hair(c, chrome::PAD, y + 26.0, w - 28.0);
                    if y > h - 20.0 {
                        break;
                    }
                    c.text(t, x0 + 30.0, y + 10.0, &format!("#{}", self.laps.len() - i), &num, dim());
                    let s = span(*lap);
                    let tw = t.width(&s, &num);
                    c.text(t, x0 + w - 30.0 - tw, y + 10.0, &s, &num, fg());
                }
            }
            2 => {
                let left = self.left();
                let shown = if left > 0 { left } else { self.minutes as i64 * 60 };
                let s = if shown >= 3600 { format!("{}:{:02}:{:02}", shown / 3600, shown / 60 % 60, shown % 60) } else { format!("{:02}:{:02}", shown / 60, shown % 60) };
                big(c, t, x0, w, TOP + 80.0, &s, 68.0);
                if left == 0 {
                    for (i, (label, d)) in [("−5", -5), ("−1", -1), ("+1", 1), ("+5", 5)].iter().enumerate() {
                        let bw = (w - 28.0 - 24.0) / 4.0;
                        self.hits.button(c, t, ptr, [x0 + 14.0 + i as f32 * (bw + 8.0), TOP + 150.0, bw, 36.0], label, fill(0.08), Hit::Minutes(*d));
                    }
                    for (i, m) in [1u32, 5, 10, 25].iter().enumerate() {
                        let bw = (w - 28.0 - 24.0) / 4.0;
                        self.hits.button(c, t, ptr, [x0 + 14.0 + i as f32 * (bw + 8.0), TOP + 196.0, bw, 36.0], &format!("{m} min"), fill(0.08), Hit::Preset(*m));
                    }
                }
                self.hits.button(c, t, ptr, [x0 + w / 2.0 - 90.0, TOP + 256.0, 180.0, 44.0], if left > 0 { "Zatrzymaj" } else { "Start" }, if left > 0 { mini::red().alpha(0.7) } else { accent }, Hit::Timer);
                let note = if self.error { "Nie udało się ustawić (systemd --user)" } else { "Zadzwoni także po zamknięciu okna" };
                let st = Style::ui(12.0, 450.0);
                let tw = t.width(note, &st);
                c.text(t, x0 + (w - tw) / 2.0, TOP + 320.0, note, &st, if self.error { mini::red() } else { dim() });
            }
            _ => {
                // hour and minute steppers
                let num = Style::ui(38.0, 300.0).tnum().verbatim();
                for (x, value, up, down) in [(x0 + 50.0, self.hour, Hit::Hour(1), Hit::Hour(-1)), (x0 + 140.0, self.minute, Hit::Minute(5), Hit::Minute(-1))] {
                    self.hits.button(c, t, ptr, [x, TOP + 6.0, 56.0, 26.0], "+", fill(0.08), up);
                    c.text(t, x + 6.0, TOP + 58.0, &format!("{value:02}"), &num, fg());
                    self.hits.button(c, t, ptr, [x, TOP + 84.0, 56.0, 26.0], "−", fill(0.08), down);
                }
                c.text(t, x0 + 118.0, TOP + 56.0, ":", &num, fg());
                self.hits.button(c, t, ptr, [x0 + w - 160.0, TOP + 20.0, 146.0, 34.0], REPEATS[self.repeat].0, fill(0.10), Hit::Repeat);
                self.hits.button(c, t, ptr, [x0 + w - 160.0, TOP + 62.0, 146.0, 34.0], "Dodaj alarm", accent, Hit::AddAlarm);
                for (i, a) in self.alarms.iter().enumerate() {
                    let y = TOP + 128.0 + i as f32 * ROW - self.scroll;
                    if y < TOP + 120.0 || y > h - 20.0 {
                        continue;
                    }
                    chrome::hair(c, chrome::PAD, y + ROW, w - 28.0);
                    c.text(t, x0 + 14.0, y + ROW / 2.0, &format!("{:02}:{:02}", a.hour, a.minute), &Style::ui(40.0, 200.0).tnum().verbatim(), if a.on { fg() } else { dim() });
                    c.text(t, x0 + 150.0, y + ROW / 2.0, REPEATS[a.repeat].0, &Style::ui(12.0, 450.0), dim());
                    let (sx, sy) = (x0 + w - 100.0, y + 26.0);
                    c.rrect(sx, sy, 42.0, 24.0, 12.0, if a.on { crate::theme::GREEN } else { fill(0.18) });
                    c.rrect(sx + if a.on { 20.0 } else { 2.0 }, sy + 2.0, 20.0, 20.0, 10.0, fg());
                    self.hits.add(sx, sy, 42.0, 24.0, Hit::Toggle(i));
                    self.hits.icon(c, t, ptr, x0 + w - 46.0, y + 23.0, "trash", Hit::Delete(i));
                }
                if self.error {
                    c.text(t, x0 + 18.0, h - 22.0, "Nie udało się ustawić (systemd --user)", &row, mini::red());
                }
            }
        }
        chrome::heading(c, t, chrome::PAD, 93.0, TABS[self.tab]);
        for (i, r) in chrome::segments(c, t, ptr, &TABS, self.tab).into_iter().enumerate() {
            self.hits.add(r[0], r[1], r[2], r[3], Hit::Tab(i));
        }
    }
    fn event(&mut self, ev: Ev, cx: &mut Cx) -> bool {
        match ev {
            Ev::Motion(x, y) => {
                let before = self.hits.at(self.ptr);
                self.ptr = (x, y);
                before != self.hits.at(self.ptr)
            }
            Ev::Press(x, y, LEFT, _) => {
                let hit = self.hits.at((x, y));
                self.city_focus = hit == Some(Hit::City);
                if let Some(h) = hit {
                    self.act(h);
                }
                true
            }
            Ev::Scroll(_, _, dy) => {
                let rows = if self.tab == 0 { self.cities.len() } else { self.alarms.len() };
                self.scroll = (self.scroll + dy).clamp(0.0, (rows as f32 * ROW - 200.0).max(0.0));
                true
            }
            Ev::Key(k, s) => {
                if self.tab == 0 && self.city_focus {
                    match k {
                        Keysym::Return | Keysym::KP_Enter => self.add_city(),
                        Keysym::Escape => self.city_focus = false,
                        _ => {
                            self.city.key(k, s.as_deref(), cx.mods.ctrl, cx.mods.shift);
                            self.bad_city = false;
                        }
                    }
                } else if self.tab == 1 && k == Keysym::space {
                    self.act(Hit::StartStop);
                }
                true
            }
            _ => false,
        }
    }
    fn tick(&mut self) -> (bool, Option<Instant>) {
        // only the shown tab's time moves
        let every = match self.tab {
            0 => Some(Duration::from_secs(1)),
            1 if self.run_since.is_some() => Some(Duration::from_millis(100)),
            2 if self.left() > 0 => Some(Duration::from_millis(500)),
            _ => None,
        };
        (every.is_some(), every.map(|d| Instant::now() + d))
    }
}

pub fn run(args: &[String]) -> i32 {
    if args.first().map(String::as_str) == Some("--png") {
        let Some(out) = args.get(1) else { return 2 };
        let mut c = Clock::new();
        c.tab = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(0);
        return mini::png(c, out);
    }
    mini::run(Clock::new(), args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alarm_units() {
        for repeat in 0..REPEATS.len() {
            let a = Alarm { id: 3, hour: 6, minute: 5, repeat, on: true };
            let (service, timer) = units(&a);
            assert_eq!(parse_timer(3, &timer, true), Some(a));
            assert_eq!(service.contains("disable --now mist-alarm-3.timer"), repeat == 0);
        }
        assert!(units(&Alarm { id: 1, hour: 23, minute: 59, repeat: 2, on: true }).1.contains("OnCalendar=Mon..Fri 23:59:00"));
        assert_eq!(span(Duration::from_millis(3_725_450)), "1:02:05.4");
    }
}
