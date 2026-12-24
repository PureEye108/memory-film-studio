//! Paints the paper map for any part of the world.
use crate::{draw2d::*, engine::Img, project::*, util::*, world::*};
use rayon::prelude::*;

#[derive(Clone)]
pub struct Proj { pub lon0: f64, k: f64, y0: f64, pub w: f64, pub h: f64, miller: bool }
fn merc(lat: f64, miller: bool) -> f64 { let a = lat.clamp(-83., 83.).to_radians(); if miller { 1.25 * (std::f64::consts::FRAC_PI_4 + 0.4 * a).tan().ln() } else { (std::f64::consts::FRAC_PI_4 + a / 2.).tan().ln() } }
fn unmerc(y: f64, miller: bool) -> f64 { (if miller { 2.5 * ((0.8 * y).exp().atan() - std::f64::consts::FRAC_PI_4) } else { 2. * (y.exp().atan() - std::f64::consts::FRAC_PI_4) }).to_degrees() }
pub const MIN_W: f64 = 14.4; pub const MAX_W: f64 = 26.; pub const MAX_H: f64 = 17.;
impl Proj {
    /// the box is widened where needed so that the sheet keeps a pleasant shape
    pub fn new(bb: [f64; 4]) -> Proj {
        let miller = bb[2] - bb[0] > 150.; let lon0 = (bb[0] + bb[2]) / 2.; let (a, b) = (merc(bb[1], miller), merc(bb[3], miller)); let (mut sx, mut sy) = ((bb[2] - bb[0]).to_radians().max(0.004), (b - a).max(0.004)); let ym = (a + b) / 2.;
        let (lo, hi) = (MIN_W / MAX_H, MAX_W / 13.); if sx / sy < lo { sx = sy * lo; } if sx / sy > hi { sy = sx / hi; } let r = sx / sy;
        let h = (MAX_W / r).min(MAX_H); let w = h * r; Proj { lon0, k: w / sx, y0: ym, w, h, miller }
    }
    pub fn geo(&self, lon: f64, lat: f64) -> [f64; 2] { let mut l = lon - self.lon0; if l > 180. { l -= 360.; } if l < -180. { l += 360.; } [l.to_radians() * self.k, -(merc(lat, self.miller) - self.y0) * self.k] }
    fn raw(&self, lon: f64, lat: f64) -> [f64; 2] { [(lon - self.lon0).to_radians() * self.k, -(merc(lat, self.miller) - self.y0) * self.k] }
    pub fn inv(&self, x: f64, y: f64) -> (f64, f64) { (self.lon0 + (x / self.k).to_degrees(), unmerc(self.y0 - y / self.k, self.miller)) }
    pub fn bb(&self) -> [f64; 4] { let (a, b) = (self.inv(-self.w / 2., self.h / 2.), self.inv(self.w / 2., -self.h / 2.)); [a.0, a.1, b.0, b.1] }
    pub fn inside(&self, p: [f64; 2], m: f64) -> bool { p[0].abs() < self.w / 2. - m && p[1].abs() < self.h / 2. - m }
}
pub const PRESETS: &[(&str, [f64; 4])] = &[("Vietnam", [100.6, 7.6, 115.3, 23.8]), ("South-East Asia", [91., -11., 131., 26.]), ("East Asia", [97., 17., 147., 47.]), ("India", [66., 5.5, 98., 36.5]), ("Asia", [55., -12., 150., 55.]), ("Europe", [-12., 35., 34., 62.]), ("Western Europe", [-10.5, 40., 17., 56.]), ("Mediterranean", [-9., 29., 38., 47.5]), ("Africa", [-20., -36., 54., 38.]), ("North America", [-130., 13., -62., 58.]), ("South America", [-84., -56., -33., 13.]), ("Australia & New Zealand", [111., -48., 180., -8.]), ("Vietnam – Europe", [-12., 0., 125., 60.]), ("Whole world", [-170., -56., 190., 76.])];
/// chooses an area that holds all events
pub fn auto_area(p: &Project, w: &World) -> [f64; 4] {
    let e: Vec<&Event> = p.events.iter().filter(|e| e.on && e.has_place).collect(); if e.is_empty() { return PRESETS[0].1; }
    let mut lons: Vec<f64> = e.iter().map(|q| q.lon).collect(); lons.sort_by(f64::total_cmp);
    // if the places sit on both sides of the date line, shift the west ones round
    let gap = (1..lons.len()).map(|i| (lons[i] - lons[i - 1], i)).max_by(|a, b| a.0.total_cmp(&b.0)); let cut = gap.filter(|g| g.0 > 180.).map(|g| lons[g.1]);
    let fl = |l: f64| if cut.map_or(false, |c| l < c) { l + 360. } else { l };
    let mut b = [999f64, 99., -999., -99.]; for q in &e { let l = fl(q.lon); b = [b[0].min(l), b[1].min(q.lat), b[2].max(l), b[3].max(q.lat)]; }
    let first = w.country_at(e[0].lat, e[0].lon).map(|c| c.name.clone());
    if let Some(c) = first { if e.iter().all(|q| w.country_at(q.lat, q.lon).map_or(false, |x| x.name == c)) { if let Some(k) = w.country_box(&c) { if (k[2] - k[0]).max(k[3] - k[1]) < 22. { let q = 0.05 * (k[2] - k[0]).max(k[3] - k[1]); return if c == "Vietnam" { k } else { [k[0] - q, k[1] - q, k[2] + q, k[3] + q] }; } } } }
    let s = ((b[2] - b[0]).max((b[3] - b[1]) * 1.3) * 0.17).max(1.2); [b[0] - s, (b[1] - s * 0.9).max(-60.), b[2] + s, (b[3] + s * 0.9).min(80.)]
}
pub fn area_box(p: &Project, w: &World) -> [f64; 4] { match p.area.kind.as_str() { "preset" => PRESETS.iter().find(|q| q.0 == p.area.name).map_or(PRESETS[0].1, |q| q.1), "country" => w.country_box(&p.area.name).map_or(PRESETS[0].1, |k| { if p.area.name == "Vietnam" { return k; } let q = 0.06 * (k[2] - k[0]).max(k[3] - k[1]).max(0.3); [k[0] - q, k[1] - q, k[2] + q, k[3] + q] }), "box" => p.area.bb, _ => auto_area(p, w) } }

