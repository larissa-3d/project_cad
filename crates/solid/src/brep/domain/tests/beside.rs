//! A curve two walls meet along, and a rim, seen on a third wall passing
//! within the tolerance of a stretch of it (#853): a stretch bulging off its
//! chord by more than the tolerance is seen where it runs, and one standing
//! further than the tolerance from the wall is declined, as is one the wall
//! passes within the tolerance of all along but that strays further than that
//! from the curve the wall meets its own along.
//!
//! Every place is written in closed form. The curve is the one an elliptic
//! post, 150 along X and 60 along Y about the Z axis, and a bore of radius 15
//! meet along where the bore's highest ruling comes out at the end of the
//! post's major axis; a third wall is set so that both ends of the stretch
//! stand on it, as the corners a curve passing a hair through it has.
//!
//! The rim is the bore's own, about X, and the stretch of it runs either side
//! of its top, against walls all but coaxial with it: a cylinder of its radius
//! leaning about its centre, which meets the bore, `y` aside of the top,
//! `y tan(lean / 2)` off the rim; an elliptic wall a ten-millionth wider; and
//! a cone opening at 45°. The last two pass through both ends of the short
//! stretch, which stands on the curve such a wall meets the bore along. The
//! others are too long for it, the longest nearly a whole turn, whose ends
//! stand back on that curve and its quarters off it.
//!
//! The curve a cone and a bore meet along is read as that of an elliptic post
//! and a bore is: the cone is of 45° about Z from the origin, the bore of
//! radius 15 along Y through its axis at height 30, and the stretch runs
//! either side of the top of the bore, where it crosses the cone's ruling
//! square. A third wall beside the cone, a cylinder, a cone or an elliptic
//! wall about the ruling's direction, is a fifth rounder than the cone is
//! there and set to pass through both ends of the stretch, which leaves its
//! middle a fraction of the tolerance off it.

use glam::DVec3;

use super::*;
use crate::brep::curve::{Circle, Curve, Meet, Wall};
use crate::brep::meet::Meeting;
use crate::brep::scale::Scale;
use crate::brep::surface::{Cone, Cylinder, EllipticCylinder};

const REACH: f64 = 1000.0;
const TOLERANCE: f64 = REACH * Scale::RELATIVE;

/// Within rounding, a thousandth of the tolerance.
const EXACT: f64 = 1e-3 * TOLERANCE;

const SAMPLES: usize = 32;

const HALF_LENGTH: f64 = 0.012;
const TOO_LONG: f64 = 0.03;
const TOO_FAR: f64 = 3.0 * TOLERANCE;

const TIP: DVec3 = DVec3::new(150.0, 0.0, 0.0);
const ACROSS: f64 = 60.0;
const BORE: f64 = 15.0;
const LEAN: f64 = 0.3;

/// How far a third wall's axis leans off its neighbour's, in radians, the
/// hair decision 6 meets and none at all.
const HAIRS: [f64; 3] = [0.0, 1.7e-6, -1.7e-6];

fn along_the_bore() -> DVec3 {
    DVec3::new(LEAN.cos(), 0.0, -LEAN.sin())
}

fn out_of_the_bore() -> DVec3 {
    DVec3::new(LEAN.sin(), 0.0, LEAN.cos())
}

/// How far a circle of radius `radius` falls below its highest point, `y`
/// aside of it.
fn fall(radius: f64, y: f64) -> f64 {
    y * y / (radius + (radius * radius - y * y).sqrt())
}

/// Where the post and the bore meet, `y` aside of the end of the post's
/// major axis.
fn where_they_meet(y: f64) -> DVec3 {
    let post = TIP.x * fall(1.0, y / ACROSS);
    let bore = fall(BORE, y);
    let run = (bore * LEAN.sin() - post) / LEAN.cos();
    TIP + DVec3::Y * y - out_of_the_bore() * bore + along_the_bore() * run
}

