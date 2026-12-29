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
//! - found on the way: so is one off by less than the chords of the whole body
//!   and by more than those of the face at fault, as on a tube of a thin wall,
//!   whose chords explain more than all the matter it holds —
//!   `a_thin_tube_whose_inner_face_is_measured_further_off_than_its_own_chords_is_declined`
//! - found on the way: so is one whose faces are wrong by as much either way,
//!   and whose volume is right —
//!   `a_body_two_of_whose_faces_are_measured_wrong_by_as_much_either_way_is_declined`
//! - found on the way: a sound body of thin walls is opened, near the origin or
//!   far from it — `a_thin_tube_ball_shell_or_ring_of_ours_reads_back_wherever_it_stands`
//!
//! Closes #1210 — the whole transcription is in
//! `crates/solid/tests/a_step_face_parted_on_its_plane_and_a_curve_trimmed_twice_read_exact.rs`;
//! this is the check on an edge along a curve that only stands in for the
//! file's, which no file known trips, tried on a body made so by hand.
//! - found in review: such an edge is gone once the two faces it parted are one
//!   face that uses no edge twice —
//!   `an_edge_is_gone_where_the_two_faces_it_parted_are_one_that_uses_no_edge_twice`;
//!   it still stands where they are two faces, or one that runs along an edge
//!   there and back —
//!   `an_edge_still_stands_between_two_faces_or_within_one_that_uses_it_twice`;
//!   and the body is then declined by what the reader says of it —
//!   `a_body_an_edge_still_stands_in_is_declined_by_what_is_said_of_that_edge`
//!
//! Closes #1346 and #1350 — the whole transcription is in
//! `crates/solid/tests/a_face_touched_at_its_middle_or_far_from_the_origin_is_told_to_face_out_or_in.rs`;
//! this is a body enclosing no matter whose faces, those that can be told, are
//! all right, which no file known holds near the origin.
//! - found in review: a body enclosing no matter is refused, whatever its faces
//!   were told —
//!   `a_body_enclosing_no_matter_is_refused_though_every_face_that_can_be_told_is_right`
//!
//! Closes #1406 — the whole transcription is in the tests of the free forms
//! themselves, in `brep/` and in `body/exact/tests/free_form.rs`; this is a
//! body one face of which cannot be weighed, made so by hand: the reader gives
//! none.
//! - found in review: a body whose volume is no number is not taken for one
//!   that encloses matter —
//!   `a_body_that_cannot_be_weighed_is_not_told_to_face_out`
//!
//! Closes #1415 — its criteria are answered in `brep/domain/tests/free_form.rs`
//! and the files it names; this is what the reader makes of a body weighed.
//! - a body with a free-form face is told to face out or in by what it weighs —
//!   `a_body_with_a_free_form_face_is_told_to_face_out_or_in_by_what_it_weighs`

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use glam::{DVec2, DVec3};

use super::*;
use crate::brep::{Coedge, EdgeId, SplineSurface, Surface, VIEWED, WrittenSurface};
use crate::profile::{Contour, Frame, Loop, Profile, Run};
use crate::soundness::enclosed;
use crate::turning::{Axis, Turn};

#[allow(dead_code)]
#[path = "../../tests/step_reader/fixtures.rs"]
mod fixtures;

// `body/tests/corners_off_their_edges.rs` loads this file too, where no test of
// another module can see it.
#[allow(dead_code, clippy::duplicate_mod)]
#[path = "../../tests/step_reader/hand_written.rs"]
mod hand_written;

#[allow(dead_code)]
#[path = "../../tests/step_reader/parted_tops.rs"]
mod parted_tops;

use fixtures::{Fixture, OPEN};
use parted_tops::{Imprint, Planes, Spline, a_cube_with_its_top_parted};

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

/// The bored box's volume, 40 by 30 by 20 less its bore of radius 6, and the
/// area of that bore, the one curved face it has.
const BOX: f64 = (40.0 * 30.0 - PI * 36.0) * 20.0;
const BORE: f64 = TAU * 6.0 * 20.0;

