//! The EFFECTS rack (NAPKIN Mockups "COIL · effects rack", 2026-12-17): five slots, empty by
//! default, each holding any one of six effects: the four free SpaceKidLabs signature effects
//! (DIODE, CHORUS, DELAY, REVERB, the engines are in engines/, see
//! ENGINES-FROM.txt) and COIL's own TAPE and MÖBIUS.
//! Each effect has a mode, four knobs (the first is the big one) and a mix; what a strip does not show stays at that plugin's default. An effect sits in at most one
//! slot. The chain runs the slots left to right.

use eng_chorus::chorus as chorus;
use eng_delay::engine as delay;
use eng_diode::{diode as diode_k, engine as diode};
use eng_reverb::{comp as rcomp, engine as reverb, reverb as rmodes, wet as rwet};

/// Effects there are (the four free signature effects, then TAPE and MÖBIUS).
pub const N: usize = 6;
pub const SLOTS: usize = 5;
pub const KNOBS: usize = 4;
pub const DIODE: usize = 0;
pub const CHORUS: usize = 1;
pub const DELAY: usize = 2;
pub const REVERB: usize = 3;
pub const TAPE: usize = 4;
pub const MOBIUS: usize = 5;
/// Signature effects in the add menu, before COIL's own.
pub const SIGNATURE: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fmt {
    Pct,
    /// −100..100 %.
    Both,
    Db,
    Hz,
    Ms,
    Semis,
    Nf,
    Ratio,
    Note,
    Bits,
    Secs,
    /// Hz, or FULL at the top.
    Rate,
    /// C, L n, R n.
    Pan,
}

#[derive(Clone, Copy, Debug)]
pub struct Knob {
    pub name: &'static str,
    pub min: f32,
    pub max: f32,
    pub def: f32,
    /// FloatRange::skew_factor argument; 0 = linear.
    pub skew: f32,
    /// Step size; 0 = smooth.
    pub step: f32,
    pub fmt: Fmt,
    pub hint: &'static str,
}

const fn k(name: &'static str, min: f32, max: f32, def: f32, skew: f32, step: f32, fmt: Fmt, hint: &'static str) -> Knob {
    Knob { name, min, max, def, skew, step, fmt, hint }
}

pub struct Spec {
    /// The strip's title.
    pub name: &'static str,
    /// Sheet, band (a shade deeper), soft ink: the colour that effect's own plugin got.
    pub colour: [u32; 3],
    pub modes: &'static [&'static str],
    pub mode_hints: &'static [&'static str],
    pub def_mode: usize,
    pub knobs: [Knob; KNOBS],
    pub mix: f32,
    pub on: bool,
}

/// Note values for the delay's Time knob (as in DELAY), in beats.
pub const NOTES: [(&str, f32); 14] = [
    ("1/32", 0.125),
    ("1/16T", 1. / 6.),
    ("1/16", 0.25),
    ("3/32", 0.375),
    ("1/8T", 1. / 3.),
    ("1/8", 0.5),
    ("3/16", 0.75),
    ("1/4T", 2. / 3.),
    ("1/4", 1.),
    ("3/8", 1.5),
    ("1/2T", 4. / 3.),
    ("1/2", 2.),
    ("3/4", 3.),
    ("1/1", 4.),
];
pub const RATIOS: [f32; 4] = [2., 3., 4., 8.];
pub const RATE_FULL: f32 = 47_900.;

