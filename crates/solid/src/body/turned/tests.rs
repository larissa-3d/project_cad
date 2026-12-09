//! A profile across its axis is turned only within the band of the axis,
//! where the drawing can only have meant it on the axis (#487, #488): past
//! it, the turn is declined.
//!
//! The flats' own turn, which laid such a profile on its axis first, went
//! with them (#579), and its tests with it.

use std::f64::consts::TAU;

use glam::{DVec2, DVec3};

use super::*;
use crate::Body;
use crate::Loop;
use crate::brep::Declined;
use crate::profile::Contour;
use crate::soundness::closed;
use crate::turning::Axis;

const FLAT: Frame = Frame {
    origin: DVec3::ZERO,
    u: DVec3::X,
    v: DVec3::Y,
};

const V: Axis = Axis {
    origin: DVec2::ZERO,
    direction: DVec2::Y,
};

fn drawn(points: &[DVec2]) -> Profile<'_> {
    Profile {
        exact: Some((Contour::straight(points.to_vec()), Vec::new())),
        sampled: Loop::straight(points),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

fn square(left: f64) -> Vec<DVec2> {
    vec![
        DVec2::new(left, 0.0),
        DVec2::new(1.0, 0.0),
        DVec2::new(1.0, 1.0),
        DVec2::new(left, 1.0),
    ]
}

#[test]
fn a_profile_across_its_axis_past_the_band_is_declined() {
    for (left, declined) in [(-1.1e-3, true), (-0.9e-3, false)] {
        let across = square(left);
        let profile = drawn(&across);
        let turn = Turn::of(V, TAU, 0.0, &profile);
        let turned = Body::default().tool_turned(&profile, FLAT, &turn);
        if declined {
            assert_eq!(turned, Err(Declined::Profile), "{left} across the axis");
        } else {
            let turned = turned.expect("a square within the band of its axis");
            assert_eq!(
                closed(&turned.triangles()),
                Ok(()),
                "{left} across the axis"
            );
        }
    }
}
