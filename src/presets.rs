//! Presets (coil#4): the factory set, built in, and the user's own, saved as JSON in
//! `~/Library/Audio/Presets/SpaceKidLabs/COIL` (macOS), `%APPDATA%\Audio\Presets\SpaceKidLabs\COIL`
//! (Windows) or `~/.local/share/SpaceKidLabs/COIL/Presets` (elsewhere).
//! A preset sets every knob and the voicing (not MTS-ESP, which follows the setup).

use crate::engine::{Mode, Series, Settings};
use crate::fx::{self, rack, slot, FxSettings, SlotSetting};
use crate::{CoilParams, SeriesChoice, SlotParams, Voicing};
use crate::folders::{self, env_path};
use nih_plug::prelude::*;
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preset {
    pub name: &'static str,
    pub twist: f32,
    pub twist_env: f32,
    pub twist_decay: f32,
    pub twist_vel: f32,
    pub twist_wheel: f32,
    pub spin: f32,
    pub lfo_rate: f32,
    pub lfo_depth: f32,
    /// 0..1 (see crate::sigma).
    pub bright: f32,
    /// −1..1: brighter (+) or darker (−) at the start of a note.
    pub bright_env: f32,
    pub bright_decay: f32,
    pub bright_vel: f32,
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub voicing: Voicing,
    pub glide: f32,
    pub spread: f32,
    pub cutoff: f32,
    pub reso: f32,
    pub series: SeriesChoice,
    /// −1 squeezed … 1 stretched.
    pub stretch: f32,
    pub ripple: f32,
    pub ripple_density: f32,
    pub ripple_rate: f32,
    pub output: f32,
    /// The EFFECTS rack (fx.rs): five slots. The coil presets leave it empty.
    pub fx: FxSettings,
}


const BASE: Preset = Preset {
    name: "Init",
    twist: 0.0,
    twist_env: 40.0,
    twist_decay: 0.4,
    twist_vel: 0.0,
    twist_wheel: 80.0,
    spin: 0.0,
    lfo_rate: 0.3,
    lfo_depth: 0.0,
    bright: 0.75,
    bright_env: 0.0,
    bright_decay: 1.0,
    bright_vel: 0.2,
    attack: 0.005,
    decay: 0.6,
    sustain: 0.8,
    release: 0.4,
    voicing: Voicing::Poly,
    glide: 0.0,
    spread: 0.6,
    cutoff: 16_000.0,
    reso: 0.0,
    series: SeriesChoice::All,
    stretch: 0.0,
    ripple: 0.0,
    ripple_density: 9.0,
    ripple_rate: 0.2,
    output: -3.0,
    fx: fx::EMPTY,
};