use Fmt::*;
pub const SPECS: [Spec; N] = [
    Spec {
        name: "DIODE",
        colour: [0xb99be8, 0xa888dd, 0x3e2a66],
        modes: &["GE·LED", "SI·SI", "GE·GE", "LED·LED", "SI·GE"],
        mode_hints: &["Germanium up, LED down (ODD DIODE's default)", "Silicon both sides: even, firm", "Germanium both sides: soft", "LED both sides: hard and late", "Silicon up, germanium down"],
        def_mode: 0,
        knobs: [
            k("DRIVE", 0., 36., 18., 0., 0.1, Db, "Into the diodes"),
            k("CAP", 1., 150., 22., -1.5, 0.1, Nf, "The capacitor on both sides: bigger is darker"),
            k("BIAS", -100., 100., 0., 0., 0.1, Both, "Leans the clipping to one side"),
            k("BLEND", 0., 100., 35., 0., 0.1, Pct, "Diodes ↔ odd harmonics"),
        ],
        mix: 100.,
        on: false,
    },
    Spec {
        name: "CHORUS",
        colour: [0x7fd3c4, 0x6cc4b4, 0x2f6e66],
        modes: &["GOLDEN", "PLAIN"],
        mode_hints: &["Golden-ratio motion that never repeats (70 %)", "Plain BBD motion"],
        def_mode: 0,
        knobs: [
            k("RATE", 0.03, 8., 0.42, -2., 0.01, Hz, "Speed"),
            k("DEPTH", 0., 100., 62., 0., 0.1, Pct, "How far the lines move"),
            k("WIDTH", 0., 100., 45., 0., 0.1, Pct, "BBD anti-phase ↔ Dimension crossed"),
            k("AGE", 0., 100., 30., 0., 0.1, Pct, "New ↔ old unit: drift, darker, hotter"),
        ],
        mix: 40.,
        on: true,
    },
    Spec {
        name: "DELAY",
        colour: [0x9cc4f2, 0x86b3ea, 0x2c4f7c],
        modes: &["TAPE", "BBD", "DUB", "REVERSE", "BOUNCE"],
        mode_hints: &["Tape echo", "Bucket brigade with the germanium diode in the loop", "Dub: the repeats feed back hot", "Backwards repeats", "A ball bouncing: faster and quieter"],
        def_mode: 0,
        knobs: [
            k("TIME", 0., 13., 6., 0., 1., Note, "Note value at the host tempo (modulation glides between them)"),
            k("FEEDBK", 0., 100., 45., 0., 0.1, Pct, "Repeats"),
            k("TONE", 800., 16_000., 1_600., -1.6, 1., Hz, "Top of the repeats"),
            k("WIDTH", 0., 100., 70., 0., 0.1, Pct, "Stereo spread of the repeats"),
        ],
        mix: 30.,
        on: true,
    },
    Spec {
        name: "REVERB",
        colour: [0xe3d3b0, 0xd8c59c, 0x6a5732],
        modes: &["ROOM", "HALL", "ROOM HALL", "SPRING A", "SPRING B", "BLOOM", "MOVING"],
        mode_hints: &["Room", "Hall", "Room into hall", "Spring A", "Spring B", "Bloom: the tail swells", "Moving: the tail drifts"],
        def_mode: 1,
        knobs: [
            k("DECAY", 0.2, 20., 2.4, -2., 0.01, Secs, "Tail length"),
            k("PRE", 0., 250., 20., -1., 0.1, Ms, "Pre-delay"),
            k("TONE", 1_000., 16_000., 6_500., -1.2, 1., Hz, "Top of the tail"),
            k("DRIVE", 0., 100., 0., 0., 0.1, Pct, "Diode drive on the wet"),
        ],
        mix: 22.,
        on: true,
    },
    Spec {
        name: "TAPE",
        colour: [0xa9d6a0, 0x98c98e, 0x2f5a2a],
        modes: &["COIL"],
        mode_hints: &["COIL's own tape: a short wobbling line, darker and a little saturated"],
        def_mode: 0,
        knobs: [
            k("WOW", 0., 100., 35., 0., 0.1, Pct, "Slow pitch drift, like a stretched tape"),
            k("FLUTTER", 0., 100., 20., 0., 0.1, Pct, "Fast pitch wobble"),
            k("TONE", 1_000., 16_000., 9_000., -1.2, 1., Hz, "Top of the tape"),
            k("SATURATE", 0., 100., 10., 0., 0.1, Pct, "How hard it hits the tape"),
        ],
        mix: 100.,
        on: false,
    },
    Spec {
        name: "MÖBIUS",
        colour: [0xffb08f, 0xf79c78, 0x7a2a0c],
        modes: &["COIL"],
        mode_hints: &["COIL's own: a through-zero flanger whose sweep turns upside down every other pass"],
        def_mode: 0,
        knobs: [
            k("RATE", 0.02, 5., 0.15, -1.5, 0.01, Hz, "Sweep speed"),
            k("DEPTH", 0., 100., 90., 0., 0.1, Pct, "Sweep width"),
            k("FEEDBK", 0., 95., 30., 0., 0.1, Pct, "Feedback: sharper, ringing"),
            k("SPREAD", 0., 100., 100., 0., 0.1, Pct, "Left and right sweep apart (100: opposite)"),
        ],
        mix: 100.,
        on: false,
    },
];

pub fn rgb(c: u32) -> [u8; 3] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}

/// A knob's value as the strip shows it.
pub fn text(fmt: Fmt, v: f32) -> String {
    let sign = |v: f32| if v < -0.005 { "−" } else if v > 0.005 { "+" } else { "" };
    match fmt {
        Pct => format!("{v:.0}%"),
        Both => format!("{}{:.0}%", sign(v), v.abs()),
        Db => format!("{}{:.1} dB", sign(v), v.abs()),
        Hz | Rate if fmt == Rate && v >= RATE_FULL => "FULL".into(),
        Hz | Rate => {
            if v >= 1000. {
                format!("{:.1} kHz", v / 1000.)
            } else if v >= 10. {
                format!("{v:.0} Hz")
            } else {
                format!("{v:.2} Hz")
            }
        }
        Ms => {
            if v < 1. {
                format!("{v:.2} ms")
            } else if v < 10. {
                format!("{v:.1} ms")
            } else {
                format!("{v:.0} ms")
            }
        }
        Semis => format!("{}{:.1} st", sign(v), v.abs()).replace(".0 st", " st"),
        Nf => format!("{v:.1} nF"),
        Ratio => format!("{:.0}:1", RATIOS[(v.round() as usize).min(3)]),
        Note => NOTES[(v.round() as usize).min(13)].0.into(),
        Bits => format!("{:.0} bit", v.round()),
        Secs => format!("{v:.1} s"),
        Pan => {
            if v.abs() < 0.5 {
                "C".into()
            } else {
                format!("{} {:.0}", if v < 0. { "L" } else { "R" }, v.abs())
            }
        }
    }
}

