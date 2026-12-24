//! Nine more film styles. Each one lays the same story out in its own world: a garland, a river, a book, a sketchbook,
//! a train window, a tree, a night sky, a slide projector, a gallery.
use super::*;
use std::collections::HashMap;

/// name in the project file, name shown, one line about it
pub const STYLES: [(&str, &str, &str); 10] = [
    ("map", "Journey map", "A paper map on a wooden table. A van or a paper plane travels from place to place."),
    ("garland", "Photo garland", "Photos hang on a string with warm little lamps. Good for Christmas, birthdays and thank-you films."),
    ("lanterns", "River lanterns", "Photos float by as glowing lanterns on a night river."),
    ("book", "Pop-up book", "Pages turn, and houses, hills and photos stand up from the paper."),
    ("sketch", "Travel sketchbook", "A pencil draws each picture, colour flows in, then it becomes the photo."),
    ("train", "Train window", "You sit by the window. Places and photos pass outside, from morning to evening."),
    ("tree", "Memory tree", "A tree grows. Every event is a branch, and photos open on it."),
    ("stars", "Star map", "Every photo is a star. At the end the stars draw a heart."),
    ("slides", "Old slide show", "An old projector shows the photos on the wall, with soft clicks."),
    ("gallery", "Walk through a gallery", "A slow walk past big framed photos. Photos keep their full shape."),
];
pub fn index(s: &str) -> Option<usize> { STYLES.iter().position(|x| x.0 == s) }
const GARLAND: usize = 1; const LANTERNS: usize = 2; const BOOK: usize = 3; const SKETCH: usize = 4; const TRAIN: usize = 5; const TREE: usize = 6; const STARS: usize = 7; const SLIDES: usize = 8; const GALLERY: usize = 9;

