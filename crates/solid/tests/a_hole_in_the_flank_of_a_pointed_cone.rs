//! A hole in the flank of a pointed cone is built where its drawing holds
//! (#711).
//!
//! In the cone's chart the apex is a whole line, and a face holding it that a
//! curve pierces without going round the axis may be drawn with a fan from
//! the apex laying two edges along one ruling, its triangles crossing in
//! space. Until #711 the boolean declined every such curve as unsupported;
//! it is let through at the second asking now, as two walls closer than a
//! chord's sag are since #706, and the body kept only where its drawing, at a
//! thousandth and at two ten-thousandths of its reach, is whole, closed and
//! uncrossed.
//!
//! The point stands about Z, its foot of radius 5 on XY and its apex at ten,
//! so that its radius is `5 − z/2`. Every body here is made twice, on the
//! exact kernel and through the application's body, and held on both: its
//! volume, its triangles, and that nothing is noted unstable, since a hole
//! or a rod crosses the wall at an ordinary angle.
//!
//! The volumes are the arithmetic of each solid alone and a quadrature of
//! what the two share: the chord inside the cone of each line of the hole or
//! of the rod, over its section — Gauss over the radius, trapezoids round the
//! turn. Every line enters and leaves through the flank, above the foot and
//! below the apex, which the quadrature checks line by line: past the apex a
//! line runs in the cone's other half, where the point holds nothing.
//!
//! One rod starts inside the point and leans out through its flank, the round
//! of its first end touching the flank. Joined, it draws whole and uncrossed at
//! a thousandth of its reach and crosses as the view draws it, so it stays
//! declined; cut out, it holds. Some of its lines start outside the flank, so
//! the quadrature of what it takes has a corner in it and is held to less.
//!
//! Closes #711.
//! - A radial hole through the flank of a pointed cone holds its volume (the
//!   reference a quadrature in the test), and
//!   `a_radial_hole_through_a_point_still_declines` flips to built — in this
//!   file, on both kernels,
//!   `a_radial_hole_through_a_point_s_flank_holds_its_volume_on_both_kernels`,
//!   `a_radial_hole_nearer_the_apex_of_a_point_holds_its_volume_on_both_kernels`,
//!   `a_radial_hole_nearer_the_foot_of_a_point_holds_its_volume_on_both_kernels`,
//!   `a_hole_slanted_at_60_degrees_through_a_point_s_flank_holds_its_volume_on_both_kernels`
//!   and
//!   `a_point_joined_to_a_rod_through_its_flank_holds_its_volume_on_both_kernels`;
//!   a rod whose drawing crosses stays declined,
//!   `a_rod_starting_inside_a_point_is_cut_out_and_its_crossed_join_declined`;
//!   the test that declined is
//!   `a_radial_hole_through_a_point_holds_its_volume` in
//!   `the_exact_kernel_joins_and_cuts.rs`, and
//!   `a_radial_hole_through_a_point_s_side_still_declines_as_unsupported` is
//!   `a_radial_hole_through_a_point_s_side_holds_its_volume` in
//!   `the_exact_kernel_turns.rs`
//! - The walls-at-any-angle draw with pointed cones regresses nothing against
//!   `main` — no test: a campaign fails on any finding, so it is measured by
//!   hand, the draw run on `main` and on the branch over the same seeds and
//!   compared seed by seed, the counts in `docs/archive/exact-kernel-failures.md`

mod posts;

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile};
use larissa_solid::soundness::{closed, listed, uncrossed};
use larissa_solid::turning::{Axis, Straight, Turn};
use larissa_solid::{Body, Declined, Loop, brep};
use posts::gauss;

/// How high the point's apex stands over its foot, and its foot's radius.
const APEX: f64 = 10.0;
const FOOT: f64 = 5.0;
const POINT: f64 = PI * FOOT * FOOT * APEX / 3.0;

/// How far a hole or a rod runs either side of the point's axis, along its
/// own.
const HALF: f64 = 10.0;

/// The shares of its reach a body is drawn at: as coarse as a consumer is
/// expected to, and as the view does.
const DRAWN_AT: [f64; 2] = [1e-3, 2e-4];

/// How far a volume may stand from the one reasoned out, as a share of it.
const EXACT: f64 = 1e-9;

/// A solid on both kernels: the exact one, and the body the application
/// computes with.
struct Solid {
    exact: brep::Body,
    applied: Body,
}

