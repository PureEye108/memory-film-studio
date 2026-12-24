//! Reads photos and videos: when, where, how sharp. No AI, no internet.
use crate::{util::*, world::World};
use image::{DynamicImage, RgbaImage};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
#[cfg(target_os = "macos")] use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::*};

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Copy)]
pub enum When { Camera, Name, FileDate, Hand }
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Copy)]
pub enum Where { Gps, Folder, Nearby, Hand, None }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Item {
    pub path: PathBuf, pub video: bool, pub w: u32, pub h: u32, pub dur: f32, pub time: i64, pub when: When,
    pub lat: f64, pub lon: f64, pub place: String, pub wher: Where, pub sharp: f32, pub look: u64, #[serde(default)] pub focus: Option<[f32; 2]>,
}
const PHOTO: &[&str] = &["jpg", "jpeg", "png", "webp", "tif", "tiff", "bmp", "heic", "heif", "hif", "avif", "nef", "cr2", "cr3", "arw", "dng", "raf", "orf", "rw2"];
const RAW: &[&str] = &["nef", "cr2", "cr3", "arw", "dng", "raf", "orf", "rw2"];
const VIDEO: &[&str] = &["mp4", "mov", "m4v", "avi", "mkv", "mts", "m2ts", "3gp", "webm", "wmv", "mpg", "mpeg"];
fn ext(p: &Path) -> String { p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default() }
pub fn is_video(p: &Path) -> bool { VIDEO.contains(&ext(p).as_str()) }
pub fn is_media(p: &Path) -> bool { let e = ext(p); PHOTO.contains(&e.as_str()) || VIDEO.contains(&e.as_str()) }

pub fn list(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut o = vec![]; let mut st: Vec<PathBuf> = paths.to_vec();
    while let Some(p) = st.pop() {
        if p.is_dir() { for e in std::fs::read_dir(&p).into_iter().flatten().flatten() { let n = e.file_name().to_string_lossy().to_string(); if !n.starts_with('.') && !n.starts_with("$RECYCLE") && n != "System Volume Information" { st.push(e.path()); } } }
        else if is_media(&p) && !p.file_name().map_or(false, |n| n.to_string_lossy().starts_with("._")) { o.push(p); }
    }
    o.sort();
    // a RAW beside its JPEG is the same picture: keep the JPEG
    let have: std::collections::HashSet<String> = o.iter().filter(|p| ["jpg", "jpeg", "heic"].contains(&ext(p).as_str())).map(|p| p.with_extension("").to_string_lossy().to_lowercase()).collect();
    o.retain(|p| !RAW.contains(&ext(p).as_str()) || !have.contains(&p.with_extension("").to_string_lossy().to_lowercase()));
    o.dedup(); o
}
/// the biggest JPEG stored inside a RAW file
fn raw_jpeg(b: &[u8]) -> Option<&[u8]> {
    let mut best: Option<&[u8]> = None; let mut i = 0;
    while i + 4 < b.len() {
        if b[i] == 0xFF && b[i + 1] == 0xD8 && b[i + 2] == 0xFF {
            let mut p = i + 2; let mut ok = false;
            // walk the markers so a thumbnail inside a preview does not end it early
            while p + 4 < b.len() && b[p] == 0xFF {
                let m = b[p + 1]; if m == 0xFF { p += 1; continue; }
                if m == 0xD9 { p += 2; ok = true; break; }
                let l = u16::from_be_bytes([b[p + 2], b[p + 3]]) as usize; p += 2 + l;
                if m == 0xDA { while p + 1 < b.len() && !(b[p] == 0xFF && b[p + 1] != 0 && !(0xD0..=0xD7).contains(&b[p + 1]) && b[p + 1] != 0xFF) { p += 1; } }
            }
            if ok && p <= b.len() { let s = &b[i..p]; if best.map_or(true, |q| s.len() > q.len()) { best = Some(s); } i = p; continue; }
        }
        i += 1;
    }
    best.filter(|s| s.len() > 20_000)
}
fn turn(im: DynamicImage, o: u32) -> DynamicImage { match o { 2 => im.fliph(), 3 => im.rotate180(), 4 => im.flipv(), 5 => im.rotate90().fliph(), 6 => im.rotate90(), 7 => im.rotate270().fliph(), 8 => im.rotate270(), _ => im } }
fn jpeg(b: &[u8], want: u32) -> Option<DynamicImage> {
    let mut d = jpeg_decoder::Decoder::new(b);
    if want > 0 { let _ = d.scale(want as u16, want as u16); }
    if let Ok(px) = d.decode() {
        let i = d.info()?; let (w, h) = (i.width as u32, i.height as u32);
        match i.pixel_format { jpeg_decoder::PixelFormat::RGB24 => return image::RgbImage::from_raw(w, h, px).map(DynamicImage::ImageRgb8), jpeg_decoder::PixelFormat::L8 => return image::GrayImage::from_raw(w, h, px).map(DynamicImage::ImageLuma8), _ => {} }
    }
    image::load_from_memory_with_format(b, image::ImageFormat::Jpeg).ok()
}
fn by_ffmpeg(p: &Path, at: f32, want: u32) -> Option<DynamicImage> {
    let vf = if want > 0 { format!("scale='if(gt(iw,ih),{want},-2)':'if(gt(iw,ih),-2,{want})'") } else { "null".into() };
    let mut c = tool("ffmpeg"); c.args(["-v", "error"]); if at > 0. { c.args(["-ss", &format!("{at:.2}")]); }
    let o = c.arg("-i").arg(p).args(["-frames:v", "1", "-vf", &vf, "-f", "image2pipe", "-c:v", "png", "-"]).stdin(std::process::Stdio::null()).output().ok()?;
    image::load_from_memory(&o.stdout).ok()
}
/// iPhone photos are stored in tiles; ffmpeg joins them itself when no filter is asked for
fn heic(p: &Path) -> Option<DynamicImage> {
    #[cfg(target_os = "macos")] { // macOS reads its own format best
        let t = data_dir("cache").join(format!("heic-{}-{:016x}.jpg", std::process::id(), hash(&p.display().to_string()))); let ok = Command::new("sips").args(["-s", "format", "jpeg", "-s", "formatOptions", "92"]).arg(p).arg("--out").arg(&t).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().map_or(false, |s| s.success());
        let b = std::fs::read(&t).ok(); let _ = std::fs::remove_file(&t); if let (true, Some(b)) = (ok, b) { let o = exif_of(&b).and_then(|x| x.get_field(exif::Tag::Orientation, exif::In::PRIMARY).and_then(|f| f.value.get_uint(0))).unwrap_or(1); if let Some(i) = jpeg(&b, 0) { return Some(turn(i, o)); } }
    }
    let o = tool("ffmpeg").args(["-v", "error", "-i"]).arg(p).args(["-frames:v", "1", "-f", "image2pipe", "-c:v", "mjpeg", "-q:v", "2", "-"]).stdin(std::process::Stdio::null()).output().ok()?; jpeg(&o.stdout, 0) }
