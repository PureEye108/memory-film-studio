//! Small helpers: dates, text folding, running tools without a console window.
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}
pub fn civil(t: i64) -> (i64, i64, i64, i64, i64) {
    let days = t.div_euclid(86400);
    let s = t.rem_euclid(86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d, s / 3600, s % 3600 / 60)
}
pub fn stamp(y: i64, mo: i64, d: i64, h: i64, mi: i64, s: i64) -> Option<i64> {
    if !(1970..=2100).contains(&y) || !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 60 { return None; }
    let r = days_from_civil(y, mo, d);
    if civil(r * 86400).2 != d { return None; }
    Some(r * 86400 + h * 3600 + mi * 60 + s)
}
/// Finds a date in a file name such as IMG_20260805_101500, 2026-08-05 or "WhatsApp Image 2026-08-05 at 10.15".
pub fn date_in_name(n: &str) -> Option<(i64, bool)> {
    let b: Vec<char> = n.chars().collect();
    let num = |i: usize, k: usize| -> Option<i64> {
        if i + k > b.len() { return None; }
        let mut v = 0;
        for c in &b[i..i + k] { v = v * 10 + c.to_digit(10)? as i64; }
        Some(v)
    };
    for i in 0..b.len() {
        if i > 0 && b[i - 1].is_ascii_digit() { continue; }
        let Some(y) = num(i, 4) else { continue };
        if !(1990..=2100).contains(&y) { continue; }
        let mut j = i + 4;
        let sep = b.get(j).map_or(false, |c| "-_. ".contains(*c));
        if sep { j += 1; }
        let Some(m) = num(j, 2) else { continue };
        j += 2;
        if sep { if !b.get(j).map_or(false, |c| "-_. ".contains(*c)) { continue; } j += 1; }
        let Some(d) = num(j, 2) else { continue };
        j += 2;
        if !sep && b.get(j).map_or(false, |c| c.is_ascii_digit()) && num(j, 6).is_none() { continue; }
        while j < b.len() && !b[j].is_ascii_digit() && j < i + 16 { j += 1; }
        let (mut h, mut mi, mut s, mut ok) = (12, 0, 0, false);
        if let Some(hh) = num(j, 2) {
            let mut k = j + 2;
            if b.get(k).map_or(false, |c| "-_.:".contains(*c)) { k += 1; }
            if let Some(mm) = num(k, 2) { if hh < 24 && mm < 60 { h = hh; mi = mm; ok = true; k += 2; if b.get(k).map_or(false, |c| "-_.:".contains(*c)) { k += 1; } if let Some(ss) = num(k, 2) { if ss < 60 { s = ss; } } } }
        }
        if let Some(t) = stamp(y, m, d, h, mi, s) { return Some((t, ok)); }
    }
    None
}
/// lower case without Vietnamese or other accents, for searching
pub fn fold(s: &str) -> String {
    s.chars().flat_map(|c| c.to_lowercase()).map(|c| match c {
        'à'|'á'|'ả'|'ã'|'ạ'|'ă'|'ằ'|'ắ'|'ẳ'|'ẵ'|'ặ'|'â'|'ầ'|'ấ'|'ẩ'|'ẫ'|'ậ'|'ä'|'å'|'ā'|'ą' => 'a',
        'è'|'é'|'ẻ'|'ẽ'|'ẹ'|'ê'|'ề'|'ế'|'ể'|'ễ'|'ệ'|'ë'|'ē'|'ę'|'ě' => 'e',
        'ì'|'í'|'ỉ'|'ĩ'|'ị'|'î'|'ï'|'ī'|'ı' => 'i',
        'ò'|'ó'|'ỏ'|'õ'|'ọ'|'ô'|'ồ'|'ố'|'ổ'|'ỗ'|'ộ'|'ơ'|'ờ'|'ớ'|'ở'|'ỡ'|'ợ'|'ö'|'ø'|'ō'|'ő' => 'o',
        'ù'|'ú'|'ủ'|'ũ'|'ụ'|'ư'|'ừ'|'ứ'|'ử'|'ữ'|'ự'|'û'|'ü'|'ū'|'ů'|'ű' => 'u',
        'ỳ'|'ý'|'ỷ'|'ỹ'|'ỵ'|'ÿ' => 'y', 'đ'|'ð'|'ď' => 'd', 'ç'|'ć'|'č' => 'c', 'ñ'|'ń'|'ň' => 'n', 'ś'|'š'|'ş'|'ș' => 's', 'ź'|'ż'|'ž' => 'z', 'ł' => 'l', 'ř' => 'r', 'ť'|'ț'|'ţ' => 't', 'ğ' => 'g',
        '_' | '-' | '.' | ',' => ' ', c => c }).filter(|c| !('\u{300}'..='\u{36f}').contains(c)).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}
