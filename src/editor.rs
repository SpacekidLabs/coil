//! COIL's editor (coil#3), look H "Strands" (coil#2): cream paper, black ink, one orange.
//! Each harmonic is a strand across the full width, waving at its own rate; as the twist moves,
//! harmonic n slides by log n, so the strands drift apart and line up again. Below, one row of
//! vertical faders in five groups. Laid out at 1160 × 780 and zoomed to the window.

use crate::engine::{series_sign, stretch_exponent, Series, Snapshot, SHOWN};
use crate::presets::{self, Library, FACTORY};
use crate::update_check::{BannerStyle, UpdateCheck};
use crate::view::View;
use crate::fx::{self, KNOBS, SLOTS, SPECS};
use crate::{CoilParams, SeriesChoice, Voicing};
use nih_plug::prelude::*;
use nih_plug_egui::{create_egui_editor, egui::*, EguiState};
use std::{f32::consts::TAU, sync::Arc, time::Duration};

const PAPER: Color32 = Color32::from_rgb(239, 235, 227);
const SHEET: Color32 = Color32::from_rgb(247, 244, 238);
const INK: Color32 = Color32::from_rgb(27, 27, 27);
const ORANGE: Color32 = Color32::from_rgb(255, 90, 31);
const TRACK: Color32 = Color32::from_rgb(207, 200, 187);
const GREY: Color32 = Color32::from_rgb(128, 122, 112);
const FAINT: Color32 = Color32::from_rgb(190, 183, 171);

pub const WIDTH: f32 = 1320.;
pub const HEIGHT: f32 = 780.;
const MIN_WIDTH: f32 = 924.;
const MAX_WIDTH: f32 = 2640.;
/// Left margin and the width everything sits in.
const MARGIN: f32 = 36.;
const CONTENT_W: f32 = WIDTH - 2. * MARGIN;

/// The user's presets shown in the menu at most; past that, ‹ › page through them.
const USER_ROWS: usize = 24;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Sound,
    Effects,
}

/// A menu over the rack.
#[derive(Clone, Copy, PartialEq)]
enum Pop {
    None,
    /// The add menu for an empty slot.
    Add(usize),
    /// A slot's mode list.
    Mode(usize),
}

struct Ui_ {
    /// SOUND or EFFECTS: which row of faders shows under the strands.
    page: Page,
    /// The rack slot being dragged to another slot, if any.
    drag: Option<usize>,
    /// The rack's open menu, if any.
    pop: Pop,
    /// Each strand's height as drawn: rises at once, falls slowly.
    shown: [f32; SHOWN],
    menu: bool,
    /// The page of your presets shown in the preset menu.
    user_page: usize,
    rng: u32,
    library: Library,
    naming: Option<String>,
}

impl Default for Ui_ {
    fn default() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(1);
        let page = if cfg!(feature = "demo") && std::env::var("COIL_FX").is_ok() { Page::Effects } else { Page::Sound };
        // Dev only: COIL_POP=add opens the add menu on slot 3 (screenshots).
        let pop = if cfg!(feature = "demo") && std::env::var("COIL_POP").is_ok() { Pop::Add(2) } else { Pop::None };
        Self { page, drag: None, pop, shown: [0.0; SHOWN], menu: false, user_page: 0, rng: seed | 1, library: Library::user(), naming: None }
    }
}

impl Ui_ {
    fn rand(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x as f32 / u32::MAX as f32
    }
}

pub fn create(p: Arc<CoilParams>, view: Arc<View>) -> Option<Box<dyn Editor>> {
    let window = p.editor_state.clone();
    create_egui_editor(
        p.editor_state.clone(),
        (Ui_::default(), UpdateCheck::new("coil", "COIL", env!("CARGO_PKG_VERSION"))),
        |ctx, _| style(ctx),
        move |ctx, setter, (state, update)| {
            ctx.request_repaint_after(Duration::from_millis(16));
            let zoom = zoom_for(window.size().0);
            if (ctx.zoom_factor() - zoom).abs() > f32::EPSILON {
                ctx.set_zoom_factor(zoom);
            }
            let snap = view.read();
            let mts = view.mts();
            CentralPanel::default()
                .frame(Frame::NONE.fill(PAPER))
                .show(ctx, |ui| show(ui, setter, &p, state, &snap, mts));
            resize_corner(ctx, &window);
            update.show(ctx, BannerStyle { fill: SHEET, ink: INK, accent: ORANGE, line: INK });
        },
    )
}

fn style(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "grotesk".into(),
        Arc::new(FontData::from_static(include_bytes!("../assets/fonts/space-grotesk-latin-700-normal.ttf"))),
    );
    // Space Grotesk first; egui's own fonts stay behind it for ‹ › σ τ and the like.
    fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "grotesk".into());
    // Space Mono, only for the SpaceKidLabs logo.
    fonts.font_data.insert(
        "mono".into(),
        Arc::new(FontData::from_static(include_bytes!("../assets/fonts/space-mono-latin-400-normal.ttf"))),
    );
    fonts.families.insert(FontFamily::Name("mono".into()), vec!["mono".into()]);
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.visuals = Visuals::light();
    style.visuals.override_text_color = Some(INK);
    style.visuals.panel_fill = PAPER;
    style.visuals.window_fill = SHEET;
    style.visuals.window_stroke = Stroke::new(2., INK);
    style.visuals.window_corner_radius = CornerRadius::ZERO;
    style.visuals.menu_corner_radius = CornerRadius::ZERO;
    style.visuals.selection.bg_fill = ORANGE.gamma_multiply(0.35);
    ctx.set_style(style);
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
}

fn text(ui: &Ui, pos: Pos2, align: Align2, s: impl ToString, size: f32, color: Color32) {
    ui.painter().text(pos, align, s, FontId::proportional(size), color);
}

