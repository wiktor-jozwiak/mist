// Fuzz the pure text helpers that see untrusted input (notification text, URIs, typed queries).
// A panic here is a crash of the whole shell (release builds abort on panic).
use std::panic::{catch_unwind, AssertUnwindSafe};

const PIECES: &[&str] = &[
    "a", "Z", "0", "7", "15", " ", "\n", "\t", ".", ",", ":", ";", "/", "~", "%", "%4", "%zz", "%C5%BC", "#", "&", "&amp;", "&#", "&#x1F600;", "&#99999999;",
    "<", ">", "<b>", "</b>", "<br>", "<a href=\"x\">", "(", ")", "[", "]", "{", "}", "{}", "\"", "'", "`", "http://", "https://", "www.", "file://", "localhost",
    "ż", "ó", "ł", "Ł", "ą", "İ", "ß", "😀", "\u{0301}", "\u{200b}", "\u{feff}", "€", "zł", "°C", "km", "k", "m", "g", "t", ">", "-", "+", "*", "^", "=", "!", "?",
    "za ", "jutro ", "o ", "pon ", "12:30", "25:99", "-1", "1e309", "NaN", "\0", "\u{7f}", "\r", "»", "”", "kopia", ".tar.gz", " (", "pl)", "mp3.pm",
];

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn text(&mut self) -> String {
        let n = (self.next() % 14) as usize;
        (0..n).map(|_| PIECES[(self.next() % PIECES.len() as u64) as usize]).collect()
    }
}

fn run(name: &str, f: &dyn Fn(&str)) -> Option<String> {
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ name.len() as u64);
    let n: usize = std::env::var("MIST_FUZZ_N").ok().and_then(|v| v.parse().ok()).unwrap_or(40_000);
    for _ in 0..n {
        let s = r.text();
        if catch_unwind(AssertUnwindSafe(|| f(&s))).is_err() {
            return Some(format!("{name}: {s:?}"));
        }
    }
    None
}

#[test]
fn text_helpers_never_panic() {
    std::panic::set_hook(Box::new(|_| {}));
    let td = crate::calendar::day(2026, 10, 17);
    let cases: Vec<(&str, Box<dyn Fn(&str)>)> = vec![
        ("extract_links", Box::new(|s| drop(crate::island::extract_links(s)))),
        ("extract_codes", Box::new(|s| drop(crate::island::extract_codes(s, &crate::island::extract_links(s))))),
        ("strip_tags", Box::new(|s| drop(crate::island::strip_tags(s)))),
        ("unescape_html", Box::new(|s| drop(crate::island::unescape_html(s)))),
        ("parse_phone_message", Box::new(|s| drop(crate::island::parse_phone_message(s, s)))),
        ("parse_phone_message2", Box::new(|s| drop(crate::island::parse_phone_message("", s)))),
        ("notifcenter::clean", Box::new(|s| drop(crate::notifcenter::clean(s)))),
        ("uri_to_path", Box::new(|s| drop(crate::appwin::uri_to_path(s)))),
        ("path_to_uri", Box::new(|s| drop(crate::appwin::path_to_uri(s)))),
        ("url_decode", Box::new(|s| drop(crate::start::url_decode(s)))),
        ("url_enc", Box::new(|s| drop(crate::start::url_enc(s)))),
        ("iso_ms", Box::new(|s| drop(crate::start::iso_ms(s)))),
        ("quick_event", Box::new(move |s| drop(crate::start::quick_event(s, crate::calendar::day(td.y, td.m, td.d), (20, 0))))),
        ("digits9", Box::new(|s| drop(crate::phone::digits9(s)))),
        ("units", Box::new(|s| drop(crate::quick::units(s)))),
        ("currency", Box::new(|s| drop(crate::quick::currency(s, None)))),
        ("time_zone", Box::new(|s| drop(crate::quick::time_zone(s)))),
        ("calc", Box::new(|s| drop(crate::spotlight::calc(s)))),
        ("norm", Box::new(|s| drop(crate::spotlight::norm(s)))),
        ("Query::parse", Box::new(|s| drop(crate::files::smart::Query::parse(s)))),
        ("fold", Box::new(|s| drop(crate::files::smart::fold(s)))),
        ("parse_size", Box::new(|s| drop(crate::files::smart::parse_size(s)))),
        ("fs::base/parent/ext", Box::new(|s| drop((crate::files::fs::base(s), crate::files::fs::parent(s), crate::files::fs::ext(s))))),
        ("free_name", Box::new(|s| drop(crate::files::fs::free_name(&[s.to_string()], s, true, false)))),
        ("player::pretty", Box::new(|s| drop(crate::player::pretty(s)))),
        ("split_name", Box::new(|s| drop(crate::player::split_name(s)))),
        ("clean_title", Box::new(|s| drop(crate::player::clean_title(s)))),
        ("hhmm/mins", Box::new(|s| drop((crate::wxcard::hhmm(s), crate::wxcard::mins(s))))),
        ("key_name", Box::new(|s| drop(crate::sysset::pages::key_name(s)))),
        ("tr", Box::new(|s| drop(crate::i18n::tr(s).len()))),
    ];
    let bad: Vec<String> = cases.iter().filter_map(|(n, f)| run(n, f.as_ref())).collect();
    let _ = std::panic::take_hook();
    assert!(bad.is_empty(), "panics:\n{}", bad.join("\n"));
}

// deep input to the recursive-descent calculator must not blow the stack (a stack overflow is not catchable)
#[test]
fn calc_deep_input() {
    for s in ["(".repeat(200_000) + "1+1", "-".repeat(200_000) + "1+1", "2^".repeat(100_000) + "2"] {
        let r = std::thread::Builder::new().stack_size(256 << 10).spawn(move || crate::spotlight::calc(&s)).unwrap().join();
        assert!(r.is_ok());
    }
}