/// Opens any photo, or one frame of a video. `want` = wanted long side (0 = full size).
pub fn open_image(p: &Path, want: u32, at: f32) -> Option<RgbaImage> {
    let e = ext(p);
    if is_video(p) { return by_ffmpeg(p, at, want).map(|i| i.to_rgba8()); }
    let b = std::fs::read(p).ok();
    let o = b.as_ref().and_then(|b| exif_of(b)).and_then(|x| x.get_field(exif::Tag::Orientation, exif::In::PRIMARY).and_then(|f| f.value.get_uint(0))).unwrap_or(1);
    let im = match e.as_str() {
        "jpg" | "jpeg" => b.as_ref().and_then(|b| jpeg(b, want)).map(|i| turn(i, o)),
        "heic" | "heif" | "hif" | "avif" => heic(p),
        x if RAW.contains(&x) => b.as_ref().and_then(|b| raw_jpeg(b)).and_then(|j| jpeg(j, want)).map(|i| turn(i, o)),
        _ => b.as_ref().and_then(|b| image::load_from_memory(b).ok()).map(|i| turn(i, o)),
    }.or_else(|| by_ffmpeg(p, 0., want))?;
    let im = if want > 0 && im.width().max(im.height()) > want { im.resize(want, want, image::imageops::FilterType::Triangle) } else { im };
    Some(im.to_rgba8())
}
/// reads the camera notes, also when a part of them is damaged
fn exif_any<R: std::io::BufRead + std::io::Seek>(r: &mut R) -> Option<exif::Exif> { let mut x = exif::Reader::new(); x.continue_on_error(true); x.read_from_container(r).or_else(|e| e.distill_partial_result(|_| {})).ok() }
fn exif_of(b: &[u8]) -> Option<exif::Exif> { exif_any(&mut std::io::Cursor::new(b)) }
fn gps(x: &exif::Exif) -> Option<(f64, f64)> {
    use exif::{In, Tag, Value};
    let g = |t: Tag, r: Tag| -> Option<f64> {
        let f = x.get_field(t, In::PRIMARY)?;
        let Value::Rational(ref v) = f.value else { return None }; if v.is_empty() || v.iter().any(|q| q.denom == 0) { return None; }
        let d = v[0].to_f64() + v.get(1).map_or(0., |q| q.to_f64()) / 60. + v.get(2).map_or(0., |q| q.to_f64()) / 3600.;
        let s = x.get_field(r, In::PRIMARY).map(|f| f.display_value().to_string()).unwrap_or_default();
        Some(if s.contains('S') || s.contains('W') { -d } else { d })
    };
    let q = (g(Tag::GPSLatitude, Tag::GPSLatitudeRef)?, g(Tag::GPSLongitude, Tag::GPSLongitudeRef)?);
    (q.0.abs() <= 90. && q.1.abs() <= 180. && (q.0.abs() > 0.001 || q.1.abs() > 0.001)).then_some(q)
}
fn mtime(p: &Path) -> i64 {
    let off = local_offset();
    std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64) + off
}
/// difference between this PC's clock and universal time, in seconds
pub fn local_offset() -> i64 {
    static O: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
    *O.get_or_init(|| {
        #[cfg(windows)] {
            #[repr(C)] #[derive(Default)] struct St([u16; 8]);
            #[link(name = "kernel32")] extern "system" { fn GetLocalTime(s: *mut St); fn GetSystemTime(s: *mut St); }
            let (mut a, mut b) = (St::default(), St::default()); unsafe { GetLocalTime(&mut a); GetSystemTime(&mut b); }
            let f = |s: &St| stamp(s.0[0] as i64, s.0[1] as i64, s.0[3] as i64, s.0[4] as i64, s.0[5] as i64, 0).unwrap_or(0);
            return ((f(&a) - f(&b)) as f64 / 900.).round() as i64 * 900;
        }
        #[cfg(not(windows))] { std::process::Command::new("date").arg("+%z").output().ok().and_then(|o| { let s = String::from_utf8_lossy(&o.stdout).trim().to_string(); let v: i64 = s.get(1..)?.parse().ok()?; Some((v / 100 * 3600 + v % 100 * 60) * if s.starts_with('-') { -1 } else { 1 }) }).unwrap_or(0) }
    })
}
pub struct Probe { pub dur: f32, pub w: u32, pub h: u32, pub time: Option<i64>, pub gps: Option<(f64, f64)>, pub audio: bool }
pub fn probe(p: &Path) -> Option<Probe> {
    let o = tool("ffmpeg").arg("-hide_banner").arg("-i").arg(p).stdin(std::process::Stdio::null()).output().ok()?;
    let t = String::from_utf8_lossy(&o.stderr).to_string();
    let val = |k: &str| t.lines().find(|l| l.trim_start().starts_with(k)).and_then(|l| l.split_once(':')).map(|q| q.1.trim().to_string());
    let d = t.split("Duration: ").nth(1)?; let f: Vec<f32> = d.split(',').next()?.split(':').filter_map(|x| x.trim().parse().ok()).collect();
    let dur = if f.len() == 3 { f[0] * 3600. + f[1] * 60. + f[2] } else { 0. };
    let v = t.lines().find(|l| l.contains("Video:"))?;
    let (mut w, mut h) = v.split(|c: char| c == ',' || c == ' ').find_map(|s| { let (a, b) = s.split_once('x')?; let (a, b) = (a.parse::<u32>().ok()?, b.parse::<u32>().ok()?); (a > 15 && b > 15).then_some((a, b)) })?;
    if t.contains("rotation of -90") || t.contains("rotation of 90") || t.contains("rotation of 270") { std::mem::swap(&mut w, &mut h); }
    let dt = |s: String, shift: bool| -> Option<i64> { let n = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok(); let v = stamp(n(0, 4)?, n(5, 7)?, n(8, 10)?, n(11, 13)?, n(14, 16)?, n(17, 19)?)?; if v < 315532800 { return None; } Some(if shift { v + local_offset() } else { v }) };
    let time = val("com.apple.quicktime.creationdate").and_then(|s| dt(s, false)).or_else(|| val("creation_time").and_then(|s| dt(s, true)));
    let gps = val("com.apple.quicktime.location.ISO6709").or_else(|| val("location")).and_then(|s| { let b = s.as_bytes(); let i = (1..b.len()).find(|i| b[*i] == b'+' || b[*i] == b'-')?; let j = (i + 1..b.len()).find(|j| !(b[*j].is_ascii_digit() || b[*j] == b'.')).unwrap_or(b.len()); Some((s[..i].parse::<f64>().ok()?, s[i..j].parse::<f64>().ok()?)) }).filter(|q| q.0.abs() <= 90. && q.1.abs() <= 180. && (q.0 != 0. || q.1 != 0.));
    Some(Probe { dur, w, h, time, gps, audio: t.contains("Audio:") })
}
pub fn thumb_path(p: &Path) -> PathBuf { let m = std::fs::metadata(p).ok(); data_dir("cache").join(format!("{:016x}.jpg", hash(&format!("{}|{}|{:?}", p.display(), m.as_ref().map_or(0, |m| m.len()), m.and_then(|m| m.modified().ok()))))) }
/// sharpness and a small fingerprint used to spot near-identical shots
fn measure(t: &RgbaImage) -> (f32, u64) {
    let g = image::imageops::grayscale(t); let (w, h) = g.dimensions(); let mut v = vec![];
    for y in (1..h.saturating_sub(1)).step_by(1) { for x in 1..w.saturating_sub(1) { let p = |a: u32, b: u32| g.get_pixel(a, b).0[0] as i32; v.push((4 * p(x, y) - p(x - 1, y) - p(x + 1, y) - p(x, y - 1) - p(x, y + 1)).abs() as f32); } }
    // the sharpest fifth counts, so a soft background is not punished
    let k = v.len() / 5; let s = if k > 0 { let n = v.len() - k; v.select_nth_unstable_by(n, |a, b| a.total_cmp(b)); v[n..].iter().sum::<f32>() / k as f32 } else { 0. };
    let m = g.pixels().map(|p| p.0[0] as f32).sum::<f32>() / g.len().max(1) as f32; let ex = 1. - ((m - 118.).abs() / 118.).powi(2) * 0.6;
    let q = image::imageops::resize(&g, 9, 8, image::imageops::FilterType::Triangle); let mut l = 0u64;
    for y in 0..8 { for x in 0..8 { l = l << 1 | (q.get_pixel(x, y).0[0] > q.get_pixel(x + 1, y).0[0]) as u64; } }
    (s * ex, l)
}
pub fn read(p: &Path) -> Option<Item> {
    let name = p.file_name()?.to_string_lossy().to_string();
    let mut it = Item { path: p.into(), video: is_video(p), w: 0, h: 0, dur: 0., time: 0, when: When::FileDate, lat: 0., lon: 0., place: String::new(), wher: Where::None, sharp: 0., look: 0, focus: None };
    let mut t = None;
    if it.video { let q = probe(p)?; it.dur = q.dur; it.w = q.w; it.h = q.h; t = q.time; if let Some(g) = q.gps { it.lat = g.0; it.lon = g.1; it.wher = Where::Gps; } }
    else if let Ok(f) = std::fs::File::open(p) {
        if let Some(x) = exif_any(&mut std::io::BufReader::new(f)) {
            for k in [exif::Tag::DateTimeOriginal, exif::Tag::DateTimeDigitized] { if t.is_none() { if let Some(f) = x.get_field(k, exif::In::PRIMARY) { let s = f.display_value().to_string(); let n = |a: usize, b: usize| s.get(a..b).and_then(|q| q.parse::<i64>().ok()); if let (Some(a), Some(b), Some(c), Some(d), Some(e), Some(g)) = (n(0, 4), n(5, 7), n(8, 10), n(11, 13), n(14, 16), n(17, 19)) { t = stamp(a, b, c, d, e, g); } } } }
            if let Some(g) = gps(&x) { it.lat = g.0; it.lon = g.1; it.wher = Where::Gps; }
        }
    }
    if let Some(v) = t { it.time = v; it.when = When::Camera; }
    else if let Some((v, _)) = date_in_name(&name).or_else(|| p.parent().and_then(|q| q.file_name()).and_then(|q| date_in_name(&q.to_string_lossy()))) { it.time = v; it.when = When::Name; }
    else { it.time = mtime(p); }
    let tp = thumb_path(p);
    let im = match image::open(&tp) { Ok(i) => i.to_rgba8(), _ => { let i = open_image(p, 360, (it.dur * 0.4).min(20.))?; let i = image::imageops::resize(&i, (i.width() * 360 / i.width().max(i.height())).max(1), (i.height() * 360 / i.width().max(i.height())).max(1), image::imageops::FilterType::Triangle); let _ = DynamicImage::ImageRgba8(i.clone()).to_rgb8().save(&tp); i } };
    if !it.video { it.w = im.width(); it.h = im.height(); }
    let (s, l) = measure(&im); it.sharp = s; it.look = l; Some(it)
}
pub struct Progress { pub done: AtomicUsize, pub total: AtomicUsize, pub stop: AtomicBool, pub note: std::sync::Mutex<String> }
impl Progress { pub fn new() -> Self { Progress { done: AtomicUsize::new(0), total: AtomicUsize::new(1), stop: AtomicBool::new(false), note: Default::default() } } pub fn say(&self, s: &str) { *self.note.lock().unwrap() = s.into(); } pub fn frac(&self) -> f32 { self.done.load(Relaxed) as f32 / self.total.load(Relaxed).max(1) as f32 } }

