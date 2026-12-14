//! Dev only: one short clip per preset for a NAPKIN ear test: every factory preset plus the
//! new candidates below, each played on a phrase that suits it (keys, pad, pluck, bass, lead,
//! drone). Usage: cargo run --release --example presetrender -- OUT_DIR
//! Writes NN Name.wav (16-bit stereo, 48 kHz, peak −1 dBFS).

use coil::engine::Engine;
use coil::limit;
use coil::presets::{settings, Preset, FACTORY};
use coil::{SeriesChoice, Voicing};

const SR: f32 = 48_000.0;
const BEAT: f32 = 0.6; // 100 BPM

#[derive(Clone, Copy)]
enum Role { Keys, Pad, Pluck, Bass, Lead, Drone, Wheel }

/// New candidates (2026-12-14), not in the plugin yet.
fn candidates() -> Vec<(Preset, Role)> {
    let b = FACTORY[0];
    let base = Preset { output: -3.0, ..b };
    vec![
        (Preset { name: "Sub Coil", twist_env: 60.0, twist_decay: 0.15, bright: 0.35, bright_env: 0.3, bright_decay: 0.3,
            attack: 0.002, decay: 0.4, sustain: 0.7, release: 0.12, voicing: Voicing::Mono, glide: 0.03,
            spread: 0.0, cutoff: 1800.0, reso: 0.25, output: 4.0, ..base }, Role::Bass),
        (Preset { name: "Squeezed Bass", stretch: -0.6, twist_env: 90.0, twist_decay: 0.2, bright: 0.55, bright_env: 0.4,
            bright_decay: 0.4, attack: 0.002, decay: 0.5, sustain: 0.5, release: 0.15, voicing: Voicing::Mono,
            spread: 0.1, cutoff: 5000.0, output: 2.0, ..base }, Role::Bass),
        (Preset { name: "Hollow Bass", series: SeriesChoice::NoThirds, twist_env: 40.0, twist_decay: 0.3, bright: 0.6,
            attack: 0.003, decay: 0.6, sustain: 0.8, release: 0.15, voicing: Voicing::Legato, glide: 0.06,
            spread: 0.0, cutoff: 1200.0, reso: 0.35, output: 3.0, ..base }, Role::Bass),
        (Preset { name: "Mobius Bells", series: SeriesChoice::Mobius, stretch: 0.6, twist_env: 35.0, twist_decay: 0.3,
            bright: 0.72, bright_env: 0.4, bright_decay: 1.0, attack: 0.001, decay: 3.5, sustain: 0.0, release: 2.5,
            spread: 0.9, output: -6.0, ..base }, Role::Pluck),
        (Preset { name: "Music Box", stretch: 0.35, spin: 2.5, twist_env: 20.0, twist_decay: 0.1, bright: 0.88,
            bright_env: -0.3, bright_decay: 0.5, attack: 0.001, decay: 1.2, sustain: 0.0, release: 1.0,
            spread: 0.7, cutoff: 12_000.0, output: -8.0, ..base }, Role::Pluck),
        (Preset { name: "Gong", stretch: 0.95, spin: 0.8, twist_env: 60.0, twist_decay: 1.5, bright: 0.65, bright_env: 0.5,
            bright_decay: 3.0, attack: 0.002, decay: 6.0, sustain: 0.0, release: 5.0, spread: 1.0, output: -7.0, ..base }, Role::Drone),
        (Preset { name: "Chirp Rain", twist_env: 200.0, twist_decay: 0.05, bright: 0.85, bright_vel: 0.5,
            attack: 0.001, decay: 0.35, sustain: 0.0, release: 0.3, spread: 1.0, output: -4.0, ..base }, Role::Pluck),
        (Preset { name: "Metal Keys", stretch: -0.4, twist_env: 0.0, twist_vel: 60.0, twist_decay: 0.25, bright: 0.58,
            bright_env: 0.4, bright_vel: 0.4, bright_decay: 0.8, attack: 0.002, decay: 2.0, sustain: 0.15, release: 0.6,
            spread: 0.5, output: -6.0, ..base }, Role::Keys),
        (Preset { name: "Spin Organ", series: SeriesChoice::NoThirds, spin: 0.3, twist: 10.0, twist_env: 0.0, bright: 0.55,
            bright_vel: 0.0, attack: 0.01, decay: 1.0, sustain: 1.0, release: 0.15, spread: 0.6, cutoff: 8000.0,
            output: -6.0, ..base }, Role::Keys),
        (Preset { name: "Vowel Choir", ripple: 0.75, ripple_density: 7.0, ripple_rate: 0.08, spin: 0.25, twist: 20.0,
            twist_env: 0.0, lfo_rate: 0.12, lfo_depth: 20.0, bright: 0.75, attack: 1.2, decay: 2.0, sustain: 1.0,
            release: 2.5, spread: 0.9, cutoff: 7000.0, output: -9.0, ..base }, Role::Pad),
        (Preset { name: "Twisted Strings", spin: 0.25, twist: 35.0, twist_env: 0.0, lfo_rate: 0.25, lfo_depth: 35.0,
            ripple: 0.3, ripple_density: 12.0, ripple_rate: 0.1, bright: 0.68, attack: 0.6, decay: 1.5, sustain: 1.0,
            release: 1.8, spread: 1.0, cutoff: 9000.0, output: -5.0, ..base }, Role::Pad),
        (Preset { name: "Wide Swell", twist_env: -80.0, twist_decay: 3.0, bright: 0.7, bright_env: -0.4, bright_decay: 3.0,
            attack: 2.0, decay: 2.0, sustain: 1.0, release: 3.0, spread: 1.0, cutoff: 10_000.0, output: -4.0, ..base }, Role::Pad),
        (Preset { name: "Rubber Lead", twist: 20.0, twist_env: 30.0, twist_decay: 0.2, lfo_rate: 5.5, lfo_depth: 15.0,
            ripple: 0.4, ripple_density: 4.0, ripple_rate: 0.0, bright: 0.74, attack: 0.01, decay: 0.6, sustain: 0.85,
            release: 0.25, voicing: Voicing::Legato, glide: 0.09, spread: 0.3, cutoff: 9000.0, reso: 0.2,
            output: 0.0, ..base }, Role::Lead),
        (Preset { name: "Stretch Lead", stretch: 0.3, spin: -1.0, twist_env: 50.0, twist_decay: 0.3, bright: 0.78,
            attack: 0.01, decay: 0.8, sustain: 0.75, release: 0.3, voicing: Voicing::Mono, glide: 0.04,
            spread: 0.4, cutoff: 11_000.0, output: -1.0, ..base }, Role::Lead),
    ]
}

