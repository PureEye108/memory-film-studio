#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod draw2d; mod engine; mod export; mod lang; mod map; mod media; mod music; mod packs; mod project; mod scene; mod ui; mod util; mod world;
use std::{path::PathBuf, sync::atomic::Ordering::*, sync::Arc};

/// Command line: journey-map --auto FOLDER [FOLDER...] --out film.mp4 [--area Vietnam] [--music x.mp3] [--height 1080] [--stills 12,40] [--project p.json]
fn cli(a: &[String]) -> Result<(), String> {
    let v = |k: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).cloned(); let w = world::World::load(); let pr = Arc::new(media::Progress::new()); if a.iter().any(|x| x == "--get-provinces") { println!("{}", packs::get_provinces(&pr)?); return Ok(()); } if let Some(c) = v("--get-places") { println!("{}", packs::get_places(&c, &pr)?); return Ok(()); }
    let mut p = match v("--project") { Some(f) => project::Project::load(&PathBuf::from(f))?, None => { let i = a.iter().position(|x| x == "--auto").ok_or("Use --auto FOLDER or --project FILE")?; let f: Vec<PathBuf> = a[i + 1..].iter().take_while(|x| !x.starts_with("--")).map(PathBuf::from).collect(); let t = std::time::Instant::now(); let (items, bad) = media::scan(&f, &w, &pr); println!("read {} files in {:.1} s, {} not readable", items.len(), t.elapsed().as_secs_f32(), bad.len()); let mut p = project::Project { items, ..Default::default() }; p.group(&w); p } };
    if let Some(n) = v("--area") { p.area = if map::PRESETS.iter().any(|q| q.0 == n) { project::Area { kind: "preset".into(), name: n, bb: [0.; 4] } } else { project::Area { kind: "country".into(), name: n, bb: [0.; 4] } }; } if let Some(m) = v("--music") { p.music = Some(match m.parse::<usize>() { Ok(k) if (1..=12).contains(&k) => music::track(k - 1).ok_or("the music folder is missing")?, _ => m.into() }); } if let Some(m) = v("--style") { p.style = m; } if let Some(m) = v("--decor") { p.decor = m; } if let Some(m) = v("--pace") { p.pace = m.parse().unwrap_or(0); } if a.iter().any(|x| x == "--clip-sound") { p.clip_sound = true; } if a.iter().any(|x| x == "--provinces") { p.provinces = true; }
    for e in &p.events { let s = p.span(e); let c = util::civil(s.0); println!("{:04}-{:02}-{:02} | {} | {} | place {}{} | {} files, {} chosen, clip {}", c.0, c.1, c.2, e.title, e.date, e.place, if e.sure { "" } else { " (guess)" }, e.items.len(), e.picks.len(), e.clip.is_some()); }
    if let Some(f) = v("--save") { p.save(&PathBuf::from(f))?; } let h: usize = v("--height").and_then(|x| x.parse().ok()).unwrap_or(1080);
    if let Some(f) = v("--map") { let q = map::Proj::new(map::area_box(&p, &w)); let t = std::time::Instant::now(); let i = map::paint(&p, &w, &q, 200., true); println!("map {}x{} in {:.1} s", i.w, i.h, t.elapsed().as_secs_f32()); i.to_rgb().save(f).map_err(|e| e.to_string())?; }
    if let Some(s) = v("--stills") { let fine = a.iter().any(|x| x == "--fine"); let (b, _) = export::beats_for(&p); let t = std::time::Instant::now(); let sc = scene::build(&p, &w, &b, h as f64 / 1080., &pr, &|_, _, _| None)?; println!("scene {:.1} s long, built in {:.1} s; map {:.1} x {:.1}", sc.len, t.elapsed().as_secs_f32(), sc.proj.w, sc.proj.h); for (n, a, b) in &sc.info { println!("  {a:.1}-{b:.1} {n}"); } let d = PathBuf::from(v("--dir").unwrap_or(".".into())); let ts: Vec<f64> = if let Some(k) = s.strip_prefix("every") { let k: f64 = k.parse().unwrap_or(5.); (0..).map(|i| 1.5 + i as f64 * k).take_while(|t| *t < sc.len).collect() } else { s.split(',').filter_map(|x| x.parse().ok()).collect() }; for q in ts { let t = std::time::Instant::now(); let f = sc.shot(q, h * 16 / 9, h); let ms = t.elapsed().as_millis(); image::RgbImage::from_raw((h * 16 / 9) as u32, h as u32, f).unwrap().save(d.join(if fine { format!("s{:07.2}.jpg", q) } else { format!("s{:06.1}.jpg", q) })).map_err(|e| e.to_string())?; if !s.starts_with("every") { println!("  t={q} {ms} ms"); } } }
    if let Some(o) = v("--out") { let q = pr.clone(); let done = Arc::new(std::sync::atomic::AtomicBool::new(false)); let d = done.clone(); std::thread::spawn(move || while !d.load(Relaxed) { std::thread::sleep(std::time::Duration::from_secs(10)); eprintln!("{:.0}% {}", q.frac() * 100., q.note.lock().unwrap()); }); let r = export::make(&p, &w, &PathBuf::from(o), h, &pr)?; done.store(true, Relaxed); println!("done: {:.1} s film, {} frames in {:.0} s with {}", r.len, r.frames, r.secs, r.enc); }
    Ok(())
}
fn main() {
    std::panic::set_hook(Box::new(|i| util::log(&format!("error: {i}"))));
    let a: Vec<String> = std::env::args().skip(1).collect(); if !a.iter().any(|x| x.starts_with("--")) { lang::start(); }
    if a.iter().any(|x| x.starts_with("--")) { if let Err(e) = cli(&a) { eprintln!("{e}"); util::log(&e); std::process::exit(1); } return; }
    let r = std::panic::catch_unwind(|| ui::run(a.first().map(PathBuf::from))).unwrap_or_else(|_| Err("The window failed.".into()));
    if let Err(e) = r {
        util::log(&e);
        // some PCs have no OpenGL (virtual machines, Windows on ARM): try again with Direct3D
        #[cfg(windows)] if std::env::var_os("JOURNEY_MAP_D3D").is_none() { if let Ok(x) = std::env::current_exe() { if std::process::Command::new(x).args(&a).env("JOURNEY_MAP_D3D", "1").spawn().is_ok() { return; } } }
        rfd::MessageDialog::new().set_title("Memory Film Studio").set_description(format!("The window could not open.\n{e}")).show(); std::process::exit(1);
    }
}
