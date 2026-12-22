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
//! A body is also laid again without a boolean — its edges rejoined, a face
//! replaced, a ball read about another axis — and what is laid stays in
//! doubt, or the next step on it would go unchecked. Rejoined, that is read
//! off the step refused; replaced and read again, off a body told to be in
//! doubt, no pair of walls being needed to lay one again.

use super::*;
use crate::brep::Declined;
use crate::brep::turned::tests::about_y;
use crate::brep::turned::tests::round::{ball, turned};
use crate::soundness;

/// A cylinder of `radius` about an axis through the origin leaning
/// `degrees` from Z towards `towards`, running `half` to either side.
fn slanted(towards: DVec3, degrees: f64, radius: f64, half: f64) -> Body {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let axis = DVec3::Z * cos + towards * sin;
    let u = DVec3::Z.cross(towards);
    let frame = Frame {
        origin: axis * -half,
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
            .replaced(&[gone], *body.surface(face.surface), face)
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
