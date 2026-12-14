//! Presets (coil#4): the factory set, built in, and the user's own, saved as JSON in
//! `~/Library/Audio/Presets/SpaceKidLabs/COIL` (macOS), `%APPDATA%\Audio\Presets\SpaceKidLabs\COIL`
//! (Windows) or `~/.local/share/SpaceKidLabs/COIL/Presets` (elsewhere).
//! A preset sets every knob and the voicing (not MTS-ESP, which follows the setup).

use crate::engine::{Mode, Series, Settings};
use crate::{CoilParams, SeriesChoice, Voicing};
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
};

pub const FACTORY: [Preset; 32] = [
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
];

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
    if let Ok(mut current) = params.preset.write() {
        *current = name.to_owned();
    }
}

/// The knobs as they are now.
pub fn capture(params: &CoilParams) -> Preset {
    let mut p = Preset { name: "", voicing: params.voicing.value(), series: params.series.value(), ..BASE };
    macro_rules! go {
        ($f:ident, $k:literal) => {
            p.$f = params.$f.value()
        };
    }
    each_float!(go);
    p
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
    Some(Saved { name, values: p })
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

fn user_folder() -> Option<PathBuf> {
    let var = |name| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Audio/Presets/SpaceKidLabs/COIL"))
    } else if cfg!(target_os = "windows") {
        var("APPDATA")
            .map(|a| a.join("Audio").join("Presets"))
            .or_else(|| var("USERPROFILE").map(|u| u.join("AppData").join("Roaming").join("Audio").join("Presets")))
            .map(|p| p.join("SpaceKidLabs").join("COIL"))
    } else {
        var("XDG_DATA_HOME")
            .or_else(|| var("HOME").map(|h| h.join(".local/share")))
            .map(|d| d.join("SpaceKidLabs/COIL/Presets"))
    }
}

/// The user's presets on disk, sorted by name.
pub struct Library {
    dir: Option<PathBuf>,
    pub entries: Vec<(Saved, PathBuf)>,
}

impl Library {
    pub fn user() -> Self {
        Self::at_dir(user_folder())
    }

    pub fn at(dir: impl Into<PathBuf>) -> Self {
        Self::at_dir(Some(dir.into()))
    }

    fn at_dir(dir: Option<PathBuf>) -> Self {
        let mut lib = Self { dir, entries: Vec::new() };
        lib.refresh();
        lib
    }

    pub fn refresh(&mut self) {
        self.entries.clear();
        let Some(files) = self.dir.as_ref().and_then(|d| fs::read_dir(d).ok()) else { return };
        for path in files.flatten().map(|f| f.path()) {
            let ok = path.extension().is_some_and(|e| e == EXTENSION)
                && fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= MAX_FILE);
            if let Some(saved) = ok.then(|| fs::read_to_string(&path).ok().and_then(|t| from_json(&t))).flatten() {
                self.entries.push((saved, path));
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
        let dir = self.dir.clone()?;
        fs::create_dir_all(&dir).ok()?;
        if let Some((_, old)) = self.entries.iter().find(|(s, _)| s.name.eq_ignore_ascii_case(&name)) {
            let _ = fs::remove_file(old);
        }
        fs::write(dir.join(format!("{name}.{EXTENSION}")), to_json(&name, values)).ok()?;
        self.refresh();
        Some(name)
    }

    /// Deletes the preset's file. Returns whether it went.
    pub fn delete(&mut self, name: &str) -> bool {
        let Some((_, path)) = self.entries.iter().find(|(s, _)| s.name == name) else { return false };
        let gone = fs::remove_file(path).is_ok();
        self.refresh();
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
    }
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
}