/// A flat text button: orange block when on.
fn button(ui: &mut Ui, r: Rect, label: &str, on: bool, id: &str) -> Response {
    let resp = ui.interact(r, ui.id().with(id), Sense::click());
    if on {
        ui.painter().rect_filled(r, 0, ORANGE);
    } else if resp.hovered() {
        ui.painter().rect_filled(r, 0, TRACK.gamma_multiply(0.6));
    }
    text(ui, r.center(), Align2::CENTER_CENTER, label, 14., if on { Color32::WHITE } else { INK });
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

fn set<P: Param>(setter: &ParamSetter, p: &P, v: P::Plain) {
    setter.begin_set_parameter(p);
    setter.set_parameter(p, v);
    setter.end_set_parameter(p);
}

/// A vertical fader: drag up/down (Shift fine), scroll, double-click resets. `bipolar` fills
/// from the middle. The cap is orange for the twist group.
#[allow(clippy::too_many_arguments)]
fn fader<P: Param>(ui: &mut Ui, setter: &ParamSetter, p: &P, x: f32, top: f32, bottom: f32, label: &str, hint: &str, accent: bool, bipolar: bool) {
    fader_dim(ui, setter, p, x, top, bottom, label, hint, accent, bipolar, false)
}

/// The same fader, drawn pale when `dim` (its effect is off).
#[allow(clippy::too_many_arguments)]
fn fader_dim<P: Param>(ui: &mut Ui, setter: &ParamSetter, p: &P, x: f32, top: f32, bottom: f32, label: &str, hint: &str, accent: bool, bipolar: bool, dim: bool) {
    let rect = Rect::from_min_max(pos2(x - 20., top - 10.), pos2(x + 20., bottom + 10.));
    let response = ui.interact(rect, ui.id().with(p.name()), Sense::click_and_drag());
    let drag_id = response.id.with("drag");
    let height = bottom - top;
    if response.drag_started() {
        setter.begin_set_parameter(p);
        let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or(rect.center());
        ui.data_mut(|d| d.insert_temp(drag_id, (p.unmodulated_normalized_value(), origin)));
    }
    if response.dragged() || response.drag_stopped() {
        let fine = ui.input(|i| i.modifiers.shift);
        if let (Some((value, prev)), Some(pos)) = (ui.data(|d| d.get_temp::<(f32, Pos2)>(drag_id)), response.interact_pointer_pos()) {
            let dy = prev.y - pos.y;
            let value = (value + dy / height * if fine { 0.15 } else { 1.0 }).clamp(0., 1.);
            setter.set_parameter_normalized(p, value);
            ui.data_mut(|d| d.insert_temp(drag_id, (value, pos)));
        }
    }
    if response.drag_stopped() {
        setter.end_set_parameter(p);
        ui.data_mut(|d| d.remove::<(f32, Pos2)>(drag_id));
    }
    if response.hovered() {
        let scroll = ui.input(|i| i.raw_scroll_delta.y);
        if scroll != 0. {
            let sens = if ui.input(|i| i.modifiers.shift) { 0.0002 } else { 0.0015 };
            setter.begin_set_parameter(p);
            setter.set_parameter_normalized(p, (p.unmodulated_normalized_value() + scroll * sens).clamp(0., 1.));
            setter.end_set_parameter(p);
        }
    }
    if response.double_clicked() {
        set(setter, p, p.default_plain_value());
    }

    let v = p.unmodulated_normalized_value();
    let painter = ui.painter();
    let y = bottom - height * v;
    let track = Stroke::new(6., TRACK);
    painter.line_segment([pos2(x, top), pos2(x, bottom)], track);
    let from = if bipolar { bottom - height * 0.5 } else { bottom };
    if (from - y).abs() > 0.5 {
        painter.line_segment([pos2(x, from), pos2(x, y)], Stroke::new(6., if dim { FAINT } else { INK }));
    }
    if bipolar {
        painter.line_segment([pos2(x - 7., from), pos2(x + 7., from)], Stroke::new(1., GREY));
    }
    let active = response.hovered() || response.dragged();
    let cap = Rect::from_center_size(pos2(x, y), vec2(if active { 32. } else { 28. }, 12.));
    painter.rect_filled(cap, 0, if dim { FAINT } else if accent { ORANGE } else { INK });
    text(ui, pos2(x, bottom + 22.), Align2::CENTER_CENTER, label, 10., if dim { FAINT } else { INK });
    text(ui, pos2(x, bottom + 38.), Align2::CENTER_CENTER, p.normalized_value_to_string(v, true), 10., if active { ORANGE } else if dim { FAINT } else { GREY });
    response
        .on_hover_cursor(CursorIcon::ResizeVertical)
        .on_hover_text(format!("{hint}\nDrag or scroll · Shift for fine control · Double-click resets"));
}

fn show(ui: &mut Ui, setter: &ParamSetter, p: &CoilParams, st: &mut Ui_, snap: &Snapshot, mts: bool) {
    let o = ui.max_rect().min;
    let at = |x: f32, y: f32| o + vec2(x, y);
    let rect = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(at(x, y), vec2(w, h));

    // ── Header ──────────────────────────────────────────────
    let coil = ui.painter().text(at(36., 52.), Align2::LEFT_CENTER, "COIL", FontId::proportional(64.), INK);
    // Logo round pick B: a hairline, then the SpaceKidLabs logo with an orange mark and LABS.
    let ty = coil.center().y;
    let rule_x = coil.max.x + 18.;
    ui.painter().line_segment([pos2(rule_x, ty - 22.), pos2(rule_x, ty + 22.)], Stroke::new(1., INK.gamma_multiply(0.45)));
    let logo_end = spacekidlabs(ui, pos2(rule_x + 14., ty), 0.5, ORANGE, INK);
    // The preset controls start after the logo.
    let sx = (logo_end - o.x + 28.).max(230.) - 230.;

    let current = p.preset.read().map(|s| s.clone()).unwrap_or_default();
    let total = FACTORY.len() + st.library.entries.len();
    let index = FACTORY
        .iter()
        .position(|f| f.name == current)
        .or_else(|| st.library.entries.iter().position(|(u, _)| u.name == current).map(|i| FACTORY.len() + i));
    let load = |st: &Ui_, i: usize| {
        if let Some(f) = FACTORY.get(i) {
            presets::load(setter, p, f, f.name);
        } else if let Some((u, _)) = st.library.entries.get(i - FACTORY.len()) {
            presets::load(setter, p, &u.values, &u.name);
        }
    };
    let step = |d: i32| -> usize { (index.map(|i| i as i32 + d).unwrap_or(0)).rem_euclid(total as i32) as usize };
    if button(ui, rect(sx + 230., 36., 28., 32.), "‹", false, "prev").clicked() {
        load(st, step(-1));
    }
    let name_rect = rect(sx + 262., 36., 230., 32.);
    let mut name_resp = None;
    let mut save_now = false;
    if let Some(name) = st.naming.as_mut() {
        ui.painter().rect_filled(name_rect, 0, SHEET);
        ui.painter().line_segment([name_rect.left_bottom(), name_rect.right_bottom()], Stroke::new(2., ORANGE));
        let edit = ui.put(
            name_rect.shrink2(vec2(8., 7.)),
            TextEdit::singleline(name)
                .font(FontId::proportional(14.))
                .hint_text("name, then Enter")
                .frame(false)
                .char_limit(40)
                .text_color(INK),
        );
        if !edit.has_focus() && !edit.lost_focus() {
            edit.request_focus();
        }
        if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            save_now = true;
        } else if ui.input(|i| i.key_pressed(Key::Escape)) {
            st.naming = None;
        }
    } else {
        let resp = ui.interact(name_rect, ui.id().with("name"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if resp.hovered() || st.menu {
            ui.painter().rect_filled(name_rect, 0, TRACK.gamma_multiply(0.5));
        }
        let label = match index {
            Some(i) if i >= FACTORY.len() => format!("★ {current}"),
            _ => current.to_uppercase(),
        };
        text(ui, name_rect.center(), Align2::CENTER_CENTER, label, 15., INK);
        if resp.clicked() {
            st.menu = !st.menu;
        }
        name_resp = Some(resp);
    }
    if button(ui, rect(sx + 496., 36., 28., 32.), "›", false, "next").clicked() {
        load(st, step(1));
    }
    let saving = st.naming.is_some();
    if button(ui, rect(sx + 536., 36., 64., 32.), "SAVE", saving, "save")
        .on_hover_text("Save the faders as your own preset. Type a name, then Enter (Esc cancels).")
        .clicked()
    {
        if saving {
            save_now = true;
        } else {
            let start = if index.is_some_and(|i| i >= FACTORY.len()) { current.clone() } else { String::new() };
            st.naming = Some(start);
            st.menu = false;
        }
    }
    if save_now {
        if let Some(name) = st.naming.take() {
            if let Some(saved) = st.library.save(&name, &presets::capture(p)) {
                if let Ok(mut cur) = p.preset.write() {
                    *cur = saved;
                }
            }
        }
    }
    if button(ui, rect(sx + 604., 36., 82., 32.), "RANDOM", false, "random")
        .on_hover_text("A random but playable sound, and a random rack of up to three effects (unless LOCK EFFECTS is on).")
        .clicked()
    {
        let preset = presets::random(|| st.rand(), "Random");
        presets::load(setter, p, &preset, "Random");
    }

    let voicing = p.voicing.value();
    for (i, (label, v, hint)) in [
        ("POLY", Voicing::Poly, "Up to 8 notes at once."),
        ("MONO", Voicing::Mono, "One note; every key starts the envelopes again. Glide slides between keys."),
        ("LEGATO", Voicing::Legato, "One note; keys played over a held key only slide (Glide), no new attack."),
    ]
    .into_iter()
    .enumerate()
    {
        if button(ui, rect(976. + i as f32 * 72., 36., 68., 32.), label, voicing == v, label).on_hover_text(hint).clicked() {
            set(setter, &p.voicing, v);
        }
    }
    let mts_on = p.mts_esp.value();
    if button(ui, rect(1194., 36., 90., 32.), "MTS-ESP", mts_on, "mts")
        .on_hover_text(if !mts_on {
            "Off: keys play 12-TET."
        } else if mts {
            "On: following the MTS-ESP master's tuning."
        } else {
            "On, but no MTS-ESP master is running: keys play 12-TET."
        })
        .clicked()
    {
        set(setter, &p.mts_esp, !mts_on);
    }
    if mts && mts_on {
        text(ui, at(1239., 78.), Align2::CENTER_CENTER, "MASTER FOUND", 9., ORANGE);
    }

    // SOUND | EFFECTS: swaps the row of faders; the strands stay.
    let seg = rect(sx + 700., 36., 140., 32.);
    ui.painter().rect_stroke(seg, 0, Stroke::new(2., INK), StrokeKind::Inside);
    for (j, (label, page, hint)) in [
        ("SOUND", Page::Sound, "The coil's faders."),
        ("EFFECTS", Page::Effects, "Up to five effects after the coil. Click an empty slot to add one; drag a slot's number to move it."),
    ]
    .into_iter()
    .enumerate()
    {
        let r = if j == 0 { Rect::from_min_size(seg.min, vec2(60., 32.)) } else { Rect::from_min_max(seg.min + vec2(60., 0.), seg.max) };
        let on = st.page == page;
        let resp = ui.interact(r, ui.id().with(("page", j)), Sense::click());
        if on {
            ui.painter().rect_filled(r, 0, INK);
        } else if resp.hovered() {
            ui.painter().rect_filled(r.shrink(2.), 0, TRACK.gamma_multiply(0.6));
        }
        // Lit when an effect is on, so it shows from the SOUND page too.
        let lit = j == 1 && p.fx_settings().slots.iter().any(|s| s.kind.is_some() && s.s.on);
        text(ui, r.center(), Align2::CENTER_CENTER, label, 12., if on { PAPER } else { INK });
        if lit {
            ui.painter().circle_filled(pos2(r.max.x - 7., r.min.y + 7.), 3., ORANGE);
        }
        if resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(hint).clicked() {
            st.page = page;
            st.drag = None;
            st.pop = Pop::None;
        }
    }

    // ── Strands ─────────────────────────────────────────────
    // On EFFECTS the strands make room for the rack (layout 1 "Under the strands").
    let area = rect(MARGIN, 92., CONTENT_W, if st.page == Page::Effects { 222. } else { 450. });
    let chain = (st.page == Page::Effects).then(|| chain_text(p));
    draw_strands(ui, area, p, st, snap, chain);
    lock_toggle(ui, setter, p, pos2(area.min.x + 52., area.max.y + 14.));

    if st.page == Page::Effects {
        effects_row(ui, setter, p, st);
        if st.menu {
            preset_menu(ui, setter, p, st, name_rect, index, name_resp.as_ref(), &load);
        }
        return;
    }

    // ── Faders ──────────────────────────────────────────────
    let top = 604.;
    let bottom = 724.;
    let gap = 22.;
    let series_w = 78.;
    let count = 25.;
    let pitch = (CONTENT_W - 5. * gap - series_w) / count;
    // (fader, label, hint, orange cap, from the middle, starts a group)
    let rows: [(&FloatParam, &str, &str, bool, bool, Option<&str>); 25] = [
        (&p.twist, "TWIST", "τ at rest. Heard when it moves: try the LFO or the wheel.", true, false, Some("TWIST")),
        (&p.twist_env, "ENV", "Twist added at each note's start, unwinding over Decay: a chirp.", true, true, None),
        (&p.twist_decay, "DECAY", "How long the twist envelope takes to unwind.", true, false, None),
        (&p.twist_vel, "VEL", "Twist added by playing harder, held for the whole note.", true, false, None),
        (&p.twist_wheel, "WHEEL", "Twist added by the mod wheel: move the wheel to hear it chirp.", true, false, None),
        (&p.spin, "SPIN", "Steady twist speed: harmonic n sits Spin · log n Hz off. Held notes beat and ring.", true, true, None),
        (&p.lfo_rate, "RATE", "How fast the LFO winds and unwinds the twist.", false, false, Some("LFO")),
        (&p.lfo_depth, "DEPTH", "How far the LFO turns the twist each way.", false, false, None),
        (&p.bright, "BRIGHT", "σ: up keeps the high harmonics loud, down is dark.", false, false, Some("BRIGHT")),
        (&p.bright_env, "ENV", "Brighter (up) or darker (down) at each note's start, fading over Decay.", false, true, None),
        (&p.bright_decay, "DECAY", "How long the bright envelope takes to fade.", false, false, None),
        (&p.bright_vel, "VEL", "Brighter when played harder.", false, false, None),
        (&p.stretch, "STRETCH", "Where the harmonics sit: down pulls them in (dull metal), up spreads them out (bells). Middle: normal.", false, true, Some("TIMBRE")),
        (&p.ripple, "RIPPLE", "Formants: a ripple across the harmonics (vowel-ish, phaser-like). 0 = off.", false, false, None),
        (&p.ripple_density, "DENSITY", "How close together the ripple's formants are.", false, false, None),
        (&p.ripple_rate, "SWEEP", "How fast the formants sweep. 0 holds them still: a fixed vowel.", false, false, None),
        (&p.attack, "A", "Attack.", false, false, Some("AMP")),
        (&p.decay, "D", "Decay to the sustain level.", false, false, None),
        (&p.sustain, "S", "Sustain level while the key is held.", false, false, None),
        (&p.release, "R", "Release after the key lets go.", false, false, None),
        (&p.glide, "GLIDE", "Mono and Legato: how long a slide between keys takes.", false, false, None),
        (&p.spread, "SPREAD", "Harmonics spread left and right.", false, false, Some("OUT")),
        (&p.cutoff, "FILTER", "Low-pass filter after the coil.", false, false, None),
        (&p.reso, "RESO", "The filter's resonance.", false, false, None),
        (&p.output, "OUT", "Level. A soft limit keeps it under 0 dB.", false, false, None),
    ];
    let mut x = MARGIN + pitch * 0.5;
    for (i, (param, label, hint, accent, bipolar, group)) in rows.into_iter().enumerate() {
        if let Some(name) = group {
            if i > 0 {
                x += gap;
            }
            text(ui, at(x - 14., top - 22.), Align2::LEFT_CENTER, name, 13., ORANGE);
            if name == "TIMBRE" {
                // The series switch: which harmonics exist.
                let series = p.series.value();
                for (j, (label, v, hint)) in [
                    ("ALL", SeriesChoice::All, "Every harmonic."),
                    ("NO 3RDS", SeriesChoice::NoThirds, "Every third harmonic gone: hollow."),
                    ("MÖBIUS", SeriesChoice::Mobius, "Only square-free harmonics, each signed by the Möbius function μ(n): reedy, odd."),
                ]
                .into_iter()
                .enumerate()
                {
                    let r = rect(x - pitch * 0.5, top - 4. + j as f32 * 40., series_w - 8., 32.);
                    let on = series == v;
                    let resp = ui.interact(r, ui.id().with(("series", j)), Sense::click());
                    if on {
                        ui.painter().rect_filled(r, 0, INK);
                    } else if resp.hovered() {
                        ui.painter().rect_filled(r, 0, TRACK.gamma_multiply(0.6));
                    }
                    ui.painter().rect_stroke(r, 0, Stroke::new(1.5, INK), StrokeKind::Inside);
                    text(ui, r.center(), Align2::CENTER_CENTER, label, 11., if on { PAPER } else { INK });
                    if resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(hint).clicked() {
                        set(setter, &p.series, v);
                    }
                }
                text(ui, at(x - pitch * 0.5 + (series_w - 8.) * 0.5, bottom + 22.), Align2::CENTER_CENTER, "SERIES", 11., INK);
                x += series_w;
            }
        }
        fader(ui, setter, param, o.x + x, o.y + top, o.y + bottom, label, hint, accent, bipolar);
        x += pitch;
    }

    // Preset list, over everything: the factory set, and the user's beside it.
    if st.menu {
        preset_menu(ui, setter, p, st, name_rect, index, name_resp.as_ref(), &load);
    }
}

/// The rack in its order, for the line under the strands: "DIODE › CHORUS · TAPE OFF · 3 OF 5".
fn chain_text(p: &CoilParams) -> String {
    let s = p.fx_settings();
    let used: Vec<_> = s.slots.iter().filter_map(|sl| sl.kind.map(|k| (k, sl.s.on))).collect();
    if used.is_empty() {
        return format!("NO EFFECTS · ADD UP TO {SLOTS}");
    }
    let on: Vec<&str> = used.iter().filter(|u| u.1).map(|u| SPECS[u.0].name).collect();
    let off: Vec<&str> = used.iter().filter(|u| !u.1).map(|u| SPECS[u.0].name).collect();
    let mut t = if on.is_empty() { "ALL OFF".to_string() } else { on.join(" › ") };
    if !off.is_empty() && !on.is_empty() {
        t += &format!(" · {} OFF", off.join(" "));
    }
    format!("{t} · {} OF {SLOTS}", used.len())
}

/// LOCK EFFECTS, beside the version under the strands (on both pages): a padlock and the words,
/// orange when locked.
fn lock_toggle(ui: &mut Ui, setter: &ParamSetter, p: &CoilParams, at: Pos2) {
    let on = p.fx_lock.value();
    let r = Rect::from_min_size(at - vec2(4., 9.), vec2(112., 18.));
    let resp = ui.interact(r, ui.id().with("fx_lock"), Sense::click());
    let ink = if on { ORANGE } else if resp.hovered() { INK } else { GREY };
    // Padlock: body and shackle (open when unlocked).
    let body = Rect::from_min_size(at + vec2(0., -3.), vec2(10., 8.));
    ui.painter().rect_filled(body, 1, ink);
    let c = pos2(body.center().x, body.top());
    let lift = if on { 0. } else { -2.5 };
    let pts: Vec<Pos2> = (0..=12)
        .map(|q| {
            let a = std::f32::consts::PI * (1. + q as f32 / 12.);
            c + vec2(a.cos() * 3.4, a.sin() * 3.8 + lift)
        })
        .collect();
    ui.painter().add(Shape::line(pts, Stroke::new(1.6, ink)));
    if !on {
        ui.painter().line_segment([c + vec2(3.4, lift), c + vec2(3.4, 0.)], Stroke::new(1.6, ink));
    }
    text(ui, at + vec2(16., 0.), Align2::LEFT_CENTER, "LOCK EFFECTS", 10., ink);
    if resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(if on {
            "Locked: switching presets and RANDOM keep the effects rack. Click to unlock."
        } else {
            "Unlocked: each preset brings its own effects, RANDOM rolls new ones. Click to keep the rack as it is."
        })
        .clicked()
    {
        set(setter, &p.fx_lock, !on);
    }
}

/// Six dots: the handle you drag a slot by.
fn grip(ui: &Ui, at: Pos2, color: Color32) {
    for row in 0..3 {
        for col in 0..2 {
            ui.painter().circle_filled(at + vec2(col as f32 * 4., row as f32 * 4. - 4.), 1.2, color);
        }
    }
}

// The rack's geometry (layout 1 "Under the strands", NAPKIN "COIL · effects rack").
const RACK_TOP: f32 = 344.;
const RACK_BOTTOM: f32 = 766.;
const RACK_GAP: f32 = 12.;
const SLOT_W: f32 = (CONTENT_W - (SLOTS as f32 - 1.) * RACK_GAP) / SLOTS as f32;
const MIX_H: f32 = 44.;

fn slot_rect(o: Pos2, i: usize) -> Rect {
    Rect::from_min_max(o + vec2(MARGIN + i as f32 * (SLOT_W + RACK_GAP), RACK_TOP), o + vec2(MARGIN + i as f32 * (SLOT_W + RACK_GAP) + SLOT_W, RACK_BOTTOM))
}

/// A knob or slider: drag (Shift fine), scroll, double-click resets (as in MULTI).
fn drag_param<P: Param>(ui: &mut Ui, rect: Rect, id: impl std::hash::Hash, p: &P, setter: &ParamSetter, vertical: bool, hint: &str) -> Response {
    let response = ui.interact(rect, ui.id().with(("drag", id)), Sense::click_and_drag());
    let drag_id = response.id.with("v");
    if response.drag_started() {
        setter.begin_set_parameter(p);
        ui.data_mut(|d| d.insert_temp(drag_id, p.unmodulated_normalized_value()));
    }
    if response.dragged() {
        let fine = if ui.input(|i| i.modifiers.shift) { 0.15 } else { 1. };
        let d = response.drag_delta();
        let step = if vertical { -d.y / 160. } else { d.x / rect.width().max(80.) } * fine;
        let v = (ui.data(|d| d.get_temp::<f32>(drag_id)).unwrap_or(0.) + step).clamp(0., 1.);
        ui.data_mut(|d| d.insert_temp(drag_id, v));
        setter.set_parameter_normalized(p, v);
    }
    if response.drag_stopped() {
        setter.end_set_parameter(p);
    }
    if response.hovered() {
        let scroll = ui.input(|i| i.raw_scroll_delta.y);
        if scroll != 0. {
            let s = if ui.input(|i| i.modifiers.shift) { 0.0002 } else { 0.002 };
            setter.begin_set_parameter(p);
            setter.set_parameter_normalized(p, (p.unmodulated_normalized_value() + scroll * s).clamp(0., 1.));
            setter.end_set_parameter(p);
        }
        ui.ctx().set_cursor_icon(if vertical { CursorIcon::ResizeVertical } else { CursorIcon::ResizeHorizontal });
    }
    response.on_hover_text(format!("{hint}\nDrag or scroll · Shift for fine control · Double-click resets"))
}

/// A knob: a 270° track, the value as an orange arc (from the middle for ± knobs), an ink
/// ring and pointer.
fn knob(ui: &Ui, c: Pos2, rad: f32, v: f32, both: bool, hot: bool, dim: bool) {
    let pi = std::f32::consts::PI;
    let a0 = -225f32.to_radians();
    let w = if rad > 24. { 5. } else { 3. };
    let arc = |from: f32, to: f32| -> Vec<Pos2> {
        let (from, to) = if to < from { (to, from) } else { (from, to) };
        let n = ((to - from) / 0.06).ceil().max(2.) as usize;
        (0..=n).map(|i| { let a = from + (to - from) * i as f32 / n as f32; c + vec2(a.cos(), a.sin()) * rad }).collect()
    };
    let ink = if dim { FAINT } else { INK };
    ui.painter().add(Shape::line(arc(a0, a0 + 1.5 * pi), Stroke::new(w, TRACK)));
    let a1 = a0 + v.clamp(0., 1.) * 1.5 * pi;
    let from = if both { -pi / 2. } else { a0 };
    if (a1 - from).abs() > 0.01 {
        ui.painter().add(Shape::line(arc(from, a1), Stroke::new(w, if dim { FAINT } else { ORANGE })));
    }
    let inner = rad * 0.72;
    ui.painter().circle_stroke(c, inner, Stroke::new(if rad > 24. { 4. } else { 2.5 }, ink));
    ui.painter().line_segment([c, c + vec2(a1.cos(), a1.sin()) * inner], Stroke::new(if hot { 4.5 } else if rad > 24. { 4. } else { 2.5 }, ink));
}

/// The EFFECTS page: five slots under the strands. A full slot: grip + number + name, on/off
/// square and × (take it out), the mode menu, a picture of what its knobs do, the big knob, three
/// small ones and MIX. An empty slot: + ADD EFFECT, click for the menu.
/// Drag a slot's grip onto another slot to swap them.
fn effects_row(ui: &mut Ui, setter: &ParamSetter, p: &CoilParams, st: &mut Ui_) {
    let o = ui.max_rect().min;
    let rack = p.fx_settings();
    let first_empty = rack.slots.iter().position(|s| s.kind.is_none());
    let pointer = ui.input(|i| i.pointer.hover_pos());
    let mut opened = false;

    for i in 0..SLOTS {
        let r = slot_rect(o, i);
        let sp = &p.slots[i];
        let Some(k) = sp.kind() else {
            // Empty: dashed outline, + ADD EFFECT.
            let resp = ui.interact(r, ui.id().with(("add", i)), Sense::click());
            let hot = resp.hovered() || st.pop == Pop::Add(i) || (st.drag.is_some() && pointer.is_some_and(|q| r.contains(q)));
            let line = if hot { ORANGE } else { FAINT };
            dashed_rect(ui, r, line);
            text(ui, r.min + vec2(12., 14.), Align2::LEFT_CENTER, i + 1, 10., FAINT);
            let main = first_empty == Some(i) || hot;
            let ink = if main { INK } else { FAINT };
            let c = r.center();
            ui.painter().line_segment([c + vec2(-11., -16.), c + vec2(11., -16.)], Stroke::new(4., ink));
            ui.painter().line_segment([c + vec2(0., -27.), c + vec2(0., -5.)], Stroke::new(4., ink));
            text(ui, c + vec2(0., 16.), Align2::CENTER_CENTER, "ADD EFFECT", 13., ink);
            if main {
                text(ui, c + vec2(0., 34.), Align2::CENTER_CENTER, "click to pick one", 10., GREY);
            }
            if resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Add an effect to this slot.").clicked() {
                st.pop = if st.pop == Pop::Add(i) { Pop::None } else { Pop::Add(i) };
                opened = true;
            }
            continue;
        };
        let spec = &SPECS[k];
        let set_ = sp.setting().s;
        let on = set_.on;
        let dim = !on;
        let dragging = st.drag == Some(i);
        let ink = if dim { FAINT } else { INK };
        ui.painter().rect_filled(r, 0, SHEET);
        ui.painter().rect_stroke(r, 0, Stroke::new(2., if dragging { ORANGE } else if dim { FAINT } else { INK }), StrokeKind::Inside);
        if st.drag.is_some() && !dragging && pointer.is_some_and(|q| r.contains(q)) {
            ui.painter().rect_stroke(r.shrink(3.), 0, Stroke::new(2., ORANGE), StrokeKind::Inside);
        }

        // Title: grip + number + name (the drag handle), on/off, ×.
        let ty = r.top() + 20.;
        let handle = Rect::from_min_max(pos2(r.left() + 6., ty - 12.), pos2(r.right() - 58., ty + 12.));
        let hr = ui.interact(handle, ui.id().with(("slotdrag", i)), Sense::click_and_drag());
        grip(ui, pos2(r.left() + 14., ty), if hr.hovered() || dragging { INK } else { FAINT });
        text(ui, pos2(r.left() + 28., ty), Align2::LEFT_CENTER, i + 1, 10., GREY);
        text(ui, pos2(r.left() + 40., ty), Align2::LEFT_CENTER, spec.name, 16., if dim { FAINT } else { ORANGE });
        if hr.drag_started() {
            st.drag = Some(i);
            st.pop = Pop::None;
        }
        if hr.drag_stopped() {
            if let (Some(from), Some(pos)) = (st.drag.take(), pointer.or(hr.interact_pointer_pos())) {
                if let Some(to) = (0..SLOTS).find(|&j| slot_rect(o, j).contains(pos)) {
                    if to != from {
                        let (a, b) = (p.slots[from].setting(), p.slots[to].setting());
                        presets::set_slot(setter, &p.slots[from], &b);
                        presets::set_slot(setter, &p.slots[to], &a);
                    }
                }
            }
        }
        hr.on_hover_cursor(CursorIcon::Grab).on_hover_text("Drag onto another slot to swap them.");

        let sw = Rect::from_center_size(pos2(r.right() - 40., ty), vec2(15., 15.));
        let swr = ui.interact(sw.expand(4.), ui.id().with(("slot_on", i)), Sense::click());
        if on {
            ui.painter().rect_filled(sw, 0, ORANGE);
        } else {
            ui.painter().rect_stroke(sw, 0, Stroke::new(2., if swr.hovered() { INK } else { GREY }), StrokeKind::Inside);
        }
        if swr.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(if on { "On: click to switch off." } else { "Off: click to switch on." }).clicked() {
            set(setter, &sp.on, !on);
        }
        let xr = Rect::from_center_size(pos2(r.right() - 16., ty), vec2(18., 18.));
        let xresp = ui.interact(xr, ui.id().with(("slot_x", i)), Sense::click());
        text(ui, xr.center(), Align2::CENTER_CENTER, "×", 17., if xresp.hovered() { ORANGE } else { GREY });
        if xresp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Take this effect out of the rack.").clicked() {
            set(setter, &sp.fx, 0);
            st.pop = Pop::None;
        }

        // Mode menu (TAPE and MÖBIUS have one mode: no menu).
        if spec.modes.len() > 1 {
            let label = spec.modes[set_.mode];
            let g = ui.painter().layout_no_wrap(label.to_string(), FontId::proportional(11.), ink);
            let chip = Rect::from_min_size(pos2(r.left() + 12., r.top() + 40.), vec2(g.size().x + 30., 22.));
            let cr = ui.interact(chip, ui.id().with(("mode", i)), Sense::click());
            let open = st.pop == Pop::Mode(i);
            if open {
                ui.painter().rect_filled(chip, 0, INK);
            } else if cr.hovered() {
                ui.painter().rect_filled(chip, 0, TRACK.gamma_multiply(0.6));
            }
            ui.painter().rect_stroke(chip, 0, Stroke::new(1.5, ink), StrokeKind::Inside);
            let fg = if open { PAPER } else { ink };
            text(ui, chip.left_center() + vec2(8., 0.), Align2::LEFT_CENTER, label, 11., fg);
            let tri = chip.right_center() - vec2(11., 0.);
            ui.painter().add(Shape::convex_polygon(vec![tri + vec2(-4., -2.), tri + vec2(4., -2.), tri + vec2(0., 3.)], fg, Stroke::NONE));
            if cr.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(spec.mode_hints[set_.mode]).clicked() {
                st.pop = if open { Pop::None } else { Pop::Mode(i) };
                opened = true;
            }
        }

        // The picture: what the knobs do.
        let pic = Rect::from_min_size(pos2(r.left() + 12., r.top() + 72.), vec2(SLOT_W - 24., 50.));
        ui.painter().rect_filled(pic, 0, PAPER);
        ui.painter().rect_stroke(pic, 0, Stroke::new(1.5, TRACK), StrokeKind::Inside);
        let kv: [f32; KNOBS] = std::array::from_fn(|j| sp.knob(j).unmodulated_normalized_value());
        let t = ui.input(|inp| inp.time) as f32;
        picture(ui, pic.shrink2(vec2(7., 6.)), k, kv, set_.mode, if on { t } else { 0. }, ink);

        // The big knob, then three small.
        for j in 0..KNOBS {
            let kn = &spec.knobs[j];
            let param = sp.knob(j);
            let (c, rad, hit) = if j == 0 {
                let c = pos2(r.center().x, r.top() + 184.);
                (c, 38., Rect::from_center_size(c + vec2(0., 20.), vec2(SLOT_W - 24., 120.)))
            } else {
                let c = pos2(r.left() + SLOT_W * (j as f32 * 2. - 1.) / 6., r.top() + 306.);
                (c, 16., Rect::from_center_size(c + vec2(0., 14.), vec2(SLOT_W / 3., 62.)))
            };
            let resp = drag_param(ui, hit, ("k", i, j), param, setter, true, kn.hint);
            if resp.double_clicked() {
                setter.begin_set_parameter(param);
                setter.set_parameter_normalized(param, crate::knob_norm(kn, kn.def));
                setter.end_set_parameter(param);
            }
            let hot = resp.hovered() || resp.dragged();
            knob(ui, c, rad, param.unmodulated_normalized_value(), kn.min < 0. && kn.max > 0., hot, dim);
            let value = fx::text(kn.fmt, set_.k[j]);
            if j == 0 {
                text(ui, c + vec2(0., 54.), Align2::CENTER_CENTER, kn.name, 11., ink);
                text(ui, c + vec2(0., 74.), Align2::CENTER_CENTER, value, 20., if hot { ORANGE } else { ink });
            } else {
                text(ui, c + vec2(0., 28.), Align2::CENTER_CENTER, kn.name, 9., ink);
                text(ui, c + vec2(0., 42.), Align2::CENTER_CENTER, value.replace(' ', " "), 11., if hot { ORANGE } else if dim { FAINT } else { GREY });
            }
        }

        // MIX along the bottom.
        let by = r.bottom() - MIX_H;
        ui.painter().line_segment([pos2(r.left(), by), pos2(r.right(), by)], Stroke::new(2., if dim { FAINT } else { INK }));
        let cy = by + MIX_H * 0.5;
        text(ui, pos2(r.left() + 12., cy), Align2::LEFT_CENTER, "MIX", 11., ink);
        let track = Rect::from_min_max(pos2(r.left() + 46., cy - 4.), pos2(r.right() - 64., cy + 4.));
        let resp = drag_param(ui, track.expand2(vec2(6., 10.)), ("mix", i), &sp.mix, setter, false, "Mix: dry ↔ this effect.");
        if resp.double_clicked() {
            set(setter, &sp.mix, spec.mix);
        }
        let v = sp.mix.unmodulated_normalized_value();
        ui.painter().rect_filled(track, 0, TRACK);
        ui.painter().rect_filled(Rect::from_min_max(track.min, pos2(track.left() + v * track.width(), track.bottom())), 0, ink);
        let hot = resp.hovered() || resp.dragged();
        ui.painter().rect_filled(Rect::from_center_size(pos2(track.left() + v * track.width(), cy), vec2(9., if hot { 22. } else { 20. })), 0, ink);
        text(ui, pos2(r.right() - 12., cy), Align2::RIGHT_CENTER, format!("{:.0}%", set_.mix), 14., if hot { ORANGE } else { ink });
    }

    // While dragging: the name under the pointer.
    if let (Some(from), Some(pos)) = (st.drag, pointer) {
        if !ui.input(|i| i.pointer.primary_down()) {
            st.drag = None;
        } else if let Some(k) = p.slots[from].kind() {
            text(ui, pos + vec2(14., -8.), Align2::LEFT_CENTER, SPECS[k].name, 14., ORANGE);
        }
    }

    // The open menu, over the rack.
    let menu_rect = match st.pop {
        Pop::Add(i) => Some(add_menu(ui, setter, p, st, i)),
        Pop::Mode(i) => mode_menu(ui, setter, p, st, i),
        Pop::None => None,
    };
    if let Some(mr) = menu_rect {
        let clicked_out = ui.input(|i| i.pointer.any_click() && i.pointer.interact_pos().is_some_and(|q| !mr.contains(q)));
        if (clicked_out && !opened) || ui.input(|i| i.key_pressed(Key::Escape)) {
            st.pop = Pop::None;
        }
    }
}

