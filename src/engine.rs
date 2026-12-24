//! The film camera: draws prints, props and lines lying on a table, in pure software so every PC gives the same picture.
use rayon::prelude::*;
use std::sync::Arc;

#[derive(Clone)]
pub struct Img { pub w: usize, pub h: usize, pub p: Vec<[u8; 4]> }
impl Img {
    pub fn new(w: usize, h: usize, c: [u8; 4]) -> Img { Img { w, h, p: vec![c; w * h] } }
    pub fn from_rgba(i: &image::RgbaImage) -> Img { Img { w: i.width() as usize, h: i.height() as usize, p: i.pixels().map(|p| { let a = p.0[3] as u32; if a == 255 { p.0 } else { [(p.0[0] as u32 * a / 255) as u8, (p.0[1] as u32 * a / 255) as u8, (p.0[2] as u32 * a / 255) as u8, a as u8] } }).collect() } }
    pub fn half(&self) -> Img {
        let (w, h) = ((self.w / 2).max(1), (self.h / 2).max(1)); let mut p = vec![[0u8; 4]; w * h];
        p.par_chunks_mut(w * 16).enumerate().for_each(|(k, rows)| for (j, r) in rows.chunks_mut(w).enumerate() {
            let y = (k * 16 + j) * 2; let a = &self.p[y * self.w..]; let b = &self.p[(y + 1).min(self.h - 1) * self.w..];
            for (x, o) in r.iter_mut().enumerate() { let x0 = x * 2; let x1 = (x0 + 1).min(self.w - 1); for c in 0..4 { o[c] = ((a[x0][c] as u16 + a[x1][c] as u16 + b[x0][c] as u16 + b[x1][c] as u16 + 2) / 4) as u8; } }
        });
        Img { w, h, p }
    }
    pub fn to_rgb(&self) -> image::RgbImage { image::RgbImage::from_raw(self.w as u32, self.h as u32, self.p.iter().flat_map(|p| [p[0], p[1], p[2]]).collect()).unwrap() }
}
pub struct Tex { pub l: Vec<Img>, pub reflect: bool }
impl Tex {
    pub fn new(i: Img) -> Tex { Tex::down_to(i, 24) }
    pub fn down_to(i: Img, m: usize) -> Tex { let mut l = vec![i]; while l.last().unwrap().w.min(l.last().unwrap().h) > m { let n = l.last().unwrap().half(); l.push(n); } Tex { l, reflect: false } }
    pub fn w(&self) -> f64 { self.l[0].w as f64 }
    pub fn h(&self) -> f64 { self.l[0].h as f64 }
    pub fn aspect(&self) -> f64 { self.h() / self.w() }
}
pub type V3 = [f64; 3];
pub type M3 = [[f64; 3]; 3];
pub fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn mul(a: V3, k: f64) -> V3 { [a[0] * k, a[1] * k, a[2] * k] }
fn mv(m: &M3, v: V3) -> V3 { [m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2], m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2], m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2]] }
fn inv(m: &M3) -> Option<M3> {
    let c = |a: usize, b: usize, d: usize, e: usize| m[a][b] * m[d][e] - m[a][e] * m[d][b];
    let k = m[0][0] * c(1, 1, 2, 2) - m[0][1] * c(1, 0, 2, 2) + m[0][2] * c(1, 0, 2, 1);
    if k.abs() < 1e-14 { return None; } let k = 1. / k;
    Some([[c(1, 1, 2, 2) * k, -c(0, 1, 2, 2) * k, c(0, 1, 1, 2) * k], [-c(1, 0, 2, 2) * k, c(0, 0, 2, 2) * k, -c(0, 0, 1, 2) * k], [c(1, 0, 2, 1) * k, -c(0, 0, 2, 1) * k, c(0, 0, 1, 1) * k]])
}
pub fn ss(x: f64) -> f64 { let x = x.clamp(0., 1.); x * x * (3. - 2. * x) }
pub fn rot(a: f64) -> (V3, V3) { let a = a.to_radians(); ([a.cos(), a.sin(), 0.], [-a.sin(), a.cos(), 0.]) }

