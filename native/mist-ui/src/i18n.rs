// UI language. Strings are written in Polish in the source (like gettext msgids); Text::shape translates what
// it draws, so every surface follows without touching its code. Table: native/assets/i18n.tsv, one row per
// source string, one column per language; `{}` / `{name}` in a key matches any text (numbers, names) and is
// put back in order. Lookup, on a shape-cache miss only: whole string, template, " · " segments, dates.
// Language: ~/.config/mist/settings.json {"lang": "auto"|"pl"|"en"|"de"|"es"|"fr"}, MIST_LANG overrides; auto
// follows $LANG and falls back to English.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock, RwLock};

pub const LANGS: [(&str, &str); 5] = [("pl", "Polski"), ("en", "English"), ("de", "Deutsch"), ("es", "Español"), ("fr", "Français")];
const PL_JSON: &str = include_str!("../../assets/i18n/pl.json");
const EN_JSON: &str = include_str!("../../assets/i18n/en.json");
const DE_JSON: &str = include_str!("../../assets/i18n/de.json");
const ES_JSON: &str = include_str!("../../assets/i18n/es.json");
const FR_JSON: &str = include_str!("../../assets/i18n/fr.json");

struct Table {
    exact: HashMap<&'static str, &'static str>,
    // (literal parts between the wildcards, translation template); longest keys first
    tpl: Vec<(Vec<&'static str>, &'static str)>,
}

static CUR: RwLock<Option<(&'static str, &'static Table)>> = RwLock::new(None);
static GEN: AtomicU32 = AtomicU32::new(0);

fn settings_path() -> String {
    format!("{}/.config/mist/settings.json", std::env::var("HOME").unwrap_or_default())
}

// the setting as saved ("auto" when unset)
pub fn setting() -> String {
    std::fs::read_to_string(settings_path()).ok().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v["lang"].as_str().map(String::from)).unwrap_or_else(|| "auto".into())
}

fn resolve(want: &str) -> &'static str {
    let want = if want == "auto" || want.is_empty() {
        std::env::var("LANG").unwrap_or_default().chars().take(2).collect::<String>()
    } else {
        want.to_string()
    };
    LANGS.iter().find(|l| l.0 == want).map(|l| l.0).unwrap_or("en")
}

fn wild(s: &str) -> Vec<&str> {
    // "{} min temu" -> ["", " min temu"]; "{d} d {h} godz." -> ["", " d ", " godz."]
    let mut parts = Vec::new();
    let mut rest = s;
    while let Some(a) = rest.find('{') {
        let Some(b) = rest[a..].find('}') else { break };
        parts.push(&rest[..a]);
        rest = &rest[a + b + 1..];
    }
    parts.push(rest);
    parts
}

