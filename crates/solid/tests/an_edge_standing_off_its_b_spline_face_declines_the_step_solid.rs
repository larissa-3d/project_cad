//! How far the edges round a face on a B-spline surface may stand off it: no
//! more than rounding, which grows with the size of the part. A solid with one
//! further off is declined by that edge, never as something the kernel does not
//! do.
//!
//! Closes #1457 — the whole transcription is in
//! `crates/solid/tests/a_b_spline_face_read_from_step.rs`; these are the
//! bullets on its edges.
//! - out of the issue's scope, edges standing off their faces: they decline the
//!   solid, by the number of an edge that does, whether a millionth of a
//!   millimetre off or a thousandth, all along the edge or between its two ends
//!   alone — `a_patch_standing_off_its_edges_by_more_than_rounding_is_declined_by_one_of_them`,
//!   `an_edge_leaving_its_patch_between_its_ends_is_declined_by_its_number`
//! - one a rounding off opens —
//!   `a_patch_a_rounding_off_its_edges_opens`
//! - the tolerance follows the size of the part: a box of three metres and one
//!   of three tenths of a millimetre open, and are told apart by what is a
//!   rounding at their own size —
//!   `a_box_of_metres_or_of_tenths_of_a_millimetre_is_held_to_its_own_rounding`
//! - found in review: a corner standing off the patch it borders, its edges'
//!   curves in place, is declined as one off a plane is —
//!   `a_corner_off_a_bulge_is_declined_as_one_off_a_plane_is`; one a rounding
//!   off opens — `a_corner_a_rounding_off_a_bulge_opens`

mod patches;

use glam::DVec2;
use larissa_solid::Body;
use larissa_solid::step::{self, Unread};

use patches::draft::Unit;
use patches::{BULGING_BOX_VOLUME, box_with_a_top, face_named, line_of, prism, scaled, the_bulge};

/// The instances a line names.
fn references(line: &str) -> Vec<usize> {
    let (_, held) = line.split_once('=').expect("an instance line");
    (held.split('#').skip(1))
        .map(|rest| {
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().expect("an instance number")
        })
        .collect()
}

/// The numbers of the edges round the face named `name`.
fn edges_round(text: &str, name: &str) -> Vec<usize> {
    let bound = references(line_of(text, face_named(text, name)))[0];
    let lap = references(line_of(text, bound))[0];
    (references(line_of(text, lap)).into_iter())
        .map(|used| references(line_of(text, used))[0])
        .collect()
}

#[track_caller]
fn opens_as_a_bulging_box(text: &str, scale: f64, what: &str) {
    let bodies: Vec<Body> =
        step::read(text, 1.0).unwrap_or_else(|unread| panic!("{what} does not open: {unread:?}"));
    let volume = BULGING_BOX_VOLUME * scale.powi(3);
    let read = bodies[0].volume();
    assert!(
        bodies.len() == 1 && bodies[0].is_exact() && (read - volume).abs() <= 1e-7 * volume,
        "{what} encloses {read} mm³, not {volume}"
    );
}

#[track_caller]
fn is_declined_by_an_edge_of_a_bulge(text: &str, what: &str) {
    let mut round = edges_round(text, "Top");
    round.extend(edges_round(text, "Bottom"));
    let unread = step::read(text, 1.0).err();
    assert!(
        matches!(&unread, Some(Unread::EdgeOffItsFaces { edge }) if round.contains(edge)),
        "{what} is answered {unread:?}, not by one of the edges {round:?} round its bulges"
    );
}

#[test]
fn a_patch_standing_off_its_edges_by_more_than_rounding_is_declined_by_one_of_them() {
    for off in [1e-6, 1e-5, 1e-3, 1e-2] {
        is_declined_by_an_edge_of_a_bulge(
            &scaled(1.0, off),
            &format!("a box of 30 mm whose bulges stand {off} mm off their edges"),
        );
    }
}

#[test]
fn a_patch_a_rounding_off_its_edges_opens() {
    opens_as_a_bulging_box(
        &scaled(1.0, 5e-9),
        1.0,
        "a box of 30 mm whose bulges stand 5e-9 mm off their edges",
    );
}