struct Stretch {
    curve: Curve,
    range: [f64; 2],
    ends: [DVec3; 2],
    middle: DVec3,
}

impl Stretch {
    fn of(curve: Curve, ends: [DVec3; 2], middle: DVec3) -> Stretch {
        let [from, to] = ends.map(|end| match curve {
            Curve::Meet(meet) => meet.parameter(end),
            Curve::Circle(circle) => circle.parameter(end),
            Curve::Line(_) | Curve::Conic(_) | Curve::Spline(_) => {
                unreachable!("no such curve here")
            }
        });
        let period = curve.period().expect("a loop closes");
        let range = [from, to + period * ((from - to) / period).round()];
        for (at, place) in [
            (range[0], ends[0]),
            (range[1], ends[1]),
            ((range[0] + range[1]) / 2.0, middle),
        ] {
            let apart = curve.point(at).distance(place);
            assert!(apart <= EXACT, "the curve stands {apart} off {place}");
        }
        Stretch {
            curve,
            range,
            ends,
            middle,
        }
    }

    fn bulge(&self) -> f64 {
        self.middle.distance((self.ends[0] + self.ends[1]) / 2.0)
    }

    fn backwards(&self) -> Stretch {
        Stretch {
            curve: self.curve.clone(),
            range: [self.range[1], self.range[0]],
            ends: [self.ends[1], self.ends[0]],
            middle: self.middle,
        }
    }

    fn seen_on(&self, wall: impl Into<Wall>) -> Result<Trace, Declined> {
        let [from, to] = self.range;
        traced(&self.curve, &wall.into().surface(), from, to, TOLERANCE)
    }

    /// The stretch bulges off its chord beyond the tolerance, its ends stand
    /// on `wall` and its middle within the tolerance of it, and `wall` sees
    /// it all along: `off` says how far a place stands from the curve.
    fn is_seen_all_along(&self, wall: impl Into<Wall>, off: impl Fn(DVec3) -> f64) {
        let wall = wall.into();
        let surface = wall.surface();
        assert!(self.bulge() > 2.0 * TOLERANCE, "{}", self.bulge());
        for end in self.ends {
            let apart = surface.distance(end).abs();
            assert!(apart <= EXACT, "an end stands {apart} off the wall");
        }
        let gap = surface.distance(self.middle).abs();
        assert!(gap <= 0.75 * TOLERANCE, "the wall passes {gap} off");
        for stretch in [self, &self.backwards()] {
            let trace = stretch.seen_on(wall).unwrap_or_else(|declined| {
                panic!(
                    "{declined:?}: a stretch {gap} off a wall along {}",
                    wall.axis()
                )
            });
            let length = stretch.ends[0].distance(stretch.ends[1]);
            let mut last = 0.0;
            for sample in 0..=SAMPLES {
                let share = sample as f64 / SAMPLES as f64;
                let place = surface.point(trace.at(share)[0]);
                assert!(
                    off(place) <= TOLERANCE,
                    "at {share}, {place} stands {} off the curve",
                    off(place)
                );
                let run = (place - stretch.ends[0]).dot(stretch.ends[1] - stretch.ends[0]) / length;
                assert!(
                    (last - EXACT..=length + EXACT).contains(&run),
                    "at {share}, the trace stands {run} along a stretch of {length}, after {last}"
                );
                last = run;
            }
            for (share, end) in [(0.0, stretch.ends[0]), (1.0, stretch.ends[1])] {
                let apart = surface.point(trace.at(share)[0]).distance(end);
                assert!(apart <= EXACT, "an end stands {apart} off the curve's");
            }
        }
    }
}