pub fn km(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (la, lb) = (a.0.to_radians(), b.0.to_radians());
    let h = ((lb - la) / 2.).sin().powi(2) + la.cos() * lb.cos() * ((b.1 - a.1).to_radians() / 2.).sin().powi(2);
    12742. * h.sqrt().min(1.).asin()
}
pub fn exe_dir() -> PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|q| q.to_path_buf())).unwrap_or_else(|| PathBuf::from(".")) }
/// the folder under the app's name, or under its old name when that one is in use already
fn named(d: PathBuf, new: &str, old: &str) -> PathBuf { let (a, b) = (d.join(new), d.join(old)); if !a.exists() && b.exists() { b } else { a } }
/// Windows keeps everything beside the app; macOS and Linux have their own place for app data.
fn data_root() -> &'static PathBuf {
    static R: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    R.get_or_init(|| {
        let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        if let Some(p) = env("JOURNEY_MAP_DATA") { return p; }
        let home = env("HOME").unwrap_or_else(std::env::temp_dir);
        if cfg!(target_os = "macos") { return named(home.join("Library/Application Support"), "Memory Film Studio", "Journey Map Video"); }
        if cfg!(not(windows)) { return named(env("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share")), "memory-film-studio", "journey-map-video"); }
        let d = exe_dir().join("data"); let t = d.join("write-test");
        let ok = std::fs::create_dir_all(&d).is_ok() && std::fs::write(&t, b"x").is_ok(); let _ = std::fs::remove_file(&t);
        if ok { d } else { named(env("LOCALAPPDATA").unwrap_or_else(std::env::temp_dir), "Memory Film Studio", "Journey Map Video") }
    })
}
pub fn data_dir(sub: &str) -> PathBuf { let p = data_root().join(sub); let _ = std::fs::create_dir_all(&p); p }
/// where finished films go when the project has no folder yet
pub fn videos_dir() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let d = match home { Some(h) if cfg!(target_os = "macos") => h.join("Movies"), Some(h) if cfg!(not(windows)) => h.join("Videos"), _ => { let d = exe_dir().join("Videos"); if std::fs::create_dir_all(&d).is_ok() { d } else { data_dir("Videos") } } };
    let _ = std::fs::create_dir_all(&d); d
}
/// a file that came with the app: beside it, in the macOS bundle, or in a Linux share folder
pub fn shipped(rel: &str) -> Option<PathBuf> { let e = exe_dir(); [e.clone(), e.join("../Resources"), e.join("../share/memory-film-studio")].iter().map(|d| d.join(rel)).find(|p| p.exists()) }
pub fn tool(name: &str) -> Command {
    let f = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    quiet(Command::new(shipped(&format!("tools/{f}")).or_else(|| shipped(&f)).unwrap_or_else(|| PathBuf::from(name))))
}
#[allow(unused_mut)]
pub fn quiet(mut c: Command) -> Command {
    #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
    c
}
pub fn open(p: &Path) {
    #[cfg(windows)] let _ = quiet(Command::new("explorer")).arg(p).spawn();
    #[cfg(target_os = "macos")] let _ = Command::new("open").arg(p).spawn();
    #[cfg(all(unix, not(target_os = "macos")))] let _ = Command::new("xdg-open").arg(p).spawn();
}
pub fn open_url(u: &str) {
    #[cfg(windows)] let _ = quiet(Command::new("rundll32")).args(["url.dll,FileProtocolHandler", u]).spawn();
    #[cfg(not(windows))] open(Path::new(u));
}
pub fn show_in_folder(p: &Path) {
    #[cfg(windows)] { use std::os::windows::process::CommandExt; let _ = Command::new("explorer").raw_arg(format!("/select,\"{}\"", p.display())).spawn(); }
    #[cfg(target_os = "macos")] let _ = Command::new("open").arg("-R").arg(p).spawn();
    #[cfg(all(unix, not(target_os = "macos")))] open(p.parent().unwrap_or(p));
}
pub fn hash(s: &str) -> u64 { let mut h = 0xcbf29ce484222325u64; for b in s.bytes() { h = (h ^ b as u64).wrapping_mul(0x100000001b3); } h }
pub struct Rng(pub u64);
impl Rng {
    pub fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 40) as f32 / (1u64 << 24) as f32 }
    pub fn r(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}
pub fn log(s: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(data_dir("").join("log.txt")) { let _ = writeln!(f, "{s}"); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn names() {
        let g = |s: &str| date_in_name(s).map(|q| { let c = civil(q.0); (c.0, c.1, c.2, c.3, c.4, q.1) });
        assert_eq!(g("IMG_20260805_101530.jpg"), Some((2026, 8, 5, 10, 15, true)));
        assert_eq!(g("WhatsApp Image 2026-08-05 at 10.15.30.jpeg"), Some((2026, 8, 5, 10, 15, true)));
        assert_eq!(g("PXL_20261106_123456789.MP4"), Some((2026, 11, 6, 12, 34, true)));
        assert_eq!(g("2026-11-06 Diwali"), Some((2026, 11, 6, 12, 0, false)));
        assert_eq!(g("DSC_20261399.jpg"), None); assert_eq!(g("_BIR2225.NEF"), None); assert_eq!(g("IMG_1234567890.jpg"), None);
    }
    #[test] fn folds() { assert_eq!(fold("Đà Nẵng"), "da nang"); assert_eq!(fold("TP. Hồ Chí Minh"), "tp ho chi minh"); }
    #[test] fn dates() { for t in [0, 951782400, 1798081600] { let c = civil(t); assert_eq!(stamp(c.0, c.1, c.2, c.3, c.4, t % 60), Some(t)); } }
}