/// The coil presets (0.0.1–0.0.6), effects off.
const SOUNDS: [Preset; 34] = [
    Preset { name: "First Coil", output: -6.0, ..BASE },
    // The five ear-test takes (DIRICHLET, 2026-12-08).
    Preset {
        name: "Slow Twist",
        twist: 45.0, twist_env: 0.0, lfo_rate: 0.09, lfo_depth: 45.0, bright: 0.67,
        attack: 1.2, decay: 1.0, sustain: 1.0, release: 2.0, spread: 0.7, output: -4.0, ..BASE
    },
    Preset {
        name: "Dark",
        twist: 70.0, twist_env: 0.0, lfo_rate: 0.13, lfo_depth: 70.0, bright: 0.39, bright_vel: 0.0,
        attack: 0.6, decay: 1.0, sustain: 1.0, release: 1.0, cutoff: 6000.0, spread: 0.5, output: -3.5, ..BASE
    },
    Preset {
        name: "Chirp Pluck",
        twist_env: 70.0, twist_decay: 0.77, bright: 0.28, bright_env: 0.6, bright_decay: 2.3,
        attack: 0.002, decay: 2.0, sustain: 0.0, release: 0.5, output: -4.5, ..BASE
    },
    Preset {
        name: "Rhythm Twist",
        twist: 50.0, twist_env: 0.0, lfo_rate: 7.5, lfo_depth: 45.0, bright: 0.72,
        attack: 0.05, decay: 1.0, sustain: 1.0, release: 0.4, cutoff: 10_000.0, output: -6.5, ..BASE
    },
    Preset {
        name: "Zap Bass",
        twist_env: 120.0, twist_decay: 0.5, bright: 0.6, bright_env: 0.2, bright_decay: 0.8,
        attack: 0.003, decay: 0.3, sustain: 0.6, release: 0.15, voicing: Voicing::Mono, glide: 0.0,
        spread: 0.2, cutoff: 9000.0, output: 3.0, ..BASE
    },
    // Spin: held notes ring inharmonic.
    Preset {
        name: "Beating Bells",
        twist_env: 30.0, twist_decay: 0.2, spin: 3.0, bright: 0.85, bright_env: 0.3, bright_decay: 1.5,
        attack: 0.002, decay: 3.5, sustain: 0.0, release: 3.0, spread: 0.9, output: -13.0, ..BASE
    },
    Preset {
        name: "Bent Lead",
        twist_env: 0.0, twist_vel: 60.0, twist_decay: 0.25, spin: -4.5, bright: 0.8,
        attack: 0.01, decay: 0.8, sustain: 0.7, release: 0.3, voicing: Voicing::Legato, glide: 0.08,
        spread: 0.3, cutoff: 12_000.0, reso: 0.15, output: 2.0, ..BASE
    },
    Preset {
        name: "Spin Pad",
        twist: 20.0, twist_env: 0.0, spin: 1.2, lfo_rate: 0.07, lfo_depth: 25.0, bright: 0.62,
        attack: 1.5, decay: 2.0, sustain: 0.9, release: 3.0, spread: 0.85, cutoff: 9000.0, output: -3.0, ..BASE
    },
    Preset {
        name: "Deep Drone",
        twist: 10.0, twist_env: 0.0, spin: 0.4, lfo_rate: 0.04, lfo_depth: 60.0, bright: 0.45,
        attack: 3.0, decay: 3.0, sustain: 1.0, release: 4.0, spread: 0.8, cutoff: 2500.0, reso: 0.2, output: -2.0, ..BASE
    },
    // Twist envelopes and velocity.
    Preset {
        name: "Glass Unwind",
        twist_env: -100.0, twist_decay: 1.0, bright: 0.9, bright_env: -0.3, bright_decay: 2.0,
        attack: 0.01, decay: 4.0, sustain: 0.3, release: 2.0, spread: 0.9, output: -5.0, ..BASE
    },
    Preset {
        name: "Coil Keys",
        twist_env: 0.0, twist_vel: 90.0, twist_decay: 0.3, bright: 0.5, bright_env: 0.4, bright_vel: 0.4,
        bright_decay: 0.9, attack: 0.002, decay: 2.5, sustain: 0.2, release: 0.6, spread: 0.5, output: -5.0, ..BASE
    },
    Preset {
        name: "Velocity Zap",
        twist_env: 0.0, twist_vel: 170.0, twist_decay: 0.09, bright: 0.7, bright_vel: 0.3,
        attack: 0.001, decay: 0.4, sustain: 0.0, release: 0.2, spread: 0.4, ..BASE
    },
    Preset {
        name: "Wobble",
        twist: 30.0, twist_env: 0.0, lfo_rate: 4.5, lfo_depth: 25.0, bright: 0.7,
        attack: 0.01, decay: 0.5, sustain: 0.9, release: 0.3, voicing: Voicing::Mono, glide: 0.05,
        cutoff: 7000.0, reso: 0.3, output: 2.0, ..BASE
    },
    Preset {
        name: "Wheel Smear",
        twist_env: 0.0, twist_wheel: 180.0, lfo_rate: 0.5, lfo_depth: 8.0, bright: 0.66,
        attack: 0.4, decay: 1.0, sustain: 1.0, release: 1.5, spread: 0.7, output: -4.5, ..BASE
    },
    Preset {
        name: "Clean Saw",
        twist_env: 0.0, twist_wheel: 40.0, bright: 0.78, bright_vel: 0.0,
        attack: 0.003, decay: 0.5, sustain: 0.9, release: 0.2, spread: 0.0, output: -4.0, ..BASE
    },
    // Timbre (coil#7–#10): series, stretch, ripple.
    Preset {
        name: "Hollow Thirds",
        series: SeriesChoice::NoThirds, twist: 25.0, twist_env: 0.0, lfo_rate: 0.15, lfo_depth: 30.0, bright: 0.7,
        attack: 0.3, decay: 1.0, sustain: 0.9, release: 1.0, spread: 0.6, output: -5.0, ..BASE
    },
    Preset {
        name: "Mobius Reed",
        series: SeriesChoice::Mobius, twist_env: 35.0, twist_decay: 0.3, bright: 0.72, bright_vel: 0.3,
        attack: 0.03, decay: 0.8, sustain: 0.8, release: 0.3, voicing: Voicing::Legato, glide: 0.06,
        cutoff: 9000.0, output: 0.0, ..BASE
    },
    Preset {
        name: "Dull Metal",
        stretch: -0.85, twist_env: 50.0, twist_decay: 0.25, bright: 0.7, bright_env: 0.3, bright_decay: 0.8,
        attack: 0.001, decay: 1.8, sustain: 0.0, release: 1.0, spread: 0.6, output: -7.0, ..BASE
    },
    Preset {
        name: "Gamelan",
        stretch: 0.8, twist_env: 30.0, twist_decay: 0.4, bright: 0.62, bright_env: 0.4, bright_decay: 1.2,
        attack: 0.001, decay: 3.0, sustain: 0.0, release: 2.5, spread: 0.8, output: -5.0, ..BASE
    },
    Preset {
        name: "Talking Coil",
        ripple: 0.9, ripple_density: 9.0, ripple_rate: 0.18, bright: 0.85, twist: 15.0, twist_env: 0.0,
        lfo_rate: 0.22, lfo_depth: 20.0, attack: 0.05, decay: 1.0, sustain: 0.9, release: 0.5, output: -11.5, ..BASE
    },
    Preset {
        name: "Fixed Vowel",
        ripple: 0.85, ripple_density: 6.0, ripple_rate: 0.0, bright: 0.82, twist_env: 25.0, twist_decay: 0.5,
        attack: 0.02, decay: 0.8, sustain: 0.85, release: 0.4, voicing: Voicing::Mono, glide: 0.05, output: 0.0, ..BASE
    },
    Preset {
        name: "Mobius Phaser",
        series: SeriesChoice::Mobius, ripple: 0.7, ripple_density: 14.0, ripple_rate: 0.6, bright: 0.8,
        twist_env: 0.0, attack: 0.4, decay: 1.0, sustain: 1.0, release: 1.5, spread: 0.85, output: -6.0, ..BASE
    },
    Preset {
        name: "Bent Bells",
        stretch: 0.55, spin: 1.5, series: SeriesChoice::NoThirds, twist_env: 40.0, twist_decay: 0.3, bright: 0.7,
        attack: 0.001, decay: 4.0, sustain: 0.0, release: 3.0, spread: 0.9, output: -5.5, ..BASE
    },
    // Ear test 2026-12-14 (NAPKIN "COIL · presets"): the new ones starred.
    Preset {
        name: "Sub Coil",
        twist_env: 60.0, twist_decay: 0.15, bright: 0.35, bright_env: 0.3, bright_decay: 0.3,
        attack: 0.002, decay: 0.4, sustain: 0.7, release: 0.12, voicing: Voicing::Mono, glide: 0.03,
        spread: 0.0, cutoff: 1800.0, reso: 0.25, output: 5.0, ..BASE
    },
    Preset {
        name: "Squeezed Bass",
        stretch: -0.2, twist_env: 90.0, twist_decay: 0.2, bright: 0.45, bright_env: 0.4, bright_decay: 0.4,
        attack: 0.002, decay: 0.5, sustain: 0.5, release: 0.15, voicing: Voicing::Mono,
        spread: 0.1, cutoff: 5000.0, output: 5.5, ..BASE
    },
    Preset {
        name: "Music Box",
        stretch: 0.1, spin: 0.8, twist_env: 20.0, twist_decay: 0.1, bright: 0.88, bright_env: -0.3, bright_decay: 0.5,
        attack: 0.001, decay: 1.2, sustain: 0.0, release: 1.0, spread: 0.7, cutoff: 12_000.0, output: -4.8, ..BASE
    },
    Preset {
        name: "Spin Organ",
        series: SeriesChoice::NoThirds, spin: 0.3, twist: 10.0, twist_env: 0.0, bright: 0.55, bright_vel: 0.0,
        attack: 0.01, decay: 1.0, sustain: 1.0, release: 0.15, spread: 0.6, cutoff: 8000.0, output: -3.7, ..BASE
    },
    Preset {
        name: "Vowel Choir",
        ripple: 0.75, ripple_density: 7.0, ripple_rate: 0.08, spin: 0.25, twist: 20.0, twist_env: 0.0,
        lfo_rate: 0.12, lfo_depth: 20.0, bright: 0.75, attack: 1.2, decay: 2.0, sustain: 1.0, release: 2.5,
        spread: 0.9, cutoff: 7000.0, output: -6.9, ..BASE
    },
    Preset {
        name: "Twisted Strings",
        spin: 0.25, twist: 35.0, twist_env: 0.0, lfo_rate: 0.25, lfo_depth: 35.0, ripple: 0.3, ripple_density: 12.0,
        ripple_rate: 0.1, bright: 0.68, attack: 0.6, decay: 1.5, sustain: 1.0, release: 1.8, spread: 1.0,
        cutoff: 9000.0, output: -6.0, ..BASE
    },
    Preset {
        name: "Wide Swell",
        twist_env: -80.0, twist_decay: 3.0, bright: 0.7, bright_env: -0.4, bright_decay: 3.0,
        attack: 2.0, decay: 2.0, sustain: 1.0, release: 3.0, spread: 1.0, cutoff: 10_000.0, output: -0.9, ..BASE
    },
    Preset {
        name: "Stretch Lead",
        stretch: 0.3, spin: -1.0, twist_env: 50.0, twist_decay: 0.3, bright: 0.78,
        attack: 0.01, decay: 0.8, sustain: 0.75, release: 0.3, voicing: Voicing::Mono, glide: 0.04,
        spread: 0.4, cutoff: 11_000.0, output: 2.0, ..BASE
    },
    // Release round (NAPKIN "COIL · presets" round 4, 2026-12-20).
    Preset {
        name: "Kalimba",
        series: SeriesChoice::NoThirds, stretch: 0.18, twist_env: 25.0, twist_decay: 0.08, bright: 0.55,
        bright_env: 0.4, bright_decay: 0.15, attack: 0.001, decay: 0.9, sustain: 0.0, release: 0.6, spread: 0.3, ..BASE
    },
    Preset {
        name: "Squelch Bass",
        twist_env: 120.0, twist_decay: 0.12, bright: 0.7, bright_env: 0.5, bright_decay: 0.15, attack: 0.002,
        decay: 0.3, sustain: 0.5, release: 0.08, voicing: Voicing::Mono, glide: 0.05, spread: 0.0, cutoff: 1_100.0,
        reso: 0.6, output: -1.0, ..BASE
    },
];

