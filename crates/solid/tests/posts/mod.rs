//! Solids standing about the Z axis whose wall every ray square to Z from that
//! axis leaves once — an elliptic shaft, a cone, a cylinder or a cone leaning
//! a hair off Z — and what a pair of them holds, written here apart from the
//! kernel: half the square of the nearer wall's distance from the Z axis,
//! over the turn and the height, cut where the walls cross. It is smooth
//! between two cuts, so Gauss's rule and the trapezoids round the turn
//! converge geometrically.

// Every test file that says `mod posts;` compiles this module afresh, and
// reads what it needs of it. What another file relies on is dead code here,
// which is a fact about the compilation unit rather than about the repository.
#![allow(dead_code, unused_imports)]

mod holding;
mod quadrature;

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::brep::Body;
use larissa_solid::profile::{Contour, Frame, Run};
use larissa_solid::turning::{Axis, Corner, Straight, Turn};

pub use holding::joined_and_cut;
pub use quadrature::{Meeting, gauss};

/// How tall the shaft and the cones stand, about Z from XY.
pub const HEIGHT: f64 = 20.0;

/// How far the leaning wall runs each way from the middle of the wall it
/// stands against: past both its ends.
pub const REACH: f64 = 15.0;

/// The leans tried, in degrees: all under #552's band, which ends at some
/// 0.057.
pub const LEANS: [f64; 3] = [0.01, 0.03, 0.05];

/// The shares of its reach a body is drawn at: as coarse as a consumer is
/// expected to, and as the view does.
pub const DRAWN_AT: [f64; 2] = [1e-3, 2e-4];

/// How far a volume may stand from the quadrature, as a share of what the
/// two operands hold.
pub const EXACT: f64 = 1e-9;

/// A solid whose wall every ray square to Z from the Z axis leaves once.
pub struct Post<Out: Fn(f64, f64) -> f64> {
    pub body: Body,
    pub volume: f64,
    /// How far from the Z axis the wall stands, towards a turn from X and at
    /// a height.
    pub out: Out,
}

/// An elliptic shaft up the wall, its half-axis `first` along X and `second`
/// along Y.
pub fn elliptic_shaft(first: f64, second: f64) -> Post<impl Fn(f64, f64) -> f64> {
    Post {
        body: raised(DVec2::X * first, second, DVec3::ZERO, DVec3::Z * HEIGHT),
        volume: PI * first * second * HEIGHT,
        out: move |turn: f64, _| (turn.cos() / first).hypot(turn.sin() / second).recip(),
    }
}

/// A cone about Z, of radius `foot` at the bottom and `top` at the top.
pub fn cone(foot: f64, top: f64) -> Post<impl Fn(f64, f64) -> f64> {
    Post {
        body: turned(&[[0.0, 0.0], [HEIGHT, 0.0], [HEIGHT, top], [0.0, foot]]),
        volume: PI * HEIGHT / 3.0 * (foot * foot + foot * top + top * top),
        out: move |_, height| foot + (top - foot) * height / HEIGHT,
    }
}

/// The way at `degrees` off Z towards X, and the point its axis passes `off`
/// along X from Z at half the height.
fn leaning(off: f64, degrees: f64) -> (DVec3, DVec3) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    (
        DVec3::new(sin, 0.0, cos),
        DVec3::new(off, 0.0, HEIGHT / 2.0),
    )
}

/// A cylinder leaning `degrees` off Z towards X, its axis passing `off`
/// along X from Z at half the height.
pub fn leaning_cylinder(radius: f64, off: f64, degrees: f64) -> Post<impl Fn(f64, f64) -> f64> {
    let (way, through) = leaning(off, degrees);
    Post {
        body: raised(
            DVec2::X * radius,
            radius,
            through - way * REACH,
            way * 2.0 * REACH,
        ),
        volume: PI * radius * radius * 2.0 * REACH,
        out: move |turn: f64, height| {
            let ray = DVec3::new(turn.cos(), turn.sin(), 0.0);
            let from = DVec3::Z * height - through;
            let across = |one: DVec3, other: DVec3| one.dot(other) - one.dot(way) * other.dot(way);
            let (a, b, c) = (
                across(ray, ray),
                across(from, ray),
                across(from, from) - radius * radius,
            );
            (-b + (b * b - a * c).sqrt()) / a
        },
    }
}