/// A dashed outline.
fn dashed_rect(ui: &Ui, r: Rect, color: Color32) {
    let stroke = Stroke::new(2., color);
    let dash = |a: Pos2, b: Pos2| {
        let len = (b - a).length();
        let dir = (b - a) / len;
        let mut d = 0.;
        while d < len {
            ui.painter().line_segment([a + dir * d, a + dir * (d + 6.).min(len)], stroke);
            d += 11.;
        }
    };
    let r = r.shrink(1.);
    dash(r.left_top(), r.right_top());
    dash(r.right_top(), r.right_bottom());
    dash(r.left_bottom(), r.right_bottom());
    dash(r.left_top(), r.left_bottom());
}

/// The add menu for slot `i`: the four free signature effects, then COIL's own. An effect already in the rack is
/// grey with its slot. Returns the menu's rect.
fn add_menu(ui: &mut Ui, setter: &ParamSetter, p: &CoilParams, st: &mut Ui_, i: usize) -> Rect {
    let o = ui.max_rect().min;
    let rack = p.fx_settings();
    let slot = slot_rect(o, i);
    let (w, row) = (420., 34.);
    let h = 34. + 2. * row + 30. + row + 10.;
    let left = (slot.left() + 20.).min(o.x + MARGIN + CONTENT_W - w);
    let mr = Rect::from_min_size(pos2(left, slot.top() + 40.), vec2(w, h));
    ui.painter().rect_filled(mr.translate(vec2(6., 6.)), 0, Color32::from_black_alpha(30));
    ui.painter().rect_filled(mr, 0, SHEET);
    ui.painter().rect_stroke(mr, 0, Stroke::new(2., INK), StrokeKind::Inside);
    // Block clicks through the menu to the slots under it.
    let _ = ui.interact(mr, ui.id().with("add_menu_bg"), Sense::click());
    text(ui, mr.min + vec2(14., 18.), Align2::LEFT_CENTER, format!("ADD TO SLOT {}", i + 1), 10., GREY);
    let cell = |n: usize| -> Rect {
        let (col, line, extra) = if n < fx::SIGNATURE { (n % 2, n / 2, 0.) } else { ((n - fx::SIGNATURE) % 2, 2, 30.) };
        Rect::from_min_size(mr.min + vec2(10. + col as f32 * 200., 32. + line as f32 * row + extra), vec2(196., row - 4.))
    };
    let sep_y = mr.top() + 32. + 2. * row + 12.;
    ui.painter().line_segment([pos2(mr.left() + 14., sep_y), pos2(mr.right() - 14., sep_y)], Stroke::new(1.5, TRACK));
    text(ui, pos2(mr.left() + 14., sep_y + 12.), Align2::LEFT_CENTER, "COIL'S OWN", 9., GREY);
    for (n, k) in (0..fx::N).enumerate() {
        let c = cell(n);
        let used = rack.slot_of(k);
        let resp = ui.interact(c, ui.id().with(("add_item", k)), Sense::click());
        let hot = resp.hovered() && used.is_none();
        if hot {
            ui.painter().rect_filled(c, 0, INK);
        }
        let ink = if used.is_some() { FAINT } else if hot { PAPER } else { INK };
        let sq = Rect::from_center_size(pos2(c.left() + 14., c.center().y), vec2(12., 12.));
        ui.painter().rect_stroke(sq, 0, Stroke::new(1.5, ink), StrokeKind::Inside);
        text(ui, pos2(c.left() + 30., c.center().y), Align2::LEFT_CENTER, SPECS[k].name, 14., ink);
        if let Some(u) = used {
            text(ui, pos2(c.right() - 8., c.center().y), Align2::RIGHT_CENTER, format!("IN SLOT {}", u + 1), 9., GREY);
        }
        if used.is_none() && resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(SPECS[k].mode_hints[SPECS[k].def_mode]).clicked() {
            presets::set_slot(setter, &p.slots[i], &fx::SlotSetting { kind: Some(k), s: fx::defaults(k) });
            st.pop = Pop::None;
        }
    }
    mr
}