/// The stretch of the curve the post and the bore meet along `half` either
/// side of the end of the post's major axis.
fn stretch_of_the_meet(half: f64) -> Stretch {
    let post = EllipticCylinder::about(DVec3::ZERO, DVec3::Z, DVec3::X * TIP.x, ACROSS);
    let bore = Cylinder::about(TIP - out_of_the_bore() * BORE, along_the_bore(), BORE);
    let meeting = Meeting::of(&Wall::Elliptic(post), &bore.into(), Scale::of(REACH));
    let through = |meet: &Meet| meet.point(meet.parameter(TIP)).distance(TIP) <= EXACT;
    let meet = meeting
        .components
        .into_iter()
        .find(through)
        .expect("a loop through the end of the major axis");
    Stretch::of(
        Curve::Meet(meet),
        [-half, half].map(where_they_meet),
        where_they_meet(0.0),
    )
}

fn off_the_meet(place: DVec3) -> f64 {
    where_they_meet(place.y).distance(place)
}

/// A cylinder of radius 30 beside the post, through both ends of the stretch
/// `half` either side, leaning by `lean`.
fn beside_the_post(half: f64, lean: f64) -> Cylinder {
    let radius = 30.0;
    let end = where_they_meet(half);
    let deep = radius - fall(radius, half);
    Cylinder::about(
        DVec3::new(end.x - deep, 0.0, end.z),
        DVec3::new(0.0, lean.sin(), lean.cos()),
        radius,
    )
}

/// A cylinder of radius 14 beside the bore, through both ends of the stretch
/// `half` either side, leaning by `lean`.
fn beside_the_bore(half: f64, lean: f64) -> Cylinder {
    let radius = 14.0;
    let end = where_they_meet(half);
    let deep = radius - fall(radius, half);
    Cylinder::about(
        DVec3::new(end.x, 0.0, end.z) - out_of_the_bore() * deep,
        along_the_bore() * lean.cos() + DVec3::Y * lean.sin(),
        radius,
    )
}

#[test]
fn a_stretch_of_the_curve_a_bore_and_an_elliptic_wall_meet_along_is_seen_on_a_cylinder_a_hair_beside_the_elliptic_wall()
 {
    let stretch = stretch_of_the_meet(HALF_LENGTH);
    for lean in HAIRS {
        stretch.is_seen_all_along(beside_the_post(HALF_LENGTH, lean), off_the_meet);
    }
}

#[test]
fn a_stretch_of_the_curve_a_bore_and_an_elliptic_wall_meet_along_is_seen_on_a_cylinder_a_hair_beside_the_bore()
 {
    let stretch = stretch_of_the_meet(HALF_LENGTH);
    for lean in HAIRS {
        stretch.is_seen_all_along(beside_the_bore(HALF_LENGTH, lean), off_the_meet);
    }
}

/// How far a cylinder's axis leans off square to a circle's: past the
/// billionth two directions are taken for square within.
const OFF_SQUARE: [f64; 2] = [1.7e-9, -1.7e-9];

/// The rim of radius 15 about X whose top crosses the furthest ruling of a
/// cylinder of radius 240 about Y, in a plane that cuts the cylinder `half`
/// either side of that ruling (seed 533310728).
fn a_rim_across_a_ruling(half: f64) -> (Stretch, Circle) {
    let radius = 15.0;
    let along = 240.0 - fall(240.0, half);
    let own = Cylinder::about(DVec3::ZERO, DVec3::X, radius);
    let rim = Circle::on(&own, along);
    let end = |z: f64| DVec3::new(along, radius - fall(radius, z), z);
    let stretch = Stretch::of(Curve::Circle(rim), [end(-half), end(half)], end(0.0));
    (stretch, rim)
}

fn wall_across_the_rim(lean: f64) -> Cylinder {
    Cylinder::about(
        DVec3::Y * 15.0,
        DVec3::new(lean.sin(), lean.cos(), 0.0),
        240.0,
    )
}

