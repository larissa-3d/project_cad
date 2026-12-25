//! A very shallow dome of our own, cut along two rims a hair apart, is drawn
//! closed and uncrossed, and its step is not declined `Undrawn`.
//!
//! The dome is turned from a profile whose arc is a sphere of radius 200 000:
//! over its foot of radius 5.3 it rises 0.00007. It is cut flat where its
//! sphere stands at radius 3.18, then a half ring takes the dome's matter from
//! a hair beyond that radius out: over that half, the face of the sphere holds
//! two circles of radius 3.18 and 3.18 plus the hair. At a hair of 6e-5 to
//! 1e-4 they stand 3e-10 to 5e-10 of a radian apart on the sphere — two circles
//! the kernel holds apart, since its tolerance on this part is about a
//! thousandth of that hair — yet within the billionth of a radian
//! (`CLEAR`, in `tessellation/outline/cylinder.rs`) under which the drawing of a
//! round reads two latitude circles as one. The drawing reads them as one only
//! within the room the kernel's tolerance leaves at the round's radius:
//! `lattice.room.min(CLEAR)`. A drawing that merged them by `CLEAR` alone would
//! move the circle the kernel holds, and the step is declined `Undrawn` — on
//! this dome, at each of these hairs, either half. Nothing else in the
//! repository held that bound (#1209).
//!
//! The matter is held by `Body::volume`, which read these domes a whole mm³
//! short before #1316, and beside it by what the triangles enclose. The volume
//! stands under the arithmetic by less than 3e-12 of it at each of these hairs,
//! measured: the height the flat is cut at is a difference of lengths of
//! 200 000, which a double holds to 3e-11, and over the dome's foot that makes
//! 1.4e-11 of its matter. `WITHIN` is seven times that, and a tenth of what the
//! hair itself leaves standing at the narrowest of them: a volume that read the
//! two circles as one would not pass. What the triangles enclose falls short of
//! the arithmetic by what the chords of the cylinder's wall sag by, 2e-5 of it,
//! measured; `FACETS` is five times that.
//!
//! The same dome cut at a hair of 2e-5 to 4e-5 is drawn crossed today, as `main`
//! draws a dome of 20 000 cut at radii 5e-6 apart: no part of this holds them.

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::soundness::{closed, enclosed, uncrossed};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Loop};

const SPHERE: f64 = 200_000.0;
const FOOT: f64 = 5.3;
const BASE: f64 = 2.1;
const RIM: f64 = 3.18;
const BELOW_THE_FLAT: f64 = 0.0003;

/// From 3e-10 to 5e-10 of a radian on the sphere: where the dome is drawn
/// whole, and where a drawing merging by `CLEAR` alone declines it.
const HAIRS: [f64; 3] = [6e-5, 8e-5, 1e-4];

/// The share of the arithmetic's matter the volume may stand off it: seven
/// times what an ulp of the sphere's radius makes over the dome's foot.
const WITHIN: f64 = 1e-10;

/// The share of the arithmetic's matter the triangles may fall short of or
/// pass: five times what the chords of the wall's cylinder take off.
const FACETS: f64 = 1e-4;

/// The faces of the cut dome: its floor, its wall, the flat top, the face of
/// the sphere, the half ring's floor and its wall round the flat's rim, and
/// the two walls at either end of the half ring.
const FACES: usize = 8;

fn raised(outline: Contour, z: f64, height: f64) -> Body {
    let frame = Frame {
        origin: DVec3::Z * z,
        u: DVec3::X,
        v: DVec3::Y,
    };
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    Body::default()
        .tool_raised(&profile, frame, DVec3::Z * height)
        .expect("the outline is raised")
}

/// The dome turned whole about the axis through the origin, its profile's arc
/// the sphere of radius `SPHERE` from the foot's top to the axis, and the
/// height its sphere stands at, `RIM` from the axis.
fn the_dome() -> (Body, f64) {
    let centre = DVec2::Y * (BASE - (SPHERE * SPHERE - FOOT * FOOT).sqrt());
    let top = centre + DVec2::Y * SPHERE;
    let outline = Contour {
        corners: vec![DVec2::ZERO, DVec2::X * FOOT, DVec2::new(FOOT, BASE), top],
        runs: vec![
            Run::Straight,
            Run::Straight,
            Run::Round {
                center: centre,
                turn: (FOOT / SPHERE).asin(),
            },
            Run::Straight,
        ],
    };
    let mut points = outline.corners.clone();
    points.extend(outline.runs.iter().zip(&outline.corners).filter_map(
        |(run, corner)| match run {
            Run::Round { center, turn } => {
                Some(*center + DVec2::from_angle(turn / 2.0).rotate(*corner - *center))
            }
            _ => None,
        },
    ));
    let start: f64 = 0.3;
    let frame = Frame {
        origin: DVec3::ZERO,
        u: DVec3::new(start.cos(), start.sin(), 0.0),
        v: DVec3::Z,
    };
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&points),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let turn = Turn {
        axis: Axis {
            origin: DVec2::ZERO,
            direction: DVec2::Y,
        },
        angle: TAU,
        resolution: 0.0,
        on_the_axis: 1e-9,
    };
    let dome = Body::default()
        .tool_turned(&profile, frame, &turn)
        .expect("the dome is turned");
    (dome, centre.y + (SPHERE * SPHERE - RIM * RIM).sqrt())
}