/// Presets that use the effects (ear test round 3, 2026-12-16), moved into the rack on
/// 2026-12-17: each old effect became its rack effect, with the old values
/// where the rack effect has the same knob. Old DRIVE ("Warm Edge") is DIODE SI·GE at 47 nF;
/// old CHORUS's AGE
/// moved DEPTH, WIDTH and AGE together; old DELAY (Hi-Fi Tape) is DELAY TAPE, tone open.
/// OUTPUT moved by the level change on Georgia on My Mind (examples/levels.rs, song peak and
/// line RMS against 0.0.9). Since 0.0.11 OUTPUT comes before the rack: DIODE's DRIVE moved
/// by minus the preset's OUTPUT, so the diodes are hit as hard as before.
const WITH_FX: [Preset; 9] = [
    Preset { name: "Driven Sub", output: 6.0, fx: rack(&[slot(fx::DIODE, 4, [12., 47., 0., 10.], 100.)]), ..SOUNDS[24] },
    Preset { name: "Mobius Pad", output: -3.4, fx: rack(&[slot(fx::MOBIUS, 0, [0.1, 90., 30., 100.], 100.)]), ..SOUNDS[8] },
    Preset { name: "Worn Drone", output: -2.8, fx: rack(&[
        slot(fx::TAPE, 0, [90., 50., 9_000., 10.], 100.),
        slot(fx::MOBIUS, 0, [0.05, 100., 40., 100.], 100.),
    ]), ..SOUNDS[9] },
    Preset { name: "Space Choir", output: -7.1, fx: rack(&[
        slot(fx::CHORUS, 0, [0.6, 31., 90., 55.], 26.25),
        slot(fx::DELAY, 0, [11., 60., 16_000., 50.], 35.),
    ]), ..SOUNDS[28] },
    // Release round (2026-12-20).
    Preset { name: "Fuzz Lead", fx: rack(&[
        slot(fx::DIODE, 2, [20., 47., 10., 30.], 100.),
        slot(fx::DELAY, 0, [6., 35., 4_000., 60.], 22.),
    ]), output: 2.5, ..SOUNDS[31] },
    Preset { name: "Reverse Swell", fx: rack(&[
        slot(fx::DELAY, 3, [9., 40., 8_000., 80.], 35.),
        slot(fx::REVERB, 1, [5.0, 30., 7_000., 0.], 28.),
    ]), ..SOUNDS[30] },
    Preset { name: "Hot Organ", fx: rack(&[
        slot(fx::DIODE, 1, [10., 22., 0., 20.], 100.),
        slot(fx::CHORUS, 1, [5.5, 45., 80., 40.], 50.),
    ]), output: -4.2, ..SOUNDS[27] },
    Preset { name: "Chorus Strings", fx: rack(&[
        slot(fx::CHORUS, 0, [0.35, 70., 90., 30.], 45.),
        slot(fx::REVERB, 1, [3.0, 30., 6_500., 0.], 20.),
    ]), output: -6.8, ..SOUNDS[29] },
    Preset { name: "Moving Drone", fx: rack(&[
        slot(fx::TAPE, 0, [60., 25., 8_000., 15.], 100.),
        slot(fx::REVERB, 6, [12.0, 80., 6_000., 0.], 40.),
    ]), output: -1.8, ..SOUNDS[9] },
];