/// What both kernels answer to one step.
struct Answered {
    exact: Result<brep::Body, Declined>,
    applied: Result<Body, Declined>,
}

/// An outline handed as its runs, nothing of it sampled.
fn drawn(outline: Contour) -> Profile<'static> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

/// A tool as the first body of a part.
fn alone(tool: Result<Body, Declined>) -> Body {
    Body::default()
        .union(&tool.expect("a leaf is made"))
        .expect("a part holds its first body")
}

/// The point about Z, its foot on XY.
fn point() -> Solid {
    let outline = Contour::straight(vec![
        DVec2::ZERO,
        DVec2::new(APEX, 0.0),
        DVec2::new(0.0, FOOT),
    ]);
    let frame = Frame {
        origin: DVec3::ZERO,
        u: DVec3::Z,
        v: DVec3::X,
    };
    let axis = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::X,
    };
    let profile = drawn(outline.clone());
    let turn = Turn::of(axis, TAU, 0.0, &profile);
    let straight = Straight::of(&outline, &[], frame, &turn, 0.0).expect("the point is laid");
    Solid {
        exact: brep::Body::turned(&straight, frame, &turn).expect("the point turns"),
        applied: alone(Body::default().tool_turned(&profile, frame, &turn)),
    }
}

/// A cylinder of `radius` along `way`, running [`HALF`] either side of
/// `center`.
fn rod(center: DVec3, way: DVec3, radius: f64) -> Solid {
    let outline = Contour::circle(DVec2::ZERO, radius);
    let frame = Frame {
        origin: center - way * HALF,
        u: DVec3::Y,
        v: way.cross(DVec3::Y),
    };
    let travel = way * 2.0 * HALF;
    Solid {
        exact: brep::Body::raised(&outline, &[], frame, travel).expect("a rod raises"),
        applied: alone(Body::default().tool_raised(&drawn(outline), frame, travel)),
    }
}

impl Solid {
    fn joined(&self, other: &Solid) -> Answered {
        Answered {
            exact: self.exact.joined(&other.exact),
            applied: self.applied.union(&other.applied),
        }
    }

    fn cut_by(&self, tool: &Solid) -> Answered {
        Answered {
            exact: self.exact.cut_by(&tool.exact),
            applied: self.applied.difference(&tool.applied),
        }
    }
}

/// A step built on both kernels: the volume reasoned out, whole and uncrossed
/// as it is drawn, and noted as nothing unstable.
fn holds(answered: Answered, reasoned: f64, what: &str) {
    let exact = answered
        .exact
        .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));
    let applied = answered.applied.unwrap_or_else(|declined| {
        panic!("{what}: declined through the application, {declined:?}")
    });
    for (volume, kernel) in [
        (exact.volume(), "the exact kernel"),
        (applied.volume(), "the application"),
    ] {
        assert!(
            (volume - reasoned).abs() <= EXACT * reasoned,
            "{what}: {volume} through {kernel}, the quadrature {reasoned}"
        );
    }
    let reach = exact.scale().reach();
    assert_eq!(listed(&exact.listing(), reach), Ok(()), "{what}");
    for share in DRAWN_AT {
        let triangles = exact.triangles(share * reach);
        assert_eq!(closed(&triangles), Ok(()), "{what}, drawn at {share}");
        assert_eq!(uncrossed(&triangles), Ok(()), "{what}, drawn at {share}");
    }
    let viewed = applied.triangles();
    assert_eq!(closed(&viewed), Ok(()), "{what}, as the view draws it");
    assert_eq!(uncrossed(&viewed), Ok(()), "{what}, as the view draws it");
    assert_eq!(exact.unstable(), None, "{what}");
    assert_eq!(applied.unstable(), None, "{what}, through the application");
}

/// How far along `way`, of unit length, the line through `from` meets the
/// cone `x² + y² = (5 − z/2)²`: the two roots of a quadratic, the nearer
/// first, or none.
fn crossings(from: DVec3, way: DVec3) -> Option<[f64; 2]> {
    let slope = FOOT / APEX;
    let radius = FOOT - slope * from.z;
    let a = way.x * way.x + way.y * way.y - slope * slope * way.z * way.z;
    let b = from.x * way.x + from.y * way.y + slope * radius * way.z;
    let c = from.x * from.x + from.y * from.y - radius * radius;
    let squared = b * b - a * c;
    (squared > 0.0).then(|| {
        let root = squared.sqrt();
        [(-b - root) / a, (-b + root) / a]
    })
}

