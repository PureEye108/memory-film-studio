//! Offline world: country outlines, lakes, rivers, 130,000 places, and extra packs the user downloads.
use crate::{lang::{tr, trf}, util::*};
use flate2::read::GzDecoder;
use std::io::Read;
use std::path::Path;

#[derive(Clone)]
pub struct Shape { pub name: String, pub id: u16, pub rings: Vec<Vec<[f32; 2]>>, pub bb: [f32; 4] }
#[derive(Clone)]
pub struct Place { pub name: String, pub alt: String, pub lat: f32, pub lon: f32, pub cc: String, pub pop: u32, pub key: String }
pub struct World { pub countries: Vec<Shape>, pub lakes: Vec<Shape>, pub rivers: Vec<Shape>, pub provinces: Vec<Shape>, pub places: Vec<Place>, grid: std::collections::HashMap<(i32, i32), Vec<u32>> }

fn gunzip(b: &[u8]) -> Vec<u8> { let mut o = vec![]; let _ = GzDecoder::new(b).read_to_end(&mut o); o }
pub fn read_shapes(b: &[u8]) -> Vec<Shape> {
    let b = gunzip(b);
    let mut p = 4;
    let u32_ = |p: &mut usize| { let v = u32::from_le_bytes(b[*p..*p + 4].try_into().unwrap()); *p += 4; v };
    if b.len() < 8 || &b[..4] != b"JMG1" { return vec![]; }
    let n = u32_(&mut p);
    (0..n).map(|_| {
        let l = b[p] as usize; let name = String::from_utf8_lossy(&b[p + 1..p + 1 + l]).to_string(); p += 1 + l;
        let id = u16::from_le_bytes([b[p], b[p + 1]]); p += 2;
        let k = u32_(&mut p);
        let rings = (0..k).map(|_| { let m = u32_(&mut p) as usize; let r = b[p..p + m * 8].chunks_exact(8).map(|c| [f32::from_le_bytes(c[..4].try_into().unwrap()), f32::from_le_bytes(c[4..].try_into().unwrap())]).collect(); p += m * 8; r }).collect();
        shape(name, id, unwrap(rings))
    }).collect()
}
/// lines that cross the date line are laid out in one piece (longitudes may pass 180)
fn unwrap(mut rings: Vec<Vec<[f32; 2]>>) -> Vec<Vec<[f32; 2]>> {
    let mut big = (0f32, 0f32);
    for r in &mut rings { let mut o = 0f32; let mut last = r.first().map_or(0., |p| p[0]); let (mut a, mut b, mut c, mut d) = (999f32, -999f32, 99f32, -99f32); for p in r.iter_mut() { let x = p[0]; if x - last > 180. { o -= 360.; } if x - last < -180. { o += 360.; } last = x; p[0] = x + o; a = a.min(p[0]); b = b.max(p[0]); c = c.min(p[1]); d = d.max(p[1]); } let ar = (b - a) * (d - c); if ar > big.0 { big = (ar, (a + b) / 2.); } }
    for r in &mut rings { let (a, b) = r.iter().fold((999f32, -999f32), |q, p| (q.0.min(p[0]), q.1.max(p[0]))); let m = (a + b) / 2. - big.1; let k = if m > 180. { -360. } else if m < -180. { 360. } else { 0. }; if k != 0. { for p in r { p[0] += k; } } }
    rings
}
pub fn shape(name: String, id: u16, rings: Vec<Vec<[f32; 2]>>) -> Shape {
    let mut bb = [999f32, 999., -999., -999.];
    for r in &rings { for p in r { bb = [bb[0].min(p[0]), bb[1].min(p[1]), bb[2].max(p[0]), bb[3].max(p[1])]; } }
    Shape { name, id, rings, bb }
}
pub fn write_shapes(path: &Path, s: &[Shape]) -> std::io::Result<()> {
    use std::io::Write;
    let mut e = flate2::write::GzEncoder::new(std::fs::File::create(path)?, flate2::Compression::fast());
    e.write_all(b"JMG1")?; e.write_all(&(s.len() as u32).to_le_bytes())?;
    for q in s {
        let mut l = q.name.len().min(250); while !q.name.is_char_boundary(l) { l -= 1; }
        e.write_all(&[l as u8])?; e.write_all(&q.name.as_bytes()[..l])?; e.write_all(&q.id.to_le_bytes())?; e.write_all(&(q.rings.len() as u32).to_le_bytes())?;
        for r in &q.rings { e.write_all(&(r.len() as u32).to_le_bytes())?; for p in r { e.write_all(&p[0].to_le_bytes())?; e.write_all(&p[1].to_le_bytes())?; } }
    }
    e.finish()?; Ok(())
}
/// Reads any GeoJSON file (lines and areas) and thins it out so it stays light.
pub fn read_geojson(path: &Path) -> Result<Vec<Shape>, String> {
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let v: serde_json::Value = serde_json::from_reader(std::io::BufReader::new(f)).map_err(|e| trf("This is not a GeoJSON file: {0}", &[format!("{}", e)]))?;
    fn ring(v: &serde_json::Value) -> Vec<[f32; 2]> {
        let mut o: Vec<[f32; 2]> = vec![];
        let a = v.as_array().map(|a| a.as_slice()).unwrap_or(&[]);
        for (i, p) in a.iter().enumerate() {
            let q = [p[0].as_f64().unwrap_or(0.) as f32, p[1].as_f64().unwrap_or(0.) as f32];
            if i > 0 && i + 1 < a.len() { let l = o[o.len() - 1]; if (l[0] - q[0]).abs().max((l[1] - q[1]).abs()) < 0.004 { continue; } }
            o.push(q);
        }
        o
    }
    let e = vec![];
    let feats = v["features"].as_array().unwrap_or(&e);
    let o: Vec<Shape> = feats.iter().filter_map(|f| {
        let g = &f["geometry"]; let c = g["coordinates"].as_array()?;
        let rings: Vec<_> = match g["type"].as_str()? { "LineString" => vec![ring(&g["coordinates"])], "MultiLineString" | "Polygon" => c.iter().map(ring).collect(), "MultiPolygon" => c.iter().flat_map(|p| p.as_array().into_iter().flatten().map(ring).collect::<Vec<_>>()).collect(), _ => return None };
        Some(shape(f["properties"]["name"].as_str().unwrap_or("").to_string(), 0, rings))
    }).collect();
    if o.is_empty() { Err(tr("No lines or areas were found in this file.").into()) } else { Ok(o) }
}
impl World {
    pub fn load() -> World {
        let (a, (b, (c, d))) = rayon::join(|| read_shapes(include_bytes!("../assets/world.bin.gz")), || rayon::join(|| read_shapes(include_bytes!("../assets/lakes.bin.gz")), || rayon::join(|| read_shapes(include_bytes!("../assets/rivers.bin.gz")), || gunzip(include_bytes!("../assets/places.tsv.gz")))));
        let places = String::from_utf8_lossy(&d).lines().filter_map(|l| { let f: Vec<_> = l.split('\t').collect(); (f.len() >= 6).then(|| Place { name: f[0].into(), alt: f[1].into(), lat: f[2].parse().unwrap_or(0.), lon: f[3].parse().unwrap_or(0.), cc: f[4].into(), pop: f[5].parse().unwrap_or(0), key: String::new() }) }).collect();
        let mut w = World { countries: a, lakes: b, rivers: c, provinces: vec![], places, grid: Default::default() };
        w.load_packs(); w
    }
    pub fn load_packs(&mut self) {
        self.places.truncate(self.places.iter().position(|p| p.cc.ends_with('+')).unwrap_or(self.places.len()));
        self.provinces.clear();
        let own = data_dir("packs").join("provinces.jmg"); let pv = if own.exists() { Some(own) } else { shipped("packs/provinces.jmg") };
        if let Some(Ok(b)) = pv.map(std::fs::read) { self.provinces = read_shapes(&b); }
        for e in std::fs::read_dir(data_dir("packs")).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("custom-") && n.ends_with(".jmg") { if let Ok(b) = std::fs::read(e.path()) { self.provinces.extend(read_shapes(&b)); } }
            // GeoNames country file: id, name, ascii, alternates, lat, lon, class, code, country ... population at 14
            if n.starts_with("places-") && n.ends_with(".txt") {
                if let Ok(t) = std::fs::read_to_string(e.path()) {
                    for l in t.lines() { let f: Vec<_> = l.split('\t').collect(); if f.len() > 14 && (f[6] == "P" || (f[6] == "S" && ["TMPL", "MUS", "CSTL", "CH", "PGDA"].contains(&f[7])) || (f[6] == "T" && ["BCH", "MT", "ISL", "PK"].contains(&f[7]))) { self.places.push(Place { name: f[1].into(), alt: if f[2] == f[1] { String::new() } else { f[2].into() }, lat: f[4].parse().unwrap_or(0.), lon: f[5].parse().unwrap_or(0.), cc: format!("{}+", f[8]), pop: f[14].parse().unwrap_or(0), key: String::new() }); } }
                }
            }
        }
        use rayon::prelude::*;
        self.places.par_iter_mut().for_each(|p| if p.key.is_empty() { p.key = if p.alt.is_empty() { fold(&p.name) } else { format!("{}|{}", fold(&p.name), fold(&p.alt)) } });
        self.grid.clear();
        for (i, p) in self.places.iter().enumerate() { self.grid.entry((p.lat.floor() as i32, p.lon.floor() as i32)).or_default().push(i as u32); }
    }
    /// The place people would name for this point: near, and well known.
    pub fn near(&self, lat: f64, lon: f64) -> Option<&Place> {
        let mut best: Option<(f64, &Place)> = None;
        for a in -1..=1 { for b in -1..=1 { for i in self.grid.get(&(lat.floor() as i32 + a, lon.floor() as i32 + b)).into_iter().flatten() {
            let p = &self.places[*i as usize]; let d = km((lat, lon), (p.lat as f64, p.lon as f64));
            if d > 60. { continue; }
            let s = (p.pop.max(300) as f64).powf(0.42) / (d + 2.5);
            if best.as_ref().map_or(true, |q| s > q.0) { best = Some((s, p)); }
        } } }
        best.map(|q| q.1)
    }
    pub fn search(&self, q: &str, near: Option<(f64, f64)>, n: usize) -> Vec<&Place> {
        let k = fold(q); if k.len() < 2 { return vec![]; }
        let mut o: Vec<(f64, &Place)> = self.places.iter().filter_map(|p| {
            let m = p.key.split('|').filter_map(|x| if x == k { Some(3.) } else if x.starts_with(&k) { Some(1.4) } else if k.len() > 2 && x.split(' ').any(|w| w.starts_with(&k)) || x.contains(&format!(" {k}")) { Some(0.7) } else { None }).fold(0f64, f64::max);
            if m == 0. { return None; }
            let d = near.map_or(1., |c| 1. / (1. + km(c, (p.lat as f64, p.lon as f64)) / 900.));
            Some((m * (p.pop.max(100) as f64).ln() * (0.35 + d), p))
        }).collect();
        o.sort_by(|a, b| b.0.total_cmp(&a.0)); o.truncate(n); o.into_iter().map(|q| q.1).collect()
    }
    /// a place name hidden in a folder name, e.g. "2026-08 Hoi An trip"
    pub fn in_text(&self, s: &str, near: Option<(f64, f64)>) -> Option<&Place> {
        let t = fold(s); let w: Vec<&str> = t.split(' ').filter(|x| !x.chars().all(|c| c.is_ascii_digit())).collect();
        let mut best: Option<(f64, &Place)> = None;
        for p in self.places.iter().filter(|p| p.pop >= 900) { for x in p.key.split('|') {
            let k = x.split(' ').count(); if k > w.len() || x.len() < 3 { continue; }
            if (0..=w.len() - k).any(|i| w[i..i + k].join(" ") == x) {
                if k == 1 && p.pop < 30000 { continue; }
                let s = k as f64 * 6. + (p.pop as f64).ln() - near.map_or(0., |c| km(c, (p.lat as f64, p.lon as f64)) / 500.);
                if best.as_ref().map_or(true, |q| s > q.0) { best = Some((s, p)); }
            }
        } }
        best.map(|q| q.1)
    }
    pub fn country_at(&self, lat: f64, lon: f64) -> Option<&Shape> {
        let (x, y) = (lon as f32, lat as f32);
        let hit = |s: &Shape, x: f32| s.rings.iter().filter(|r| { let mut c = false; let mut j = r.len() - 1; for i in 0..r.len() { let (a, b) = (r[i], r[j]); if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] { c = !c; } j = i; } c }).count() % 2 == 1;
        let hit = |s: &Shape| [x, x - 360., x + 360.].iter().any(|x| *x >= s.bb[0] && *x <= s.bb[2] && hit(s, *x));
        self.countries.iter().find(|s| y >= s.bb[1] && y <= s.bb[3] && hit(s)).or_else(|| self.near(lat, lon).and_then(|p| { let (a, b) = (p.lat, p.lon); if (a - y).abs() + (b - x).abs() < 1e-6 { return None; } self.countries.iter().find(|s| b >= s.bb[0] && b <= s.bb[2] && a >= s.bb[1] && a <= s.bb[3]) }))
    }
    /// The main part of a country, without far-away islands and territories.
    pub fn country_box(&self, name: &str) -> Option<[f64; 4]> {
        let s = self.countries.iter().find(|c| c.name == name)?;
        let bx = |r: &Vec<[f32; 2]>| shape(String::new(), 0, vec![r.clone()]).bb;
        let mut b: Vec<[f32; 4]> = s.rings.iter().map(bx).collect();
        let ar = |q: &[f32; 4]| (q[2] - q[0]) * (q[3] - q[1]);
        b.sort_by(|p, q| ar(q).total_cmp(&ar(p)));
        let mut m = *b.first()?; let big = ar(&m);
        let gap = ((m[2] - m[0]).max(m[3] - m[1]) * 0.22).clamp(1.5, 9.);
        for _ in 0..3 { for q in &b { if ar(q) > big * 0.0006 && q[0] < m[2] + gap && q[2] > m[0] - gap && q[1] < m[3] + gap && q[3] > m[1] - gap { m = [m[0].min(q[0]), m[1].min(q[1]), m[2].max(q[2]), m[3].max(q[3])]; } } }
        if name == "Vietnam" { m = [100.6, 7.6, 115.3, 23.8]; }
        Some([m[0] as f64, m[1] as f64, m[2] as f64, m[3] as f64])
    }
}