const fn join<const A: usize, const B: usize, const C: usize>(a: [Preset; A], b: [Preset; B]) -> [Preset; C] {
    assert!(A + B == C);
    let mut out = [BASE; C];
    let mut i = 0;
    while i < A {
        out[i] = a[i];
        i += 1;
    }
    while i < C {
        out[i] = b[i - A];
        i += 1;
    }
    out
}

pub const FACTORY: [Preset; 43] = join(SOUNDS, WITH_FX);

/// The engine's settings for these values.
pub fn settings(p: &Preset, mts: bool) -> Settings {
    Settings {
        twist: p.twist,
        twist_env: p.twist_env,
        twist_decay: p.twist_decay,
        twist_vel: p.twist_vel,
        twist_wheel: p.twist_wheel,
        spin: p.spin,
        lfo_rate: p.lfo_rate,
        lfo_depth: p.lfo_depth,
        bright: crate::sigma(p.bright),
        bright_env: p.bright_env * 2.0,
        bright_decay: p.bright_decay,
        bright_vel: p.bright_vel * 1.5,
        attack: p.attack,
        decay: p.decay,
        sustain: p.sustain,
        release: p.release,
        mode: match p.voicing {
            Voicing::Poly => Mode::Poly,
            Voicing::Mono => Mode::Mono,
            Voicing::Legato => Mode::Legato,
        },
        glide: p.glide,
        spread: p.spread,
        cutoff: p.cutoff,
        reso: p.reso,
        series: match p.series {
            SeriesChoice::All => Series::All,
            SeriesChoice::NoThirds => Series::NoThirds,
            SeriesChoice::Mobius => Series::Mobius,
        },
        stretch: p.stretch,
        ripple: p.ripple,
        ripple_density: p.ripple_density,
        ripple_rate: p.ripple_rate,
        mts,
    }
}

/// Sets every parameter of `preset`, as one host gesture per parameter.
pub fn apply(setter: &ParamSetter, params: &CoilParams, preset: &Preset) {
    apply_named(setter, params, preset, preset.name);
}

/// What the editor loads (a preset, or RANDOM): with LOCK EFFECTS on, the rack stays as it is.
pub fn load(setter: &ParamSetter, params: &CoilParams, preset: &Preset, name: &str) {
    if params.fx_lock.value() {
        apply_named(setter, params, &with_fx_of(*preset, &capture(params)), name);
    } else {
        apply_named(setter, params, preset, name);
    }
}

/// A user's preset: a name and the same values.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub name: String,
    pub values: Preset,
}

fn set<P: Param>(setter: &ParamSetter, p: &P, v: P::Plain) {
    setter.begin_set_parameter(p);
    setter.set_parameter(p, v);
    setter.end_set_parameter(p);
}

/// Every float knob with its preset field, for apply/capture/JSON alike.
macro_rules! each_float {
    ($m:ident) => {
        $m!(twist, "twist");
        $m!(twist_env, "twist_env");
        $m!(twist_decay, "twist_decay");
        $m!(twist_vel, "twist_vel");
        $m!(twist_wheel, "twist_wheel");
        $m!(spin, "spin");
        $m!(lfo_rate, "lfo_rate");
        $m!(lfo_depth, "lfo_depth");
        $m!(bright, "bright");
        $m!(bright_env, "bright_env");
        $m!(bright_decay, "bright_decay");
        $m!(bright_vel, "bright_vel");
        $m!(attack, "attack");
        $m!(decay, "decay");
        $m!(sustain, "sustain");
        $m!(release, "release");
        $m!(glide, "glide");
        $m!(spread, "spread");
        $m!(cutoff, "cutoff");
        $m!(reso, "reso");
        $m!(stretch, "stretch");
        $m!(ripple, "ripple");
        $m!(ripple_density, "ripple_density");
        $m!(ripple_rate, "ripple_rate");
        $m!(output, "output");
    };
}

/// Sets every parameter of `preset` and remembers `name` as the current preset.
pub fn apply_named(setter: &ParamSetter, params: &CoilParams, preset: &Preset, name: &str) {
    macro_rules! go {
        ($f:ident, $k:literal) => {
            set(setter, &params.$f, preset.$f)
        };
    }
    each_float!(go);
    set(setter, &params.voicing, preset.voicing);
    set(setter, &params.series, preset.series);
    for (sp, sl) in params.slots.iter().zip(&preset.fx.slots) {
        set_slot(setter, sp, sl);
    }
    if let Ok(mut current) = params.preset.write() {
        *current = name.to_owned();
    }
}

/// Puts `sl` into a slot's parameters (an empty slot keeps its old knobs, unheard).
pub fn set_slot(setter: &ParamSetter, sp: &SlotParams, sl: &SlotSetting) {
    set(setter, &sp.fx, sl.kind.map(|k| k as i32 + 1).unwrap_or(0));
    if let Some(k) = sl.kind {
        let spec = &fx::SPECS[k];
        set(setter, &sp.on, sl.s.on);
        set(setter, &sp.mode, sl.s.mode as i32);
        for j in 0..fx::KNOBS {
            let p = sp.knob(j);
            setter.begin_set_parameter(p);
            setter.set_parameter_normalized(p, crate::knob_norm(&spec.knobs[j], sl.s.k[j]));
            setter.end_set_parameter(p);
        }
        set(setter, &sp.mix, sl.s.mix);
    }
}

/// The knobs as they are now.
pub fn capture(params: &CoilParams) -> Preset {
    let mut p = Preset {
        name: "",
        voicing: params.voicing.value(),
        series: params.series.value(),
        fx: params.fx_settings(),
        ..BASE
    };
    macro_rules! go {
        ($f:ident, $k:literal) => {
            p.$f = params.$f.value()
        };
    }
    each_float!(go);
    p
}

/// `p` with the rack taken from `from` (LOCK EFFECTS).
pub fn with_fx_of(p: Preset, from: &Preset) -> Preset {
    let mut out = *from;
    macro_rules! go {
        ($f:ident, $k:literal) => {
            out.$f = p.$f
        };
    }
    each_float!(go);
    Preset { name: p.name, voicing: p.voicing, series: p.series, ..out }
}

const EXTENSION: &str = "json";
/// Larger files are not presets.
const MAX_FILE: u64 = 64 * 1024;

