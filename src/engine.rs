//! COIL's sound (coil#1): every note is a sum of harmonics n = 1, 2, 3… where harmonic n has
//! the level n^-σ and its phase turned by −τ·log n. That is the Dirichlet series term n^-s with
//! s = σ + iτ, used as a waveform.
//!
//! - **Bright** sets σ: low σ keeps the high harmonics loud (a bright saw-like tone), high σ is
//!   dark. Its own envelope (Bright env, Bright decay) and velocity move it per note.
//! - **Twist** sets τ. A held twist only changes the wave's shape, which the ear barely hears;
//!   while τ MOVES, harmonic n is pushed off its place by −dτ/dt · log n / 2π Hz, so the
//!   harmonics chirp apart and snap back. The twist envelope, the LFO, velocity and the mod
//!   wheel move it.
//! - **Spin** is a steady twist speed: harmonic n sits Spin · log n Hz off its place for as long
//!   as the note holds, so held notes beat and ring inharmonic.
//!
//! Each harmonic keeps one running phase q_n = (cycles so far) − τ log n / 2π; a moving τ simply
//! changes how fast q_n turns, which is exactly the chirp.

use crate::tuning::{note_of, MtsClient};
use std::f32::consts::TAU;

/// Harmonics per voice at most.
pub const HARMONICS: usize = 128;
pub const VOICES: usize = 8;
/// How many harmonics the editor draws.
pub const SHOWN: usize = 16;
/// Samples between control updates (envelopes, LFO, glide, levels); the twist and levels are
/// ramped across each.
const STEP: usize = 16;
/// Harmonics fade out between these shares of the sample rate (none reach Nyquist).
const FADE_LO: f32 = 0.38;
const FADE_HI: f32 = 0.45;
/// A releasing voice is done below this.
const SILENT: f32 = 1.0e-4;
const STEAL_FADE: f32 = 0.004;
/// Level of one voice at full velocity, before Output.
const VOICE_GAIN: f32 = 0.22;
const BEND_RANGE: f32 = 2.0;
/// Harmonics computed side by side (SIMD lanes).
const LANES: usize = 8;

/// Control steps between phasor re-syncs (~10 ms at 48 kHz).
const SYNC_STEPS: u32 = 32;

/// sin and cos of 2π·t (a step's rotation, wrapped to ±½ cycle), to ~1e-7: a polynomial for the half
/// angle, then doubled. Cheap and SIMD-friendly.
#[inline(always)]
fn rotation(t: f32) -> (f32, f32) {
    let x = std::f32::consts::PI * (t - t.round());
    let x2 = x * x;
    let s = x * (1.0 + x2 * (-1.0 / 6.0 + x2 * (1.0 / 120.0 + x2 * (-1.0 / 5040.0 + x2 * (1.0 / 362_880.0 - x2 / 39_916_800.0)))));
    let c = 1.0 + x2 * (-0.5 + x2 * (1.0 / 24.0 + x2 * (-1.0 / 720.0 + x2 * (1.0 / 40_320.0 + x2 * (-1.0 / 3_628_800.0 + x2 / 479_001_600.0)))));
    (2.0 * s * c, 1.0 - 2.0 * s * s)
}

/// sin and cos of 2π·t, accurate to ~1e-7 (once per harmonic per step, so no drift builds up).
#[inline]
fn sin_cos_turns(t: f32) -> (f32, f32) {
    let x = (t as f64 - (t as f64).round()) * std::f64::consts::TAU;
    let (s, c) = x.sin_cos();
    (s as f32, c as f32)
}

/// Which harmonics exist (coil#7): all, every third one gone, or only the square-free ones
/// signed by the Möbius function μ(n).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Series {
    All,
    NoThirds,
    Mobius,
}

/// μ(n): 0 if a square divides n, else −1 or 1 for an odd or even count of prime factors.
pub fn mobius(n: usize) -> i32 {
    let (mut m, mut p, mut k) = (n, 2, 0);
    while p * p <= m {
        if m % p == 0 {
            m /= p;
            if m % p == 0 {
                return 0;
            }
            k += 1;
        }
        p += 1;
    }
    if m > 1 {
        k += 1;
    }
    if k % 2 == 1 { -1 } else { 1 }
}

