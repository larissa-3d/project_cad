//! A pin ending in half a ball, read from a STEP file, is bored along its own
//! axis whichever way the file wrote the axis of its ball.
//!
//! A sphere has no axis of its own: the one a file writes is where its angles
//! are counted from, and NIST's CTC-04 lays it across the pin. A bore along the
//! pin leaves the ball along a circle about the pin's axis, which ran within
//! the drawing's reach of a pole of the axis the ball was read about at some
//! radii and not at others (#962): laid along X or along Y, the pin was
//! declined `Undrawn` from 1.2 to 2.3 and at 4.4, and along (1, 2, 3)
//! `Unsupported` from 2.8 to 3.1. A boolean so declined is asked again with
//! the ball read about the bore's axis (#1209,
//! `src/brep/combine/charted.rs`), and so none is.
//!
//! Closes #1312.
//! - A pin of radius 5, 10 long to its half ball, with the ball's axis along X,
//!   along Y and along (1, 2, 3), bored along its own axis at radii from 0.5 to
//!   4.5, gives the closed-form volume each time, closed and uncrossed —
//!   `a_domed_pin_read_from_step_is_bored_along_its_axis_at_the_closed_form_volume_whichever_way_its_ball_s_axis_was_written`.
//!   Read at every tenth of a millimetre from 0.5 to 4.5, the volume to a
//!   billionth, the body exact
//! - What must not break: the bores that build today — the one across the pin,
//!   clear of its ball and through the ball's centre —
//!   `a_domed_pin_read_from_step_is_bored_across_whichever_way_its_ball_s_axis_was_written`;
//!   the one of 0.7 along it is among the first criterion's
//! - What must not break: the drawing of a ball whose face holds circles of two
//!   axes — no test: it is held by the tests of
//!   `a_sphere_face_holding_circles_of_two_axes_is_drawn_in_step_with_a_wall_touching_it_along_its_equator.rs`,
//!   whose bodies are unchanged; running them is the answer
//! - What must not break: a body whose drawing cannot be vouched for is still
//!   declined — no test: it is held by
//!   `a_ball_cut_by_two_flats_whose_circle_passes_two_degrees_by_a_pole_of_its_chart_is_declined_as_undrawn`,
//!   in `src/body/tests.rs`, unchanged; running it is the answer

mod step_reader;

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile};
use larissa_solid::soundness::{closed, uncrossed};
use larissa_solid::step;
use larissa_solid::{Body, Loop};
use step_reader::hand_written::a_pin_under_half_a_ball;

/// The share of a volume the kernel's sums and the arithmetic may differ by.
const WITHIN: f64 = 1e-9;

/// The radius of the pin and of the half ball it ends in, and how high it
/// stands under that ball.
const RADIUS: f64 = 5.0;
const HIGH: f64 = 10.0;

const PIN: f64 = PI * RADIUS * RADIUS * HIGH + TAU / 3.0 * RADIUS * RADIUS * RADIUS;

/// The axes the ball is written about, by how the issue names them.
fn written_about() -> [(&'static str, DVec3); 3] {
    [
        ("X", DVec3::X),
        ("Y", DVec3::Y),
        ("(1, 2, 3)", DVec3::new(1.0, 2.0, 3.0).normalize()),
    ]
}

fn pin_written_about(axis: DVec3) -> Body {
    let mut read = step::read(&a_pin_under_half_a_ball(axis), 1.0).expect("the pin is read");
    assert_eq!(read.len(), 1, "one solid read as several");
    read.remove(0)
}

/// A rod of `radius` along `along`, 20 either way of `middle`: past the pin
/// whichever way it runs through it.
fn rod(middle: DVec3, along: DVec3, radius: f64) -> Body {
    let u = along.any_orthonormal_vector();
    let frame = Frame {
        origin: middle - along * 20.0,
        u,
        v: along.cross(u),
    };
    let outline = Profile {
        exact: Some((Contour::circle(DVec2::ZERO, radius), Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    Body::default()
        .tool_raised(&outline, frame, along * 40.0)
        .expect("the rod is raised")
}

/// What a bore of `radius` through the centre of the ball takes out of either
/// half of it.
fn out_of_half_the_ball(radius: f64) -> f64 {
    TAU / 3.0 * (RADIUS.powi(3) - (RADIUS * RADIUS - radius * radius).powf(1.5))
}

/// What a bore of `radius` across a cylinder of the pin's takes out of it, their
/// axes crossing square: over the bore's width, y = `radius` sin t, the chords
/// of the two circles there, one by the other. Summed over a whole period of t,
/// even steps hold it to the last bits.
fn out_of_a_cylinder_across(radius: f64) -> f64 {
    let steps = 256;
    let chords = (0..steps).map(|step| {
        let (sin, cos) = (PI * f64::from(step) / f64::from(steps)).sin_cos();
        cos * cos * (RADIUS * RADIUS - (radius * sin).powi(2)).sqrt()
    });
    4.0 * radius * radius * chords.sum::<f64>() * PI / f64::from(steps)
}

/// What is wrong with `pin` once `tool` is taken out of it, which is to leave
/// `volume`.
fn cut_wrong(pin: &Body, tool: &Body, volume: f64) -> Option<String> {
    let body = match pin.difference(tool) {
        Ok(body) => body,
        Err(declined) => return Some(format!("declined, {declined:?}")),
    };
    if !body.is_exact() {
        return Some("not exact".to_owned());
    }
    let held = body.volume();
    if (held - volume).abs() > WITHIN * volume {
        return Some(format!("{held} mm³ instead of {volume}"));
    }
    let triangles = body.triangles();
    let drawn = closed(&triangles).and_then(|()| uncrossed(&triangles));
    drawn.err().map(|flaw| format!("drawn wrong, {flaw:?}"))
}

fn none_is(wrong: Vec<String>) {
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_domed_pin_read_from_step_is_bored_along_its_axis_at_the_closed_form_volume_whichever_way_its_ball_s_axis_was_written()
 {
    let wrong = written_about().into_iter().flat_map(|(named, axis)| {
        let pin = pin_written_about(axis);
        (5..=45).filter_map(move |tenths| {
            let radius = f64::from(tenths) / 10.0;
            let left = PIN - PI * radius * radius * HIGH - out_of_half_the_ball(radius);
            cut_wrong(&pin, &rod(DVec3::ZERO, DVec3::Z, radius), left)
                .map(|wrong| format!("a ball written about {named}, bored at {radius}: {wrong}"))
        })
    });
    none_is(wrong.collect());
}

#[test]
fn a_domed_pin_read_from_step_is_bored_across_whichever_way_its_ball_s_axis_was_written() {
    let radius = 2.0;
    let whole = out_of_a_cylinder_across(radius);
    let heights = [
        ("clear of its ball", HIGH / 2.0, whole),
        (
            "through the ball's centre",
            HIGH,
            whole / 2.0 + out_of_half_the_ball(radius),
        ),
    ];
    let mut wrong = Vec::new();
    for (named, axis) in written_about() {
        let pin = pin_written_about(axis);
        for (how, height, taken) in heights {
            for along in [DVec3::X, DVec3::Y] {
                let across = rod(DVec3::Z * height, along, radius);
                wrong.extend(cut_wrong(&pin, &across, PIN - taken).map(|wrong| {
                    format!("a ball written about {named}, bored along {along} {how}: {wrong}")
                }));
            }
        }
    }
    none_is(wrong);
}