/// The listing of FreeCAD's bored box, the charts of its end face at x = 40 and
/// of its side at y = 30 stretched so that the volume summed over the faces is
/// off by the sum of `offs`, but for the square of the stretches: each of the
/// two counts for a third of 40 by 30 by 20. Nothing else of the box moves, and
/// it is drawn as before.
fn a_bored_box_measured_off_by(offs: [f64; 2]) -> (Listing, Numbers) {
    let name = "a_box_with_a_hole_exported_by_freecad.step";
    let fixture = (OPEN.iter())
        .find(|fixture| fixture.name == name)
        .expect("the bored box is among those that open");
    let mut read = read::listings(fixture.text, 1.0).expect("the bored box is read");
    let (mut listing, numbers) = read.remove(0);
    for (from_the_origin, off) in [40.0, 30.0].into_iter().zip(offs) {
        let flat = (listing.faces.iter_mut())
            .find_map(|face| match &mut face.surface {
                Surface::Plane(plane) if (plane.offset().abs() - from_the_origin).abs() < 1e-9 => {
                    Some(plane)
                }
                _ => None,
            })
            .expect("the box has a face that far from the origin");
        flat.u *= 1.0 - off / (40.0 * 30.0 * 20.0 / 3.0);
    }
    (listing, numbers)
}

/// The volume a listing is measured at once laid, and the one it is drawn at.
fn measured_and_drawn(listing: &Listing) -> [f64; 2] {
    let laid = Body::listed(listing, WIDEST_SLACK).expect("the listing is laid");
    [laid.volume(), enclosed(&laid.triangles())]
}

/// Holds a listing to be measured `off` mm³ off the `sound` one, to a fiftieth
/// of the furthest `stretched`, and drawn as it is, and then to be declined
/// `Unverified`: laid, and not measuring what it draws.
fn is_declined(
    what: &str,
    (listing, numbers): &(Listing, Numbers),
    sound: &Listing,
    [off, stretched]: [f64; 2],
) {
    let ([volume, drawing], [measured, drawn]) =
        (measured_and_drawn(sound), measured_and_drawn(listing));
    assert!(
        (measured - volume - off).abs() <= 0.02 * stretched.abs()
            && (drawn - drawing).abs() <= 1e-6,
        "{what} is no longer measured wrong and drawn right: {measured} mm³ for {volume}, drawn \
         at {drawn} for {drawing}"
    );

    let read = built(listing, numbers, WIDEST_SLACK).map(|body| body.volume());

    assert_eq!(
        read,
        Err(Unread::Declined(Declined::Unverified)),
        "{what}, of {volume} mm³, is not declined as unverified"
    );
}

/// The bored box, and how far its bore's chords may leave its drawing from it.
fn a_sound_bored_box() -> (Listing, f64) {
    let (sound, numbers) = a_bored_box_measured_off_by([0.0; 2]);
    let body = built(&sound, &numbers, WIDEST_SLACK).expect("the sound box is read");
    assert!((body.volume() - BOX).abs() <= 1e-9 * BOX);
    let chords = VIEWED * scale_of(&body).reach() * BORE;
    let drawn = enclosed(&body.triangles());
    assert!(
        (drawn - BOX).abs() <= chords,
        "the sound box is drawn at {drawn} mm³, more than {chords} off its {BOX}"
    );
    (sound, chords)
}

#[test]
fn a_body_whose_volume_is_not_the_one_it_is_drawn_at_is_declined() {
    let (sound, chords) = a_sound_bored_box();
    for off in [3.0, -3.0, 10.0, -10.0].map(|times| times * chords) {
        let what = format!("the box whose end face is measured {off} mm³ off");
        let wrong = a_bored_box_measured_off_by([off, 0.0]);
        is_declined(&what, &wrong, &sound, [off, off]);
    }
}

#[test]
fn a_body_two_of_whose_faces_are_measured_wrong_by_as_much_either_way_is_declined() {
    let (sound, chords) = a_sound_bored_box();
    for off in [3.0, -3.0, 10.0, -10.0].map(|times| times * chords) {
        let what = format!("the box whose end and side are measured {off} mm³ off, either way");
        let wrong = a_bored_box_measured_off_by([off, -off]);
        is_declined(&what, &wrong, &sound, [0.0, off]);
    }
}

/// The radius the thin bodies are round at, and how long their tubes are.
const ROUND: f64 = 10.0;
const LENGTH: f64 = 20.0;