/// The rim of radius 40 about Y, in the plane touching a cylinder of radius
/// 30 about Z along its ruling at `x = 0`, which it crosses `half` either
/// side of `z = 0`.
fn a_rim_along_a_ruling(half: f64) -> (Stretch, Circle) {
    let radius = 40.0;
    let center = DVec3::X * (radius - fall(radius, half));
    let own = Cylinder::about(center, DVec3::Y, radius);
    let rim = Circle::on(&own, 30.0);
    let end = |z: f64| DVec3::new(fall(radius, z) - fall(radius, half), 30.0, z);
    let stretch = Stretch::of(Curve::Circle(rim), [end(-half), end(half)], end(0.0));
    (stretch, rim)
}

fn wall_along_the_rim(lean: f64) -> Cylinder {
    Cylinder::about(DVec3::ZERO, DVec3::new(0.0, lean.sin(), lean.cos()), 30.0)
}

fn off_the_rim(rim: Circle, place: DVec3) -> f64 {
    let from = place - rim.center;
    let along = from.dot(rim.axis);
    along.hypot((from - rim.axis * along).length() - rim.radius)
}

#[test]
fn a_stretch_of_a_rim_is_seen_on_a_cylinder_leaning_over_a_billionth_off_square_to_it() {
    let across = a_rim_across_a_ruling(HALF_LENGTH);
    let along = a_rim_along_a_ruling(2.0 * HALF_LENGTH);
    for lean in OFF_SQUARE {
        for ((stretch, rim), wall) in [
            (&across, wall_across_the_rim(lean)),
            (&along, wall_along_the_rim(lean)),
        ] {
            assert!(rim.axis.dot(wall.axis).abs() > Scale::RELATIVE);
            stretch.is_seen_all_along(wall, |place| off_the_rim(*rim, place));
        }
    }
}

#[test]
fn a_stretch_standing_further_than_the_tolerance_from_a_wall_beside_it_is_still_declined() {
    let moved =
        |wall: Cylinder, by: DVec3| Cylinder::about(wall.origin + by, wall.axis, wall.radius);
    let short = stretch_of_the_meet(HALF_LENGTH);
    let long = stretch_of_the_meet(TOO_LONG);
    let across = a_rim_across_a_ruling(HALF_LENGTH).0;
    let across_long = a_rim_across_a_ruling(TOO_LONG).0;
    let along = a_rim_along_a_ruling(2.0 * HALF_LENGTH).0;
    let hair = HAIRS[1];
    let off_square = OFF_SQUARE[0];
    let bored = beside_the_bore(HALF_LENGTH, hair);
    for (stretch, wall) in [
        (&long, beside_the_post(TOO_LONG, 0.0)),
        (&long, beside_the_post(TOO_LONG, hair)),
        (&long, beside_the_bore(TOO_LONG, hair)),
        (
            &short,
            moved(beside_the_post(HALF_LENGTH, 0.0), DVec3::X * TOO_FAR),
        ),
        (
            &short,
            moved(beside_the_post(HALF_LENGTH, hair), DVec3::X * TOO_FAR),
        ),
        (&short, moved(bored, out_of_the_bore() * TOO_FAR)),
        (&across_long, wall_across_the_rim(off_square)),
        (
            &across,
            moved(wall_across_the_rim(off_square), DVec3::X * TOO_FAR),
        ),
        (
            &along,
            moved(wall_along_the_rim(off_square), DVec3::Y * TOO_FAR),
        ),
    ] {
        let gap = wall.distance(stretch.middle).abs();
        assert!(gap > 1.5 * TOLERANCE, "the wall passes {gap} off");
        assert!(stretch.bulge() > 2.0 * TOLERANCE, "{}", stretch.bulge());
        assert_eq!(
            stretch.seen_on(wall),
            Err(Declined::Unsupported),
            "a stretch {gap} off a wall along {}",
            wall.axis
        );
    }
}

const SHORT: f64 = 8e-4;
const TOO_LONG_ROUND: [f64; 3] = [0.3, 2.01, 3.1];

const SLIVERS: [f64; 3] = [2e-6, -2e-6, 1e-5];
const TILTS: [f64; 2] = [1e-4, -1e-4];