macro_rules! st_art { ($($n:literal),*) => { fn st_bytes(n: &str) -> &'static [u8] { match n { $($n => include_bytes!(concat!("../../assets/st/", $n)),)* _ => panic!("{n}") } } } }
st_art!("beam.png", "bench.png", "bokeh.jpg", "bulb.png", "carriage.png", "cloud.png", "cover.jpg", "grass.jpg", "guest0.png", "guest1.png", "guest2.png", "guest3.png", "hills.png", "lamp0.png", "lamp1.png", "lamp2.png", "leaf0.png", "leaf1.png", "leaf2.png", "leaf3.png", "lightcone.png", "meadow.png", "mount.png", "paperwall.jpg", "pencil.png", "pin.png", "plaster.jpg", "projector.png", "raft.png", "sky.jpg", "tape0.png", "tape1.png", "tape2.png", "town.png", "tree0.png", "tree1.png", "tree2.png");
/// the small moving picture of each style: 40 pictures, 8 in a row
pub fn look(i: usize) -> &'static [u8] { macro_rules! l { ($($n:literal),*) => { [$(&include_bytes!(concat!("../../assets/st/prev_", $n, ".jpg"))[..]),*] } } l!("map", "garland", "lanterns", "book", "sketch", "train", "tree", "stars", "slides", "gallery")[i] }
fn pic(n: &str) -> RgbaImage { image::load_from_memory(st_bytes(n)).unwrap().to_rgba8() }
fn needs(st: usize) -> &'static [&'static str] { match st {
    GARLAND => &["bokeh.jpg", "bulb.png", "pin.png"], LANTERNS => &["town.png", "lamp0.png", "lamp1.png", "lamp2.png", "raft.png"], BOOK => &["cover.jpg"], SKETCH => &["pencil.png", "tape0.png", "tape1.png", "tape2.png"],
    TRAIN => &["carriage.png", "mount.png", "hills.png", "grass.jpg", "tree0.png", "tree1.png", "tree2.png"], TREE => &["leaf0.png", "leaf1.png", "leaf2.png", "leaf3.png", "meadow.png", "cloud.png"], STARS => &["sky.jpg"], SLIDES => &["paperwall.jpg", "projector.png", "beam.png"],
    _ => &["plaster.jpg", "lightcone.png", "guest0.png", "guest1.png", "guest2.png", "guest3.png", "bench.png"] } }

// ---- frames around the photos
#[derive(Clone, Copy, PartialEq)] pub enum Dress { Polaroid, Print, Lantern, Board, Leafy, Gold, Bare, Frame(u8) }
fn dress_of(st: usize, ev: usize) -> Dress { match st { GARLAND => Dress::Polaroid, LANTERNS => Dress::Lantern, BOOK | SKETCH => Dress::Print, TRAIN => Dress::Board, TREE => Dress::Leafy, STARS => Dress::Gold, SLIDES => Dress::Bare, _ => Dress::Frame((ev % 4) as u8) } }
/// margins left/right, top, bottom, as parts of the photo's width
fn margin(d: Dress) -> [f64; 3] { match d { Dress::Polaroid => [0.045, 0.045, 0.10], Dress::Print => [0.03; 3], Dress::Lantern => [0.075; 3], Dress::Board => [0.05; 3], Dress::Leafy => [0.04; 3], Dress::Gold => [0.018; 3], Dress::Bare => [0.; 3], Dress::Frame(_) => [0.17; 3] } }
pub fn dressed(d: Dress, pic: &RgbaImage, pw: usize, asp: f64, cap: &str) -> (Img, [f64; 4]) {
    if d == Dress::Polaroid && !cap.is_empty() { return polaroid(pic, pw, asp, cap); }
    let m = margin(d).map(|v| (v * pw as f64).round() as usize); let ph = (pw as f64 * asp).round() as usize; let (w, h) = (pw + 2 * m[0], ph + m[1] + m[2]);
    let q = if pic.width() as usize != pw || pic.height() as usize != ph { image::imageops::resize(pic, pw as u32, ph as u32, if pic.width() as usize > pw { image::imageops::FilterType::Triangle } else { image::imageops::FilterType::CatmullRom }) } else { pic.clone() };
    let base = match d { Dress::Lantern => [255, 205, 120], Dress::Board => [150, 98, 56], Dress::Gold => [232, 196, 118], Dress::Frame(_) => [246, 243, 236], _ => [250, 247, 240] };
    let mut o = if m[0] > 0 { paper(w, h, base, 5) } else { Img::new(w, h, [0, 0, 0, 255]) }; let f = pw as f32;
    match d {
        Dress::Lantern => { let mm = m[0] as f32; for y in 0..h { for x in 0..w { let e = x.min(w - 1 - x).min(y).min(h - 1 - y) as f32 / mm; if e < 1. { let p = &mut o.p[y * w + x]; if e < 0.22 { *p = [104, 62, 32, 255]; } else { let k = 0.62 + 0.5 * (e - 0.22); for c in 0..3 { p[c] = (p[c] as f32 * k * [1.0, 0.94, 0.84][c]).min(255.) as u8; } } } } } }
        Dress::Board => { for y in 0..h { for x in 0..w { let e = x.min(y).min(w - 1 - x).min(h - 1 - y) as f32 / m[0] as f32; let k = if e < 0.15 { 0.62 } else if e > 0.82 { 0.7 } else if y < m[0] || x < m[0] { 1.12 } else { 0.9 }; let p = &mut o.p[y * w + x]; for c in 0..3 { p[c] = (p[c] as f32 * k).min(255.) as u8; } } } }
        Dress::Frame(v) => { let t = f * 0.045; let col = [[38f32, 35., 33.], [196., 158., 92.], [168., 118., 70.], [236., 233., 226.]][v as usize % 4];
            for y in 0..h { for x in 0..w { let (l, r, u, b) = (x as f32, (w - 1 - x) as f32, y as f32, (h - 1 - y) as f32); let e = l.min(r).min(u).min(b); let p = &mut o.p[y * w + x]; if e < t { let k = e / t; let side = if e == u { 1.16 } else if e == l { 1.05 } else if e == r { 0.86 } else { 0.74 }; let round = 0.74 + 0.46 * (k * 3.14159).sin() - if k > 0.86 { 0.28 } else { 0. }; for c in 0..3 { p[c] = (col[c] * side * round).clamp(0., 255.) as u8; } } else if e < t * 1.5 && (e == u || e == l) { let k = 0.80 + 0.20 * (e - t) / (t * 0.5); for c in 0..3 { p[c] = (p[c] as f32 * k) as u8; } } } }
            let b = (f * 0.006).max(1.) as i32; let (x0, y0, x1, y1) = (m[0] as i32 - b, m[1] as i32 - b, (m[0] + pw) as i32 + b, (m[1] + ph) as i32 + b); for y in y0..y1 { for x in x0..x1 { put(&mut o, x, y, if y < m[1] as i32 || x < m[0] as i32 { [206, 201, 192] } else { [255, 255, 253] }, 1.); } } }
        _ => {}
    }
    for y in 0..ph.min(q.height() as usize) { for x in 0..pw.min(q.width() as usize) { let p = q.get_pixel(x as u32, y as u32).0; o.p[(y + m[1]) * w + x + m[0]] = [p[0], p[1], p[2], 255]; } }
    if d == Dress::Leafy || d == Dress::Bare { let r = if d == Dress::Bare { f * 0.022 } else { f * 0.075 }; for y in 0..h { for x in 0..w { let dx = (r - x as f32 - 0.5).max(x as f32 + 0.5 - (w as f32 - r)).max(0.); let dy = (r - y as f32 - 0.5).max(y as f32 + 0.5 - (h as f32 - r)).max(0.); if dx > 0. && dy > 0. { let a = (r + 0.5 - dx.hypot(dy)).clamp(0., 1.); let p = &mut o.p[y * w + x]; for c in 0..4 { p[c] = (p[c] as f32 * a) as u8; } } } } }
    (o, [m[0] as f64 / w as f64, m[1] as f64 / h as f64, (m[0] + pw) as f64 / w as f64, (m[1] + ph) as f64 / h as f64])
}

// ---- words
#[derive(Clone, Copy)] struct Theme { paper: Option<[u8; 3]>, edge: Option<[u8; 3]>, big: [u8; 3], chip: [u8; 3], ink: [u8; 3], f: F }
fn theme(st: usize) -> Theme { match st {
    LANTERNS => Theme { paper: Some([255, 226, 164]), edge: Some([122, 74, 36]), big: [150, 34, 28], chip: [120, 70, 24], ink: [84, 46, 24], f: F::Dance },
    BOOK => Theme { paper: Some([255, 249, 236]), edge: Some([214, 180, 126]), big: RED, chip: BLUE, ink: INK, f: F::Dance },
    SKETCH => Theme { paper: None, edge: None, big: [44, 58, 104], chip: [170, 70, 50], ink: [58, 58, 66], f: F::Dance },
    TRAIN => Theme { paper: Some([252, 252, 248]), edge: Some([28, 74, 140]), big: [24, 52, 104], chip: [176, 50, 44], ink: [60, 64, 78], f: F::BeB },
    TREE => Theme { paper: Some([252, 246, 226]), edge: Some([146, 104, 62]), big: [62, 104, 40], chip: [150, 90, 40], ink: [74, 66, 50], f: F::Dance },
    STARS => Theme { paper: None, edge: None, big: [255, 226, 160], chip: [176, 204, 255], ink: [236, 236, 250], f: F::Dance },
    SLIDES => Theme { paper: Some([34, 50, 88]), edge: None, big: [255, 240, 208], chip: [240, 180, 96], ink: [232, 230, 224], f: F::Play },
    GALLERY => Theme { paper: None, edge: None, big: [44, 46, 54], chip: [150, 84, 50], ink: [84, 84, 92], f: F::Play },
    _ => Theme { paper: Some(PAPER), edge: Some([190, 150, 96]), big: RED, chip: BLUE, ink: INK, f: F::Dance } } }
type Row = (F, f32, [u8; 3], String, f32);
fn big_lines(f: F, s: &str, mut z: f32, low: f32) -> (f32, Vec<String>) { loop { let l = wrap(f, z, s, 1210.); if (l.len() == 1 || z < low) && l.len() <= 2 || z < 80. { return (z, l); } z -= 7.; } }
fn head_rows(e: &Event, t: &Theme) -> Vec<Row> {
    let mut r = vec![]; let same = !e.has_place || fold(&e.place) == fold(&e.title); let chip = match (e.date.is_empty(), same) { (false, false) => format!("{} · {}", e.date, e.place), (false, true) => e.date.clone(), (true, false) => e.place.clone(), _ => String::new() };
    if !chip.is_empty() { r.push((F::BeB, 56., t.chip, chip, 106.)); } let (z, l) = big_lines(t.f, &e.title, 190., 135.); for q in l { r.push((t.f, z, t.big, q, z * 1.14)); }
    if !e.small.is_empty() { r.push((F::PlayI, 62., t.chip, e.small.clone(), 92.)); } for l in [&e.line1, &e.line2] { if !l.is_empty() { r.push((F::Dance2, 80., t.ink, l.clone(), 104.)); } } r
}
fn title_rows(p: &Project, t: &Theme) -> Vec<Row> { let mut r = vec![]; if !p.over.is_empty() { r.push((F::BeB, 46f32, t.chip, p.over.clone(), 84f32)); } let (z, l) = big_lines(t.f, &p.title, 200., 150.); for q in l { r.push((t.f, z, t.big, q, z * 1.14)); } if !p.year.is_empty() { r.push((F::Play, 140., t.ink, p.year.clone(), 176.)); } if !p.under.is_empty() { r.push((F::PlayI, 64., t.chip, p.under.clone(), 104.)); } r }
fn note_rows(s: &str, t: &Theme) -> Vec<Row> { let mut r = vec![]; let f = if t.f == F::BeB { F::Dance } else { t.f }; for (i, l) in s.lines().filter(|l| !l.trim().is_empty()).enumerate() { let z = if i == 0 { 126. } else { 100. }; for q in wrap(f, z, l, 1210.) { r.push((f, z, if i == 0 { t.big } else { t.ink }, q, z * 1.22)); } } r }
fn board(rows: Vec<Row>, t: &Theme, min: usize, seed: &str) -> Img {
    let tot: f32 = rows.iter().map(|r| r.4).sum(); let pad = if t.paper.is_some() { 210. } else { 90. }; let (w, h) = (1400usize, ((tot + pad) as usize).max(min)); let k = fine(); let mut o = match t.paper { Some(c) if c[0] < 80 => Img::new(w * k, h * k, [c[0], c[1], c[2], 255]), Some(c) => paper_fine(w, h, c, hash(seed), k), None => Img::new(w * k, h * k, [0; 4]) }; let ki = k as i32; let kf = k as f32;
    if let Some(e) = t.edge { if t.f == F::BeB { frame(&mut o, 0, 30 * ki, e); } else { frame(&mut o, 28 * ki, 4 * ki, e); frame(&mut o, 42 * ki, ki, e); } }
    let mut y = h as f32 / 2. - tot / 2.; for (f, z, c, s, st) in rows { let z = fit(f, z, &s, w as f32 - 170.); text(&mut o, f, z * kf, w as f32 / 2. * kf, (y + st / 2.) * kf, 0.5, c, 1., &s); y += st; } o
}

#[derive(Clone, Copy, PartialEq, Debug)] enum What { Letter, Title, Head, Photo, Clip, End }
impl What { fn inside(self) -> bool { matches!(self, What::Head | What::Photo | What::Clip) } }
struct Meta { what: What, at: f64, t1: f64, ph: f64, a: [f64; 4] }
struct Bit { x: f64, y: f64, z: f64, w: f64, r: f64, k: usize, t: f64 }
struct Spread { t: f64, pops: Vec<Pop> }
pub struct Stage { st: usize, meta: Vec<Meta>, art: HashMap<&'static str, Arc<Tex>>, bits: Vec<Bit>, spreads: Vec<Spread>, high: f64, rows: Vec<[f64; 4]>, masks: Vec<Arc<Tex>>, drawn: Mutex<HashMap<usize, Arc<[Arc<Tex>; 2]>>>, dives: Vec<[f64; 4]>, xmas: bool, last: f64 }

struct Shot { what: What, ev: usize, item: Option<usize>, words: Option<Img>, dress: Dress, asp: f64, w: f64, h: f64, hold: f64, gap: f64, b: f64, x: f64, y: f64, r: f64, z: f64, t1: f64, a: [f64; 4], clip_at: f64 }
fn word_shot(what: What, ev: usize, im: Img, w: f64, hold: f64, gap: f64) -> Shot { let a = im.h as f64 / im.w as f64; Shot { what, ev, item: None, words: Some(im), dress: Dress::Bare, asp: a, w, h: w * a, hold, gap, b: 0., x: 0., y: 0., r: 0., z: 0., t1: 1e9, a: [0.; 4], clip_at: 0. } }

pub fn build(p: &Project, st: usize, ev: &[&Event], beats: &Beats, quality: f64, pr: &media::Progress, steady: &(dyn Fn(usize, f64, f64) -> Option<std::path::PathBuf> + Sync)) -> Result<Scene, String> {
    let live = quality < 0.6; let fine = fine(); let th = theme(st); pr.say(tr("Setting the scene…")); let sec = |s: f64| s / beats.step.max(0.2); let at = |b: f64| beats.at(b);
    // 1. the story as a list of shots
    let mut v: Vec<Shot> = vec![]; let min = match st { TRAIN => 560, SLIDES => 933, GALLERY | STARS | SKETCH => 200, _ => 620 };
    let (gp, ge) = match st { SLIDES => (0.35, 0.35), TRAIN => (2.3, 2.6), BOOK => (1.35, 3.6), TREE => (1.4, 2.6), STARS => (1.6, 2.2), _ => (1.35, 2.0) }; // pauses for moving: photo to photo, event to event
    let tw = match st { TRAIN => 3.5, SLIDES => 6., BOOK => 3.2, STARS | GALLERY | SKETCH => 3.9, _ => 3.7 }; let nw = if st == SLIDES { 6. } else { tw * 1.15 }; let extra = if st == SKETCH { sec(0.9) } else { 0. };
    let ct = if st == BOOK { Theme { paper: None, edge: None, big: [250, 222, 150], chip: [240, 206, 130], ink: [250, 226, 164], f: F::Dance } } else { th };
    let title = word_shot(What::Title, 0, board(title_rows(p, &ct), &ct, min, &p.title), if st == BOOK { 5.6 } else { nw }, 3.2 + extra, ge); let letter = (!p.letter.trim().is_empty()).then(|| word_shot(What::Letter, 0, board(note_rows(&p.letter, &th), &th, min, &p.letter), nw, 4.6 + extra, ge));
    if st == BOOK { v.push(title); v.extend(letter); } else { v.extend(letter); v.push(title); }
    for (i, e) in ev.iter().enumerate() {
        v.push(word_shot(What::Head, i, board(head_rows(e, &th), &th, min, &e.title), tw, 2.6 + extra, gp)); let clip = e.clip.filter(|i| p.items[*i].dur > 1.5); let np = e.picks.len().min(if clip.is_some() { 5 } else { 6 }); let dress = dress_of(st, i); let m = margin(dress);
        for (j, id) in e.picks.iter().take(np).enumerate() {
            let it = &p.items[*id]; let asp = if st == SLIDES || st == GALLERY { (it.h as f64 / it.w.max(1) as f64).clamp(0.5, 1.5) } else { shape_of(it.w, it.h) };
            let pw = match st { SLIDES => (4. / asp).min(6.), GALLERY => if asp > 1.12 { 2.5 } else if asp > 0.8 { 3.0 } else { 3.9 }, BOOK => if asp > 0.8 { 2.3 } else { 2.85 }, _ => if asp > 0.8 { 2.75 } else { 3.3 } };
            let more = if st == SKETCH { sec(2.7) } else if st == TRAIN { 0.5 } else { 0. }; let hold = if st == SLIDES { 3.3 } else if j + 1 == np && clip.is_none() { 2.1 } else { 1.75 } + more;
            v.push(Shot { what: What::Photo, ev: i, item: Some(*id), words: None, dress, asp, w: pw * (1. + 2. * m[0]), h: pw * (asp + m[1] + m[2]), hold, gap: gp, b: 0., x: 0., y: 0., r: 0., z: 0., t1: 1e9, a: [0.; 4], clip_at: 0. });
        }
        if let Some(id) = clip { let it = &p.items[id]; let wide = it.w as f64 > it.h as f64 * 1.2; let asp = if wide { 0.5625 } else { 1.0 };
            let pw = match st { SLIDES => (4f64 / asp).min(6.), GALLERY => if wide { 4.0 } else { 3.0 }, BOOK => if wide { 2.9 } else { 2.3 }, _ => if wide { 3.4 } else { 2.8 } };
            v.push(Shot { what: What::Clip, ev: i, item: Some(id), words: None, dress, asp, w: pw * (1. + 2. * m[0]), h: pw * (asp + m[1] + m[2]), hold: 4.9, gap: gp + 0.75, b: 0., x: 0., y: 0., r: 0., z: 0., t1: 1e9, a: [0.; 4], clip_at: e.clip_at as f64 }); }
        let l = v.last_mut().unwrap(); l.gap = l.gap.max(ge);
    }
    for s in p.ends.iter().filter(|s| !s.trim().is_empty()) { v.push(word_shot(What::End, ev.len(), board(note_rows(s, &th), &th, min, s), nw, 3.6 + extra, ge)); }
    // 2. when
    let mut b = 0.; for s in v.iter_mut() { s.b = b;
        if s.what == What::Clip { let it = &p.items[s.item.unwrap()]; let room = (it.dur as f64 - s.clip_at - 1.4).max(1.0); while at(b + s.hold) - at(b) < 4.6 { s.hold += 1.; } while at(b + s.hold) - at(b) > room && s.hold > 1.4 { s.hold -= 0.25; } } else if s.what != What::Photo { s.hold = s.hold.ceil() - 0.4; }
        b += (s.hold + s.gap).ceil().max(1.); }
    let bend = b;
    // 3. where, and what the camera sees
    let mut rng = Rng(0x2F6E_2B1 + st as u64 * 7919); for _ in 0..9 { rng.f(); } let mut bits: Vec<Bit> = vec![]; let mut rows: Vec<[f64; 4]> = vec![]; let mut spreads: Vec<Spread> = vec![]; let n = v.len(); let ne = ev.len();
    let bs: Vec<f64> = v.iter().map(|s| at(s.b)).collect(); let head = |i: usize, v: &Vec<Shot>| bs[v.iter().position(|s| s.ev == i && s.what == What::Head).unwrap()];
    let mut keys: Vec<Key> = vec![]; let mut dives = vec![]; let fin; let mut high = 1.; let tilt = 50f64;
    match st {
        GARLAND | SKETCH => {
            let tot: f64 = v.iter().map(|s| s.w + 0.95).sum(); let rh = if st == GARLAND { 4.75 } else { 4.5 }; let nr = ((tot * rh).sqrt() / 1.33 / rh).round().clamp(1., 12.) as usize; let len = (tot / nr as f64).max(6.); let (mut i, mut r) = (0, 0);
            while i < n {
                let a = i; let mut x = 0.; while i < n && (i == a || x + v[i].w * 0.6 < len || r + 1 >= nr) { v[i].x = x + v[i].w / 2.; x += v[i].w + 0.95; i += 1; }
                let off = (x - 0.95) / 2.; let dir = if r % 2 == 0 { 1. } else { -1. }; let k = if i - a > 1 { (len / x).clamp(1., 1.12) } else { 1. }; let y = r as f64 * rh; rows.push([-off * k - 2.6, off * k + 2.6, y, r as f64]);
                for s in &mut v[a..i] { s.x = (s.x - off) * dir * k; if st == GARLAND { s.y = string_y(s.x, y) + 0.10 + s.h / 2.; s.r = rng.r(-2., 2.) as f64; } else { s.y = y + s.h / 2. - 1.4 + rng.r(-0.15, 0.15) as f64; s.r = if s.words.is_some() { rng.r(-1.5, 1.5) } else { rng.r(-3., 3.) } as f64; } }
                r += 1;
            }
            let (w, h) = (rows.iter().fold(0f64, |a, r| a.max(r[1])) * 2. - 3.6, r as f64 * rh); fin = [0., if st == GARLAND { h / 2. - 2.0 } else { (r as f64 - 1.) * rh / 2. - 0.1 }, (w / 0.9326).max((h + 0.6) / 0.5246) * 1.05, 0.];
            if st == GARLAND { for q in &rows { let mut x = q[0]; while x < q[1] { bits.push(Bit { x, y: lamp_y(x, q[2]), z: 0., w: 0.24, r: rng.r(-7., 7.) as f64, k: 0, t: rng.r(0., 6.28) as f64 }); x += 0.92; } } }
            else { for (i, s) in v.iter().enumerate() { if s.words.is_none() { for q in 0..2 { bits.push(Bit { x: s.x, y: s.y, z: q as f64, w: s.w, r: rng.r(-6., 6.) as f64, k: rng.r(0., 2.99) as usize, t: bs[i] }); } } } }
        }
        LANTERNS => {
            let mut x = 0.; for (i, s) in v.iter_mut().enumerate() { s.x = x + s.w / 2.; s.y = -0.12 - s.h / 2.; s.z = if s.words.is_some() { 0. } else { [0., -0.7, -0.25, -1.0][i % 4] }; x += s.w + 1.5; } fin = [v[n - 1].x, -3.2, 21., 0.];
            for _ in 0..(((x + 60.) * 1.9) as usize).min(420) { let z = -(2.2 + 34. * (rng.f() as f64).powf(1.5)); bits.push(Bit { x: rng.r(-32., x as f32 + 32.) as f64, y: 0., z, w: rng.r(0.75, 1.15) as f64, r: 0., k: rng.r(0., 2.99) as usize, t: rng.r(0., 6.28) as f64 }); } bits.sort_by(|a, b| a.z.total_cmp(&b.z));
        }
        TRAIN => {
            let mut x = 0.; for i in 0..n { v[i].x = x; v[i].y = -0.25; let nx = if i + 1 < n && v[i + 1].what == What::Head { 15. } else { 11.5 }; if i + 1 < n { bits.push(Bit { x: x + nx / 2. + 0.4, y: 0., z: 1.3, w: 0.16, r: 0., k: 9, t: 0. }); x += nx; } } fin = [x + 9., 0., 7.6, 0.];
            for _ in 0..((x + 120.) * 1.25) as usize { let z = -(3.4 + 52. * (rng.f() as f64).powf(1.3)); bits.push(Bit { x: rng.r(-60., x as f32 + 60.) as f64, y: 2.4, z, w: rng.r(3.0, 5.2) as f64, r: 0., k: rng.r(0., 2.99) as usize, t: 0. }); } bits.sort_by(|a, b| a.z.total_cmp(&b.z));
        }
        TREE => {
            let me = v.iter().filter(|s| s.what == What::End).count(); let mut k = 0; for s in v.iter_mut() { match s.what { What::Letter => { s.x = -4.5; s.y = -3.0; } What::Title => { s.x = 4.5; s.y = -3.0; } What::End => { let side = if k % 2 == 1 { -1. } else { 1. }; s.x = side * if me == 1 { 10. } else { 9.6 + 5.0 * (k / 2) as f64 }; s.y = -3.0; k += 1; } _ => {} } }
            let hb = |i: usize| 8.2 + 3.55 * i as f64; let mut wmax: f64 = 12.;
            for i in 0..ne {
                let side = if i % 2 == 0 { -1. } else { 1. }; let mut j = 0; let t0 = head(i, &v) - 2.4; for s in v.iter_mut().filter(|s| s.ev == i && s.what.inside()) { let c = branch(hb(i), side, 3.0 + 2.3 * j as f64); s.x = c[0]; let ud = if j % 2 == 0 { -1. } else { 1. }; s.y = c[1] + ud * (s.h / 2. + 0.62); s.a = [c[0], c[1], ud, 0.]; s.r = rng.r(-2.5, 2.5) as f64; j += 1; }
                let len = 3.0 + 2.3 * j as f64; wmax = wmax.max(len + 1.); rows.push([hb(i), side, len, t0]);
                for _ in 0..(len * 13.) as usize { let q = 0.9 + (len - 0.6) * (rng.f() as f64).sqrt(); let c = branch(hb(i), side, q); let sp = 0.95 * (0.45 + 0.55 * (1. - q / len)) + 0.25; bits.push(Bit { x: c[0] + rng.r(-0.5, 0.5) as f64, y: c[1] + rng.r(-1., 1.) as f64 * sp, z: rng.f() as f64, w: rng.r(0.42, 0.85) as f64, r: rng.r(-180., 180.) as f64, k: if rng.f() < 0.13 { 3 } else { rng.r(0., 2.99) as usize }, t: t0 + 0.7 + 2.6 * q / len + rng.f() as f64 * 1.2 }); }
            }
            let top = hb(ne - 1) + 3.2; let tt = rows[ne - 1][3] + 1.5; for _ in 0..260 { let (a, d) = (rng.r(0., 6.283), rng.f().sqrt() * 3.5); bits.push(Bit { x: trunk_x(top) + (a.cos() * d) as f64 * 1.15, y: -top + (a.sin() * d) as f64 * 0.75 - 0.2, z: rng.f() as f64, w: rng.r(0.6, 1.1) as f64, r: rng.r(-180., 180.) as f64, k: if rng.f() < 0.16 { 3 } else { rng.r(0., 2.99) as usize }, t: tt + rng.f() as f64 * 4. }); }
            let h = top + 6.; fin = [0., -(h / 2.) + 1.5, ((wmax * 2. + 3.) / 0.9326).max((h + 3.) / 0.5246), 0.]; high = top;
        }
        STARS => {
            let ix: Vec<usize> = (0..n).filter(|i| v[*i].what.inside()).collect(); let m = ix.len().max(1); let f = |t: f64| [16. * t.sin().powi(3), -(13. * t.cos() - 5. * (2. * t).cos() - 2. * (3. * t).cos() - (4. * t).cos()) - 1.]; let dense: Vec<[f64; 2]> = (0..=4000).map(|i| f(i as f64 / 4000. * std::f64::consts::TAU)).collect();
            let mut cum = vec![0.]; for q in dense.windows(2) { cum.push(cum[cum.len() - 1] + (q[1][0] - q[0][0]).hypot(q[1][1] - q[0][1])); } let l = cum[4000]; let pt: Vec<[f64; 2]> = (0..m).map(|i| { let s = (i as f64 + 0.5) / m as f64 * l; dense[cum.partition_point(|c| *c < s).min(4000)] }).collect();
            let mut md = 1e9f64; for i in 0..m { for j in 0..i { if i + j + 1 == m { continue; } let (dx, dy) = ((pt[i][0] - pt[j][0]).abs(), (pt[i][1] - pt[j][1]).abs()); md = md.min((dx / 4.2).max(dy / 3.6)); } } let k = (1. / md).max(0.62); for (q, i) in ix.iter().enumerate() { let x = pt[q][0] * k; v[*i].x = if q * 2 + 1 == m { x } else { x.signum() * x.abs().max(2.2) }; v[*i].y = pt[q][1] * k; v[*i].r = rng.r(-3., 3.) as f64; }
            for s in v.iter_mut().filter(|s| !s.what.inside()) { s.y = -2.2 * k; let g = (13. * k / s.w).max(1.); s.w *= g; s.h *= g; } rows.push([k, 0., 0., 0.]);
            let e = ix.iter().map(|i| &v[*i]).fold([1e9f64, 1e9, -1e9, -1e9], |a, s| [a[0].min(s.x - s.w / 2.), a[1].min(s.y - s.h / 2.), a[2].max(s.x + s.w / 2.), a[3].max(s.y + s.h / 2.)]); fin = [(e[0] + e[2]) / 2., (e[1] + e[3]) / 2., ((e[2] - e[0]) / 0.9326).max((e[3] - e[1]) / 0.5246) * 1.10, 0.];
            let te = v.iter().position(|s| s.what == What::End).map(|i| bs[i]); for i in 0..n { match v[i].what { What::Letter => v[i].t1 = bs[i + 1] - 0.9, What::Title => v[i].t1 = te.map_or(1e9, |t| t - 1.6), What::End if i + 1 < n => v[i].t1 = bs[i + 1] - 0.9, _ => {} } }
        }
        SLIDES => { for i in 0..n { v[i].t1 = if i + 1 < n { bs[i + 1] - 0.3 } else { 1e9 }; } fin = [0., 0.26, 13.0, 0.]; }
        GALLERY => {
            let mut x = 0.; let mut seg = -100.; let mut ended = false;
            for i in 0..n { let s = &mut v[i]; if i > 0 && (s.what == What::Head || (s.what == What::End && !ended)) { ended = s.what == What::End; x += 4.6; rows.push([seg, x - 2.7, rows.len() as f64, 0.]); seg = x - 2.7; let g = rows.len(); let mut put = |x: f64, z: f64, w: f64, k: usize| bits.push(Bit { x, y: 2.9, z, w, r: 0., k, t: 0. }); put(x - 4.3, 1.15, 1.26, g % 4); if g % 2 == 0 { put(x - 3.35, 0.85, 1.2, (g + 1) % 4); } else { put(x - 1.7, 1.7, 2.3, 4); } } s.x = x + s.w / 2.; s.y = -0.35; x += s.w + 1.25; }
            rows.push([seg, x + 100., rows.len() as f64, 0.]); bits.push(Bit { x: x + 0.6, y: 2.9, z: 1.1, w: 1.25, r: 0., k: 1, t: 0. }); fin = [v[n - 1].x - 3.0, -0.55, 15.2, 0.];
        }
        _ => { // the book: every event has its own two pages
            let slot = [(-4.95, -0.95), (-1.62, -0.95), (1.72, -0.95), (5.0, -0.95), (5.0, 3.45), (1.72, 3.45), (-1.62, 3.45), (-4.95, 3.45)]; let mut j = 0; let me = p.ends.iter().filter(|s| !s.trim().is_empty()).count();
            for i in 0..n {
                let new = i > 0 && match v[i].what { What::Letter | What::Head => true, What::End => v[i - 1].what != What::End, _ => false };
                if new { let t = bs[i] - (bs[i] - at(v[i].b - ge)).min(3.6) + 0.15; j = 0; let q: [(&str, f64, f64, f64); 3] = if v[i].what == What::Head { let e = ev[v[i].ev]; let l = if e.landmark == "none" { "house" } else { &e.landmark }; let s = [("hills", "peaks"), ("house", "hills"), ("peaks", "house"), ("hills", "city")][v[i].ev % 4]; [(s.0, -5.2, -3.75, 3.6), (s.1, 5.2, -3.75, 3.6), (l, 0., -3.3, 4.6)] } else { [("hills", -5.0, -3.5, 3.9), ("house", 0., -3.6, 3.6), ("hills", 5.0, -3.5, 3.9)] }; spreads.push(Spread { t, pops: q.iter().map(|q| pop(&format!("pop_{}", q.0), q.1, q.2, q.3, t + 1.25)).collect() }); }
                let s = &mut v[i]; match s.what { What::Title => { s.x = 3.75; } What::Letter => { s.y = 2.2; let g = 5.6 / s.w; s.w *= g; s.h *= g; } What::End => { s.x = if me == 1 { 0. } else { [-3.7, 3.7, -3.7, 3.7][j.min(3)] }; s.y = if me == 1 { 2.4 } else { [-0.3, -0.3, 3.8, 3.8][j.min(3)] }; let g = if me == 1 { 6.2 } else { 5.0 } / s.w; s.w *= g; s.h *= g; } _ => { let q = slot[j.min(7)]; s.x = q.0; s.y = q.1; } } s.a[0] = spreads.len() as f64; j += 1;
            }
            for s in v.iter_mut() { s.t1 = spreads.get(s.a[0] as usize).map_or(1e9, |q| q.t - 0.35); } fin = [0., 0.1, 19.6, 34.];
        }
    }
    let tr50 = tilt.to_radians(); let (ts, tc) = (tr50.sin(), tr50.cos());
    for (i, s) in v.iter().enumerate() {
        let txt = s.words.is_some(); let (t0, t1) = (bs[i], at(s.b + s.hold)); let fh = match st { LANTERNS => 0.60, BOOK => 0.56, TRAIN => 0.57, GALLERY => if txt { 0.42 } else { 0.72 }, STARS | SKETCH if txt => 0.55, _ => 0.76 }; let fw = match st { TRAIN | BOOK => 0.52, LANTERNS => 0.60, STARS if txt => 0.62, GALLERY => 0.66, _ => 0.74 }; let mut d = (s.w / 0.9326 / fw).max(s.h / 0.5246 / fh); if st == TRAIN { d = 8.5; } if st == SLIDES { d = 10.1; }
        let mut key = |t: f64, x: f64, y: f64, d: f64, p: f64, a: f64| keys.push(Key { t, x, y, d, p, a });
        if s.what == What::Clip {
            let m = margin(s.dress); let pw = s.w / (1. + 2. * m[0]); let wide = s.asp < 0.7; let dd = if wide { (pw / 0.9326).min(pw * s.asp / 0.5246) * 0.992 } else { pw * s.asp / 0.5246 * 1.06 }; let cy = -s.h / 2. + pw * (m[1] + s.asp / 2.);
            if st == BOOK { let up = s.h / 2. - cy; let (yc, zc) = (s.y - tc * up, ts * up + 0.03); for q in [t0, t1] { key(q, s.x, yc - zc * ts / tc, dd + zc / tc, tilt, 0.); } } else { let (_, vv) = rot(s.r); for q in [t0, t1] { key(q, s.x + vv[0] * cy, s.y + vv[1] * cy, dd + s.z, 0., -s.r); } }
            if wide { dives.push([t0 - 0.55, t0 - 0.05, t1 + 0.05, t1 + 0.6]); } continue;
        }
        match st {
            BOOK => if s.what == What::Title { key(t0, 3.75, 0., 15.5, 12., 0.); key(t1, 3.7, 0., 14.6, 14., 0.); } else {
                let up = s.h / 2.; let (yc, zc) = (s.y - tc * up, ts * up); if matches!(s.what, What::Head | What::Letter) || (s.what == What::End && v[i - 1].what != What::End) { let q = spreads[s.a[0] as usize - 1].t; key(q - 0.1, 0., 0.2, 19.2, 36., 0.); key(q + 1.7, 0., 0., 18.6, 38., 0.); }
                key(t0, s.x, yc - zc * ts / tc, d * 1.03 + zc / tc, tilt, 0.); key(t1, s.x + 0.02, yc - zc * ts / tc, d * 0.98 + zc / tc, tilt, 0.); },
            TRAIN => { let y = s.y + 0.0335 * d; key(t0, s.x - 0.26, y, d * 1.02, 0., 0.); key(t1, s.x + 0.26, y, d * 0.98, 0., 0.); }
            SLIDES => { let (a, e) = if i % 2 == 0 { (1.012, 0.985) } else { (0.985, 1.012) }; if i == 0 { key(t0 - 1., 0., 0.26, d * 1.16, 0., 0.); key(t1, 0., 0.20, d, 0., 0.); } else { key(t0, 0., 0.20, d * a, 0., 0.); key(t1, 0., 0.20, d * e, 0., 0.); } }
            LANTERNS => { let y = s.y + 0.16; key(t0, s.x - 0.05, y, d * 1.03 + s.z, 0., 0.); key(t1, s.x + 0.10, y, d * 0.99 + s.z, 0., 0.); }
            GALLERY => { key(t0, s.x - 0.10, s.y + 0.02, d * 1.03, 0., 0.); key(t1, s.x + 0.12, s.y + 0.02, d * 0.985, 0., 0.); }
            _ => { let a = if st == STARS || st == SKETCH { -s.r * 0.5 } else { 0. }; key(t0, s.x, s.y + 0.03, d * 1.03, 0., a); key(t1, s.x + 0.03, s.y + 0.03, d * 0.985, 0., a); }
        }
    }
    let f1 = bend + 6.0; if st == TRAIN { keys.push(Key { t: at(f1), x: fin[0], y: -0.25 + 0.0335 * 8.5, d: 8.7, p: 0., a: 0. }); } else { let f0 = bend + 0.8 + if st == TREE || st == STARS { 1.2 } else { 0. }; keys.push(Key { t: at(f0), x: fin[0], y: fin[1], d: fin[2] * 0.985, p: fin[3], a: 0. }); keys.push(Key { t: at(f1), x: fin[0], y: fin[1], d: fin[2] * 1.01, p: fin[3], a: 0. }); }
    let len = at(f1) + 2.2; let path = Glide::with(keys, len, matches!(st, TRAIN | GALLERY | SLIDES));
    // 4. the pictures
    pr.total.store(v.iter().filter(|s| s.item.is_some()).count().max(1), Relaxed); pr.done.store(0, Relaxed); pr.say(tr("Preparing the pictures…")); let mut rg = Rng(77 + st as u64); for _ in 0..9 { rg.f(); }
    let lead = match st { GARLAND | GALLERY | TRAIN | LANTERNS => 1e6, SLIDES => 0.3, SKETCH => 0.45, TREE => 1.1, STARS => 0.9, _ => 1.0 };
    let clicks: Vec<f64> = if st == SLIDES { bs.iter().skip(1).map(|t| t - 0.3).collect() } else { vec![] }; let last = bs[n - 1];
    let mut info: Vec<(String, f64, f64)> = (0..ne).map(|i| { let q = v.iter().rposition(|s| s.ev == i && s.what.inside()).unwrap(); (ev[i].title.clone(), head(i, &v) - 1., at(v[q].b + v[q].hold)) }).collect(); for i in 1..info.len() { info[i - 1].2 = info[i].1; }
    let meta: Vec<Meta> = v.iter().enumerate().map(|(i, s)| Meta { what: s.what, at: bs[i], t1: s.t1, ph: rg.r(0., 6.28) as f64, a: s.a }).collect();
    let made: Vec<Result<Card, String>> = v.into_par_iter().map(|s| {
        if pr.stop.load(Relaxed) { return Err("Stopped".into()); } let t0 = at(s.b) - lead;
        if let Some(im) = s.words { return Ok(Card { x: s.x, y: s.y, w: s.w, h: s.h, r: s.r, z: s.z, t0, face: Face::Ready(Arc::new(Tex::new(im))), clip: None }); }
        let id = s.item.unwrap(); let it = &p.items[id]; let is = s.what == What::Clip; let im = media::open_image(&it.path, if is { 900 } else { 620 }, s.clip_at as f32).unwrap_or_else(|| { log(&trf("Can't open {0}", &[it.path.display().to_string()])); RgbaImage::from_pixel(60, 40, image::Rgba([196, 188, 176, 255])) });
        let focus = if is { None } else { it.focus }; let (im, rc) = dressed(s.dress, &crop(&im, s.asp, focus), 440, s.asp, ""); let small = Arc::new(Tex::new(im)); pr.done.fetch_add(1, Relaxed);
        let clip = is.then(|| { let (t0, t1) = (at(s.b) - 0.9, at(s.b + s.hold) + if st == SLIDES { 0.05 } else { 1.0 }); let dive = s.asp < 0.7; let pw = clip_px(live, dive, fine, it.w); let ph = (pw as f64 * s.asp) as usize / 2 * 2; let (path, from) = match steady(id, s.clip_at, t1 - t0 + 0.6) { Some(q) => (q, 0.), None => (it.path.clone(), s.clip_at) }; ClipOn { sound: (it.path.clone(), s.clip_at), path, from, t0, t1, rect: rc, pw, ph, dive, item: id, reader: Mutex::new(None) } });
        Ok(Card { x: s.x, y: s.y, w: s.w, h: s.w * small.aspect(), r: s.r, z: s.z, t0, face: Face::Photo { path: it.path.clone(), focus, asp: s.asp, cap: String::new(), dress: s.dress, small, full: Mutex::new((None, 0)) }, clip })
    }).collect();
    let mut cards = vec![]; for c in made { cards.push(c?); }
    let mut art: HashMap<&'static str, Arc<Tex>> = HashMap::new(); for k in needs(st) { let mut t = Tex::new(Img::from_rgba(&pic(k))); t.reflect = matches!(*k, "bokeh.jpg" | "town.png" | "mount.png" | "hills.png" | "grass.jpg" | "meadow.png" | "plaster.jpg" | "paperwall.jpg" | "sky.jpg"); art.insert(*k, Arc::new(t)); }
    let solid = |c: [u8; 3]| Arc::new(Tex::new(Img::new(8, 8, [c[0], c[1], c[2], 255]))); let mut masks = vec![]; let mut wood = None;
    match st {
        BOOK | GALLERY => {
            let wd = image::load_from_memory(if p.wood == "dark" { include_bytes!("../../assets/wood_dark.jpg") } else { include_bytes!("../../assets/wood_light.jpg") }).map_err(|e| e.to_string())?.to_rgba8(); let mut t = Tex::new(Img::from_rgba(&wd)); t.reflect = true; wood = Some(Arc::new(t));
            if st == BOOK { for (i, c) in [[252, 246, 232], [244, 248, 236], [252, 240, 230], [238, 244, 250]].iter().enumerate() { art.insert(["page0", "page1", "page2", "page3"][i], Arc::new(Tex::new(page(*c, i as u64)))); } art.insert("dark", solid([70, 20, 24])); art.insert("edge", solid([222, 212, 192])); }
            else { let a = art["plaster.jpg"].l[0].clone(); for (i, k) in [[1.0f32, 1.0, 1.0], [0.87, 0.93, 0.89], [0.86, 0.90, 0.96], [0.97, 0.90, 0.85]].iter().enumerate() { let mut b = a.clone(); b.p.par_iter_mut().for_each(|p| for c in 0..3 { p[c] = (p[c] as f32 * k[c]) as u8; }); let mut t = Tex::new(b); t.reflect = true; art.insert(["wall0", "wall1", "wall2", "wall3"][i], Arc::new(t)); } art.insert("white", solid([248, 246, 240])); art.insert("ceil", solid([206, 202, 196])); }
        }
        SKETCH => { let mut t = Tex::new(sheet()); t.reflect = true; art.insert("sheet", Arc::new(t)); for k in 0..3 { masks.push(Arc::new(Tex { l: vec![mask(k)], reflect: false })); } }
        TREE => { art.insert("green", solid([86, 142, 60])); }
        _ => {}
    }
    if pr.stop.load(Relaxed) { return Err("Stopped".into()); } let mut r = Rng(99991); for _ in 0..9 { r.f(); } let dust = (0..90).map(|_| [r.f(), r.f(), r.r(0.4, 1.), r.r(0., 6.28), r.r(1.2, 3.2)]).collect(); let blank = Arc::new(Tex::new(Img::new(8, 8, [0; 4])));
    Ok(Scene { map: blank.clone(), wood: wood.unwrap_or(blank.clone()), proj: Proj::new([0., 0., 10., 10.]), cards, props: vec![], pops: vec![], legs: vec![], threads: vec![], van: Pop { t: blank.clone(), s: blank.clone(), x: 0., y: 0., w: 1., t0: 1e9 }, plane: Prop { t: blank.clone(), s: blank.clone(), x: 0., y: 0., w: 1., r: 0., z: 1. }, path, gobo: Gobo::new(3), dives: dives.clone(), dust, len, info, tick: AtomicU64::new(0), fine, live, clicks,
        stage: Some(Stage { st, meta, art, bits, spreads, high, rows, masks, drawn: Mutex::new(HashMap::new()), dives, xmas: p.decor == "christmas", last }) })
}

// ---- shapes of the worlds
/// the cord the photos hang on: soft bows between nails
fn string_y(x: f64, y: f64) -> f64 { let u = (x / 9.4 + 0.5).rem_euclid(1.) - 0.5; y - 1.35 + 0.42 * (1. - 4. * u * u) }
fn lamp_y(x: f64, y: f64) -> f64 { let u = (x / 7.1 + 0.2).rem_euclid(1.) - 0.5; y - 1.98 + 0.46 * (1. - 4. * u * u) }
fn trunk_x(h: f64) -> f64 { 0.55 * (h * 0.19).sin() }
fn branch(hb: f64, side: f64, q: f64) -> [f64; 2] { [trunk_x(hb) + side * q, -(hb + 0.9 * ss(q / 5.) + 0.055 * q + 0.16 * (q * 0.9 + hb).sin())] }
fn page(c: [u8; 3], s: u64) -> Img {
    let (w, h) = (760usize, 880usize); let mut o = paper(w, h, c, 31 + s); let n = Noise::new(h, w, 150., 150., 90 + s); let col = [[206f32, 222., 176.], [188., 218., 214.], [240., 208., 176.], [196., 212., 236.]][s as usize % 4];
    for y in 0..h { for x in 0..w { let e = (x.min(w - 1 - x).min(y).min(h - 1 - y) as f32 / 110.).min(1.); let g = ((n.at(x as f32, y as f32) * 0.35 + 0.35) * e * e).clamp(0., 0.55); let p = &mut o.p[y * w + x]; for k in 0..3 { p[k] = (p[k] as f32 * (1. - g) + col[k] * g) as u8; } } } frame(&mut o, 26, 2, [206, 180, 136]); o
}
fn sheet() -> Img { let (w, h) = (1200usize, 1200usize); let mut o = paper(w, h, [250, 246, 235], 12); for y in (30..h).step_by(60) { for x in (30..w).step_by(60) { disc(&mut o, x as f32, y as f32, 2.0, [186, 190, 196], 0.75); } } o }
/// the order in which a picture appears: 0 pencil strokes, 1 wet colour, 2 a line of writing
fn mask(k: usize) -> Img {
    let (w, h) = (360usize, 240usize); let n = Noise::new(h, w, 46., 46., 3 + k as u64); let f = Noise::new(h, w, 7., 7., 8); let mut o = Img::new(w, h, [0, 0, 0, 255]);
    for y in 0..h { for x in 0..w { let (u, v) = (x as f32 / w as f32, y as f32 / h as f32); let fi = f.at(x as f32, y as f32);
        let q = match k { 0 => { let c = ((u * 0.35 + v) / 1.35 * 9. + fi * 0.10).clamp(0., 8.99); let b = c.floor(); let z = if b as i32 % 2 == 0 { u } else { 1. - u }; (b + z * 0.9 + (c - b) * 0.1) / 9. } 1 => (0.9 * (u - 0.5).hypot(v - 0.5) + 0.17 * n.at(x as f32, y as f32) + 0.03 * fi + 0.12).clamp(0., 1.), _ => (u * 0.92 + 0.02 * fi + 0.04).clamp(0., 1.) }; o.p[y * w + x][0] = (q * 255.) as u8; } } o
}
/// where the pencil is while it draws
fn tip(k: f64) -> [f64; 2] { let c = (k * 9.).clamp(0., 8.99); let b = c.floor(); let f = c - b; let u = if b as i32 % 2 == 0 { f } else { 1. - f }; [u, ((b + 0.5) / 9. * 1.35 - 0.35 * u).clamp(0.02, 0.98)] }
fn lum(p: [u8; 4]) -> f32 { 0.30 * p[0] as f32 + 0.59 * p[1] as f32 + 0.11 * p[2] as f32 }
/// a pencil drawing and a water-colour of the same photo
fn drawn(path: &std::path::Path, focus: Option<[f32; 2]>, asp: f64, d: Dress, pw: usize) -> Option<[Arc<Tex>; 2]> {
    let i = crop(&media::open_image(path, (pw as u32 * 5 / 4).max(1200), 0.)?, asp, focus); let ph = (pw as f64 * asp).round() as usize; let i = image::imageops::resize(&i, pw as u32, ph as u32, image::imageops::FilterType::Triangle); let m = (margin(d)[0] * pw as f64).round() as usize; let (w, h) = (pw + 2 * m, ph + 2 * m); let s = pw as f32 / 960.;
    let g: Vec<f32> = i.pixels().map(|p| lum(p.0) / 255.).collect(); let bl = box3(&g, pw, ph, (5. * s).max(1.5) as usize); let wide = box3(&g, pw, ph, (3. * s).max(1.) as usize); let gr = Noise::new(h, w, 2., 2., 4); let mut a = Img::new(w, h, [0; 4]);
    for y in 0..ph { for x in 0..pw { let k = y * pw + x; let line = ((1. - (g[k] + 0.03) / (bl[k] + 0.03)) * 4.4).clamp(0., 1.); let dark = 1. - wide[k]; let sp = 7. * s; let h1 = ((x as f32 + y as f32 * 0.8) / sp).fract(); let h2 = ((x as f32 - y as f32 * 0.9 + 9e4) / sp).fract(); let mut t = 0.; if dark > 0.38 { t += (dark - 0.38) * 1.1 * (1. - (h1 - 0.5).abs() * 2.4).max(0.); } if dark > 0.66 { t += (dark - 0.66) * 1.5 * (1. - (h2 - 0.5).abs() * 2.4).max(0.); }
        let v = ((line + t * 0.8) * (0.86 + 0.16 * gr.at(x as f32, y as f32))).clamp(0., 0.93); a.p[(y + m) * w + x + m] = [(58. * v) as u8, (57. * v) as u8, (66. * v) as u8, (255. * v) as u8]; } }
    let (x0, y0, x1, y1) = (m as f32, m as f32, (m + pw) as f32, (m + ph) as f32); let o = 7. * s; for l in [[[x0 - o, y0], [x1 + o * 0.6, y0 + 1.]], [[x1, y0 - o * 0.8], [x1 - 1., y1 + o]], [[x1 + o, y1], [x0 - o * 0.7, y1 - 1.]], [[x0, y1 + o * 0.7], [x0 + 1., y0 - o]]] { stroke(&mut a, &l, 2.2 * s, [70, 68, 76], 0.85); }
    // colour: fewer details, livelier, with wet edges
    let q = image::imageops::resize(&i, (pw / 9) as u32, (ph / 9).max(2) as u32, image::imageops::FilterType::Triangle); let q = image::imageops::resize(&q, pw as u32, ph as u32, image::imageops::FilterType::CatmullRom); let (n1, n2) = (Noise::new(h, w, 60. * s, 60. * s, 21), Noise::new(h, w, 9. * s, 9. * s, 22)); let mut c = Img::new(w, h, [0; 4]);
    for y in 0..h { for x in 0..w { let (px, py) = ((x as i32 - m as i32).clamp(0, pw as i32 - 1) as u32, (y as i32 - m as i32).clamp(0, ph as i32 - 1) as u32); let (e, f) = (q.get_pixel(px, py).0, i.get_pixel(px, py).0); let (r1, r2) = (n1.at(x as f32, y as f32), n2.at(x as f32, y as f32)); let ed = (x.min(w - 1 - x).min(y).min(h - 1 - y) as f32) / (m as f32 + 14. * s) + r1 * 0.16 + r2 * 0.10; let al = ((ed - 0.35) * 5.).clamp(0., 1.) * 0.94; let rim = 1. - 0.22 * (1. - ((ed - 0.62) * 6.).abs()).clamp(0., 1.);
        let y0 = lum(e) * 0.72 + lum(f) * 0.28; let mut o = [0u8; 4]; for k in 0..3 { let v = ((y0 + (e[k] as f32 - lum(e)) * 1.35) * 0.84 + 40.) * (1. + 0.035 * r1 + 0.02 * r2) * rim; o[k] = (v.clamp(0., 252.) * al) as u8; } o[3] = (255. * al) as u8; c.p[y * w + x] = o; } }
    Some([Arc::new(Tex::new(a)), Arc::new(Tex::new(c))])
}
fn box3(g: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let mut a = g.to_vec(); let k = 1. / (2 * r + 1) as f32; for _ in 0..2 { let s = a.clone(); a.par_chunks_mut(w).enumerate().for_each(|(y, o)| { let q = &s[y * w..][..w]; let mut t: f32 = (0..=2 * r).map(|i| q[(i as i32 - r as i32).clamp(0, w as i32 - 1) as usize]).sum(); for x in 0..w { o[x] = t * k; t += q[(x + r + 1).min(w - 1)] - q[x.saturating_sub(r)]; } });
        let s = a.clone(); a.par_chunks_mut(w).enumerate().for_each(|(y, o)| { o.fill(0.); for d in 0..=2 * r { let j = (y as i32 + d as i32 - r as i32).clamp(0, h as i32 - 1) as usize; for x in 0..w { o[x] += s[j * w + x] * k; } } }); } a
}
fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k) }
fn back_ease(u: f64) -> f64 { let c = 1.35; let u = u.clamp(0., 1.) - 1.; 1. + (c + 1.) * u * u * u + c * u * u }