/// The pole in the middle of the front of the top raised, the patch leaves its
/// front edge by half of that halfway along, and meets every corner.
#[test]
fn an_edge_leaving_its_patch_between_its_ends_is_declined_by_its_number() {
    for off in [1e-6, 1e-3] {
        let mut top = the_bulge(glam::DVec2::new(30.0, 20.0), 10.0, 5.0);
        top.poles[1][0].z += 2.0 * off;
        let text = box_with_a_top(&top);
        assert_eq!(
            step::read(&text, 1.0).err(),
            Some(Unread::EdgeOffItsFaces {
                edge: edges_round(&text, "Top")[0]
            }),
            "a top whose front leaves its edge by {off} mm halfway along"
        );
    }
}

/// Two places are one within a billionth of the size of the part, and never
/// closer than a billionth of a millimetre.
#[test]
fn a_box_of_metres_or_of_tenths_of_a_millimetre_is_held_to_its_own_rounding() {
    for (size, scale, rounding, off) in [
        ("three metres", 100.0, 5e-7, 1e-4),
        ("three tenths of a millimetre", 0.01, 1e-10, 1e-7),
    ] {
        for stands in [0.0, rounding] {
            opens_as_a_bulging_box(
                &scaled(scale, stands),
                scale,
                &format!("a box of {size} whose bulges stand {stands} mm off their edges"),
            );
        }
        is_declined_by_an_edge_of_a_bulge(
            &scaled(scale, off),
            &format!("a box of {size} whose bulges stand {off} mm off their edges"),
        );
    }
}

/// The three sizes a box of 30 by 20 by 10 is written at, and a rounding there.
const SIZES: [(f64, f64); 3] = [(0.01, 1e-10), (1.0, 5e-9), (100.0, 5e-7)];

/// The corner above the origin, where the first edge round the face 'Top'
/// starts, raised by `off` along Z: its point alone, its edges' curves left
/// where they are. Handed back with the numbers of the two edges of the top
/// that end there.
fn with_its_corner_raised(text: &str, off: f64) -> (String, [usize; 2]) {
    let round = edges_round(text, "Top");
    let corner = references(line_of(text, round[0]))[0];
    let point = references(line_of(text, corner))[0];
    let line = line_of(text, point);
    let (rest, height) = line.rsplit_once(',').expect("three coordinates");
    let height: f64 = (height.trim_end_matches("));").parse()).expect("a height");
    assert!(rest.ends_with("(0.0,0.0") && height > 0.0, "{line}");
    let raised = text.replace(line, &format!("{rest},{:?}));", height + off));
    assert_ne!(raised, text, "the corner is not raised by {off}");
    (raised, [round[0], round[3]])
}

#[test]
fn a_corner_off_a_bulge_is_declined_as_one_off_a_plane_is() {
    let mut otherwise = Vec::new();
    for (scale, _) in SIZES {
        let size = DVec2::new(30.0, 20.0) * scale;
        let base = [
            DVec2::ZERO,
            DVec2::new(size.x, 0.0),
            size,
            DVec2::new(0.0, size.y),
        ];
        let flat = prism(Unit::Millimetres, &base, 10.0 * scale, [None, None]);
        for (top, text) in [("plane", flat), ("bulging", scaled(scale, 0.0))] {
            let (raised, ending) = with_its_corner_raised(&text, 1e-3);
            let read = step::read(&raised, 1.0);
            let declined =
                matches!(&read, Err(Unread::EdgeOffItsFaces { edge }) if ending.contains(edge));
            if !declined {
                let read = read.map(|bodies| bodies.len());
                otherwise.push(format!("{} mm long, its top {top}: {read:?}", size.x));
            }
        }
    }
    assert!(
        otherwise.is_empty(),
        "a corner raised by 1e-3 mm is not declined by an edge ending there, on a box\n{}",
        otherwise.join("\n")
    );
}

#[test]
fn a_corner_a_rounding_off_a_bulge_opens() {
    for (scale, rounding) in SIZES {
        let (raised, _) = with_its_corner_raised(&scaled(scale, 0.0), rounding);
        opens_as_a_bulging_box(
            &raised,
            scale,
            &format!(
                "a box {} mm long, a corner raised by {rounding} mm",
                30.0 * scale
            ),
        );
    }
}