const HS: [(f64, f64, f32); 7] = [(112.34, 16.83, 15.), (112.73, 16.67, 11.), (112.28, 17.0, 8.), (111.60, 16.56, 11.), (111.76, 16.42, 10.), (111.2, 15.80, 10.), (111.5, 16.12, 8.)];
const TS: [(f64, f64, f32); 12] = [(111.92, 8.64, 13.), (114.33, 11.45, 11.), (114.28, 11.08, 11.), (114.42, 10.72, 9.), (114.42, 10.36, 13.), (114.34, 9.92, 11.), (113.69, 8.97, 9.), (112.91, 7.95, 10.), (112.22, 8.90, 8.), (112.62, 8.84, 8.), (112.95, 9.42, 9.), (114.65, 8.88, 8.)];
const NAVY: [u8; 3] = [30, 38, 92];
/// ppu = pixels per table unit
pub fn paint(p: &Project, w: &World, pr: &Proj, ppu: f64, labels: bool) -> Img {
    let (iw, ih) = ((pr.w * ppu) as usize, (pr.h * ppu) as usize); let s = (ppu / 380.) as f32; let bb = pr.bb();
    let big = (pr.w * pr.h / ((bb[2] - bb[0]) * (bb[3] - bb[1]))).sqrt() as f32; // table units per degree
    let to = |r: &[[f32; 2]]| -> Vec<Vec<[f32; 2]>> {
        let mut o = vec![]; let (mut a, mut b) = (999f32, -999f32); for q in r { a = a.min(q[0]); b = b.max(q[0]); }
        for sh in [-360f32, 0., 360.] { if b + sh < bb[0] as f32 - 1. || a + sh > bb[2] as f32 + 1. { continue; }
            let mut l: Vec<[f32; 2]> = Vec::with_capacity(r.len()); let mut last = [1e9f32; 2];
            for q in r { let g = pr.raw((q[0] + sh) as f64, q[1] as f64); let v = [((g[0] + pr.w / 2.) * ppu) as f32, ((g[1] + pr.h / 2.) * ppu) as f32]; if (v[0] - last[0]).abs() + (v[1] - last[1]).abs() > 0.7 { l.push(v); last = v; } }
            let (mut x0, mut x1, mut y0, mut y1) = (1e9f32, -1e9f32, 1e9f32, -1e9f32); for q in &l { x0 = x0.min(q[0]); x1 = x1.max(q[0]); y0 = y0.min(q[1]); y1 = y1.max(q[1]); } if x1 > 0. && x0 < iw as f32 && y1 > 0. && y0 < ih as f32 { o.push(l); } }
        o };
    let vis = |c: &&Shape| [-360f32, 0., 360.].iter().any(|h| c.bb[0] + h < bb[2] as f32 && c.bb[2] + h > bb[0] as f32) && c.bb[1] < bb[3] as f32 && c.bb[3] > bb[1] as f32;
    let mut hot: std::collections::HashSet<String> = p.events.iter().filter(|e| e.on && e.has_place).filter_map(|e| w.country_at(e.lat, e.lon)).map(|c| c.name.clone()).collect(); if p.area.kind == "country" { hot.insert(p.area.name.clone()); } if p.area.kind == "preset" && w.countries.iter().any(|c| c.name == p.area.name) { hot.insert(p.area.name.clone()); } if hot.is_empty() { hot.insert("Vietnam".into()); }
    let cs: Vec<(&Shape, Vec<Vec<[f32; 2]>>)> = w.countries.iter().filter(vis).map(|c| (c, c.rings.par_iter().flat_map(|r| to(r)).collect())).collect();
    let merge = |v: bool| -> Vec<u8> { let mut m = vec![0u8; iw * ih]; for (c, r) in &cs { if hot.contains(&c.name) == v && !r.is_empty() { let q = fill(r, iw, ih); m.par_iter_mut().zip(q).for_each(|(a, b)| *a = a.saturating_add(b)); } } m };
    let (nb, vn) = (merge(false), merge(true));
    // distance fields at a quarter size
    const Q: usize = 4; let (qw, qh) = (iw / Q, ih / Q); let small = |m: &dyn Fn(usize) -> bool| -> Vec<bool> { (0..qw * qh).map(|i| m((i / qw * Q + 2) * iw + i % qw * Q + 2)).collect() };
    let sea = dist(&small(&|i| nb[i] as u32 + vn[i] as u32 > 127), qw, qh); let ins = dist(&small(&|i| vn[i] < 128), qw, qh);
    let bl = |d: &[f32], x: usize, y: usize| -> f32 { let (u, v) = (((x as f32 - 1.5) / Q as f32).max(0.), ((y as f32 - 1.5) / Q as f32).max(0.)); let (i, j) = ((u as usize).min(qw - 2), (v as usize).min(qh - 2)); let (a, b) = ((u - i as f32).min(1.), (v - j as f32).min(1.)); let g = |i: usize, j: usize| d[j * qw + i].min(1e4); ((g(i, j) * (1. - a) + g(i + 1, j) * a) * (1. - b) + (g(i, j + 1) * (1. - a) + g(i + 1, j + 1) * a) * b) * Q as f32 / s };
    let (n1, n2, n3, n4) = (Noise::new(ih, iw, 230. * s, 230. * s, 1), Noise::new(ih, iw, 55. * s, 55. * s, 2), Noise::new(ih, iw, 2.4 * s.max(0.5), 2.4 * s.max(0.5), 3), Noise::new(ih, iw, 12. * s, 12. * s, 4));
    let mut im = Img::new(iw, ih, [0, 0, 0, 255]);
    im.p.par_chunks_mut(iw).enumerate().for_each(|(y, r)| for (x, o) in r.iter_mut().enumerate() {
        let i = y * iw + x; let (fx, fy) = (x as f32, y as f32); let (a, b, c, d) = (n1.at(fx, fy), n2.at(fx, fy), n3.at(fx, fy), n4.at(fx, fy)); let wash = |k: f32| 1. + a * k * 0.028 + b * k * 0.016 + c * 0.016 + d * 0.012;
        let (av, an) = (vn[i] as f32 / 255., nb[i] as f32 / 255.); let mut q = [0f32; 3];
        if av + an < 1. { let e = bl(&sea, x, y); let mut l = wash(1.25) * (1. + 0.10 * (-e / 70.).exp() - 0.05 * (e / 900.).min(1.)); for (k, d0) in [34f32, 72., 118., 172.].iter().enumerate() { l *= 1. - (0.10 - 0.018 * k as f32) * (-((e - d0 - b * 5.) / 3.6).powi(2)).exp(); } for (n, v) in [158f32, 199., 206.].iter().enumerate() { q[n] = v * l; } }
        if an > 0. { let l = wash(1.1); for (n, v) in [232f32, 216., 186.].iter().enumerate() { q[n] += (v * l - q[n]) * an; } }
        if av > 0. { let e = bl(&ins, x, y); let t = (y as f32 / ih as f32 * 1.2 - 0.2 + a * 0.10).clamp(0., 1.); let l = wash(1.45) * (1. - 0.20 * (-e / 26.).exp()); for (n, (u, v)) in [(168f32, 214f32), (190., 200.), (128., 120.)].iter().enumerate() { q[n] += ((u * (1. - t) + v * t) * l - q[n]) * av; } }
        *o = [q[0].clamp(0., 255.) as u8, q[1].clamp(0., 255.) as u8, q[2].clamp(0., 255.) as u8, 255];
    });
    let sm = big / 1.05; // 1 for the Vietnam sheet
    // water
    let lk: Vec<_> = w.lakes.iter().filter(vis).filter(|l| ((l.bb[2] - l.bb[0]) * big * 380. * s) > 26. * s).flat_map(|l| l.rings.iter().flat_map(|r| to(r)).collect::<Vec<_>>()).collect();
    if !lk.is_empty() { let m = fill(&lk, iw, ih); im.p.par_iter_mut().zip(m).for_each(|(o, m)| if m > 0 { let a = m as f32 / 255.; for (n, v) in [162f32, 202., 208.].iter().enumerate() { o[n] = (o[n] as f32 * (1. - a) + v * a) as u8; } }); for l in &lk { stroke(&mut im, l, 2.4 * s, [90, 130, 140], 0.6); } }
    if p.rivers { let mx = if sm > 2.2 { 12 } else if sm > 0.8 { 8 } else if sm > 0.4 { 6 } else if sm > 0.2 { 4 } else { 2 }; for l in w.rivers.iter().filter(|r| r.id <= mx).filter(vis) { for r in &l.rings { for q in to(r) { stroke(&mut im, &q, (5.2 - 0.34 * l.id as f32).max(1.8) * s, [118, 164, 176], 0.72); } } } }
    if p.provinces { for l in w.provinces.iter().filter(vis) { for r in &l.rings { for q in to(r) { stroke(&mut im, &q, 1.7 * s, [110, 100, 74], 0.42); } } } }
    for (c, r) in &cs { let h = hot.contains(&c.name); for q in r { let mut z = q.clone(); z.push(q[0]); stroke(&mut im, &z, if h { 4.4 } else { 2.8 } * s, [60, 92, 70], if h { 0.66 } else { 0.34 }); } }
    // small ink hills and trees
    let cit: Vec<[f64; 2]> = p.events.iter().filter(|e| e.on && e.has_place).map(|e| pr.geo(e.lon, e.lat)).collect(); let mut r = Rng(1234577); for _ in 0..9 { r.f(); } let mut pl: Vec<[f32; 2]> = vec![];
    if sm > 0.12 { let want = (520. * pr.w * pr.h / 245.) as usize; let gap = 115. * s;
        for _ in 0..14000 { if pl.len() > want { break; } let (x, y) = (r.r(60. * s, iw as f32 - 60. * s), r.r(60. * s, ih as f32 - 60. * s)); let i = y as usize * iw + x as usize; if nb[i] as u32 + vn[i] as u32 <= 200 || pl.iter().any(|q| (q[0] - x).powi(2) + (q[1] - y).powi(2) < gap * gap) { continue; }
            let (u, v) = (x as f64 / ppu - pr.w / 2., y as f64 / ppu - pr.h / 2.); if cit.iter().any(|q| (q[0] - u).powi(2) + (q[1] - v).powi(2) < 0.34 * 0.34) { continue; }
            pl.push([x, y]); let k = r.r(0.7, 1.1) * s; let al = if vn[i] > 200 { 0.5 } else { 0.24 }; let c = [70, 92, 62]; let lw = 3.2 * s;
            if r.f() < 0.62 { let mut h = vec![]; for j in 0..=12 { let t = j as f32 / 12. * 2. - 1.; h.push([x + t * 35. * k, y + 18. * k - 52. * k * (-(t * 1.7).powi(2)).exp() * (1. + 0.12 * (t * 5.).sin())]); } stroke(&mut im, &h, lw, c, al); for q in [6f32, 14., 22.] { stroke(&mut im, &[[x + q * k * 0.6, y - 26. * k + q * s], [x + q * k * 1.1 + 3. * s, y + (q * 0.7 - 4.) * s]], lw * 0.8, c, al); } }
            else { for q in [-14f32, 0., 14.] { stroke(&mut im, &[[x + q * s, y + 12. * s], [x + q * 1.2 * s, y - 10. * s]], lw, c, al); } } } }
    let px = |g: [f64; 2]| [((g[0] + pr.w / 2.) * ppu) as f32, ((g[1] + pr.h / 2.) * ppu) as f32];
    // names must not cover each other
    let mut used: Vec<[f32; 4]> = vec![]; let free = |u: &Vec<[f32; 4]>, b: [f32; 4]| b[0] > 70. * s && b[1] > 70. * s && b[2] < iw as f32 - 70. * s && b[3] < ih as f32 - 70. * s && u.iter().all(|q| b[0] >= q[2] || b[2] <= q[0] || b[1] >= q[3] || b[3] <= q[1]);
    let mut dots: Vec<([f32; 2], String)> = vec![]; for e in p.events.iter().filter(|e| e.on && e.has_place) { let g = pr.geo(e.lon, e.lat); if pr.inside(g, 0.) { let q = px(g); if !dots.iter().any(|d| d.1 == e.place && (d.0[0] - q[0]).hypot(d.0[1] - q[1]) < 60. * s) { dots.push((q, e.place.clone())); } } }
    for d in &dots { used.push([d.0[0] - 22. * s, d.0[1] - 22. * s, d.0[0] + 22. * s, d.0[1] + 22. * s]); }
    if p.islands && [HS[0], TS[4]].iter().any(|q| pr.inside(pr.geo(q.0, q.1), 0.2)) { let f = (sm.min(1.2)).max(0.16);
        for (lo, la, k) in HS.iter().chain(TS.iter()) { let g = pr.geo(*lo, *la); if !pr.inside(g, 0.1) { continue; } let q = px(g); let k = (k * f * s).max(1.6 * s);
            let sh = |m: f32| -> Vec<[f32; 2]> { (0..24).map(|i| { let a = i as f32 * 0.2618; [q[0] + m * k * (1. + 0.22 * (3. * a + *lo as f32 * 9.).sin()) * a.cos() * 1.25, q[1] + m * k * (1. + 0.22 * (2. * a + *la as f32 * 7.).sin()) * a.sin() * 0.85] }).collect() };
            for (m, c) in [(2.3, [176u8, 214, 196]), (1., [160, 190, 112])] { let z = sh(m); let (x0, y0) = ((q[0] - 60. * s).max(0.) as usize, (q[1] - 60. * s).max(0.) as usize); let n = (120. * s) as usize + 2; let l: Vec<[f32; 2]> = z.iter().map(|p| [p[0] - x0 as f32, p[1] - y0 as f32]).collect(); let ms = fill(&[l], n, n); for (i, v) in ms.iter().enumerate() { if *v > 0 { put(&mut im, (x0 + i % n) as i32, (y0 + i / n) as i32, c, *v as f32 / 255.); } } }
            let mut z = sh(1.); z.push(z[0]); stroke(&mut im, &z, (4. * f).max(1.4) * s, [58, 88, 62], 1.); }
        let fs = (f as f32).max(0.36); for (lo, la, ls) in [(111.9, 15.2, &["Quần đảo Hoàng Sa", "(Đà Nẵng)"][..]), (112.6, 10.45, &["Quần đảo", "Trường Sa", "(Khánh Hòa)"][..])] { let g = pr.geo(lo, la); if !pr.inside(g, 1.3 * fs as f64) { continue; } let q = px(g); let mut bw = 0f32; for (i, l) in ls.iter().enumerate() { let z = if l.starts_with('(') { 76. } else { 104. } * fs * s; bw = bw.max(width(F::Dance, z, l)); text(&mut im, F::Dance, z, q[0], q[1] + i as f32 * 96. * fs * s, 0.5, NAVY, 1., l); } used.push([q[0] - bw / 2., q[1] - 60. * fs * s, q[0] + bw / 2., q[1] + (ls.len() as f32 * 96. - 30.) * fs * s]); }
        let g = pr.geo(111.3, 13.1); if pr.inside(g, 1.0) { let q = px(g); let z = 120. * fs * s; text(&mut im, F::PlayI, z, q[0], q[1], 0.5, [82, 120, 128], 1., "Biển Đông"); let b = width(F::PlayI, z, "Biển Đông"); used.push([q[0] - b / 2., q[1] - z / 2., q[0] + b / 2., q[1] + z / 2.]); } }
    if labels { for (d, n) in &dots { let z = 74. * s; let wd = width(F::Dance, z, n); let g = 34. * s; let hh = z * 0.5;
        let opts = [(g, -12. * s, 0.), (-g, -12. * s, 1.), (g, 34. * s, 0.), (-g, 34. * s, 1.), (0., 66. * s, 0.5), (g, -52. * s, 0.), (-g, -52. * s, 1.), (g, 86. * s, 0.), (-g, 86. * s, 1.)];
        for (dx, dy, an) in opts { let x0 = d[0] + dx - wd * an; let b = [x0, d[1] + dy - hh, x0 + wd, d[1] + dy + hh]; if free(&used, b) { text(&mut im, F::Dance, z, x0 + 2. * s, d[1] + dy + 2. * s, 0., [250, 246, 230], 0.55, n); text(&mut im, F::Dance, z, x0, d[1] + dy, 0., NAVY, 1., n); used.push(b); break; } } } }
    if p.names { let vnm = p.vi; let mut l: Vec<(usize, f32, [f32; 2])> = vec![];
        for (ci, (_, r)) in cs.iter().enumerate() { const G: usize = 16; let (gw, gh) = (iw / G + 1, ih / G + 1); if r.is_empty() { continue; } let q: Vec<Vec<[f32; 2]>> = r.iter().map(|r| r.iter().map(|p| [p[0] / G as f32, p[1] / G as f32]).collect()).collect(); let m = fill(&q, gw, gh); let d = dist(&m.iter().enumerate().map(|(i, v)| *v < 128 || i % gw == 0 || i / gw == 0 || i % gw == gw - 1 || i / gw == gh - 1).collect::<Vec<_>>(), gw, gh); let mut t: Vec<usize> = (0..d.len()).filter(|i| d[*i] > 1.2).collect(); t.sort_by(|a, b| d[*b].total_cmp(&d[*a])); for i in t.into_iter().step_by(3).take(24) { l.push((ci, d[i] * G as f32, [((i % gw) * G) as f32, ((i / gw) * G) as f32])); } }
        let mut done = std::collections::HashSet::new(); l.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (ci, rad, q) in l { if done.contains(&ci) { continue; } let n = cname(&cs[ci].0.name, vnm); let z = (rad * 0.62).min(112. * s); let z = fit(F::PlayI, z, &n, rad * 3.0); if z < 32. * s { continue; } let wd = width(F::PlayI, z, &n); let b = [q[0] - wd / 2., q[1] - z * 0.5, q[0] + wd / 2., q[1] + z * 0.5]; if free(&used, b) { text(&mut im, F::PlayI, z, q[0], q[1], 0.5, [96, 88, 64], 0.62, &n); used.push(b); done.insert(ci); } } }
    // compass in the emptiest corner over water
    { let rr = 290. * s * (pr.w.min(pr.h) / 14.4).min(1.) as f32; let m = 0.135 * iw.min(ih) as f32 + 40. * s; let c = [[m, ih as f32 - m], [iw as f32 - m, ih as f32 - m], [iw as f32 - m, m], [m, m]];
      let sc = |q: &[f32; 2]| { let mut t = 0f32; for j in -4..=4 { for i in -4..=4 { let (x, y) = ((q[0] + i as f32 * rr / 4.) as usize, (q[1] + j as f32 * rr / 4.) as usize); if x < iw && y < ih && nb[y * iw + x] as u32 + vn[y * iw + x] as u32 > 100 { t += 1.; } } } if used.iter().any(|b| b[0] < q[0] + rr && b[2] > q[0] - rr && b[1] < q[1] + rr && b[3] > q[1] - rr) { t += 90.; } t };
      let best = c.iter().min_by(|a, b| sc(a).total_cmp(&sc(b))).unwrap(); if sc(best) < 60. { for i in 0..16 { let l = if i % 4 == 0 { 1. } else if i % 2 == 0 { 0.68 } else { 0.4 } * rr; let a = i as f32 * 0.3927; let wd = if i % 2 == 0 { 0.107 } else { 0.05 } * rr; for (q, c) in [(1f32, [140u8, 61, 41]), (-1., [245, 230, 194])] { let t = [[best[0], best[1]], [best[0] + wd * (a + q * 0.8).cos(), best[1] + wd * (a + q * 0.8).sin()], [best[0] + l * a.cos(), best[1] + l * a.sin()]]; let (x0, y0) = ((best[0] - rr - 4.).max(0.) as usize, (best[1] - rr - 4.).max(0.) as usize); let n = (rr * 2. + 8.) as usize; let loc: Vec<[f32; 2]> = t.iter().map(|p| [p[0] - x0 as f32, p[1] - y0 as f32]).collect(); let ms = fill(&[loc], n, n); for (i, v) in ms.iter().enumerate() { if *v > 0 { put(&mut im, (x0 + i % n) as i32, (y0 + i / n) as i32, c, *v as f32 / 255. * 0.88); } } stroke(&mut im, &[t[0], t[1], t[2], t[0]], 2.2 * s, [102, 51, 36], 0.7); } } } }
    for (d, _) in &dots { disc(&mut im, d[0], d[1], 20. * s, [150, 50, 40], 1.); disc(&mut im, d[0], d[1], 14. * s, [252, 248, 240], 1.); }
    for (m, t) in [(46., 5.), (66., 2.)] { frame(&mut im, (m * s) as i32, ((t * s) as i32).max(1), [150, 110, 78]); }
    // folds and a pale paper edge
    let b = (26. * s) as usize; let ed = |d: f32, a: f32, c: f32| 1. - a * (-(d / (9. * s)).powi(2)).exp() + c * (-((d - 16. * s) / (12. * s)).powi(2)).exp();
    im.p.par_chunks_mut(iw).enumerate().for_each(|(y, r)| for (x, o) in r.iter_mut().enumerate() { let mut k = ed(x as f32 - iw as f32 / 2., 0.05, 0.035); if pr.w > 18. { k *= ed(x as f32 - iw as f32 / 4., 0.045, 0.03) * ed(x as f32 - iw as f32 * 0.75, 0.045, 0.03); } k *= ed(y as f32 - ih as f32 / 3., 0.045, 0.03) * ed(y as f32 - ih as f32 * 2. / 3., 0.045, 0.03); let e = x < b || y < b || x >= iw - b || y >= ih - b; for c in 0..3 { let v = if e { o[c] as f32 / 2. + 112. } else { o[c] as f32 }; o[c] = (v * k).clamp(0., 255.) as u8; } });
    im
}
/// country names in Vietnamese for the most common ones
pub fn cname(n: &str, vi: bool) -> String {
    let short = match n { "United States of America" => "United States", "Dem. Rep. Congo" => "DR Congo", "Czechia" => "Czechia", x => x }; if !vi { return short.into(); }
    match n { "Vietnam" => "Việt Nam", "Laos" => "Lào", "Cambodia" => "Campuchia", "China" => "Trung Quốc", "Thailand" => "Thái Lan", "India" => "Ấn Độ", "Japan" => "Nhật Bản", "South Korea" => "Hàn Quốc", "North Korea" => "Triều Tiên", "Taiwan" => "Đài Loan", "Philippines" => "Philippines", "France" => "Pháp", "Germany" => "Đức", "Italy" => "Ý", "Spain" => "Tây Ban Nha", "Portugal" => "Bồ Đào Nha", "Belgium" => "Bỉ", "Netherlands" => "Hà Lan", "United Kingdom" => "Anh", "Switzerland" => "Thụy Sĩ", "Austria" => "Áo", "Poland" => "Ba Lan", "Russia" => "Nga", "Greece" => "Hy Lạp", "Turkey" => "Thổ Nhĩ Kỳ", "Sweden" => "Thụy Điển", "Norway" => "Na Uy", "Finland" => "Phần Lan", "Denmark" => "Đan Mạch", "Czechia" => "Séc", "Australia" => "Úc", "United States of America" => "Hoa Kỳ", "Egypt" => "Ai Cập", "Mongolia" => "Mông Cổ", _ => short }.into()
}