/// Harmonic n's sign in a series (0 = not there).
pub fn series_sign(series: Series, n: usize) -> f32 {
    match series {
        Series::All => 1.0,
        Series::NoThirds => if n % 3 == 0 { 0.0 } else { 1.0 },
        Series::Mobius => mobius(n) as f32,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Poly,
    Mono,
    Legato,
}

/// The knobs, as the engine needs them (read once per block).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// τ at rest, radians.
    pub twist: f32,
    /// τ added at the start of a note, falling away over `twist_decay` seconds (to −60 dB).
    pub twist_env: f32,
    pub twist_decay: f32,
    /// τ added by full velocity, and by the mod wheel all the way up.
    pub twist_vel: f32,
    pub twist_wheel: f32,
    /// Hz per unit of log n: the steady twist speed.
    pub spin: f32,
    pub lfo_rate: f32,
    /// τ swing of the LFO (±).
    pub lfo_depth: f32,
    /// σ at rest.
    pub bright: f32,
    /// Taken off σ at the start of a note (brighter attack), falling away over `bright_decay`.
    pub bright_env: f32,
    pub bright_decay: f32,
    /// Taken off σ by full velocity.
    pub bright_vel: f32,
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub mode: Mode,
    pub glide: f32,
    /// 0..1: harmonics spread left and right.
    pub spread: f32,
    pub cutoff: f32,
    pub reso: f32,
    pub series: Series,
    /// −1..1: harmonic n sits at f · n^(1 + 0.08 · stretch) (coil#8).
    pub stretch: f32,
    /// 0..1 depth, density ρ, and sweep rate in Hz of the log-comb ripple (coil#9).
    pub ripple: f32,
    pub ripple_density: f32,
    pub ripple_rate: f32,
    pub mts: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            twist: 0.0,
            twist_env: 0.0,
            twist_decay: 1.0,
            twist_vel: 0.0,
            twist_wheel: 60.0,
            spin: 0.0,
            lfo_rate: 0.3,
            lfo_depth: 40.0,
            bright: 1.1,
            bright_env: 0.0,
            bright_decay: 1.0,
            bright_vel: 0.2,
            attack: 0.01,
            decay: 0.5,
            sustain: 0.8,
            release: 0.5,
            mode: Mode::Poly,
            glide: 0.0,
            spread: 0.6,
            cutoff: 18_000.0,
            reso: 0.0,
            series: Series::All,
            stretch: 0.0,
            ripple: 0.0,
            ripple_density: 9.0,
            ripple_rate: 0.2,
            mts: true,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Attack,
    Decay,
    Release,
}

#[derive(Clone, Copy)]
struct Pending {
    note: u8,
    channel: u8,
    pitch: f32,
    velocity: f32,
    /// Its key already went up during the steal fade.
    released: bool,
}

#[derive(Clone, Copy)]
struct Voice {
    on: bool,
    note: u8,
    channel: u8,
    /// Fractional MIDI note it is heading to, and where it is now (glide).
    target: f32,
    pitch: f32,
    velocity: f32,
    age: u64,
    stage: Stage,
    amp: f32,
    /// Held down by the key, or by the sustain pedal after the key let go.
    held: bool,
    sustained: bool,
    /// Twist and bright envelopes: 1 at the note's start, falling to 0.
    twist_env: f32,
    bright_env: f32,
    /// τ and σ at the end of the last control step.
    tau: f32,
    sigma: f32,
    fresh: bool,
    /// Running phase of each harmonic in cycles, and its level now.
    q: [f32; HARMONICS],
    gain: [f32; HARMONICS],
    /// Each harmonic as a running phasor (sin, cos of 2π·q), re-synced from q every SYNC_STEPS.
    ps: [f32; HARMONICS],
    pc: [f32; HARMONICS],
    sync: u32,
    count: usize,
    fade: u32,
    pending: Option<Pending>,
    level: f32,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            on: false,
            note: 0,
            channel: 0,
            target: 0.0,
            pitch: 0.0,
            velocity: 0.0,
            age: 0,
            stage: Stage::Release,
            amp: 0.0,
            held: false,
            sustained: false,
            twist_env: 0.0,
            bright_env: 0.0,
            tau: 0.0,
            sigma: 1.0,
            fresh: true,
            q: [0.0; HARMONICS],
            gain: [0.0; HARMONICS],
            ps: [0.0; HARMONICS],
            pc: [1.0; HARMONICS],
            sync: 0,
            count: 0,
            fade: 0,
            pending: None,
            level: 0.0,
        }
    }
}

/// What the editor draws: the loudest voice's twist, brightness and harmonics.
#[derive(Clone, Copy, Debug, Default)]
pub struct Snapshot {
    pub voices: usize,
    pub tau: f32,
    pub sigma: f32,
    /// The loudest voice's level, 0..1.
    pub level: f32,
    /// Each shown harmonic's turn against a plain harmonic, in cycles (0..1).
    pub offset: [f32; SHOWN],
    /// Each shown harmonic's level against the loudest shown (signed: Möbius flips some).
    pub gain: [f32; SHOWN],
    /// The exponent harmonic n's place is n to.
    pub stretch: f32,
}

/// A two-pole low-pass (state-variable, trapezoidal) per channel.
#[derive(Clone, Copy, Default)]
struct Svf {
    ic1: f32,
    ic2: f32,
}

impl Svf {
    #[inline]
    fn process(&mut self, x: f32, g: f32, k: f32) -> f32 {
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        let v3 = x - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        v2
    }
}

pub struct Engine {
    sr: f32,
    voices: Box<[Voice; VOICES]>,
    settings: Settings,
    pub tuning: Option<MtsClient>,
    clock: u64,
    ln: [f32; HARMONICS],
    pan_l: [f32; HARMONICS],
    pan_r: [f32; HARMONICS],
    pan_spread: f32,
    lfo: f32,
    ripple_phase: f32,
    wheel: f32,
    bend: f32,
    pedal: bool,
    /// Mono/Legato: the keys held, oldest first (note, channel, pitch, velocity).
    stack: Vec<(u8, u8, f32, f32)>,
    filter: [Svf; 2],
    cutoff: f32,
    pub snapshot: Snapshot,
}

