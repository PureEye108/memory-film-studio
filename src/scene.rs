//! Lays the story out on the table and plans the camera.
use crate::{lang::{tr, trf}, draw2d::*, engine::*, map::*, media, project::*, util::*, world::*};
use image::RgbaImage;
use rayon::prelude::*;
use std::sync::{atomic::{AtomicU64, Ordering::*}, Arc, Mutex};

const RED: [u8; 3] = [178, 40, 44]; const NAVY: [u8; 3] = [30, 38, 92]; const BLUE: [u8; 3] = [30, 90, 170]; const INK: [u8; 3] = [48, 50, 66]; const PAPER: [u8; 3] = [250, 241, 226];
fn ease_out(u: f64) -> f64 { 1. - (1. - u.min(1.)).powf(2.2) }

pub mod styles;
pub enum Face { Ready(Arc<Tex>), Photo { path: std::path::PathBuf, focus: Option<[f32; 2]>, asp: f64, cap: String, dress: styles::Dress, small: Arc<Tex>, full: Mutex<(Option<(Arc<Tex>, usize)>, u64)> } }
pub struct Card { pub x: f64, pub y: f64, pub w: f64, pub h: f64, pub r: f64, pub z: f64, pub t0: f64, face: Face, pub clip: Option<ClipOn> }
pub struct ClipOn { pub path: std::path::PathBuf, pub from: f64, pub t0: f64, pub t1: f64, pub rect: [f64; 4], pub pw: usize, pub ph: usize, pub dive: bool, pub item: usize, pub sound: (std::path::PathBuf, f64), reader: Mutex<Option<Reader>> }
struct Prop { t: Arc<Tex>, s: Arc<Tex>, x: f64, y: f64, w: f64, r: f64, z: f64 }
struct Pop { t: Arc<Tex>, s: Arc<Tex>, x: f64, y: f64, w: f64, t0: f64 }
struct Leg { fly: bool, p: Vec<[f64; 2]>, a: f64, b: f64 }
struct Thread { a: [f64; 2], b: [f64; 2], t0: f64 }
pub struct Scene { map: Arc<Tex>, wood: Arc<Tex>, pub proj: Proj, cards: Vec<Card>, props: Vec<Prop>, pops: Vec<Pop>, legs: Vec<Leg>, threads: Vec<Thread>, van: Pop, plane: Prop, path: Glide, gobo: Gobo, dives: Vec<[f64; 4]>, dust: Vec<[f32; 5]>, pub len: f64, pub info: Vec<(String, f64, f64)>, tick: AtomicU64, fine: usize, pub live: bool, stage: Option<styles::Stage>, pub clicks: Vec<f64> }

