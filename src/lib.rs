//! COIL: a synth whose harmonics wind up and unwind (VST3 / CLAP / AU).
//! See engine.rs for the sound, editor.rs for the window.

use nih_plug::prelude::*;
use nih_plug_egui::EguiState;
use std::sync::{Arc, RwLock};

mod editor;
pub mod engine;
pub mod presets;
pub mod tuning;
mod update_check;
pub mod view;

use engine::{Engine, Settings};

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Voicing {
    #[id = "poly"]
    #[name = "Poly"]
    Poly,
    #[id = "mono"]
    #[name = "Mono"]
    Mono,
    #[id = "legato"]
    #[name = "Legato"]
    Legato,
}

/// Which harmonics exist (coil#7).
#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeriesChoice {
    #[id = "all"]
    #[name = "All"]
    All,
    #[id = "nothirds"]
    #[name = "No thirds"]
    NoThirds,
    #[id = "mobius"]
    #[name = "Möbius"]
    Mobius,
}

#[derive(Params)]
pub struct CoilParams {
    #[id = "twist"]
    pub twist: FloatParam,
    #[id = "twenv"]
    pub twist_env: FloatParam,
    #[id = "twdecay"]
    pub twist_decay: FloatParam,
    #[id = "twvel"]
    pub twist_vel: FloatParam,
    #[id = "twwheel"]
    pub twist_wheel: FloatParam,
    #[id = "spin"]
    pub spin: FloatParam,
    #[id = "lforate"]
    pub lfo_rate: FloatParam,
    #[id = "lfodepth"]
    pub lfo_depth: FloatParam,
    #[id = "bright"]
    pub bright: FloatParam,
    #[id = "brenv"]
    pub bright_env: FloatParam,
    #[id = "brdecay"]
    pub bright_decay: FloatParam,
    #[id = "brvel"]
    pub bright_vel: FloatParam,
    #[id = "attack"]
    pub attack: FloatParam,
    #[id = "decay"]
    pub decay: FloatParam,
    #[id = "sustain"]
    pub sustain: FloatParam,
    #[id = "release"]
    pub release: FloatParam,
    #[id = "voicing"]
    pub voicing: EnumParam<Voicing>,
    #[id = "glide"]
    pub glide: FloatParam,
    #[id = "spread"]
    pub spread: FloatParam,
    #[id = "cutoff"]
    pub cutoff: FloatParam,
    #[id = "reso"]
    pub reso: FloatParam,
    #[id = "series"]
    pub series: EnumParam<SeriesChoice>,
    #[id = "stretch"]
    pub stretch: FloatParam,
    #[id = "ripple"]
    pub ripple: FloatParam,
    #[id = "ripdens"]
    pub ripple_density: FloatParam,
    #[id = "riprate"]
    pub ripple_rate: FloatParam,
    #[id = "output"]
    pub output: FloatParam,
    #[id = "mts"]
    pub mts_esp: BoolParam,
    #[persist = "preset"]
    pub preset: Arc<RwLock<String>>,
    #[persist = "editor-state"]
    pub editor_state: Arc<EguiState>,
}

fn percent(name: &str, v: f32, min: f32) -> FloatParam {
    FloatParam::new(name, v, FloatRange::Linear { min, max: 1.0 })
        .with_unit("%")
        .with_value_to_string(formatters::v2s_f32_percentage(0))
        .with_string_to_value(formatters::s2v_f32_percentage())
}

fn amount(name: &str, v: f32, min: f32, max: f32) -> FloatParam {
    FloatParam::new(name, v, FloatRange::Linear { min, max }).with_value_to_string(Arc::new(|v| {
        if v.abs() < 0.5 {
            "0".into()
        } else if v > 0.0 {
            format!("+{v:.0}")
        } else {
            format!("{v:.0}")
        }
    }))
}

fn seconds(name: &str, v: f32, min: f32, max: f32) -> FloatParam {
    FloatParam::new(name, v, FloatRange::Skewed { min, max, factor: FloatRange::skew_factor(-2.0) })
        .with_value_to_string(Arc::new(|v| {
            if v < 0.1 {
                format!("{:.0} ms", v * 1000.0)
            } else if v < 10.0 {
                format!("{v:.2} s")
            } else {
                format!("{v:.1} s")
            }
        }))
        .with_string_to_value(Arc::new(|s| {
            let s = s.trim();
            if let Some(ms) = s.strip_suffix("ms") {
                ms.trim().parse::<f32>().ok().map(|v| v / 1000.0)
            } else {
                s.trim_end_matches('s').trim().parse().ok()
            }
        }))
}