fn voicing_id(v: Voicing) -> &'static str {
    match v {
        Voicing::Poly => "poly",
        Voicing::Mono => "mono",
        Voicing::Legato => "legato",
    }
}

fn series_id(v: SeriesChoice) -> &'static str {
    match v {
        SeriesChoice::All => "all",
        SeriesChoice::NoThirds => "no_thirds",
        SeriesChoice::Mobius => "mobius",
    }
}

pub fn to_json(name: &str, p: &Preset) -> String {
    let mut m = serde_json::Map::new();
    m.insert("plugin".into(), "COIL".into());
    m.insert("name".into(), name.into());
    m.insert("voicing".into(), voicing_id(p.voicing).into());
    m.insert("series".into(), series_id(p.series).into());
    macro_rules! go {
        ($f:ident, $k:literal) => {
            m.insert($k.into(), serde_json::json!(p.$f))
        };
    }
    each_float!(go);
    m.insert("rack".into(), rack_json(&p.fx));
    serde_json::to_string_pretty(&serde_json::Value::Object(m)).unwrap_or_default()
}

/// Each knob's range, for clamping what a file says.
fn range(key: &str) -> (f32, f32) {
    match key {
        "twist" | "twist_vel" | "twist_wheel" | "lfo_depth" => (0.0, 200.0),
        "twist_env" => (-200.0, 200.0),
        "twist_decay" | "bright_decay" => (0.02, 10.0),
        "spin" => (-10.0, 10.0),
        "stretch" => (-1.0, 1.0),
        "ripple_density" => (2.0, 20.0),
        "ripple_rate" => (0.0, 5.0),
        "lfo_rate" => (0.02, 20.0),
        "bright_env" => (-1.0, 1.0),
        "attack" => (0.001, 5.0),
        "decay" | "release" => (0.01, 10.0),
        "glide" => (0.0, 2.0),
        "cutoff" => (40.0, 20_000.0),
        "output" => (-24.0, 12.0),
        _ => (0.0, 1.0),
    }
}

/// Reads a preset file; values missing fall back to the first preset's, all clamped to the knobs' ranges.
pub fn from_json(text: &str) -> Option<Saved> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let name = v.get("name")?.as_str()?.trim().to_owned();
    if name.is_empty() {
        return None;
    }
    let init = FACTORY[0];
    let mut p = Preset { name: "", ..init };
    p.voicing = match v.get("voicing").and_then(|c| c.as_str()) {
        Some("mono") => Voicing::Mono,
        Some("legato") => Voicing::Legato,
        _ => Voicing::Poly,
    };
    p.series = match v.get("series").and_then(|c| c.as_str()) {
        Some("no_thirds") => SeriesChoice::NoThirds,
        Some("mobius") => SeriesChoice::Mobius,
        _ => SeriesChoice::All,
    };
    macro_rules! go {
        ($f:ident, $k:literal) => {{
            let (lo, hi) = range($k);
            p.$f = v.get($k).and_then(|x| x.as_f64()).map(|x| x as f32).filter(|x| x.is_finite()).unwrap_or(init.$f).clamp(lo, hi);
        }};
    }
    each_float!(go);
    p.fx = match v.get("rack") {
        Some(r) => rack_from_json(r),
        // Saved by 0.0.7–0.0.9: the six fixed effects, moved into the rack.
        None => old_effects(&v),
    };
    Some(Saved { name, values: p })
}

/// The rack as JSON: five entries, null for an empty slot. Effects and modes by name.
fn rack_json(r: &FxSettings) -> serde_json::Value {
    serde_json::Value::Array(
        r.slots
            .iter()
            .map(|sl| match sl.kind {
                None => serde_json::Value::Null,
                Some(k) => {
                    let sp = &fx::SPECS[k];
                    let mut m = serde_json::Map::new();
                    m.insert("effect".into(), sp.name.into());
                    m.insert("on".into(), sl.s.on.into());
                    m.insert("mode".into(), sp.modes[sl.s.mode.min(sp.modes.len() - 1)].into());
                    for j in 0..fx::KNOBS {
                        m.insert(sp.knobs[j].name.to_lowercase(), serde_json::json!(sl.s.k[j]));
                    }
                    m.insert("mix".into(), serde_json::json!(sl.s.mix));
                    serde_json::Value::Object(m)
                }
            })
            .collect(),
    )
}

/// Reads a rack: unknown effects leave their slot empty, missing values are the effect's
/// defaults, every value is clamped to its knob, an effect a second time is dropped.
fn rack_from_json(v: &serde_json::Value) -> FxSettings {
    let mut out = fx::EMPTY;
    let Some(list) = v.as_array() else { return out };
    for (i, e) in list.iter().take(fx::SLOTS).enumerate() {
        let Some(name) = e.get("effect").and_then(|x| x.as_str()) else { continue };
        let Some(k) = fx::SPECS.iter().position(|s| s.name.eq_ignore_ascii_case(name)) else { continue };
        if out.slots.iter().any(|s| s.kind == Some(k)) {
            continue;
        }
        let sp = &fx::SPECS[k];
        let mut s = fx::defaults(k);
        let num = |key: &str| e.get(key).and_then(|x| x.as_f64()).map(|x| x as f32).filter(|x| x.is_finite());
        s.on = e.get("on").and_then(|x| x.as_bool()).unwrap_or(true);
        if let Some(m) = e.get("mode").and_then(|x| x.as_str()).and_then(|m| sp.modes.iter().position(|n| n.eq_ignore_ascii_case(m))) {
            s.mode = m;
        }
        for j in 0..fx::KNOBS {
            let kn = &sp.knobs[j];
            s.k[j] = num(&kn.name.to_lowercase()).unwrap_or(kn.def).clamp(kn.min, kn.max);
        }
        s.mix = num("mix").unwrap_or(sp.mix).clamp(0., 100.);
        out.slots[i] = SlotSetting { kind: Some(k), s };
    }
    out
}