pub const HF: f64 = 50.;
#[derive(Clone)]
pub struct Cam { pub c: V3, pub kr: M3, pub d: f64, pub w: usize, pub h: usize, pub f: f64 }
impl Cam {
    pub fn new(x: f64, y: f64, d: f64, pitch: f64, yaw: f64, w: usize, h: usize) -> Cam {
        let (p, a) = (pitch.to_radians(), yaw.to_radians()); let f = w as f64 / 2. / (HF / 2.).to_radians().tan();
        let b = [a.sin(), a.cos(), 0.]; let c = add([x, y, 0.], mul(add(mul(b, p.sin()), [0., 0., p.cos()]), d));
        let fw = mul(sub([x, y, 0.], c), 1. / d); let r = [a.cos(), -a.sin(), 0.];
        let mut dn = [fw[1] * r[2] - fw[2] * r[1], fw[2] * r[0] - fw[0] * r[2], fw[0] * r[1] - fw[1] * r[0]];
        if dn[0] * b[0] + dn[1] * b[1] < 0. { dn = mul(dn, -1.); }
        let (cx, cy) = (w as f64 / 2., h as f64 / 2.); let k = |i: usize| [f * r[i] + cx * fw[i], f * dn[i] + cy * fw[i], fw[i]];
        let (q0, q1, q2) = (k(0), k(1), k(2));
        Cam { c, kr: [[q0[0], q1[0], q2[0]], [q0[1], q1[1], q2[1]], [q0[2], q1[2], q2[2]]], d, w, h, f }
    }
    pub fn pt(&self, p: V3) -> V3 { mv(&self.kr, sub(p, self.c)) }
    pub fn px(&self, p: V3) -> Option<(f64, f64, f64)> { let q = self.pt(p); (q[2] > 0.1).then(|| (q[0] / q[2], q[1] / q[2], q[2])) }
    /// the part of the table (at height z) that the picture shows, with a little spare
    pub fn ground(&self, z: f64) -> ([f64; 2], [f64; 2]) { let m = inv(&self.kr).unwrap(); let (mut a, mut b) = ([1e9f64; 2], [-1e9f64; 2]); for (x, y) in [(0., 0.), (self.w as f64, 0.), (0., self.h as f64), (self.w as f64, self.h as f64)] { let d = mv(&m, [x, y, 1.]); let k = (z - self.c[2]) / d[2].min(-1e-3); for i in 0..2 { let v = self.c[i] + d[i] * k; a[i] = a[i].min(v); b[i] = b[i].max(v); } } let e = self.d * 0.02 + 0.05; ([a[0] - e, a[1] - e], [b[0] + e, b[1] + e]) }
    fn hom(&self, p0: V3, u: V3, v: V3) -> M3 { let (a, b, c) = (mv(&self.kr, u), mv(&self.kr, v), mv(&self.kr, sub(p0, self.c))); [[a[0], b[0], c[0]], [a[1], b[1], c[1]], [a[2], b[2], c[2]]] }
}
/// a quad ready for drawing: inverse map and edge lines in screen space
pub struct Quad { mi: M3, e: [[f64; 3]; 4], y0: i32, y1: i32, pub px: f64 }
impl Quad {
    /// corner p0, sides u and v; texture coordinates run 0..1 on both
    pub fn new(cam: &Cam, p0: V3, u: V3, v: V3) -> Option<Quad> {
        let m = cam.hom(p0, u, v); let mi = inv(&m)?; let mut p = [[0f64; 2]; 4];
        for (i, (a, b)) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)].iter().enumerate() { let q = mv(&m, [*a, *b, 1.]); if q[2] < 0.05 { return None; } p[i] = [q[0] / q[2], q[1] / q[2]]; }
        let ar: f64 = (0..4).map(|i| { let (a, b) = (p[i], p[(i + 1) % 4]); a[0] * b[1] - a[1] * b[0] }).sum(); if ar.abs() < 0.5 { return None; } let s = ar.signum();
        let mut e = [[0.; 3]; 4];
        for i in 0..4 { let (a, b) = (p[i], p[(i + 1) % 4]); let (dx, dy) = (b[0] - a[0], b[1] - a[1]); let l = (dx * dx + dy * dy).sqrt().max(1e-9); e[i] = [-dy / l * s, dx / l * s, (dy * a[0] - dx * a[1]) / l * s]; }
        let ys = p.iter().map(|q| q[1]); let (y0, y1) = (ys.clone().fold(f64::MAX, f64::min), ys.fold(f64::MIN, f64::max)); let xs = p.iter().map(|q| q[0]);
        if y1 < 0. || y0 > cam.h as f64 || xs.clone().fold(f64::MIN, f64::max) < 0. || xs.fold(f64::MAX, f64::min) > cam.w as f64 { return None; }
        Some(Quad { mi, e, y0: (y0 - 1.).max(-1.) as i32, y1: (y1 + 2.).min(cam.h as f64) as i32, px: (ar.abs() / 2.).sqrt() })
    }
    /// show only a part of the texture (offset and size, in texture widths); used for the endless wood
    pub fn window(mut self, o: [f64; 2], k: [f64; 2]) -> Quad { for r in 0..2 { for c in 0..3 { self.mi[r][c] = self.mi[r][c] * k[r] + self.mi[2][c] * o[r]; } } self }
    fn span(&self, y: f64, w: usize) -> (usize, usize) {
        let (mut a, mut b) = (0f64, w as f64);
        for e in &self.e { let k = e[1] * y + e[2] + 0.5; if e[0].abs() < 1e-9 { if k < 0. { return (0, 0); } } else { let x = -k / e[0]; if e[0] > 0. { a = a.max(x - 0.5); } else { b = b.min(x + 0.5); } } }
        if b <= a { (0, 0) } else { (a.ceil().max(0.) as usize, (b.ceil() as usize).min(w)) }
    }
    /// texels per pixel, as a power of two, in the middle of this row
    fn lod(&self, x: f64, y: f64, w: f64, h: f64) -> f64 {
        let m = &self.mi; let q = mv(m, [x, y, 1.]); let k = 1. / (q[2] * q[2]).max(1e-18);
        let d = |r: usize, c: usize| (m[r][c] * q[2] - q[r] * m[2][c]) * k; let (a, b, c, e) = (d(0, 0) * w, d(0, 1) * w, d(1, 0) * h, d(1, 1) * h);
        0.5 * (a * e - b * c).abs().max(1e-12).log2()
    }
}
pub enum Op {
    Tex { q: Quad, t: Arc<Tex>, op: f32, shade: f32 },
    Shadow { q: Quad, w: f32, h: f32, s: f32, op: f32 },
    Line { p: Vec<[f32; 3]>, c: [f32; 3], dash: bool, op: f32 },
    /// a picture that appears bit by bit, in the order given by the mask m
    Reveal { q: Quad, t: Arc<Tex>, m: Arc<Tex>, k: f32, s: f32, op: f32 },
    /// top, middle and bottom colour of the whole picture; the middle sits at height m (0..1)
    Grad { a: [f32; 3], b: [f32; 3], b2: [f32; 3], c: [f32; 3], m: f32 },
    Tint { c: [f32; 3] },
    Disc { x: f32, y: f32, r: f32, c: [f32; 3], op: f32, soft: bool },
}
type Px = [f32; 4];
#[inline(always)] fn bil(i: &Img, u: f32, v: f32, reflect: bool) -> Px {
    let (x, y) = (u * i.w as f32 - 0.5, v * i.h as f32 - 0.5); let (ix, iy) = ((x + 65536.) as i32 - 65536, (y + 65536.) as i32 - 65536); let (a, b) = (x - ix as f32, y - iy as f32);
    let f = |k: i32, n: usize| -> usize { if reflect { let n = n as i32; let m = k.rem_euclid(2 * n); (if m >= n { 2 * n - 1 - m } else { m }) as usize } else { k.clamp(0, n as i32 - 1) as usize } };
    let (x0, x1, y0, y1) = (f(ix, i.w), f(ix + 1, i.w), f(iy, i.h), f(iy + 1, i.h));
    let (p, q, r, s) = (i.p[y0 * i.w + x0], i.p[y0 * i.w + x1], i.p[y1 * i.w + x0], i.p[y1 * i.w + x1]);
    let (k0, k1, k2, k3) = ((1. - a) * (1. - b), a * (1. - b), (1. - a) * b, a * b); let mut o = [0f32; 4];
    for c in 0..4 { o[c] = p[c] as f32 * k0 + q[c] as f32 * k1 + r[c] as f32 * k2 + s[c] as f32 * k3; } o
}
fn band(ops: &[Op], w: usize, hh_all: f32, y0: usize, buf: &mut [Px]) {
    let hh = buf.len() / w;
    for op in ops { match op {
        Op::Tex { q, t, op, shade } => for y in (y0 as i32).max(q.y0)..((y0 + hh) as i32).min(q.y1) {
            let yy = y as f64 + 0.5; let (a, b) = q.span(yy, w); if b <= a { continue; }
            let row = &mut buf[(y as usize - y0) * w..][..w]; let l = (q.lod((a + b) as f64 / 2., yy, t.w(), t.h()) - 0.12).clamp(0., (t.l.len() - 1) as f64); let (l0, lf) = (l.floor() as usize, l.fract() as f32);
            let (i0, i1) = (&t.l[l0], &t.l[(l0 + 1).min(t.l.len() - 1)]); let two = lf > 0.06 && l0 + 1 < t.l.len();
            let m = &q.mi; let mut s = mv(m, [a as f64 + 0.5, yy, 1.]); let mut e: [f64; 4] = std::array::from_fn(|i| q.e[i][0] * (a as f64 + 0.5) + q.e[i][1] * yy + q.e[i][2] + 0.5);
            for o in &mut row[a..b] {
                let k = 1. / s[2]; let (u, v) = ((s[0] * k) as f32, (s[1] * k) as f32); let cov = (e[0].min(e[1]).min(e[2]).min(e[3]) as f32).clamp(0., 1.);
                let mut c = bil(i0, u, v, t.reflect); if two { let d = bil(i1, u, v, t.reflect); for n in 0..4 { c[n] += (d[n] - c[n]) * lf; } }
                let g = cov * op; let z = 1. - c[3] * (1. / 255.) * g; let g = g * shade; for n in 0..3 { o[n] = o[n] * z + c[n] * g; }
                for n in 0..3 { s[n] += m[n][0]; } for n in 0..4 { e[n] += q.e[n][0]; }
            }
        },
        Op::Shadow { q, w: cw, h: ch, s: soft, op } => for y in (y0 as i32).max(q.y0)..((y0 + hh) as i32).min(q.y1) {
            let yy = y as f64 + 0.5; let (a, b) = q.span(yy, w); if b <= a { continue; }
            let row = &mut buf[(y as usize - y0) * w..][..w]; let m = &q.mi; let mut s = mv(m, [a as f64 + 0.5, yy, 1.]); let (fw, fh, k2) = (cw + 4. * soft, ch + 4. * soft, 0.25 / soft);
            let st = |x: f32| { let x = x.clamp(0., 1.); x * x * (3. - 2. * x) };
            for o in &mut row[a..b] {
                let k = 1. / s[2]; let (u, v) = ((s[0] * k) as f32 * fw, (s[1] * k) as f32 * fh);
                let g = 1. - op * st(u * k2) * st((fw - u) * k2) * st(v * k2) * st((fh - v) * k2); for n in 0..3 { o[n] *= g; s[n] += m[n][0]; }
            }
        },
        Op::Line { p, c, dash, op: lop } => for (i, z) in p.windows(2).enumerate() {
            if *dash && i % 2 == 1 { continue; } let (a, b) = (z[0], z[1]); let r = a[2].max(b[2]) * 0.5 + 1.; let (ya, yb) = (a[1].min(b[1]) - r, a[1].max(b[1]) + r);
            if yb < y0 as f32 || ya > (y0 + hh) as f32 { continue; } let (xa, xb) = ((a[0].min(b[0]) - r).max(0.) as usize, ((a[0].max(b[0]) + r + 1.).max(0.) as usize).min(w)); let (dx, dy) = (b[0] - a[0], b[1] - a[1]); let l2 = (dx * dx + dy * dy).max(1e-6);
            for y in (ya.max(y0 as f32) as usize)..((yb + 1.) as usize).min(y0 + hh) { for x in xa..xb.max(xa) {
                let (px, py) = (x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]); let u = ((px * dx + py * dy) / l2).clamp(0., 1.); let d = ((px - dx * u).powi(2) + (py - dy * u).powi(2)).sqrt(); let wd = a[2] + (b[2] - a[2]) * u; let g = (wd * 0.5 + 0.5 - d).clamp(0., 1.) * wd.min(1.) * lop;
                if g > 0. { let o = &mut buf[(y - y0) * w + x]; for n in 0..3 { o[n] += (c[n] - o[n]) * g; } }
            } }
        },
        Op::Reveal { q, t, m: mask, k: kk, s: soft, op } => for y in (y0 as i32).max(q.y0)..((y0 + hh) as i32).min(q.y1) {
            let yy = y as f64 + 0.5; let (a, b) = q.span(yy, w); if b <= a { continue; } let row = &mut buf[(y as usize - y0) * w..][..w]; let l = q.lod((a + b) as f64 / 2., yy, t.w(), t.h()).round().clamp(0., (t.l.len() - 1) as f64) as usize; let i0 = &t.l[l]; let mi = &mask.l[0]; let m = &q.mi; let mut s = mv(m, [a as f64 + 0.5, yy, 1.]);
            for o in &mut row[a..b] { let k = 1. / s[2]; let (u, v) = ((s[0] * k) as f32, (s[1] * k) as f32); for n in 0..3 { s[n] += m[n][0]; } let g = ((kk * (1. + soft) - bil(mi, u, v, false)[0] * (1. / 255.)) / soft).clamp(0., 1.) * op; if g <= 0. { continue; } let c = bil(i0, u, v, false); let z = 1. - c[3] * (1. / 255.) * g; for n in 0..3 { o[n] = o[n] * z + c[n] * g; } }
        },
        Op::Grad { a, b, b2, c, m } => for (j, row) in buf.chunks_mut(w).enumerate() { let y = y0 + j; let v = (y as f32 + 0.5) / hh_all; let (p, q, u) = if v < *m { (a, b, v / m.max(1e-3)) } else { (b2, c, (v - m) / (1. - m).max(1e-3)) }; for (x, o) in row.iter_mut().enumerate() { let n = (((x as u32).wrapping_mul(0x9E3779B1) ^ (y as u32).wrapping_mul(0x85EBCA77)).wrapping_mul(0xC2B2AE3D) >> 24) as f32 / 256. - 0.5; for i in 0..3 { o[i] = p[i] + (q[i] - p[i]) * u + n; } } },
        Op::Tint { c } => for o in buf.iter_mut() { for n in 0..3 { o[n] *= c[n]; } },
        Op::Disc { x, y, r, c, op, soft } => { let rr = if *soft { r * 2.4 } else { r + 1. }; if y + rr < y0 as f32 || y - rr > (y0 + hh) as f32 { continue; }
            for yy in ((y - rr).max(y0 as f32) as usize)..((y + rr + 1.).max(0.) as usize).min(y0 + hh) { for xx in ((x - rr).max(0.) as usize)..((x + rr + 1.).max(0.) as usize).min(w) {
                let d2 = (xx as f32 + 0.5 - x).powi(2) + (yy as f32 + 0.5 - y).powi(2); let o = &mut buf[(yy - y0) * w + xx];
                if *soft { let g = op * (-d2 / (r * r)).exp(); for n in 0..3 { o[n] += c[n] * g; } } else { let g = op * (r + 0.5 - d2.sqrt()).clamp(0., 1.); for n in 0..3 { o[n] += (c[n] - o[n]) * g; } }
            } } }
    } }
}
/// soft leaf shadows that wander over the table
pub struct Gobo { g: Vec<f32> }
impl Gobo {
    pub fn new(seed: u64) -> Gobo {
        const N: usize = 512; let mut r = crate::util::Rng(seed * 7919 + 11); let mut m = vec![0f32; N * N];
        for _ in 0..70 { let (x, y, a, p, q) = (r.r(0., 512.), r.r(0., 512.), r.r(0., 3.14), r.r(20., 47.), r.r(6., 13.)); let (s, c) = a.sin_cos(); for dy in -50i32..=50 { for dx in -50i32..=50 { let (u, v) = (dx as f32 * c + dy as f32 * s, dy as f32 * c - dx as f32 * s); if (u / p).powi(2) + (v / q).powi(2) < 1. { m[((y as i32 + dy).rem_euclid(512) * 512 + (x as i32 + dx).rem_euclid(512)) as usize] = 1.; } } } }
        for _ in 0..3 { for dir in [1usize, N] { let s = m.clone(); let k = 6i32; m.par_iter_mut().enumerate().for_each(|(i, o)| { let (x, y) = (i % N, i / N); let mut t = 0.; for d in -k..=k { t += if dir == 1 { s[y * N + (x as i32 + d).rem_euclid(512) as usize] } else { s[((y as i32 + d).rem_euclid(512) * 512) as usize + x] }; } *o = t / 13.; }); } }
        Gobo { g: m.into_iter().map(|v| 1.10 - 0.34 * v.min(1.)).collect() }
    }
    fn at(&self, x: f32, y: f32) -> f32 { let (fx, fy) = (x.floor(), y.floor()); let (a, b) = (x - fx, y - fy); let g = |i: i32, j: i32| self.g[(j.rem_euclid(512) * 512 + i.rem_euclid(512)) as usize]; let (i, j) = (fx as i32, fy as i32); (g(i, j) * (1. - a) + g(i + 1, j) * a) * (1. - b) + (g(i, j + 1) * (1. - a) + g(i + 1, j + 1) * a) * b }
}
pub struct Look<'a> { pub gobo: &'a Gobo, pub dive: f64, pub t: f64, pub fade: f32, pub leaf: f32, pub vig: f32, pub warm: [f32; 3], pub soft: f64 }
fn blur(b: &mut Vec<Px>, w: usize, h: usize, k: &[f32]) {
    let r = k.len() - 1; let s = b.clone();
    b.par_chunks_mut(w).enumerate().for_each(|(y, o)| for x in 0..w { let mut t = [0f32; 4]; for d in 0..=r { let (p, q) = (s[y * w + x.saturating_sub(d)], s[y * w + (x + d).min(w - 1)]); let g = if d == 0 { k[0] * 0.5 } else { k[d] }; for n in 0..3 { t[n] += (p[n] + q[n]) * g; } } o[x] = t; });
    let s = b.clone();
    b.par_chunks_mut(w).enumerate().for_each(|(y, o)| for d in 0..=r { let (p, q) = (&s[y.saturating_sub(d) * w..][..w], &s[(y + d).min(h - 1) * w..][..w]); let g = if d == 0 { k[0] * 0.5 } else { k[d] }; for x in 0..w { if d == 0 { o[x] = [0.; 4]; } for n in 0..3 { o[x][n] += (p[x][n] + q[x][n]) * g; } } });
}
fn gauss(s: f32) -> Vec<f32> { let r = (s * 2.6).ceil() as usize; let mut k: Vec<f32> = (0..=r).map(|i| (-(i as f32).powi(2) / (2. * s * s)).exp()).collect(); let t = k[0] + 2. * k[1..].iter().sum::<f32>(); k.iter_mut().for_each(|v| *v /= t); k }
fn half(b: &[Px], w: usize, h: usize) -> (Vec<Px>, usize, usize) { let (a, c) = (w / 2, h / 2); let mut o = vec![[0f32; 4]; a * c]; o.par_chunks_mut(a).enumerate().for_each(|(y, r)| for x in 0..a { for n in 0..3 { r[x][n] = 0.25 * (b[2 * y * w + 2 * x][n] + b[2 * y * w + 2 * x + 1][n] + b[(2 * y + 1) * w + 2 * x][n] + b[(2 * y + 1) * w + 2 * x + 1][n]); } }); (o, a, c) }
/// Draws one picture; returns RGB floats.
pub fn render(cam: &Cam, ops: &[Op], look: &Look) -> Vec<Px> {
    let (w, h) = (cam.w, cam.h); let mut b = vec![[0f32; 4]; w * h];
    b.par_chunks_mut(w * 20).enumerate().for_each(|(i, c)| band(ops, w, h as f32, i * 20, c));
    let k = (1. - look.dive) as f32; if k <= 0.02 && look.fade >= 1. { return b; }
    let mi = inv(&cam.kr).unwrap(); let at = |x: f64, y: f64| { let d = mv(&mi, [x, y, 1.]); let z = -cam.c[2] / d[2].min(-1e-3); (cam.c[0] + d[0] * z, cam.c[1] + d[1] * z, z) };
    let co = |y: usize| -> f32 { let z = at(w as f64 / 2., y as f64 + 0.5).2; ((((cam.d / z - 1.).abs() - 0.10) * 4.2) as f32 * k * look.soft as f32).clamp(0., 2.) };
    if k > 0.02 && co(0).max(co(h - 1)) > 0.05 {
        let sc = h as f32 / 1080.; let (mut a, aw, ah) = half(&b, w, h); let (mut c, cw, ch) = half(&a, aw, ah); blur(&mut a, aw, ah, &gauss(1.6 * sc.max(0.3))); blur(&mut c, cw, ch, &gauss(2.4 * sc.max(0.3)));
        let up = |s: &[Px], sw: usize, sh: usize, x: usize, y: usize| -> Px { let f = w as f32 / sw as f32; let (u, v) = (((x as f32 + 0.5) / f - 0.5).max(0.), ((y as f32 + 0.5) / f - 0.5).max(0.)); let (i, j) = ((u as usize).min(sw - 1), (v as usize).min(sh - 1)); let (p, q) = (u - i as f32, (v - j as f32).min(1.)); let (i1, j1) = ((i + 1).min(sw - 1), (j + 1).min(sh - 1)); let mut o = [0f32; 4]; for n in 0..3 { o[n] = (s[j * sw + i][n] * (1. - p) + s[j * sw + i1][n] * p) * (1. - q) + (s[j1 * sw + i][n] * (1. - p) + s[j1 * sw + i1][n] * p) * q; } o };
        b.par_chunks_mut(w).enumerate().for_each(|(y, r)| { let v = co(y); if v < 0.03 { return; } let (w1, w2) = (v.min(1.), (v - 1.).clamp(0., 1.)); for x in 0..w { let p = up(&a, aw, ah, x, y); for n in 0..3 { r[x][n] += (p[n] - r[x][n]) * w1; } if w2 > 0. { let p = up(&c, cw, ch, x, y); for n in 0..3 { r[x][n] += (p[n] - r[x][n]) * w2; } } } });
    }
    const S: usize = 8; let (gw, gh) = (w / S + 2, h / S + 2);
    let g: Vec<f32> = (0..gw * gh).map(|i| { let (x, y) = ((i % gw * S) as f64, (i / gw * S) as f64); let (u, v, _) = at(x, y); let gb = look.gobo.at((u * 19. + look.t * 3.5) as f32, (v * 19. + (look.t * 0.5).sin() * 4.5) as f32); let (p, q) = ((x / w as f64 - 0.5) as f32, (y / h as f64 - 0.5) as f32); let r2 = p * p * 1.5 + q * q * 1.9; if look.leaf > 0. { (1. + (gb - 1.) * look.leaf) * (1.12 - 0.62 * r2).clamp(0., 1.) } else { (1.03 - look.vig * r2).clamp(0., 1.) } }).collect();
    let warm = look.warm;
    b.par_chunks_mut(w).enumerate().for_each(|(y, r)| { let (j, q) = (y / S, (y % S) as f32 / S as f32); for x in 0..w { let (i, p) = (x / S, (x % S) as f32 / S as f32); let m = (g[j * gw + i] * (1. - p) + g[j * gw + i + 1] * p) * (1. - q) + (g[(j + 1) * gw + i] * (1. - p) + g[(j + 1) * gw + i + 1] * p) * q; for n in 0..3 { r[x][n] *= (1. - (1. - m * warm[n]) * k).clamp(0., 1.25) * look.fade; } } });
    b
}
pub fn to_rgb(b: &[Px]) -> Vec<u8> { let mut o = vec![0u8; b.len() * 3]; o.par_chunks_mut(3 * 4096).zip(b.par_chunks(4096)).for_each(|(o, p)| for (o, p) in o.chunks_exact_mut(3).zip(p) { for n in 0..3 { o[n] = (p[n] + 0.5).clamp(0., 255.) as u8; } }); o }