/// Slot `i`'s modes, under its mode chip.
fn mode_menu(ui: &mut Ui, setter: &ParamSetter, p: &CoilParams, st: &mut Ui_, i: usize) -> Option<Rect> {
    let o = ui.max_rect().min;
    let sp = &p.slots[i];
    let k = sp.kind()?;
    let spec = &SPECS[k];
    let cur = sp.setting().s.mode;
    let slot = slot_rect(o, i);
    let row = 26.;
    let mr = Rect::from_min_size(pos2(slot.left() + 12., slot.top() + 64.), vec2((SLOT_W - 24.).max(170.), 8. + spec.modes.len() as f32 * row));
    ui.painter().rect_filled(mr.translate(vec2(5., 5.)), 0, Color32::from_black_alpha(30));
    ui.painter().rect_filled(mr, 0, SHEET);
    ui.painter().rect_stroke(mr, 0, Stroke::new(2., INK), StrokeKind::Inside);
    let _ = ui.interact(mr, ui.id().with("mode_menu_bg"), Sense::click());
    for (m, name) in spec.modes.iter().enumerate() {
        let c = Rect::from_min_size(mr.min + vec2(4., 4. + m as f32 * row), vec2(mr.width() - 8., row - 2.));
        let resp = ui.interact(c, ui.id().with(("mode_item", i, m)), Sense::click());
        let sel = m == cur;
        if sel || resp.hovered() {
            ui.painter().rect_filled(c, 0, if sel { INK } else { TRACK.gamma_multiply(0.6) });
        }
        text(ui, c.left_center() + vec2(8., 0.), Align2::LEFT_CENTER, *name, 12., if sel { PAPER } else { INK });
        if resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(spec.mode_hints[m]).clicked() {
            set(setter, &sp.mode, m as i32);
            st.pop = Pop::None;
        }
    }
    Some(mr)
}