/// A preset file from COIL 0.0.7–0.0.9 (six fixed effects in an order): each effect that was on
/// goes into the rack in its place, as the factory presets were moved (see WITH_FX). Effects the
/// rack does not have are left out.
fn old_effects(v: &serde_json::Value) -> FxSettings {
    let f = |k: &str, d: f32| v.get(k).and_then(|x| x.as_f64()).map(|x| x as f32).filter(|x| x.is_finite()).unwrap_or(d);
    let on = |k: &str| v.get(k).and_then(|x| x.as_bool()).unwrap_or(false);
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let code = v.get("fx_order").and_then(|x| x.as_i64()).unwrap_or(0).clamp(0, 719) as usize;
    // The old order code (Lehmer, 6 effects: DRIVE CRUSH TAPE CHORUS PHASER DELAY).
    let mut left = vec![0usize, 1, 2, 3, 4, 5];
    let mut order = Vec::new();
    let mut c = code;
    for f_ in [120, 24, 6, 2, 1, 1] {
        let k = (c / f_).min(left.len() - 1);
        c %= f_;
        order.push(left.remove(k));
    }
    let mut slots = Vec::new();
    for e in order {
        let s = match e {
            0 if on("drive_on") => slot(fx::DIODE, 4, [f("drive", 0.35) * 30., 47., 0., 10.], f("drive_mix", 1.) * 100.),
            2 if on("tape_on") => slot(fx::TAPE, 0, [f("tape_wow", 0.35) * 100., f("tape_flutter", 0.2) * 100., 9_000., 10.], f("tape_mix", 1.) * 100.),
            3 if on("chorus_on") => {
                let a = f("chorus_depth", 0.4).clamp(0., 1.);
                slot(fx::CHORUS, 0, [f("chorus_rate", 0.6).clamp(0.03, 8.), lerp(20., 42., a), lerp(100., 80., a), lerp(10., 100., a)], f("chorus_mix", 0.5) * lerp(50., 55., a))
            }
            4 if on("phase_on") => {
                let (rate, depth, fb) = (f("phase_rate", 0.3), f("phase_depth", 0.6), f("phase_feedback", 0.3));
                // Only MÖBIUS is in the rack.
                match v.get("phase_mode").and_then(|x| x.as_str()) {
                    Some("mobius") => slot(fx::MOBIUS, 0, [rate.clamp(0.02, 5.), depth * 100., fb * 100., 100.], 100.),
                    _ => continue,
                }
            }
            5 if on("delay_on") => {
                // Old note values (1/32 … 1/1) by length; FREE times as the nearest note at 120 BPM.
                let beats = if v.get("delay_sync").and_then(|x| x.as_bool()).unwrap_or(true) {
                    const OLD: [f32; 13] = [0.125, 1. / 6., 0.25, 0.375, 1. / 3., 0.5, 0.75, 2. / 3., 1., 1.5, 2., 3., 4.];
                    OLD[(f("delay_div", 6.).max(0.) as usize).min(12)]
                } else {
                    f("delay_time", 0.375) * 2.
                };
                let note = (0..fx::NOTES.len()).min_by(|&a, &b| (fx::NOTES[a].1 - beats).abs().total_cmp(&(fx::NOTES[b].1 - beats).abs())).unwrap_or(6);
                let dub = v.get("delay_dub").and_then(|x| x.as_bool()).unwrap_or(false);
                slot(fx::DELAY, if dub { 2 } else { 0 }, [note as f32, f("delay_feedback", 0.45) * 100., 16_000., 50.], f("delay_mix", 0.3) * 100.)
            }
            _ => continue,
        };
        slots.push(s);
    }
    let mut out = rack(&slots);
    // Clamp as a file read would.
    for sl in out.slots.iter_mut() {
        if let Some(k) = sl.kind {
            for j in 0..fx::KNOBS {
                let kn = &fx::SPECS[k].knobs[j];
                sl.s.k[j] = sl.s.k[j].clamp(kn.min, kn.max);
            }
            sl.s.mix = sl.s.mix.clamp(0., 100.);
        }
    }
    out
}

/// A name with no path characters or control characters, at most 40 characters.
pub fn clean_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .take(40)
        .collect();
    cleaned.trim().trim_matches('.').trim().to_owned()
}

/// Saved in the first, read from all (see `folders`).
fn user_folders() -> Vec<PathBuf> {
    if cfg!(target_os = "macos") {
        env_path("HOME").map_or(Vec::new(), |h| folders::mac(&h, "Library/Audio/Presets/SpaceKidLabs/COIL"))
    } else if cfg!(target_os = "windows") {
        env_path("APPDATA")
            .or_else(|| env_path("USERPROFILE").map(|u| u.join("AppData").join("Roaming")))
            .map(|a| a.join("Audio").join("Presets").join("SpaceKidLabs").join("COIL"))
            .into_iter()
            .collect()
    } else {
        folders::linux("SpaceKidLabs/COIL/Presets")
    }
}

/// The user's presets on disk, sorted by name.
pub struct Library {
    /// Saves go in the first; the others are only read.
    dirs: Vec<PathBuf>,
    pub entries: Vec<(Saved, PathBuf)>,
}

impl Library {
    pub fn user() -> Self {
        Self::at_dirs(user_folders())
    }

    pub fn at(dir: impl Into<PathBuf>) -> Self {
        Self::at_dirs(vec![dir.into()])
    }

    fn at_dirs(dirs: Vec<PathBuf>) -> Self {
        let mut lib = Self { dirs, entries: Vec::new() };
        lib.refresh();
        lib
    }

    pub fn refresh(&mut self) {
        self.entries.clear();
        for dir in &self.dirs {
            let Ok(files) = fs::read_dir(dir) else { continue };
            let newer = self.entries.len();
            for path in files.flatten().map(|f| f.path()) {
                let ok = path.extension().is_some_and(|e| e == EXTENSION)
                    && fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= MAX_FILE);
                if let Some(saved) = ok.then(|| fs::read_to_string(&path).ok().and_then(|t| from_json(&t))).flatten() {
                    if !self.entries[..newer].iter().any(|(s, _)| s.name.eq_ignore_ascii_case(&saved.name)) {
                        self.entries.push((saved, path));
                    }
                }
            }
        }
        self.entries.sort_by_key(|(s, _)| s.name.to_lowercase());
    }

    /// Saves under `name` (replacing a preset of that name) and returns the name used.
    /// Factory names are taken.
    pub fn save(&mut self, name: &str, values: &Preset) -> Option<String> {
        let name = clean_name(name);
        if name.is_empty() || FACTORY.iter().any(|f| f.name.eq_ignore_ascii_case(&name)) {
            return None;
        }
        let dir = self.dirs.first()?;
        // Its own file, if this name is saved already.
        let old = self.entries.iter().find(|(s, p)| s.name.eq_ignore_ascii_case(&name) && p.parent() == Some(dir));
        let path = old.map(|(_, p)| p.clone()).unwrap_or_else(|| {
            let mark = if cfg!(windows) && folders::windows_reserved(&name) { "_" } else { "" };
            dir.join(format!("{mark}{name}.{EXTENSION}"))
        });
        folders::write_whole(&path, &to_json(&name, values)).ok()?;
        self.refresh();
        Some(name)
    }

    /// Deletes the preset's file, also an older one of that name in another folder, which would show
    /// up again. Returns whether it went.
    pub fn delete(&mut self, name: &str) -> bool {
        let mut gone = false;
        while let Some((_, path)) = self.entries.iter().find(|(s, _)| s.name.eq_ignore_ascii_case(name)) {
            gone = fs::remove_file(path).is_ok();
            self.refresh();
            if !gone {
                break;
            }
        }
        gone
    }
}