/// Camera move: holds joined by smooth flights (van Wijk zoom-pan), at an even felt speed, never a shake.
pub struct Glide { v: Vec<[f64; 5]>, t0: f64 }
#[derive(Clone, Copy, Debug)] pub struct Key { pub t: f64, pub x: f64, pub y: f64, pub d: f64, pub p: f64, pub a: f64 }
impl Glide {
    pub fn new(k: Vec<Key>, end: f64) -> Glide { Glide::with(k, end, false) }
    /// plain = straight moves without pulling the camera back in between
    pub fn with(mut k: Vec<Key>, end: f64, plain: bool) -> Glide {
        k.sort_by(|a, b| a.t.total_cmp(&b.t)); let mut v = vec![]; let n = ((end + 3.) * 60.) as usize; let mut j = 0; const R: f64 = 1.25 * 1.25;
        for i in 0..n { let t = i as f64 / 60. - 1.; while j + 1 < k.len() && k[j + 1].t <= t { j += 1; }
            let a = k[j]; if t <= k[0].t || j + 1 >= k.len() { let a = if t <= k[0].t { k[0] } else { a }; v.push([a.x, a.y, a.d.ln(), a.p, a.a]); continue; }
            let b = k[j + 1]; let u = (t - a.t) / (b.t - a.t).max(1e-6); let dd = (b.x - a.x).hypot(b.y - a.y); let (w0, w1) = (a.d, b.d);
            let (p, w, e) = if dd < 0.25 * w0.min(w1) && (w1 / w0).ln().abs() < 0.15 { (u, w0 * (w1 / w0).powf(u), u) } else {
                let e = u * u * u * (u * (u * 6. - 15.) + 10.); let e = 0.72 * e + 0.28 * u * u * (3. - 2. * u);
                if dd < 1e-3 || plain { (e, w0 * (w1 / w0).powf(e), e) } else {
                    let b0 = (w1 * w1 - w0 * w0 + R * R * dd * dd) / (2. * w0 * R * dd); let b1 = (w1 * w1 - w0 * w0 - R * R * dd * dd) / (2. * w1 * R * dd); let r0 = (-b0 + (b0 * b0 + 1.).sqrt()).ln(); let r1 = (-b1 + (b1 * b1 + 1.).sqrt()).ln(); let q = e * (r1 - r0) + r0;
                    ((w0 / R * (r0.cosh() * q.tanh() - r0.sinh()) / dd).clamp(0., 1.), w0 * r0.cosh() / q.cosh(), e) } };
            v.push([a.x + (b.x - a.x) * p, a.y + (b.y - a.y) * p, w.ln(), a.p + (b.p - a.p) * e, a.a + (b.a - a.a) * e]); }
        // a little rounding of the joints
        let s = v.clone(); let g: Vec<f64> = (0..=18).map(|i| (-(i as f64 / 6.).powi(2) / 2.).exp()).collect(); let z = g[0] + 2. * g[1..].iter().sum::<f64>();
        for i in 0..v.len() { for c in 0..5 { let mut q = s[i][c] * g[0]; for d in 1..19 { q += (s[i.saturating_sub(d)][c] + s[(i + d).min(s.len() - 1)][c]) * g[d]; } v[i][c] = q / z; } }
        Glide { v, t0: -1. }
    }
    pub fn at(&self, t: f64) -> [f64; 5] { let u = ((t - self.t0) * 60.).clamp(0., (self.v.len() - 1) as f64); let i = (u as usize).min(self.v.len() - 2); let f = u - i as f64; let mut o: [f64; 5] = std::array::from_fn(|c| self.v[i][c] * (1. - f) + self.v[i + 1][c] * f); o[2] = o[2].exp(); o }
}
