# COIL

**A synth whose harmonics wind up and unwind.**

VST3 · CLAP · AU (macOS) · VST3 + CLAP (Windows) · by SpaceKidLabs

![COIL's editor](docs/editor.png)

The manual: [spacekidlabs.com/tools/coil/manual](https://spacekidlabs.com/tools/coil/manual)

## What it does

Every note is a sum of harmonics. Harmonic *n* has the level *n*^−σ and its phase turned by
τ · log *n*: the Dirichlet series term *n*^−*s* with *s* = σ + iτ, played as a waveform.

- **Twist** (τ). A held twist barely changes the sound. While it *moves*, harmonic *n* is pushed
  off its place by log *n*, so the harmonics chirp apart and snap back. The twist envelope
  (Env, Decay), velocity, the mod wheel and the LFO all move it.
- **Spin**: a steady twist speed. Harmonic *n* sits Spin · log *n* Hz off its place for as long as
  the note holds, so held notes beat and ring inharmonic.
- **Bright** (σ): up keeps the high harmonics loud, down is dark. Own envelope and velocity.
- **Timbre**: **Series** picks which harmonics exist (All, No thirds, or Möbius: only the
  square-free ones, signed by μ(n)); **Stretch** pulls the harmonics in (dull metal) or spreads
  them out (bells); **Ripple** carves formants across them that sweep at their own rate
  (Density, Sweep; Sweep 0 = a fixed vowel).
- Amp ADSR, Poly / Mono / Legato with Glide, stereo Spread, a low-pass filter, MTS-ESP tuning,
  pitch bend (±2), mod wheel, sustain pedal.

The window shows harmonics 1–16 as strands across the width, each as thick as it is loud,
sliding as it twists.

43 factory presets, 9 of them with effects. **SAVE** stores the faders as
your own preset in `~/Library/Audio/Presets/SpaceKidLabs/COIL`
(`%APPDATA%\Audio\Presets\SpaceKidLabs\COIL` on Windows).

## Effects

**SOUND | EFFECTS** in the header switches pages. EFFECTS is a rack of five slots under the
strands, empty by default. Click an empty slot to add any of six effects: the four free SpaceKidLabs
signature effects (DIODE, CHORUS, DELAY, REVERB) and COIL's own TAPE and MÖBIUS. Each effect sits in one slot at most. A slot has a mode menu, a picture, a big knob,
three small ones and MIX; the square switches it off, × takes it out, and dragging its grip onto
another slot swaps the two. The slots play left to right.

The signature effects' engines are in engines/ (see ENGINES-FROM.txt). Presets save the rack. Switching presets brings each
preset's rack; RANDOM rolls a random rack of up to three effects. **LOCK EFFECTS**
(the padlock under the strands, on both pages) keeps the rack through both; it is saved with the
session, not in presets.
Dev: `COIL_FX=1` (five effects) or `COIL_FX=2` (two) opens coil-demo on the rack; `COIL_POP=1`
with it opens the add menu.

![Effects page](docs/effects.png)

## Build

```
cargo xtask bundle coil --release
/usr/bin/python3 scripts/bundle-au.py   # the AU (COIL.component) from the same library
```

Tests: `cargo test --release`. Every factory preset renders a test phrase:
`COIL_RENDER_DIR=renders cargo test --release --test render -- --nocapture`.

Dev screenshot app: `cargo build --release --features demo --bin coil-demo`, run it with `-b dummy`.

Universal installer (not published by this script):

```
scripts/make-pkg.sh   # → target/pkg/COIL-<version>-universal.pkg
```

GPL-3.0-or-later. Third-party parts: see THIRD_PARTY.md.
