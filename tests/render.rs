//! Every factory preset plays a short phrase: it sounds, stays under 0 dB, and ends in silence.
//! With COIL_RENDER_DIR set, each phrase is also written there as a WAV for ear tests.

use coil::engine::Engine;
use coil::presets::{settings, FACTORY};

const SR: f32 = 48_000.0;

fn wav(path: &std::path::Path, l: &[f32], r: &[f32]) {
    let mut out = Vec::new();
    let n = l.len() as u32;
    let data = n * 4;
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&(SR as u32).to_le_bytes());
    out.extend_from_slice(&(SR as u32 * 4).to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    for (a, b) in l.iter().zip(r) {
        out.extend_from_slice(&((a.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        out.extend_from_slice(&((b.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(path, out).unwrap();
}

#[test]
fn every_preset_plays_a_phrase() {
    // (start s, length s, MIDI note, velocity): a little line, then a held chord with the wheel moving.
    let phrase: &[(f32, f32, u8, f32)] = &[
        (0.0, 0.45, 45, 0.7), (0.5, 0.45, 52, 0.6), (1.0, 0.45, 57, 0.8), (1.5, 0.6, 60, 0.9),
        (2.2, 0.45, 64, 0.6), (2.7, 0.45, 57, 0.5), (3.2, 0.7, 52, 0.7),
        (4.2, 3.0, 45, 0.9), (4.2, 3.0, 52, 0.7), (4.2, 3.0, 57, 0.7), (4.2, 3.0, 64, 0.7),
    ];
    let dir = std::env::var_os("COIL_RENDER_DIR").map(std::path::PathBuf::from);
    if let Some(d) = &dir {
        std::fs::create_dir_all(d).unwrap();
    }
    for (i, p) in FACTORY.iter().enumerate() {
        let mut e = Engine::new(SR, None);
        e.set(settings(p, false));
        let secs = 13.0;
        let n = (SR * secs) as usize;
        let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
        let block = 256;
        let mut events: Vec<(usize, u8, f32, bool)> = Vec::new();
        for &(t, len, note, vel) in phrase {
            events.push(((t * SR) as usize, note, vel, true));
            events.push((((t + len) * SR) as usize, note, 0.0, false));
        }
        events.sort_by_key(|e| (e.0, e.3));
        let mut next = 0;
        for start in (0..n).step_by(block) {
            while next < events.len() && events[next].0 <= start {
                let (_, note, vel, on) = events[next];
                if on {
                    e.note_on(note, 0, vel);
                } else {
                    e.note_off(note, 0);
                }
                next += 1;
            }
            // The wheel rises and falls over the held chord.
            let t = start as f32 / SR;
            e.set_wheel(if (5.0..7.0).contains(&t) { (std::f32::consts::PI * (t - 5.0) / 2.0).sin() * 0.6 } else { 0.0 });
            let end = (start + block).min(n);
            e.render(&mut l[start..end], &mut r[start..end]);
        }
        let g = 10f32.powf(p.output / 20.0);
        for x in l.iter_mut().chain(r.iter_mut()) {
            *x = coil::limit(*x * g);
        }
        let peak = l.iter().chain(&r).fold(0.0f32, |a, x| a.max(x.abs()));
        let rms = (l.iter().map(|x| x * x).sum::<f32>() / n as f32).sqrt();
        println!("{:>14}: peak {:+.1} dB, rms {:+.1} dB", p.name, 20.0 * peak.log10(), 20.0 * rms.log10());
        assert!(l.iter().chain(&r).all(|x| x.is_finite()));
        assert!(peak > 0.1, "{}: too quiet ({peak})", p.name);
        assert!(rms > 0.005, "{}: too quiet overall ({rms})", p.name);
        let tail = &l[n - 4800..];
        assert!(tail.iter().all(|&x| x == 0.0), "{}: not silent at the end", p.name);
        if let Some(d) = &dir {
            wav(&d.join(format!("{:02} {}.wav", i + 1, p.name)), &l, &r);
        }
    }
}