/// frames of one clip, read in order through ffmpeg
struct Reader { ch: std::process::Child, i: i64, cur: Vec<u8>, last: Arc<Tex>, end: bool, made: i64 }
impl Drop for Reader { fn drop(&mut self) { let _ = self.ch.kill(); let _ = self.ch.wait(); } }
impl ClipOn {
    pub fn path_sound(&self) -> (std::path::PathBuf, f64) { self.sound.clone() }
    fn start(&self, at: f64) -> Option<Reader> {
        let vf = format!("fps=30,scale={}:{}:force_original_aspect_ratio=increase,crop={}:{},format=rgba", self.pw, self.ph, self.pw, self.ph);
        let ch = tool("ffmpeg").args(["-v", "error", "-ss", &format!("{:.3}", self.from + at), "-i"]).arg(&self.path).args(["-an", "-sn", "-vf", &vf, "-f", "rawvideo", "-"]).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).spawn().ok()?;
        Some(Reader { ch, i: (at * 30.) as i64 - 1, cur: vec![0; self.pw * self.ph * 4], last: Arc::new(Tex::new(Img::new(8, 8, [0, 0, 0, 255]))), end: false, made: -9 })
    }
    fn frame(&self, t: f64) -> Option<Arc<Tex>> {
        use std::io::Read; let n = ((t - self.t0).max(0.) * 30.) as i64; let mut g = self.reader.lock().unwrap();
        if g.as_ref().map_or(true, |r| n < r.i - 1 || n > r.i + 60) { *g = self.start(n as f64 / 30.); } let r = g.as_mut()?;
        while r.i < n && !r.end { let mut b = std::mem::take(&mut r.cur); let ok = r.ch.stdout.as_mut().unwrap().read_exact(&mut b).is_ok(); if ok { r.i += 1; r.cur = b; } else { r.end = true; r.cur = vec![]; } }
        if r.i < 0 || (r.i as f64) < (n as f64).min(0.) { return None; }
        if r.made != r.i && !r.cur.is_empty() { let i = Img { w: self.pw, h: self.ph, p: r.cur.chunks_exact(4).map(|c| [c[0], c[1], c[2], 255]).collect() }; r.last = Arc::new(Tex::down_to(i, 200)); r.made = r.i; }
        (r.made >= 0).then(|| r.last.clone())
    }
    fn close(&self) { if let Ok(mut g) = self.reader.try_lock() { *g = None; } }
}
/// how wide a clip is read: never wider than it was filmed
fn clip_px(live: bool, dive: bool, fine: usize, own: u32) -> usize { if live { return 640; } let b = if dive { 1920 } else { 1080 }; (own as usize).clamp(b, b * fine.min(2)) / 2 * 2 }
/// cut the picture to a shape, keeping the part that matters
fn crop(i: &RgbaImage, asp: f64, focus: Option<[f32; 2]>) -> RgbaImage { let (w, h) = (i.width() as f64, i.height() as f64); let f = focus.unwrap_or([0.5, if h > w { 0.40 } else { 0.47 }]); let (cw, ch) = if h / w > asp { (w, w * asp) } else { (h / asp, h) }; let x = (f[0] as f64 * w - cw / 2.).clamp(0., w - cw); let y = (f[1] as f64 * h - ch / 2.).clamp(0., h - ch); image::imageops::crop_imm(i, x as u32, y as u32, (cw as u32).max(1), (ch as u32).max(1)).to_image() }
fn shape_of(w: u32, h: u32) -> f64 { let a = h as f64 / w.max(1) as f64; if a > 1.12 { 1.0 } else if a > 0.85 { 0.9 } else { 0.667 } }
fn polaroid(pic: &RgbaImage, pw: usize, asp: f64, cap: &str) -> (Img, [f64; 4]) {
    let ph = (pw as f64 * asp) as usize; let b = (pw as f64 * 0.045) as usize; let low = (pw as f64 * if cap.is_empty() { 0.058 } else { 0.13 }) as usize; let (w, h) = (pw + 2 * b, ph + b + low); let mut o = paper(w, h, [248, 243, 233], 5);
    let q = if pic.width() as usize != pw { image::imageops::resize(pic, pw as u32, ph as u32, if pic.width() as usize > pw { image::imageops::FilterType::Triangle } else { image::imageops::FilterType::CatmullRom }) } else { pic.clone() };
    for y in 0..ph.min(q.height() as usize) { for x in 0..pw { let p = q.get_pixel(x as u32, y as u32).0; o.p[(y + b) * w + x + b] = [p[0], p[1], p[2], 255]; } }
    if !cap.is_empty() { let z = fit(F::Dance2, pw as f32 * 0.075, cap, pw as f32 * 0.94); text(&mut o, F::Dance2, z, w as f32 / 2., h as f32 - low as f32 / 2., 0.5, [38, 42, 60], 1., cap); }
    (o, [b as f64 / w as f64, b as f64 / h as f64, (b + pw) as f64 / w as f64, (b + ph) as f64 / h as f64])
}
fn title_card(e: &Event) -> Img {
    let plain = e.small.is_empty() && e.line1.is_empty() && e.line2.is_empty(); let big = if plain { 215. } else { 150. }; let (w, h) = (1400usize, if plain { 760usize } else { 940 }); let k = fine(); let kf = k as f32; let ki = k as i32; let mut o = paper_fine(w, h, PAPER, hash(&e.title), k); frame(&mut o, 26 * ki, 3 * ki, [190, 150, 96]); let c = w as f32 / 2.; let mw = w as f32 - 180.;
    let same = !e.has_place || fold(&e.place) == fold(&e.title); let chip = match (e.date.is_empty(), same) { (false, false) => format!("{} · {}", e.date, e.place), (false, true) => e.date.clone(), (true, false) => e.place.clone(), _ => String::new() };
    let tl = if width(F::Dance, big, &e.title) > mw { let mut z = if plain { 170. } else { 132. }; loop { let l = wrap(F::Dance, z, &e.title, mw); if l.len() <= 2 || z < 70. { break (z, l) } z -= 6.; } } else { (big, vec![e.title.clone()]) };
    let mut rows: Vec<(F, f32, [u8; 3], String, f32)> = vec![]; if !chip.is_empty() { rows.push((F::BeB, if plain { 60. } else { 46. }, BLUE, chip, if plain { 124. } else { 96. })); }
    for l in tl.1 { rows.push((F::Dance, tl.0, RED, l, tl.0 * 1.06)); } if !e.small.is_empty() { rows.push((F::PlayI, 56., BLUE, e.small.clone(), 84.)); } if !(e.line1.is_empty() && e.line2.is_empty()) { rows.push((F::Be, 10., INK, String::new(), 26.)); } for l in [&e.line1, &e.line2] { if !l.is_empty() { rows.push((F::Dance2, 78., INK, l.clone(), 98.)); } }
    let tot: f32 = rows.iter().map(|r| r.4).sum(); let mut y = h as f32 / 2. - tot / 2.; for (f, z, col, s, step) in rows { let z = fit(f, z, &s, mw); text(&mut o, f, z * kf, c * kf, (y + step / 2.) * kf, 0.5, col, 1., &s); y += step; } o
}
fn note(txt: &str, first: f32, rest: f32, col: [u8; 3], rule: bool, h: usize) -> Img {
    let w = 1400usize; let kk = fine(); let kf = kk as f32; let ki = kk as i32; let mut o = paper_fine(w, h, PAPER, hash(txt), kk); if rule { frame(&mut o, 26 * ki, 3 * ki, [190, 150, 96]); } let mw = w as f32 - 170.; let ls: Vec<&str> = txt.lines().filter(|l| !l.trim().is_empty()).collect(); let mut k = 1.;
    let rows = loop { let mut r: Vec<(f32, [u8; 3], String)> = vec![]; for (i, l) in ls.iter().enumerate() { let z = if i == 0 { first } else { rest } * k; for q in wrap(F::Dance, z, l, mw) { r.push((z, if i == 0 { col } else { INK }, q)); } } if r.iter().map(|q| q.0 * 1.18).sum::<f32>() < h as f32 - 130. || k < 0.4 { break r; } k *= 0.94; };
    let tot: f32 = rows.iter().map(|q| q.0 * 1.18).sum(); let mut y = h as f32 / 2. - tot / 2.; for (z, c, s) in rows { text(&mut o, F::Dance, z * kf, w as f32 / 2. * kf, (y + z * 0.59) * kf, 0.5, c, 1., &s); y += z * 1.18; } o
}
fn title_note(p: &Project) -> Img { let (w, h) = (1500usize, 820usize); let k = fine(); let kf = k as f32; let ki = k as i32; let mut o = paper_fine(w, h, PAPER, 77, k); frame(&mut o, 28 * ki, 3 * ki, [190, 150, 96]); frame(&mut o, 42 * ki, ki, [190, 150, 96]); let mut r = vec![]; if !p.over.is_empty() { r.push((F::BeB, 44f32, BLUE, p.over.clone(), 80f32)); } r.push((F::Dance, 190., RED, p.title.clone(), 220.)); if !p.year.is_empty() { r.push((F::Play, 150., NAVY, p.year.clone(), 180.)); } if !p.under.is_empty() { r.push((F::PlayI, 62., BLUE, p.under.clone(), 100.)); } let t: f32 = r.iter().map(|q| q.4).sum(); let mut y = h as f32 / 2. - t / 2.; for (f, z, c, s, st) in r { let z = fit(f, z, &s, w as f32 - 190.); text(&mut o, f, z * kf, w as f32 / 2. * kf, (y + st / 2.) * kf, 0.5, c, 1., &s); y += st; } o }