/// What one slot is set to (plain values, in the knobs' own units).
#[derive(Clone, Copy, Debug, Default)]
pub struct Setting {
    pub on: bool,
    pub mode: usize,
    pub k: [f32; KNOBS],
    pub mix: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Clock {
    pub tempo: f32,
    /// The host's beat, or None when it is not playing.
    pub beat: Option<f64>,
}

/// One effect's engine, and its on/off fade.
pub enum Engine {
    Diode(Box<diode::Engine>, diode::Controls),
    Chorus(Box<chorus::Engine>, chorus::Controls),
    Delay(Box<delay::Engine>, delay::Controls),
    Reverb(Box<reverb::Engine>, reverb::Controls),
    Tape(Box<Tape>),
    Mobius(Box<Mobius>),
}

/// Each effect's engine with its controls at its own plugin's defaults.
pub fn make(i: usize, sr: f32) -> Engine {
    match i {
        DIODE => Engine::Diode(
            Box::new(diode::Engine::new(sr)),
            diode::Controls {
                up: diode_k::Side { kind: diode_k::Kind::Germanium, cap: 22e-9 },
                down: diode_k::Side { kind: diode_k::Kind::Led, cap: 22e-9 },
                drive: db(18.),
                bias: 0.,
                levels: [0.8, 0.7, 0.6, 0.45, 0.35],
                h_drive: db(12.),
                blend: 0.35,
                tone: 8_200.,
                mix: 1.,
                output: 1.,
            },
        ),
        CHORUS => Engine::Chorus(
            Box::new(chorus::Engine::new(sr)),
            chorus::Controls {
                rate: 0.42,
                depth: 0.62,
                width: 0.45,
                golden: 0.7,
                age: 0.3,
                delay: [6.0, 6.2],
                tone: [9_000., 9_000.],
                pan: [-1., 1.],
                feedback: 0.,
                diffuse: false,
                diode: 0.,
                diode_place: chorus::DiodePlace::Post,
                mono_in: false,
                mix: 0.5,
                output: 1.,
            },
        ),
        DELAY => Engine::Delay(
            Box::new(delay::Engine::new(sr)),
            delay::Controls {
                mode: delay::Mode::Tape,
                time: 0.375,
                feedback: 0.6,
                tone: 16_000.,
                width: 0.5,
                mix: 0.35,
                age: 0.,
                wow: 0.3,
                dark: 0.,
                drive: 0.35,
                heat: 0.8,
                band: 1_200.,
                dub_reverse: false,
                chunk: 0.5,
                fall: 0.78,
                bounces: 14,
                diode: 0.5,
            },
        ),
        REVERB => Engine::Reverb(Box::new(reverb::Engine::new(sr)), reverb_controls(1, 2.4, 20., 6_500., 0., 0.22)),
        TAPE => Engine::Tape(Box::new(Tape::new(sr))),
        _ => Engine::Mobius(Box::new(Mobius::new(sr))),
    }
}

fn db(v: f32) -> f32 {
    10f32.powf(v / 20.)
}

/// REVERB's controls for the strip's values; the rest as REVERB's defaults.
fn reverb_controls(mode: usize, decay: f32, pre_ms: f32, tone: f32, drive: f32, mix: f32) -> reverb::Controls {
    reverb::Controls {
        mode: rmodes::Mode::from_index(mode),
        s: rmodes::Settings {
            decay,
            tone,
            size: 0.5 + 0.5,
            chorus: 0.35,
            early: 0.53 * 1.5,
            drip: 0.63,
            drive: 0.,
            swell: 0.9,
            breath: 0.12,
            rate: 0.17,
            rich: rmodes::Rich::SIGNATURE,
            polish: rmodes::Polish { soft_early: true, smooth: false, eq: true, duck: false },
            spring_fix: rmodes::SpringFix::ALL,
        },
        predelay: pre_ms / 1000.,
        mix,
        comp: rcomp::CompSettings::knob(0., rcomp::CompStyle::Opto),
        diode: rwet::DiodeSettings::knob(drive, rwet::DiodeMode::SiSi),
    }
}

/// Writes the strip's setting into an engine's controls.
fn apply(e: &mut Engine, s: &Setting, clock: &Clock) {
    let k = s.k;
    let pct = |v: f32| v / 100.;
    let mix = pct(s.mix);
    match e {
        Engine::Diode(e, c) => {
            e.trim = db(fuzz_auto(s.mode, k[0], k[3], k[1], k[2]));
            use diode_k::Kind::*;
            let (up, down) = [(Germanium, Led), (Silicon, Silicon), (Germanium, Germanium), (Led, Led), (Silicon, Germanium)][s.mode.min(4)];
            c.up = diode_k::Side { kind: up, cap: k[1] * 1e-9 };
            c.down = diode_k::Side { kind: down, cap: k[1] * 1e-9 };
            c.drive = db(k[0]);
            c.bias = k[2] / 100. * 0.6;
            c.blend = pct(k[3]);
            c.mix = mix;
        }
        Engine::Chorus(_, c) => {
            c.golden = if s.mode == 0 { 0.7 } else { 0. };
            c.rate = k[0];
            c.depth = pct(k[1]);
            c.width = pct(k[2]);
            c.age = pct(k[3]);
            c.mix = mix;
        }
        Engine::Delay(_, c) => {
            c.mode = [delay::Mode::Tape, delay::Mode::Bbd, delay::Mode::Dub, delay::Mode::Reverse, delay::Mode::Bounce][s.mode.min(4)];
            // Between two note values the time glides (so an LFO on Time wobbles like tape).
            let t = k[0].clamp(0., 13.);
            let (i, f) = (t.floor() as usize, t.fract());
            let beats = NOTES[i].1 + (NOTES[(i + 1).min(13)].1 - NOTES[i].1) * f;
            c.time = (beats * 60. / clock.tempo.clamp(20., 400.)).min(delay::MAX_TIME);
            c.chunk = (0.5 * 60. / clock.tempo.clamp(20., 400.)).min(delay::MAX_CHUNK);
            c.feedback = pct(k[1]);
            c.tone = k[2];
            c.width = pct(k[3]);
            c.mix = mix;
        }
        Engine::Reverb(_, c) => {
            *c = reverb_controls(s.mode, k[0], k[1], k[2], pct(k[3]), mix);
        }
        Engine::Tape(t) => {
            t.wow = pct(k[0]);
            t.flutter = pct(k[1]);
            t.tone = k[2];
            t.sat = pct(k[3]);
            t.mix = mix;
        }
        Engine::Mobius(m) => {
            m.rate = k[0];
            m.depth = pct(k[1]);
            m.feedback = pct(k[2]);
            m.spread = pct(k[3]);
            m.mix = mix;
        }
    }
}

impl Engine {
    fn prepare(&mut self) {
        match self {
            Engine::Tape(_) | Engine::Mobius(_) => {}
            Engine::Diode(e, c) => e.prepare(c),
            Engine::Chorus(e, c) => e.prepare(c),
            Engine::Delay(e, c) => e.prepare(c),
            Engine::Reverb(e, c) => e.prepare(c),
        }
    }

    fn settle(&mut self) {
        self.prepare();
    }

    fn reset(&mut self) {
        match self {
            Engine::Diode(e, _) => e.reset(),
            Engine::Chorus(e, _) => e.reset(),
            Engine::Delay(e, _) => e.reset(),
            Engine::Reverb(e, _) => e.reset(),
            Engine::Tape(t) => t.reset(),
            Engine::Mobius(m) => m.reset(),
        }
        self.settle();
    }