impl Engine {
    pub fn new(sr: f32, tuning: Option<MtsClient>) -> Self {
        let mut ln = [0.0; HARMONICS];
        for (n, l) in ln.iter_mut().enumerate() {
            *l = ((n + 1) as f32).ln();
        }
        let mut e = Self {
            sr,
            voices: Box::new([Voice::default(); VOICES]),
            settings: Settings::default(),
            tuning,
            clock: 0,
            ln,
            pan_l: [0.0; HARMONICS],
            pan_r: [0.0; HARMONICS],
            pan_spread: -1.0,
            lfo: 0.0,
            ripple_phase: 0.0,
            wheel: 0.0,
            bend: 0.0,
            pedal: false,
            stack: Vec::with_capacity(128),
            filter: [Svf::default(); 2],
            cutoff: 18_000.0,
            snapshot: Snapshot::default(),
        };
        e.set_pans(Settings::default().spread);
        e
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sr = sr;
        self.reset();
    }

    pub fn reset(&mut self) {
        for v in self.voices.iter_mut() {
            *v = Voice::default();
        }
        self.stack.clear();
        self.filter = [Svf::default(); 2];
        self.pedal = false;
        self.snapshot = Snapshot::default();
    }

    pub fn active(&self) -> usize {
        self.voices.iter().filter(|v| v.on).count()
    }

    pub fn mts_connected(&mut self) -> bool {
        self.tuning.as_mut().is_some_and(|t| t.connected())
    }

    pub fn set(&mut self, s: Settings) {
        if s.mode != self.settings.mode {
            // Switching modes lets everything ring out as it was.
            self.stack.clear();
        }
        self.settings = s;
        if (s.spread - self.pan_spread).abs() > 1e-4 {
            self.set_pans(s.spread);
        }
    }

    /// Harmonic n sits at a fixed place left or right (the fundamental in the middle), as far
    /// out as Spread says; equal power.
    fn set_pans(&mut self, spread: f32) {
        self.pan_spread = spread;
        for n in 0..HARMONICS {
            let side = if n == 0 { 0.0 } else { ((n as f32 + 1.0) * 2.39 + 0.7).sin() };
            let a = std::f32::consts::FRAC_PI_4 * (1.0 + side * spread.clamp(0.0, 1.0));
            self.pan_l[n] = a.cos() * std::f32::consts::SQRT_2;
            self.pan_r[n] = a.sin() * std::f32::consts::SQRT_2;
        }
    }

    /// Mod wheel, 0..1.
    pub fn set_wheel(&mut self, v: f32) {
        self.wheel = v.clamp(0.0, 1.0);
    }

    /// Pitch bend, −1..1 (± 2 semitones).
    pub fn set_bend(&mut self, v: f32) {
        self.bend = v.clamp(-1.0, 1.0) * BEND_RANGE;
    }

    pub fn set_pedal(&mut self, down: bool) {
        self.pedal = down;
        if !down {
            for v in self.voices.iter_mut() {
                if v.on && v.sustained {
                    v.sustained = false;
                    v.stage = Stage::Release;
                }
            }
        }
    }

    fn pitch_of(&mut self, note: u8, channel: u8) -> Option<f32> {
        let mts = self.settings.mts;
        match self.tuning.as_mut() {
            Some(t) => t.frequency(note, channel, mts).map(note_of),
            None => Some(note as f32),
        }
    }

    pub fn note_on(&mut self, note: u8, channel: u8, velocity: f32) {
        let Some(pitch) = self.pitch_of(note, channel) else { return };
        let velocity = velocity.clamp(0.0, 1.0);
        if self.settings.mode == Mode::Poly {
            self.poly_on(note, channel, pitch, velocity);
        } else {
            self.stack.retain(|k| !(k.0 == note && k.1 == channel));
            if self.stack.len() >= 128 {
                self.stack.remove(0);
            }
            self.stack.push((note, channel, pitch, velocity));
            self.mono_play(note, channel, pitch, velocity, false);
        }
    }

    /// A key went up. Mono and Legato first go back to a key still held; then, in every voicing,
    /// any voice still holding this key lets go. (Voices started in another voicing, before a
    /// preset change or a POLY/MONO/LEGATO switch, end too: coil#11.)
    pub fn note_off(&mut self, note: u8, channel: u8) {
        if self.settings.mode != Mode::Poly {
            let was_top = self.stack.last().is_some_and(|k| k.0 == note && k.1 == channel);
            self.stack.retain(|k| !(k.0 == note && k.1 == channel));
            if was_top {
                if let Some(&(n, c, p, vel)) = self.stack.last() {
                    // Back to the key still held: glide there, no new attack. Voice 0 now
                    // plays that key, so the loop below leaves it alone.
                    self.mono_play(n, c, p, vel, true);
                }
            }
        }
        let pedal = self.pedal;
        for v in self.voices.iter_mut() {
            if let Some(p) = v.pending.as_mut() {
                if p.note == note && p.channel == channel {
                    p.released = true;
                }
            }
            if v.on && v.held && v.note == note && v.channel == channel {
                Self::let_go(v, pedal);
            }
        }
    }

    fn let_go(v: &mut Voice, pedal: bool) {
        v.held = false;
        if pedal {
            v.sustained = true;
        } else {
            v.stage = Stage::Release;
        }
    }

