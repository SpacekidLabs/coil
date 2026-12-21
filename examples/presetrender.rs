//! Dev only: one short clip per preset for a NAPKIN ear test: every factory preset plus the
//! new candidates below, each played on a phrase that suits it (keys, pad, pluck, bass, lead,
//! drone). Usage: cargo run --release --example presetrender -- OUT_DIR
//! Writes NN Name.wav (16-bit stereo, 48 kHz, peak −1 dBFS).

use coil::engine::Engine;
use coil::fx::{Chain, Clock};
use coil::limit;
use coil::presets::{settings, Preset, FACTORY};
use coil::{SeriesChoice, Voicing};

const SR: f32 = 48_000.0;
const BEAT: f32 = 0.6; // 100 BPM

#[derive(Clone, Copy)]
enum Role { Keys, Pad, Pluck, Bass, Lead, Drone, Wheel }

/// New candidates (2026-12-20, release round), not in the plugin yet. Effects only from the
/// free set COIL carries (DIODE, CHORUS, DELAY, REVERB) plus TAPE and MÖBIUS.
fn candidates() -> Vec<(Preset, Role)> {
    use coil::fx::{rack, slot, CHORUS, DELAY, DIODE, MOBIUS, REVERB, TAPE};
    let base = Preset { output: -3.0, ..FACTORY[0] };
    let f = factory;
    vec![
        // Pure synth: gaps in the library (brass, kalimba, harp, squelch bass, glass pad).
        (Preset { name: "Coil Brass", twist: 10.0, twist_env: 70.0, twist_decay: 0.25, bright: 0.62, bright_env: 0.55,
            bright_decay: 0.35, bright_vel: 0.5, attack: 0.04, decay: 0.5, sustain: 0.8, release: 0.25, spread: 0.5,
            cutoff: 9_000.0, ..base }, Role::Keys),
        (Preset { name: "Kalimba", series: SeriesChoice::NoThirds, stretch: 0.18, twist_env: 25.0, twist_decay: 0.08,
            bright: 0.55, bright_env: 0.4, bright_decay: 0.15, attack: 0.001, decay: 0.9, sustain: 0.0, release: 0.6,
            spread: 0.3, ..base }, Role::Pluck),
        (Preset { name: "Coil Harp", twist_env: 30.0, twist_decay: 0.1, bright: 0.8, bright_env: 0.3, bright_decay: 0.4,
            bright_vel: 0.4, attack: 0.002, decay: 1.6, sustain: 0.0, release: 1.4, spread: 0.7, cutoff: 12_000.0,
            fx: rack(&[slot(REVERB, 0, [1.6, 15., 7_000., 0.], 20.)]), ..base }, Role::Pluck),
        (Preset { name: "Squelch Bass", twist_env: 120.0, twist_decay: 0.12, bright: 0.7, bright_env: 0.5, bright_decay: 0.15,
            attack: 0.002, decay: 0.3, sustain: 0.5, release: 0.08, voicing: Voicing::Mono, glide: 0.05, spread: 0.0,
            cutoff: 1_100.0, reso: 0.6, output: 2.0, ..base }, Role::Bass),
        (Preset { name: "Glass Pad", attack: 0.9, release: 3.0, sustain: 1.0, lfo_rate: 0.12, lfo_depth: 25.0,
            fx: rack(&[slot(REVERB, 1, [4.5, 40., 8_000., 0.], 30.)]), ..f("Glass Unwind") }, Role::Pad),
        // Factory sounds with the free effects (no factory preset uses REVERB yet).
        (Preset { name: "Hall Keys", fx: rack(&[
            slot(CHORUS, 0, [0.42, 40., 45., 20.], 25.),
            slot(REVERB, 1, [2.6, 20., 6_500., 0.], 22.)]), ..f("Coil Keys") }, Role::Keys),
        (Preset { name: "Bloom Pad", fx: rack(&[slot(REVERB, 5, [8.0, 60., 7_000., 0.], 38.)]), ..f("Slow Twist") }, Role::Pad),
        (Preset { name: "Spring Bells", fx: rack(&[slot(REVERB, 3, [2.2, 10., 6_000., 15.], 30.)]), ..f("Glass Unwind") }, Role::Pluck),
        (Preset { name: "Fuzz Lead", fx: rack(&[
            slot(DIODE, 2, [20., 47., 10., 30.], 100.),
            slot(DELAY, 0, [6., 35., 4_000., 60.], 22.)]), ..f("Stretch Lead") }, Role::Lead),
        (Preset { name: "BBD Arp", fx: rack(&[slot(DELAY, 1, [6., 55., 2_500., 80.], 35.)]), ..f("Chirp Pluck") }, Role::Pluck),
        (Preset { name: "Bounce Box", fx: rack(&[
            slot(DELAY, 4, [8., 50., 9_000., 70.], 30.),
            slot(REVERB, 0, [1.2, 10., 8_000., 0.], 15.)]), ..f("Music Box") }, Role::Pluck),
        (Preset { name: "Reverse Swell", fx: rack(&[
            slot(DELAY, 3, [9., 40., 8_000., 80.], 35.),
            slot(REVERB, 1, [5.0, 30., 7_000., 0.], 28.)]), ..f("Wide Swell") }, Role::Pad),
        (Preset { name: "Dub Chords", twist_env: 50.0, twist_decay: 0.15, decay: 0.25, sustain: 0.0, release: 0.15, fx: rack(&[
            slot(DELAY, 2, [9., 60., 2_200., 70.], 35.),
            slot(REVERB, 4, [2.0, 10., 5_000., 10.], 18.)]), ..f("Coil Keys") }, Role::Keys),
        (Preset { name: "Hot Organ", fx: rack(&[
            slot(DIODE, 1, [10., 22., 0., 20.], 100.),
            slot(CHORUS, 1, [5.5, 45., 80., 40.], 50.)]), ..f("Spin Organ") }, Role::Keys),
        (Preset { name: "Chorus Strings", fx: rack(&[
            slot(CHORUS, 0, [0.35, 70., 90., 30.], 45.),
            slot(REVERB, 1, [3.0, 30., 6_500., 0.], 20.)]), ..f("Twisted Strings") }, Role::Pad),
        (Preset { name: "Moving Drone", fx: rack(&[
            slot(TAPE, 0, [60., 25., 8_000., 15.], 100.),
            slot(REVERB, 6, [12.0, 80., 6_000., 0.], 40.)]), ..f("Deep Drone") }, Role::Drone),
        (Preset { name: "Mobius Keys", fx: rack(&[
            slot(MOBIUS, 0, [0.25, 70., 50., 100.], 60.),
            slot(DELAY, 0, [8., 30., 5_000., 70.], 18.)]), ..f("Coil Keys") }, Role::Keys),
    ]
}

fn factory(name: &str) -> Preset {
    *FACTORY.iter().find(|p| p.name == name).expect("factory preset")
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
        "Deep Drone" | "Worn Drone" => Role::Drone,
        "Driven Sub" => Role::Bass,
        "Mobius Pad" | "Space Choir" => Role::Pad,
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
    let tail = (p.release + 1.0).min(4.0) + if p.fx.slots.iter().any(|s| matches!(s.kind, Some(coil::fx::DELAY | coil::fx::REVERB))) { 2.5 } else { 0.0 };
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
    let mut fx = Chain::new(SR);
    let fxs = p.fx;
    fx.settle(&fxs, &Clock { tempo: 100.0, beat: None });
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
        // OUTPUT before the rack, the limiter after (as in the plugin).
        for k in s..end {
            l[k] *= g;
            r[k] *= g;
        }
        fx.process(&mut l[s..end], &mut r[s..end], &fxs, &Clock { tempo: 60.0 / BEAT, beat: None });
        for k in s..end {
            l[k] = limit(l[k]);
            r[k] = limit(r[k]);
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