/// A cone leaning `degrees` off Z towards X, its axis passing `off` along X
/// from Z at half the height, of `radius` there and wider by `slope` for
/// every unit along the axis.
pub fn leaning_cone(
    radius: f64,
    slope: f64,
    off: f64,
    degrees: f64,
) -> Post<impl Fn(f64, f64) -> f64> {
    let (way, through) = leaning(off, degrees);
    let (foot, top) = (radius - slope * REACH, radius + slope * REACH);
    let frame = Frame {
        origin: through - way * REACH,
        u: way,
        v: DVec3::Y.cross(way),
    };
    let long = 2.0 * REACH;
    Post {
        body: turned_about(&[[0.0, 0.0], [long, 0.0], [long, top], [0.0, foot]], frame),
        volume: PI * long / 3.0 * (foot * foot + foot * top + top * top),
        out: move |turn: f64, height| {
            let ray = DVec3::new(turn.cos(), turn.sin(), 0.0);
            let from = DVec3::Z * height - through;
            let steep = 1.0 + slope * slope;
            let (along_from, along_ray) = (from.dot(way), ray.dot(way));
            let a = 1.0 - steep * along_ray * along_ray;
            let b = ray.dot(from) - steep * along_from * along_ray - radius * slope * along_ray;
            let c = from.dot(from)
                - steep * along_from * along_from
                - 2.0 * radius * slope * along_from
                - radius * radius;
            (-b + (b * b - a * c).sqrt()) / a
        },
    }
}

/// An elliptic cylinder leaning `degrees` off Z towards X, its axis passing
/// `off` along X from Z at half the height, its half-axis `along_y` along Y
/// and `across` square to that and to the axis.
pub fn leaning_ellipse(
    along_y: f64,
    across: f64,
    off: f64,
    degrees: f64,
) -> Post<impl Fn(f64, f64) -> f64> {
    let (way, through) = leaning(off, degrees);
    let square = DVec3::Y.cross(way);
    Post {
        body: raised(
            DVec2::Y * along_y,
            across,
            through - way * REACH,
            way * 2.0 * REACH,
        ),
        volume: PI * along_y * across * 2.0 * REACH,
        out: move |turn: f64, height| {
            let ray = DVec3::new(turn.cos(), turn.sin(), 0.0);
            let from = DVec3::Z * height - through;
            let (x, y) = (from.dot(square), from.dot(DVec3::Y));
            let (x_ray, y_ray) = (ray.dot(square), ray.dot(DVec3::Y));
            let (wide, tall) = (across * across, along_y * along_y);
            let a = x_ray * x_ray / wide + y_ray * y_ray / tall;
            let b = x * x_ray / wide + y * y_ray / tall;
            let c = x * x / wide + y * y / tall - 1.0;
            (-b + (b * b - a * c).sqrt()) / a
        },
    }
}

/// An elliptic cylinder from `origin` along `travel`, one half-axis the
/// vector `first` in the frame square to `travel` whose second axis is Y, and
/// the other `second` long.
pub fn raised(first: DVec2, second: f64, origin: DVec3, travel: DVec3) -> Body {
    let v = DVec3::Y;
    let outline = Contour {
        corners: vec![first],
        runs: vec![Run::Oval {
            center: DVec2::ZERO,
            first,
            second,
            turn: TAU,
        }],
    };
    let u = v.cross(travel).normalize();
    Body::raised(&outline, &[], Frame { origin, u, v }, travel).expect("a leaf raises")
}

/// A profile of straight runs drawn `(along Z, away from it)`, its first run
/// on the axis, turned whole.
pub fn turned(corners: &[[f64; 2]]) -> Body {
    let frame = Frame {
        origin: DVec3::ZERO,
        u: DVec3::Z,
        v: DVec3::X,
    };
    turned_about(corners, frame)
}

/// A profile of straight runs drawn `(along the frame's first axis, away from
/// it along its second)`, its first run on the axis, turned whole.
pub fn turned_about(corners: &[[f64; 2]], frame: Frame) -> Body {
    let corners: Vec<Corner> = corners
        .iter()
        .enumerate()
        .map(|(run, at)| Corner {
            at: DVec2::from(*at),
            run: run as u32,
            bend: None,
        })
        .collect();
    let runs = corners.len() as u32;
    let straight = Straight {
        side: 1.0,
        contours: vec![corners],
        runs,
        last_off_the_axis: Some(runs - 1),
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
    Body::turned(&straight, frame, &turn).expect("a profile turns")
}