/// A small picture of what effect `i` does with its knobs (normalized `k`), as in MULTI: no
/// audio analysis, just the shape the settings make, some of it moving. TAPE and MÖBIUS are
/// COIL's own.
fn picture(ui: &Ui, r: Rect, i: usize, k: [f32; 4], _mode: usize, t: f32, ink: Color32) {
    let pi = std::f32::consts::PI;
    let painter = ui.painter();
    let pt = |u: f32, v: f32| pos2(r.left() + u * r.width(), r.bottom() - v.clamp(0., 1.) * r.height());
    let curve = |f: &dyn Fn(f32) -> f32, n: usize| -> Vec<Pos2> { (0..=n).map(|q| { let u = q as f32 / n as f32; pt(u, f(u)) }).collect() };
    let line = |pts: Vec<Pos2>, w: f32| { painter.add(Shape::line(pts, Stroke::new(w, ink))); };
    let filled = |f: &dyn Fn(f32) -> f32, n: usize| {
        for q in 0..n {
            let u0 = q as f32 / n as f32;
            let u1 = (q + 1) as f32 / n as f32;
            let v = f((u0 + u1) / 2.);
            painter.rect_filled(Rect::from_min_max(pt(u0, v), pt(u1, 0.)), 0, ink);
        }
    };
    match i {
        fx::DIODE => {
            let d = 1. + 7. * k[0];
            let b = (k[2] - 0.5) * 1.2;
            line(curve(&|u| { let x = u * 2. - 1.; 0.5 + 0.5 * ((d * x + b).tanh() - b.tanh() * 0.5) / d.tanh().max(0.3) }, 60), 2.);
        }
        fx::CHORUS => {
            for v in 0..3 {
                let ph = v as f32 * 2.1;
                let a = 0.12 + 0.3 * k[1];
                let sp = 0.5 + 4. * k[0];
                line(curve(&|u| 0.5 + a * (u * 3. * pi + ph + t * sp).sin(), 50), 1.6);
            }
        }
        fx::DELAY => {
            let gap = 0.08 + 0.3 * k[0];
            let fb = 0.15 + 0.8 * k[1];
            let (mut u, mut g) = (0.02, 1.);
            while u < 0.98 && g > 0.04 {
                painter.rect_filled(Rect::from_min_max(pt(u, g), pt(u + 0.035, 0.)), 0, ink);
                u += gap;
                g *= fb;
            }
        }
        fx::REVERB => {
            let pre = 0.02 + 0.15 * k[1];
            let len = 0.6 + 6. * (1. - k[0]);
            filled(&|u| if u < pre { 0. } else { let e = (u - pre) / 0.04; e.min(1.) * 0.9 * (-(u - pre) * len).exp() * (0.85 + 0.15 * (u * 90.).sin()) }, 56);
        }
        fx::TAPE => {
            // A wave whose speed wobbles: WOW slowly, FLUTTER fast.
            let wow = k[0];
            let flutter = k[1];
            line(curve(&|u| 0.5 + 0.38 * (u * 6. * pi + wow * 2.5 * (u * 1.3 * pi + t * 0.7).sin() + flutter * 0.6 * (u * 30. * pi + t * 6.).sin()).sin(), 120), 2.);
        }
        _ => {
            // MÖBIUS: two mirrored waves that cross and flip each pass.
            let depth = 0.1 + 0.3 * k[1];
            let ph = t * (0.5 + 3. * k[0]);
            for s in [1f32, -1.] {
                line(curve(&|u| 0.5 + s * depth * (u * 7. * pi + ph).sin() * (u * pi + ph * 0.3).cos(), 90), 1.8);
            }
        }
    }
}

