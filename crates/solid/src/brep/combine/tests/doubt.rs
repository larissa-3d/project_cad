//! Two cylinders standing too near each other are let through the boolean
//! only once it has declined them, and only where the drawing holds (#706);
//! a body built so stays in doubt, and every later step on it is checked.
//!
//! The pair here is a shaft and a bore of its own radius leaning a hair off
//! its axis. Bored square across by its radius as well, the shaft comes out
//! drawn crossed at every length and lean tried, so the step is refused.
//! With a post slanted through it, it is drawn uncrossed at its own size,
//! and crossed within a body thousands of times as large: a block joined far
//! enough away, clear of both walls, makes the body that large, and the step
//! joining it answers for the pair although it touches neither of them. The
//! same block joins the shaft and its post unbored, drawn uncrossed.
//!
//! How far is enough depends on the platform's arithmetic: a Mac still draws
//! the pair uncrossed with the block 4000 away, where Linux crosses it at
//! 1000. `FAR` is ten times the higher of the two.
//!
//! An elliptic wall or a cone stands in the same gate (#720): bored square
//! across by a bore of the shaft's radius, a shaft of half-axes 5.2 and 5, or
//! one narrowing from 5.02 to 5, is drawn crossed or open where a second
//! bore of that radius leans a ten-thousandth of a degree off its axis, and
//! the step is refused as the cylinders' is. The same bores a thousandth or a
//! hundredth of a degree off are drawn whole, and built.
//!
//! A cone and a wall that never meet, a rod beside its flank, stand in it too
//! where they pass each other closer than a chord's sag: the body is built,
//! and is in doubt for it, where the same rod a tenth off is not.
//!
//! Far from the origin the drawing looked at is the one the view cuts there,
//! as finely as the size of the body asks (#1347): a shaft bored square across
//! and again a five-hundredth of a degree off its axis, 3000 away, crosses cut
//! that finely and not at the same share of that distance. Asked as finely as
//! its size wants, it is drawn whole by the coarser cut, and kept on that one.
//!
//! A body is also laid again without a boolean — its edges rejoined, a face
//! replaced, a ball read about another axis — and what is laid stays in
//! doubt, or the next step on it would go unchecked. Rejoined, that is read
//! off the step refused; replaced and read again, off a body told to be in
//! doubt, no pair of walls being needed to lay one again.

use std::f64::consts::PI;

use super::*;
use crate::brep::Declined;
use crate::brep::combine::doubt::VIEWED;
use crate::brep::relation::COARSEST_DRAWN;
use crate::brep::turned::tests::about_y;
use crate::brep::turned::tests::round::{ball, turned};
use crate::soundness;
use crate::turning::{Axis, Corner, Straight, Turn};

/// A cylinder of `radius` about an axis through the origin leaning
/// `degrees` from Z towards `towards`, running `half` to either side.
fn slanted(towards: DVec3, degrees: f64, radius: f64, half: f64) -> Body {
    slanted_at(DVec3::ZERO, towards, degrees, radius, half)
}

/// The same, its axis through `middle`.
fn slanted_at(middle: DVec3, towards: DVec3, degrees: f64, radius: f64, half: f64) -> Body {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let axis = DVec3::Z * cos + towards * sin;
    let u = DVec3::Z.cross(towards);
    let frame = Frame {
        origin: middle - axis * half,
        u,
        v: axis.cross(u),
    };
    Body::raised(&circle([0.0, 0.0], radius), &[], frame, axis * 2.0 * half)
        .expect("a slanted cylinder raises")
}

/// A shaft with a post through it at 60°.
fn posted() -> Body {
    standing([0.0, 0.0], 5.0, -5.0, 5.0)
        .joined(&slanted(DVec3::Y, 60.0, 3.0, 20.0))
        .expect("the post joins the shaft")
}

/// The same, cut by a bore of the shaft's radius leaning a thousandth of a
/// degree off it.
fn posted_and_bored() -> Body {
    posted()
        .cut_by(&slanted(DVec3::Y, 1e-3, 5.0, 20.0))
        .expect("a pair whose drawing holds is let through")
}

const FAR: f64 = 50_000.0;

/// An elliptic shaft about Z from -2 to 2, its major half-axis `first` along
/// Y and its minor one `second` along X.
fn elliptic_shaft(first: f64, second: f64) -> Body {
    let outline = Contour {
        corners: vec![DVec2::Y * first],
        runs: vec![Run::Oval {
            center: DVec2::ZERO,
            first: DVec2::Y * first,
            second,
            turn: TAU,
        }],
    };
    Body::raised(&outline, &[], ground(-2.0), DVec3::Z * 4.0).expect("an elliptic shaft raises")
}

