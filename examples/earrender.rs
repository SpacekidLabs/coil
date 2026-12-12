//! Dev only: play a note list through COIL while presets switch and faders move, write a WAV.
//! Usage: cargo run --release --example earrender -- NOTES.txt OUT.wav START_S [SECS]
//! NOTES.txt lines: "start_s len_s note vel channel" (from a MIDI file). Four equal parts,
//! the same moves for every piece:
//!   1 Coil Keys as it is · 2 Slow Twist, TWIST swept 0→180→0 (the chirp) ·
//!   3 Beating Bells, SPIN 0→4 · 4 Talking Coil, ripple DENSITY 5→14.

use coil::engine::Engine;
use coil::limit;
use coil::presets::{settings, Preset, FACTORY};

const SR: f32 = 48_000.0;

fn preset(name: &str) -> Preset {
    *FACTORY.iter().find(|p| p.name == name).expect("factory preset")
}

fn tri(x: f32) -> f32 {
    1.0 - (2.0 * x - 1.0).abs()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (notes_path, out) = (&a[1], &a[2]);
    let start: f32 = a[3].parse().unwrap();
    let secs: f32 = a.get(4).map(|s| s.parse().unwrap()).unwrap_or(48.0);
    let seg = secs / 4.0;

    let mut events: Vec<(usize, u8, f32)> = Vec::new();
    for line in std::fs::read_to_string(notes_path).unwrap().lines() {
        let f: Vec<f32> = line.split_whitespace().map(|x| x.parse().unwrap()).collect();
        let (t, len, note, vel, ch) = (f[0] - start, f[1], f[2] as u8, f[3] / 127.0, f[4] as u8);
        if ch == 9 || t < 0.0 || t >= secs - 0.5 {
            continue;
        }
        let off = (t + len).min(secs - 0.3);
        events.push(((t * SR) as usize, note, vel));
        events.push(((off * SR) as usize, note, 0.0));
    }
    events.sort_by_key(|e| (e.0, (e.2 > 0.0) as u8));

    let tail = 3.0;
    let n = ((secs + tail) * SR) as usize;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    let mut e = Engine::new(SR, None);
    let mut gain = 1.0f32;
    let mut next = 0;
    for s0 in (0..n).step_by(64) {
        let t = s0 as f32 / SR;
        let i = ((t / seg) as usize).min(3);
        let x = ((t - i as f32 * seg) / seg).clamp(0.0, 1.0);
        let p = match i {
            0 => preset("Coil Keys"),
            1 => Preset { twist: 180.0 * tri(x), ..preset("Slow Twist") },
            2 => Preset { spin: 4.0 * x, ..preset("Beating Bells") },
            _ => Preset { ripple_density: 5.0 + 9.0 * x, ..preset("Talking Coil") },
        };
        e.set(settings(&p, false));
        let target = 10f32.powf(p.output / 20.0) * if i == 3 { 0.6 } else { 1.0 }; // Talking Coil sits ~4 dB hot
        while next < events.len() && events[next].0 <= s0 {
            let (_, note, vel) = events[next];
            if vel > 0.0 { e.note_on(note, 0, vel) } else { e.note_off(note, 0) }
            next += 1;
        }
        let end = (s0 + 64).min(n);
        e.render(&mut l[s0..end], &mut r[s0..end]);
        for k in s0..end {
            gain += (target - gain) * 0.001;
            l[k] = limit(l[k] * gain * 0.4);
            r[k] = limit(r[k] * gain * 0.4);
        }
    }
    // Peak to −1 dBFS so the takes sit level; 16-bit stereo.
    let peak = l.iter().chain(&r).fold(0f32, |m, v| m.max(v.abs())).max(1e-6);
    let g = 10f32.powf(-1.0 / 20.0) / peak;
    let data = n as u32 * 4;
    let mut w = Vec::new();
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + data).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&2u16.to_le_bytes());
    w.extend_from_slice(&(SR as u32).to_le_bytes());
    w.extend_from_slice(&(SR as u32 * 4).to_le_bytes());
    w.extend_from_slice(&4u16.to_le_bytes());
    w.extend_from_slice(&16u16.to_le_bytes());
    w.extend_from_slice(b"data");
    w.extend_from_slice(&data.to_le_bytes());
    for (a, b) in l.iter().zip(&r) {
        w.extend_from_slice(&(((a * g).clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        w.extend_from_slice(&(((b * g).clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(out, w).unwrap();
    println!("{out}: peak {:.2} before normalising", peak);
}
