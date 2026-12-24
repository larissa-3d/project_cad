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

use super::*;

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