fn a_rim_over_its_top(half: f64) -> (Stretch, Circle) {
    let rim = Circle::on(&Cylinder::about(DVec3::ZERO, DVec3::X, BORE), 0.0);
    let top = rim.parameter(DVec3::Z);
    let range = [top - half, top + half];
    let stretch = Stretch {
        curve: Curve::Circle(rim),
        range,
        ends: range.map(|at| rim.point(at)),
        middle: DVec3::Z * BORE,
    };
    (stretch, rim)
}

fn a_cylinder_about_the_rim(lean: f64) -> Cylinder {
    Cylinder::about(DVec3::ZERO, DVec3::new(lean.cos(), lean.sin(), 0.0), BORE)
}

fn an_oval_about_the_rim(lean: f64) -> EllipticCylinder {
    let across = BORE + 1e-7;
    let up = BORE * SHORT.cos() * lean.cos();
    EllipticCylinder::about(
        DVec3::ZERO,
        DVec3::new(lean.cos(), 0.0, lean.sin()),
        DVec3::Y * across,
        up / (1.0 - (BORE * SHORT.sin() / across).powi(2)).sqrt(),
    )
}

fn a_cone_through_the_rim(lean: f64) -> Cone {
    let along = BORE * SHORT.cos() * lean.sin();
    let foot = DVec2::new(along, (BORE * BORE - along * along).sqrt());
    Cone::through(
        DVec3::ZERO,
        DVec3::new(lean.cos(), 0.0, lean.sin()),
        [foot, foot + DVec2::splat(BORE)],
    )
}

#[test]
fn a_stretch_of_a_rim_beside_a_nearly_coaxial_wall_is_declined_or_seen_all_along() {
    let cylinders = SLIVERS.map(|lean| Wall::from(a_cylinder_about_the_rim(lean)));
    let ovals = TILTS.map(|lean| Wall::from(an_oval_about_the_rim(lean)));
    let mut astray = Vec::new();
    for wall in cylinders.into_iter().chain(ovals) {
        let surface = wall.surface();
        for half in [SHORT].into_iter().chain(TOO_LONG_ROUND) {
            let (stretch, rim) = a_rim_over_its_top(half);
            for sample in 0..=SAMPLES {
                let share = sample as f64 / SAMPLES as f64;
                let place = rim.point(stretch.range[0] + 2.0 * half * share);
                assert!(surface.distance(place).abs() <= TOLERANCE, "{place}");
            }
            for stretch in [&stretch, &stretch.backwards()] {
                let trace = match stretch.seen_on(wall) {
                    Ok(trace) => trace,
                    Err(declined) => {
                        assert_eq!(declined, Declined::Unsupported);
                        continue;
                    }
                };
                let place = |share: f64| surface.point(trace.at(share)[0]);
                let ends = [(0.0, stretch.ends[0]), (1.0, stretch.ends[1])]
                    .map(|(share, end)| place(share).distance(end));
                let along = (0..=SAMPLES)
                    .map(|sample| off_the_rim(rim, place(sample as f64 / SAMPLES as f64)))
                    .collect::<Vec<_>>();
                if !ends.iter().chain(&along).all(|off| *off <= TOLERANCE) {
                    astray.push(format!(
                        "from {:?} on a wall along {}: the ends stand {ends:?} off the curve's, \
                         a place {} off the rim",
                        stretch.range,
                        wall.axis(),
                        along.iter().copied().fold(0.0, f64::max)
                    ));
                }
            }
        }
    }
    assert!(astray.is_empty(), "{}", astray.join("\n"));
}

#[test]
fn a_short_stretch_of_a_rim_is_seen_on_a_nearly_coaxial_elliptic_wall_and_cone_through_its_ends() {
    let (stretch, rim) = a_rim_over_its_top(SHORT);
    for lean in TILTS {
        for wall in [
            an_oval_about_the_rim(lean).into(),
            Wall::Cone(a_cone_through_the_rim(lean)),
        ] {
            assert!(rim.axis.cross(wall.axis()).length() > Scale::RELATIVE);
            stretch.is_seen_all_along(wall, |place| off_the_rim(rim, place));
        }
    }
}