    fn latency(&self) -> u32 {
        match self {
            Engine::Diode(_, _) => diode_k::LATENCY as u32,
            _ => 0,
        }
    }

    #[inline]
    fn process(&mut self, x: [f32; 2], _clock: &Clock) -> [f32; 2] {
        match self {
            Engine::Diode(e, c) => e.process(x, 2, c),
            Engine::Chorus(e, c) => e.process(x, 2, c),
            Engine::Delay(e, c) => e.process(x, 2, c),
            Engine::Reverb(e, c) => e.process(x, 2, c),
            Engine::Tape(t) => t.process(x),
            Engine::Mobius(m) => m.process(x),
        }
    }
}

/// Level makeup per strip (dB) at Mix 0, 10 … 100 %, so a strip plays near the dry level
/// whatever its Mix (delay and reverb mixes take dry away). MULTI's table,
/// measured there on a drum + chord clip, capped at ±6 dB.
pub const MAKEUP: [[f32; 11]; N] = [
    [0.0, 0.1, 0.2, 0.2, 0.2, 0.2, 0.2, 0.1, 0.0, -0.1, -0.2], // DIODE
    [0.0, 0.3, 0.4, 0.3, 0.1, -0.2, 1.2, 2.5, 3.6, 4.1, 3.7], // CHORUS
    [0.0, 0.9, 1.7, 2.4, 3.0, 3.2, 3.2, 2.8, 2.2, 1.4, 0.5], // DELAY
    [0.0, 0.9, 1.8, 2.8, 3.9, 5.1, 6.2, 7.2, 7.9, 8.0, 7.6], // REVERB
    // TAPE and MÖBIUS: COIL's own, as they always were (no makeup).
    [0.0; 11],
    [0.0; 11],
];

/// DIODE's auto-gain: the dB that bring the fuzzed sound to the loudness it has at the default
/// knobs, for each mode x DRIVE (0, 6 .. 36 dB) x BLEND (0, 50, 100 %), measured on the drum +
/// chord clip (in MULTI).
pub const FUZZ_AUTO: [[[f32; 3]; 7]; 5] = [
    [[14.1, 5.3, 0.2], [8.7, 4.5, 0.2], [3.5, 3.0, 0.2], [-1.8, 0.5, 0.2], [-6.0, -1.9, 0.2], [-8.6, -3.7, 0.2], [-10.0, -4.8, 0.2]], // GE·LED
    [[8.1, 4.2, 0.2], [2.2, 2.3, 0.2], [-2.6, 0.1, 0.2], [-6.1, -1.8, 0.2], [-8.2, -3.3, 0.2], [-9.5, -4.4, 0.2], [-10.3, -5.1, 0.2]], // SI·SI
    [[2.9, 2.8, 0.2], [-1.1, 1.2, 0.2], [-4.2, -0.5, 0.2], [-6.4, -2.0, 0.2], [-8.2, -3.3, 0.2], [-9.5, -4.4, 0.2], [-10.7, -5.4, 0.2]], // GE·GE
    [[17.3, 5.6, 0.2], [11.3, 4.9, 0.2], [5.3, 3.4, 0.2], [-0.5, 1.0, 0.2], [-5.1, -1.4, 0.2], [-8.1, -3.3, 0.2], [-9.6, -4.4, 0.2]], // LED·LED
    [[6.4, 3.9, 0.2], [1.1, 2.0, 0.2], [-3.2, -0.2, 0.2], [-6.4, -2.0, 0.2], [-8.3, -3.5, 0.2], [-9.6, -4.5, 0.2], [-10.5, -5.2, 0.2]], // SI·GE
];
/// The same for CAP (1, 5, 22, 68, 150 nF), on top.
pub const FUZZ_AUTO_CAP: [f32; 5] = [-0.0, -0.0, 0.0, 0.1, 0.3];
/// BIAS at -100, -50, +50, +100 % for each mode x DRIVE (BLEND 0; it fades out towards BLEND 100,
/// where the harmonics side has no bias).
pub const FUZZ_AUTO_BIAS: [[[f32; 4]; 7]; 5] = [
    [[-1.8, -1.8, 13.3, 21.1], [-2.4, -2.3, 9.5, 19.6], [-3.0, -2.4, 5.4, 12.5], [-2.4, -1.7, 2.8, 6.2], [-1.4, -0.9, 1.3, 2.8], [-0.5, -0.3, 0.5, 1.0], [-0.1, -0.1, 0.1, 0.3]], // GE·LED
    [[11.2, 1.1, 1.2, 11.4], [9.0, 1.5, 1.6, 9.3], [5.8, 1.4, 1.4, 6.0], [3.0, 0.8, 0.8, 3.1], [1.1, 0.3, 0.3, 1.2], [0.3, 0.1, 0.1, 0.3], [0.1, 0.0, 0.0, 0.1]], // SI·SI
    [[19.0, 10.9, 11.2, 19.1], [15.8, 6.4, 6.6, 16.2], [8.2, 2.9, 3.0, 8.4], [3.5, 1.0, 1.1, 3.6], [1.1, 0.3, 0.3, 1.2], [0.3, 0.1, 0.1, 0.3], [0.1, 0.0, 0.0, 0.1]], // GE·GE
    [[0.0, 0.0, -0.0, -0.0], [0.0, 0.0, -0.0, -0.0], [0.0, 0.0, 0.0, 0.0], [0.3, 0.1, 0.1, 0.4], [0.4, 0.1, 0.1, 0.4], [0.2, 0.1, 0.1, 0.3], [0.1, 0.0, 0.0, 0.1]], // LED·LED
    [[21.1, 13.1, -0.6, 9.5], [19.2, 9.1, -0.6, 6.8], [11.1, 4.7, -0.4, 3.5], [5.1, 2.1, -0.2, 1.5], [1.9, 0.7, -0.1, 0.5], [0.5, 0.2, -0.0, 0.1], [0.1, 0.0, -0.0, 0.0]], // SI·GE
];
pub const FUZZ_CAPS: [f32; 5] = [1., 5., 22., 68., 150.];

/// The auto-gain (dB) for DIODE's knobs as they show.
pub fn fuzz_auto(mode: usize, drive_db: f32, blend_pct: f32, cap_nf: f32, bias_pct: f32) -> f32 {
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let m = &FUZZ_AUTO[mode.min(4)];
    let d = (drive_db / 6.).clamp(0., 6.);
    let di = (d.floor() as usize).min(5);
    let b = (blend_pct / 50.).clamp(0., 2.);
    let bi = (b.floor() as usize).min(1);
    let row = |i: usize| lerp(m[i][bi], m[i][bi + 1], b - bi as f32);
    let main = lerp(row(di), row(di + 1), d - di as f32);
    // CAP on a log scale between the measured values.
    let c = cap_nf.clamp(FUZZ_CAPS[0], FUZZ_CAPS[4]);
    let ci = (0..4).rev().find(|&i| c >= FUZZ_CAPS[i]).unwrap_or(0);
    let ct = (c / FUZZ_CAPS[ci]).ln() / (FUZZ_CAPS[ci + 1] / FUZZ_CAPS[ci]).ln();
    let cap = lerp(FUZZ_AUTO_CAP[ci], FUZZ_AUTO_CAP[ci + 1], ct);
    // BIAS: between the measured points (0 % in the middle is no change), at this mode and drive.
    let bt = &FUZZ_AUTO_BIAS[mode.min(4)];
    let at = |i: usize, j: usize| match j { 0 => bt[i][0], 1 => bt[i][1], 2 => 0., 3 => bt[i][2], _ => bt[i][3] };
    let p = ((bias_pct + 100.) / 50.).clamp(0., 4.);
    let pi = (p.floor() as usize).min(3);
    let brow = |i: usize| lerp(at(i, pi), at(i, pi + 1), p - pi as f32);
    // It fades out fast with BLEND: the harmonics side soon carries the level.
    let bias = lerp(brow(di), brow(di + 1), d - di as f32) * (1. - (blend_pct / 100.).clamp(0., 1.)).powi(3);
    (main + cap + bias).clamp(-24., 24.)
}

/// The makeup gain for a strip at a Mix (%).
pub fn makeup(i: usize, mix: f32) -> f32 {
    let x = (mix / 10.).clamp(0., 10.);
    let k = (x.floor() as usize).min(9);
    let row = &MAKEUP[i];
    let d = row[k] + (row[k + 1] - row[k]) * (x - k as f32);
    db(d.clamp(-6., 6.))
}

/// How long switching an effect on or off fades (s).
const FADE: f32 = 0.02;

/// How long TAPE and MÖBIUS run unheard before that fade (s). Their whole sound comes out of a
/// short line (up to 10.4 ms), empty at first: heard at once, it starts with a click.
const FILL: f32 = 0.015;

/// DIODE starts from silence: `n` silent samples through it so its DC blocker begins at its
/// steady offset (4096 when there is time; 1024 when it is switched on in the audio thread).
fn prime(e: &mut Engine, clock: &Clock, n: usize) -> Option<[f32; 2]> {
    if matches!(e, Engine::Diode(..)) {
        let mut y = [0f32; 2];
        for _ in 0..n {
            y = e.process([0.; 2], clock);
        }
        Some(y)
    } else {
        None
    }
}

// ---------------------------------------------------------------- COIL's own: TAPE, MÖBIUS

/// A delay line with a fractional read.
struct Line {
    buf: Vec<f32>,
    pos: usize,
}

impl Line {
    fn new(len: usize) -> Self {
        Self { buf: vec![0.0; len.max(4)], pos: 0 }
    }
    fn clear(&mut self) {
        self.buf.fill(0.);
        self.pos = 0;
    }
    fn push(&mut self, x: f32) {
        self.pos = (self.pos + 1) % self.buf.len();
        self.buf[self.pos] = if x.abs() < 1e-20 { 0.0 } else { x };
    }
    /// The sample `d` samples back (d ≥ 1 is the one before the newest).
    fn read(&self, d: f32) -> f32 {
        let n = self.buf.len();
        let d = d.clamp(0.0, (n - 3) as f32);
        let i = d.floor();
        let fr = d - i;
        let a = self.buf[(self.pos + n - i as usize) % n];
        let b = self.buf[(self.pos + n - i as usize - 1) % n];
        a + (b - a) * fr
    }
}

/// COIL's TAPE (0.0.7–0.0.9, unchanged at the default knobs): a short line read with wow (a slow
/// sine plus a random drift) and flutter, a low-pass and a soft saturation.
pub struct Tape {
    sr: f32,
    line: [Line; 2],
    ph: [f32; 3],
    drift: f32,
    drift_target: f32,
    lp: [f32; 2],
    rng: u32,
    pub wow: f32,
    pub flutter: f32,
    /// Hz.
    pub tone: f32,
    /// 0..1: 0.1 is the old fixed 1.3x into the tanh.
    pub sat: f32,
    pub mix: f32,
}

impl Tape {
    fn new(sr: f32) -> Self {
        let len = (0.03 * sr) as usize + 8;
        Self { sr, line: [Line::new(len), Line::new(len)], ph: [0.0, 0.3, 0.7], drift: 0., drift_target: 0., lp: [0.; 2], rng: 0x1234_5679, wow: 0.35, flutter: 0.2, tone: 9_000., sat: 0.1, mix: 1. }
    }
    fn reset(&mut self) {
        for l in &mut self.line {
            l.clear();
        }
        self.ph = [0.0, 0.3, 0.7];
        self.drift = 0.;
        self.drift_target = 0.;
        self.lp = [0.; 2];
        self.rng = 0x1234_5679;
    }
    fn rand(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
    fn process(&mut self, x: [f32; 2]) -> [f32; 2] {
        use std::f32::consts::TAU;
        let sr = self.sr;
        for (ph, hz) in self.ph.iter_mut().zip([0.7f32, 6.3, 11.1]) {
            *ph = (*ph + hz / sr).fract();
        }
        // A slow random drift on top of the wow sine.
        if self.rng & 0x3FF == 0 || self.drift_target == 0.0 {
            self.drift_target = self.rand();
        }
        self.rand();
        self.drift += (self.drift_target - self.drift) * (0.4 / sr);
        let wow = (TAU * self.ph[0]).sin() * 0.7 + self.drift * 0.3;
        let flutter = (TAU * self.ph[1]).sin() * 0.7 + (TAU * self.ph[2]).sin() * 0.3;
        let d = (0.006 + self.wow * 0.004 * wow + self.flutter * 0.0004 * flutter) * sr;
        let lp_a = 1.0 - (-TAU * self.tone / sr).exp();
        let g = 1. + 3. * self.sat;
        let mut out = [0.0; 2];
        for c in 0..2 {
            self.line[c].push(x[c]);
            let y = self.line[c].read(d);
            self.lp[c] += (y - self.lp[c]) * lp_a;
            let y = (self.lp[c] * g).tanh() / g;
            out[c] = x[c] + (y - x[c]) * self.mix;
        }
        out
    }
}

/// COIL's MÖBIUS: a through-zero flanger whose wet turns upside down over a sweep and back over the
/// next. Up to 0.1.1 it jumped back at the end of each sweep instead, with a click.
pub struct Mobius {
    sr: f32,
    line: [Line; 2],
    /// 0..2, two sweeps: the flip takes two to come back to where it began. f64, or slow rates drift.
    ph: f64,
    pub rate: f32,
    pub depth: f32,
    /// 0..0.95.
    pub feedback: f32,
    /// 0: both sides together, 1: opposite.
    pub spread: f32,
    pub mix: f32,
}

impl Mobius {
    fn new(sr: f32) -> Self {
        let len = (0.03 * sr) as usize + 8;
        Self { sr, line: [Line::new(len), Line::new(len)], ph: 0., rate: 0.15, depth: 0.9, feedback: 0.3, spread: 1., mix: 1. }
    }
    fn reset(&mut self) {
        for l in &mut self.line {
            l.clear();
        }
        self.ph = 0.;
    }
    fn process(&mut self, x: [f32; 2]) -> [f32; 2] {
        use std::f32::consts::{PI, TAU};
        let sr = self.sr;
        self.ph = (self.ph + self.rate as f64 / sr as f64) % 2.;
        let ph = self.ph as f32;
        let mut out = [0.0; 2];
        for c in 0..2 {
            // The dry is held 5 ms back, the wet swings either side of it.
            let side = if c == 0 { 0. } else { self.spread };
            let lfo = (TAU * ph + side * PI).sin();
            let reference = 0.005 * sr;
            let d = reference + self.depth * 0.0045 * sr * lfo;
            let wet = self.line[c].read(d.max(1.0));
            let dry = self.line[c].read(reference);
            self.line[c].push(x[c] + wet * self.feedback * 0.7);
            let sign = (PI * ph + side * 0.5 * PI).cos();
            let m = (dry + wet * sign * 0.9) * 0.8;
            out[c] = x[c] + (m - x[c]) * self.mix;
        }
        out
    }
}

// ---------------------------------------------------------------- the rack

/// One slot: which effect (None = empty) and its setting (plain values).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SlotSetting {
    pub kind: Option<usize>,
    pub s: Setting,
}

/// The five slots, left to right.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FxSettings {
    pub slots: [SlotSetting; SLOTS],
}