/// The strands: harmonic n as a wave across the width, with as many waves as its place
/// (n, or n^e when stretched), turned by its twist offset, as thick and tall as it is loud and
/// flipped when Möbius makes it negative. Harmonics the series leaves out are dotted. Live while
/// notes play; at rest, a pale preview of the faders.
fn draw_strands(ui: &Ui, area: Rect, p: &CoilParams, st: &mut Ui_, snap: &Snapshot, chain: Option<String>) {
    let painter = ui.painter_at(area.expand(4.));
    let playing = snap.voices > 0 && snap.level > 0.0005;
    let settings = p.settings();
    let sigma = if playing { snap.sigma } else { settings.bright };
    let tau = if playing { snap.tau } else { settings.twist };
    let exponent = if playing { snap.stretch } else { stretch_exponent(settings.stretch) };
    let mut gain = [0.0f32; SHOWN];
    let mut offset = [0.0f32; SHOWN];
    let mut peak = 1e-9f32;
    for k in 0..SHOWN {
        let n = (k + 1) as f32;
        if playing {
            gain[k] = snap.gain[k];
            offset[k] = snap.offset[k];
        } else {
            let mut g = series_sign(settings.series, k + 1) * n.powf(-sigma);
            if settings.ripple > 0.0 {
                let c = 0.5 + 0.5 * (settings.ripple_density * n.ln()).cos();
                g *= 1.0 - settings.ripple + settings.ripple * c * c;
            }
            gain[k] = g;
            offset[k] = (-tau * n.ln() / TAU).rem_euclid(1.0);
        }
        peak = peak.max(gain[k].abs());
    }
    let level = if playing { (snap.level * 1.6).min(1.0) } else { 0.0 };
    for k in 0..SHOWN {
        let want = (gain[k].abs() / peak).sqrt() * (0.25 + 0.75 * level);
        st.shown[k] = if want > st.shown[k] { want } else { st.shown[k] * 0.92 + want * 0.08 };
    }
    let lane = area.height() / SHOWN as f32;
    let left = area.min.x + 22.;
    let width = area.max.x - left;
    let points = 480;
    for k in 0..SHOWN {
        let n = (k + 1) as f32;
        let y0 = area.min.y + (k as f32 + 0.5) * lane;
        let label_color = if k == 0 { ORANGE } else { GREY };
        if series_sign(settings.series, k + 1) == 0.0 {
            // Left out by the series: a dotted rest line.
            let mut xx = left;
            while xx < area.max.x {
                painter.line_segment([pos2(xx, y0), pos2((xx + 4.).min(area.max.x), y0)], Stroke::new(1., FAINT));
                xx += 10.;
            }
            text(ui, pos2(area.min.x + 6., y0), Align2::RIGHT_CENTER, k + 1, 10., FAINT);
            continue;
        }
        let h = st.shown[k];
        let sign = if gain[k] < 0.0 { -1.0 } else { 1.0 };
        let amp = (lane * 0.46) * h.max(0.04) * sign;
        let stroke_w = 0.8 + 4.2 * h;
        let color = match (k, playing) {
            (0, _) => ORANGE,
            (_, true) => INK,
            (_, false) => INK.gamma_multiply(0.55),
        };
        let waves = 2.0 * n.powf(exponent);
        let line: Vec<Pos2> = (0..=points)
            .map(|i| {
                let u = i as f32 / points as f32;
                pos2(left + u * width, y0 - amp * (TAU * (waves * u + offset[k])).sin())
            })
            .collect();
        painter.add(Shape::line(line, Stroke::new(stroke_w, color)));
        text(ui, pos2(area.min.x + 6., y0), Align2::RIGHT_CENTER, k + 1, 10., label_color);
    }
    let series = match settings.series {
        Series::All => "",
        Series::NoThirds => " · NO 3RDS",
        Series::Mobius => " · MÖBIUS",
    };
    let status = if playing {
        format!("TWIST {:.0} · σ {:.2}{series} · {} {}", snap.tau, snap.sigma, snap.voices, if snap.voices == 1 { "VOICE" } else { "VOICES" })
    } else {
        format!("TWIST {:.0} · σ {:.2}{series} · PLAY A NOTE", tau, sigma)
    };
    text(ui, pos2(area.max.x, area.max.y + 14.), Align2::RIGHT_CENTER, chain.unwrap_or(status), 10., GREY);
    text(ui, pos2(area.min.x - 6., area.max.y + 14.), Align2::LEFT_CENTER,
        env!("CARGO_PKG_VERSION"), 10., FAINT);
}