fn load(lang: &'static str) -> &'static Table {
    static TABLES: OnceLock<RwLock<HashMap<&'static str, &'static Table>>> = OnceLock::new();
    let tables = TABLES.get_or_init(|| RwLock::new(HashMap::new()));
    if let Some(t) = tables.read().unwrap().get(lang) {
        return t;
    }

    let pl_cats: HashMap<&'static str, HashMap<&'static str, &'static str>> =
        serde_json::from_str(PL_JSON).unwrap_or_default();

    let raw = match lang {
        "en" => EN_JSON,
        "de" => DE_JSON,
        "es" => ES_JSON,
        "fr" => FR_JSON,
        _ => PL_JSON,
    };
    let lang_cats: HashMap<&'static str, HashMap<&'static str, &'static str>> =
        serde_json::from_str(raw).unwrap_or_default();

    let mut exact: HashMap<&'static str, &'static str> = HashMap::new();
    let mut tpl: Vec<(Vec<&'static str>, &'static str)> = Vec::new();

    for (cat, entries) in &lang_cats {
        for (k, &v) in entries {
            if k.is_empty() || v.is_empty() {
                continue;
            }
            let full_key: &'static str = Box::leak(format!("{cat}.{k}").into_boxed_str());
            exact.insert(full_key, v);

            let pl_val = pl_cats.get(cat).and_then(|m| m.get(k)).copied().unwrap_or(v);
            if lang != "pl" {
                if pl_val.contains('{') {
                    tpl.push((wild(pl_val), v));
                } else {
                    exact.insert(pl_val, v);
                }
            } else {
                exact.insert(pl_val, v);
            }
        }
    }

    // Optional user overrides from ~/.config/mist/i18n/<lang>.json
    let user_path = format!("{}/.config/mist/i18n/{}.json", std::env::var("HOME").unwrap_or_default(), lang);
    if let Ok(user_str) = std::fs::read_to_string(&user_path) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&user_str) {
            if let Some(obj) = val.as_object() {
                for (cat_or_key, sub_val) in obj {
                    if let Some(str_val) = sub_val.as_str() {
                        let k_static: &'static str = Box::leak(cat_or_key.clone().into_boxed_str());
                        let v_static: &'static str = Box::leak(str_val.to_string().into_boxed_str());
                        if k_static.contains('{') {
                            tpl.push((wild(k_static), v_static));
                        } else {
                            exact.insert(k_static, v_static);
                        }
                    } else if let Some(sub_obj) = sub_val.as_object() {
                        for (sub_k, str_val) in sub_obj {
                            if let Some(v_str) = str_val.as_str() {
                                let full_key: &'static str = Box::leak(format!("{cat_or_key}.{sub_k}").into_boxed_str());
                                let v_static: &'static str = Box::leak(v_str.to_string().into_boxed_str());
                                if full_key.contains('{') {
                                    tpl.push((wild(full_key), v_static));
                                } else {
                                    exact.insert(full_key, v_static);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    tpl.sort_by_key(|t| std::cmp::Reverse(t.0.iter().map(|p| p.len()).sum::<usize>()));
    let t: &'static Table = Box::leak(Box::new(Table { exact, tpl }));
    tables.write().unwrap().insert(lang, t);
    t
}

// the UI language's code ("pl", "en", ...)
pub fn lang() -> &'static str {
    current().0
}

// the decimal point of the UI language: a comma in Polish, German, Spanish and French, a dot in English
pub fn dec_sep() -> &'static str {
    if lang() == "en" { "." } else { "," }
}

fn current() -> (&'static str, &'static Table) {
    if let Some(c) = *CUR.read().unwrap() {
        return c;
    }
    let lang = resolve(&std::env::var("MIST_LANG").unwrap_or_else(|_| setting()));
    let c = (lang, load(lang));
    *CUR.write().unwrap() = Some(c);
    c
}

// bumped on a language change: Text drops its shaped cache
pub fn generation() -> u32 {
    GEN.load(Ordering::Relaxed)
}

// the saved setting again (another process, Mist Settings, changed it)
pub fn reload() {
    // MIST_LANG still wins (offscreen renders, tests): only the saved setting can have changed
    let lang = resolve(&std::env::var("MIST_LANG").unwrap_or_else(|_| setting()));
    if CUR.read().unwrap().map(|c| c.0) != Some(lang) {
        *CUR.write().unwrap() = Some((lang, load(lang)));
        GEN.fetch_add(1, Ordering::Relaxed);
    }
}

// save and apply ("auto" or a code from LANGS)
pub fn set(code: &str) {
    let path = settings_path();
    let mut v: serde_json::Value = std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(serde_json::json!({}));
    v["lang"] = serde_json::json!(code);
    let tmp = format!("{path}.tmp");
    if std::fs::write(&tmp, v.to_string()).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
    let lang = resolve(code);
    *CUR.write().unwrap() = Some((lang, load(lang)));
    GEN.fetch_add(1, Ordering::Relaxed);
}

// the captured texts when `s` fits the key's literal parts (the first part a prefix, the last a suffix)
fn capture<'a>(parts: &[&str], s: &'a str) -> Option<Vec<&'a str>> {
    let rest = s.strip_prefix(parts[0])?;
    let mut caps = Vec::new();
    let mut rest = rest;
    for (i, p) in parts.iter().enumerate().skip(1) {
        let last = i == parts.len() - 1;
        let at = if last {
            if !rest.ends_with(p) || rest.len() < p.len() { return None; }
            rest.len() - p.len()
        } else if p.is_empty() {
            return None; // two wildcards in a row: ambiguous
        } else {
            rest.find(p)?
        };
        if at == 0 {
            return None; // a wildcard matches at least one character
        }
        caps.push(&rest[..at]);
        rest = &rest[at + p.len()..];
    }
    if !parts.iter().any(|p| p.contains(" · ")) && caps.iter().any(|c| c.contains(" · ") || c.starts_with("· ")) {
        return None;
    }
    Some(caps)
}

fn fill(tpl: &str, caps: &[&str]) -> String {
    let mut out = String::with_capacity(tpl.len() + 16);
    let mut rest = tpl;
    let mut i = 0;
    while let Some(a) = rest.find('{') {
        let Some(b) = rest[a..].find('}') else { break };
        out.push_str(&rest[..a]);
        out.push_str(caps.get(i).copied().unwrap_or(""));
        i += 1;
        rest = &rest[a + b + 1..];
    }
    out.push_str(rest);
    out
}

fn one(t: &Table, s: &str) -> Option<String> {
    one_depth(t, s, 0)
}

fn one_depth(t: &Table, s: &str, depth: usize) -> Option<String> {
    if let Some(v) = t.exact.get(s) {
        return Some(v.to_string());
    }
    // headings drawn in capitals ("GOTOWOŚĆ", "TYDZIEŃ 42"): the key is the capitalised or lowercase form
    if s.chars().any(|c| c.is_lowercase()) == false && s.chars().any(|c| c.is_uppercase()) {
        let low = s.to_lowercase();
        let mut cs = low.chars();
        let cap: String = cs.next().map(|f| f.to_uppercase().chain(cs).collect()).unwrap_or_default();
        if let Some(v) = t.exact.get(cap.as_str()).or_else(|| t.exact.get(low.as_str())) {
            return Some(v.to_uppercase());
        }
        for (parts, v) in &t.tpl {
            if parts.iter().all(|p| p.is_empty()) {
                continue;
            }
            if let Some(caps) = capture(parts, &cap).or_else(|| capture(parts, &low)) {
                let caps: Vec<String> = if depth < 2 {
                    caps.iter().map(|c| one_depth(t, c, depth + 1).unwrap_or_else(|| c.to_string())).collect()
                } else {
                    caps.iter().map(|c| t.exact.get(c).map(|x| x.to_string()).unwrap_or_else(|| c.to_string())).collect()
                };
                return Some(fill(v, &caps.iter().map(|c| c.as_str()).collect::<Vec<_>>()).to_uppercase());
            }
        }
    }
    // lowercase words whose table key is capitalised ("pochmurno" -> "Pochmurno" -> "cloudy")
    let mut cs = s.chars();
    if let Some(first) = cs.next().filter(|c| c.is_lowercase()) {
        let cap: String = first.to_uppercase().chain(cs).collect();
        if let Some(v) = t.exact.get(cap.as_str()) {
            let mut v_cs = v.chars();
            let v_low: String = v_cs.next().map(|f| f.to_lowercase().chain(v_cs).collect()).unwrap_or_default();
            return Some(v_low);
        }
    }
    for (parts, v) in &t.tpl {
        if parts.iter().all(|p| p.is_empty()) {
            continue;
        }
        if let Some(caps) = capture(parts, s) {
            // a template that is only a connector ("{} z {}", "{} w {}") matches any sentence with that word in it:
            // only numbers or known words around it ("3 z 5"), never free text ("Spotkanie z Olą" stays)
            if parts.iter().map(|p| p.chars().filter(|c| c.is_alphabetic()).count()).sum::<usize>() <= 2
                && !caps.iter().all(|c| c.chars().any(|x| x.is_ascii_digit()) || one_depth(t, c, depth + 1).is_some())
            {
                continue;
            }
            // captured texts may be words of their own ("{} dni temu" with "pon")
            let caps: Vec<String> = if depth < 2 {
                caps.iter().map(|c| one_depth(t, c, depth + 1).unwrap_or_else(|| c.to_string())).collect()
            } else {
                caps.iter().map(|c| t.exact.get(c).map(|x| x.to_string()).unwrap_or_else(|| c.to_string())).collect()
            };
            return Some(fill(v, &caps.iter().map(|c| c.as_str()).collect::<Vec<_>>()));
        }
    }
    None
}

// "Piątek, 16 października" and the like: day / month words, numbers and punctuation only
fn date(t: &Table, lang: &str, s: &str) -> Option<String> {
    if !s.chars().any(|c| c.is_ascii_digit()) || s.len() > 48 {
        return None;
    }
    let mut out = String::new();
    let mut hit = false;
    for tok in s.split_inclusive(|c: char| !c.is_alphanumeric()) {
        let w = tok.trim_end_matches(|c: char| !c.is_alphanumeric());
        let tail = &tok[w.len()..];
        if w.chars().all(|c| c.is_ascii_digit()) {
            out.push_str(tok);
            continue;
        }
        let v = t.exact.get(w)?;
        hit = true;
        out.push_str(v);
        out.push_str(tail);
    }
    if !hit {
        return None;
    }
    // "16 Oktober" -> "16. Oktober" (de); es keeps "16 de octubre" from the table
    if lang == "de" {
        let mut r = String::new();
        let ch: Vec<char> = out.chars().collect();
        for (i, c) in ch.iter().enumerate() {
            r.push(*c);
            if c.is_ascii_digit() && ch.get(i + 1) == Some(&' ') && ch.get(i + 2).map(|n| n.is_uppercase()).unwrap_or(false) {
                r.push('.');
            }
        }
        out = r;
    }
    Some(out)
}

// One-letter weekday initials, Sunday first (tm_wday). Single letters are too ambiguous for the table, so each
// language lists its own; a language without a list takes the first letter of its short day names.
const DAY_INITIALS: [(&str, [&str; 7]); 5] = [
    ("pl", ["N", "P", "W", "Ś", "C", "P", "S"]),
    ("en", ["S", "M", "T", "W", "T", "F", "S"]),
    ("de", ["S", "M", "D", "M", "D", "F", "S"]),
    ("es", ["D", "L", "M", "X", "J", "V", "S"]), // X: miércoles, as Spanish calendars write it
    ("fr", ["D", "L", "M", "M", "J", "V", "S"]),
];

fn day_initial_in(lang: &str, t: &Table, wd: usize) -> String {
    let wd = wd % 7;
    if let Some((_, l)) = DAY_INITIALS.iter().find(|(c, _)| *c == lang) {
        return l[wd].to_string();
    }
    // data::DAYS_SHORT (mist-comp shares this file, without data.rs)
    let short = ["nd", "pon", "wt", "śr", "czw", "pt", "sob"][wd];
    let name = if lang == "pl" { None } else { one(t, short) }.unwrap_or_else(|| short.to_string());
    name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default()
}

// the weekday's initial in the UI language (0 = Sunday)
pub fn day_initial(wd: usize) -> String {
    let (lang, t) = current();
    day_initial_in(lang, t, wd)
}

// what to draw for `s`
pub fn tr(s: &str) -> std::borrow::Cow<'_, str> {
    if s.len() < 2 || !s.chars().any(|c| c.is_alphabetic()) {
        return s.into();
    }
    let (lang, t) = current();
    if let Some(v) = one(t, s) {
        return v.into();
    }
    if lang == "pl" {
        return s.into();
    }
    if s.contains(" · ") {
        let segs: Vec<String> = s.split(" · ").map(|x| one(t, x).or_else(|| date(t, lang, x)).unwrap_or_else(|| x.to_string())).collect();
        return segs.join(" · ").into();
    }
    if let Some(v) = date(t, lang, s) {
        return v.into();
    }
    // a numbered one ("Pulpit 3", "Pulpit 1–6"): the words translated, the number kept
    if let Some((head, tail)) = s.rsplit_once(' ').filter(|(_, n)| n.starts_with(|c: char| c.is_ascii_digit())) {
        if let Some(h) = one(t, head) {
            return format!("{h} {tail}").into();
        }
    }
    miss(s);
    s.into()
}

// MIST_I18N_MISS=file: every string drawn without a translation is appended there (finding Polish left over)
fn miss(s: &str) {
    static OUT: std::sync::OnceLock<Option<Mutex<std::fs::File>>> = std::sync::OnceLock::new();
    let out = OUT.get_or_init(|| {
        let p = std::env::var("MIST_I18N_MISS").ok().filter(|p| !p.is_empty())?;
        std::fs::OpenOptions::new().create(true).append(true).open(p).ok().map(Mutex::new)
    });
    if let Some(f) = out {
        use std::io::Write;
        let _ = writeln!(f.lock().unwrap(), "{s}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // the tables are borrowed from the JSON text: one escaped character (\n, \") empties the whole language
    #[test]
    fn tables_parse() {
        for raw in [PL_JSON, EN_JSON, DE_JSON, ES_JSON, FR_JSON] {
            let t: Result<HashMap<&str, HashMap<&str, &str>>, _> = serde_json::from_str(raw);
            assert!(t.map_err(|e| e.to_string()).is_ok_and(|t| !t.is_empty()));
        }
    }

    #[test]
    fn day_initials() {
        for (lang, l) in DAY_INITIALS {
            assert!(LANGS.iter().any(|x| x.0 == lang), "{lang}");
            let got: Vec<String> = (0..7).map(|wd| day_initial_in(lang, load(lang), wd)).collect();
            assert_eq!(got, l, "{lang}");
        }
        // every language has initials, listed or taken from its short day names
        for (lang, _) in LANGS {
            assert!((0..7).all(|wd| day_initial_in(lang, load(lang), wd).chars().count() == 1), "{lang}");
        }
    }

    // strings that reached the screen untranslated until 2026-11-12 (Mist Player's help and statistics, the
    // desktop cards' headers, the configuration error notice)
    #[test]
    fn late_strings() {
        for s in ["Ścieżka audio", "Napisy: następne / ukryj", "Otwórz plik (też napisy)", "Pominięte klatki", "Przepływność",
            "Dodano napisy (kilka plików)", "sprzętowy (nvdec)", "mpv_create nie działa", "EGL: brak wyświetlacza", "działa 3 d",
            "1 wydarzenie dziś", "3 wydarzenia dziś", "7 wydarzeń dziś", "Błędy konfiguracji mist-comp (2)",
            "Przenieś po cichu na pulpit: następny", "Kolejka / informacje", "Zrzut klatki", "Wolniej / szybciej  (×½ / ×2)"] {
            for (lang, _) in LANGS {
                if lang != "pl" {
                    assert_ne!(with(lang, s), s, "{lang}");
                }
            }
        }
        assert_eq!(with("en", "sprzętowy (nvdec)"), "hardware (nvdec)");
        assert_eq!(with("en", "7 wydarzeń dziś"), "7 events today");
        assert_eq!(with("en", "Napisy −0,1 s / +0,1 s"), "Subtitles −0.1 s / +0.1 s");
        assert_eq!(with("en", "pole theme: nieznana wartość nrod · użyto ustawień domyślnych"), "field theme: unknown value nrod · defaults are used");
    }

    fn with(lang: &'static str, s: &str) -> String {
        *CUR.write().unwrap() = Some((lang, load(lang)));
        tr(s).into_owned()
    }
    #[test]
    fn translates() {
        // Polish source strings (msgid style)
        assert_eq!(with("en", "Nie przeszkadzać"), "Do not disturb");
        assert_eq!(with("en", "5 min temu"), "5 min ago");
        // Semantic identifier keys
        assert_eq!(with("en", "common.cancel"), "Cancel");
        assert_eq!(with("pl", "common.cancel"), "Anuluj");
        assert_eq!(with("de", "common.cancel"), "Abbrechen");
        assert_eq!(with("es", "common.cancel"), "Cancelar");
        assert_eq!(with("fr", "common.cancel"), "Annuler");
        assert_eq!(with("en", "control_center.do_not_disturb"), "Do not disturb");
        assert_eq!(with("pl", "control_center.do_not_disturb"), "Nie przeszkadzać");
        // composite strings: templates, segments split at " · ", headings in capitals
        assert_eq!(with("en", "3 wydarzenia przed tobą"), "3 events ahead");
        assert_eq!(with("en", "wolny dzień · następne jutro"), "free day · next tomorrow");
        assert_eq!(with("en", "jutro · święto"), "tomorrow · holiday");
        assert_eq!(with("en", "pojutrze · święto"), "in 2 days · holiday");
        assert_eq!(with("de", "NAJBLIŻSZE"), "DEMNÄCHST");
        assert_eq!(with("en", "Bez większych opadów · porywy do 40 km/h"), "No significant rain · gusts up to 40 km/h");
        assert_eq!(with("en", "3 d 4 godz."), "3 d 4 h");
        assert_eq!(with("en", "Połączono · 80%"), "Connected · 80%");
        // a connector-only template ("{} z {}") translates numbers, never free text from an app
        assert_eq!(with("en", "3 z 5"), "3 of 5");
        assert_eq!(with("en", "Spotkanie z Olą w biurze"), "Spotkanie z Olą w biurze");
        assert_eq!(with("en", "Piątek, 16 października"), "Friday, 16 October");
        assert_eq!(with("de", "Piątek, 16 października"), "Freitag, 16. Oktober");
        assert_eq!(with("es", "Piątek, 16 października"), "Viernes, 16 de octubre");
        assert_eq!(with("fr", "Piątek, 16 października"), "Vendredi, 16 octobre");
        assert_eq!(with("en", "Firefox"), "Firefox");
        assert_eq!(with("en", "PON"), "MON");
        assert_eq!(with("de", "Wydmy"), "Dünen");
        assert_eq!(with("pl", "Nie przeszkadzać"), "Nie przeszkadzać");
        assert_eq!(with("en", "TYDZIEŃ 42"), "WEEK 42");
        assert_eq!(with("de", "TYDZIEŃ 42"), "WOCHE 42");
        assert_eq!(with("en", "poprzedni 8,1 km"), "previous 8,1 km");
        assert_eq!(with("en", "umiarkowana"), "moderate");
        assert_eq!(with("en", "Odpoczynek"), "Rest");
        assert_eq!(with("en", "Ostatni bieg 0,8 km · 2 dni temu"), "Last run 0,8 km · 2 days ago");
        assert_eq!(with("en", "Pochmurno"), "Cloudy");
        assert_eq!(with("en", "pochmurno"), "cloudy");
        assert_eq!(with("en", "Jutro 9°/3° · pochmurno, 5° chłodniej"), "Tomorrow 9°/3° · cloudy, 5° cooler");
    }
    // every literal passed to tr("…") in mist-ui and mist-comp has a row (a typo or a new string without one
    // stays Polish in every other language)
    // the training plan comes from mistd in Polish
    #[test]
    fn training_plan_is_translated() {
        let t = load("en");
        for (pl, en) in [
            ("Interwały VO2max", "VO2max intervals"),
            ("Bieg regeneracyjny", "Recovery run"),
            ("30–40 min spokojnie, tętno 100–119 bpm", "30–40 min easy, heart rate 100–119 bpm"),
            ("Rozgrzewka 15 min, 5×3 min (185–195 bpm), przerwy 2 min, 10 min schłodzenia", "15 min warm-up, 5×3 min (185–195 bpm), 2 min rests, 10 min cool-down"),
            ("Dzień startu – zawody!", "Race day – the race!"),
            ("prognoza 5 km", "5 km prediction"),
            ("Wschód", "Sunrise"),
            ("Wschód księżyca", "Moonrise"),
            ("Zachód", "Sunset"),
            ("Zachód księżyca", "Moonset"),
        ] {
            assert_eq!(one(t, pl).as_deref(), Some(en), "{pl}");
        }
    }
    #[test]
    fn every_tr_literal_has_a_row() {
        let t = load("en");
        let pl_map: HashMap<&str, HashMap<&str, &str>> = serde_json::from_str(PL_JSON).unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
        let mut missing = Vec::new();
        let mut dirs = vec![format!("{root}/mist-ui/src"), format!("{root}/mist-comp/src")];
        while let Some(d) = dirs.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    dirs.push(p.to_string_lossy().into());
                } else if p.extension().is_some_and(|x| x == "rs") && !p.ends_with("i18n.rs") {
                    let src = std::fs::read_to_string(&p).unwrap();
                    for (i, _) in src.match_indices("tr(\"") {
                        if src[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                            continue;
                        }
                        let rest = &src[i + 4..];
                        let Some(end) = rest.find('"') else { continue };
                        let k = &rest[..end];
                        let found = t.exact.contains_key(k)
                            || t.tpl.iter().any(|(parts, _)| capture(parts, k).is_some())
                            || pl_map.values().any(|m| m.values().any(|&v| v == k));
                        if !k.contains('\\') && !found {
                            missing.push(format!("{}: {k}", p.display()));
                        }
                    }
                }
            }
        }
        assert!(missing.is_empty(), "no translation in en.json for:\n{}", missing.join("\n"));
    }

    #[test]
    fn table_is_well_formed() {
        let pl_map: HashMap<&str, HashMap<&str, &str>> = serde_json::from_str(PL_JSON).expect("pl");
        assert!(!pl_map.is_empty(), "pl is empty");

        for (lang, raw) in [("en", EN_JSON), ("de", DE_JSON), ("es", ES_JSON), ("fr", FR_JSON)] {
            let map: HashMap<&str, HashMap<&str, &str>> = serde_json::from_str(raw).expect(lang);
            assert!(!map.is_empty(), "{lang} is empty");
            for (cat, entries) in &pl_map {
                let Some(lang_entries) = map.get(cat) else {
                    panic!("language {lang} missing category {cat}");
                };
                for (k, pl_v) in entries {
                    let Some(v) = lang_entries.get(k) else {
                        panic!("language {lang} missing key {cat}.{k}");
                    };
                    let holes_k = wild(pl_v).len();
                    let holes_v = wild(v).len();
                    assert_eq!(
                        holes_k, holes_v,
                        "language {lang}: placeholders differ between key '{cat}.{k}' (pl: '{pl_v}') and value '{v}'"
                    );
                }
            }
            for (cat, entries) in &map {
                let Some(pl_entries) = pl_map.get(cat) else {
                    panic!("language pl missing category {cat} present in {lang}");
                };
                for (k, _) in entries {
                    assert!(pl_entries.contains_key(k), "language pl missing key {cat}.{k} present in {lang}");
                }
            }
        }
    }
}
