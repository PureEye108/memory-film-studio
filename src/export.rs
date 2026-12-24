//! Makes the film: steadies the clips, draws every frame, adds the sound.
use crate::{lang::{tr, trf}, media::*, music, project::*, scene::*, util::*, world::World};
use std::{io::Write, path::{Path, PathBuf}, process::Stdio, sync::atomic::Ordering::*};

/// a steadier copy of the short piece of a clip that is used
pub fn steady(src: &Path, from: f64, len: f64) -> Option<PathBuf> {
    let d = data_dir("cache"); let id = format!("st{:016x}", hash(&format!("{}{from:.2}{len:.2}", src.display()))); let out = d.join(format!("{id}.mp4")); if out.exists() { return Some(out); }
    let ok = |a: &[&str]| tool("ffmpeg").current_dir(&d).args(["-v", "error", "-y", "-ss", &format!("{from:.3}"), "-t", &format!("{len:.3}"), "-i"]).arg(src).args(a).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().map_or(false, |s| s.success());
    let r = ok(&["-an", "-vf", &format!("fps=30,vidstabdetect=shakiness=6:accuracy=12:result={id}.trf"), "-f", "null", "-"]) && ok(&["-an", "-vf", &format!("fps=30,vidstabtransform=input={id}.trf:smoothing=24:optzoom=1:interpol=bicubic"), "-c:v", "libx264", "-crf", "16", "-preset", "veryfast", "-pix_fmt", "yuv420p", &format!("{id}.tmp.mp4")]);
    let _ = std::fs::remove_file(d.join(format!("{id}.trf"))); if r && std::fs::rename(d.join(format!("{id}.tmp.mp4")), &out).is_ok() { Some(out) } else { None }
}
fn encoder() -> &'static [&'static str] {
    static E: std::sync::OnceLock<&'static [&'static str]> = std::sync::OnceLock::new();
    E.get_or_init(|| { let t: [&'static [&'static str]; 4] = [&["-c:v", "h264_videotoolbox", "-b:v", "14M", "-maxrate", "24M", "-bufsize", "28M", "-profile:v", "high"], &["-c:v", "h264_nvenc", "-preset", "p5", "-rc", "vbr", "-cq", "20", "-b:v", "0", "-maxrate", "30M", "-bufsize", "40M"], &["-c:v", "h264_qsv", "-global_quality", "20"], &["-c:v", "h264_amf", "-quality", "quality", "-rc", "cqp", "-qp_i", "19", "-qp_p", "21"]];
        for a in t { if tool("ffmpeg").args(["-v", "error", "-f", "lavfi", "-i", "color=black:s=1280x720:r=30:d=0.2", "-pix_fmt", "yuv420p"]).args(a).args(["-f", "null", "-"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().map_or(false, |s| s.success()) { return a; } }
        &["-c:v", "libx264", "-preset", "veryfast", "-crf", "19"] })
}
pub fn beats_for(p: &Project) -> (Beats, f64) { let pace = PACE[p.pace.min(2)].1; match &p.music { Some(m) if p.follow => { static C: std::sync::Mutex<Option<(String, Vec<f64>)>> = std::sync::Mutex::new(None); let k = format!("{}{}", m.display(), p.music_from); let mut c = C.lock().unwrap(); if c.as_ref().map_or(true, |q| q.0 != k) { *c = Some((k, music::beats(m, p.music_from as f64))); } let f = &c.as_ref().unwrap().1; (music::grid(f, pace), music::lead(f)) } _ => (Beats::even(pace), 0.) } }
pub struct Out { pub len: f64, pub frames: usize, pub secs: f64, pub enc: String }
pub fn make(p: &Project, w: &World, out: &Path, height: usize, pr: &Progress) -> Result<Out, String> {
    let t0 = std::time::Instant::now(); let wide = height * 16 / 9 / 2 * 2; if tool("ffmpeg").arg("-version").output().is_err() { return Err(tr("ffmpeg is missing. Keep the 'tools' folder beside the app.").into()); }
    if p.music.is_some() { pr.say(tr("Listening for the beat…")); } let (b, lead) = beats_for(p); let st = |i: usize, f: f64, l: f64| if p.steady && cfg!(not(target_os = "macos")) && height >= 720 && !pr.stop.load(Relaxed) { pr.say(tr("Steadying the clips…")); steady(&p.items[i].path, f, l) } else { None };
    let sc = build(p, w, &b, if height >= 720 { height as f64 / 1080. } else { 0.4 }, pr, &st)?; let wav = data_dir("cache").join(format!("sound-{}.wav", std::process::id()));
    if let Some(m) = &p.music { if !m.exists() { return Err(trf("The music file is not there any more: {0}", &[format!("{}", m.display())])); } }
    let snd = music::mix(p.music.as_deref().map(|m| (m, p.music_from as f64 + lead)), &sc, p.clip_sound, &wav, pr)?; let quiet = snd == 1; let snd = snd > 0; let gain = if snd && !quiet { music::loudness(&wav).filter(|l| *l > -60.).map_or(0., |l| (-16. - l).clamp(-20., 24.)) } else { 0. };
    pr.say(tr("Drawing the film…")); let n = (sc.len * 30.) as usize; pr.done.store(0, Relaxed); pr.total.store(n, Relaxed); let part = out.with_extension("part.mp4"); let e = encoder(); let sz = format!("{wide}x{height}");
    let mut c = tool("ffmpeg"); c.args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", &sz, "-r", "30", "-i", "-"]); if snd { c.arg("-i").arg(&wav); }
    c.args(["-vf", "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p"]).args(e).args(["-g", "60", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709"]); if snd { c.args(["-af", &format!("volume={gain:.2}dB,alimiter=limit=0.89:level=0"), "-c:a", "aac", "-b:a", "256k", "-ar", "48000"]); } c.args(["-movflags", "+faststart"]).arg(&part);
    let mut ch = c.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?; let mut ein = ch.stderr.take().unwrap(); let eh = std::thread::spawn(move || { let mut s = String::new(); use std::io::Read; let _ = ein.read_to_string(&mut s); s });
    let mut si = ch.stdin.take().unwrap(); let (tx, rx) = std::sync::mpsc::sync_channel::<Vec<u8>>(6); let wr = std::thread::spawn(move || { for f in rx { if si.write_all(&f).is_err() { return false; } } true }); let mut stop = false;
    for i in 0..n { if pr.stop.load(Relaxed) { stop = true; break; } if tx.send(sc.shot(i as f64 / 30., wide, height)).is_err() { break; } pr.done.store(i + 1, Relaxed); if i % 15 == 0 { let el = t0.elapsed().as_secs_f64(); let f = (i + 1) as f64 / n as f64; if i > 60 { let left = (el / f * (1. - f)) as u64; pr.say(&trf("Drawing the film… about {0} left", &[format!("{}", if left > 90 { format!("{} min", (left + 30) / 60) } else { format!("{left} s") })])); } } }
    drop(tx); if stop { let _ = ch.kill(); } let okw = wr.join().unwrap_or(false); let ok = ch.wait().map_or(false, |s| s.success()); let err = eh.join().unwrap_or_default(); let _ = std::fs::remove_file(&wav);
    if stop { let _ = std::fs::remove_file(&part); return Err("Stopped".into()); } if !ok || !okw { let _ = std::fs::remove_file(&part); log(&err); return Err(trf("The video could not be written. {0}", &[format!("{}", err.lines().last().unwrap_or(""))])); }
    std::fs::rename(&part, out).map_err(|e| trf("The video is ready but could not be renamed (is the old one open?): {0}", &[format!("{}", e)]))?; Ok(Out { len: sc.len, frames: n, secs: t0.elapsed().as_secs_f64(), enc: e[1].into() })
}
/// a small copy for Zalo or WhatsApp
pub fn small_copy(src: &Path) -> Result<PathBuf, String> { let o = src.with_file_name(format!("{} (small).mp4", src.file_stem().unwrap_or_default().to_string_lossy())); let ok = tool("ffmpeg").args(["-v", "error", "-y", "-i"]).arg(src).args(["-vf", "scale=-2:720", "-c:v", "libx264", "-crf", "26", "-preset", "medium", "-maxrate", "1800k", "-bufsize", "3600k", "-c:a", "aac", "-b:a", "128k", "-movflags", "+faststart"]).arg(&o).stdin(Stdio::null()).status().map_or(false, |s| s.success()); if ok { Ok(o) } else { Err(tr("The small copy could not be made.").into()) } }