#[allow(clippy::too_many_arguments)]
fn preset_menu(
    ui: &mut Ui,
    _setter: &ParamSetter,
    _p: &CoilParams,
    st: &mut Ui_,
    name_rect: Rect,
    index: Option<usize>,
    name_resp: Option<&Response>,
    load: &dyn Fn(&Ui_, usize),
) {
    let rows = |n: usize| 24. * n as f32 + 8.;
    // As many of your presets as fit above the bottom of the window, a page at a time.
    let all = st.library.entries.len();
    let room = ((ui.ctx().screen_rect().bottom() - name_rect.bottom() - 6. - 22. - 8. - 12.) / 24.).floor();
    let per_page = (room.max(4.) as usize).min(USER_ROWS);
    let pages = all.div_ceil(per_page).max(1);
    if st.user_page >= pages {
        st.user_page = pages - 1;
    }
    let first = st.user_page * per_page;
    let users = all.saturating_sub(first).min(per_page);
    // Factory presets in two columns (32 would run off the window in one).
    let per_col = FACTORY.len().div_ceil(2);
    let list = Rect::from_min_size(name_rect.left_bottom() + vec2(0., 6.), vec2(456., rows(per_col)));
    let mine = Rect::from_min_size(list.right_top() + vec2(6., 0.), vec2(230., rows(if pages > 1 { per_page } else { users.max(1) }) + 22.));
    let painter = ui.painter().clone().with_layer_id(LayerId::new(Order::Foreground, Id::new("presets")));
    for r in [list, mine] {
        painter.rect_filled(r.translate(vec2(4., 4.)), 0, INK);
        painter.rect_filled(r, 0, SHEET);
        painter.rect_stroke(r, 0, Stroke::new(2., INK), StrokeKind::Inside);
    }
    let mut chosen = None;
    let mut delete = None;
    for (i, f) in FACTORY.iter().enumerate() {
        let (col, row) = (i / per_col, i % per_col);
        let r = Rect::from_min_size(list.min + vec2(4. + 226. * col as f32, 4. + 24. * row as f32), vec2(222., 24.));
        let resp = ui.interact(r, Id::new("preset-row").with(i), Sense::click());
        if Some(i) == index {
            painter.rect_filled(r, 0, ORANGE);
        } else if resp.hovered() {
            painter.rect_filled(r, 0, TRACK.gamma_multiply(0.6));
        }
        painter.text(r.left_center() + vec2(10., 0.), Align2::LEFT_CENTER, f.name.to_uppercase(), FontId::proportional(13.),
            if Some(i) == index { Color32::WHITE } else { INK });
        if resp.clicked() {
            chosen = Some(i);
        }
    }
    painter.text(mine.min + vec2(12., 13.), Align2::LEFT_CENTER, "YOURS", FontId::proportional(11.), ORANGE);
    if pages > 1 {
        // ‹ 25–48 of 60 › in the header; the wheel over the list turns pages too.
        let next = Rect::from_min_size(pos2(mine.right() - 28., mine.top() + 2.), vec2(24., 22.));
        let prev = next.translate(vec2(-26., 0.));
        let mut turn = 0i32;
        for (r, step, glyph) in [(prev, -1, "‹"), (next, 1, "›")] {
            let can = if step < 0 { st.user_page > 0 } else { st.user_page + 1 < pages };
            let resp = ui.interact(r, Id::new("preset-page").with(step), Sense::click());
            if can && resp.hovered() {
                painter.rect_filled(r, 0, TRACK.gamma_multiply(0.6));
            }
            painter.text(r.center(), Align2::CENTER_CENTER, glyph, FontId::proportional(16.), if can { ORANGE } else { GREY });
            if can && resp.clicked() {
                turn = step;
            }
        }
        let over = ui.input(|i| i.pointer.hover_pos()).is_some_and(|p| mine.contains(p));
        let wheel = if over { ui.input(|i| i.raw_scroll_delta.y + i.raw_scroll_delta.x) } else { 0. };
        if wheel < 0. && st.user_page + 1 < pages {
            turn = 1;
        } else if wheel > 0. && st.user_page > 0 {
            turn = -1;
        }
        st.user_page = (st.user_page as i32 + turn).clamp(0, pages as i32 - 1) as usize;
        let shown = format!("{}–{} of {all}", first + 1, first + users);
        painter.text(pos2(prev.left() - 4., prev.center().y), Align2::RIGHT_CENTER, shown, FontId::proportional(11.), GREY);
    }
    if users == 0 {
        painter.text(mine.min + vec2(12., 38.), Align2::LEFT_CENTER, "none yet: SAVE", FontId::proportional(13.), GREY);
    }
    for (j, (u, _)) in st.library.entries.iter().skip(first).take(users).enumerate() {
        let i = FACTORY.len() + first + j;
        let r = Rect::from_min_size(mine.min + vec2(4., 26. + 24. * j as f32), vec2(222., 24.));
        let x = Rect::from_min_size(r.right_top() - vec2(24., 0.), vec2(24., 24.));
        // The row first: egui gives a click to the later of two that overlap, so the × must be last.
        let resp = ui.interact(r, Id::new("preset-row").with(i), Sense::click());
        let x_resp = ui.interact(x, Id::new("preset-del").with(first + j), Sense::click()).on_hover_text("delete this preset");
        if Some(i) == index {
            painter.rect_filled(r, 0, ORANGE);
        } else if resp.hovered() || x_resp.hovered() {
            painter.rect_filled(r, 0, TRACK.gamma_multiply(0.6));
        }
        painter.text(r.left_center() + vec2(10., 0.), Align2::LEFT_CENTER, &u.name, FontId::proportional(13.),
            if Some(i) == index { Color32::WHITE } else { INK });
        if resp.hovered() || x_resp.hovered() {
            painter.text(x.center(), Align2::CENTER_CENTER, "×", FontId::proportional(15.), if x_resp.hovered() { ORANGE } else { GREY });
        }
        if x_resp.clicked() {
            delete = Some(u.name.clone());
        } else if resp.clicked() {
            chosen = Some(i);
        }
    }
    if let Some(name) = delete {
        st.library.delete(&name);
    } else if let Some(i) = chosen {
        load(st, i);
        st.menu = false;
    } else if ui.input(|i| i.pointer.any_click())
        && !name_resp.is_some_and(|r| r.clicked())
        && !ui.input(|i| i.pointer.interact_pos().is_some_and(|p| list.contains(p) || mine.contains(p)))
    {
        st.menu = false;
    }
}