    pub fn choke(&mut self, note: Option<u8>) {
        for v in self.voices.iter_mut() {
            if note.is_none_or(|n| v.note == n) {
                *v = Voice::default();
            }
        }
        if note.is_none() {
            self.stack.clear();
        }
    }

    fn start(&mut self, i: usize, note: u8, channel: u8, pitch: f32, velocity: f32) {
        self.clock += 1;
        let v = &mut self.voices[i];
        let ringing = v.on && v.amp > SILENT;
        if !ringing {
            *v = Voice::default();
            v.pitch = pitch;
        }
        v.on = true;
        v.note = note;
        v.channel = channel;
        v.target = pitch;
        v.velocity = velocity;
        v.age = self.clock;
        v.stage = Stage::Attack;
        v.held = true;
        v.sustained = false;
        v.twist_env = 1.0;
        v.bright_env = 1.0;
        v.fresh = !ringing;
    }

    fn poly_on(&mut self, note: u8, channel: u8, pitch: f32, velocity: f32) {
        // The same key again: play it on its own voice again.
        if let Some(i) = self.voices.iter().position(|v| v.on && v.pending.is_none() && v.note == note && v.channel == channel) {
            self.start(i, note, channel, pitch, velocity);
            self.voices[i].pitch = pitch;
            return;
        }
        if let Some(i) = self.voices.iter().position(|v| !v.on) {
            self.start(i, note, channel, pitch, velocity);
            return;
        }
        // All busy: fade out a released voice if there is one (the quietest, then the oldest).
        let i = (0..VOICES)
            .filter(|&i| self.voices[i].pending.is_none())
            .min_by(|&a, &b| {
                let (va, vb) = (&self.voices[a], &self.voices[b]);
                (va.held as u8)
                    .cmp(&(vb.held as u8))
                    .then(va.level.partial_cmp(&vb.level).unwrap_or(std::cmp::Ordering::Equal))
                    .then(va.age.cmp(&vb.age))
            })
            .unwrap_or(0);
        let fade = (STEAL_FADE * self.sr).max(1.0) as u32;
        let v = &mut self.voices[i];
        v.fade = fade;
        v.pending = Some(Pending { note, channel, pitch, velocity, released: false });
    }

    /// Mono and Legato play on voice 0. A new key glides there (when Glide is up); Mono starts
    /// the envelopes again, Legato only when no key was held.
    fn mono_play(&mut self, note: u8, channel: u8, pitch: f32, velocity: f32, back: bool) {
        let legato = self.settings.mode == Mode::Legato;
        let glide = self.settings.glide > 0.0;
        let v = &mut self.voices[0];
        let playing = v.on && v.held && v.stage != Stage::Release;
        if playing && (legato || back) {
            v.note = note;
            v.channel = channel;
            v.target = pitch;
            if !glide {
                v.pitch = pitch;
            }
            return;
        }
        let from = v.pitch;
        let was_on = v.on;
        self.start(0, note, channel, pitch, velocity);
        self.voices[0].pitch = if was_on && glide { from } else { pitch };
    }

    /// τ and σ for a voice right now.
    fn mod_values(&self, v: &Voice, lfo: f32) -> (f32, f32) {
        let s = &self.settings;
        let tau = s.twist + s.twist_env * v.twist_env + s.twist_vel * v.velocity + s.twist_wheel * self.wheel + s.lfo_depth * lfo;
        let sigma = (s.bright - s.bright_env * v.bright_env - s.bright_vel * v.velocity).clamp(0.3, 4.0);
        (tau, sigma)
    }