/// The radius of the bore through the cone, and the height of its axis: its
/// top stands at the height `TOP`, a cone of 45° that high having the radius
/// `TOP` too.
const HOLE: f64 = 15.0;
const HOLE_AT: f64 = 30.0;
const TOP: f64 = HOLE_AT + HOLE;

/// How much more tightly a wall beside the cone bends than the cone does at
/// the top of the bore, as the ratio of their radii.
const ROUNDER: f64 = 0.8;

fn the_cone() -> Cone {
    Cone::through(
        DVec3::ZERO,
        DVec3::Z,
        [DVec2::new(10.0, 10.0), DVec2::new(20.0, 20.0)],
    )
}

fn top_of_the_hole() -> DVec3 {
    DVec3::new(0.0, TOP, TOP)
}

/// The ruling of the cone through the top of the bore.
fn ruling() -> DVec3 {
    DVec3::new(0.0, 1.0, 1.0).normalize()
}

/// The cone's normal there, away from its axis.
fn outwards() -> DVec3 {
    DVec3::new(0.0, 1.0, -1.0).normalize()
}

/// The radius of the cone's section square to its ruling at the top of the
/// bore: the distance from there to the axis, along the normal.
fn the_cone_s_radius_there() -> f64 {
    top_of_the_hole().length()
}

/// Where the cone and the bore meet, `x` aside of the top of the bore.
fn where_the_cone_and_the_bore_meet(x: f64) -> DVec3 {
    let z = TOP - fall(HOLE, x);
    DVec3::new(x, (z * z - x * x).sqrt(), z)
}

fn off_the_cone_and_the_bore(place: DVec3) -> f64 {
    where_the_cone_and_the_bore_meet(place.x).distance(place)
}

/// How far under the plane touching the cone along its ruling the curve
/// stands `half` aside of the top of the bore.
fn under_the_ruling_s_plane(half: f64) -> f64 {
    (top_of_the_hole() - where_the_cone_and_the_bore_meet(half)).dot(outwards())
}

fn stretch_of_the_cone_and_the_bore(half: f64) -> Stretch {
    let hole = Cylinder::about(DVec3::Z * HOLE_AT, DVec3::Y, HOLE);
    let meeting = Meeting::of(&Wall::Cone(the_cone()), &hole.into(), Scale::of(REACH));
    let top = top_of_the_hole();
    let through = |meet: &Meet| meet.point(meet.parameter(top)).distance(top) <= EXACT;
    let meet = meeting
        .components
        .into_iter()
        .find(through)
        .expect("a loop through the top of the bore");
    assert!(matches!(meet.first, Wall::Cone(_)), "{meet:?}");
    Stretch::of(
        Curve::Meet(meet),
        [-half, half].map(where_the_cone_and_the_bore_meet),
        where_the_cone_and_the_bore_meet(0.0),
    )
}

/// How far, along the normal, a wall of radius `radius` in the section
/// square to the ruling has its axis under the cone's plane there, to pass
/// through both ends of the stretch `half` either side of the top, `lift`
/// further out.
fn the_axis_under_the_ruling_s_plane(radius: f64, half: f64, lift: f64) -> f64 {
    (radius * radius - half * half).sqrt() + under_the_ruling_s_plane(half) - lift
}

/// A cylinder about the ruling's direction, rounder than the cone, through
/// both ends of the stretch `half` either side of the top and `lift` out.
fn a_cylinder_beside_the_cone(half: f64, lift: f64) -> Cylinder {
    let radius = ROUNDER * the_cone_s_radius_there();
    let under = the_axis_under_the_ruling_s_plane(radius, half, lift);
    Cylinder::about(top_of_the_hole() - outwards() * under, ruling(), radius)
}