impl PartialEq for Setting {
    fn eq(&self, o: &Self) -> bool {
        self.on == o.on && self.mode == o.mode && self.k == o.k && self.mix == o.mix
    }
}

impl FxSettings {
    /// The effects in the rack, left to right (an effect in two slots counts once, in the first).
    pub fn order(&self) -> ([usize; SLOTS], usize) {
        let mut out = [0; SLOTS];
        let mut n = 0;
        for sl in &self.slots {
            if let Some(k) = sl.kind.filter(|&k| k < N) {
                if !out[..n].contains(&k) {
                    out[n] = k;
                    n += 1;
                }
            }
        }
        (out, n)
    }

    /// The slot holding effect `k`, if any.
    pub fn slot_of(&self, k: usize) -> Option<usize> {
        self.slots.iter().position(|s| s.kind == Some(k))
    }

    /// Effect `k`'s setting as it plays: on only while it sits in a slot that is on.
    fn of(&self, k: usize) -> Option<Setting> {
        self.slot_of(k).map(|i| self.slots[i].s)
    }
}

/// An empty rack (every preset without effects).
pub const EMPTY: FxSettings = FxSettings { slots: [SlotSetting { kind: None, s: Setting { on: false, mode: 0, k: [0.; KNOBS], mix: 0. } }; SLOTS] };

