//! The languages of the app. Every text is written in English in the code; `assets/lang.txt` holds the others,
//! one text per line: English|Tiếng Việt|Français|Español|Deutsch. To add a language, add a column and a line in LANGS.
use std::{collections::HashMap, sync::atomic::{AtomicUsize, Ordering::Relaxed}, sync::OnceLock};

pub const LANGS: [(&str, &str); 5] = [("en", "English"), ("vi", "Tiếng Việt"), ("fr", "Français"), ("es", "Español"), ("de", "Deutsch")];
static NOW: AtomicUsize = AtomicUsize::new(0);
fn table() -> &'static HashMap<String, Vec<String>> {
    static T: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();
    T.get_or_init(|| include_str!("../assets/lang.txt").lines().filter(|l| !l.trim().is_empty()).map(|l| { let v: Vec<String> = l.trim_end_matches('\r').split('|').map(|s| s.replace("\\n", "\n")).collect(); (v[0].clone(), v) }).collect())
}
pub fn current() -> &'static str { LANGS[NOW.load(Relaxed)].0 }
pub fn set(code: &str) { if let Some(i) = LANGS.iter().position(|l| l.0 == code) { NOW.store(i, Relaxed); } }
pub fn tr(k: &str) -> &str { let n = NOW.load(Relaxed); if n == 0 { return k; } table().get(k).and_then(|v| v.get(n)).map(|s| s.as_str()).unwrap_or(k) }
/// a text with {0}, {1} … filled in
pub fn trf(k: &str, a: &[String]) -> String { let mut s = tr(k).to_string(); for (i, v) in a.iter().enumerate() { s = s.replace(&format!("{{{i}}}"), v); } one(s) }
/// "1 videos" becomes "1 video"
fn one(mut s: String) -> String {
    for w in ["1 photos", "1 videos", "1 clips", "1 events", "1 files", "1 vidéos", "1 extraits", "1 événements", "1 fichiers", "1 fotos", "1 vídeos", "1 eventos", "1 archivos", "1 Fotos", "1 Videos", "1 Clips"] {
        let mut from = 0; while let Some(i) = s[from..].find(w).map(|i| i + from) { let end = i + w.len(); from = end; let before = s[..i].chars().last().map_or(true, |c| !c.is_ascii_digit() && c != '.' && c != ','); if before && s[end..].chars().next().map_or(true, |c| !c.is_alphabetic()) { s.remove(end - 1); from = end - 1; } }
    } s
}
/// the text in one given language
pub fn in_lang(k: &str, code: &str) -> String { let n = LANGS.iter().position(|l| l.0 == code).unwrap_or(0); table().get(k).and_then(|v| v.get(n)).cloned().unwrap_or(k.into()) }

fn file() -> std::path::PathBuf { crate::util::data_dir("").join("settings.json") }
/// the language chosen before, or the one the computer uses
pub fn start() { let own = std::fs::read(file()).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).and_then(|v| v["language"].as_str().map(String::from)); set(&own.unwrap_or_else(system)); }
pub fn choose(code: &str) { set(code); let _ = std::fs::write(file(), serde_json::json!({ "language": code }).to_string()); }
fn system() -> String {
    #[cfg(windows)] { #[link(name = "kernel32")] extern "system" { fn GetUserDefaultUILanguage() -> u16; } return match unsafe { GetUserDefaultUILanguage() } & 0x3ff { 0x2a => "vi", 0x0c => "fr", 0x0a => "es", 0x07 => "de", _ => "en" }.into(); }
    #[cfg(target_os = "macos")] { let o = std::process::Command::new("defaults").args(["read", "-g", "AppleLanguages"]).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default(); return o.split('"').nth(1).unwrap_or("en").chars().take(2).collect(); }
    #[cfg(all(unix, not(target_os = "macos")))] { ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty()).unwrap_or_default().chars().take(2).collect() }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// every text used in the code has every language, with the same {0} {1} in it
    #[test] fn all_texts_translated() {
        let src = [include_str!("ui.rs"), include_str!("export.rs"), include_str!("packs.rs"), include_str!("scene.rs"), include_str!("music.rs"), include_str!("world.rs"), include_str!("project.rs"), include_str!("scene/styles.rs")].concat(); let t = table(); let mut miss = vec![]; let mut n = 0;
        for f in ["tr(\"", "trf(\"", "{ \"", "in_lang(\""] { for p in src.split(f).skip(1) { let mut k = String::new(); let mut c = p.chars(); while let Some(x) = c.next() { if x == '"' { break; } if x == '\\' { match c.next() { Some('n') => k.push('\n'), Some(y) => k.push(y), None => {} } } else { k.push(x); } } if f == "{ \"" && !k.contains("{0}") && !k.contains("+click") { continue; } n += 1; if !t.contains_key(&k) { miss.push(k); } } }
        for l in crate::scene::LANDMARKS.iter().map(|l| l.1).chain(crate::scene::PACE.iter().map(|l| l.0)).chain(crate::map::PRESETS.iter().map(|l| l.0)).chain(crate::project::MONTH).chain(crate::scene::styles::STYLES.iter().flat_map(|l| [l.1, l.2])).chain(crate::music::TRACKS.iter().map(|l| l.1)) { if !t.contains_key(l) { miss.push(l.into()); } }
        assert!(n > 200, "{n}"); assert!(miss.is_empty(), "not translated: {miss:#?}");
        for (k, v) in t { assert_eq!(v.len(), LANGS.len(), "{k}"); for s in v { assert!(!s.is_empty()); for i in 0..4 { let q = format!("{{{i}}}"); assert_eq!(k.contains(&q), s.contains(&q), "{s}"); } } }
    }
    #[test] fn one_video() { assert_eq!(one("28 photos and 1 videos, 21 videos, 1 clips".into()), "28 photos and 1 video, 21 videos, 1 clip"); }
    /// every letter used is in the app's fonts
    #[test] fn letters_in_font() { use ab_glyph::Font; let f = crate::draw2d::font(crate::draw2d::F::Be); for v in table().values() { for c in v.iter().flat_map(|s| s.chars()) { assert!("▶⏸⚠★\n→".contains(c) || f.glyph_id(c).0 != 0, "{c:?}"); } } }
}