#[derive(Clone, Copy)] struct Pose { p: V3, u: V3, v: V3, op: f32, shade: f32 }
impl Pose {
    fn flat(x: f64, y: f64, z: f64, w: f64, h: f64, r: f64) -> Pose { let (a, b) = rot(r); let (u, v) = (mul(a, w), mul(b, h)); Pose { p: sub(sub([x, y, z], mul(u, 0.5)), mul(v, 0.5)), u, v, op: 1., shade: 1. } }
    fn mid(&self) -> V3 { add(self.p, add(mul(self.u, 0.5), mul(self.v, 0.5))) }
}
/// true when a point lies on or close to a picture
fn on_card(c: &Card, x: f64, y: f64, m: f64) -> bool { (x - c.x).abs() < c.w / 2. + m && (y - c.y).abs() < c.h / 2. + m }
struct Pen<'a> { cam: &'a Cam, o: Vec<Op> }
impl<'a> Pen<'a> {
    fn quad(&mut self, p: V3, u: V3, v: V3, t: &Arc<Tex>, op: f32, shade: f32) { self.part(p, u, v, t, op, shade, [0., 0.], [1., 1.]); }
    /// only a part of a picture: from o, k wide and high
    fn part(&mut self, p: V3, u: V3, v: V3, t: &Arc<Tex>, op: f32, shade: f32, o: [f64; 2], k: [f64; 2]) { if op <= 0.003 { return; } if let Some(q) = Quad::new(self.cam, p, u, v) { self.o.push(Op::Tex { q: q.window(o, k), t: t.clone(), op, shade }); } }
    /// a picture standing or hanging at x, y (middle)
    fn at(&mut self, x: f64, y: f64, z: f64, w: f64, r: f64, t: &Arc<Tex>, op: f32, shade: f32) { let q = Pose::flat(x, y, z, w, w * t.aspect(), r); self.quad(q.p, q.u, q.v, t, op, shade); }
    fn shadow(&mut self, x: f64, y: f64, z: f64, w: f64, h: f64, r: f64, s: f64, op: f32) { let q = Pose::flat(x, y, z, w + 4. * s, h + 4. * s, r); if let Some(k) = Quad::new(self.cam, q.p, q.u, q.v) { self.o.push(Op::Shadow { q: k, w: w as f32, h: h as f32, s: s as f32, op }); } }
    fn reveal(&mut self, q: &Pose, t: &Arc<Tex>, m: &Arc<Tex>, k: f32, s: f32, op: f32) { if let Some(z) = Quad::new(self.cam, q.p, q.u, q.v) { self.o.push(Op::Reveal { q: z, t: t.clone(), m: m.clone(), k, s, op }); } }
    fn line(&mut self, p: &[V3], wd: &dyn Fn(usize) -> f64, min: f32, c: [f32; 3], op: f32) { let k = self.cam.h as f32 / 1080.; let mut v: Vec<[f32; 3]> = vec![]; let n = p.len(); for (i, q) in p.iter().enumerate() { if let Some((x, y, d)) = self.cam.px(*q) { let e = [x as f32, y as f32, ((wd(i) * self.cam.f / d) as f32).max(min * k)]; if v.last().map_or(true, |l| (l[0] - e[0]).hypot(l[1] - e[1]) > 5. * k) || i + 1 == n { v.push(e); } } } if v.len() > 1 { self.o.push(Op::Line { p: v, c, dash: false, op }); } }
    fn glow(&mut self, p: V3, r: f64, c: [f32; 3], op: f32) { if let Some((x, y, d)) = self.cam.px(p) { let r = (r * self.cam.f / d) as f32; if x as f32 > -3. * r && (x as f32) < self.cam.w as f32 + 3. * r && r > 0.4 { self.disc(x as f32, y as f32, r, c, op, true); } } }
    fn disc(&mut self, x: f32, y: f32, r: f32, c: [f32; 3], op: f32, soft: bool) { self.o.push(Op::Disc { x, y, r, c, op, soft }); }
    /// fills the whole picture, far away: it follows the camera only a little
    fn back(&mut self, t: &Arc<Tex>, ox: f64, oy: f64, zoom: f64) { let c = self.cam; let d = 50.; let (w, h) = (d * c.w as f64 / c.f, d * c.h as f64 / c.f); let (w, h) = (w * 1.14, h * 1.14); let k = 0.9 * 1.14 / zoom; let ky = k * t.w() / t.h() * c.h as f64 / c.w as f64; let p = [c.c[0] - w / 2., c.c[1] - h / 2., c.c[2] - d]; self.part(p, [w, 0., 0.], [0., h, 0.], t, 1., 1., [0.5 - k / 2. + ox, 0.5 - ky / 2. + oy], [k, ky]); }
    /// how far the picture reaches at depth z: left, right, top, bottom
    fn view(&self, z: f64) -> [f64; 4] { let c = self.cam; let d = (c.c[2] - z).max(0.1); let (w, h) = (d * c.w as f64 / c.f / 2., d * c.h as f64 / c.f / 2.); let k = if self.cam.kr[0][1].abs() > 1e-9 { 1.12 } else { 1. }; [c.c[0] - w * k, c.c[0] + w * k, c.c[1] - h * k, c.c[1] + h * k] }
    fn sees(&self, c: &Card) -> bool { let v = self.view(0.); let r = c.w.max(c.h) * 0.75 + 0.6; c.x > v[0] - r && c.x < v[1] + r && c.y > v[2] - r && c.y < v[3] + r }
}