/// A slot for a preset: effect `kind`, on, with these plain values.
pub const fn slot(kind: usize, mode: usize, k: [f32; KNOBS], mix: f32) -> SlotSetting {
    SlotSetting { kind: Some(kind), s: Setting { on: true, mode, k, mix } }
}

/// A rack from up to five slots, left to right.
pub const fn rack(s: &[SlotSetting]) -> FxSettings {
    let mut out = EMPTY;
    let mut i = 0;
    while i < s.len() && i < SLOTS {
        out.slots[i] = s[i];
        i += 1;
    }
    out
}

/// A new slot's setting for effect `k`: its defaults, on.
pub fn defaults(k: usize) -> Setting {
    let s = &SPECS[k];
    Setting { on: true, mode: s.def_mode, k: std::array::from_fn(|j| s.knobs[j].def), mix: s.mix }
}

struct Unit {
    engine: Engine,
    /// 0 = off .. 1 = on.
    gain: f32,
    on: bool,
    /// Engine running (on, or still fading out).
    running: bool,
    /// Samples left of FILL before the fade in.
    fill: usize,
    /// DIODE's DC blocker state (see MULTI): None until the first sample after a reset.
    dc: Option<[f32; 2]>,
    /// DIODE only: its input's level, so a Bias offset never plays into silence.
    heard: f32,
    makeup: f32,
    makeup_to: f32,
}