/// A ring of the half of the plane above the axis of the dome, or below it,
/// from `inner` to `outer` out from that axis.
fn half_ring(inner: f64, outer: f64, above: bool) -> Contour {
    let side = if above { 1.0 } else { -1.0 };
    Contour {
        corners: vec![
            DVec2::X * outer * side,
            DVec2::X * -outer * side,
            DVec2::X * -inner * side,
            DVec2::X * inner * side,
        ],
        runs: vec![
            Run::Round {
                center: DVec2::ZERO,
                turn: PI,
            },
            Run::Straight,
            Run::Round {
                center: DVec2::ZERO,
                turn: -PI,
            },
            Run::Straight,
        ],
    }
}

/// How far below its top the sphere stands `radius` from its axis.
fn below_the_top(radius: f64) -> f64 {
    radius * radius / (SPHERE + (SPHERE * SPHERE - radius * radius).sqrt())
}

/// The volume of the cap of the sphere standing on the disc of `radius`.
fn cap(radius: f64) -> f64 {
    let height = below_the_top(radius);
    PI * height * (3.0 * radius * radius + height * height) / 6.0
}

fn integral(from: f64, to: f64, f: impl Fn(f64) -> f64) -> f64 {
    const PANELS: usize = 2000;
    let step = (to - from) / PANELS as f64;
    let at = |panel: usize| f(from + step * panel as f64);
    let ends = at(0) + at(PANELS);
    let odd: f64 = (1..PANELS).step_by(2).map(at).sum();
    let even: f64 = (2..PANELS).step_by(2).map(at).sum();
    step / 3.0 * (ends + 4.0 * odd + 2.0 * even)
}

/// The matter of the dome, less the cap above the flat and less, from `RIM`
/// plus the hair out to the foot, half the ring of matter between its sphere
/// and the plane the half ring starts at, `BELOW_THE_FLAT` under the flat.
fn left_by_the_arithmetic(hair: f64) -> f64 {
    let dome = PI * FOOT * FOOT * BASE + cap(FOOT);
    let ring = PI
        * integral(RIM + hair, FOOT, |radius| {
            radius * (below_the_top(RIM) - below_the_top(radius) + BELOW_THE_FLAT)
        });
    dome - cap(RIM) - ring
}

fn faces(body: &Body) -> usize {
    let numbered = (0..body.faces_end())
        .filter(|&face| body.has_face(face))
        .count();
    numbered + body.pieces().len()
}

#[test]
fn a_very_shallow_dome_cut_along_two_rims_a_hair_apart_is_drawn_closed_uncrossed_and_of_its_volume()
{
    let (dome, flat) = the_dome();
    let wide = Contour::rectangle(DVec2::splat(-40.0), DVec2::splat(40.0));
    let above_the_flat = raised(wide, flat, 60.0);
    for hair in HAIRS {
        for above in [true, false] {
            let what = format!("the dome cut flat, then by a half ring {hair:e} from its rim");
            let ring = half_ring(RIM + hair, RIM + 9.0, above);
            let half_ring = raised(ring, flat - BELOW_THE_FLAT, 9.0);

            let cut = dome
                .difference(&above_the_flat)
                .and_then(|flat| flat.difference(&half_ring))
                .unwrap_or_else(|declined| panic!("{what}: {declined:?}"));

            assert!(cut.is_exact(), "{what}: not exact");
            assert_eq!(faces(&cut), FACES, "{what}: its faces");
            let triangles = cut.triangles();
            assert_eq!(closed(&triangles), Ok(()), "{what}: drawn open");
            assert_eq!(uncrossed(&triangles), Ok(()), "{what}: drawn crossed");
            let kept = left_by_the_arithmetic(hair);
            let volume = cut.volume();
            assert!(
                (volume - kept).abs() <= WITHIN * kept,
                "{what}: its volume is {volume} where the arithmetic leaves {kept}"
            );
            let drawn = enclosed(&triangles);
            assert!(
                (drawn - kept).abs() <= FACETS * kept,
                "{what}: its triangles enclose {drawn} where the arithmetic leaves {kept}"
            );
        }
    }
}
