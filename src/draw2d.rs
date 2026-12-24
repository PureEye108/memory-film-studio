//! Drawing on flat pictures: text, paper, filled areas and ink strokes. Used for the map and the cards.
use crate::engine::Img;
use crate::util::Rng;
use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use rayon::prelude::*;
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Copy, PartialEq)] pub enum F { Dance, Dance2, Play, PlayI, Be, BeB }
pub fn font(f: F) -> &'static FontRef<'static> {
    static L: std::sync::OnceLock<Vec<FontRef<'static>>> = std::sync::OnceLock::new();
    let l = L.get_or_init(|| [&include_bytes!("../assets/DancingScript-Bold.ttf")[..], include_bytes!("../assets/DancingScript-SemiBold.ttf"), include_bytes!("../assets/Playfair-SemiBold.ttf"), include_bytes!("../assets/Playfair-Italic.ttf"), include_bytes!("../assets/BeVietnamPro-Regular.ttf"), include_bytes!("../assets/BeVietnamPro-SemiBold.ttf")].iter().map(|b| FontRef::try_from_slice(b).unwrap()).collect());
    &l[match f { F::Dance => 0, F::Dance2 => 1, F::Play => 2, F::PlayI => 3, F::Be => 4, F::BeB => 5 }]
}
/// Pillow-style size: `px` is the em size
fn sc(f: F, px: f32) -> PxScale { let q = font(f); PxScale::from(px * q.height_unscaled() / q.units_per_em().unwrap_or(1000.)) }
pub fn width(f: F, px: f32, s: &str) -> f32 { let q = font(f).as_scaled(sc(f, px)); let mut l = None; s.nfc().map(|c| { let g = q.glyph_id(c); let k = l.map_or(0., |p| q.kern(p, g)); l = Some(g); if g.0 == 0 { 0. } else { k + q.h_advance(g) } }).sum() }
pub fn fit(f: F, px: f32, s: &str, max: f32) -> f32 { let w = width(f, px, s); if w > max { px * max / w } else { px } }
/// x anchor: 0 left, .5 middle, 1 right. y is the middle of the line.
pub fn text(im: &mut Img, f: F, px: f32, x: f32, y: f32, anchor: f32, col: [u8; 3], op: f32, s: &str) {
    let q = font(f).as_scaled(sc(f, px)); let mut cx = x - width(f, px, s) * anchor; let by = y + (q.ascent() + q.descent()) / 2.; let mut l = None;
    for c in s.nfc() { let g = q.glyph_id(c); if g.0 == 0 { continue; } if let Some(p) = l { cx += q.kern(p, g); } l = Some(g);
        if let Some(o) = q.outline_glyph(g.with_scale_and_position(sc(f, px), ab_glyph::point(cx, by))) { let b = o.px_bounds(); o.draw(|i, j, v| { let (a, b) = (b.min.x as i32 + i as i32, b.min.y as i32 + j as i32); put(im, a, b, col, v.min(1.) * op); }); }
        cx += q.h_advance(g); }
}
#[inline] pub fn put(im: &mut Img, x: i32, y: i32, c: [u8; 3], a: f32) { if x < 0 || y < 0 || x >= im.w as i32 || y >= im.h as i32 || a <= 0. { return; } let p = &mut im.p[y as usize * im.w + x as usize]; for n in 0..3 { p[n] = (p[n] as f32 + (c[n] as f32 - p[n] as f32) * a + 0.5) as u8; } p[3] = (p[3] as f32 + (255. - p[3] as f32) * a + 0.5) as u8; }
pub fn wrap(f: F, px: f32, s: &str, max: f32) -> Vec<String> { let mut o = vec![]; for l in s.lines() { let mut c = String::new(); for w in l.split_whitespace() { let t = if c.is_empty() { w.to_string() } else { format!("{c} {w}") }; if width(f, px, &t) > max && !c.is_empty() { o.push(c); c = w.into(); } else { c = t; } } o.push(c); } o }
/// smooth random field with mean 0 and spread 1; sy/sx = size of the blobs in pixels
pub struct Noise { g: Vec<f32>, w: usize, h: usize, sx: f32, sy: f32 }
impl Noise {
    pub fn new(h: usize, w: usize, sy: f32, sx: f32, seed: u64) -> Noise { let (gw, gh) = ((w as f32 / sx) as usize + 4, (h as f32 / sy) as usize + 4); let mut r = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1); for _ in 0..8 { r.f(); } Noise { g: (0..gw * gh).map(|_| (r.f() + r.f() + r.f() + r.f() - 2.) * 2.4).collect(), w: gw, h: gh, sx, sy } }
    pub fn at(&self, x: f32, y: f32) -> f32 { let (u, v) = (x / self.sx, y / self.sy); let (i, j) = (u as usize, v as usize); let s = |t: f32| t * t * (3. - 2. * t); let (a, b) = (s(u - i as f32), s(v - j as f32)); let g = |i: usize, j: usize| self.g[j.min(self.h - 1) * self.w + i.min(self.w - 1)]; (g(i, j) * (1. - a) + g(i + 1, j) * a) * (1. - b) + (g(i, j + 1) * (1. - a) + g(i + 1, j + 1) * a) * b }
}
pub fn paper(w: usize, h: usize, col: [u8; 3], seed: u64) -> Img { paper_fine(w, h, col, seed, 1) }
/// paper with more pixels (k times) but the same grain
pub fn paper_fine(w: usize, h: usize, col: [u8; 3], seed: u64, k: usize) -> Img { let (a, b) = (Noise::new(h, w, 24., 24., seed), Noise::new(h, w, 2., 2., seed + 1)); let mut o = Img::new(w * k, h * k, [0, 0, 0, 255]); let q = 1. / k as f32; o.p.par_chunks_mut(w * k).enumerate().for_each(|(y, r)| for (x, p) in r.iter_mut().enumerate() { let (x, y) = (x as f32 * q, y as f32 * q); let n = a.at(x, y) * 2.4 + b.at(x, y) * 1.4; for c in 0..3 { p[c] = (col[c] as f32 + n).clamp(0., 255.) as u8; } }); o }
thread_local! { static FINE: std::cell::Cell<usize> = const { std::cell::Cell::new(1) }; }
/// how many times finer the cards with words are drawn: 1 up to Full HD, 2 for 4K, 3 for 8K
pub fn fine() -> usize { FINE.with(|f| f.get()) }
pub fn set_fine(k: usize) { FINE.with(|f| f.set(k)) }
pub fn frame(im: &mut Img, m: i32, t: i32, c: [u8; 3]) { let (w, h) = (im.w as i32, im.h as i32); for y in m..h - m { for x in m..w - m { if x < m + t || y < m + t || x >= w - m - t || y >= h - m - t { put(im, x, y, c, 1.); } } } }
/// even-odd fill of many rings into a coverage mask
pub fn fill(rings: &[Vec<[f32; 2]>], w: usize, h: usize) -> Vec<u8> {
    const V: usize = 4; let n = h * V; let mut bk: Vec<Vec<f32>> = vec![vec![]; n];
    for r in rings { let l = r.len(); if l < 3 { continue; } for i in 0..l { let (a, b) = (r[i], r[(i + 1) % l]); if a[1] == b[1] { continue; } let (a, b) = if a[1] < b[1] { (a, b) } else { (b, a) }; if b[1] < 0. || a[1] > h as f32 { continue; }
        let y0 = ((a[1] * V as f32 - 0.5).ceil().max(0.)) as usize; let y1 = ((b[1] * V as f32 - 0.5).ceil().max(0.) as usize).min(n); let k = (b[0] - a[0]) / (b[1] - a[1]); for (y, q) in bk.iter_mut().enumerate().take(y1).skip(y0) { q.push(a[0] + ((y as f32 + 0.5) / V as f32 - a[1]) * k); } } }
    let mut m = vec![0u8; w * h];
    m.par_chunks_mut(w).zip(bk.par_chunks_mut(V)).for_each(|(o, qs)| { let mut acc = vec![0f32; w + 2];
        for q in qs { q.sort_by(f32::total_cmp); for s in q.chunks_exact(2) { let (a, b) = (s[0].clamp(0., w as f32), s[1].clamp(0., w as f32)); if b <= a { continue; } let (i, j) = (a as usize, b as usize); let mut ad = |x: f32, i: usize, s: f32| { let f = x - i as f32; acc[i] += s * (1. - f); acc[i + 1] += s * f; }; ad(a, i, 1.); ad(b, j, -1.); } }
        let mut t = 0.; for x in 0..w { t += acc[x]; o[x] = (t * 255. / V as f32 + 0.5).clamp(0., 255.) as u8; } });
    m
}
/// ink line with even coverage at the joints
pub fn stroke(im: &mut Img, p: &[[f32; 2]], wd: f32, c: [u8; 3], op: f32) {
    for q in p.chunks(63).enumerate().map(|(i, _)| &p[(i * 63).saturating_sub(1)..(i * 63 + 63).min(p.len())]) { if q.len() < 2 { continue; }
        let r = wd / 2. + 1.; let (x0, y0) = (q.iter().fold(f32::MAX, |a, b| a.min(b[0])) - r, q.iter().fold(f32::MAX, |a, b| a.min(b[1])) - r); let (x1, y1) = (q.iter().fold(f32::MIN, |a, b| a.max(b[0])) + r, q.iter().fold(f32::MIN, |a, b| a.max(b[1])) + r);
        let (x0, y0, x1, y1) = (x0.max(0.) as usize, y0.max(0.) as usize, (x1.max(0.) as usize + 1).min(im.w), (y1.max(0.) as usize + 1).min(im.h)); if x1 <= x0 || y1 <= y0 { continue; } let (w, h) = (x1 - x0, y1 - y0); let mut m = vec![0f32; w * h];
        for s in q.windows(2) { let (a, b) = (s[0], s[1]); let (dx, dy) = (b[0] - a[0], b[1] - a[1]); let l2 = (dx * dx + dy * dy).max(1e-6);
            for y in ((a[1].min(b[1]) - r).max(y0 as f32) as usize)..((a[1].max(b[1]) + r + 1.).max(0.) as usize).min(y1) { for x in ((a[0].min(b[0]) - r).max(x0 as f32) as usize)..((a[0].max(b[0]) + r + 1.).max(0.) as usize).min(x1) { let (px, py) = (x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]); let u = ((px * dx + py * dy) / l2).clamp(0., 1.); let d = ((px - dx * u).powi(2) + (py - dy * u).powi(2)).sqrt(); let g = (wd / 2. + 0.5 - d).clamp(0., 1.); let o = &mut m[(y - y0) * w + x - x0]; if g > *o { *o = g; } } } }
        for y in 0..h { for x in 0..w { let g = m[y * w + x]; if g > 0. { put(im, (x + x0) as i32, (y + y0) as i32, c, g * op); } } } }
}
pub fn disc(im: &mut Img, x: f32, y: f32, r: f32, c: [u8; 3], op: f32) { for j in (y - r - 1.) as i32..=(y + r + 1.) as i32 { for i in (x - r - 1.) as i32..=(x + r + 1.) as i32 { let d = (i as f32 + 0.5 - x).hypot(j as f32 + 0.5 - y); put(im, i, j, c, (r + 0.5 - d).clamp(0., 1.) * op); } } }
/// distance to the nearest set pixel (chamfer)
pub fn dist(m: &[bool], w: usize, h: usize) -> Vec<f32> {
    let mut d: Vec<f32> = m.iter().map(|b| if *b { 0. } else { 1e6 }).collect(); let r2 = std::f32::consts::SQRT_2;
    for y in 0..h { for x in 0..w { let mut v = d[y * w + x]; if x > 0 { v = v.min(d[y * w + x - 1] + 1.); } if y > 0 { v = v.min(d[(y - 1) * w + x] + 1.); if x > 0 { v = v.min(d[(y - 1) * w + x - 1] + r2); } if x + 1 < w { v = v.min(d[(y - 1) * w + x + 1] + r2); } } d[y * w + x] = v; } }
    for y in (0..h).rev() { for x in (0..w).rev() { let mut v = d[y * w + x]; if x + 1 < w { v = v.min(d[y * w + x + 1] + 1.); } if y + 1 < h { v = v.min(d[(y + 1) * w + x] + 1.); if x > 0 { v = v.min(d[(y + 1) * w + x - 1] + r2); } if x + 1 < w { v = v.min(d[(y + 1) * w + x + 1] + r2); } } d[y * w + x] = v; } }
    d
}