/// Every effect's engine (each sits in at most one slot), run in the slots' order.
pub struct Chain {
    units: Vec<Unit>,
    /// The order now: the rack's effects, then any taken out that are still fading.
    order: [usize; N],
    len: usize,
    step: f32,
    /// FILL in samples.
    fill: usize,
    makeup_k: f32,
    dc_k: f32,
    /// Samples until the next update.
    count: usize,
}

/// Settings are read into the engines every this many samples (as in MULTI).
pub const UPDATE: usize = 32;

impl Chain {
    pub fn new(sr: f32) -> Self {
        Self {
            units: (0..N).map(|i| Unit { engine: make(i, sr), gain: 0., on: false, running: false, fill: 0, dc: None, heard: 0., makeup: 1., makeup_to: 1. }).collect(),
            order: [0; N],
            len: 0,
            step: 1. / (FADE * sr),
            fill: (FILL * sr) as usize,
            dc_k: 1. - (-std::f32::consts::TAU * 8. / sr).exp(),
            makeup_k: 1. - (-1. / (0.02 * sr)).exp(),
            count: 0,
        }
    }

    /// Before audio starts: the settings in, every engine settled, no fades.
    pub fn settle(&mut self, s: &FxSettings, clock: &Clock) {
        for (k, u) in self.units.iter_mut().enumerate() {
            let set = s.of(k);
            if let Some(set) = set {
                apply(&mut u.engine, &set, clock);
            }
            u.engine.settle();
            u.dc = prime(&mut u.engine, clock, 4096);
            let on = set.is_some_and(|x| x.on);
            u.on = on;
            u.running = on;
            u.fill = 0;
            u.gain = if on { 1. } else { 0. };
            u.makeup = set.map(|x| makeup(k, x.mix)).unwrap_or(1.);
            u.makeup_to = u.makeup;
        }
        self.reorder(s);
        self.count = 0;
    }

    pub fn reset(&mut self) {
        let clock = Clock { tempo: 120., beat: None };
        for u in &mut self.units {
            u.engine.reset();
            u.dc = prime(&mut u.engine, &clock, 4096);
        }
    }

    /// Latency of the effects that are on (samples).
    pub fn latency(&self) -> u32 {
        self.units.iter().filter(|u| u.on).map(|u| u.engine.latency()).sum()
    }

    fn reorder(&mut self, s: &FxSettings) {
        let (o, n) = s.order();
        self.order[..n].copy_from_slice(&o[..n]);
        self.len = n;
        for k in 0..N {
            if self.units[k].running && !o[..n].contains(&k) {
                self.order[self.len] = k;
                self.len += 1;
            }
        }
    }

    /// New settings (called every UPDATE samples by `process`).
    fn update(&mut self, s: &FxSettings, clock: &Clock) {
        for (k, u) in self.units.iter_mut().enumerate() {
            let set = s.of(k);
            let on = set.is_some_and(|x| x.on);
            if let Some(set) = set {
                if on && !u.on && !u.running {
                    // Switched on from quiet: start clean.
                    apply(&mut u.engine, &set, clock);
                    u.engine.reset();
                    u.dc = prime(&mut u.engine, clock, 1024);
                    u.running = true;
                    u.fill = if matches!(u.engine, Engine::Tape(_) | Engine::Mobius(_)) { self.fill } else { 0 };
                }
                u.makeup_to = makeup(k, set.mix);
                if u.running {
                    apply(&mut u.engine, &set, clock);
                    u.engine.prepare();
                }
            }
            u.on = on;
        }
        self.reorder(s);
    }

