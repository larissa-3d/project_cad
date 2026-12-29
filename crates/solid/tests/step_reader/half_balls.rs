//! The half of a ball of radius 5 about the origin that stands along +Y, built
//! each way its rim can come out, the bore that goes through it, and the matter
//! that bore takes.

use std::f64::consts::{FRAC_PI_2, PI};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Loop};

use super::thin_features::{cuboid, raised};
use super::turned_features::{ball, turned_about};

/// Half a ball of radius 5.
pub const HALF_BALL: f64 = 250.0 * PI / 3.0;

/// A rod along x about the line at `at`, its y and its z.
pub fn level_rod(at: [f64; 2], radius: f64, from: f64, to: f64) -> Body {
    let across = Frame {
        origin: DVec3::X * from,
        u: DVec3::Y,
        v: DVec3::Z,
    };
    raised(Contour::circle(DVec2::from(at), radius), across, to - from)
}

/// The half of the ball of radius 5 about the origin that stands along +Y,
/// its rim one circle.
pub fn half_ball_turned() -> Body {
    let quarter = Contour {
        corners: vec![DVec2::ZERO, DVec2::X * 5.0, DVec2::Y * 5.0],
        runs: vec![
            Run::Straight,
            Run::Round {
                center: DVec2::ZERO,
                turn: FRAC_PI_2,
            },
            Run::Straight,
        ],
    };
    let about_y = Frame {
        origin: DVec3::ZERO,
        u: DVec3::Z,
        v: DVec3::Y,
    };
    turned_about(about_y, quarter, &[])
}

/// The same half ball, its rim two arcs joined at the poles of the ball.
pub fn half_ball_cut() -> Body {
    let below = cuboid([-9.0; 3], [9.0, 0.0, 9.0]);
    let half = ball(DVec3::ZERO, 5.0).difference(&below);
    half.expect("the ball is cut in half")
}

/// The same half ball turned half a turn about Z, which lies in its flat.
pub fn half_ball_turned_about_z() -> Body {
    let half = Contour {
        corners: vec![DVec2::Y * -5.0, DVec2::Y * 5.0],
        runs: vec![
            Run::Round {
                center: DVec2::ZERO,
                turn: PI,
            },
            Run::Straight,
        ],
    };
    let along: Vec<DVec2> = (0..=32)
        .map(|rank| DVec2::from_angle(PI * (f64::from(rank) / 32.0 - 0.5)) * 5.0)
        .collect();
    let profile = Profile {
        exact: Some((half, Vec::new())),
        sampled: Loop::straight(&along),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let upright = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Z,
    };
    let axis = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    Body::default()
        .tool_turned(&profile, upright, &Turn::of(axis, PI, 0.0, &profile))
        .expect("the exact kernel turns the half ball")
}

/// What a bore of radius 1 along x takes out of the half ball, whose flat it
/// stands clear of, touches or opens: over its width, y = `at[0]` - cos t, the
/// integral of 2 sqrt(25 - y² - z²) up its height, which is
/// z sqrt(k² - z²) + k² asin(z / k) where k² = 25 - y².
pub fn bored_out_of_the_half_ball([y, z]: [f64; 2]) -> f64 {
    let up_to = |k_squared: f64, z: f64| {
        z * (k_squared - z * z).sqrt() + k_squared * (z / k_squared.sqrt()).asin()
    };
    let steps = 4096;
    let from = y.min(1.0).acos();
    let step = (PI - from) / f64::from(steps);
    let slices = (0..=steps).map(|rank| {
        let (sin, cos) = (from + step * f64::from(rank)).sin_cos();
        let k_squared = 25.0 - (y - cos).powi(2);
        let weight = match rank {
            _ if rank == 0 || rank == steps => 1.0,
            _ if rank % 2 == 1 => 4.0,
            _ => 2.0,
        };
        weight * sin * (up_to(k_squared, z + sin) - up_to(k_squared, z - sin))
    });
    slices.sum::<f64>() * step / 3.0
}