impl Default for CoilParams {
    fn default() -> Self {
        let p = presets::FACTORY[0];
        Self {
            twist: FloatParam::new("Twist", p.twist, FloatRange::Linear { min: 0.0, max: 200.0 })
                .with_value_to_string(formatters::v2s_f32_rounded(0)),
            twist_env: amount("Twist env", p.twist_env, -200.0, 200.0),
            twist_decay: seconds("Twist decay", p.twist_decay, 0.02, 10.0),
            twist_vel: amount("Twist velocity", p.twist_vel, 0.0, 200.0),
            twist_wheel: amount("Twist wheel", p.twist_wheel, 0.0, 200.0),
            spin: FloatParam::new("Spin", p.spin, FloatRange::SymmetricalSkewed { min: -10.0, max: 10.0, factor: 0.5, center: 0.0 })
                .with_unit(" Hz")
                .with_value_to_string(formatters::v2s_f32_rounded(2)),
            lfo_rate: FloatParam::new("LFO rate", p.lfo_rate, FloatRange::Skewed { min: 0.02, max: 20.0, factor: FloatRange::skew_factor(-2.0) })
                .with_unit(" Hz")
                .with_value_to_string(formatters::v2s_f32_rounded(2)),
            lfo_depth: amount("LFO depth", p.lfo_depth, 0.0, 200.0),
            bright: percent("Bright", p.bright, 0.0),
            bright_env: FloatParam::new("Bright env", p.bright_env, FloatRange::Linear { min: -1.0, max: 1.0 })
                .with_unit("%")
                .with_value_to_string(Arc::new(|v| format!("{:+.0}", v * 100.0))),
            bright_decay: seconds("Bright decay", p.bright_decay, 0.02, 10.0),
            bright_vel: percent("Bright velocity", p.bright_vel, 0.0),
            attack: seconds("Attack", p.attack, 0.001, 5.0),
            decay: seconds("Decay", p.decay, 0.01, 10.0),
            sustain: percent("Sustain", p.sustain, 0.0),
            release: seconds("Release", p.release, 0.01, 10.0),
            voicing: EnumParam::new("Voicing", p.voicing),
            glide: seconds("Glide", p.glide, 0.0, 2.0),
            spread: percent("Spread", p.spread, 0.0),
            cutoff: FloatParam::new("Filter", p.cutoff, FloatRange::Skewed { min: 40.0, max: 20_000.0, factor: FloatRange::skew_factor(-2.2) })
                .with_value_to_string(formatters::v2s_f32_hz_then_khz(1))
                .with_string_to_value(formatters::s2v_f32_hz_then_khz()),
            reso: percent("Resonance", p.reso, 0.0),
            series: EnumParam::new("Series", p.series),
            stretch: FloatParam::new("Stretch", p.stretch, FloatRange::Linear { min: -1.0, max: 1.0 })
                .with_value_to_string(Arc::new(|v| {
                    if v.abs() < 0.005 {
                        "0".into()
                    } else {
                        format!("{:+.0}", v * 100.0)
                    }
                })),
            ripple: percent("Ripple", p.ripple, 0.0),
            ripple_density: FloatParam::new("Ripple density", p.ripple_density, FloatRange::Linear { min: 2.0, max: 20.0 })
                .with_value_to_string(formatters::v2s_f32_rounded(1)),
            ripple_rate: FloatParam::new("Ripple sweep", p.ripple_rate, FloatRange::Skewed { min: 0.0, max: 5.0, factor: FloatRange::skew_factor(-2.0) })
                .with_unit(" Hz")
                .with_value_to_string(formatters::v2s_f32_rounded(2)),
            output: FloatParam::new("Output", p.output, FloatRange::Linear { min: -24.0, max: 12.0 })
                .with_smoother(SmoothingStyle::Linear(30.0))
                .with_unit(" dB")
                .with_value_to_string(formatters::v2s_f32_rounded(1)),
            mts_esp: BoolParam::new("MTS-ESP", true),
            preset: Arc::new(RwLock::new(p.name.to_owned())),
            editor_state: EguiState::from_size(editor::WIDTH as u32, editor::HEIGHT as u32),
        }
    }
}

/// Bright 0..1 → σ: 100% is σ 0.5 (every harmonic loud), 0% σ 2.8 (dark).
pub fn sigma(bright: f32) -> f32 {
    2.8 - 2.3 * bright.clamp(0.0, 1.0)
}

impl CoilParams {
    pub fn settings(&self) -> Settings {
        presets::settings(&presets::capture(self), self.mts_esp.value())
    }
}

pub struct Coil {
    params: Arc<CoilParams>,
    engine: Engine,
    view: Arc<view::View>,
    #[cfg(feature = "demo")]
    demo_t: u64,
}

impl Default for Coil {
    fn default() -> Self {
        Self {
            params: Arc::new(CoilParams::default()),
            engine: Engine::new(48_000.0, Some(tuning::MtsClient::new())),
            view: Arc::new(view::View::default()),
            #[cfg(feature = "demo")]
            demo_t: 0,
        }
    }
}

/// Clean up to about −3 dBFS, then a smooth knee to ±1.
pub fn limit(x: f32) -> f32 {
    let t = 0.7;
    if x.abs() <= t {
        x
    } else {
        let over = (x.abs() - t) / (1.0 - t);
        x.signum() * (t + (1.0 - t) * over.tanh())
    }
}

/// A demo event: (sample in the block, note, on).
type DemoEvent = (usize, u8, bool);

