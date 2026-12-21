//! Dev only: how fast the synth renders. 8-voice chords on a few presets, 20 s each.
//! Usage: cargo run --release --example bench
use coil::engine::Engine;
use coil::fx::{Chain, Clock};
use coil::presets::{settings, FACTORY};
use std::time::Instant;
const SR: f32 = 48_000.0;

fn main() {
    let secs = 20.0;
    let mut total = 0.0;
    let mut sum = 0.0f64;
    for name in ["First Coil", "Sub Coil", "Gamelan", "Spin Pad", "Deep Drone", "Hot Organ", "Moving Drone"] {
        let p = FACTORY.iter().find(|p| p.name == name).unwrap();
        let mut e = Engine::new(SR, None);
        e.set(settings(p, false));
        let mut fx = Chain::new(SR);
        fx.settle(&p.fx, &Clock { tempo: 120.0, beat: None });
        let (mut l, mut r) = (vec![0.0f32; 128], vec![0.0f32; 128]);
        let blocks = (secs * SR / 128.0) as usize;
        let t = Instant::now();
        let mut fx_t = 0.0f32;
        for b in 0..blocks {
            if b % 750 == 0 {
                // a new 8-note chord every 2 s, low to high
                for k in 0..8u8 { e.note_off(36 + (b / 750 % 3) as u8 * 2 + k * 5, 0); }
                for k in 0..8u8 { e.note_on(36 + ((b / 750 + 1) % 3) as u8 * 2 + k * 5, 0, 0.8); }
            }
            l.fill(0.0);
            r.fill(0.0);
            e.render(&mut l, &mut r);
            let tf = Instant::now();
            fx.process(&mut l, &mut r, &p.fx, &Clock { tempo: 120.0, beat: None });
            fx_t += tf.elapsed().as_secs_f32();
            for x in l.iter().chain(&r) { sum += *x as f64 * 1e-9; }
        }
        let el = t.elapsed().as_secs_f32();
        total += el;
        println!("{name:<14} {:6.2} % of one core (synth {:5.2}, effects {:5.2})", 100.0 * el / secs, 100.0 * (el - fx_t) / secs, 100.0 * fx_t / secs);
    }
    println!("average        {:6.2} %   (checksum {sum:.6})", 100.0 * total / (7.0 * secs));
}