impl Stage {
    pub fn frame(&self, sc: &Scene, t: f64, w: usize, h: usize) -> Vec<[f32; 4]> {
        let v = sc.path.at(t); let cam = Cam::new(v[0], v[1], v[2], v[3].max(0.), v[4], w, h); let tick = sc.tick.fetch_add(1, Relaxed); let dive = self.dives.iter().map(|d| ss((t - d[0]) / (d[1] - d[0])) * ss((d[3] - t) / (d[3] - d[2]))).fold(0., f64::max); let mut g = Pen { cam: &cam, o: vec![] };
        // while a clip fills the picture nothing sways
        let calm = 1. - sc.cards.iter().filter_map(|c| c.clip.as_ref()).map(|k| ss((t - k.t0 + 0.6) / 1.2) * ss((k.t1 + 1.2 - t) / 1.4)).fold(0., f64::max);
        if dive >= 0.999 { for (i, c) in sc.cards.iter().enumerate() { if c.clip.as_ref().map_or(false, |k| t >= k.t0 && t <= k.t1 + 1.) { if let Some(q) = self.pose(c, i, t, calm) { self.card(&mut g, sc, c, &q, t, tick); } } } }
        else { let g = &mut g; match self.st { GARLAND => self.garland(g, sc, t, tick, calm), LANTERNS => self.lanterns(g, sc, t, tick, calm), BOOK => self.book(g, sc, t, tick), SKETCH => self.sketch(g, sc, t, tick), TRAIN => self.train(g, sc, t, tick, dive), TREE => self.tree(g, sc, t, tick, calm), STARS => self.stars(g, sc, t, tick), SLIDES => self.slides(g, sc, t, tick), _ => self.gallery(g, sc, t, tick) } }
        for c in &sc.cards { if let Some(k) = &c.clip { if t > k.t1 + 2.5 || t < k.t0 - 1. { k.close(); } } }
        let fade = (t / 1.4).min((sc.len - t) / 2.6).clamp(0., 1.) as f32; let book = self.st == BOOK; let (vig, warm) = match self.st { GARLAND => (0.75, [1.03, 1., 0.97]), LANTERNS => (0.6, [1.; 3]), SLIDES => (0.62, [1.04, 1., 0.94]), GALLERY => (0.30, [1.01, 1., 0.98]), STARS => (0.5, [1.; 3]), TREE | TRAIN => (0.22, [1.01, 1., 0.98]), BOOK => (0.4, [1.05, 1., 0.94]), _ => (0.4, [1.02, 1., 0.96]) };
        render(&cam, &g.o, &Look { gobo: &sc.gobo, dive, t, fade, leaf: if book { 0.55 } else { 0. }, vig, warm, soft: if book { 0.28 } else { 0. } })
    }
    fn pose(&self, c: &Card, i: usize, t: f64, calm: f64) -> Option<Pose> {
        let m = &self.meta[i]; let u = (t - c.t0) / 1.5; if u <= 0. || t > m.t1 + 1.6 { return None; }
        Some(match self.st {
            // swings around the point where it is pinned
            GARLAND => { let r = c.r + (1.3 * (t * 0.85 + m.ph).sin() + 0.5 * (t * 1.9 + m.ph * 2.).sin()) * calm; let l = c.h / 2. + 0.06; let (a, b) = (rot(c.r).1, rot(r).1); Pose::flat(c.x + (b[0] - a[0]) * l, c.y + (b[1] - a[1]) * l, c.z, c.w, c.h, r) }
            LANTERNS => Pose::flat(c.x + 0.05 * (t * 0.5 + m.ph).sin() * calm, c.y + 0.035 * (t * 1.1 + m.ph).sin() * calm, c.z, c.w, c.h, 0.7 * (t * 0.8 + m.ph).sin() * calm),
            BOOK => { let up = ss((t - c.t0) / 1.0) * ss((m.t1 + 0.5 - t) / 0.55); let a = (50. * up).max(0.6).to_radians(); let v = [0., -a.cos() * c.h, a.sin() * c.h]; Pose { p: add([c.x - c.w / 2., c.y, 0.03], v), u: [c.w, 0., 0.], v: mul(v, -1.), op: (up as f32 * 4.).min(1.), shade: 0.86 + 0.14 * up as f32 } }
            TREE => { if !m.what.inside() { return Some(Pose::flat(c.x, c.y, 0., c.w, c.h, 0.)); } let e = back_ease(u); let k = e.min(1.); Pose { op: (u as f32 * 5.).min(1.), ..Pose::flat(m.a[0] + (c.x - m.a[0]) * k, m.a[1] + (c.y - m.a[1]) * k, 0., c.w * e.max(0.02), c.h * e.max(0.02), c.r + 1.1 * (t * 0.8 + m.ph).sin() * calm) } }
            STARS => { let e = ease_out(u); let out = ss(m.t1 + 1. - t) as f32; if out <= 0. { return None; } let k = if m.what.inside() { 0.12 + 0.88 * e } else { 0.94 + 0.06 * e }; Pose { op: ((u * 1.5).min(1.) as f32) * out, ..Pose::flat(c.x, c.y, 0., c.w * k, c.h * k, c.r) } }
            _ => Pose::flat(c.x, c.y, c.z, c.w, c.h, c.r),
        })
    }
    fn card(&self, g: &mut Pen, sc: &Scene, c: &Card, q: &Pose, t: f64, tick: u64) {
        let Some(k) = Quad::new(g.cam, q.p, q.u, q.v) else { return }; let px = k.px; g.o.push(Op::Tex { q: k, t: sc.face(c, px, tick), op: q.op, shade: q.shade });
        if let Some(k) = &c.clip { if t >= k.t0 && t <= k.t1 + 2. { if let Some(x) = k.frame(t.min(k.t1)) { let f = (ss((t - k.t0) / 0.5) * (1. - ss((t - k.t1 - 1.2) / 0.8))) as f32; g.quad(add(q.p, add(mul(q.u, k.rect[0]), mul(q.v, k.rect[1]))), mul(q.u, k.rect[2] - k.rect[0]), mul(q.v, k.rect[3] - k.rect[1]), &x, f * q.op, 1.); } } }
    }