/// A cone about Z from `from` to `to`, of radius `foot` at the bottom and
/// `top` at the top.
pub(super) fn conical(foot: f64, top: f64, from: f64, to: f64) -> Body {
    let corners = [[0.0, 0.0], [to - from, 0.0], [to - from, top], [0.0, foot]];
    let straight = Straight {
        side: 1.0,
        contours: vec![
            corners
                .iter()
                .enumerate()
                .map(|(run, at)| Corner {
                    at: DVec2::from(*at),
                    run: run as u32,
                    bend: None,
                })
                .collect(),
        ],
        runs: 4,
        last_off_the_axis: Some(3),
    };
    let turn = Turn {
        axis: Axis {
            origin: DVec2::ZERO,
            direction: DVec2::X,
        },
        angle: TAU,
        resolution: 0.0,
        on_the_axis: 0.0,
    };
    let frame = Frame {
        origin: DVec3::Z * from,
        u: DVec3::Z,
        v: DVec3::X,
    };
    Body::turned(&straight, frame, &turn).expect("a cone turns")
}

/// A cone about Z from -2 to 2.
fn conical_shaft(foot: f64, top: f64) -> Body {
    conical(foot, top, -2.0, 2.0)
}

/// The shaft bored square across by a bore of radius 5, then by a second one
/// leaning `degrees` off its axis towards X.
fn bored_across_then_leaning(shaft: &Body, degrees: f64) -> Result<Body, Declined> {
    shaft
        .cut_by(&slanted(DVec3::Y, 90.0, 5.0, 8.0))
        .expect("a bore square to the shaft")
        .cut_by(&slanted(DVec3::X, degrees, 5.0, 8.0))
}

/// A block of ten a side, `away` from the origin along X.
fn away(away: f64) -> Body {
    block([away, 0.0, 0.0], [away + 10.0, 10.0, 10.0])
}

#[test]
fn two_cylinders_let_through_whose_drawing_crosses_stay_declined_as_unsupported() {
    let bored = standing([0.0, 0.0], 5.0, -2.0, 2.0)
        .cut_by(&slanted(DVec3::Y, 90.0, 5.0, 8.0))
        .expect("a bore square to the shaft");
    let declined = bored.cut_by(&slanted(DVec3::X, 1e-4, 5.0, 8.0)).err();
    assert_eq!(declined, Some(Declined::Unsupported));
}

#[test]
fn an_elliptic_shaft_and_a_bore_let_through_whose_drawing_crosses_stay_declined_as_unsupported() {
    let declined = bored_across_then_leaning(&elliptic_shaft(5.2, 5.0), 1e-4).err();
    assert_eq!(declined, Some(Declined::Unsupported));
}

#[test]
fn a_cone_and_a_bore_let_through_whose_drawing_crosses_stay_declined_as_unsupported() {
    let declined = bored_across_then_leaning(&conical_shaft(5.02, 5.0), 1e-4).err();
    assert_eq!(declined, Some(Declined::Unsupported));
}

#[test]
fn the_same_elliptic_shaft_is_built_where_its_second_bore_leans_ten_times_as_much() {
    let built = bored_across_then_leaning(&elliptic_shaft(5.2, 5.0), 1e-3);
    assert_eq!(built.err(), None);
}

#[test]
fn the_same_cone_is_built_where_its_second_bore_leans_a_hundred_times_as_much() {
    let built = bored_across_then_leaning(&conical_shaft(5.02, 5.0), 1e-2);
    assert_eq!(built.err(), None);
}

/// A cone of radius 5 at its foot and 1 at eight above it, and a rod of
/// radius 1 along Y from -2 to 20 beside its wall at half its height, `gap`
/// off the ruling it comes nearest. They never meet.
fn a_cone_and_a_rod_beside_it(gap: f64) -> (Body, Body) {
    let ruling = 5.0 - 0.5 * 4.0;
    let center = ruling + (1.0 + gap) * (1.0f64 + 0.25).sqrt();
    let frame = Frame {
        origin: DVec3::new(center, -2.0, 4.0),
        u: DVec3::Z,
        v: DVec3::X,
    };
    let rod =
        Body::raised(&circle([0.0, 0.0], 1.0), &[], frame, DVec3::Y * 22.0).expect("a rod raises");
    (conical(5.0, 1.0, 0.0, 8.0), rod)
}

#[test]
fn a_cone_and_a_rod_closer_than_a_chord_s_sag_without_meeting_are_let_through_and_hold_their_volume()
 {
    let (cone, rod) = (PI * 8.0 / 3.0 * 31.0, PI * 22.0);
    for gap in [0.002, 0.01] {
        let (frustum, beside) = a_cone_and_a_rod_beside_it(gap);
        for (what, answered, reasoned) in [
            (
                "the cone joined to the rod",
                frustum.joined(&beside),
                cone + rod,
            ),
            (
                "the rod joined to the cone",
                beside.joined(&frustum),
                cone + rod,
            ),
            ("the cone cut by the rod", frustum.cut_by(&beside), cone),
            ("the rod cut by the cone", beside.cut_by(&frustum), rod),
        ] {
            let what = format!("{what}, the rod {gap} off the ruling");
            let body = answered.unwrap_or_else(|declined| panic!("{what}: {declined:?}"));
            assert!(body.doubt, "{what}: let through, so in doubt");
            assert!(
                (body.volume() - reasoned).abs() <= 1e-9 * reasoned,
                "{what}: the exact volume is {}, the arithmetic {reasoned}",
                body.volume()
            );
            let reach = body.scale().reach();
            assert_eq!(soundness::listed(&body.listing(), reach), Ok(()), "{what}");
            for share in [COARSEST_DRAWN, VIEWED] {
                let drawn = body.triangles(share * reach);
                assert_eq!(soundness::closed(&drawn), Ok(()), "{what}, at {share}");
                assert_eq!(soundness::uncrossed(&drawn), Ok(()), "{what}, at {share}");
            }
        }
    }
}