impl Plugin for Coil {
    const NAME: &'static str = "COIL";
    const VENDOR: &'static str = "SpaceKidLabs";
    const URL: &'static str = "https://spacekidlabs.com";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        editor::create(self.params.clone(), self.view.clone())
    }

    fn initialize(&mut self, _layout: &AudioIOLayout, config: &BufferConfig, _context: &mut impl InitContext<Self>) -> bool {
        self.engine.set_sample_rate(config.sample_rate);
        true
    }

    fn reset(&mut self) {
        self.engine.reset();
    }

    fn process(&mut self, buffer: &mut Buffer, _aux: &mut AuxiliaryBuffers, context: &mut impl ProcessContext<Self>) -> ProcessStatus {
        self.engine.set(self.params.settings());
        let len = buffer.samples();
        let out = buffer.as_slice();
        let (left, rest) = out.split_at_mut(1);
        let (left, right) = (&mut *left[0], &mut *rest[0]);
        left.fill(0.0);
        right.fill(0.0);

        #[cfg(feature = "demo")]
        let (demo_events, demo_n) = self.demo_notes(len);
        #[cfg(not(feature = "demo"))]
        let (demo_events, demo_n): ([DemoEvent; 0], usize) = ([], 0);

        // The engine renders each stretch between events into the cleared buffer (its filter
        // runs over each stretch in turn).
        let mut pos = 0;
        let mut demo = demo_events[..demo_n].iter().peekable();
        let mut event = context.next_event();
        loop {
            let host_next = event.as_ref().map(|e| e.timing() as usize);
            let demo_next = demo.peek().map(|e| e.0);
            let next = match (host_next, demo_next) {
                (Some(a), Some(b)) => a.min(b),
                (a, b) => a.or(b).unwrap_or(len),
            }
            .min(len);
            if next > pos {
                self.engine.render(&mut left[pos..next], &mut right[pos..next]);
                pos = next;
            }
            if pos >= len {
                break;
            }
            if demo_next == Some(pos) {
                let &(_, note, on) = demo.next().unwrap();
                if on {
                    self.engine.note_on(note, 0, 0.75);
                } else {
                    self.engine.note_off(note, 0);
                }
                continue;
            }
            match event.take() {
                Some(NoteEvent::NoteOn { note, channel, velocity, .. }) => {
                    if velocity > 0.0 {
                        self.engine.note_on(note, channel, velocity);
                    } else {
                        self.engine.note_off(note, channel);
                    }
                }
                Some(NoteEvent::NoteOff { note, channel, .. }) => self.engine.note_off(note, channel),
                Some(NoteEvent::Choke { note, .. }) => self.engine.choke(Some(note)),
                Some(NoteEvent::MidiPitchBend { value, .. }) => self.engine.set_bend(value * 2.0 - 1.0),
                Some(NoteEvent::MidiCC { cc, value, .. }) => match cc {
                    1 => self.engine.set_wheel(value),
                    64 => self.engine.set_pedal(value >= 0.5),
                    120 | 123 => self.engine.choke(None),
                    _ => {}
                },
                Some(_) => {}
                None => break,
            }
            event = context.next_event();
        }

        for i in 0..len {
            let g = util::db_to_gain(self.params.output.smoothed.next());
            left[i] = limit(left[i] * g);
            right[i] = limit(right[i] * g);
        }

        if self.params.editor_state.is_open() {
            let connected = self.params.mts_esp.value() && self.engine.mts_connected();
            self.view.publish(&self.engine.snapshot, connected);
        }
        ProcessStatus::Normal
    }
}

#[cfg(feature = "demo")]
impl Coil {
    /// Dev only: slow chords that play themselves, so the standalone window has something to show.
    fn demo_notes(&mut self, len: usize) -> ([DemoEvent; 8], usize) {
        const CHORDS: [[u8; 3]; 4] = [[45, 52, 57], [43, 50, 59], [41, 48, 57], [40, 47, 55]];
        let step = 48_000 * 3;
        let mut out = [(0, 0, false); 8];
        let mut n = 0;
        for i in 0..len {
            let t = self.demo_t + i as u64;
            if t % step == 0 && n + 6 <= out.len() {
                let c = (t / step) as usize;
                if c > 0 {
                    for &note in &CHORDS[(c - 1) % 4] {
                        out[n] = (i, note, false);
                        n += 1;
                    }
                }
                for &note in &CHORDS[c % 4] {
                    out[n] = (i, note, true);
                    n += 1;
                }
            }
        }
        self.demo_t += len as u64;
        (out, n)
    }
}

impl ClapPlugin for Coil {
    const CLAP_ID: &'static str = "com.spacekidlabs.coil";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("A synth whose harmonics wind up and unwind");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::Instrument, ClapFeature::Synthesizer, ClapFeature::Stereo];
}

impl Vst3Plugin for Coil {
    const VST3_CLASS_ID: [u8; 16] = *b"SpKLCoilTwistSyn";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

nih_export_clap!(Coil);
nih_export_vst3!(Coil);
// The AU: scripts/bundle-au.py puts this same library in COIL.component.
#[cfg(target_os = "macos")]
clap_wrapper::export_auv2!();