fn role_of(p: &Preset) -> Role {
    match p.name {
        "First Coil" | "Clean Saw" | "Coil Keys" | "Velocity Zap" | "Hollow Thirds" => Role::Keys,
        "Slow Twist" | "Dark" | "Spin Pad" | "Talking Coil" | "Mobius Phaser" | "Rhythm Twist" => Role::Pad,
        "Chirp Pluck" | "Beating Bells" | "Glass Unwind" | "Dull Metal" | "Gamelan" | "Bent Bells" => Role::Pluck,
        "Zap Bass" | "Wobble" => Role::Bass,
        "Bent Lead" | "Mobius Reed" | "Fixed Vowel" | "Stretch Lead" => Role::Lead,
        "Sub Coil" | "Squeezed Bass" => Role::Bass,
        "Music Box" => Role::Pluck,
        "Spin Organ" => Role::Keys,
        "Vowel Choir" | "Twisted Strings" | "Wide Swell" => Role::Pad,
        "Deep Drone" => Role::Drone,
        "Wheel Smear" => Role::Wheel,
        _ => Role::Keys,
    }
}

/// (start beats, length beats, note, velocity)
fn phrase(role: Role) -> Vec<(f32, f32, u8, f32)> {
    // Dm9 · Bbmaj7 · Gm9 · A7sus4 → A7
    let chords: [&[u8]; 4] = [&[50, 57, 60, 64, 65], &[46, 53, 57, 62, 65], &[43, 50, 57, 58, 62], &[45, 52, 55, 57, 62]];
    let mut v = Vec::new();
    match role {
        Role::Keys => {
            for (i, c) in chords.iter().enumerate() {
                let t = i as f32 * 4.0;
                for (k, &n) in c.iter().enumerate() { v.push((t + k as f32 * 0.02, 3.6, n, 0.55 + 0.08 * k as f32)); }
            }
            for &(t, l, n) in &[(1.0, 1.0, 72), (2.0, 1.0, 74), (5.0, 1.0, 72), (6.0, 1.5, 69), (9.0, 1.0, 70),
                (10.0, 1.0, 69), (13.0, 2.5, 73)] { v.push((t, l, n, 0.8)); }
        }
        Role::Pad => {
            for (i, c) in chords.iter().enumerate() {
                for &n in c.iter() { v.push((i as f32 * 4.0, 4.0, n, 0.6)); }
            }
        }
        Role::Pluck => {
            for (i, c) in chords.iter().enumerate() {
                let up: Vec<u8> = c.iter().skip(1).copied().chain(c.iter().skip(1).map(|n| n + 12)).collect();
                for s in 0..8 {
                    let n = up[[0, 1, 2, 3, 4, 3, 5, 2][s].min(up.len() - 1)];
                    v.push((i as f32 * 4.0 + s as f32 * 0.5, 0.45, n, 0.5 + 0.4 * ((s * 5 % 7) as f32 / 7.0)));
                }
                v.push((i as f32 * 4.0, 3.5, c[0] - 12, 0.7));
            }
        }
        Role::Bass => {
            let roots = [38u8, 34, 31, 33];
            for (i, &r) in roots.iter().enumerate() {
                let t = i as f32 * 4.0;
                for &(o, l, d, vel) in &[(0.0, 0.7, 0, 1.0), (0.75, 0.25, 12, 0.6), (1.5, 0.4, 0, 0.8), (2.0, 0.9, 7, 0.9),
                    (3.0, 0.4, 10, 0.7), (3.5, 0.4, 12, 0.8)] {
                    v.push((t + o, l, r + d, vel));
                }
            }
        }
        Role::Lead => {
            let mel = [(0.0, 1.5, 69), (1.5, 0.5, 72), (2.0, 2.0, 74), (4.0, 0.5, 77), (4.5, 0.5, 76), (5.0, 1.0, 74),
                (6.0, 2.0, 72), (8.0, 1.0, 70), (9.0, 1.0, 74), (10.0, 2.0, 69), (12.0, 0.5, 67), (12.5, 0.5, 69),
                (13.0, 3.0, 73)];
            for &(t, l, n) in &mel { v.push((t, l + 0.08, n, 0.75)); } // a little overlap: legato and glide show
            for (i, c) in chords.iter().enumerate() { v.push((i as f32 * 4.0, 3.9, c[0] - 12, 0.0)); }
            v.retain(|e| e.3 > 0.0);
        }
        Role::Drone => {
            for &(t, l, n) in &[(0.0, 16.0, 38), (0.0, 16.0, 45), (4.0, 12.0, 50), (8.0, 8.0, 57), (12.0, 4.0, 64)] {
                v.push((t, l, n, 0.75));
            }
        }
        Role::Wheel => return phrase(Role::Pad),
    }
    v
}

