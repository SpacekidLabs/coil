# Changelog

## 0.1.3 (2026-12-30)

Fixes only. The sound is the same, and your projects and presets work as before.

- Clicking, scrolling, typing or closing the window at the exact moment a knob moves can no longer crash the DAW.
- Presets saved in a DAW that runs in a sandbox, such as GarageBand, now go in the same folder as from every other DAW, so they show up everywhere. The ones you saved before are still listed.
- If saving a preset fails, for example because the disk is full, the old one stays whole.
- On Windows, a preset can now have a name that Windows keeps for itself, such as “CON”.
- In the AU (Logic Pro, GarageBand, Ableton Live), the DAW now shows the right knob values after a project loads. Before, it could show the ones from before. The sound was right all along.
- In the AU, knob moves from the DAW always arrive. Before, some could get lost while sound was playing, one made just before saving could be missing from the project, and one made just before loading could change the loaded project.
- Removing the plugin while it still has work waiting in the background can no longer crash the DAW. This was mostly a risk in the VST3 on Linux.
- The open window uses less CPU when nothing moves.
- On Windows, the update banner now goes by the Windows build. Before, it could name a version that was only out for the Mac.
- On rare occasions, letters or digits in the window could stay invisible. They now come back by themselves.

## 0.1.2 (2026-12-23)

- MÖBIUS no longer clicks at the end of each sweep (#5). The flip now turns back over the next sweep, as it was meant to, so sounds with MÖBIUS move a little differently after the first one.
- Switching TAPE or MÖBIUS on no longer starts with a small click (#5).
- The × beside one of your own presets deletes it (#4). Before, it loaded the preset.

## 0.1.1 (2026-12-22)

Fixes for the AU (Logic Pro, GarageBand, Ableton Live). The sound is the same.

- The AU opens its window when the VST3 is loaded in the same session (#3). Before, it stayed without a window.
- The AU no longer crashes when a host asks for a control's current value as text.

## 0.1.0 (2026-12-21)

First public release.

- A synth whose harmonics wind up and unwind: Twist, Spin and Bright, with envelopes, an LFO, velocity and the mod wheel.
- Timbre: Series (All, No thirds, Möbius), Stretch and Ripple.
- Poly, Mono and Legato with Glide, stereo Spread, a low-pass filter and MTS-ESP tuning.
- EFFECTS page: a rack of five slots for DIODE, CHORUS, DELAY, REVERB, TAPE and MÖBIUS.
- 43 factory presets, your own presets, and RANDOM with a lock for the effects.
- A fully resizable window.