    /// Adds the next `left.len()` samples into `left` and `right`.
    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let len = left.len();
        let mut pos = 0;
        while pos < len {
            let end = (pos + STEP).min(len);
            self.render_step(&mut left[pos..end], &mut right[pos..end]);
            pos = end;
        }
        self.filter_block(left, right);
        self.measure();
    }

    fn render_step(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len();
        let nf = n as f32;
        let sr = self.sr;
        let s = self.settings;
        let dt = nf / sr;
        self.lfo = (self.lfo + s.lfo_rate * dt).fract();
        // The ripple sweeps at its own rate; at rate 0 it rests at its start (a fixed vowel).
        self.ripple_phase = if s.ripple_rate > 0.0 { (self.ripple_phase + s.ripple_rate * dt).fract() } else { 0.0 };
        let ripple_phase = self.ripple_phase;
        let exponent = stretch_exponent(s.stretch);
        let lfo = (TAU * self.lfo).sin();
        let fade_len = (STEAL_FADE * sr).max(1.0);
        let env_k = |secs: f32| (-6.907_755 * dt / secs.max(0.001)).exp();
        let twist_k = env_k(s.twist_decay);
        let bright_k = env_k(s.bright_decay);
        let glide_k = if s.mode != Mode::Poly && s.glide > 0.0 { 1.0 - (-dt / (s.glide * 0.3)).exp() } else { 1.0 };
        let attack_step = dt / s.attack.max(0.001);
        let decay_k = env_k(s.decay);
        let release_k = env_k(s.release);
        let sustain = s.sustain.clamp(0.0, 1.0);
        let bend = self.bend;

        for vi in 0..VOICES {
            if !self.voices[vi].on {
                continue;
            }
            // ── Control step ─────────────────────────────────────
            let (tau0, sigma0, fresh, amp_from) = {
                let v = &mut self.voices[vi];
                let before = (v.tau, v.sigma, v.fresh, v.amp);
                v.twist_env *= twist_k;
                v.bright_env *= bright_k;
                v.pitch += (v.target - v.pitch) * glide_k;
                match v.stage {
                    Stage::Attack => {
                        v.amp += attack_step;
                        if v.amp >= 1.0 {
                            v.amp = 1.0;
                            v.stage = Stage::Decay;
                        }
                    }
                    Stage::Decay => v.amp = sustain + (v.amp - sustain) * decay_k,
                    Stage::Release => v.amp *= release_k,
                }
                before
            };
            let (tau1, sigma1) = self.mod_values(&self.voices[vi], lfo);
            let tau0 = if fresh { tau1 } else { tau0 };
            let _ = sigma0;
            let ln = &self.ln;
            let v = &mut self.voices[vi];
            let hz = 440.0 * 2f32.powf((v.pitch + bend - 69.0) / 12.0);
            let top = FADE_HI * sr;
            // Harmonics up to the top: n^e · hz < top.
            let mut count = ((top / hz.max(1.0)).powf(1.0 / exponent) as usize).clamp(1, HARMONICS);
            // n^-σ only falls with n: harmonics under −100 dB (dark settings) are left out.
            if let Some(quiet) = (1..count).find(|&k| sigma1 * ln[k] > 11.5) {
                count = quiet;
            }
            // Levels at the end of this step: sign(n) · n^-σ · ripple(n), scaled so the sum of
            // squares is 1 (the same loudness in any series, at any ripple).
            let mut target = [0.0f32; HARMONICS];
            let mut sum = 0.0f32;
            for k in 0..count {
                let mut g = series_sign(s.series, k + 1) * (-sigma1 * ln[k]).exp();
                if s.ripple > 0.0 {
                    let c = 0.5 + 0.5 * (s.ripple_density * ln[k] - TAU * ripple_phase).cos();
                    g *= 1.0 - s.ripple + s.ripple * c * c;
                }
                target[k] = g;
                sum += g * g;
            }
            let norm = 1.0 / sum.sqrt().max(1e-9);
            let dtau = tau1 - tau0;
            let mut inc = [0.0f32; HARMONICS];
            for k in 0..count {
                let f = (exponent * ln[k]).exp() * hz + s.spin * ln[k];
                let fade = ((top - f.abs()) / ((FADE_HI - FADE_LO) * sr)).clamp(0.0, 1.0);
                target[k] *= norm * fade;
                // Cycles per sample: the harmonic's own, plus the twist's change spread over the step.
                inc[k] = f / sr - dtau * ln[k] / (TAU * nf);
            }
            if fresh {
                for k in 0..count {
                    v.q[k] = (-tau1 * ln[k] / TAU).rem_euclid(1.0);
                    v.gain[k] = target[k];
                }
                v.fresh = false;
            }
            // Harmonics that just went over the top fade out over this step.
            let old_count = v.count;
            let ramp_to = count.max(v.count);
            v.count = count;
            let mut dgain = [0.0f32; HARMONICS];
            for k in 0..ramp_to {
                dgain[k] = (target[k] - v.gain[k]) / nf;
            }
            v.tau = tau1;
            v.sigma = sigma1;

            // ── Samples ─────────────────────────────────────────
            let amp_to = v.amp;
            let amp_from = if fresh { 0.0 } else { amp_from };
            let vel_gain = VOICE_GAIN * (0.25 + 0.75 * v.velocity);
            let (pl, pr) = (&self.pan_l, &self.pan_r);
            // Each harmonic is a rotating phasor (exact at the start of every step, from its
            // phase q), in lanes of LANES so the loop runs on SIMD. Padding lanes have no gain.
            let lanes = ramp_to.div_ceil(LANES) * LANES;
            let resync = v.sync == 0 || fresh;
            v.sync = if resync { SYNC_STEPS } else { v.sync - 1 };
            for k in 0..ramp_to {
                // In sync with q now; harmonics that just came in start from their phase too.
                if resync || k >= old_count {
                    (v.ps[k], v.pc[k]) = sin_cos_turns(v.q[k]);
                }
            }
            let mut rs = [0.0f32; HARMONICS];
            let mut rc = [1.0f32; HARMONICS];
            for k in 0..lanes {
                (rs[k], rc[k]) = rotation(inc[k]);
            }
            let (sn, cs) = (v.ps, v.pc);
            let g = v.gain;
            let dg = dgain;
            for k in 0..ramp_to {
                v.q[k] = (v.q[k] + inc[k] * nf).rem_euclid(1.0);
                v.gain[k] += dgain[k] * nf;
            }
            // Group by group: each group of LANES harmonics stays in registers for the whole step.
            let mut acc_l = [[0.0f32; LANES]; STEP];
            let mut acc_r = [[0.0f32; LANES]; STEP];
            for c in (0..lanes).step_by(LANES) {
                let lane = |a: &[f32; HARMONICS]| -> [f32; LANES] { a[c..c + LANES].try_into().unwrap() };
                let (mut s0, mut c0, r_s, r_c, mut gg, d) = (lane(&sn), lane(&cs), lane(&rs), lane(&rc), lane(&g), lane(&dg));
                let (pl8, pr8): ([f32; LANES], [f32; LANES]) = (pl[c..c + LANES].try_into().unwrap(), pr[c..c + LANES].try_into().unwrap());
                for (al, ar) in acc_l[..n].iter_mut().zip(acc_r[..n].iter_mut()) {
                    for j in 0..LANES {
                        let s1 = s0[j] * r_c[j] + c0[j] * r_s[j];
                        c0[j] = c0[j] * r_c[j] - s0[j] * r_s[j];
                        s0[j] = s1;
                        gg[j] += d[j];
                        let o = s1 * gg[j];
                        al[j] += o * pl8[j];
                        ar[j] += o * pr8[j];
                    }
                }
                v.ps[c..c + LANES].copy_from_slice(&s0);
                v.pc[c..c + LANES].copy_from_slice(&c0);
            }
            let mut peak = 0.0f32;
            for i in 0..n {
                let mut l: f32 = acc_l[i].iter().sum();
                let mut r: f32 = acc_r[i].iter().sum();
                let mut gain = vel_gain * (amp_from + (amp_to - amp_from) * (i as f32 + 1.0) / nf);
                if v.pending.is_some() {
                    gain *= v.fade as f32 / fade_len;
                    v.fade = v.fade.saturating_sub(1);
                }
                l *= gain;
                r *= gain;
                left[i] += l;
                right[i] += r;
                peak = peak.max(l.abs()).max(r.abs());
            }
            for k in count..ramp_to {
                v.gain[k] = 0.0;
            }
            v.level = peak;
            if let Some(p) = v.pending {
                if v.fade == 0 {
                    *v = Voice::default();
                    self.start(vi, p.note, p.channel, p.pitch, p.velocity);
                    if p.released {
                        // Its key went up during the fade: it plays, then releases.
                        Self::let_go(&mut self.voices[vi], self.pedal);
                    }
                    continue;
                }
            }
            if v.stage == Stage::Release && v.amp < SILENT {
                *v = Voice::default();
            }
        }
    }

    fn filter_block(&mut self, left: &mut [f32], right: &mut [f32]) {
        let s = self.settings;
        let any = self.voices.iter().any(|v| v.on);
        if !any && self.filter.iter().all(|f| f.ic1.abs() + f.ic2.abs() < 1e-7) {
            // Nothing playing and the filter has rung out: exact silence.
            self.filter = [Svf::default(); 2];
            left.fill(0.0);
            right.fill(0.0);
            return;
        }
        let want = s.cutoff.clamp(20.0, self.sr * 0.45);
        let k_smooth = (1.0 - (-8.0 / (0.01 * self.sr)).exp()).min(1.0);
        let q = 0.707 + s.reso.clamp(0.0, 1.0) * 9.0;
        let k = 1.0 / q;
        let mut g = (std::f32::consts::PI * self.cutoff / self.sr).tan();
        for i in 0..left.len() {
            if i % 8 == 0 {
                self.cutoff += (want - self.cutoff) * k_smooth;
                g = (std::f32::consts::PI * self.cutoff / self.sr).tan();
            }
            left[i] = self.filter[0].process(left[i], g, k);
            right[i] = self.filter[1].process(right[i], g, k);
        }
    }

    /// The loudest voice, for the editor.
    fn measure(&mut self) {
        let mut snap = Snapshot { voices: self.active(), stretch: stretch_exponent(self.settings.stretch), ..Snapshot::default() };
        let loudest = self
            .voices
            .iter()
            .filter(|v| v.on && !v.fresh)
            .max_by(|a, b| (a.amp * a.velocity).partial_cmp(&(b.amp * b.velocity)).unwrap_or(std::cmp::Ordering::Equal));
        if let Some(v) = loudest {
            snap.tau = v.tau;
            snap.sigma = v.sigma;
            snap.level = (v.amp * (0.25 + 0.75 * v.velocity)).min(1.0);
            let shown = SHOWN.min(v.count);
            let top = v.gain[..shown].iter().fold(1e-9f32, |a, g| a.max(g.abs()));
            let e = stretch_exponent(self.settings.stretch);
            snap.stretch = e;
            for k in 0..shown {
                // Turn against where a plain (stretched) harmonic would be: q_n − n^e·q_1.
                let place = (e * self.ln[k]).exp();
                snap.offset[k] = (v.q[k] - place * v.q[0]).rem_euclid(1.0);
                snap.gain[k] = (v.gain[k] / top).clamp(-1.0, 1.0);
            }
        }
        self.snapshot = snap;
    }
}