fn render(p: &Preset, role: Role, out: &str) {
    let notes = phrase(role);
    let secs = 16.0 * BEAT;
    let tail = (p.release + 1.0).min(4.0);
    let n = ((secs + tail) * SR) as usize;
    let mut ev: Vec<(usize, u8, f32)> = Vec::new();
    for &(t, l, note, vel) in &notes {
        ev.push(((t * BEAT * SR) as usize, note, vel));
        ev.push(((((t + l) * BEAT).min(secs) * SR) as usize, note, 0.0));
    }
    ev.sort_by_key(|e| (e.0, (e.2 > 0.0) as u8));
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    let mut e = Engine::new(SR, None);
    e.set(settings(p, false));
    let g = 10f32.powf(p.output / 20.0);
    let mut i = 0;
    for s in (0..n).step_by(64) {
        if let Role::Wheel = role {
            let x = (s as f32 / SR) / secs;
            e.set_wheel((1.0 - (2.0 * x - 1.0).abs()).clamp(0.0, 1.0));
        }
        while i < ev.len() && ev[i].0 <= s {
            let (_, note, vel) = ev[i];
            if vel > 0.0 { e.note_on(note, 0, vel) } else { e.note_off(note, 0) }
            i += 1;
        }
        let end = (s + 64).min(n);
        e.render(&mut l[s..end], &mut r[s..end]);
        for k in s..end {
            l[k] = limit(l[k] * g);
            r[k] = limit(r[k] * g);
        }
    }
    let peak = l.iter().chain(&r).fold(0f32, |m, v| m.max(v.abs())).max(1e-6);
    let norm = 10f32.powf(-1.0 / 20.0) / peak;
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
        w.extend_from_slice(&(((a * norm).clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        w.extend_from_slice(&(((b * norm).clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(out, w).unwrap();
    println!("{out}  limiter-in peak {:.1} dB", 20.0 * peak.log10());
}

fn main() {
    let dir = std::env::args().nth(1).expect("OUT_DIR");
    std::fs::create_dir_all(&dir).unwrap();
    // ONLY="A,B": just these factory presets (a later round), no candidates.
    if let Ok(only) = std::env::var("ONLY") {
        for name in only.split(',') {
            let p = FACTORY.iter().find(|p| p.name == name).expect("factory preset");
            render(p, role_of(p), &format!("{dir}/{}.wav", p.name));
        }
        return;
    }
    let mut k = 1;
    for p in FACTORY.iter() {
        render(p, role_of(p), &format!("{dir}/{k:02} {}.wav", p.name));
        k += 1;
    }
    for (p, role) in candidates() {
        render(&p, role, &format!("{dir}/{k:02} NEW {}.wav", p.name));
        k += 1;
    }
}