/// How far the line through `from` along `way` runs inside the point, in and
/// out through the flank.
fn chord(from: DVec3, way: DVec3) -> f64 {
    let ends = crossings(from, way).expect("the line meets the cone");
    assert!(
        ends.iter()
            .all(|along| (0.0..APEX).contains(&(from.z + along * way.z))),
        "the line through {from} along {way} crosses the flank twice"
    );
    ends[1] - ends[0]
}

/// The integral of `length` over the section of a cylinder of `radius` along
/// `way` through `center`, handed each point of it.
fn over_the_section(
    center: DVec3,
    way: DVec3,
    radius: f64,
    [rings, turns]: [usize; 2],
    length: impl Fn(DVec3) -> f64,
) -> f64 {
    let (u, v) = (DVec3::Y, way.cross(DVec3::Y));
    gauss(rings)
        .into_iter()
        .map(|(share, weight)| {
            let round: f64 = (0..turns)
                .map(|step| {
                    let (sin, cos) = (TAU * step as f64 / turns as f64).sin_cos();
                    length(center + (u * cos + v * sin) * (radius * share))
                })
                .sum();
            weight * radius * radius * share * round * TAU / turns as f64
        })
        .sum()
}

/// What a cylinder of `radius` along `way` through `center` shares with the
/// point.
fn shared(center: DVec3, way: DVec3, radius: f64) -> f64 {
    over_the_section(center, way, radius, [16, 64], |from| chord(from, way))
}

/// The point bored by a hole of `radius` along `way`, its axis crossing the
/// point's at `height`.
fn bored(height: f64, way: DVec3, radius: f64) {
    let center = DVec3::Z * height;
    holds(
        point().cut_by(&rod(center, way, radius)),
        POINT - shared(center, way, radius),
        &format!("the point bored by a hole of radius {radius} along {way} at {height}"),
    );
}

#[test]
fn a_radial_hole_through_a_point_s_flank_holds_its_volume_on_both_kernels() {
    bored(5.0, DVec3::X, 1.0);
}

#[test]
fn a_radial_hole_nearer_the_apex_of_a_point_holds_its_volume_on_both_kernels() {
    bored(8.0, DVec3::X, 0.5);
}

#[test]
fn a_radial_hole_nearer_the_foot_of_a_point_holds_its_volume_on_both_kernels() {
    bored(1.5, DVec3::X, 1.0);
}

#[test]
fn a_hole_slanted_at_60_degrees_through_a_point_s_flank_holds_its_volume_on_both_kernels() {
    let (sin, cos) = 60f64.to_radians().sin_cos();
    bored(5.0, DVec3::new(sin, 0.0, cos), 1.0);
}

#[test]
fn a_point_joined_to_a_rod_through_its_flank_holds_its_volume_on_both_kernels() {
    let center = DVec3::Z * 5.0;
    let (point, rod) = (point(), rod(center, DVec3::X, 1.0));
    let joined = POINT + PI * 2.0 * HALF - shared(center, DVec3::X, 1.0);
    holds(
        point.joined(&rod),
        joined,
        "the point joined to a rod through its flank",
    );
    holds(
        rod.joined(&point),
        joined,
        "the rod joined to the point it runs through",
    );
}

#[test]
fn a_rod_starting_inside_a_point_is_cut_out_and_its_crossed_join_declined() {
    let (sin, cos) = 35f64.to_radians().sin_cos();
    let way = DVec3::new(sin, 0.0, cos);
    let start = DVec3::new(0.0, 1.75, 3.0);
    let (point, rod) = (point(), rod(start + way * HALF, way, 1.75));

    let joined = point.joined(&rod);
    assert_eq!(joined.exact.err(), Some(Declined::Unsupported));
    assert_eq!(joined.applied.err(), Some(Declined::Unsupported));

    let taken = over_the_section(start, way, 1.75, [128, 1024], |from| {
        let Some([into, out]) = crossings(from, way) else {
            return 0.0;
        };
        assert!(from.z + out * way.z < APEX, "the rod leaves by the flank");
        (out - into.max(0.0)).max(0.0)
    });
    let cut = point.cut_by(&rod);
    for (volume, kernel) in [
        (cut.exact.expect("the rod is cut out").volume(), "exact"),
        (cut.applied.expect("the rod is cut out").volume(), "applied"),
    ] {
        assert!(
            (volume - (POINT - taken)).abs() < 1e-3,
            "{volume} through the {kernel} kernel, the quadrature {}",
            POINT - taken
        );
    }
}
