//! The project file: events, choices and texts. Everything here can be changed by hand.
use crate::{lang::{in_lang, trf}, media::*, util::*, world::World};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Event {
    pub title: String, pub small: String, pub date: String, pub line1: String, pub line2: String, pub place: String, pub lat: f64, pub lon: f64, pub has_place: bool, pub sure: bool,
    pub items: Vec<usize>, pub picks: Vec<usize>, pub clip: Option<usize>, pub clip_at: f32, pub landmark: String, pub travel: String, pub on: bool,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Area { pub kind: String, pub name: String, pub bb: [f64; 4] }
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Project {
    pub items: Vec<Item>, pub events: Vec<Event>, pub area: Area, pub vi: bool,
    pub letter: String, pub title: String, pub year: String, pub over: String, pub under: String, pub ends: Vec<String>,
    pub decor: String, pub wood: String, pub music: Option<PathBuf>, pub music_from: f32, pub pace: usize, pub clip_sound: bool, pub steady: bool, pub per_event: usize,
    pub islands: bool, pub names: bool, pub rivers: bool, pub provinces: bool, pub gap_h: f32, pub gap_km: f32, pub follow: bool, pub style: String,
}
impl PartialEq for Item { fn eq(&self, o: &Item) -> bool { self.path == o.path && self.time == o.time && self.lat == o.lat && self.lon == o.lon && self.focus == o.focus } }
impl Default for Project {
    fn default() -> Self {
        let vi = crate::lang::current() == "vi"; let l = crate::lang::current(); let t = |k: &str| in_lang(k, l);
        Project { items: vec![], events: vec![], area: Area { kind: "auto".into(), name: String::new(), bb: [100.6, 7.6, 115.3, 23.8] }, vi, letter: t(LETTER), title: t(TITLE), year: String::new(), over: String::new(), under: if vi { TITLE.into() } else { String::new() }, ends: vec![t(THANKS)],
            decor: "flowers".into(), wood: "light".into(), music: None, music_from: 0., pace: 0, clip_sound: false, steady: true, per_event: 4, islands: true, names: true, rivers: true, provinces: false, gap_h: 30., gap_km: 45., follow: true, style: "map".into() }
    }
}
const LETTER: &str = "Dear friends,\nthis is our journey."; const TITLE: &str = "Our Year Together"; const THANKS: &str = "Thank you\nfor all these days together.";
pub const MONTH: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
pub fn month_name(t: i64, vi: bool) -> String { let c = civil(t); if vi { format!("Tháng {}, {}", c.1, c.0) } else { format!("{} {}", MONTH[(c.1 - 1) as usize], c.0) } }
pub fn date_text(a: i64, b: i64, vi: bool) -> String {
    let (x, y) = (civil(a), civil(b));
    if vi { if (x.1, x.2) == (y.1, y.2) { format!("{:02}.{:02}", x.2, x.1) } else if x.1 == y.1 { format!("{:02}–{:02}.{:02}", x.2, y.2, x.1) } else { format!("{:02}.{:02}–{:02}.{:02}", x.2, x.1, y.2, y.1) } }
    else { let m = |k: i64| &MONTH[(k - 1) as usize][..3]; if (x.1, x.2) == (y.1, y.2) { format!("{} {}", x.2, m(x.1)) } else if x.1 == y.1 { format!("{}–{} {}", x.2, y.2, m(x.1)) } else { format!("{} {} – {} {}", x.2, m(x.1), y.2, m(y.1)) } }
}
pub fn landmark_for(name: &str, pop: u32) -> String {
    match fold(name).as_str() { "ha noi" => "turtle", "da nang" => "dragon", "hoi an" => "oldtown", "ninh binh" | "ha long" | "phong nha" => "peaks", "tp ho chi minh" => "market", "hue" => "pagoda", "nha trang" | "phu quoc" | "mui ne" | "vung tau" | "phan thiet" | "quy nhon" => "beach", "da lat" | "sa pa" | "ha tinh" => "hills", _ => if pop > 250_000 { "city" } else { "house" } }.into()
}
impl Project {
    pub fn span(&self, e: &Event) -> (i64, i64) { let v = e.items.iter().filter_map(|i| self.items.get(*i)).map(|i| i.time); (v.clone().min().unwrap_or(0), v.max().unwrap_or(0)) }
    /// Sorts all pictures into events: a new event starts after a long pause or a real change of place.
    pub fn group(&mut self, w: &World) {
        let mut ix: Vec<usize> = (0..self.items.len()).collect(); ix.sort_by_key(|i| self.items[*i].time);
        let folders = self.event_folders();
        let mut g: Vec<Vec<usize>> = vec![]; let mut last: Option<(f64, f64)> = None;
        for i in ix {
            let it = &self.items[i]; let mut new = true;
            if let Some(q) = g.last() {
                let p = &self.items[*q.last().unwrap()];
                let far = it.wher != Where::None && last.map_or(false, |l| km(l, (it.lat, it.lon)) > self.gap_km as f64);
                // photos in one named folder ("Đà Lạt trip") stay together over a few quiet days
                let named = it.path.parent() == p.path.parent() && it.path.parent().map_or(false, |d| folders.contains(d)) && it.time - p.time < 4 * 86400;
                let long = it.time - self.items[q[0]].time > 12 * 86400;
                new = ((it.time - p.time) as f32 > self.gap_h * 3600. && !named) || far || long || (it.when == When::FileDate) != (p.when == When::FileDate);
            }
            if new { g.push(vec![]); last = None; }
            if it.wher != Where::None { last = Some((it.lat, it.lon)); }
            g.last_mut().unwrap().push(i);
        }
        // a lone picture or two between longer stays joins its neighbour when place and day agree
        let mut o: Vec<Vec<usize>> = vec![];
        for q in g { if let Some(p) = o.last_mut() { let (a, b) = (&self.items[*p.last().unwrap()], &self.items[q[0]]); if (p.len() < 3 || q.len() < 3) && (b.time - a.time) < 86400 && (a.place == b.place || a.wher == Where::None || b.wher == Where::None) && (a.when == When::FileDate) == (b.when == When::FileDate) { p.extend(q); continue; } } o.push(q); }
        self.events = o.into_iter().map(|q| self.event(q, w)).collect();
        if self.year.is_empty() || self.year.chars().all(|c| c.is_ascii_digit() || c == '–') { if let (Some(a), Some(b)) = (self.items.iter().filter(|i| i.when != When::FileDate).map(|i| i.time).min(), self.items.iter().filter(|i| i.when != When::FileDate).map(|i| i.time).max()) { let (a, b) = (civil(a).0, civil(b).0); self.year = if a == b { a.to_string() } else { format!("{a}–{b}") }; } }
    }
    /// folders that hold one event: a real name, and pictures from no more than 12 days
    fn event_folders(&self) -> std::collections::HashSet<PathBuf> {
        let mut m: std::collections::HashMap<PathBuf, (i64, i64)> = Default::default();
        for i in self.items.iter().filter(|i| i.when != When::FileDate) { if let Some(d) = i.path.parent() { let q = m.entry(d.into()).or_insert((i.time, i.time)); q.0 = q.0.min(i.time); q.1 = q.1.max(i.time); } }
        m.into_iter().filter(|(d, q)| q.1 - q.0 < 12 * 86400 && d.file_name().map_or(false, |d| { let t = clean_title(&d.to_string_lossy()); t.chars().filter(|c| c.is_alphabetic()).count() >= 4 && !camera_folder(&t) })).map(|q| q.0).collect()
    }
    pub fn event(&self, items: Vec<usize>, w: &World) -> Event {
        let mut e = Event { title: String::new(), small: String::new(), date: String::new(), line1: String::new(), line2: String::new(), place: String::new(), lat: 0., lon: 0., has_place: false, sure: false, items, picks: vec![], clip: None, clip_at: 0., landmark: "none".into(), travel: "auto".into(), on: true };
        let mut n: std::collections::HashMap<&str, (f32, f64, f64, bool)> = Default::default();
        for i in &e.items { let i = &self.items[*i]; if i.wher != Where::None && !i.place.is_empty() { let k = match i.wher { Where::Gps | Where::Hand => 3., Where::Folder => 1.5, _ => 1. }; let q = n.entry(&i.place).or_insert((0., i.lat, i.lon, false)); q.0 += k; q.3 |= k == 3.; } }
        if let Some((p, q)) = n.iter().max_by(|a, b| a.1 .0.total_cmp(&b.1 .0)) { e.place = p.to_string(); e.lat = q.1; e.lon = q.2; e.has_place = true; e.sure = q.3; if let Some(c) = w.places.iter().filter(|c| c.name == e.place && km((e.lat, e.lon), (c.lat as f64, c.lon as f64)) < 70.).max_by_key(|c| c.pop) { e.lat = c.lat as f64; e.lon = c.lon as f64; e.landmark = landmark_for(&c.name, c.pop); } }
        let s = self.span(&e); let dated = e.items.iter().any(|i| self.items[*i].when != When::FileDate); e.date = if dated { date_text(s.0, s.1, self.vi) } else { String::new() };
        // a folder with a real name makes the best title
        let mut f: std::collections::HashMap<String, usize> = Default::default(); let folders = self.event_folders();
        for i in &e.items { if let Some(d) = self.items[*i].path.parent().filter(|p| folders.contains(*p)).and_then(|p| p.file_name()) { *f.entry(d.to_string_lossy().to_string()).or_default() += 1; } }
        let t = f.into_iter().max_by_key(|q| q.1).filter(|q| q.1 * 2 > e.items.len()).map(|q| clean_title(&q.0)).unwrap_or_default();
        e.title = if t.chars().filter(|c| c.is_alphabetic()).count() >= 4 && !camera_folder(&t) { t } else if !e.place.is_empty() { e.place.clone() } else if dated { month_name(s.0, self.vi) } else if self.vi { "Những khoảnh khắc khác".into() } else { "Other moments".into() };
        self.pick(&mut e); e
    }
    /// Chooses the photos for the video: sharp, spread over the event, no near-doubles. The user can change them.
    pub fn pick(&self, e: &mut Event) {
        let mut ph: Vec<usize> = e.items.iter().copied().filter(|i| !self.items[*i].video).collect(); ph.sort_by_key(|i| self.items[*i].time);
        let n = self.per_event.min(ph.len()); let mut o: Vec<usize> = vec![];
        if n > 0 {
            let cut = |o: &[usize], i: usize, k: u32| o.iter().all(|j| (self.items[*j].look ^ self.items[i].look).count_ones() > k);
            for s in 0..n { let (a, b) = (s * ph.len() / n, ((s + 1) * ph.len() / n).max(s * ph.len() / n + 1)); let mut c: Vec<usize> = ph[a..b.min(ph.len())].to_vec(); c.sort_by(|x, y| self.items[*y].sharp.total_cmp(&self.items[*x].sharp)); if let Some(i) = c.iter().find(|i| cut(&o, **i, 12)) { o.push(*i); } }
            if o.len() < n { let mut c: Vec<usize> = ph.iter().copied().filter(|i| !o.contains(i)).collect(); c.sort_by(|x, y| self.items[*y].sharp.total_cmp(&self.items[*x].sharp)); for i in c { if o.len() >= n { break; } if cut(&o, i, 8) { o.push(i); } } }
            o.sort_by_key(|i| self.items[*i].time);
        }
                let v = e.items.iter().copied().filter(|i| self.items[*i].video && self.items[*i].dur >= if o.is_empty() { 1.6 } else { 3. }).max_by(|a, b| { let s = |i: usize| { let q = &self.items[i]; (q.dur.min(20.) / 20.) + q.sharp / 40. + if q.w > q.h { 0.6 } else { 0. } }; s(*a).total_cmp(&s(*b)) });
        e.clip = v; e.clip_at = v.map_or(0., |i| { let d = self.items[i].dur; if d < 9. { 0. } else { (d * 0.3).min(d - 8.) } });
        e.picks = o; if e.picks.is_empty() && e.clip.is_none() { e.on = false; }
    }
    /// after the film's language was changed: standard texts follow, own texts stay
    pub fn swap_texts(&mut self) {
        let to = if self.vi { "vi" } else if crate::lang::current() == "vi" { "en" } else { crate::lang::current() };
        let f = |k: &str, s: &mut String| if crate::lang::LANGS.iter().any(|l| in_lang(k, l.0) == *s) { *s = in_lang(k, to); };
        f(LETTER, &mut self.letter); f(TITLE, &mut self.title); for e in &mut self.ends { f(THANKS, e); } if !self.vi && self.under == self.title { self.under.clear(); }
    }
    pub fn save(&self, p: &std::path::Path) -> Result<(), String> { let t = p.with_extension("tmp"); std::fs::write(&t, serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?; std::fs::rename(&t, p).map_err(|e| e.to_string()) }
    pub fn load(p: &std::path::Path) -> Result<Project, String> { let mut q: Project = serde_json::from_slice(&std::fs::read(p).map_err(|e| e.to_string())?).map_err(|e| trf("This project file can't be read: {0}", &[format!("{}", e)]))?; if let Some(m) = q.music.as_deref().and_then(crate::music::find_again) { q.music = Some(m); } let n = q.items.len(); for e in &mut q.events { e.items.retain(|i| *i < n); e.picks.retain(|i| *i < n); if e.clip.map_or(false, |i| i >= n) { e.clip = None; } } Ok(q) }
}
fn camera_folder(s: &str) -> bool { let f = fold(s); let k: String = f.chars().filter(|c| c.is_alphanumeric()).collect(); ["dcim", "camera", "photos", "photo", "pictures", "images", "image", "video", "videos", "download", "downloads", "whatsappimages", "whatsappvideo", "screenshots", "new folder", "export", "exports", "selected", "jpeg", "jpg", "raw", "edited", "zalo"].iter().any(|x| k == x.replace(' ', "")) || (k.len() == 8 && k[..3].chars().all(|c| c.is_ascii_digit())) }
fn clean_title(s: &str) -> String {
    let s = s.replace('_', " "); let mut w: Vec<&str> = s.split_whitespace().collect();
    let n = |x: &str| x.chars().all(|c| c.is_ascii_digit() || ".-–,/()".contains(c));
    while w.first().map_or(false, |x| n(x)) { w.remove(0); } while w.last().map_or(false, |x| n(x)) { w.pop(); }
    w.join(" ")
}