fn drawn_exact(outline: Contour, holes: Vec<Contour>) -> Profile<'static> {
    Profile {
        exact: Some((outline, holes)),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

/// `area`, drawn square to Z, raised into a tube whose middle stands `at`.
fn raised_along_z(outline: Contour, holes: Vec<Contour>, at: DVec3) -> Body {
    let frame = Frame {
        origin: at - DVec3::Z * LENGTH / 2.0,
        u: DVec3::X,
        v: DVec3::Y,
    };
    Body::default()
        .tool_raised(&drawn_exact(outline, holes), frame, DVec3::Z * LENGTH)
        .expect("the area is raised")
}

/// `area`, drawn in the plane of X and Z, turned all the way round Z.
fn turned_about_z(outline: Contour, holes: Vec<Contour>, at: DVec3) -> Body {
    let area = drawn_exact(outline, holes);
    let axis = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    let frame = Frame {
        origin: at,
        u: DVec3::X,
        v: DVec3::Z,
    };
    Body::default()
        .tool_turned(&area, frame, &Turn::of(axis, TAU, 0.0, &area))
        .expect("the area is turned")
}

fn a_thin_tube(thick: f64, at: DVec3) -> Body {
    let [outer, inner] = [ROUND, ROUND - thick].map(|radius| Contour::circle(DVec2::ZERO, radius));
    raised_along_z(outer, vec![inner], at)
}

/// The listing of a thin tube as our own writer writes it, the chart of its
/// inner face stretched into the wall so that the volume summed over the faces
/// is `short` of the tube's, but for the square of the stretch: a round face
/// counts for a third of its radius by its area. Nothing else of the tube moves,
/// and it is drawn as before.
fn a_thin_tube_measured_short_by(thick: f64, short: f64) -> (Listing, Numbers) {
    let text = of(&a_thin_tube(thick, DVec3::ZERO), 1.0).expect("the tube is written");
    let mut read = read::listings(&text, 1.0).expect("the tube is read");
    let (mut listing, numbers) = read.remove(0);
    let radius = ROUND - thick;
    let inner = (listing.faces.iter_mut())
        .find_map(|face| match &mut face.surface {
            Surface::Cylinder(wall) if (wall.radius - radius).abs() < 1e-9 => Some(wall),
            _ => None,
        })
        .expect("the tube has an inner face");
    let stretch = 1.0 + short / (TAU * radius * radius * LENGTH / 3.0);
    inner.u *= stretch;
    inner.v *= stretch;
    (listing, numbers)
}

#[test]
fn a_thin_tube_whose_inner_face_is_measured_further_off_than_its_own_chords_is_declined() {
    for thick in [0.1, 0.01] {
        let tube = a_thin_tube(thick, DVec3::ZERO);
        let [outer, inner] = [ROUND, ROUND - thick].map(|radius| TAU * radius * LENGTH);
        let chords = |area: f64| VIEWED * scale_of(&tube).reach() * area;
        let short = 1.5 * chords(inner);
        assert!(short < 0.8 * chords(outer + inner));

        let what = format!("the tube {thick} thick whose inner face is measured {short} mm³ off");
        let (sound, _) = a_thin_tube_measured_short_by(thick, 0.0);
        let wrong = a_thin_tube_measured_short_by(thick, short);
        is_declined(&what, &wrong, &sound, [-short, short]);
    }
}

/// The band `thick` wide within the circle of radius 10 about the origin, from
/// the angle `from` two turns of `half` further, a corner at the middle.
fn band(thick: f64, from: f64, half: f64) -> Contour {
    let ways = [0.0, half, 2.0 * half].map(|turn| DVec2::from_angle(from + turn));
    let out = ways.map(|way| way * ROUND);
    let back = ways.map(|way| way * (ROUND - thick));
    let round = |turn| Run::Round {
        center: DVec2::ZERO,
        turn,
    };
    Contour {
        corners: vec![out[0], out[1], out[2], back[2], back[1], back[0]],
        runs: vec![
            round(half),
            round(half),
            Run::Straight,
            round(-half),
            round(-half),
            Run::Straight,
        ],
    }
}

/// Bodies with walls `thick`, standing `at`, each beside the matter it holds.
fn thin_bodies(thick: f64, at: DVec3) -> [(&'static str, Body, f64); 6] {
    let inner = ROUND - thick;
    let tube = PI * (ROUND.powi(2) - inner.powi(2)) * LENGTH;
    let shell = 4.0 * PI / 3.0 * (ROUND.powi(3) - inner.powi(3));
    let round_a_ring = |radius: f64| Contour::circle(DVec2::X * ROUND, radius);
    let ring = |radius: f64| TAU * ROUND * PI * radius.powi(2);
    [
        ("a tube", a_thin_tube(thick, at), tube),
        (
            "half a tube",
            raised_along_z(band(thick, 0.0, FRAC_PI_2), Vec::new(), at),
            tube / 2.0,
        ),
        (
            "a ball shell",
            turned_about_z(band(thick, -FRAC_PI_2, FRAC_PI_2), Vec::new(), at),
            shell,
        ),
        (
            "half a ball shell",
            turned_about_z(band(thick, 0.0, FRAC_PI_4), Vec::new(), at),
            shell / 2.0,
        ),
        (
            "a ring",
            turned_about_z(round_a_ring(thick), Vec::new(), at),
            ring(thick),
        ),
        (
            "a hollow ring",
            turned_about_z(round_a_ring(3.0), vec![round_a_ring(3.0 - thick)], at),
            ring(3.0) - ring(3.0 - thick),
        ),
    ]
}

#[test]
fn a_thin_tube_ball_shell_or_ring_of_ours_reads_back_wherever_it_stands() {
    let mut lost = Vec::new();
    for thick in [0.1, 0.01] {
        for at in [DVec3::ZERO, DVec3::new(300.0, -240.0, 320.0)] {
            for (what, body, volume) in thin_bodies(thick, at) {
                let text = of(&body, 1.0).expect("a body of ours is written");
                let read = read(&text, 1.0)
                    .map(|bodies| bodies.iter().map(Body::volume).collect::<Vec<_>>());
                let kept = matches!(
                    read.as_deref(),
                    Ok([read]) if (read - volume).abs() <= 1e-9 * volume
                );
                if !kept {
                    lost.push(format!(
                        "{what}, {thick} thick at {at}, of {volume} mm³: {read:?}"
                    ));
                }
            }
        }
    }

    assert!(
        lost.is_empty(),
        "not read back as they were written:\n{}",
        lost.join("\n")
    );
}

/// The listing of a cube whose top a B-spline parts in two, the first two of
/// its faces.
fn a_cube_parted_in_two() -> (Listing, Numbers) {
    let across = Spline {
        degree: 2,
        poles: [(10.0, 5.0), (5.0, 9.0), (0.0, 5.0)]
            .map(|(x, y)| DVec3::new(x, y, 10.0))
            .to_vec(),
        weights: Vec::new(),
    };
    let text = a_cube_with_its_top_parted(&Imprint::Across(vec![across]), Planes::One);
    let mut read = read::listings(&text, 1.0).expect("the parted cube is read");
    let (listing, numbers) = read.remove(0);
    let beside: Vec<[usize; 2]> = numbers.unless_gone.iter().map(|&(two, _)| two).collect();
    assert_eq!(beside, [[0, 1]], "the cube is parted along one edge");
    (listing, numbers)
}

/// That cube laid, and the rank of its top, one face again.
fn a_cube_made_one_again() -> (brep::Body, usize) {
    let (listing, _) = a_cube_parted_in_two();
    let laid = Body::listed(&listing, WIDEST_SLACK).expect("the parted cube is laid");
    let cube = laid.brep().expect("a listing is laid exact").clone();
    let top = (cube.faces.iter())
        .position(|face| face.numbers == [0, 1])
        .expect("the two faces of the top are one");
    (cube, top)
}

#[test]
fn an_edge_is_gone_where_the_two_faces_it_parted_are_one_that_uses_no_edge_twice() {
    let (cube, _) = a_cube_made_one_again();

    assert!(gone_between(&cube, [0, 1]));
    assert!(gone_between(&cube, [1, 0]));
}

#[test]
fn an_edge_still_stands_between_two_faces_or_within_one_that_uses_it_twice() {
    let (cube, top) = a_cube_made_one_again();
    for wall in 2..7 {
        assert!(
            !gone_between(&cube, [0, wall]),
            "the top and the face {wall} are two faces"
        );
    }

    let mut parted = cube.clone();
    let mut other = parted.faces[top].clone();
    parted.faces[top].numbers = vec![0];
    other.numbers = vec![1];
    parted.faces.push(other);
    assert!(!gone_between(&parted, [0, 1]), "the top is two faces");

    let mut slit = cube.clone();
    let edge = (0..cube.edges.len())
        .map(|rank| EdgeId(rank as u32))
        .find(|edge| {
            let mut round_the_top = cube.faces[top].loops.iter().flatten();
            !round_the_top.any(|coedge| coedge.edge == *edge)
        })
        .expect("the cube has edges off its top");
    let there_and_back = [true, false].map(|forward| Coedge { edge, forward });
    slit.faces[top].loops.push(there_and_back.to_vec());
    assert!(
        !gone_between(&slit, [0, 1]),
        "the top is one face that runs along one edge there and back"
    );
}

fn a_curve_not_held() -> Unread {
    Unread::Unheld {
        entity: 7,
        keyword: "B_SPLINE_CURVE_WITH_KNOTS".to_owned(),
    }
}

#[test]
fn a_body_an_edge_still_stands_in_is_declined_by_what_is_said_of_that_edge() {
    let (listing, mut numbers) = a_cube_parted_in_two();
    let read = built(&listing, &numbers, WIDEST_SLACK).map(|body| body.volume());
    assert!(
        (read.as_ref()).is_ok_and(|volume| (volume - 1000.0).abs() <= 1e-9 * 1000.0),
        "the cube of 1000 mm³ made one again: {read:?}"
    );
    numbers.unless_gone.push(([0, 3], a_curve_not_held()));

    let read = built(&listing, &numbers, WIDEST_SLACK).map(|body| body.volume());

    assert_eq!(read, Err(a_curve_not_held()));
}

fn a_cube_parted_with_a_face_turned_over(rank: usize) -> (Listing, Numbers) {
    let (mut listing, numbers) = a_cube_parted_in_two();
    listing.faces[rank].outward = !listing.faces[rank].outward;
    (listing, numbers)
}

#[test]
fn a_face_turned_over_is_named_by_its_number_where_no_stand_in_curve_bounds_it() {
    for rank in 2..7 {
        let (listing, mut numbers) = a_cube_parted_with_a_face_turned_over(rank);
        let named = Unread::FaceInsideOut {
            face: numbers.faces[rank],
        };
        let read = built(&listing, &numbers, WIDEST_SLACK).map(|body| body.volume());
        assert_eq!(read, Err(named.clone()), "the curve gone from the top");

        let others: Vec<usize> = (0..7).filter(|&other| other != rank).collect();
        for pair in others.windows(2) {
            numbers.unless_gone = vec![([pair[0], pair[1]], a_curve_not_held())];
            let read = built(&listing, &numbers, WIDEST_SLACK).map(|body| body.volume());
            assert_eq!(read, Err(named.clone()), "a curve between {pair:?}");
        }
    }
}

#[test]
fn a_stand_in_curve_gone_from_within_a_face_turned_over_does_not_bound_it() {
    let (mut listing, numbers) = a_cube_parted_with_a_face_turned_over(0);
    listing.faces[1].outward = listing.faces[0].outward;
    let read = built(&listing, &numbers, WIDEST_SLACK).map(|body| body.volume());
    let named = Unread::FaceInsideOut {
        face: numbers.faces[0],
    };
    assert_eq!(read, Err(named));
}

#[test]
fn a_face_turned_over_that_a_stand_in_curve_bounds_is_refused_by_what_is_said_of_that_curve() {
    let other = Unread::Unheld {
        entity: 8,
        keyword: "BEZIER_CURVE".to_owned(),
    };
    for rank in 2..7 {
        let beside = if rank == 6 { 2 } else { rank + 1 };
        for bounds in [[rank, beside], [beside, rank], [0, rank]] {
            let (listing, mut numbers) = a_cube_parted_with_a_face_turned_over(rank);
            numbers.unless_gone = vec![([0, 1], other.clone()), (bounds, a_curve_not_held())];
            let read = built(&listing, &numbers, WIDEST_SLACK).map(|body| body.volume());
            assert_eq!(read, Err(a_curve_not_held()), "a curve between {bounds:?}");
        }
    }
}

fn cuboid([across, thick]: [f64; 2], at: DVec3) -> brep::Body {
    let outline = Contour::rectangle(DVec2::ZERO, DVec2::splat(across));
    let frame = Frame {
        origin: at,
        u: DVec3::X,
        v: DVec3::Y,
    };
    brep::Body::raised(&outline, &[], frame, DVec3::Z * thick).expect("a cuboid is raised")
}

/// A block of 8 mm³ beside a sheet of 12, too thin for a place of any of its
/// faces to be trusted.
fn a_block_beside_a_thin_sheet() -> brep::Body {
    let block = cuboid([2.0; 2], DVec3::new(0.0, 0.0, 10.0));
    let sheet = cuboid([2000.0, 3e-6], DVec3::ZERO);
    block.joined(&sheet).expect("the two are one body")
}

#[test]
fn a_body_enclosing_no_matter_is_refused_though_every_face_that_can_be_told_is_right() {
    let right = a_block_beside_a_thin_sheet();
    let mut inside_out = right.clone();
    let mut reversed = 0;
    for face in right.face_ids() {
        let corners = right.face(face).loops.iter().flatten().flat_map(|coedge| {
            let ends = right.edges[coedge.edge.0 as usize].ends;
            ends.expect("a cuboid has corners")
        });
        let of_the_sheet =
            (corners.into_iter()).all(|corner| right.vertices[corner.0 as usize].point.z < 1.0);
        if of_the_sheet {
            turn_over(&mut inside_out.faces[face.0 as usize]);
            reversed += 1;
        }
    }
    assert_eq!((reversed, right.face_ids().count()), (6, 12));
    assert!((right.volume() - 20.0).abs() <= 1e-6, "{}", right.volume());
    let volume = inside_out.volume();
    assert!((volume + 4.0).abs() <= 1e-6, "{volume}");

    assert!(facing::inside_out(&right).is_none(), "the body as built");
    assert!(
        facing::inside_out(&inside_out).is_some(),
        "a body of {volume} mm³ is let through"
    );
}

/// A cube of 10, its top a bulge whose middle pole stands 3 over it, all of the
/// patch `up` off the four edges round it.
fn a_cube_with_a_bulging_top(up: f64) -> brep::Body {
    let mut bulging = cuboid([10.0; 2], DVec3::ZERO);
    let top = (bulging.surfaces.iter())
        .position(|surface| surface.distance(DVec3::new(5.0, 5.0, 10.0)).abs() < 1e-9)
        .expect("the cuboid has a top");
    let poles = (0..9).map(|rank| {
        DVec3::new(
            5.0 * f64::from(rank / 3),
            5.0 * f64::from(rank % 3),
            up + if rank == 4 { 13.0 } else { 10.0 },
        )
    });
    let over = WrittenSurface {
        degrees: [2, 2],
        counts: [3, 3],
        poles: poles.collect(),
        weights: None,
        knots: [vec![(0.0, 3), (1.0, 3)], vec![(0.0, 3), (1.0, 3)]],
    };
    bulging.surfaces[top] =
        Surface::Spline(SplineSurface::try_from(over).expect("the bulge is held"));
    bulging
}

/// The face turned over, its loops run the other way round.
fn turn_over(face: &mut brep::Face) {
    face.flipped = !face.flipped;
    for lap in &mut face.loops {
        lap.reverse();
        for coedge in lap {
            coedge.forward = !coedge.forward;
        }
    }
}

#[test]
fn a_body_that_cannot_be_weighed_is_not_told_to_face_out() {
    let plain = cuboid([10.0; 2], DVec3::ZERO);
    assert!(facing::inside_out(&plain).is_none(), "the plain cuboid");

    let bulging = a_cube_with_a_bulging_top(1.0);
    let volume = bulging.volume();
    assert!(volume.is_nan(), "a patch off its edges is weighed {volume}");
    assert!(
        facing::inside_out(&bulging).is_some(),
        "a body of {volume} mm³ is let through"
    );
}

#[test]
fn a_body_with_a_free_form_face_is_told_to_face_out_or_in_by_what_it_weighs() {
    let bulging = a_cube_with_a_bulging_top(0.0);
    let volume = bulging.volume();
    let expected = 1000.0 + 3.0 * 100.0 / 9.0;
    assert!(
        (volume - expected).abs() <= 1e-12 * expected,
        "{volume}, not {expected}"
    );
    assert_eq!(facing::inside_out(&bulging), None, "the body as built");

    let mut inside_out = bulging.clone();
    inside_out.faces.iter_mut().for_each(turn_over);
    let volume = inside_out.volume();
    assert!((volume + expected).abs() <= 1e-12 * expected, "{volume}");
    assert!(
        facing::inside_out(&inside_out).is_some(),
        "a body of {volume} mm³ is let through"
    );
}