/// A cone whose ruling through the top of the bore is the cone's, its apex
/// a section's radius off along it.
fn a_cone_beside_the_cone(half: f64, lift: f64) -> Cone {
    let radius = ROUNDER * the_cone_s_radius_there();
    let under = the_axis_under_the_ruling_s_plane(radius, half, lift);
    let center = top_of_the_hole() - outwards() * under;
    let to_the_apex = 2.0 * radius;
    let apex = center + outwards() * radius - ruling() * to_the_apex;
    let slope = radius / to_the_apex;
    Cone::through(
        apex,
        center - apex,
        [DVec2::new(1.0, slope), DVec2::new(2.0, 2.0 * slope)],
    )
}

/// An elliptic wall about the ruling's direction, as round as the cone is at
/// the top of the bore, through both ends of the stretch `half` either side
/// of it and `lift` out.
fn an_elliptic_wall_beside_the_cone(half: f64, lift: f64) -> EllipticCylinder {
    let radius = ROUNDER * the_cone_s_radius_there();
    let deep = radius / 2.0;
    let wide = (radius * deep).sqrt();
    let top = fall(1.0, half / wide) * deep - under_the_ruling_s_plane(half) + lift;
    EllipticCylinder::about(
        top_of_the_hole() + outwards() * (top - deep),
        ruling(),
        DVec3::X * wide,
        deep,
    )
}

#[test]
fn a_stretch_of_the_curve_a_cone_and_a_bore_meet_along_is_seen_on_a_cylinder_a_hair_beside_the_cone()
 {
    stretch_of_the_cone_and_the_bore(HALF_LENGTH).is_seen_all_along(
        a_cylinder_beside_the_cone(HALF_LENGTH, 0.0),
        off_the_cone_and_the_bore,
    );
}

#[test]
fn a_stretch_of_the_curve_a_cone_and_a_bore_meet_along_is_seen_on_a_cone_a_hair_beside_the_cone() {
    stretch_of_the_cone_and_the_bore(HALF_LENGTH).is_seen_all_along(
        Wall::Cone(a_cone_beside_the_cone(HALF_LENGTH, 0.0)),
        off_the_cone_and_the_bore,
    );
}

#[test]
fn a_stretch_of_the_curve_a_cone_and_a_bore_meet_along_is_seen_on_an_elliptic_wall_a_hair_beside_the_cone()
 {
    stretch_of_the_cone_and_the_bore(HALF_LENGTH).is_seen_all_along(
        an_elliptic_wall_beside_the_cone(HALF_LENGTH, 0.0),
        off_the_cone_and_the_bore,
    );
}

#[test]
fn a_stretch_of_the_curve_a_cone_and_a_bore_meet_along_standing_further_than_the_tolerance_from_a_wall_beside_it_is_still_declined()
 {
    let short = stretch_of_the_cone_and_the_bore(HALF_LENGTH);
    let long = stretch_of_the_cone_and_the_bore(TOO_LONG);
    for (stretch, half, lift) in [
        (&short, HALF_LENGTH, TOO_FAR),
        (&long, TOO_LONG, 0.0),
        (&long, TOO_LONG, TOO_FAR),
    ] {
        for wall in [
            Wall::from(a_cylinder_beside_the_cone(half, lift)),
            Wall::Cone(a_cone_beside_the_cone(half, lift)),
            Wall::from(an_elliptic_wall_beside_the_cone(half, lift)),
        ] {
            let gap = wall.surface().distance(stretch.middle).abs();
            assert!(gap > 1.5 * TOLERANCE, "the wall passes {gap} off");
            assert!(stretch.bulge() > 2.0 * TOLERANCE, "{}", stretch.bulge());
            assert_eq!(
                stretch.seen_on(wall),
                Err(Declined::Unsupported),
                "a stretch {gap} off a wall along {}",
                wall.axis()
            );
        }
    }
}
