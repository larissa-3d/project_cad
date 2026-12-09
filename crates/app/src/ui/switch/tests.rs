//! What app · ui/switch.rs is held to: C7 of `docs/redesign/components.md`, a
//! track of 30 × 18 points carrying a round knob of 12, on the neutral fill
//! while off and amber while on, and turned over by a click.
//!
//! Closes #746 — the whole transcription is in
//! `crates/app/tests/the_preferences.rs`; this bullet is the switch's.
//! - A switch (C7) joins `ui/`: 30 × 18 px, round knob of 12 px —
//!   `a_switch_stands_30_by_18_with_a_round_knob_of_12` —
//!   `background.active_neutral` when off —
//!   `an_off_switch_lies_on_the_neutral_fill_its_knob_to_the_left` — amber
//!   with a `text.on_accent` knob when on —
//!   `an_on_switch_is_amber_its_knob_in_the_ink_on_accent_to_the_right`. It
//!   takes plain values and hands back what the user did —
//!   `a_click_turns_a_switch_over_and_says_it_changed` — and knows no `larissa_*`
//!   crate, which `a_primitive_knows_the_interface_and_nothing_else`, in
//!   `crates/app/tests/architecture.rs`, already refuses of every file under
//!   `ui/`.
//!
//! The knob's side is not in the issue: it is the mockup's
//! (`docs/redesign/source/preferences.html`, `.sw`), on the left while off and
//! on the right while on, and it is what tells the two states apart to an eye
//! that does not read the colour. The mockup draws the track 32 wide; the
//! issue and C7 say 30, and 30 is held.
//!
//! The design's pixels are points here: the context paints at one pixel per
//! point.

use super::*;
use crate::ui::theme::tokens::{ACCENT_AMBER, BACKGROUND_ACTIVE_NEUTRAL, TEXT_ON_ACCENT};

/// How far an edge may stand from the design's figure, in points: what laying
/// a shape on the pixel grid may move it by. Well under the 2 points that tell
/// C7's track from the mockup's.
const TOLERANCE: f32 = 0.5;

/// How far two colours may drift per channel and still read as one: what
/// multiplying through a premultiplied alpha costs in rounding.
const SAME_COLOUR: u8 = 2;

const LABEL: &str = "Aimanter à la grille";

#[test]
fn a_switch_stands_30_by_18_with_a_round_knob_of_12() {
    for on in [false, true] {
        let (track, knob) = drawn(on).track_and_knob();

        assert!(
            near(track.rect.width(), 30.0) && near(track.rect.height(), 18.0),
            "{} the track stands {:?}, where C7 asks 30 × 18",
            state(on),
            track.rect.size(),
        );
        assert!(
            near(knob.diameter, 12.0),
            "{} the knob is {} across, where C7 asks 12",
            state(on),
            knob.diameter,
        );
    }
}

#[test]
fn an_off_switch_lies_on_the_neutral_fill_its_knob_to_the_left() {
    let (track, knob) = drawn(false).track_and_knob();

    assert!(
        alike(track.fill, BACKGROUND_ACTIVE_NEUTRAL),
        "off, the track is filled {:?}, where C7 asks background.active_neutral, {:?}",
        track.fill,
        BACKGROUND_ACTIVE_NEUTRAL,
    );
    assert!(
        knob.centre.x < track.rect.center().x,
        "off, the knob stands at {:?} on a track spanning {:?}: it sits on the right",
        knob.centre,
        track.rect.x_range(),
    );
}

#[test]
fn an_on_switch_is_amber_its_knob_in_the_ink_on_accent_to_the_right() {
    let (track, knob) = drawn(true).track_and_knob();

    assert!(
        alike(track.fill, ACCENT_AMBER),
        "on, the track is filled {:?}, where C7 asks the amber, {ACCENT_AMBER:?}",
        track.fill,
    );
    assert!(
        alike(knob.fill, TEXT_ON_ACCENT),
        "on, the knob is filled {:?}, where C7 asks text.on_accent, {TEXT_ON_ACCENT:?}",
        knob.fill,
    );
    assert!(
        knob.centre.x > track.rect.center().x,
        "on, the knob stands at {:?} on a track spanning {:?}: it sits on the left",
        knob.centre,
        track.rect.x_range(),
    );
}

#[test]
fn a_click_turns_a_switch_over_and_says_it_changed() {
    let ctx = themed();
    let mut on = false;

    let left_alone = [
        painted(&ctx, &mut on, Vec::new()),
        painted(&ctx, &mut on, Vec::new()),
    ];
    assert!(
        !on && left_alone.iter().all(|frame| !frame.changed),
        "left alone, the switch turned itself on",
    );

    let at = left_alone[1].rect.center();
    let first = clicked(&ctx, &mut on, at);
    assert!(
        on && first,
        "a click on an off switch leaves it {}, and it says it changed: {first}",
        state_word(on),
    );

    let second = clicked(&ctx, &mut on, at);
    assert!(
        !on && second,
        "a click on an on switch leaves it {}, and it says it changed: {second}",
        state_word(on),
    );
}

