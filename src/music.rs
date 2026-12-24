//! Music: finds the beat, lays the track under the film, lowers it under spoken clips.
use crate::{lang::tr, media::Progress, scene::*, util::*};
use rustfft::num_complex::Complex;
use std::path::Path;

/// the music that comes with the app: file, mood, beats a minute, film styles it suits
pub const TRACKS: [(&str, &str, u32, &str); 12] = [
    ("01 Morning Light", "calm piano, gentle strings", 66, "map tree gallery"), ("02 River Lanterns", "quiet Asian zither and flute", 60, "lanterns map"), ("03 Quiet Stars", "floating, dreamy, very slow", 56, "stars lanterns"), ("04 Paper Boat", "music box waltz, childhood", 92, "book tree"),
    ("05 On the Road", "guitar and light rhythm, travel", 100, "map sketch train"), ("06 Little Lights", "bells and sleigh bells, Christmas", 112, "garland"), ("07 Window Seat", "marimba and soft train rhythm", 108, "train sketch"), ("08 Happy Days", "ukulele and claps, cheerful", 120, "garland book"),
    ("09 Golden Hour", "warm piano and strings, touching", 72, "tree slides stars"), ("10 Dance Together", "strong steady beat, party", 120, "garland map"), ("11 Old Cafe", "accordion waltz, old times", 138, "slides gallery"), ("12 Big Sky", "drums and strings, big and proud", 90, "map gallery"),
];
pub fn track(i: usize) -> Option<std::path::PathBuf> { shipped(&format!("music/{}.m4a", TRACKS[i].0)) }
/// a track of the app keeps working when the app or the project moved to another place
pub fn find_again(p: &Path) -> Option<std::path::PathBuf> { if p.exists() { return None; } let n = p.to_string_lossy().rsplit(['/', '\\']).next()?.to_string(); TRACKS.iter().position(|t| n == format!("{}.m4a", t.0)).and_then(track) }
fn pcm(p: &Path, rate: u32, ch: u32, from: f64, len: f64) -> Vec<i16> {
    let mut c = tool("ffmpeg"); c.args(["-v", "error"]); if from > 0. { c.args(["-ss", &format!("{from:.3}")]); } if len > 0. { c.args(["-t", &format!("{len:.3}")]); }
    let o = c.arg("-i").arg(p).args(["-vn", "-sn", "-ac", &ch.to_string(), "-ar", &rate.to_string(), "-f", "s16le", "-"]).stdin(std::process::Stdio::null()).output(); o.map(|o| o.stdout.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect()).unwrap_or_default()
}
/// beat times in seconds, counted from `from`
pub fn beats(p: &Path, from: f64) -> Vec<f64> {
    const R: f64 = 22050.; const N: usize = 1024; const H: usize = 256; let a = pcm(p, R as u32, 1, from, 900.); if a.len() < 30 * R as usize { return vec![]; }
    let f = rustfft::FftPlanner::new().plan_fft_forward(N); let win: Vec<f32> = (0..N).map(|i| 0.5 - 0.5 * (i as f32 * 6.28318 / N as f32).cos()).collect(); let edges: Vec<usize> = (0..=32).map(|i| ((40f32 * (8000f32 / 40.).powf(i as f32 / 32.)) * N as f32 / R as f32) as usize).collect();
    let mut prev = vec![0f32; 32]; let mut on = vec![]; let mut b = vec![Complex::new(0f32, 0.); N];
    for w in a.windows(N).step_by(H) { for i in 0..N { b[i] = Complex::new(w[i] as f32 / 32768. * win[i], 0.); } f.process(&mut b); let mut s = 0.; for k in 0..32 { let (x, y) = (edges[k], edges[k + 1].max(edges[k] + 1)); let e = (b[x..y].iter().map(|c| c.norm_sqr()).sum::<f32>() * 100. + 1.).ln(); s += (e - prev[k]).max(0.); prev[k] = e; } on.push(s); }
    let n = on.len(); let m = 43; let mut cs = vec![0f32; n + 1]; for i in 0..n { cs[i + 1] = cs[i] + on[i]; } let mut o: Vec<f32> = (0..n).map(|i| { let (x, y) = (i.saturating_sub(m), (i + m).min(n)); (on[i] - (cs[y] - cs[x]) / (y - x) as f32).max(0.) }).collect(); let sd = (o.iter().map(|v| v * v).sum::<f32>() / n as f32).sqrt().max(1e-6); o.iter_mut().for_each(|v| *v /= sd);
    let fr = R / H as f64; let mut best = (0., 0usize); for l in (fr * 0.33) as usize..(fr * 1.2) as usize { let ac = (0..n - l * 2).map(|i| o[i] * (o[i + l] + 0.5 * o[i + 2 * l])).sum::<f32>() as f64 / n as f64; let w = (-0.5 * ((l as f64 / fr / 0.6).log2() / 0.9).powi(2)).exp(); if ac * w > best.0 { best = (ac * w, l); } }
    let l = best.1; if l == 0 { return vec![]; } let mut sc = vec![0f32; n]; let mut bk = vec![usize::MAX; n];
    for i in 0..n { let (lo, hi) = (i.saturating_sub(l * 2), i.saturating_sub(l / 2)); let mut q = (0f32, usize::MAX); for j in lo..hi { let v = sc[j] - 100. * ((i - j) as f32 / l as f32).ln().powi(2); if v > q.0 { q = (v, j); } } sc[i] = o[i] + q.0; bk[i] = q.1; }
    let mut i = (n - l..n).max_by(|a, b| sc[*a].total_cmp(&sc[*b])).unwrap(); let mut r = vec![]; while i != usize::MAX { r.push(i as f64 / fr + 0.02); i = bk[i]; } r.reverse(); r
}
/// turns the found beats into the story's beat grid at the wanted pace
pub fn grid(found: &[f64], pace: f64) -> Beats {
    if found.len() < 16 { return Beats::even(pace); } let mut d: Vec<f64> = found.windows(2).map(|w| w[1] - w[0]).collect(); d.sort_by(f64::total_cmp); let m = d[d.len() / 2];
    let k = [1usize, 2, 3, 4].into_iter().min_by(|a, b| ((m * *a as f64 / pace).ln().abs()).total_cmp(&((m * *b as f64 / pace).ln().abs()))).unwrap(); let t: Vec<f64> = found.iter().step_by(k).copied().collect(); let t: Vec<f64> = t.iter().map(|v| v - t[0]).collect(); Beats { t, step: m * k as f64 }
}
pub fn length(p: &Path) -> Option<f64> { let o = tool("ffmpeg").arg("-hide_banner").arg("-i").arg(p).stdin(std::process::Stdio::null()).output().ok()?; let t = String::from_utf8_lossy(&o.stderr).to_string(); if !t.contains("Audio:") { return None; } let d = t.split("Duration: ").nth(1)?; let f: Vec<f64> = d.split(',').next()?.split(':').filter_map(|x| x.trim().parse().ok()).collect(); (f.len() == 3).then(|| f[0] * 3600. + f[1] * 60. + f[2]) }
/// where the first beat sits, so that picture and music start together
pub fn lead(found: &[f64]) -> f64 { found.first().copied().unwrap_or(0.) }
/// Writes the finished sound track. Returns 0 when there is no sound at all, 1 for quiet effects only, 2 for music or clips.
pub fn mix(music: Option<(&Path, f64)>, sc: &Scene, clip_sound: bool, out: &Path, pr: &Progress) -> Result<u8, String> {
    const R: usize = 48000; let n = (sc.len * R as f64) as usize; let mut o = vec![[0f32; 2]; n]; let mut any = false;
    if let Some((p, from)) = music { pr.say(tr("Preparing the music…")); let a = pcm(p, R as u32, 2, from, sc.len + 1.); let mut a: Vec<[f32; 2]> = a.chunks_exact(2).map(|c| [c[0] as f32, c[1] as f32]).collect(); if a.len() < R { return Err(tr("The music file could not be read.").into()); }
        while a.len() > R && a.last().map_or(false, |v| v[0].abs() + v[1].abs() < 200.) { a.pop(); }
        let first = if a.len() < n && from > 0. { let f = pcm(p, R as u32, 2, 0., 0.); f.chunks_exact(2).map(|c| [c[0] as f32, c[1] as f32]).collect() } else { a.clone() }; let xf = (3 * R).min(a.len() / 4); let mut pos = 0usize; let mut src = &a;
        loop { for (i, v) in src.iter().enumerate() { let j = pos + i; if j >= n { break; } let g = if pos > 0 && i < xf { i as f32 / xf as f32 } else { 1. }; let q = if i + xf > src.len() && pos + src.len() < n { (src.len() - i) as f32 / xf as f32 } else { 1. }; for c in 0..2 { o[j][c] += v[c] * (g * q).sqrt(); } } if pos + src.len() >= n { break; } pos += src.len() - xf; src = &first; } any = true; }
    let mut duck = vec![1f32; n / 480 + 2];
    if clip_sound { for k in sc.clips() { let (a, b) = (k.t0, k.t1 + 0.6); let s = pcm(&k.path_sound().0, R as u32, 2, k.path_sound().1, b - a); if s.is_empty() { continue; } any = true; let pk = (s.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / s.len() as f64).sqrt() as f32; let g0 = if pk > 30. { (3300. / pk).min(6.) } else { 0. }; let m = s.len() / 2; let f = R * 6 / 10;
        if g0 > 0. { for (i, d) in duck.iter_mut().enumerate() { let t = i as f64 * 0.01; let v = ss2((t - a + 0.4) / 0.8) * ss2((b + 0.4 - t) / 0.9); *d = d.min(1. - 0.78 * v as f32); } }
        let st = (a * R as f64) as usize; for i in 0..m { let j = st + i; if j >= n { break; } let g = g0 * (i as f32 / f as f32).min((m - i) as f32 / f as f32).min(1.) / duck[j / 480].max(0.05); for c in 0..2 { o[j][c] += s[i * 2 + c] as f32 * g; } } } }
    if !any && sc.clicks.is_empty() { return Ok(0); }
    let mut fx = vec![0f32; if sc.clicks.is_empty() { 0 } else { n }]; let mut rg = Rng(4711); for t in &sc.clicks { let lv = if any { 1500. } else { 2600. }; for (d, f, a, l) in [(0., 190f32, 1.0f32, 0.030f32), (0.085, 1150., 0.35, 0.010), (0.34, 150., 1.15, 0.038), (0.36, 820., 0.4, 0.012)] { let s0 = ((t + d) * R as f64) as usize; let mut lp = 0f32; for i in 0..R / 8 { let j = s0 + i; if j >= n { break; } let x = i as f32 / R as f32; lp += (rg.r(-1., 1.) - lp) * 0.22; fx[j] += lv * a * (-x / l).exp() * (0.6 * (x * f * 6.2832).sin() + 0.9 * lp) * (x * 2000.).min(1.); } } }
    let (fi, fo) = (R / 2, R * 5); let pk = o.iter().map(|v| v[0].abs().max(v[1].abs())).fold(1f32, f32::max); let k = if any { 26000. / pk } else { 1. }; let mut w = Vec::with_capacity(44 + n * 4); let h = |w: &mut Vec<u8>| { w.extend(b"RIFF"); w.extend((36 + n as u32 * 4).to_le_bytes()); w.extend(b"WAVEfmt "); w.extend(16u32.to_le_bytes()); w.extend(1u16.to_le_bytes()); w.extend(2u16.to_le_bytes()); w.extend((R as u32).to_le_bytes()); w.extend((R as u32 * 4).to_le_bytes()); w.extend(4u16.to_le_bytes()); w.extend(16u16.to_le_bytes()); w.extend(b"data"); w.extend((n as u32 * 4).to_le_bytes()); }; h(&mut w);
    for (i, v) in o.iter().enumerate() { let g = (i as f32 / fi as f32).min((n - i) as f32 / fo as f32).min(1.) * duck[i / 480] * k; let e = fx.get(i).copied().unwrap_or(0.); for c in 0..2 { w.extend(((v[c] * g + e).clamp(-32767., 32767.) as i16).to_le_bytes()); } } std::fs::write(out, w).map_err(|e| e.to_string())?; Ok(if any { 2 } else { 1 })
}
fn ss2(x: f64) -> f64 { crate::engine::ss(x) }
/// loudness of a file in LUFS
pub fn loudness(p: &Path) -> Option<f64> { let o = tool("ffmpeg").args(["-hide_banner", "-i"]).arg(p).args(["-af", "ebur128=framelog=quiet", "-f", "null", "-"]).stdin(std::process::Stdio::null()).output().ok()?; let t = String::from_utf8_lossy(&o.stderr).to_string(); t.rsplit("I:").next()?.trim().split(' ').next()?.parse().ok() }