macro_rules! art { ($($n:literal),*) => { fn art_bytes(n: &str) -> Option<&'static [u8]> { match n { $($n => Some(include_bytes!(concat!("../assets/", $n, ".png"))),)* _ => None } } } }
art!("pine", "pine2", "red", "gold", "green", "marigold", "lotus", "leaf", "shell", "candle", "cup", "heart", "van", "plane", "pop_city", "pop_castle", "pop_beach", "pop_church", "pop_pagoda", "pop_house", "pop_camp", "pop_boat", "pop_turtle", "pop_dragon", "pop_oldtown", "pop_peaks", "pop_hills", "pop_market");
pub const LANDMARKS: &[(&str, &str)] = &[("none", "None"), ("city", "City"), ("house", "House"), ("oldtown", "Old town"), ("market", "Market hall"), ("pagoda", "Pagoda"), ("church", "Church"), ("castle", "Castle"), ("beach", "Beach"), ("boat", "Boat"), ("peaks", "Karst peaks"), ("hills", "Green hills"), ("camp", "Camping"), ("turtle", "Turtle Tower (Hà Nội)"), ("dragon", "Dragon Bridge (Đà Nẵng)")];
pub fn art_img(n: &str) -> Option<RgbaImage> { art_bytes(n).and_then(|b| image::load_from_memory(b).ok()).map(|i| i.to_rgba8()) }
fn sprite(n: &str) -> (Arc<Tex>, Arc<Tex>) {
    static C: std::sync::OnceLock<Mutex<std::collections::HashMap<String, (Arc<Tex>, Arc<Tex>)>>> = std::sync::OnceLock::new(); let c = C.get_or_init(Default::default); if let Some(v) = c.lock().unwrap().get(n) { return v.clone(); }
    let i = art_img(n).unwrap_or_else(|| RgbaImage::new(8, 8)); let k = 260. / i.width() as f32; let (sw, sh) = (260u32, ((i.height() as f32 * k) as u32).max(1)); let q = image::imageops::resize(&i, sw, sh, image::imageops::FilterType::Triangle); let pad = 40u32; let mut a = image::GrayImage::new(sw + 2 * pad, sh + 2 * pad); for (x, y, p) in q.enumerate_pixels() { a.put_pixel(x + pad, y + pad, image::Luma([p.0[3]])); } let a = image::imageops::blur(&a, 8.); let s = Img { w: a.width() as usize, h: a.height() as usize, p: a.pixels().map(|p| [0, 0, 0, p.0[0]]).collect() };
    let v = (Arc::new(Tex::new(Img::from_rgba(&i))), Arc::new(Tex::new(s))); c.lock().unwrap().insert(n.into(), v.clone()); v
}
fn prop(n: &str, x: f64, y: f64, w: f64, r: f64, z: f64) -> Prop { let (t, s) = sprite(n); Prop { t, s, x, y, w, r, z } }
fn pop(n: &str, x: f64, y: f64, w: f64, t0: f64) -> Pop { let (t, s) = sprite(n); Pop { t, s, x, y, w, t0 } }

/// the beat grid: story time is counted in beats, and each beat falls on a moment of the music
pub struct Beats { pub t: Vec<f64>, pub step: f64 }
impl Beats { pub fn even(step: f64) -> Beats { Beats { t: vec![0.], step } } pub fn at(&self, b: f64) -> f64 { let n = self.t.len() - 1; if b <= 0. { return b * self.step; } let i = b as usize; if i >= n { self.t[n] + (b - n as f64) * self.step } else { self.t[i] + (self.t[i + 1] - self.t[i]) * (b - i as f64) } } }
pub const PACE: [(&str, f64); 3] = [("Slow and calm", 0.98), ("Medium", 0.8), ("Lively", 0.64)];

struct Job { path: std::path::PathBuf, focus: Option<[f32; 2]>, cap: String, asp: f64, w: f64, x: f64, y: f64, r: f64, z: f64, t0: f64, clip: Option<(f64, f64, f64, bool, usize)> }
pub fn build(p: &Project, w: &World, beats: &Beats, quality: f64, pr: &media::Progress, steady: &(dyn Fn(usize, f64, f64) -> Option<std::path::PathBuf> + Sync)) -> Result<Scene, String> {
    let ev: Vec<&Event> = p.events.iter().filter(|e| e.on && (!e.picks.is_empty() || e.clip.is_some())).collect(); if ev.is_empty() { return Err(tr("There is nothing to show yet. Add photos, and keep at least one event switched on.").into()); }
    let fine = if quality > 2.9 { 3 } else if quality > 1.4 { 2 } else { 1 }; set_fine(fine);
    if p.style != "map" { if let Some(s) = styles::index(&p.style) { return styles::build(p, s, &ev, beats, quality, pr, steady); } }
    let live = quality < 0.6; let proj = Proj::new(area_box(p, w)); let (mw, mh) = (proj.w, proj.h); let ld = 1.5; // a print needs 1.5 s to settle
    pr.say(tr("Painting the map…")); let ppu = (340. * quality).min(([46e6, 110e6, 160e6][fine - 1] / (mw * mh)).sqrt()); let map = Arc::new(Tex::new(paint(p, w, &proj, ppu, true))); if pr.stop.load(Relaxed) { return Err("Stopped".into()); }
    let wd = image::load_from_memory(if p.wood == "dark" { include_bytes!("../assets/wood_dark.jpg") } else { include_bytes!("../assets/wood_light.jpg") }).map_err(|e| e.to_string())?.to_rgba8(); let mut wt = Tex::new(Img::from_rgba(&wd)); wt.reflect = true;
    // places on the table: columns left and right of the map
    let n = ev.len(); let rows = if n <= 2 { 1 } else if n <= 4 { 2 } else if n <= 6 { 3 } else if n <= 18 { 4 } else if n <= 48 { 6 } else { 8 }; let cols = (n as f64 / rows as f64 / 2.).ceil() as usize; let cx = |k: usize| mw / 2. + 5.4 + 9.8 * k as f64; let ry = |r: usize| (r as f64 - (rows as f64 - 1.) / 2.) * 7.8;
    let mut slots: Vec<[f64; 2]> = vec![]; for k in 0..cols { for r in 0..rows { for s in [-1., 1.] { slots.push([s * cx(k), ry(r)]); } } }
    let pin = |e: &Event| -> Option<[f64; 2]> { let g = proj.geo(e.lon, e.lat); (e.has_place && proj.inside(g, 0.15)).then_some(g) };
    let mut rng = Rng(0x51ED_270B); for _ in 0..9 { rng.f(); } let mut keys: Vec<Key> = vec![]; let mut key = |b: f64, x: f64, y: f64, d: f64, p: f64, a: f64| keys.push(Key { t: beats.at(b), x, y, d, p, a });
    let mut cards: Vec<Card> = vec![]; let mut jobs: Vec<Job> = vec![]; let (mut legs, mut threads, mut pops, mut dives, mut info) = (vec![], vec![], vec![], vec![], vec![]);
    let paper_card = |im: Img, x: f64, y: f64, w: f64, r: f64, z: f64, t0: f64| -> Card { let t = Arc::new(Tex::new(im)); Card { x, y, w, h: w * t.aspect(), r, z, t0, face: Face::Ready(t), clip: None } };
    let top = -mh / 2. - 3.9; let mut b = 0.;
    if !p.letter.trim().is_empty() { let c = paper_card(note(&p.letter, 118., 104., NAVY, false, 900), -4.0, top, 5.2, -4., 0.05, -9.); key(0., c.x, c.y, c.w * 1.42, 22., 3.); key(4.6, c.x + 0.05, c.y, c.w * 1.33, 21., 3.); cards.push(c); b = 6.6; }
    { let x = if b > 0. { 3.4 } else { 0. }; let c = paper_card(title_note(p), x, top - 0.1, 5.6, 2., 0.05, if b > 0. { beats.at(b) - ld } else { -9. }); key(b, c.x, c.y, c.w * 1.36, 20., -1.6); key(b + 3.0, c.x + 0.04, c.y, c.w * 1.29, 19., -1.6); cards.push(c); b += 5.2; }
    let whole = (mw / 0.9326).max(mh / 0.5246) * 1.06; key(b, 0., 0., whole, 10., 0.); key(b + 1.8, 0., 0., whole * 0.98, 10., 0.); b += 4.2;
    let mut prev: Option<[f64; 2]> = None; let mut pos: Option<[f64; 2]> = None; let mut shown: Vec<[f64; 2]> = vec![]; let all: Vec<[f64; 2]> = ev.iter().filter_map(|e| pin(e)).collect();
    for (ei, e) in ev.iter().enumerate() {
        let b0 = b; let g = pin(e);
        if let Some(c) = g {
            let moved = prev.map(|q| (q[0] - c[0]).hypot(q[1] - c[1])); let newp = !shown.iter().any(|q| (q[0] - c[0]).hypot(q[1] - c[1]) < 0.12);
            let place_pop = |pops: &mut Vec<Pop>, t0: f64| { if e.landmark == "none" || !newp { return; } let wd = 1.35; let a = sprite(&format!("pop_{}", e.landmark)).0.aspect() * wd * 0.55;
                for (dx, dy) in [(0., -0.24), (-0.85, 0.12), (0.85, 0.12), (-0.95, -0.4), (0.95, -0.4), (0., 1.05)] { let (x, y) = (c[0] + dx, c[1] + dy); if x.abs() > mw / 2. - 0.7 || y.abs() > mh / 2. - 0.3 { continue; } let hit = |q: &[f64; 2]| (q[0] - x).abs() < wd * 0.55 && q[1] < y + 0.12 && q[1] > y - a - 0.05; if all.iter().any(hit) || pops.iter().any(|q: &Pop| (q.x - x).abs() < (q.w + wd) * 0.42 && (q.y - y).abs() < 0.55) { continue; } pops.push(pop(&format!("pop_{}", e.landmark), x, y, wd, t0)); break; } };
            match moved { Some(d) if d > 0.45 && e.travel != "none" => {
                let q = prev.unwrap(); let kmd = ev[..ei].iter().rev().find(|x| pin(x).is_some()).map_or(0., |x| km((x.lat, x.lon), (e.lat, e.lon))); let fly = match e.travel.as_str() { "plane" => true, "road" => false, _ => kmd > 420. };
                let m = [(q[0] + c[0]) / 2., (q[1] + c[1]) / 2.]; let fit = (((q[0] - c[0]).abs() + 2.6) / 0.86).max(((q[1] - c[1]).abs() + 2.4) / 0.46).clamp(5.4, whole);
                let z = d.min(1.) * if fly { 0.20 } else { 0.10 } * if ei % 2 == 0 { 1. } else { -1. }; let nrm = [-(c[1] - q[1]) * z, (c[0] - q[0]) * z]; let nn = 240; let pth: Vec<[f64; 2]> = (0..=nn).map(|i| { let u = i as f64 / nn as f64; let s = 4. * u * (1. - u) * if fly { 1. } else { 0.6 + 0.5 * (u * 9. + ei as f64).sin() * 0.5 }; [q[0] + (c[0] - q[0]) * u + nrm[0] * s, q[1] + (c[1] - q[1]) * u + nrm[1] * s] }).collect();
                let long = (d / 9.).min(1.); key(b, q[0] * 0.45 + m[0] * 0.55, q[1] * 0.45 + m[1] * 0.55 - 0.1, fit * 0.96, 18., -1.); let (ta, tb) = (b + 0.2, b + 3.0 + 0.9 * long); key(tb - 0.3, c[0] * 0.55 + m[0] * 0.45, c[1] * 0.55 + m[1] * 0.45 - 0.1, fit * 0.9, 18., 1.); legs.push(Leg { fly, p: pth, a: beats.at(ta), b: beats.at(tb) });
                place_pop(&mut pops, beats.at(tb - 0.5)); if fit > 9. { key(tb + 1.5, c[0], c[1] - 0.2, 6.0, 20., 0.); key(tb + 2.2, c[0], c[1] - 0.2, 5.9, 20., 0.); b = tb + 4.6; } else { b = tb + 2.2; } }
              _ => { if newp { key(b, c[0], c[1] - 0.25, 6.6, 20., 0.); key(b + 1.8, c[0], c[1] - 0.25, 6.2, 20., 0.); place_pop(&mut pops, beats.at(b) - 0.4); b += 4.; } else { b += 0.4; } } }
            if newp { shown.push(c); } prev = Some(c);
        } else { b += 1.0; }
        // the nearest free place on the table
        let sc = |s: &[f64; 2]| g.map_or(0., |c| (s[0] - c[0]).hypot(s[1] - c[1])) + pos.map_or(0., |c| 0.45 * (s[0] - c[0]).hypot(s[1] - c[1])) + 0.25 * s[0].abs(); let i = (0..slots.len()).min_by(|a, b| sc(&slots[*a]).total_cmp(&sc(&slots[*b]))).unwrap(); let c = slots.remove(i); pos = Some(c);
        let clip = e.clip.filter(|i| p.items[*i].dur > 1.5); let np = e.picks.len().min(if clip.is_some() { 5 } else { 6 }); let tot = np + clip.is_some() as usize;
        let (tx, ty, tw) = if tot <= 1 { (-2.3, 0., 4.3) } else { (-2.55, -1.55, 4.1) }; let tc = paper_card(title_card(e), c[0] + tx, c[1] + ty, tw, rng.r(-4., 4.) as f64, 0.04, beats.at(b) - ld);
        if let Some(q) = g { threads.push(Thread { a: q, b: [tc.x, tc.y - tc.h / 2. + 0.18], t0: beats.at(b - 2.) }); }
        key(b, tc.x, tc.y, tw * 1.42, 22., -tc.r * 0.6); key(b + 3., tc.x + 0.03, tc.y, tw * 1.35, 21.5, -tc.r * 0.6); cards.push(tc); b += 5.;
        let off: &[(f64, f64)] = match tot { 0 | 1 => &[(2.45, 0.05)], 2 => &[(2.5, -1.7), (0.1, 1.95)], 3 => &[(2.6, -1.75), (2.35, 1.85), (-2.1, 2.0)], 4 => &[(2.7, -1.8), (3.0, 1.75), (0.1, 2.1), (-3.0, 1.95)], 5 => &[(1.9, -2.2), (4.0, -0.5), (3.0, 2.0), (0.2, 2.1), (-3.0, 1.95)], _ => &[(1.5, -2.3), (4.0, -1.7), (3.9, 0.9), (1.7, 2.3), (-0.9, 2.2), (-3.3, 1.95)] };
        let k = match tot { 0 | 1 => 1.25, 2 => 1.12, 3 => 1.05, 4 => 0.93, 5 => 0.8, _ => 0.76 };
        for (j, id) in e.picks.iter().take(np).enumerate() { let it = &p.items[*id]; let asp = shape_of(it.w, it.h); let wd = if asp > 0.8 { 2.75 } else { 3.3 } * k; let cap = if j == 0 && tot > 1 && !e.line1.is_empty() { String::new() } else { String::new() }; let (x, y) = (c[0] + off[j].0, c[1] + off[j].1); let r = rng.r(-6., 6.) as f64; let last = j + 1 == np && clip.is_none();
            let h = wd * (asp + 0.045 + 0.058) / 1.09; let d = (wd / 0.932 / 0.80).max(h / 0.524 / 0.86); jobs.push(Job { path: it.path.clone(), focus: it.focus, cap, asp, w: wd, x, y, r, z: 0.05 + 0.03 * j as f64 + 0.001 * ei as f64, t0: beats.at(b) - ld, clip: None });
            let hd = if last { 2.1 } else { 1.65 }; key(b, x, y + 0.02 * h, d * 1.03, 22., -r * 0.55); key(b + hd, x + 0.02, y + 0.02 * h, d * 0.99, 21.5, -r * 0.55); b += if last { 4. } else { 3. }; }
        if let Some(id) = clip { let it = &p.items[id]; let wide = it.w as f64 > it.h as f64 * 1.2; let asp = if wide { 0.5625 } else { 1.0 }; let wd = if wide { 3.4 } else { 2.9 } * k; let (x, y) = (c[0] + off[tot - 1].0, c[1] + off[tot - 1].1); let r = rng.r(-4., 4.) as f64; let room = (it.dur as f64 - e.clip_at as f64 - 1.4).max(1.0); let mut hold = 4.9f64; while beats.at(b + hold) - beats.at(b) < 4.6 { hold += 1.; } while beats.at(b + hold) - beats.at(b) > room && hold > 1.4 { hold -= 0.25; }
            let (a0, a1) = (beats.at(b), beats.at(b + hold)); let th = (asp + 0.045 + 0.058) / 1.09; let pw = wd / 1.09; let cy = -wd * th / 2. + pw * (0.045 + asp / 2.); let (_, v) = rot(r); let (fx, fy) = (x + v[0] * cy, y + v[1] * cy);
            let d = if wide { (pw / 0.9326).min(pw * asp / 0.5246) * 0.992 } else { pw * asp / 0.5246 * 1.06 }; key(b, fx, fy, d, 0., -r); key(b + hold, fx, fy, d, 0., -r); if wide { dives.push([a0 - 0.55, a0 - 0.05, a1 + 0.05, a1 + 0.6]); }
            jobs.push(Job { path: it.path.clone(), focus: None, cap: String::new(), asp, w: wd, x, y, r, z: 0.17, t0: a0 - ld, clip: Some((e.clip_at as f64, a0 - 0.9, a1 + 1.0, wide, id)) }); b += hold + 2.1; }
        info.push((e.title.clone(), beats.at(b0), beats.at(b)));
    }
    let ends: Vec<&String> = p.ends.iter().filter(|s| !s.trim().is_empty()).collect(); let ne = ends.len(); let bot = mh / 2. + 4.0; b += 0.8;
    for (i, s) in ends.iter().enumerate() { let x = (i as f64 - (ne as f64 - 1.) / 2.) * 5.2; let r = [-3., 2., -2., 3.][i % 4]; let c = paper_card(note(s, 128., 104., if i % 2 == 0 { RED } else { NAVY }, true, 680), x, bot, 4.8, r, 0.04, beats.at(b) - ld); key(b, x, bot, 4.8 * 1.30, 24., -r * 0.6); key(b + 3.6, x + 0.04, bot, 4.8 * 1.25, 23., -r * 0.6); cards.push(c); b += 5.4; }
    let used_cols = cols as f64; let halfw = mw / 2. + 5.4 + 9.8 * (used_cols - 1.) + 5.2; let halfh = (mh / 2. + if ne > 0 { 6.4 } else { 1. }).max(rows as f64 * 3.9 + 0.5).max(mh / 2. + 6.6); let far = (halfw / 0.4663).max(halfh / 0.2623) * 1.02;
    key(b + 3.6, 0., 0.2, far * 0.97, 4., 0.); key(b + 9.5, 0., 0.1, far, 3., 0.); let len = beats.at(b + 9.5) + 2.8;
    // photos and clips
    pr.total.store(jobs.len().max(1), Relaxed); pr.done.store(0, Relaxed); pr.say(tr("Preparing the pictures…"));
    let made: Vec<Result<Card, String>> = jobs.into_par_iter().map(|j| {
        if pr.stop.load(Relaxed) { return Err("Stopped".into()); } let ck = j.clip; let pic = media::open_image(&j.path, if ck.is_some() { 900 } else { 620 }, ck.map_or(0., |c| c.0 as f32)).ok_or(trf("Can't open {0}", &[format!("{}", j.path.display())]))?; let pic = crop(&pic, j.asp, j.focus); let (im, rc) = polaroid(&pic, 440, j.asp, &j.cap); let small = Arc::new(Tex::new(im)); let h = j.w * small.aspect(); pr.done.fetch_add(1, Relaxed);
        let clip = ck.map(|(from, t0, t1, dive, item)| { let pw = clip_px(live, dive, fine, p.items[item].w); let ph = (pw as f64 * j.asp) as usize / 2 * 2; let (path, from) = match steady(item, from, t1 - t0 + 0.6) { Some(q) => (q, 0.), None => (j.path.clone(), from) }; ClipOn { sound: (j.path.clone(), ck.unwrap().0), path, from, t0, t1, rect: rc, pw, ph, dive, item, reader: Mutex::new(None) } });
        Ok(Card { x: j.x, y: j.y, w: j.w, h, r: j.r, z: j.z, t0: j.t0, face: Face::Photo { dress: styles::Dress::Polaroid, path: j.path, focus: j.focus, asp: j.asp, cap: j.cap, small, full: Mutex::new((None, 0)) }, clip })
    }).collect();
    for c in made { match c { Ok(c) => cards.push(c), Err(e) => { if pr.stop.load(Relaxed) { return Err(e); } log(&e); } } }
    cards.sort_by(|a, b| a.t0.total_cmp(&b.t0)); for (i, c) in cards.iter_mut().enumerate() { c.z += i as f64 * 1e-5; }
    // small things around the prints
    let mut props = vec![]; if p.decor != "none" { let xm = p.decor == "christmas"; let small: &[(&str, f64)] = if xm { &[("red", 1.3), ("gold", 1.2), ("pine", 2.6), ("candle", 1.4), ("green", 1.2), ("pine2", 2.5), ("heart", 0.8)] } else { &[("lotus", 1.6), ("marigold", 1.4), ("leaf", 1.5), ("shell", 1.1), ("marigold", 1.2), ("heart", 0.7)] }; let mut i = 0; let mut put = |props: &mut Vec<Prop>, x: f64, y: f64, k: f64, rng: &mut Rng| { let (n, w) = small[i % small.len()]; i += 1; props.push(prop(n, x, y, w * k, rng.r(-180., 180.) as f64, 0.15)); };
        for k in 0..cols { for r in 0..=rows { let y = (r as f64 - rows as f64 / 2.) * 7.8; for s in [-1., 1.] { if k == 0 || r % 2 == 0 { put(&mut props, s * (cx(k) - 5.0 + 0.2 * rng.f() as f64), y + rng.r(-0.2, 0.2) as f64, 1., &mut rng); } if r > 0 && r < rows { put(&mut props, s * (cx(k) + 0.4), y, 0.85, &mut rng); } } } }
        for (sx, sy) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] { put(&mut props, sx * (mw / 2. - 0.2).min(8.2), sy * (mh / 2. + 1.5), 1.05, &mut rng); put(&mut props, sx * (mw / 2. + 0.2).max(8.6), sy * (mh / 2. + 5.6), 1.2, &mut rng); }
        if p.decor == "christmas" { for (sx, sy) in [(-1f64, -1f64), (1., -1.), (-1., 1.), (1., 1.)] { let (x, y) = (halfw + 0.6, halfh - 0.6); let a = if sx < 0. { 30. * -sy } else { 180. - 30. * -sy }; props.push(prop("pine", sx * x, sy * y, 6.2, a, 0.15)); props.push(prop("pine2", sx * (x + 0.8), sy * (y - 3.4), 5.4, a + 40. * -sy * -sx, 0.15)); props.push(prop(if sx * sy > 0. { "red" } else { "gold" }, sx * (x - 0.4), sy * (y - 1.7), 1.9, 10., 0.4)); } } }
    let mut r = Rng(99991); for _ in 0..9 { r.f(); } let dust = (0..46).map(|_| [r.f(), r.f(), r.r(0.4, 1.), r.r(0., 6.28), r.r(1.2, 3.2)]).collect(); let (vt, vs) = sprite("van"); let (pt, ps) = sprite("plane");
    pops.sort_by(|a, b| a.y.total_cmp(&b.y));
    Ok(Scene { map, wood: Arc::new(wt), proj, cards, props, pops, legs, threads, van: Pop { t: vt, s: vs, x: 0., y: 0., w: 0.62, t0: -9. }, plane: Prop { t: pt, s: ps, x: 0., y: 0., w: 1., r: 0., z: 1. }, path: Glide::new(keys, len), gobo: Gobo::new(3), dives, dust, len, info, tick: AtomicU64::new(0), fine, live, stage: None, clicks: vec![] })
}
impl Scene {
    pub fn clips(&self) -> Vec<&ClipOn> { self.cards.iter().filter_map(|c| c.clip.as_ref()).collect() }
    fn face(&self, c: &Card, px: f64, tick: u64) -> Arc<Tex> {
        match &c.face { Face::Ready(t) => t.clone(), Face::Photo { path, focus, asp, cap, dress, small, full } => {
            if self.live || px < 520. || c.clip.is_some() { if px < 300. { if let Ok(mut f) = full.try_lock() { if f.0.is_some() && tick > f.1 + 240 { f.0 = None; } } } return small.clone(); }
            let mut f = full.lock().unwrap(); f.1 = tick;
            // for 4K and 8K: as many pixels as this picture needs now, so that a wide view of a hundred photos fits in memory
            let top = [1900usize, 3600, 5600][self.fine - 1]; let need = if self.fine == 1 { top } else { [1100, 1900, 3600, 5600].into_iter().find(|n| *n as f64 >= px * 0.95).unwrap_or(5600).min(top) };
            let bad = f.0.as_ref().map_or(true, |(t, n)| *n < need || (*n > need && t.w() > px * 2.6)); if bad { if let Some(i) = media::open_image(path, (need as u32 * 5 / 4).max(2400).min(if need < 1900 { 1500 } else { u32::MAX }), 0.) { let i = crop(&i, *asp, *focus); let pw = (i.width() as usize).clamp(440, need); f.0 = Some((Arc::new(Tex::new(styles::dressed(*dress, &i, pw, *asp, cap).0)), need)); } }
            f.0.as_ref().map(|t| t.0.clone()).unwrap_or(small.clone()) } }
    }
    fn draw_card(&self, o: &mut Vec<Op>, cam: &Cam, c: &Card, t: f64, tick: u64) {
        let u = (t - c.t0) / 1.5; if u <= 0. { return; } let e = ease_out(u); let z = c.z + (1. - e) * 0.9; let r = c.r + (1. - e) * 7.; let op = (u * 2.2).min(1.) as f32; let (cx, cy) = (c.x + (1. - e) * 0.5, c.y - (1. - e) * 0.3); let (uu, vv) = rot(r); let p0 = |x: f64, y: f64, z: f64| add([x, y, z], add(mul(uu, -c.w / 2.), mul(vv, -c.h / 2.)));
        let Some(q) = Quad::new(cam, p0(cx, cy, z), mul(uu, c.w), mul(vv, c.h)) else { return }; let px = q.px;
        let s = (0.05 + z * 0.16) as f64; let pw = 4. * s; let sh = add([cx + 0.42 * z + 0.02, cy + 0.30 * z + 0.03, 0.001], add(mul(uu, -(c.w + pw) / 2.), mul(vv, -(c.h + pw) / 2.))); if let Some(k) = Quad::new(cam, sh, mul(uu, c.w + pw), mul(vv, c.h + pw)) { o.push(Op::Shadow { q: k, w: c.w as f32, h: c.h as f32, s: s as f32, op: 0.62 * op / (1. + z as f32 * 0.5) }); }
        o.push(Op::Tex { q, t: self.face(c, px, tick), op, shade: 1. });
        if let Some(k) = &c.clip { if t >= k.t0 && t <= k.t1 + 2. { let tt = t.min(k.t1); if let Some(x) = k.frame(tt) { let a = add(p0(cx, cy, z), add(mul(uu, c.w * k.rect[0]), mul(vv, c.h * k.rect[1]))); if let Some(q) = Quad::new(cam, a, mul(uu, c.w * (k.rect[2] - k.rect[0])), mul(vv, c.h * (k.rect[3] - k.rect[1]))) { let g = (ss((t - k.t0) / 0.5) * (1. - ss((t - k.t1 - 1.2) / 0.8))) as f32; o.push(Op::Tex { q, t: x, op: g, shade: 1. }); } } } else if t > k.t1 + 2. { k.close(); } }
    }
    fn draw_prop(o: &mut Vec<Op>, cam: &Cam, p: &Prop, x: f64, y: f64, w: f64, r: f64, z: f64) { let (u, v) = rot(r); let h = w * p.t.aspect(); let k = w * p.s.w() / (p.s.w() - 80.); let kh = k * p.s.aspect(); let sz = |cx: f64, cy: f64, z: f64, w: f64, h: f64| Quad::new(cam, add([cx, cy, z], add(mul(u, -w / 2.), mul(v, -h / 2.))), mul(u, w), mul(v, h)); if let Some(q) = sz(x + 0.546 * z, y + 0.39 * z, 0.001, k, kh) { o.push(Op::Tex { q, t: p.s.clone(), op: 0.5, shade: 0. }); } if let Some(q) = sz(x, y, z * 0.3, w, h) { o.push(Op::Tex { q, t: p.t.clone(), op: 1., shade: 1. }); } }
    fn draw_pop(o: &mut Vec<Op>, cam: &Cam, p: &Pop, x: f64, y: f64, t: f64, ang: f64) { let u = (t - p.t0) / 1.7; if u <= 0. { return; } let a = (ang * ss(u)).max(2.).to_radians(); let h = p.w * p.t.aspect(); let b = [x - p.w / 2., y, 0.01]; let tp = add(b, [0., -a.cos() * h, a.sin() * h]); let uu = [p.w, 0., 0.];
        let t2 = [tp[0] + 0.42 * tp[2] * 1.2, tp[1] - 0.06 * tp[2], 0.005]; let (k, q) = (80. / (p.s.w() - 80.), 80. / (p.s.h() - 80.)); let dn = sub([b[0], b[1], 0.005], t2); let s0 = add(t2, add(mul(uu, -k / 2.), mul(dn, -q / 2.))); if let Some(m) = Quad::new(cam, s0, mul(uu, 1. + k), mul(dn, 1. + q)) { o.push(Op::Tex { q: m, t: p.s.clone(), op: 0.42 * (u as f32 * 3.).min(1.), shade: 0. }); } if let Some(m) = Quad::new(cam, tp, uu, sub(b, tp)) { o.push(Op::Tex { q: m, t: p.t.clone(), op: (u as f32 * 3.).min(1.), shade: 0.8 + 0.2 * (a.sin() as f32 + 0.05).min(1.) }); } }
    fn line(cam: &Cam, p: &[[f64; 2]], z: f64, wd: f64, min: f32, c: [f32; 3], dash: bool) -> Op { let mut v: Vec<[f32; 3]> = vec![]; let k = cam.h as f32 / 1080.; let gap = if dash { 0. } else { 7. * k }; let q: Vec<_> = p.iter().filter_map(|q| cam.px([q[0], q[1], z])).collect(); for (i, (x, y, d)) in q.iter().enumerate() { let n = [*x as f32, *y as f32, ((wd * cam.f / d) as f32).max(min * k)]; if v.last().map_or(true, |l| (l[0] - n[0]).hypot(l[1] - n[1]) >= gap) || i + 1 == q.len() { v.push(n); } } Op::Line { p: v, c, dash, op: 1. } }
    pub fn frame(&self, t: f64, w: usize, h: usize) -> Vec<[f32; 4]> {
        if let Some(s) = &self.stage { return s.frame(self, t, w, h); } let v = self.path.at(t); let cam = Cam::new(v[0], v[1], v[2], v[3].max(0.), v[4], w, h); let tick = self.tick.fetch_add(1, Relaxed); let dive = self.dives.iter().map(|d| ss((t - d[0]) / (d[1] - d[0])) * ss((d[3] - t) / (d[3] - d[2]))).fold(0., f64::max); let mut o: Vec<Op> = vec![]; let (mw, mh) = (self.proj.w, self.proj.h);
        if dive < 0.999 {
            // the table reaches as far as the camera sees
            let (g0, g1) = cam.ground(-0.02); let (gw, gh) = (g1[0] - g0[0], g1[1] - g0[1]); if let Some(q) = Quad::new(&cam, [g0[0], g0[1], -0.02], [gw, 0., 0.], [0., gh, 0.]) { o.push(Op::Tex { q: q.window([(g0[0] + 23.) / 46., (g0[1] + 15.5) / 31.], [gw / 46., gh / 31.]), t: self.wood.clone(), op: 1., shade: 1. }); }
            let s = 0.13; let pw = 4. * s; if let Some(q) = Quad::new(&cam, [-(mw + pw) / 2. + 0.1, -(mh + pw) / 2. + 0.1, -0.01], [mw + pw, 0., 0.], [0., mh + pw, 0.]) { o.push(Op::Shadow { q, w: mw as f32, h: mh as f32, s: s as f32, op: 0.6 }); }
            if let Some(q) = Quad::new(&cam, [-mw / 2., -mh / 2., 0.], [mw, 0., 0.], [0., mh, 0.]) { o.push(Op::Tex { q, t: self.map.clone(), op: 1., shade: 1. }); }
            for l in &self.legs { if t <= l.a { continue; } let n = ((ss((t - l.a) / (l.b - l.a)) * (l.p.len() - 1) as f64) as usize + 1).max(2).min(l.p.len()); if l.fly { o.push(Self::line(&cam, &l.p[..n].iter().step_by(4).copied().collect::<Vec<_>>(), 0.004, 0.035, 2., [190., 70., 60.], true)); } else { o.push(Self::line(&cam, &l.p[..n], 0.004, 0.075, 3., [140., 70., 20.], false)); o.push(Self::line(&cam, &l.p[..n], 0.004, 0.05, 2., [255., 190., 60.], false)); } }
            for p in &self.props { Self::draw_prop(&mut o, &cam, p, p.x, p.y, p.w, p.r, p.z); }
            for q in &self.threads { let u = ss(t - q.t0); if u <= 0. { continue; } let m = 0.10 * (q.b[0] - q.a[0]).hypot(q.b[1] - q.a[1]); let pt = |k: f64| { let i = 1. - k; [i * i * q.a[0] + 2. * k * i * (q.a[0] + q.b[0]) / 2. + k * k * q.b[0], i * i * q.a[1] + 2. * k * i * ((q.a[1] + q.b[1]) / 2. + m) + k * k * q.b[1]] }; let n = ((u * 60.) as usize).max(1); let l: Vec<_> = (0..=n).map(|i| pt(i as f64 / 60.)).collect(); let sh: Vec<_> = l.iter().map(|p| [p[0] + 0.03, p[1] + 0.035]).collect(); o.push(Self::line(&cam, &sh, 0.004, 0.028, 1., [60., 48., 40.], false)); o.push(Self::line(&cam, &l, 0.03, 0.026, 1., [196., 44., 48.], false)); }
        }
        for c in &self.cards { if dive >= 0.999 && c.clip.is_none() { continue; } self.draw_card(&mut o, &cam, c, t, tick); }
        if dive < 0.999 {
            for q in &self.threads { if t < q.t0 + 0.9 { continue; } for p in [q.a, q.b] { if let Some((x, y, d)) = cam.px([p[0], p[1], 0.12]) { let r = (0.085 * cam.f / d) as f32; let (x, y) = (x as f32, y as f32); if r > 0.7 { let g = ((t - q.t0 - 0.9) * 4.).min(1.) as f32; for (dx, dy, k, c) in [(0.5, 0.6, 1., [80f32, 60., 50.]), (0., 0., 1., [190., 36., 40.]), (-0.3, -0.35, 0.33, [250., 190., 190.])] { o.push(Op::Disc { x: x + r * dx, y: y + r * dy, r: r * k, c, op: g, soft: false }); } } } } }
            let mut van = None; let mut fly = None; for l in &self.legs { if t < l.a - 0.4 || t > l.b + 0.9 { continue; } let u = ss((t - l.a) / (l.b - l.a)); let f = u * (l.p.len() - 1) as f64; let i = (f as usize).min(l.p.len() - 2); let g = f - i as f64; let p = [l.p[i][0] + (l.p[i + 1][0] - l.p[i][0]) * g, l.p[i][1] + (l.p[i + 1][1] - l.p[i][1]) * g]; if l.fly { let a = l.p[i.saturating_sub(3)]; let b = l.p[(i + 4).min(l.p.len() - 1)]; let li = (std::f64::consts::PI * u).sin(); let k = (1. + 0.35 * li) * ((t - l.a + 0.4) / 0.4).min((l.b + 0.9 - t) / 0.4).min(1.); fly = Some((p, k.max(0.02), (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees(), 0.12 + 1.5 * li)); } else { van = Some(p); } }
            let mut dv = van.is_none(); for p in &self.pops { if !dv { if let Some(q) = van { if q[1] < p.y { Self::draw_pop(&mut o, &cam, &self.van, q[0] + 0.12, q[1] + 0.02, t, 74.); dv = true; } } } Self::draw_pop(&mut o, &cam, p, p.x, p.y, t, 78.); } if !dv { let q = van.unwrap(); Self::draw_pop(&mut o, &cam, &self.van, q[0] + 0.12, q[1] + 0.02, t, 74.); }
            if let Some((p, k, r, z)) = fly { Self::draw_prop(&mut o, &cam, &self.plane, p[0], p[1], k, r, z); }
            let sc = h as f32 / 1080.; let g = 1. - dive as f32; for m in &self.dust { let z = m[2]; let x = ((m[0] + cam.c[0] as f32 * 0.05 * z + t as f32 * 0.006).rem_euclid(1.1) - 0.05) * w as f32; let y = ((m[1] + cam.c[1] as f32 * 0.06 * z - t as f32 * 0.010 * z + 0.02 * (t as f32 * 0.6 + m[3]).sin()).rem_euclid(1.1) - 0.05) * h as f32; let l = (20. + 16. * (t as f32 * 1.3 + m[3]).sin()) * g; o.push(Op::Disc { x, y, r: m[4] * z * 2.2 * sc, c: [l, l * 0.85, l * 0.55], op: 1., soft: true }); }
        }
        let fade = (t / 1.4).min((self.len - t) / 2.6).clamp(0., 1.) as f32; render(&cam, &o, &Look { gobo: &self.gobo, dive, t, fade, leaf: 1., vig: 0.62, warm: [1.06, 1.0, 0.93], soft: 1. })
    }
    /// a finished frame; quick camera moves get a natural blur
    pub fn shot(&self, t: f64, w: usize, h: usize) -> Vec<u8> {
        if self.fine > 1 { let k = self.tick.load(Relaxed); for c in &self.cards { if let Face::Photo { full, .. } = &c.face { if let Ok(mut f) = full.try_lock() { if f.0.is_some() && k > f.1 + 90 { f.0 = None; } } } } }
        let (a, b) = (self.path.at(t - 0.012), self.path.at(t + 0.012)); let sp = ((b[0] - a[0]).abs() + (b[1] - a[1]).abs()) / a[2] + (b[2] / a[2]).ln().abs(); let f = w.min(1920) as f64 / 0.9326; let n = if self.live { 1 } else { ((sp * f * 0.458 / 6.).ceil() as usize).clamp(1, 4) }; let mut s = self.frame(t, w, h);
        for j in 1..n { let q = self.frame(t + 0.011 * j as f64 / (n - 1) as f64, w, h); s.par_iter_mut().zip(q).for_each(|(a, b)| for c in 0..3 { a[c] += b[c]; }); } if n > 1 { let k = 1. / n as f32; s.par_iter_mut().for_each(|a| for c in 0..3 { a[c] *= k; }); }
        to_rgb(&s)
    }
}