/// A random but playable setting, from `r` (0..1 values).
pub fn random(mut r: impl FnMut() -> f32, name: &'static str) -> Preset {
    let pick = |x: f32, lo: f32, hi: f32| lo + (hi - lo) * x;
    let exp = |x: f32, lo: f32, hi: f32| lo * (hi / lo).powf(x);
    let plucky = r() < 0.4;
    Preset {
        name,
        twist: if r() < 0.5 { 0.0 } else { pick(r(), 0.0, 80.0) },
        twist_env: pick(r(), -120.0, 150.0),
        twist_decay: exp(r(), 0.08, 3.0),
        twist_vel: if r() < 0.5 { 0.0 } else { pick(r(), 0.0, 120.0) },
        twist_wheel: 80.0,
        spin: if r() < 0.6 { 0.0 } else { pick(r(), -5.0, 5.0) },
        lfo_rate: exp(r(), 0.05, 6.0),
        lfo_depth: if r() < 0.4 { 0.0 } else { pick(r(), 5.0, 60.0) },
        bright: pick(r(), 0.35, 0.9),
        bright_env: pick(r(), -0.3, 0.6),
        bright_decay: exp(r(), 0.2, 3.0),
        bright_vel: pick(r(), 0.0, 0.5),
        attack: if plucky { 0.002 } else { exp(r(), 0.002, 1.5) },
        decay: exp(r(), 0.2, 3.0),
        sustain: if plucky { 0.0 } else { pick(r(), 0.4, 1.0) },
        release: exp(r(), 0.1, 2.5),
        voicing: Voicing::Poly,
        glide: 0.0,
        spread: pick(r(), 0.2, 0.9),
        cutoff: exp(r(), 3000.0, 18_000.0),
        reso: pick(r(), 0.0, 0.3),
        series: match (r() * 3.0) as u32 {
            0 => SeriesChoice::All,
            1 => SeriesChoice::NoThirds,
            _ => SeriesChoice::Mobius,
        },
        stretch: if r() < 0.5 { 0.0 } else { pick(r(), -1.0, 1.0) },
        ripple: if r() < 0.5 { 0.0 } else { pick(r(), 0.3, 0.9) },
        ripple_density: pick(r(), 4.0, 16.0),
        ripple_rate: if r() < 0.3 { 0.0 } else { exp(r(), 0.05, 1.5) },
        output: -4.0,
        fx: random_rack(&mut r),
        ..BASE
    }
}