    /// Runs the rack over the block in place.
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32], s: &FxSettings, clock: &Clock) {
        for i in 0..left.len() {
            if self.count == 0 {
                self.update(s, clock);
                self.count = UPDATE;
            }
            self.count -= 1;
            let mut x = [left[i], right[i]];
            for q in 0..self.len {
                let u = &mut self.units[self.order[q]];
                if !u.running {
                    continue;
                }
                // While its line fills, the sound goes in rising, so nothing in it starts with a step.
                let into = if u.fill > 0 { 1. - u.fill as f32 / self.fill as f32 } else { 1. };
                let mut y = u.engine.process([x[0] * into, x[1] * into], clock);
                if matches!(u.engine, Engine::Diode(..)) {
                    let m = u.dc.get_or_insert(y);
                    for c in 0..2 {
                        m[c] += (y[c] - m[c]) * self.dc_k;
                        y[c] -= m[c];
                    }
                    // Open above −70 dBFS of input, closed at silence.
                    let level = x[0].abs().max(x[1].abs());
                    u.heard = if level > u.heard { level } else { u.heard + (level - u.heard) * self.dc_k * 0.33 };
                    let open = (u.heard / 3e-4).min(1.);
                    y = [y[0] * open, y[1] * open];
                }
                u.makeup += (u.makeup_to - u.makeup) * self.makeup_k;
                y = [y[0] * u.makeup, y[1] * u.makeup];
                let target = if u.on && u.fill == 0 { 1. } else { 0. };
                u.fill = u.fill.saturating_sub(1);
                if u.gain != target {
                    u.gain = if u.gain < target { (u.gain + self.step).min(1.) } else { (u.gain - self.step).max(0.) };
                }
                let g = u.gain;
                x = [x[0] + (y[0] - x[0]) * g, x[1] + (y[1] - x[1]) * g];
                if g == 0. && !u.on {
                    u.running = false;
                }
            }
            left[i] = x[0];
            right[i] = x[1];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rack(kinds: &[usize]) -> FxSettings {
        let mut s = FxSettings::default();
        for (i, &k) in kinds.iter().enumerate() {
            s.slots[i] = SlotSetting { kind: Some(k), s: defaults(k) };
        }
        s
    }

    const CLOCK: Clock = Clock { tempo: 120., beat: None };

    #[test]
    fn empty_rack_is_bypass() {
        let mut c = Chain::new(48_000.);
        let s = FxSettings::default();
        c.settle(&s, &CLOCK);
        let mut l: Vec<f32> = (0..2000).map(|i| (i as f32 * 0.1).sin()).collect();
        let want = l.clone();
        let mut r = l.clone();
        c.process(&mut l, &mut r, &s, &CLOCK);
        assert_eq!(l, want);
    }

    #[test]
    fn every_effect_silence_in_silence_out_and_rings_out() {
        for k in 0..N {
            let mut c = Chain::new(48_000.);
            let s = rack(&[k]);
            c.settle(&s, &CLOCK);
            let (mut l, mut r) = (vec![0.0f32; 48_000], vec![0.0f32; 48_000]);
            c.process(&mut l, &mut r, &s, &CLOCK);
            let peak = l.iter().chain(&r).fold(0f32, |m, x| m.max(x.abs()));
            assert!(peak < 1e-6, "{}: silence gave {peak}", SPECS[k].name);
            let (mut l, mut r) = (vec![0.0f32; 48_000 * 30], vec![0.0f32; 48_000 * 30]);
            for i in 0..4800 {
                l[i] = (i as f32 * 0.05).sin() * 0.6;
                r[i] = l[i];
            }
            c.process(&mut l, &mut r, &s, &CLOCK);
            assert!(l.iter().chain(&r).all(|x| x.is_finite() && x.abs() < 8.0), "{}", SPECS[k].name);
            let end = l[l.len() - 4800..].iter().fold(0f32, |m, x| m.max(x.abs()));
            assert!(end < 1e-3, "{}: tail still {end}", SPECS[k].name);
        }
    }

    #[test]
    fn five_at_once_and_one_taken_out_fades() {
        // Two racks run side by side; in one, TAPE is taken out halfway. Their difference must
        // fade (no step), and TAPE must stop once faded.
        let s = rack(&[DIODE, TAPE, CHORUS, MOBIUS, DELAY]);
        let (mut a, mut b) = (Chain::new(48_000.), Chain::new(48_000.));
        a.settle(&s, &CLOCK);
        b.settle(&s, &CLOCK);
        let sine = |n: usize, o: usize| -> Vec<f32> { (o..o + n).map(|i| (i as f32 * 0.03).sin() * 0.5).collect() };
        let (mut l1, mut r1, mut l2, mut r2) = (sine(24_000, 0), sine(24_000, 0), sine(24_000, 0), sine(24_000, 0));
        a.process(&mut l1, &mut r1, &s, &CLOCK);
        b.process(&mut l2, &mut r2, &s, &CLOCK);
        assert!(l1.iter().all(|x| x.is_finite()));
        assert_eq!(l1, l2);
        let mut less = s;
        less.slots[1].kind = None;
        let (mut l1, mut r1, mut l2, mut r2) = (sine(24_000, 24_000), sine(24_000, 24_000), sine(24_000, 24_000), sine(24_000, 24_000));
        a.process(&mut l1, &mut r1, &s, &CLOCK);
        b.process(&mut l2, &mut r2, &less, &CLOCK);
        let d: Vec<f32> = l1.iter().zip(&l2).map(|(x, y)| x - y).collect();
        let step = d.windows(2).take(2000).fold(0f32, |m, w| m.max((w[1] - w[0]).abs()));
        let size = d.iter().fold(0f32, |m, x| m.max(x.abs()));
        assert!(size > 0.01, "taking TAPE out changes the sound");
        assert!(step < size * 0.2, "fades, no step: step {step} of {size}");
        assert!(!b.units[TAPE].running, "TAPE faded out and stopped");
    }

    #[test]
    fn the_same_effect_twice_runs_once() {
        let s = rack(&[CHORUS, CHORUS]);
        assert_eq!(s.order().1, 1);
    }

    #[test]
    fn old_tape_and_mobius_unchanged_at_their_defaults() {
        // The defaults are 0.0.9's TAPE (wow .35 flutter .2 mix 1) and MÖBIUS (spread 1).
        let t = defaults(TAPE);
        assert_eq!(t.k, [35., 20., 9_000., 10.]);
        let m = defaults(MOBIUS);
        assert_eq!(m.k[3], 100.);
    }

    /// A 220 Hz sine through one effect, switched on after `at` samples: the biggest jump between two
    /// samples in the `first` samples from there on, against the biggest in the rest.
    fn jump(k: usize, at: usize, first: usize, n: usize) -> f32 {
        let mut c = Chain::new(48_000.);
        c.settle(&EMPTY, &CLOCK);
        let mut l: Vec<f32> = (0..n).map(|i| 0.5 * (std::f64::consts::TAU * i as f64 * 220. / 48_000.).sin() as f32).collect();
        let mut r = l.clone();
        c.process(&mut l[..at], &mut r[..at], &EMPTY, &CLOCK);
        c.process(&mut l[at..], &mut r[at..], &rack(&[k]), &CLOCK);
        let most = |a: usize, b: usize| {
            let of = |x: &[f32]| x[a..b].windows(2).fold(0f32, |m, w| m.max((w[1] - w[0]).abs()));
            of(&l).max(of(&r))
        };
        most(at - 1, at + first) / most(at + first, n)
    }

    #[test]
    fn mobius_never_clicks_when_its_sweep_comes_round() {
        // At 0.15 Hz a sweep ends every 6.7 s. The first two ends, against the calm second after
        // them: it was over 10 times that.
        let j = jump(MOBIUS, 4_800, 48_000 * 14, 48_000 * 15);
        assert!(j < 2., "a jump {j} times the rest's");
    }

    #[test]
    fn switching_tape_or_mobius_on_does_not_click() {
        // At eight places in the wave, one of them near its peak.
        for k in [TAPE, MOBIUS] {
            for q in 0..8 {
                let j = jump(k, 4_800 + q * 27, 2_400, 12_000);
                assert!(j < 1.1, "{} at {q}: a jump {j} times the settled sound's", SPECS[k].name);
            }
        }
    }
}