/// Stretch −1..1 → the exponent harmonic n's place is n to: 0.92 (squeezed) … 1.08 (stretched).
pub fn stretch_exponent(stretch: f32) -> f32 {
    1.0 + 0.08 * stretch.clamp(-1.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(e: &mut Engine, secs: f32) -> (Vec<f32>, Vec<f32>) {
        let n = (48_000.0 * secs) as usize;
        let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
        for (lc, rc) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
            e.render(lc, rc);
        }
        (l, r)
    }

    /// Strength of `hz` in `x` (from 0.1 s on).
    fn bin(x: &[f32], hz: f64) -> f64 {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (n, s) in x.iter().enumerate().skip(4800) {
            let ph = std::f64::consts::TAU * hz * n as f64 / 48_000.0;
            re += *s as f64 * ph.cos();
            im += *s as f64 * ph.sin();
        }
        re.hypot(im)
    }

    fn quiet() -> Settings {
        Settings { lfo_depth: 0.0, twist_wheel: 0.0, spread: 0.0, ..Settings::default() }
    }

    fn mono(l: &[f32], r: &[f32]) -> Vec<f32> {
        l.iter().zip(r).map(|(a, b)| a + b).collect()
    }

    #[test]
    fn a_note_plays_then_goes_silent() {
        let mut e = Engine::new(48_000.0, None);
        e.set(Settings { release: 0.2, ..Settings::default() });
        e.note_on(57, 0, 0.8);
        let (l, _) = render(&mut e, 0.5);
        let peak = l.iter().fold(0.0f32, |a, x| a.max(x.abs()));
        assert!(peak > 0.05 && peak < 1.5, "peak {peak}");
        assert!(l.iter().all(|x| x.is_finite()));
        e.note_off(57, 0);
        render(&mut e, 2.0);
        assert_eq!(e.active(), 0, "voice freed");
        let (l, r) = render(&mut e, 0.1);
        assert!(l.iter().chain(&r).all(|&x| x == 0.0), "no notes, no sound");
    }

    #[test]
    fn a_held_twist_keeps_the_harmonics_in_tune() {
        let mut e = Engine::new(48_000.0, None);
        e.set(Settings { twist: 37.0, ..quiet() });
        e.note_on(57, 0, 0.8);
        let (l, r) = render(&mut e, 1.0);
        let x = mono(&l, &r);
        for h in [220.0, 440.0, 660.0] {
            assert!(bin(&x, h) > 20.0 * bin(&x, h + 55.0), "{h}");
        }
    }

    #[test]
    fn spin_moves_harmonic_n_by_log_n() {
        let mut e = Engine::new(48_000.0, None);
        e.set(Settings { spin: 10.0, ..quiet() });
        e.note_on(57, 0, 0.8);
        let (l, r) = render(&mut e, 1.0);
        let x = mono(&l, &r);
        // Harmonic 4: 880 + 10 · ln 4 ≈ 893.9 Hz. The fundamental stays at 220.
        let moved = 880.0 + 10.0 * 4f64.ln();
        assert!(bin(&x, moved) > 3.0 * bin(&x, 880.0), "{} vs {}", bin(&x, moved), bin(&x, 880.0));
        assert!(bin(&x, 220.0) > 3.0 * bin(&x, 225.0));
    }

    #[test]
    fn a_moving_twist_shifts_the_harmonics() {
        // τ rising steadily at 2π·5 rad/s pushes harmonic n down by 5 · ln n Hz.
        let mut e = Engine::new(48_000.0, None);
        e.set(quiet());
        e.note_on(57, 0, 0.8);
        let n = 48_000;
        let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
        for (b, (lc, rc)) in l.chunks_mut(16).zip(r.chunks_mut(16)).enumerate() {
            let t = (b + 1) as f32 * 16.0 / 48_000.0;
            e.set(Settings { twist: TAU * 5.0 * t, ..quiet() });
            e.render(lc, rc);
        }
        let x = mono(&l, &r);
        let moved = 880.0 - 5.0 * 4f64.ln();
        assert!(bin(&x, moved) > 3.0 * bin(&x, 880.0));
    }

    #[test]
    fn bright_is_brighter() {
        let share = |bright: f32| {
            let mut e = Engine::new(48_000.0, None);
            e.set(Settings { bright, ..quiet() });
            e.note_on(45, 0, 1.0);
            render(&mut e, 0.2);
            e.snapshot.gain[8..].iter().sum::<f32>()
        };
        assert!(share(0.6) > 3.0 * share(2.0));
    }

    #[test]
    fn nothing_reaches_nyquist() {
        let mut e = Engine::new(48_000.0, None);
        e.set(Settings { bright: 0.4, spin: 20.0, ..quiet() });
        e.note_on(100, 0, 1.0);
        let (l, _) = render(&mut e, 0.5);
        assert!(bin(&l, 23_000.0) < 1e-3 * bin(&l, 2637.0));
    }

    #[test]
    fn steals_and_glides_stay_sane() {
        let mut e = Engine::new(48_000.0, None);
        for k in 0..20u8 {
            e.note_on(30 + k * 4, 0, 1.0);
            let (l, _) = render(&mut e, 0.02);
            assert!(l.iter().all(|x| x.is_finite() && x.abs() < 4.0));
        }
        assert!(e.active() <= VOICES);
        e.choke(None);
        e.set(Settings { mode: Mode::Legato, glide: 0.2, ..Settings::default() });
        e.note_on(48, 0, 0.8);
        render(&mut e, 0.1);
        e.note_on(60, 0, 0.8);
        render(&mut e, 0.05);
        assert_eq!(e.active(), 1);
        let p = e.voices[0].pitch;
        assert!(p > 48.5 && p < 59.5, "gliding: {p}");
        e.note_off(60, 0);
        render(&mut e, 1.0);
        assert!((e.voices[0].pitch - 48.0).abs() < 0.1, "back to the held key");
        e.note_off(48, 0);
        render(&mut e, 3.0);
        assert_eq!(e.active(), 0);
    }

    #[test]
    fn the_series_take_harmonics_away() {
        assert_eq!((1..=12).map(mobius).collect::<Vec<_>>(), [1, -1, -1, 0, -1, 1, -1, 0, 0, 1, -1, 0]);
        let level = |series: Series, hz: f64| {
            let mut e = Engine::new(48_000.0, None);
            e.set(Settings { series, ..quiet() });
            e.note_on(57, 0, 0.8);
            let (l, r) = render(&mut e, 1.0);
            let x = mono(&l, &r);
            (bin(&x, hz), x.iter().map(|v| v * v).sum::<f32>())
        };
        let (third_all, power_all) = level(Series::All, 660.0);
        let (third_gone, power_gone) = level(Series::NoThirds, 660.0);
        assert!(third_gone < third_all * 0.01, "harmonic 3 gone");
        assert!((power_gone / power_all - 1.0).abs() < 0.25, "same loudness: {power_gone} vs {power_all}");
        let (fourth_mob, _) = level(Series::Mobius, 880.0);
        let (second_mob, _) = level(Series::Mobius, 440.0);
        assert!(fourth_mob < second_mob * 0.01, "harmonic 4 is not square-free");
    }

    #[test]
    fn stretch_moves_harmonic_n_to_n_to_the_e() {
        let mut e = Engine::new(48_000.0, None);
        e.set(Settings { stretch: -1.0, ..quiet() });
        e.note_on(57, 0, 0.8);
        let (l, r) = render(&mut e, 1.0);
        let x = mono(&l, &r);
        let squeezed = 220.0 * 4f64.powf(0.92);
        assert!(bin(&x, squeezed) > 5.0 * bin(&x, 880.0), "harmonic 4 pulled in");
        assert!(bin(&x, 220.0) > 5.0 * bin(&x, 225.0), "the fundamental stays");
    }

    #[test]
    fn ripple_shapes_the_levels_and_keeps_loudness() {
        let run = |ripple: f32| {
            let mut e = Engine::new(48_000.0, None);
            e.set(Settings { ripple, ripple_rate: 0.0, bright: 0.8, ..quiet() });
            e.note_on(45, 0, 0.8);
            let (l, r) = render(&mut e, 0.5);
            (e.snapshot.gain, l.iter().chain(&r).map(|v| v * v).sum::<f32>())
        };
        let (flat, p0) = run(0.0);
        let (rippled, p1) = run(1.0);
        // With ripple some harmonics drop far below their plain level.
        let dips = (0..SHOWN).filter(|&k| rippled[k].abs() < 0.2 * flat[k].abs()).count();
        assert!(dips >= 2, "{rippled:?}");
        assert!((p1 / p0 - 1.0).abs() < 0.3, "{p1} vs {p0}");
    }

    /// Holds keys in one voicing, switches to another (as a preset change does), lets go:
    /// every note must end.
    fn switch_while_holding(from: Mode, to: Mode) -> usize {
        let mut e = Engine::new(48_000.0, None);
        e.set(Settings { mode: from, release: 0.1, ..Settings::default() });
        for n in [48, 52, 55] {
            e.note_on(n, 0, 0.8);
        }
        render(&mut e, 0.1);
        e.set(Settings { mode: to, release: 0.1, ..Settings::default() });
        render(&mut e, 0.1);
        for n in [48, 52, 55] {
            e.note_off(n, 0);
        }
        render(&mut e, 1.0);
        e.active()
    }

    #[test]
    fn switching_voicing_while_holding_never_sticks() {
        for from in [Mode::Poly, Mode::Mono, Mode::Legato] {
            for to in [Mode::Poly, Mode::Mono, Mode::Legato] {
                assert_eq!(switch_while_holding(from, to), 0, "{from:?} → {to:?} left a note on");
            }
        }
    }

    #[test]
    fn a_note_let_go_while_it_steals_still_ends() {
        let mut e = Engine::new(48_000.0, None);
        e.set(Settings { release: 0.1, ..Settings::default() });
        for n in 0..VOICES as u8 {
            e.note_on(40 + n, 0, 0.8);
        }
        render(&mut e, 0.05);
        // A ninth key steals a voice; it is let go before the 4 ms steal fade ends.
        e.note_on(70, 0, 0.8);
        e.note_off(70, 0);
        for n in 0..VOICES as u8 {
            e.note_off(40 + n, 0);
        }
        render(&mut e, 1.5);
        assert_eq!(e.active(), 0);
    }

    #[test]
    fn the_pedal_holds_notes() {
        let mut e = Engine::new(48_000.0, None);
        e.set(Settings { release: 0.1, ..Settings::default() });
        e.set_pedal(true);
        e.note_on(60, 0, 0.8);
        render(&mut e, 0.1);
        e.note_off(60, 0);
        render(&mut e, 1.0);
        assert_eq!(e.active(), 1);
        e.set_pedal(false);
        render(&mut e, 1.0);
        assert_eq!(e.active(), 0);
    }
}
