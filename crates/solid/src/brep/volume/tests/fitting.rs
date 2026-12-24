//! An edge that lies on a wall, to within what rounding may leave of a place,
//! is read where it stands (#1317): its flux is the 1-form along its own
//! curve, and no strip is owed that would pay for reading it anywhere else.

use super::*;
use crate::brep::scale::Scale;
use crate::brep::surface::Cylinder;
use crate::brep::turned::tests::about_y;
use crate::brep::{Coedge, FaceId};

/// How far inside its slanted rim the wall stands: under a quarter of what
/// `closing.rs` lets an edge stand off a face by and still lie on it, at a
/// reach of [`REACH`], and tens of millions of times the last bit of the
/// wall's radius.
const INSIDE: f64 = 1e-7;

/// The reach the body is said to have.
const REACH: f64 = 4e6;

/// How many roundings of the numbers it adds up a sum of some hundreds of
/// terms may lose, read in one order or in another.
const LAST_BITS: f64 = 8.0;

/// A shaft of radius 5 standing at `place` along Y, cut off at a slant, its
/// wall then taken in by [`INSIDE`]: the shaft, its wall, and the use the wall
/// makes of the ellipse the slant cuts it along.
fn shaft_cut_at_a_slant(place: DVec3) -> (Body, FaceId, Cylinder, usize, Coedge) {
    let standing = Frame {
        origin: place,
        ..ground()
    };
    let profile = crate::brep::turned::tests::round::bent(&[&[
        ([0.0, 0.0], None),
        ([10.0, 0.0], None),
        ([10.0, 5.0], None),
        ([0.0, 5.0], None),
    ]]);
    let up = DVec3::new(0.25, 1.0, 0.0).normalize();
    let leaning = Frame {
        origin: place + DVec3::Y * 6.0,
        u: DVec3::Z,
        v: up.cross(DVec3::Z),
    };
    let wide = Contour::rectangle(DVec2::splat(-30.0), DVec2::splat(30.0));
    let above = Body::raised(&wide, &[], leaning, up * 30.0).expect("a block raises");
    let mut body = Body::turned(&profile, standing, &about_y(360.0))
        .expect("the shaft turns")
        .cut_by(&above)
        .expect("the block cuts the shaft");
    body.scale = Scale::of(REACH);
    let mut walls = body.face_ids().filter_map(|face| {
        let surface = body.face(face).surface;
        match body.surface(surface) {
            Surface::Cylinder(wall) => Some((face, surface, *wall)),
            _ => None,
        }
    });
    let (face, surface, mut wall) = walls.next().expect("the shaft has a wall");
    assert!(walls.next().is_none(), "the shaft has one wall");
    drop(walls);
    wall.radius -= INSIDE;
    body.surfaces[surface.0 as usize] = Surface::Cylinder(wall);
    let (rank, coedge) = body
        .face(face)
        .loops
        .iter()
        .flatten()
        .copied()
        .enumerate()
        .find(|(_, coedge)| matches!(body.curve(body.edge(coedge.edge).curve), Curve::Conic(_)))
        .expect("the slant cuts the wall along an ellipse");
    (body, face, wall, rank, coedge)
}

/// `−∫ h (r + o·ρ) (ẋ·(a × ρ)) dt`, the 1-form of a wall of radius `r` whose
/// axis `a` runs through `o`, `ρ` the direction from the axis to the point the
/// curve passes through at `ẋ`, `h` along the axis; and the sum of what each
/// term weighs.
fn along_its_own_curve(wall: &Cylinder, curve: &Curve, from: f64, to: f64) -> [f64; 2] {
    let mut sums = [0.0, 0.0];
    for [start, end] in panels(curve, from, to) {
        let (middle, half) = ((start + end) / 2.0, (end - start) / 2.0);
        for (node, weight) in GAUSS_LEGENDRE {
            for side in [-1.0, 1.0] {
                let t = middle + side * node * half;
                let (from, speed) = (curve.point(t) - wall.origin, curve.derivative(t));
                let height = from.dot(wall.axis);
                let outward = (from - wall.axis * height).normalize();
                let turning = speed.dot(wall.axis.cross(outward));
                let term =
                    -height * (wall.radius + wall.origin.dot(outward)) * turning * weight * half;
                sums = [sums[0] + term, sums[1] + term.abs()];
            }
        }
    }
    sums
}

#[test]
fn an_edge_that_lies_on_a_wall_within_rounding_is_read_where_it_stands() {
    for place in [DVec3::ZERO, DVec3::new(70.0, -90.0, 110.0)] {
        let (body, face, wall, rank, coedge) = shaft_cut_at_a_slant(place);
        let edge = body.edge(coedge.edge);
        let read = body
            .fluxes(face)
            .nth(rank)
            .expect("the edge adds its share");

        let [own, weighed] = along_its_own_curve(&wall, body.curve(edge.curve), edge.from, edge.to);

        let own = if coedge.forward { own } else { -own };
        let bound = LAST_BITS * f64::EPSILON * weighed;
        assert!(
            (read - own).abs() <= bound,
            "the slanted rim of a shaft standing {place} away adds {read}, {:+.3e} off the {own} \
             it adds along its own curve, where the last bits hold {bound:.1e}",
            read - own
        );
    }
}
