//! Extra map packs from the internet, fetched only when the user asks.
use crate::{lang::{tr, trf}, media::Progress, util::*, world::*};
use std::{path::{Path, PathBuf}, sync::atomic::Ordering::*};

pub const PROVINCES: &str = "https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_10m_admin_1_states_provinces.geojson";
pub fn places_url(cc: &str) -> String { format!("https://download.geonames.org/export/dump/{cc}.zip") }
fn fetch(url: &str, to: &Path, expect: usize, pr: &Progress) -> Result<(), String> {
    pr.total.store(expect, Relaxed); pr.done.store(0, Relaxed); let tmp = to.with_extension("part"); let _ = std::fs::remove_file(&tmp);
    let mut c = quiet(std::process::Command::new("curl")); let mut ch = c.args(["-L", "--fail", "--silent", "--show-error", "--connect-timeout", "25", "--retry", "2", "-o"]).arg(&tmp).arg(url).stderr(std::process::Stdio::piped()).spawn().map_err(|_| tr("The download tool (curl) was not found.").to_string())?;
    loop { if pr.stop.load(Relaxed) { let _ = ch.kill(); let _ = ch.wait(); let _ = std::fs::remove_file(&tmp); return Err("Stopped".into()); } pr.done.store(std::fs::metadata(&tmp).map_or(0, |m| m.len() as usize).min(expect), Relaxed); if let Some(s) = ch.try_wait().map_err(|e| e.to_string())? { if s.success() { break; } let mut e = String::new(); use std::io::Read; let _ = ch.stderr.take().map(|mut x| x.read_to_string(&mut e)); let _ = std::fs::remove_file(&tmp); return Err(trf("The download did not work. Check the internet connection. {0}", &[format!("{}", e.trim())])); } std::thread::sleep(std::time::Duration::from_millis(120)); }
    std::fs::rename(&tmp, to).map_err(|e| e.to_string())
}
pub fn get_provinces(pr: &Progress) -> Result<String, String> { let d = data_dir("packs"); let f = d.join("provinces.download"); pr.say(tr("Downloading borders of provinces and states…")); fetch(PROVINCES, &f, 41_000_000, pr)?; pr.say(tr("Preparing the pack…")); let r = import(&f, &d.join("provinces.jmg")); let _ = std::fs::remove_file(&f); r.map(|n| format!("+{}", trf("Provinces and states are ready ({0} areas).", &[n.to_string()]))) }
pub fn import(src: &Path, to: &Path) -> Result<usize, String> { let s = read_geojson(src)?; write_shapes(to, &s).map_err(|e| e.to_string())?; Ok(s.len()) }
pub fn import_custom(src: &Path) -> Result<usize, String> { let n = fold(&src.file_stem().unwrap_or_default().to_string_lossy()).replace(' ', "-"); import(src, &data_dir("packs").join(format!("custom-{n}.jmg"))) }
pub fn get_places(cc: &str, pr: &Progress) -> Result<String, String> { let d = data_dir("packs"); let f = d.join(format!("{cc}.zip.download")); pr.say(tr("Downloading detailed place names…")); fetch(&places_url(cc), &f, 6_000_000, pr)?; let r = unpack(&f, cc, &d); let _ = std::fs::remove_file(&f); r }
pub fn unpack(f: &Path, cc: &str, d: &Path) -> Result<String, String> { let mut z = zip::ZipArchive::new(std::fs::File::open(f).map_err(|e| e.to_string())?).map_err(|e| trf("The pack is damaged: {0}", &[format!("{}", e)]))?; let mut e = z.by_name(&format!("{cc}.txt")).map_err(|e| e.to_string())?; let mut o = std::fs::File::create(d.join(format!("places-{cc}.txt"))).map_err(|e| e.to_string())?; std::io::copy(&mut e, &mut o).map_err(|e| e.to_string())?; Ok(tr("Detailed place names are ready.").into()) }
pub fn installed() -> Vec<(String, PathBuf, u64)> { let mut o: Vec<_> = std::fs::read_dir(data_dir("packs")).into_iter().flatten().flatten().filter_map(|e| { let n = e.file_name().to_string_lossy().to_string(); let s = if n == "provinces.jmg" { tr("Provinces and states").to_string() } else if let Some(c) = n.strip_prefix("places-") { trf("Place names: {0}", &[format!("{}", c.trim_end_matches(".txt"))]) } else if let Some(c) = n.strip_prefix("custom-") { trf("Own map lines: {0}", &[format!("{}", c.trim_end_matches(".jmg"))]) } else { return None }; Some((s, e.path(), e.metadata().map_or(0, |m| m.len()))) }).collect(); o.sort(); o }

#[cfg(test)]
mod tests {
    use super::*; use std::io::Write;
    // the same layout as a GeoNames country file
    #[test] fn village_names() {
        let d = std::env::temp_dir().join("jmtest"); let _ = std::fs::create_dir_all(&d); let f = d.join("XX.zip"); let mut z = zip::ZipWriter::new(std::fs::File::create(&f).unwrap()); z.start_file("readme.txt", zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(b"hi").unwrap(); z.start_file("XX.txt", zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all("1\tLàng Cổ\tLang Co\t\t16.25\t108.05\tP\tPPL\tVN\t\t\t\t\t\t5000\t\t3\tAsia/Ho_Chi_Minh\t2020-01-01\n".as_bytes()).unwrap(); z.finish().unwrap();
        unpack(&f, "XX", &d).unwrap(); assert!(std::fs::read_to_string(d.join("places-XX.txt")).unwrap().contains("Làng Cổ"));
        let pk = data_dir("packs").join("places-XX.txt"); std::fs::copy(d.join("places-XX.txt"), &pk).unwrap(); let w = World::load(); let r = w.search("lang co", Some((16., 108.)), 3); let ok = r.iter().any(|p| p.name == "Làng Cổ"); let n = w.near(16.25, 108.05).unwrap().name.clone(); let _ = std::fs::remove_file(pk); assert!(ok); assert_eq!(n, "Làng Cổ");
    }
    #[test] fn places() { let w = World::load(); let n = |a, b| w.near(a, b).unwrap().name.clone(); assert_eq!(n(16.05, 108.21), "Đà Nẵng"); assert_eq!(n(48.86, 2.35), "Paris"); assert_eq!(n(15.88, 108.33), "Hội An"); assert_eq!(w.search("da nang", None, 1)[0].name, "Đà Nẵng"); assert_eq!(w.in_text("2026-08 Hoi An trip", None).unwrap().name, "Hội An"); assert_eq!(w.country_at(21.03, 105.85).unwrap().name, "Vietnam"); assert!(w.in_text("New folder (2)", None).is_none(), "{:?}", w.in_text("New folder (2)", None).map(|p| p.name.clone())); assert!(w.in_text("Photos", None).is_none()); }
}