/// A random rack for RANDOM: none to three effects in a sensible order (drive and tone shaping
/// first, then movement, then echoes and space), knobs near their defaults so it stays playable.
pub fn random_rack(mut r: impl FnMut() -> f32) -> FxSettings {
    // Each effect's place in the chain.
    const RANK: [(usize, u8); 6] = [(fx::DIODE, 0), (fx::MOBIUS, 3), (fx::TAPE, 3), (fx::CHORUS, 4), (fx::DELAY, 5), (fx::REVERB, 6)];
    let x = r();
    let n = if x < 0.3 { 0 } else if x < 0.65 { 1 } else if x < 0.9 { 2 } else { 3 };
    let mut pool: Vec<(usize, u8)> = RANK.to_vec();
    let mut picked: Vec<(usize, u8)> = Vec::new();
    for _ in 0..n {
        let i = ((r() * pool.len() as f32) as usize).min(pool.len() - 1);
        picked.push(pool.remove(i));
    }
    picked.sort_by_key(|e| e.1);
    let mut slots = Vec::new();
    for (k, _) in picked {
        let sp = &fx::SPECS[k];
        let mut s = fx::defaults(k);
        s.mode = ((r() * sp.modes.len() as f32) as usize).min(sp.modes.len() - 1);
        for j in 0..fx::KNOBS {
            let kn = &sp.knobs[j];
            let norm = (crate::knob_norm(kn, kn.def) + (r() - 0.5) * 0.5).clamp(0., 1.);
            s.k[j] = crate::knob_plain(kn, norm);
        }
        match k {
            // Fuzz from a little to a lot, never the top.
            fx::DIODE => s.k[0] = 4. + 16. * r(),
            fx::DELAY => s.mix = 15. + 25. * r(),
            fx::REVERB => s.mix = 12. + 28. * r(),
            _ => {}
        }
        slots.push(fx::SlotSetting { kind: Some(k), s });
    }
    rack(&slots)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_preset_survives_json() {
        for p in FACTORY {
            let back = from_json(&to_json("Mine", &p)).unwrap();
            assert_eq!(back.name, "Mine");
            assert_eq!(back.values, Preset { name: "", ..p });
        }
    }

    #[test]
    fn the_rack_survives_json() {
        let p = Preset {
            name: "",
            fx: rack(&[
                slot(fx::DIODE, 3, [12., 30., 10., 0.], 80.),
                slot(fx::MOBIUS, 0, [0.4, 50., 20., 0.], 60.),
                fx::SlotSetting { kind: Some(fx::REVERB), s: fx::Setting { on: false, ..fx::defaults(fx::REVERB) } },
            ]),
            ..FACTORY[5]
        };
        let mut p = p;
        p.fx.slots[4] = slot(fx::DELAY, 2, [3., 30., 4_000., 20.], 40.);
        assert_eq!(from_json(&to_json("Fx", &p)).unwrap().values, p);
        // Presets saved before the effects load with an empty rack.
        let old = from_json(r#"{"name":"old","twist":10}"#).unwrap().values;
        assert_eq!(old.fx, fx::EMPTY);
    }

    #[test]
    fn old_effect_files_move_into_the_rack() {
        // 0.0.9's Space Choir as a file: CHORUS then DELAY (order 0), the rest off.
        let old = r#"{"name":"o","chorus_on":true,"chorus_depth":0.5,"chorus_mix":0.5,"chorus_rate":0.6,
            "delay_on":true,"delay_div":10,"delay_feedback":0.6,"delay_mix":0.35,"delay_sync":true,"fx_order":0}"#;
        let p = from_json(old).unwrap().values;
        let want = FACTORY.iter().find(|f| f.name == "Space Choir").unwrap().fx;
        for (a, b) in p.fx.slots.iter().zip(&want.slots) {
            assert_eq!((a.kind, a.s.mode, a.s.on), (b.kind, b.s.mode, b.s.on));
            for (x, y) in a.s.k.iter().chain([&a.s.mix]).zip(b.s.k.iter().chain([&b.s.mix])) {
                assert!((x - y).abs() < 1e-3, "{x} vs {y}");
            }
        }
        // An order: DELAY first (code 600 = DELAY, DRIVE, CRUSH, TAPE, CHORUS, PHASER), Möbius.
        let old = r#"{"name":"o","delay_on":true,"phase_on":true,"phase_mode":"mobius","fx_order":600}"#;
        let p = from_json(old).unwrap().values;
        assert_eq!(p.fx.slots[0].kind, Some(fx::DELAY));
        assert_eq!(p.fx.slots[1].kind, Some(fx::MOBIUS));
        assert_eq!(p.fx.slots[2].kind, None);
    }

    #[test]
    fn a_bad_rack_is_cleaned() {
        let p = from_json(r#"{"name":"x","rack":[{"effect":"chorus","mix":900},{"effect":"CHORUS"},{"effect":"nope"},null,{"effect":"DELAY","time":99}]}"#).unwrap().values;
        assert_eq!(p.fx.slots[0].kind, Some(fx::CHORUS));
        assert_eq!(p.fx.slots[0].s.mix, 100.);
        assert_eq!(p.fx.slots[1].kind, None, "an effect only once");
        assert_eq!(p.fx.slots[2].kind, None);
        assert_eq!(p.fx.slots[4].s.k[0], 13.);
    }

    #[test]
    fn random_racks_are_clean() {
        let mut x = 12345u32;
        let mut r = move || {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x as f32 / u32::MAX as f32
        };
        let mut seen = [false; fx::N];
        for _ in 0..500 {
            let rk = random_rack(&mut r);
            let (order, n) = rk.order();
            assert!(n <= 3);
            assert_eq!(rk.slots.iter().filter(|s| s.kind.is_some()).count(), n, "no effect twice");
            for &k in &order[..n] {
                seen[k] = true;
            }
            // Survives a file (every value in range).
            let p = Preset { name: "", fx: rk, ..FACTORY[0] };
            assert_eq!(from_json(&to_json("r", &p)).unwrap().values.fx, rk);
        }
        assert_eq!(seen.iter().filter(|&&s| s).count(), fx::N, "every effect comes up");
    }

    #[test]
    fn bad_values_are_clamped_and_bad_names_refused() {
        let s = from_json(r#"{"name":"x","twist":999,"spin":-50,"voicing":"legato"}"#).unwrap();
        assert_eq!((s.values.twist, s.values.spin, s.values.voicing), (200.0, -10.0, Voicing::Legato));
        assert!(from_json(r#"{"name":"  "}"#).is_none());
        assert_eq!(clean_name("../a/b:c "), "abc");
    }

    #[test]
    fn factory_values_are_in_range() {
        for p in FACTORY {
            let back = from_json(&to_json(p.name, &p)).unwrap().values;
            assert_eq!(back, Preset { name: "", ..p }, "{} has a value out of range", p.name);
        }
    }

    #[test]
    fn save_list_replace_delete() {
        let dir = std::env::temp_dir().join(format!("coil-presets-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut lib = Library::at(&dir);
        assert!(lib.entries.is_empty());
        assert_eq!(lib.save("Mine", &FACTORY[3]).as_deref(), Some("Mine"));
        assert_eq!(lib.save("Zap Bass", &FACTORY[3]), None, "factory names are taken");
        lib.save("mine", &FACTORY[4]);
        assert_eq!(lib.entries.len(), 1, "same name replaces");
        assert_eq!(lib.entries[0].0.values.twist, FACTORY[4].twist);
        assert!(lib.delete("mine"));
        assert!(lib.entries.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    /// Saved from inside a sandbox by an older version: it shows, and saving or deleting it works.
    #[test]
    fn presets_in_an_old_folder_still_show() {
        let dir = std::env::temp_dir().join(format!("coil-old-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let (new, old) = (dir.join("new"), dir.join("old"));
        Library::at(&old).save("Before", &FACTORY[3]).unwrap();
        Library::at(&old).save("Both", &FACTORY[3]).unwrap();
        let mut l = Library::at_dirs(vec![new.clone(), old.clone()]);
        l.save("Both", &FACTORY[4]).unwrap();
        let found: Vec<_> = l.entries.iter().map(|(s, p)| (s.name.as_str(), p.parent().unwrap())).collect();
        assert_eq!(found, [("Before", old.as_path()), ("Both", new.as_path())]);
        assert!(l.delete("Both"));
        assert_eq!(l.entries.len(), 1, "the older one doesn't come back");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_failed_save_keeps_the_old_preset() {
        let dir = std::env::temp_dir().join(format!("coil-failed-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut l = Library::at(&dir);
        l.save("Mine", &FACTORY[3]).unwrap();
        // The new file can't be written: a folder is in its place.
        fs::create_dir(dir.join("Mine.partial")).unwrap();
        assert_eq!(l.save("Mine", &FACTORY[4]), None);
        l.refresh();
        assert_eq!(l.entries[0].0.values.twist, FACTORY[3].twist);
        fs::remove_dir_all(&dir).unwrap();
    }
}