/// How much the editor is zoomed in a window this wide.
pub fn zoom_for(window_width: u32) -> f32 {
    (window_width as f32).clamp(MIN_WIDTH, MAX_WIDTH) / WIDTH
}

/// The window size for a wanted width, in the editor's shape and within the limits.
pub fn window_size_for(width: f32) -> (u32, u32) {
    let width = width.clamp(MIN_WIDTH, MAX_WIDTH);
    (width.round() as u32, (width * HEIGHT / WIDTH).round() as u32)
}

/// A grip in the bottom-right corner: drag shows the new size, letting go asks the host for it,
/// and the zoom follows.
fn resize_corner(ctx: &Context, state: &EguiState) {
    let size = 18.;
    let screen = ctx.screen_rect();
    let corner = Rect::from_min_size(screen.max - vec2(size, size), vec2(size, size));
    let zoom = ctx.pixels_per_point() / ctx.native_pixels_per_point().unwrap_or(1.);
    Area::new(Id::new("resize_corner")).order(Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let response = ui.interact(corner, Id::new("resize_grip"), Sense::drag());
        let grab = Id::new("resize_grab");
        let mut wanted = None;
        if let Some(pointer) = response.interact_pointer_pos() {
            let pixels = pointer.x * zoom;
            if response.drag_started() {
                let offset = state.size().0 as f32 - pixels;
                ctx.data_mut(|d| d.insert_temp(grab, offset));
            }
            let offset = ctx.data(|d| d.get_temp::<f32>(grab)).unwrap_or_default();
            wanted = Some(window_size_for(pixels + offset));
        }
        let painter = ui.painter();
        if let Some((w, h)) = wanted.filter(|_| response.dragged()) {
            let outline = Rect::from_min_size(screen.min, vec2(w as f32, h as f32) / zoom);
            painter.rect_stroke(outline.shrink(1.), 0, Stroke::new(2., ORANGE), StrokeKind::Inside);
            let label = format!("{w} × {h}  ·  {:.0}%", zoom_for(w) * 100.);
            let at = outline.max.min(screen.max) - vec2(28., 28.);
            let galley = painter.layout_no_wrap(label, FontId::proportional(13.), INK);
            let back = Rect::from_min_size(at - galley.size(), galley.size()).expand(6.);
            painter.rect_filled(back, 0, SHEET);
            painter.rect_stroke(back, 0, Stroke::new(2., INK), StrokeKind::Inside);
            painter.galley(back.min + vec2(6., 6.), galley, INK);
        }
        if response.drag_stopped() {
            if let Some(wanted) = wanted.filter(|&w| w != state.size()) {
                state.set_requested_size(wanted);
            }
        }
        if response.hovered() || response.dragged() {
            ctx.set_cursor_icon(CursorIcon::ResizeNwSe);
        }
        let color = if response.hovered() || response.dragged() { ORANGE } else { GREY };
        for i in 1..=3 {
            let d = i as f32 * 4.;
            painter.line_segment([corner.max - vec2(d + 3., 3.), corner.max - vec2(3., d + 3.)], Stroke::new(1.5, color));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_corner_keeps_the_shape_and_limits() {
        assert_eq!(window_size_for(1320.), (1320, 780));
        assert_eq!(window_size_for(10.), (924, 546));
        assert_eq!(window_size_for(9000.), (2640, 1560));
    }

    /// Counts the edits the host would see.
    #[derive(Default)]
    struct Host(std::sync::atomic::AtomicUsize);
    impl GuiContext for Host {
        fn plugin_api(&self) -> PluginApi {
            PluginApi::Vst3
        }
        fn request_resize(&self) -> bool {
            true
        }
        unsafe fn raw_begin_set_parameter(&self, _: ParamPtr) {}
        unsafe fn raw_set_parameter_normalized(&self, _: ParamPtr, _: f32) {
            self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        unsafe fn raw_end_set_parameter(&self, _: ParamPtr) {}
        fn get_state(&self) -> PluginState {
            unimplemented!()
        }
        fn set_state(&self, _: PluginState) {}
    }

    #[test]
    fn the_cross_deletes_and_does_not_load() {
        let dir = std::env::temp_dir().join(format!("coil-cross-{}", std::process::id()));
        let mut library = Library::at(dir.clone());
        library.save("Mine", &FACTORY[2]).unwrap();
        library.save("Other", &FACTORY[3]).unwrap();
        let (host, p) = (Host::default(), CoilParams::default());
        let mut st = Ui_ { library, menu: true, ..Default::default() };
        let before = p.preset.read().unwrap().clone();
        let ctx = Context::default();
        style(&ctx);
        let name = Rect::from_min_size(pos2(300., 36.), vec2(230., 32.));
        let mut t = 0.;
        let mut frame = |st: &mut Ui_, events: Vec<Event>| {
            t += 0.4;
            let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(WIDTH, HEIGHT))), time: Some(t), events, ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    let setter = ParamSetter::new(&host);
                    let load = |st: &Ui_, i: usize| {
                        let (u, _) = &st.library.entries[i - FACTORY.len()];
                        presets::load(&setter, &p, &u.values, &u.name);
                    };
                    preset_menu(ui, &setter, &p, st, name, Some(0), None, &load);
                });
            });
        };
        // The × of the first of your presets, right of the factory list.
        let x = name.left_bottom() + vec2(456. + 6. + 4. + 222. - 12., 6. + 26. + 12.);
        let press = |pressed| Event::PointerButton { pos: x, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        for e in [vec![], vec![], vec![Event::PointerMoved(x)], vec![press(true)], vec![press(false)], vec![]] {
            frame(&mut st, e);
        }
        let left: Vec<String> = st.library.entries.iter().map(|(u, _)| u.name.clone()).collect();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(left, ["Other"]);
        assert_eq!(host.0.load(std::sync::atomic::Ordering::Relaxed), 0, "it loaded a preset");
        assert_eq!(*p.preset.read().unwrap(), before);
        assert!(st.menu, "the list stays open");
    }
}

/// The SpaceKidLabs logo as in brand/logo.svg (ported from ALIAS): the 3:2 Lissajous mark,
/// SPACEKID over a spaced-out LABS in Space Mono. `at` is the mark's left edge at its centre
/// height; the logo's own units (mark 48 high) times `s`. The mark and LABS take `accent`,
/// SPACEKID takes `ink`. Returns its right edge.
fn spacekidlabs(ui: &Ui, at: Pos2, s: f32, accent: Color32, ink: Color32) -> f32 {
    let p = |x: f32, y: f32| pos2(at.x + (x - 16.) * s, at.y + (y - 40.) * s);
    let mark: Vec<Pos2> = (0..=240)
        .map(|i| {
            let t = TAU * i as f32 / 240.;
            p(40. + 24. * (3. * t).cos(), 40. + 24. * (2. * t).sin())
        })
        .collect();
    ui.painter().add(Shape::line(mark, Stroke::new(1.25, accent)));
    let mut right = at.x;
    // (text, size, pitch per letter, baseline, colour), in logo units; Space Mono's advance is 0.612 em.
    for (word, size, track, base, c) in [("SPACEKID", 32., 0.1, 41.92, ink), ("LABS", 16., 1.15, 61.12, accent)] {
        let pitch = size * (0.612 + track);
        for (i, ch) in word.chars().enumerate() {
            let g = ui.painter().layout_no_wrap(ch.to_string(), FontId::new(size * s, FontFamily::Name("mono".into())), c);
            let baseline = g.rows.first().and_then(|r| r.glyphs.first()).map_or(0., |gl| gl.pos.y);
            let pos = p(91.2 + pitch * i as f32, base) - vec2(0., baseline);
            right = right.max(pos.x + g.size().x);
            ui.painter().galley(pos, g, c);
        }
    }
    right
}