fn near(measured: f32, asked: f32) -> bool {
    (measured - asked).abs() <= TOLERANCE
}

fn alike(one: egui::Color32, other: egui::Color32) -> bool {
    one.to_array()
        .iter()
        .zip(other.to_array())
        .all(|(a, b)| a.abs_diff(b) <= SAME_COLOUR)
}

fn state(on: bool) -> &'static str {
    if on { "on," } else { "off," }
}

fn state_word(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// A shape filled with a colour, square-cornered or not quite round.
#[derive(Clone, Copy, Debug)]
struct Filled {
    rect: egui::Rect,
    fill: egui::Color32,
}

/// A round shape, painted as a circle or as a square whose corners meet.
#[derive(Clone, Copy, Debug)]
struct Disc {
    centre: egui::Pos2,
    diameter: f32,
    fill: egui::Color32,
}

/// One frame of the switch: where it says it stands, whether it said it
/// changed, and what it painted.
struct Painted {
    rect: egui::Rect,
    changed: bool,
    shapes: Vec<egui::Shape>,
}

impl Painted {
    /// The one round knob, and the filled track it rides on: the smallest
    /// filled shape under the knob's centre.
    fn track_and_knob(&self) -> (Filled, Disc) {
        let discs = discs(&self.shapes);
        let knob = match discs[..] {
            [knob] => knob,
            _ => panic!(
                "the switch paints {} round knobs, where C7 asks one: {discs:?}",
                discs.len(),
            ),
        };
        let track = filled(&self.shapes)
            .into_iter()
            .filter(|track| track.rect.contains(knob.centre))
            .min_by(|one, other| one.rect.area().total_cmp(&other.rect.area()))
            .unwrap_or_else(|| {
                panic!(
                    "the knob at {:?} rides on no filled track: {:?}",
                    knob.centre,
                    filled(&self.shapes),
                )
            });
        (track, knob)
    }
}

fn themed() -> egui::Context {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    ctx
}

/// The switch as a fresh themed context paints it, with no window: the second
/// frame, once the first has laid it out.
fn drawn(on: bool) -> Painted {
    let ctx = themed();
    let mut on = on;
    painted(&ctx, &mut on, Vec::new());
    painted(&ctx, &mut on, Vec::new())
}

/// Presses and lets go at `at`, and says whether the switch said it changed on
/// any frame of the click.
fn clicked(ctx: &egui::Context, on: &mut bool, at: egui::Pos2) -> bool {
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let frames = [
        vec![egui::Event::PointerMoved(at), button(true)],
        vec![button(false)],
        Vec::new(),
    ];
    let said: Vec<bool> = frames
        .into_iter()
        .map(|events| painted(ctx, on, events).changed)
        .collect();
    said.contains(&true)
}

/// One frame of the switch, hearing `events`.
fn painted(ctx: &egui::Context, on: &mut bool, events: Vec<egui::Event>) -> Painted {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(400.0, 200.0),
        )),
        events,
        ..Default::default()
    };
    let mut rect = egui::Rect::NOTHING;
    let mut changed = false;
    let mut output = ctx.run_ui(input, |ui| {
        let response = switch(ui, on, LABEL);
        rect = response.rect;
        changed = response.changed();
    });
    output.textures_delta.clear();
    Painted {
        rect,
        changed,
        shapes: every_shape(output.shapes),
    }
}

fn round(shape: &egui::epaint::RectShape) -> bool {
    let size = shape.rect.size();
    let corners = shape.corner_radius;
    let tightest = corners.nw.min(corners.ne).min(corners.sw).min(corners.se);
    (size.x - size.y).abs() <= TOLERANCE && f32::from(tightest) >= size.x / 2.0 - TOLERANCE
}

fn discs(shapes: &[egui::Shape]) -> Vec<Disc> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            egui::Shape::Circle(circle) if circle.fill.a() > 0 => Some(Disc {
                centre: circle.center,
                diameter: 2.0 * circle.radius,
                fill: circle.fill,
            }),
            egui::Shape::Rect(square) if square.fill.a() > 0 && round(square) => Some(Disc {
                centre: square.rect.center(),
                diameter: square.rect.width(),
                fill: square.fill,
            }),
            _ => None,
        })
        .collect()
}

fn filled(shapes: &[egui::Shape]) -> Vec<Filled> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect) if rect.fill.a() > 0 && !round(rect) => Some(Filled {
                rect: rect.rect,
                fill: rect.fill,
            }),
            _ => None,
        })
        .collect()
}

fn every_shape(clipped: Vec<egui::epaint::ClippedShape>) -> Vec<egui::Shape> {
    let mut pending: Vec<egui::Shape> = clipped.into_iter().map(|clipped| clipped.shape).collect();
    let mut shapes = Vec::new();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(group) => pending.extend(group),
            shape => shapes.push(shape),
        }
    }
    shapes
}