pub fn scan(paths: &[PathBuf], world: &World, pr: &Progress) -> (Vec<Item>, Vec<PathBuf>) {
    use rayon::prelude::*;
    let l = list(paths); pr.total.store(l.len().max(1), Relaxed);
    let r: Vec<(PathBuf, Option<Item>)> = l.into_par_iter().map(|p| { if pr.stop.load(Relaxed) { return (p, None); } let i = std::panic::catch_unwind(|| read(&p)).ok().flatten(); pr.done.fetch_add(1, Relaxed); (p, i) }).collect();
    let mut bad = vec![]; let mut o = vec![];
    for (p, i) in r { match i { Some(i) => o.push(i), None => bad.push(p) } }
    o.sort_by_key(|i| i.time); locate(&mut o, world); (o, bad)
}
/// Gives every picture a place: its own GPS, a place name in its folder, or a picture taken near the same time.
pub fn locate(o: &mut [Item], world: &World) {
    let mut folders: std::collections::HashMap<PathBuf, Option<(f64, f64, String)>> = Default::default();
    let known: Vec<_> = o.iter().filter(|i| i.wher == Where::Gps).map(|i| (i.lat, i.lon)).collect();
    let home = if known.is_empty() { None } else { let mut a: Vec<_> = known.iter().map(|q| q.0).collect(); let mut b: Vec<_> = known.iter().map(|q| q.1).collect(); a.sort_by(f64::total_cmp); b.sort_by(f64::total_cmp); Some((a[a.len() / 2], b[b.len() / 2])) };
    for i in o.iter_mut() {
        if i.wher == Where::Gps { if i.place.is_empty() { i.place = world.near(i.lat, i.lon).map(|p| p.name.clone()).unwrap_or_default(); } continue; }
        if i.wher != Where::None { continue; }
        let Some(d) = i.path.parent().map(|p| p.to_path_buf()) else { continue };
        let f = folders.entry(d.clone()).or_insert_with(|| d.ancestors().take(2).find_map(|q| q.file_name().and_then(|n| world.in_text(&n.to_string_lossy(), home))).map(|p| (p.lat as f64, p.lon as f64, p.name.clone())));
        if let Some(f) = f { i.lat = f.0; i.lon = f.1; i.place = f.2.clone(); i.wher = Where::Folder; }
    }
    let g: Vec<(i64, f64, f64, String)> = o.iter().filter(|i| i.wher == Where::Gps && i.when == When::Camera).map(|i| (i.time, i.lat, i.lon, i.place.clone())).collect();
    for i in o.iter_mut().filter(|i| i.wher == Where::None && i.when != When::FileDate) {
        let k = g.partition_point(|q| q.0 < i.time);
        if let Some(q) = [k.wrapping_sub(1), k].iter().filter_map(|j| g.get(*j)).min_by_key(|q| (q.0 - i.time).abs()) { if (q.0 - i.time).abs() < 4 * 3600 { i.lat = q.1; i.lon = q.2; i.place = q.3.clone(); i.wher = Where::Nearby; } }
    }
}
