//! What step.rs is held to where only the crate itself can look.
//!
//! Closes #1290 — the whole transcription is in
//! `crates/solid/tests/a_step_part_whose_corners_stand_off_its_edges.rs`; this
//! is the scale a body is laid at, which nothing outside the crate reads.
//! - Every fixture that opens today opens as the same body — a body given no
//!   slack is laid once, at a billionth of its reach, as it was before there
//!   was one: every fixture but one —
//!   `every_fixture_but_the_one_written_off_is_laid_at_the_plain_tolerance_with_no_slack`;
//!   the last keeps its faces and encloses what #1317 reads over its closed
//!   boundary —
//!   `the_fixture_written_off_its_own_edges_is_given_a_slack_and_keeps_its_faces_and_its_volume`
//!
//! Closes #1209 — the whole transcription is in
//! `crates/solid/tests/a_part_of_analytic_faces_a_commercial_cad_program_wrote_opens_exact.rs`
//! and in
//! `crates/solid/tests/a_step_ring_or_ball_whose_chart_is_cut_along_an_edge_reads_exact.rs`;
//! this is the check no file known trips any more, tried on a listing made
//! wrong by hand.
//! - found on the way: a body whose volume and whose drawing are further apart
//!   than the chords it is drawn by explain is declined, too much or too
//!   little, and a sound one is not —
//!   `a_body_whose_volume_is_not_the_one_it_is_drawn_at_is_declined`

use super::*;
use crate::brep::{Surface, VIEWED};
use crate::soundness::enclosed;

#[allow(dead_code)]
#[path = "../../tests/step_reader/fixtures.rs"]
mod fixtures;

use fixtures::{Fixture, OPEN};

/// The one fixture given a slack: NIST's own file writes corners 4.6e-6 mm off
/// the edges that end there, ten times what a part of its reach allows.
const OFF: &str = "nist_ctc_03_asme1_rc.stp";

fn opened(fixture: &Fixture) -> Body {
    let mut bodies = read(fixture.text, 1.0)
        .unwrap_or_else(|unread| panic!("{} does not open: {unread:?}", fixture.name));
    assert_eq!(bodies.len(), 1, "{} opens as several solids", fixture.name);
    bodies.remove(0)
}

fn scale_of(body: &Body) -> Scale {
    body.brep()
        .expect("a STEP file opens as an exact body")
        .scale()
}

#[test]
fn every_fixture_but_the_one_written_off_is_laid_at_the_plain_tolerance_with_no_slack() {
    let slackened: Vec<String> = (OPEN.iter())
        .filter(|fixture| fixture.name != OFF)
        .filter_map(|fixture| {
            let scale = scale_of(&opened(fixture));
            (scale.slack() != 0.0 || scale.eps() != Scale::RELATIVE * scale.reach())
                .then(|| format!("{}: {scale:?}, eps {}", fixture.name, scale.eps()))
        })
        .collect();

    assert!(
        slackened.is_empty(),
        "these fixtures are no longer laid as they were:\n{}",
        slackened.join("\n")
    );
}

#[test]
fn the_fixture_written_off_its_own_edges_is_given_a_slack_and_keeps_its_faces_and_its_volume() {
    let fixture = (OPEN.iter())
        .find(|fixture| fixture.name == OFF)
        .expect("the fixture written off is among those that open");
    let body = opened(fixture);
    let scale = scale_of(&body);

    assert!(
        scale.slack() > Scale::RELATIVE * scale.reach() && scale.slack() < 1e-5,
        "{OFF} is laid at {scale:?}"
    );
    assert_eq!(scale.eps(), scale.slack());
    assert_eq!(
        [
            body.faces_end(),
            body.edge_names().len(),
            body.vertex_names().len()
        ],
        fixture.counts,
        "{OFF} opens with other faces, edges and corners"
    );
    assert!(
        (body.volume() - fixture.volume).abs() <= 1e-12 * fixture.volume,
        "{OFF} encloses {} mm³, not {}",
        body.volume(),
        fixture.volume
    );
}

/// The listing of FreeCAD's box of 40 by 30 by 20 bored through its height at
/// 6, the chart of its end face at x = 40 stretched so that the volume summed
/// over the faces is off by `off`: that face counts for 40 by its area, 30 by
/// 20, over 3. Nothing else of the box moves, and it is drawn as before.
fn a_bored_box_measured_off_by(off: f64) -> (Listing, Numbers) {
    let name = "a_box_with_a_hole_exported_by_freecad.step";
    let fixture = (OPEN.iter())
        .find(|fixture| fixture.name == name)
        .expect("the bored box is among those that open");
    let mut read = read::listings(fixture.text, 1.0).expect("the bored box is read");
    let (mut listing, numbers) = read.remove(0);
    let end = (listing.faces.iter_mut())
        .find_map(|face| match &mut face.surface {
            Surface::Plane(plane) if (plane.offset().abs() - 40.0).abs() < 1e-9 => Some(plane),
            _ => None,
        })
        .expect("the box has an end face 40 from the origin");
    end.u *= 1.0 + off / (40.0 * 30.0 * 20.0 / 3.0);
    (listing, numbers)
}

#[test]
fn a_body_whose_volume_is_not_the_one_it_is_drawn_at_is_declined() {
    use std::f64::consts::PI;
    let volume = (40.0 * 30.0 - PI * 36.0) * 20.0;
    let bore = 2.0 * PI * 6.0 * 20.0;
    let (sound, numbers) = a_bored_box_measured_off_by(0.0);
    let body = built(&sound, &numbers, WIDEST_SLACK).expect("the sound box is read");
    assert!((body.volume() - volume).abs() <= 1e-9 * volume);
    let chords = VIEWED * scale_of(&body).reach() * bore;
    let drawn = enclosed(&body.triangles());
    assert!(
        (drawn - volume).abs() <= chords,
        "the sound box is drawn at {drawn} mm³, more than {chords} off its {volume}"
    );

    for off in [3.0, -3.0, 10.0, -10.0].map(|times| times * chords) {
        let (listing, numbers) = a_bored_box_measured_off_by(off);
        let laid = Body::listed(&listing, WIDEST_SLACK).expect("the box is laid");
        assert!(
            (laid.volume() - volume - off).abs() <= 1e-6
                && (enclosed(&laid.triangles()) - drawn).abs() <= 1e-6,
            "the box off by {off} is no longer measured wrong and drawn right"
        );

        let read = built(&listing, &numbers, WIDEST_SLACK).map(|body| body.volume());

        let declined = match &read {
            Ok(_) | Err(Unread::Declined(Declined::Panicked)) => false,
            Err(_) => true,
        };
        assert!(
            declined,
            "a box drawn at {drawn} mm³ and measured {off} off its {volume} is not declined by \
             a reason of its own: {read:?}"
        );
    }
}