#[test]
fn the_same_rod_further_than_a_chord_s_sag_from_the_cone_is_built_without_being_let_through() {
    let (frustum, rod) = a_cone_and_a_rod_beside_it(0.1);
    let joined = frustum.joined(&rod).expect("a rod clear of the cone joins");
    assert!(!joined.doubt);
}

#[test]
fn a_step_far_from_two_cylinders_let_through_is_built_where_their_drawing_still_holds() {
    let joined = posted_and_bored().joined(&away(200.0));
    assert_eq!(joined.err(), None);
}

#[test]
fn a_step_far_from_two_cylinders_let_through_is_declined_where_their_drawing_no_longer_holds() {
    let far = away(FAR);
    let uncut = posted().joined(&far).expect("the block joins the shaft");
    let drawn = uncut.triangles(1e-3 * uncut.scale().reach());
    assert_eq!(soundness::uncrossed(&drawn), Ok(()), "without the bore");
    let declined = posted_and_bored().joined(&far).err();
    assert_eq!(declined, Some(Declined::Unsupported));
}

#[test]
fn a_body_in_doubt_far_from_the_origin_is_kept_only_where_it_is_drawn_whole_when_asked_as_finely_as_its_size_wants()
 {
    let mut wrong = Vec::new();
    for place in DVec3::AXES.map(|axis| axis * 3000.0) {
        let answered = slanted_at(place, DVec3::Y, 0.0, 5.0, 4.0)
            .cut_by(&slanted_at(place, DVec3::Y, 90.0, 5.0, 8.0))
            .expect("a bore square to the shaft")
            .cut_by(&slanted_at(place, DVec3::Y, 2e-3, 5.0, 8.0));
        let Ok(body) = answered else {
            assert_eq!(answered.err(), Some(Declined::Unsupported), "at {place}");
            continue;
        };
        assert!(body.doubt, "at {place}: let through, so in doubt");
        let (low, high) = body.bounds().expect("the body holds matter");
        let cut = body.triangles_by_face(VIEWED * (high - low).max_element());
        let flaw = (soundness::closed(&cut.triangles))
            .and_then(|()| soundness::uncrossed(&cut.triangles))
            .err();
        if !cut.uncut.is_empty() || flaw.is_some() {
            wrong.push(format!(
                "at {place}: kept, with {} faces uncut and {flaw:?}",
                cut.uncut.len()
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_body_in_doubt_with_its_edges_rejoined_is_still_refused_the_step_its_drawing_does_not_hold() {
    let rejoined = posted_and_bored()
        .rejoined_at(&[])
        .expect("the body is laid again as it stands");
    let declined = rejoined.joined(&away(FAR)).err();
    assert_eq!(declined, Some(Declined::Unsupported));
}

#[test]
fn a_body_with_a_face_replaced_is_in_doubt_where_it_was_and_only_there() {
    for doubt in [true, false] {
        let body = Body {
            doubt,
            ..block([0.0; 3], [10.0; 3])
        };
        let gone = body.face_ids().next().expect("a block has faces");
        let face = body.face(gone).clone();
        let replaced = body
            .replaced(&[gone], body.surface(face.surface).clone(), face)
            .expect("a face laid again on its own plane is taken");
        assert_eq!(
            replaced.doubt, doubt,
            "laid again off a body in doubt: {doubt}"
        );
    }
}

#[test]
fn a_ball_read_about_another_axis_is_in_doubt_where_it_was_and_only_there() {
    let about_y_axis = turned(&ball(), 360.0);
    let upright = Frame {
        origin: DVec3::ZERO,
        u: DVec3::Y,
        v: DVec3::Z,
    };
    let about_z_axis =
        Body::turned(&ball(), upright, &about_y(360.0)).expect("the ball turns about Z");
    for doubt in [true, false] {
        let told = Body {
            doubt,
            ..about_z_axis.clone()
        };
        let [None, Some(read)] = aligned(&about_y_axis, &told, told.scale()) else {
            panic!("the second ball is read about the first's axis");
        };
        assert_ne!(read.surfaces, told.surfaces, "read about another axis");
        assert_eq!(read.doubt, doubt, "read off a body in doubt: {doubt}");
    }
}