    fn garland(&self, g: &mut Pen, sc: &Scene, t: f64, tick: u64, calm: f64) {
        let c = g.cam.c; let (w, h) = (g.cam.w as f32, g.cam.h as f32); g.back(&self.art["bokeh.jpg"], c[0] * 0.009, c[1] * 0.011, 1.0 + 0.8 / (0.4 + g.cam.d * 0.06));
        for (i, k) in [(0.17f32, 0.31f32), (0.52, 0.18), (0.83, 0.42), (0.35, 0.72), (0.69, 0.80), (0.08, 0.86)].iter().enumerate() { let a = 9. + 7. * (t as f32 * 0.7 + i as f32 * 1.9).sin(); g.disc(k.0 * w, k.1 * h, h * 0.09, [a * 1.3, a * 0.8, a * 0.35], 1., true); }
        let v = g.view(0.); for r in &self.rows { if r[2] + 4. < v[2] || r[2] - 3. > v[3] { continue; } let (a, b) = (r[0].max(v[0] - 1.), r[1].min(v[1] + 1.)); if b <= a { continue; } let n = ((b - a) / 0.18) as usize + 2; let run = |f: fn(f64, f64) -> f64, z: f64| -> Vec<V3> { (0..=n).map(|i| { let x = a + (b - a) * i as f64 / n as f64; [x, f(x, r[2]), z] }).collect() }; g.line(&run(lamp_y, -0.05), &|_| 0.034, 1., [34., 30., 28.], 1.); let p = run(string_y, 0.); g.line(&p, &|_| 0.042, 1.2, [150., 116., 76.], 1.); g.line(&p, &|_| 0.018, 0.6, [224., 196., 150.], 1.); }
        for b in &self.bits { if b.x < v[0] - 1. || b.x > v[1] + 1. || b.y < v[2] - 1. || b.y > v[3] + 1. { continue; } let tw = (0.88 + 0.12 * (t * 1.3 + b.t).sin()) as f32; let y = b.y + 0.17; g.glow([b.x, y + 0.03, -0.05], 0.42, [88. * tw, 52. * tw, 18. * tw], 1.); g.at(b.x, y, -0.05, b.w, b.r + 2. * (t * 0.9 + b.t).sin(), &self.art["bulb.png"], 1., 0.9 + 0.1 * tw); }
        for (i, k) in sc.cards.iter().enumerate() { if !g.sees(k) { continue; } let Some(q) = self.pose(k, i, t, calm) else { continue }; let m = q.mid(); g.shadow(m[0] + 0.10, m[1] + 0.13, -0.2, k.w, k.h, k.r, 0.16, 0.42); self.card(g, sc, k, &q, t, tick); let n = if k.w > 3.2 { 2 } else { 1 }; for j in 0..n { let f = if n == 1 { 0.5 } else { 0.22 + 0.56 * j as f64 }; let p = add(q.p, mul(q.u, f)); g.at(p[0], p[1] + 0.05, 0.02, 0.15, k.r * 0.6, &self.art["pin.png"], 1., 1.); } }
        if self.xmas { for r in &self.rows { let mut x = r[0] + 0.8; let mut n = 0; while x < r[1] { let y = lamp_y(x, r[2]) - 0.05; if x > v[0] - 2. && x < v[1] + 2. { let s = sprite(["pine", "red", "pine2", "gold"][n % 4]).0; g.at(x, y - 0.05, 0.03, [1.5, 0.52, 1.4, 0.5][n % 4], [172., 0., 8., 0.][n % 4], &s, 1., 0.95); } x += 2.35; n += 1; } } }
    }
    fn lanterns(&self, g: &mut Pen, sc: &Scene, t: f64, tick: u64, calm: f64) {
        let (w, h) = (g.cam.w as f32, g.cam.h as f32); let c = g.cam.c; let tf = t as f32; g.o.push(Op::Grad { a: [7., 11., 30.], b: [52., 44., 82.], b2: [34., 36., 66.], c: [5., 9., 22.], m: 0.5 });
        for d in sc.dust.iter().take(70) { let (x, y) = ((d[0] - c[0] as f32 * 0.0011).rem_euclid(1.) * w, d[1] * 0.40 * h); let l = 40. + 60. * d[2] + 24. * (tf * 1.7 + d[3] * 3.).sin(); g.disc(x, y, 0.9 * d[2] * h / 1080. + 0.4, [l, l, l * 1.1], 0.8, true); }
        let mx = (1.08 * w - c[0] as f32 * 0.0004 * w).rem_euclid(w * 1.6) - w * 0.2; let my = 0.17 * h; g.disc(mx, my, 0.16 * h, [30., 29., 34.], 1., true); g.disc(mx, my, 0.040 * h, [252., 244., 220.], 1., false); for (dx, dy, r) in [(-0.012, -0.008, 0.010), (0.010, 0.012, 0.007), (0.012, -0.014, 0.005)] { g.disc(mx + dx * h, my + dy * h, r * h, [226., 216., 192.], 0.55, false); }
        let tn = self.art["town.png"].clone(); let z = -34.; let tw = 62.; let th = tw * tn.aspect(); let v = g.view(z); let (a, b) = (v[0] - 1., v[1] + 1.); g.part([a, -th, z], [b - a, 0., 0.], [0., th, 0.], &tn, 1., 0.95, [a / tw, 0.], [(b - a) / tw, 1.]);
        // the town and the moon in the water
        let n = 16; for i in 0..n { let f = i as f64; let hh = th / n as f64; let o = 0.10 * ((f * 1.7 + t * 1.6).sin() + 0.5 * (f * 3.1 - t * 2.3).sin()) * (0.4 + f * 0.12); g.part([a, hh * (f + 1.), z], [b - a, 0., 0.], [0., -hh, 0.], &tn, 0.50 * (1. - i as f32 / n as f32 * 0.55), 0.8, [(a + o) / tw, 1. - (f + 1.) / n as f64], [(b - a) / tw, 1. / n as f64]); }
        for i in 0..26 { let f = i as f32 / 26.; let y = h * (0.535 + 0.44 * f * f); let l = h * (0.018 + 0.05 * f) * (1. + 0.5 * (tf * 1.4 + i as f32 * 2.1).sin()); let x = mx + h * 0.012 * (tf * 1.1 + i as f32 * 1.3).sin() * (1. + 2. * f); let k = h / 1080.; g.o.push(Op::Line { p: vec![[x - l, y, 1.6 * k], [x, y, 3.2 * k], [x + l, y, 1.6 * k]], c: [214., 206., 190.], dash: false, op: 0.34 * (1. - 0.6 * f) }); }
        for (i, d) in sc.dust.iter().enumerate() { let zz = 1.5 - 30. * (d[0] as f64).powi(2); let q = g.view(zz); let sp = q[1] - q[0] + 4.; let x = q[0] - 2. + (d[1] as f64 * 977. + i as f64 * 1.31 - c[0]).rem_euclid(sp); let s = (tf * (0.7 + d[2]) + d[3]).sin(); if s < 0. { continue; } let l = 0.25 + 0.5 * d[2] as f64; g.line(&[[x - l, 0., zz], [x, 0., zz], [x + l, 0., zz]], &|i| if i == 1 { 0.016 } else { 0.004 }, 0.6, [120., 124., 170.], 0.30 * s); }
        let lamp = |g: &mut Pen, b: &Bit| { let q = g.view(b.z); if b.x < q[0] - 1. || b.x > q[1] + 1. { return; } let tx = &self.art[["lamp0.png", "lamp1.png", "lamp2.png"][b.k]]; let x = b.x + 0.16 * (t * 0.23 + b.t).sin(); let y = 0.02 * (t * 1.2 + b.t).sin(); let hh = b.w * tx.aspect(); let f = (0.9 + 0.1 * (t * 5.1 + b.t * 7.).sin()) as f32; let far = (1. - 0.4 * (-b.z / 36.).min(1.)) as f32; g.quad([x - b.w / 2. + 0.03 * (t * 2.1 + b.t).sin(), y + hh * 0.86, b.z], [b.w, 0., 0.], [0., -hh * 0.86, 0.], tx, 0.34, 0.8); g.quad([x - b.w / 2., y - hh * 0.86, b.z], [b.w, 0., 0.], [0., hh, 0.], tx, 1., far); g.glow([x, y - hh * 0.35, b.z], b.w * 0.85, [66. * f * far, 36. * f * far, 12. * f * far], 1.); };
        let mut bi = 0; let mut ix: Vec<usize> = (0..sc.cards.len()).collect(); ix.sort_by(|a, b| sc.cards[*a].z.total_cmp(&sc.cards[*b].z));
        for i in ix {
            let k = &sc.cards[i]; while bi < self.bits.len() && self.bits[bi].z < k.z { lamp(g, &self.bits[bi]); bi += 1; } let q = g.view(k.z); if k.x < q[0] - k.w || k.x > q[1] + k.w { continue; } let Some(q) = self.pose(k, i, t, calm) else { continue }; let m = q.mid(); let f = (0.93 + 0.07 * (t * 4.3 + self.meta[i].ph * 5.).sin()) as f32; g.glow([m[0], m[1], k.z - 0.05], k.w * 0.95, [58. * f, 32. * f, 11. * f], 1.);
            let tx = sc.face(k, 300., tick); let n = 18; let hh = k.h / n as f64; for j in 0..n { let f = j as f64; let o = 0.022 * ((f * 1.35 + t * 2.0).sin() + 0.6 * (f * 2.6 - t * 2.9).sin()) * (0.6 + 0.12 * f); g.part([m[0] - k.w / 2. + o, 0.16 + hh * (f + 1.) * 0.92, k.z], [k.w, 0., 0.], [0., -hh * 0.92, 0.], &tx, 0.46 * (1. - j as f32 / n as f32).powf(1.2), 0.8, [0., 1. - (f + 1.) / n as f64], [1., 1. / n as f64]); }
            self.card(g, sc, k, &q, t, tick); g.at(m[0], m[1] + k.h / 2. + 0.055, k.z + 0.01, k.w * 1.16, 0., &self.art["raft.png"], 1., 0.95);
        }
        while bi < self.bits.len() { lamp(g, &self.bits[bi]); bi += 1; }
    }
    fn book(&self, g: &mut Pen, sc: &Scene, t: f64, tick: u64) {
        let (pw, ph) = (7.5, 8.9); let (g0, g1) = g.cam.ground(-0.12); let (gw, gh) = (g1[0] - g0[0], g1[1] - g0[1]); g.part([g0[0], g0[1], -0.12], [gw, 0., 0.], [0., gh, 0.], &sc.wood, 1., 1., [(g0[0] + 23.) / 46., (g0[1] + 15.5) / 31.], [gw / 46., gh / 31.]);
        let dur = 1.7; let k = self.spreads.iter().rposition(|s| t >= s.t); let u = k.map_or(0., |k| ((t - self.spreads[k].t) / dur).min(1.)); let open = k.map_or(false, |k| k > 0 || u >= 1.); let half = open || u > 0.5; let (a, b) = (if half { -pw - 0.25 } else { -0.1 }, pw + 0.25); g.shadow((a + b) / 2. + 0.16, 0.16, -0.11, b - a, ph + 0.5, 0., 0.25, 0.6);
        for s in if open { vec![1., -1.] } else { vec![1.] } { let x = |w: f64| if s > 0. { 0. } else { -w }; g.quad([x(pw + 0.22), -ph / 2. - 0.22, -0.06], [pw + 0.22, 0., 0.], [0., ph + 0.44, 0.], &self.art["dark"], 1., 1.); for j in 0..3 { let e = 0.07 - 0.022 * j as f64; g.quad([x(pw + e), -ph / 2. - e * 0.4, -0.05 + 0.015 * j as f64], [pw + e, 0., 0.], [0., ph + e, 0.], &self.art["edge"], 1., 0.86 + 0.05 * j as f32); } }
        let pg = |k: usize| self.art[["page0", "page1", "page2", "page3"][k % 4]].clone(); let (rp, lp) = match k { None => (0, None), Some(k) => (k, if u >= 1. { Some(k) } else if k > 0 { Some(k - 1) } else { None }) };
        g.quad([0., -ph / 2., 0.], [pw, 0., 0.], [0., ph, 0.], &pg(rp), 1., 1.); if let Some(l) = lp { g.quad([-pw, -ph / 2., 0.], [pw, 0., 0.], [0., ph, 0.], &pg(l), 1., 0.985); } if open { g.shadow(0., 0., 0.002, 0.10, ph * 0.98, 0., 0.22, 0.32); }
        // things that stand on the pages, from the back to the front
        for (s, sp) in self.spreads.iter().enumerate() { let fold = self.spreads.get(s + 1).map_or(1e9, |n| n.t - 0.35); if t < sp.t + 1. || t > fold + 0.7 { continue; } let f = ss((fold + 0.5 - t) / 0.55); for p in &sp.pops { Scene::draw_pop(&mut g.o, g.cam, p, p.x, p.y, t, 74. * f.max(0.03)); } }
        let mut ix: Vec<usize> = (0..sc.cards.len()).filter(|i| self.meta[*i].what != What::Title && t <= self.meta[*i].t1 + 0.5).collect(); ix.sort_by(|a, b| sc.cards[*a].y.total_cmp(&sc.cards[*b].y));
        for i in ix { let c = &sc.cards[i]; let Some(q) = self.pose(c, i, t, 1.) else { continue }; let l = q.v[1].abs(); g.shadow(c.x + 0.16, c.y - l * 0.5 + 0.02, 0.012, c.w * 0.98, l.max(0.05), 0., 0.10, 0.40 * q.op); self.card(g, sc, c, &q, t, tick); }
        // the turning page (or the cover)
        let cover = self.art["cover.jpg"].clone();
        if let Some(k) = k { if u < 1. {
            let pi = std::f64::consts::PI; let e = u * u * (3. - 2. * u); let th = pi * e; let first = k == 0; let n = if first { 1 } else { 14 }; let ds = pw / n as f64; let cu = if first { 0. } else { 1.15 * (pi * u).sin() }; let (mut x, mut z) = (0., 0.03); let back = pg(k); let front = if first { cover } else { pg(k - 1) };
            let mut seg = vec![]; for i in 0..n { let s = (i as f64 + 0.5) / n as f64; let a = (th - cu * (s - 0.35)).clamp(0., pi); let (dx, dz) = (ds * a.cos(), ds * a.sin()); seg.push((x, z, dx, dz, i)); x += dx; z = (z + dz).max(0.012); } g.shadow(x / 2. + 0.2 * (1. - e), 0., 0.006, x.abs().max(0.1), ph, 0., 0.3, 0.30 * (1. - (2. * e - 1.).abs() as f32 * 0.5));
            for (x, z, dx, dz, i) in seg { let (o, kk) = (i as f64 / n as f64, 1. / n as f64); let sh = (0.80 + 0.20 * (dx.abs() / ds)) as f32; let ov = if first { 1. } else { 1.03 }; if dx >= 0. { g.part([x, -ph / 2., z], [dx * ov, 0., dz * ov], [0., ph, 0.], &front, 1., sh, [o, 0.], [kk, 1.]); if first { self.cover(g, sc, [x, 0., z], [dx, 0., dz], tick); } } else { g.part([x + dx * ov, -ph / 2., z + dz * ov], [-dx * ov, 0., -dz * ov], [0., ph, 0.], &back, 1., sh, [1. - o - kk, 0.], [kk, 1.]); } }
        } } else { g.quad([0., -ph / 2. - 0.2, 0.03], [pw + 0.2, 0., 0.], [0., ph + 0.4, 0.], &cover, 1., 1.); self.cover(g, sc, [0., 0., 0.03], [pw + 0.2, 0., 0.], tick); }
        let (w, h) = (g.cam.w as f32, g.cam.h as f32); let tf = t as f32; for m in sc.dust.iter().take(36) { let zz = m[2]; let x = ((m[0] + g.cam.c[0] as f32 * 0.05 * zz + tf * 0.006).rem_euclid(1.1) - 0.05) * w; let y = ((m[1] - tf * 0.010 * zz + 0.02 * (tf * 0.6 + m[3]).sin()).rem_euclid(1.1) - 0.05) * h; let l = 18. + 14. * (tf * 1.3 + m[3]).sin(); g.disc(x, y, m[4] * zz * 2.2 * h / 1080., [l, l * 0.85, l * 0.55], 1., true); }
    }
    fn cover(&self, g: &mut Pen, sc: &Scene, o: V3, u: V3, tick: u64) { if let Some(i) = self.meta.iter().position(|m| m.what == What::Title) { let c = &sc.cards[i]; let k = c.w / 7.5; let t = sc.face(c, 900., tick); g.quad(add(add(o, mul(u, 0.5 - k / 2.)), [0., -c.h / 2., 0.004]), mul(u, k), [0., c.h, 0.], &t, 1., 1.); } }
    fn sketch(&self, g: &mut Pen, sc: &Scene, t: f64, tick: u64) {
        let v = g.view(0.); let s = 13.; g.part([v[0], v[2], 0.], [v[1] - v[0], 0., 0.], [0., v[3] - v[2], 0.], &self.art["sheet"], 1., 1., [v[0] / s, v[2] / s], [(v[1] - v[0]) / s, (v[3] - v[2]) / s]);
        // a dotted pencil way from picture to picture
        for i in 1..sc.cards.len() { let (a, b) = (&sc.cards[i - 1], &sc.cards[i]); let k = ss((t - b.t0 + 1.0) / 1.1); if k <= 0. { continue; } let m = 0.35 * (self.meta[i - 1].ph - 3.14).signum(); let n = 46; let p = |i: usize| { let u = i as f64 / n as f64; [a.x + (b.x - a.x) * u, a.y + (b.y - a.y) * u + m * (u * 6.2832).sin(), 0.] }; for j in (0..(n as f64 * k) as usize).step_by(2) { let q = p(j); if on_card(a, q[0], q[1], if self.meta[i - 1].what.inside() && self.meta[i - 1].what != What::Head { 0.12 } else { -0.05 }) || on_card(b, q[0], q[1], if self.meta[i].what.inside() && self.meta[i].what != What::Head { 0.12 } else { -0.05 }) { continue; } g.line(&[q, p(j + 1)], &|_| 0.035, 1.2, [186., 92., 70.], 0.8); } }
        let mut pen = None; let mut used = vec![];
        for (i, c) in sc.cards.iter().enumerate() {
            let u = t - c.t0; if u <= 0. || !g.sees(c) { continue; } let q = Pose::flat(c.x, c.y, 0., c.w, c.h, c.r);
            match &c.face {
                Face::Ready(tx) => if u > 1.7 { g.quad(q.p, q.u, q.v, tx, 1., 1.); } else { let k = (u / 1.6) as f32; g.reveal(&q, tx, &self.masks[2], k, 0.10, 1.); if k < 0.97 { pen = Some(add(q.p, add(mul(q.u, k as f64 * 0.94), mul(q.v, 0.5 + 0.18 * (u * 13.).sin())))); } },
                Face::Photo { path, focus, asp, dress, small, .. } => {
                    let real = ss(u - 2.5) as f32;
                    if real < 1. { used.push(i); let d = self.drawn.lock().unwrap().entry(i).or_insert_with(|| Arc::new(drawn(path, *focus, *asp, *dress, if sc.live { 480 } else { 960 * sc.fine.min(2) }).unwrap_or_else(|| [small.clone(), small.clone()]))).clone(); let kp = (u / 1.55).min(1.) as f32; let kc = ss((u - 1.25) / 1.25) as f32; if kc > 0. { g.reveal(&q, &d[1], &self.masks[1], kc, 0.16, 1.); } g.reveal(&q, &d[0], &self.masks[0], kp, 0.05, 1. - 0.45 * kc); if kp < 1. { let e = tip(kp as f64); pen = Some(add(q.p, add(mul(q.u, e[0]), mul(q.v, e[1])))); } }
                    if real > 0. { g.shadow(c.x + 0.05, c.y + 0.06, 0., c.w, c.h, c.r, 0.07, 0.34 * real); self.card(g, sc, c, &Pose { op: real, ..q }, t, tick); let (a, v) = rot(c.r); for b in self.bits.iter().filter(|b| b.t == self.meta[i].at) { let sx = if b.z == 0. { -1. } else { 1. }; let p = add([c.x, c.y, 0.], add(mul(a, sx * c.w * 0.5), mul(v, -c.h * 0.5))); g.at(p[0], p[1], 0., 0.92, c.r + 42. * sx + b.r, &self.art[["tape0.png", "tape1.png", "tape2.png"][b.k]], ss((u - 3.1 - 0.2 * b.z) / 0.35) as f32, 1.); } }
                }
            }
        }
        self.drawn.lock().unwrap().retain(|k, _| used.contains(k));
        if let Some(p) = pen { let r = 28.; let v = rot(r).1; let l = 2.5; let tx = &self.art["pencil.png"]; let w = l / tx.aspect(); let m = add(p, mul(v, -l * 0.473)); g.shadow(m[0] + 0.14, m[1] + 0.16, 0., w * 0.6, l * 0.9, r, 0.06, 0.28); g.at(m[0], m[1], 0.02, w, r, tx, 1., 1.); }
    }
    fn train(&self, g: &mut Pen, sc: &Scene, t: f64, tick: u64, dive: f64) {
        let (w, h) = (g.cam.w as f32, g.cam.h as f32); let u = t / sc.len; let (e1, e2) = (ss((u - 0.50) / 0.22) as f32, ss((u - 0.76) / 0.20) as f32); let c3 = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| mix(mix(a, b, e1), c, e2);
        g.o.push(Op::Grad { a: c3([88., 152., 212.], [104., 128., 188.], [22., 28., 66.]), b: c3([222., 236., 242.], [255., 200., 138.], [150., 104., 132.]), b2: [126., 160., 92.], c: [110., 150., 80.], m: 0.5 });
        let (sx, sy) = (w * 0.66, h * (0.14 + 0.27 * u as f32)); g.disc(sx, sy, h * 0.17, mix([46., 42., 28.], [80., 48., 20.], e1), 1. - e2 * 0.7, true); g.disc(sx, sy, h * 0.032, c3([255., 250., 226.], [255., 226., 160.], [255., 170., 120.]), 1. - e2 * 0.8, false);
        let gy = 2.4; for (k, z, tw) in [("mount.png", -160., 250.), ("hills.png", -92., 128.)] { let tx = &self.art[k]; let th = tw * tx.aspect(); let v = g.view(z); let (a, b) = (v[0] - 1., v[1] + 1.); g.part([a, gy - th * 0.93, z], [b - a, 0., 0.], [0., th, 0.], tx, 1., 1., [a / tw, 0.], [(b - a) / tw, 1.]); }
        let v = g.view(-95.); let (a, b) = (v[0] - 2., v[1] + 2.); let near = (g.cam.c[2] - 1.2).min(4.5); g.part([a, gy, -95.], [b - a, 0., 0.], [0., 0., 95. + near], &self.art["grass.jpg"], 1., 1., [a / 9., 0.], [(b - a) / 9., 11.]);
        for b in self.bits.iter().filter(|b| b.k < 3) { let q = g.view(b.z); if b.x < q[0] - 4. || b.x > q[1] + 4. { continue; } let tx = &self.art[["tree0.png", "tree1.png", "tree2.png"][b.k]]; let hh = b.w * tx.aspect(); g.shadow(b.x + b.w * 0.1, gy, b.z, b.w * 0.5, 0.04, 0., 0.10, 0.25); g.quad([b.x - b.w / 2., gy - hh, b.z], [b.w, 0., 0.], [0., hh, 0.], tx, 1., 1.); }
        g.o.push(Op::Tint { c: c3([1., 1., 1.], [1.06, 0.88, 0.70], [0.42, 0.42, 0.66]) });
        let v = g.view(0.); for (i, k) in sc.cards.iter().enumerate() { if k.x < v[0] - k.w || k.x > v[1] + k.w { continue; } let Some(mut q) = self.pose(k, i, t, 1.) else { continue }; for s in [-0.36, 0.36] { let x = k.x + s * k.w; g.line(&[[x, k.y, -0.06], [x, gy + 0.1, -0.06]], &|_| 0.15, 1., mix([92., 62., 38.], [44., 34., 36.], e2), 1.); g.line(&[[x - 0.03, k.y, -0.05], [x - 0.03, gy + 0.1, -0.05]], &|_| 0.05, 1., mix([146., 104., 66.], [70., 54., 52.], e2), 1.); } if e2 > 0. { g.glow([k.x, k.y, -0.1], k.w * 0.9, [46. * e2, 32. * e2, 14. * e2], 1.); } q.shade = 1. - 0.12 * e2; self.card(g, sc, k, &q, t, tick); }
        for b in self.bits.iter().filter(|b| b.k == 9) { if (b.x - g.cam.c[0]).abs() > 12. { continue; } let c = mix([74., 58., 44.], [30., 26., 32.], e2); g.line(&[[b.x, gy + 1., b.z], [b.x, -4.6, b.z]], &|_| 0.13, 1., c, 1.); g.line(&[[b.x - 0.6, -1.9, b.z], [b.x + 0.6, -1.9, b.z]], &|_| 0.09, 1., c, 1.); }
        // glass and carriage move with the traveller; for a clip he leans out of the window
        if dive < 0.99 { let k = 1. + 1.1 * dive; let d = 3.; let c = g.cam.c; let (qw, qh) = (d * w as f64 / g.cam.f * k, d * h as f64 / g.cam.f * k); g.quad([c[0] - qw / 2., c[1] - qh / 2. - 0.02 * (k - 1.) * qh + 0.0006 * (t * 5.).sin(), c[2] - d], [qw, 0., 0.], [0., qh, 0.], &self.art["carriage.png"], 1., 1. - 0.10 * e1 - 0.22 * e2); }
    }
    fn tree(&self, g: &mut Pen, sc: &Scene, t: f64, tick: u64, calm: f64) {
        let v = g.view(0.); let up = (-g.cam.c[1] / (self.high + 1.)).clamp(0., 1.) as f32; let mid = mix([206., 228., 234.], [186., 216., 234.], up); g.o.push(Op::Grad { a: mix([134., 188., 226.], [98., 158., 214.], up), b: mid, b2: mid, c: mix([246., 240., 220.], [226., 236., 236.], up), m: 0.55 });
        for i in 0..14 { let z = -26. - 3. * (i % 5) as f64; let q = g.view(z); let sp = q[1] - q[0] + 30.; let x = q[0] - 15. + (i as f64 * 17.7 + t * 0.18 - g.cam.c[0] * 0.2).rem_euclid(sp); let y = -9. - 7.3 * i as f64; if y < q[2] - 4. || y > q[3] + 4. { continue; } g.at(x, y, z, 15. + (i % 4) as f64 * 4., 0., &self.art["cloud.png"], 0.9, 1.); }
        let m = &self.art["meadow.png"]; let z = -5.; let q = g.view(z); let mw = 44.; let mh = mw * m.aspect(); let (a, b) = (q[0] - 1., q[1] + 1.); let y0 = 0.1 - mh * 0.40; if q[3] > y0 { g.quad([a, y0 + mh - 0.5, z - 0.1], [b - a, 0., 0.], [0., 60., 0.], &self.art["green"], 1., 0.86); g.part([a, y0, z], [b - a, 0., 0.], [0., mh, 0.], m, 1., 1., [a / mw, 0.], [(b - a) / mw, 1.]); }
        // how high the tree is now
        let mut top = 2.6 + 3.2 * ss(t / 7.); for r in &self.rows { top = top.max(5.8 + (r[0] + 1.3 - 5.8) * ss((t - r[3] + 1.6) / 3.4)); } let l = self.rows[self.rows.len() - 1]; top += (l[0] + 3.2 - top).max(0.) * ss((t - l[3] - 1.) / 4.);
        let wd = |h: f64| (0.14 + 0.085 * (top - h).max(0.)).min(0.55 + 0.022 * top) + 0.5 * (-h * 1.1).exp().min(1.) * (top / 14.).min(1.);
        let leaf = |g: &mut Pen, b: &Bit| { if t < b.t || b.x < v[0] - 1. || b.x > v[1] + 1. || b.y < v[2] - 1. || b.y > v[3] + 1. { return; } let k = back_ease((t - b.t) / 1.1); let tx = &self.art[["leaf0.png", "leaf1.png", "leaf2.png", "leaf3.png"][b.k]]; g.at(b.x + 0.03 * (t * 0.9 + b.x).sin(), b.y, 0., b.w * k.max(0.02) * if b.k == 3 { 0.8 } else { 1. }, b.r + 5. * (t * 1.1 + b.r).sin(), tx, 1., (0.80 + 0.22 * b.z) as f32); };
        let (w, h) = (g.cam.w as f64, g.cam.h as f64); let cc = g.cam.c; let s = 6. / g.cam.f; for (i, d) in sc.dust.iter().take(22).enumerate() { let k = 0.5 + d[2] as f64; let x = (d[0] as f64 * 1.2 + t * 0.022 * k + 0.02 * (t * 0.9 + d[3] as f64).sin() - cc[0] * 0.012).rem_euclid(1.2) - 0.1; let y = (d[1] as f64 * 1.2 + t * 0.032 * k - cc[1] * 0.02).rem_euclid(1.2) - 0.1; g.at(cc[0] + (x - 0.5) * w * s, cc[1] + (y - 0.5) * h * s, cc[2] - 6., 0.085 * k, t * 30. * k + i as f64 * 50., &self.art["leaf3.png"], 0.8, 1.); }
        for b in self.bits.iter().filter(|b| b.z < 0.5) { leaf(g, b); }
        for r in &self.rows { let gr = ss((t - r[3]) / 3.4); if gr <= 0. { continue; } let l = r[2] * gr; let n = (l / 0.3) as usize + 2; let p: Vec<V3> = (0..=n).map(|i| { let c = branch(r[0], r[1], l * i as f64 / n as f64); [c[0], c[1], 0.] }).collect(); let bw = |i: usize| 0.05 + 0.26 * gr * (1. - i as f64 / n as f64).powf(0.8); g.line(&p, &bw, 1.2, [88., 58., 38.], 1.); let q: Vec<V3> = p.iter().enumerate().map(|(i, c)| [c[0], c[1] - 0.2 * bw(i), 0.]).collect(); g.line(&q, &|i| 0.42 * bw(i), 0.7, [140., 100., 66.], 0.9); }
        { let n = (top / 0.5) as usize + 2; let hh = |i: usize| top * i as f64 / n as f64; let of = |k: f64| -> Vec<V3> { (0..=n).map(|i| [trunk_x(hh(i)) + k * wd(hh(i)), 0.12 - hh(i), 0.]).collect() }; g.shadow(0.3, 0.12, -0.02, wd(0.) * 2.4, 0.1, 0., 0.22, 0.35); g.line(&of(0.), &|i| wd(hh(i)), 1.5, [84., 56., 36.], 1.); g.line(&of(-0.12), &|i| 0.62 * wd(hh(i)), 1., [116., 80., 52.], 1.); g.line(&of(-0.24), &|i| 0.16 * wd(hh(i)), 0.6, [156., 116., 78.], 0.9); g.line(&of(0.10), &|i| 0.05 * wd(hh(i)), 0.4, [74., 50., 34.], 0.8); }
        for b in self.bits.iter().filter(|b| b.z >= 0.5) { leaf(g, b); }
        for (i, k) in sc.cards.iter().enumerate() {
            let me = &self.meta[i]; if !g.sees(k) { continue; }
            if !me.what.inside() { for s in [-0.34, 0.34] { let x = k.x + s * k.w; g.line(&[[x, k.y, -0.02], [x, 0.35, -0.02]], &|_| 0.17, 1.2, [104., 70., 42.], 1.); g.line(&[[x - 0.03, k.y, -0.01], [x - 0.03, 0.33, -0.01]], &|_| 0.05, 0.8, [160., 116., 74.], 1.); } g.shadow(k.x + 0.05, k.y + 0.07, -0.01, k.w, k.h, 0., 0.08, 0.4); self.card(g, sc, k, &Pose::flat(k.x, k.y, 0., k.w, k.h, 0.), t, tick); continue; }
            let Some(q) = self.pose(k, i, t, calm) else { continue }; let c = q.mid(); let e = add(c, mul(rot(k.r).1, -me.a[2] * k.h * 0.45)); g.line(&[[me.a[0], me.a[1], 0.], [(me.a[0] + e[0]) / 2. + 0.06, (me.a[1] + e[1]) / 2., 0.], e], &|_| 0.07, 1.1, [98., 88., 44.], q.op);
            g.shadow(c[0] + 0.07, c[1] + 0.09, 0., q.u[0].hypot(q.u[1]), q.v[0].hypot(q.v[1]), k.r, 0.09, 0.36 * q.op); self.card(g, sc, k, &q, t, tick); for (dx, r) in [(-0.16, -55.), (0.16, 52.)] { g.at(me.a[0] + dx, me.a[1] + 0.33 * me.a[2], 0., 0.42, r, &self.art[if dx < 0. { "leaf0.png" } else { "leaf1.png" }], q.op, 1.); }
        }
    }
    fn stars(&self, g: &mut Pen, sc: &Scene, t: f64, tick: u64) {
        let (w, h) = (g.cam.w as f32, g.cam.h as f32); let tf = t as f32; let c = g.cam.c; let k = self.rows[0][0]; g.back(&self.art["sky.jpg"], c[0] * 0.0042 / k, c[1] * 0.0042 / k, 1.0 + 1.3 / (1. + g.cam.d * 0.05));
        let zf = (12. / g.cam.d as f32).powf(0.35); for (i, d) in sc.dust.iter().enumerate() { let q = 0.004 + 0.012 * d[2]; let x = ((d[0] - 0.5 - c[0] as f32 * q) * 1.1 * zf + 0.5).rem_euclid(1.1) - 0.05; let y = ((d[1] - 0.5 - c[1] as f32 * q * 1.7) * 1.1 * zf + 0.5).rem_euclid(1.1) - 0.05; let l = (0.55 + 0.45 * (tf * (0.8 + d[2]) + d[3]).sin()) * (90. + 130. * d[2]); let cc = [[1., 0.95, 0.85], [0.85, 0.92, 1.], [1., 0.86, 0.74]][i % 3]; g.disc(x * w, y * h, (0.9 + d[4] * 0.55) * h / 1080., cc.map(|v| v * l), 1., true); }
        let n = (t / 13.).floor(); let u = t - n * 13. - 5.; if u > 0. && u < 1.1 { let r = |k: f64| ((n * 12.9898 + k * 78.233).sin() * 43758.5453).rem_euclid(1.) as f32; let (x, y) = ((0.15 + 0.6 * r(1.)) * w, (0.08 + 0.25 * r(2.)) * h); let (dx, dy) = (0.34 * w, 0.16 * h * (0.6 + r(3.))); let e = u as f32 / 1.1; for j in 0..14 { let a = e - j as f32 * 0.016; if a < 0.016 { break; } g.o.push(Op::Line { p: vec![[x + dx * a, y + dy * a, 2.6 * h / 1080.], [x + dx * (a - 0.016), y + dy * (a - 0.016), 2.4 * h / 1080.]], c: [240., 244., 255.], dash: false, op: (1. - j as f32 / 14.) * (1. - e) }); } }
        // the line that joins the stars
        let ix: Vec<usize> = (0..sc.cards.len()).filter(|i| self.meta[*i].what.inside()).collect(); let end = ss((t - self.last - 1.) / 5.) as f32; let mut p: Vec<Vec<V3>> = vec![]; let mut join = |a: &Card, b: &Card, k: f64| { let mut q = vec![]; for i in 0..=((60. * k) as usize) { let u = i as f64 / 60.; let (x, y) = (a.x + (b.x - a.x) * u, a.y + (b.y - a.y) * u); let gap = |c: &Card| if matches!(c.face, Face::Ready(_)) { -0.05 } else { 0.06 }; if !on_card(a, x, y, gap(a)) && !on_card(b, x, y, gap(b)) { q.push([x, y, 0.]); } } if q.len() > 1 { p.push(q); } };
        for q in ix.windows(2) { let k = ss((t - self.meta[q[1]].at + 2.0) / 1.6); if k <= 0. { break; } join(&sc.cards[q[0]], &sc.cards[q[1]], k); if k < 1. { break; } } if ix.len() > 2 && t > self.last + 0.5 { join(&sc.cards[ix[ix.len() - 1]], &sc.cards[ix[0]], ss((t - self.last - 0.5) / 3.)); }
        for p in &p { g.line(p, &|_| 0.16, 7. + 10. * end, [120., 130., 220.], 0.16); g.line(p, &|_| 0.035, 2.0 + 3.0 * end, mix([190., 208., 255.], [255., 226., 160.], end), 0.85); }
        let far = (g.cam.d / 14.).max(1.).powf(0.6); for i in &ix { let c = &sc.cards[*i]; let on = ss((t - c.t0) / 1.2) as f32; let b = (1. - if matches!(c.face, Face::Ready(_)) { 1. } else { 0.75 } * on) * (0.8 + 0.2 * (t * 1.9 + self.meta[*i].ph).sin()) as f32; g.glow([c.x, c.y, 0.], 0.34 * far, [150. * b, 160. * b, 200. * b], 1.); g.glow([c.x, c.y, 0.], 0.10 * far, [220. * b; 3], 1.); if on > 0. { g.glow([c.x, c.y, 0.], c.w * 0.78, [26. * on, 28. * on, 52. * on], 1.); } }
        for (i, k) in sc.cards.iter().enumerate() { if !g.sees(k) { continue; } let Some(q) = self.pose(k, i, t, 1.) else { continue }; self.card(g, sc, k, &q, t, tick); }
    }
    fn slides(&self, g: &mut Pen, sc: &Scene, t: f64, tick: u64) {
        let v = g.view(0.); let wt = &self.art["paperwall.jpg"]; let s = 15.; let th = s * wt.aspect(); g.part([v[0], v[2], 0.], [v[1] - v[0], 0., 0.], [0., v[3] - v[2], 0.], wt, 1., 1., [v[0] / s + 0.5, v[2] / th + 0.5], [(v[1] - v[0]) / s, (v[3] - v[2]) / th]); g.o.push(Op::Tint { c: [0.66, 0.62, 0.60] });
        let fl = (1. + 0.012 * (t * 31.).sin() + 0.010 * (t * 17.3).sin()) as f32; g.glow([0., 0., 0.], 3.9, [40. * fl, 33. * fl, 24. * fl], 1.); let (sw, sh) = (6., 4.);
        g.shadow(0.10, 0.14, 0., sw + 0.5, sh + 0.5, 0., 0.16, 0.55); let e = Arc::new(Tex::new(Img::new(4, 4, [30, 27, 25, 255]))); g.quad([-sw / 2. - 0.16, -sh / 2. - 0.16, 0.], [sw + 0.32, 0., 0.], [0., sh + 0.32, 0.], &e, 1., 1.); g.line(&[[-sw / 2. - 0.42, -sh / 2. - 0.26, 0.], [sw / 2. + 0.42, -sh / 2. - 0.26, 0.]], &|_| 0.17, 1., [92., 84., 76.], 1.); g.line(&[[-sw / 2. - 0.40, -sh / 2. - 0.29, 0.], [sw / 2. + 0.40, -sh / 2. - 0.29, 0.]], &|_| 0.04, 1., [168., 158., 146.], 1.);
        for (i, c) in sc.cards.iter().enumerate() {
            let m = &self.meta[i]; if t < c.t0 || t > m.t1 + 0.45 { continue; } let a = if i == 0 { 1. } else { ss((t - c.t0) / 0.42) }; let b = ss((t - m.t1) / 0.42); if a > 0.999 && b < 0.001 { self.card(g, sc, c, &Pose { shade: fl, ..Pose::flat(0., 0., 0., c.w, c.h, 0.) }, t, tick); continue; }
            let dx = (sw + 0.3) * (1. - a - b); let (x0, x1) = ((dx - c.w / 2.).max(-sw / 2.), (dx + c.w / 2.).min(sw / 2.)); if x1 > x0 { g.part([x0, -c.h / 2., 0.], [x1 - x0, 0., 0.], [0., c.h, 0.], &sc.face(c, 500., tick), 1., 0.94, [(x0 - dx + c.w / 2.) / c.w, 0.], [(x1 - x0) / c.w, 1.]); }
        }
        g.quad([-4.6, -2.3, 0.6], [9.2, 0., 0.], [0., 5.175, 0.], &self.art["beam.png"], 0.42 * fl, 1.); for d in sc.dust.iter().take(60) { let y = (d[1] as f64 - t * 0.012 * d[2] as f64).rem_euclid(1.) * 4.6 - 2.1; let x = (d[0] as f64 * 2. - 1.) * (0.3 + 3.4 * (2.6 - y) / 4.7) + 0.12 * (t * 0.5 + d[3] as f64).sin(); let l = 34. * d[2] * (0.6 + 0.4 * (t as f32 * 0.9 + d[3]).sin()); g.glow([x, y, 0.9], 0.012 * d[4] as f64, [l * 1.5, l * 1.4, l * 1.1], 1.); }
        g.at(0.1, 2.33, 1.6, 2.5, 0., &self.art["projector.png"], 1., 1.25); g.glow([0.1, 1.98, 1.6], 0.42, [52. * fl, 44. * fl, 30. * fl], 1.);
    }
    fn gallery(&self, g: &mut Pen, sc: &Scene, t: f64, tick: u64) {
        let (fy, cy) = (2.9, -4.2); let near = g.cam.c[2] - 0.7; let v = g.view(0.); g.o.push(Op::Grad { a: [150., 146., 140.], b: [150., 146., 140.], b2: [90., 70., 50.], c: [70., 54., 38.], m: 0.5 }); let (x0, x1) = (v[0] - 1., v[1] + 1.); let s = 5.5;
        for r in &self.rows { let (a, b) = (r[0].max(x0), r[1].min(x1)); if b > a { g.part([a, cy, 0.], [b - a, 0., 0.], [0., fy - cy, 0.], &self.art[["wall0", "wall1", "wall2", "wall3"][r[2] as usize % 4]], 1., 0.93, [a / s, 0.], [(b - a) / s, (fy - cy) / s]); } }
        let white = &self.art["white"]; g.quad([x0, fy - 0.26, 0.02], [x1 - x0, 0., 0.], [0., 0.26, 0.], white, 1., 0.9); g.line(&[[x0, fy - 0.26, 0.02], [x1, fy - 0.26, 0.02]], &|_| 0.012, 0.8, [150., 146., 138.], 1.);
        for r in self.rows.iter().skip(1) { let x = r[0]; if x < x0 - 1. || x > x1 + 1. { continue; } g.shadow(x + 0.12, (fy + cy) / 2., 0.01, 0.62, fy - cy, 0., 0.14, 0.3); g.quad([x - 0.3, cy, 0.16], [0.6, 0., 0.], [0., fy - cy, 0.], white, 1., 0.88); for (d, c) in [(-0.3, 170.), (0.3, 160.), (-0.18, 204.), (0.18, 204.)] { g.line(&[[x + d, cy, 0.17], [x + d, fy, 0.17]], &|_| 0.017, 0.7, [c + 6., c, c - 10.], 0.9); } }
        for (i, k) in sc.cards.iter().enumerate() { if k.x < x0 - k.w || k.x > x1 + k.w { continue; } let Some(q) = self.pose(k, i, t, 1.) else { continue }; let words = matches!(k.face, Face::Ready(_)); let lw = k.w * 1.9; g.quad([k.x - lw / 2., cy + 0.35, 0.01], [lw, 0., 0.], [0., 6.4, 0.], &self.art["lightcone.png"], if words { 0.30 } else { 0.42 }, 1.); if !words { g.shadow(k.x + 0.02, k.y + 0.17, 0.015, k.w, k.h, 0., 0.15, 0.50); } self.card(g, sc, k, &q, t, tick); }
        // floor with a hint of a reflection, ceiling with lamps
        let (a, b) = (x0 - 2., x1 + 2.); g.part([a, fy, 0.], [b - a, 0., 0.], [0., 0., near], &sc.wood, 1., 0.80, [a / 11., 0.], [(b - a) / 11., near / 7.]); g.quad([a, cy, 0.], [b - a, 0., 0.], [0., 0., near], &self.art["ceil"], 1., 0.74); g.line(&[[a, cy + 0.02, 1.7], [b, cy + 0.02, 1.7]], &|_| 0.09, 1., [48., 46., 44.], 1.);
        for k in &sc.cards { if k.x < x0 - 3. || k.x > x1 + 3. { continue; } g.quad([k.x - k.w / 2., fy + k.h * 0.9 + 1.2, 0.], [k.w, 0., 0.], [0., -k.h, 0.], &sc.face(k, 200., tick), 0.055, 1.); g.line(&[[k.x, cy + 0.05, 1.7], [k.x, cy + 0.42, 1.5]], &|_| 0.17, 1., [40., 38., 37.], 1.); g.glow([k.x, cy + 0.44, 1.48], 0.20, [150., 136., 108.], 1.); }
        for b in &self.bits { let q = g.view(b.z); if b.x < q[0] - 2. || b.x > q[1] + 2. { continue; } let tx = &self.art[["guest0.png", "guest1.png", "guest2.png", "guest3.png", "bench.png"][b.k]]; let hh = b.w * tx.aspect(); g.shadow(b.x + 0.05, fy - 0.01, b.z, b.w * if b.k == 4 { 0.85 } else { 0.42 }, 0.03, 0., 0.09, 0.45); let (a, w) = rot(if b.k < 4 { 0.35 * (t * 0.5 + b.x).sin() } else { 0. }); let (u, w) = (mul(a, b.w), mul(w, hh)); g.quad(sub(sub([b.x, fy + 0.02, b.z], mul(u, 0.5)), w), u, w, tx, 1., 0.92); }
    }
}

#[cfg(test)]
mod tests { use super::*; #[test] fn styles_known() { for (i, s) in STYLES.iter().enumerate() { assert_eq!(index(s.0), Some(i)); if i > 0 { for k in needs(i) { assert!(pic(k).width() > 8); } } } } }
