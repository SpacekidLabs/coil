//! Dev only: how loud each factory preset gets before COIL's output limiter (knee 0.7),
//! on a dense piano part, on 8-note chords and on a single line.
//! Usage: cargo run --release --example levels -- NOTES.txt
use coil::engine::Engine;
use coil::fx::{Chain, Clock};
use coil::presets::{settings, Preset, FACTORY};
const SR: f32 = 48_000.0;

fn run(p: &Preset, notes: &[(f32, f32, u8, f32)], secs: f32) -> (f32, f32) {
    let mut e = Engine::new(SR, None);
    e.set(settings(p, false));
    let mut fx = Chain::new(SR);
    let fxs = p.fx;
    fx.settle(&fxs, &Clock { tempo: 100.0, beat: None });
    let n = (SR * secs) as usize;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    let mut ev: Vec<(usize, u8, f32)> = Vec::new();
    for &(t, len, note, vel) in notes {
        if t >= secs { continue; }
        ev.push(((t * SR) as usize, note, vel));
        ev.push((((t + len).min(secs) * SR) as usize, note, 0.0));
    }
    ev.sort_by_key(|e| (e.0, (e.2 > 0.0) as u8));
    let mut i = 0;
    for s in (0..n).step_by(64) {
        while i < ev.len() && ev[i].0 <= s {
            let (_, note, v) = ev[i];
            if v > 0.0 { e.note_on(note, 0, v) } else { e.note_off(note, 0) }
            i += 1;
        }
        let end = (s + 64).min(n);
        e.render(&mut l[s..end], &mut r[s..end]);
        let g = 10f32.powf(p.output / 20.0);
        for k in s..end {
            l[k] *= g;
            r[k] *= g;
        }
        fx.process(&mut l[s..end], &mut r[s..end], &fxs, &Clock { tempo: 100.0, beat: None });
    }
    // OUTPUT is applied before the rack (as in the plugin since 0.0.11).
    let peak = l.iter().chain(&r).fold(0f32, |m, x| m.max(x.abs()));
    let rms = ((l.iter().chain(&r).map(|x| x * x).sum::<f32>()) / (2 * n) as f32).sqrt();
    (peak, rms)
}

fn db(x: f32) -> f32 { 20.0 * x.max(1e-9).log10() }

fn main() {
    let path = std::env::args().nth(1).unwrap();
    let song: Vec<(f32, f32, u8, f32)> = std::fs::read_to_string(path).unwrap().lines().map(|l| {
        let f: Vec<f32> = l.split_whitespace().map(|x| x.parse().unwrap()).collect();
        (f[0], f[1], f[2] as u8, f[3] / 127.0)
    }).collect();
    // 8-note chords, held 2 s each, low to high, full velocity.
    let mut chords = Vec::new();
    for (i, root) in [36u8, 43, 48, 55].iter().enumerate() {
        for k in [0u8, 7, 12, 16, 19, 24, 28, 31] {
            chords.push((i as f32 * 2.5, 2.0, root + k, 1.0));
        }
    }
    let line = [(0.0, 0.45, 45, 0.7), (0.5, 0.45, 52, 0.5), (1.0, 0.45, 57, 0.9), (1.5, 0.9, 60, 0.8),
        (2.5, 0.45, 55, 0.6), (3.0, 1.2, 48, 1.0)];
    println!("{:<16} {:>6}  {:>10} {:>10} {:>10}  {:>9}", "preset", "out", "song pk", "chords pk", "line pk", "line rms");
    // ONLY="A,B": just these presets.
    let only = std::env::var("ONLY").ok();
    for p in FACTORY.iter().filter(|p| only.as_ref().is_none_or(|o| o.split(',').any(|n| n == p.name))) {
        let (sp, _) = run(p, &song, 180.0);
        let (cp, _) = run(p, &chords, 11.0);
        let (lp, lr) = run(p, &line.map(|(a, b, c, d)| (a as f32, b as f32, c, d as f32)), 5.0);
        println!("{:<16} {:>6.1}  {:>8.1}dB {:>8.1}dB {:>8.1}dB  {:>7.1}dB", p.name, p.output, db(sp), db(cp), db(lp), db(lr));
    }
}
