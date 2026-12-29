//! A body whose edges end short of its corners, whose corners stand off the
//! end of its edges, or whose edges stand off its faces, by less than the
//! tolerance: it holds what the closed boundary its faces make holds, wherever
//! it stands (#1317).
//!
//! Each test moves one thing by [`NUDGE`]. What a boundary left open, or
//! closed twice, or closed the wrong way round, adds to the volume grows with
//! the distance to the origin, so each body is held at the three [`PLACES`].
//! It is held to what the nudge sweeps, worked out by hand: nothing where an
//! edge is cut short along its own curve, or a corner moved off the end of all
//! its edges, since the way there and back is one on every face; nothing
//! either where an edge touches its wall at some places and leaves it between
//! them, what lies between the two adding up to nothing; and where an edge
//! stands off its two faces, what lies between it, their corner and its feet
//! on them.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use super::*;
use crate::brep::scale::Scale;
use crate::brep::turned::tests::about_y;
use crate::brep::turned::tests::round::{apple, ball, bent, cap, zone};
use crate::brep::{Conic, EdgeId, EllipticCylinder, FaceId, Line, VertexId};
use crate::profile::Run;
use crate::turning::Straight;

/// How far the one thing a test moves is moved.
const NUDGE: f64 = 2e-3;

/// The reach a body is said to have, so that its tolerance is twice the nudge.
const REACH: f64 = 2.0 * NUDGE / Scale::RELATIVE;

/// What the some tens of operations an edge's share is worked out in may cost
/// it, as a share of the largest numbers they are made on.
const ROUNDING: f64 = 64.0 * f64::EPSILON;

/// Where the bodies, some ten long, stand: at the origin, and carried about
/// ten and a hundred times their length away from it.
const PLACES: [DVec3; 3] = [
    DVec3::ZERO,
    DVec3::new(70.0, -90.0, 110.0),
    DVec3::new(-700.0, 900.0, -1100.0),
];

/// The way a corner is moved, or the other way: of unit length, and along no
/// axis and no face of the bodies.
const ASIDE: DVec3 = DVec3::new(2.0 / 3.0, -1.0 / 3.0, 2.0 / 3.0);

/// What a flat face loses at most where an arc bounding it is cut short and
/// run on straight: the segment between a chord of [`NUDGE`] and an arc of a
/// radius of 1 at least, `c³/12r`.
const SEGMENT: f64 = NUDGE * NUDGE * NUDGE / 12.0;

/// What a body answers to a volume and to the area of each of its faces.
struct Size {
    volume: f64,
    areas: Vec<f64>,
}

impl Size {
    fn of(body: &Body) -> Size {
        Size {
            volume: body.volume(),
            areas: body.face_ids().map(|face| body.area(face)).collect(),
        }
    }

    /// What rounding may leave of the size of `body`: along the edges round
    /// each face, its area is summed from numbers no larger than the distance
    /// to the origin, and its share of the volume from their squares. A cone
    /// is read from the foot of the origin on its ruling, however near its
    /// edges are to one another: as if they ran round the axis that far out.
    fn rounding(body: &Body) -> Size {
        let (low, high) = body.bounds().expect("a body that holds matter");
        let reach = low.abs().max(high.abs()).length();
        let around: Vec<f64> = body
            .face_ids()
            .map(|face| {
                let edges = body.perimeter(&[face]).unwrap_or(0.0);
                match body.surface(body.face(face).surface) {
                    Surface::Cone(_) => edges + TAU * reach,
                    _ => edges,
                }
            })
            .collect();
        Size {
            volume: ROUNDING * around.iter().sum::<f64>() * reach * reach,
            areas: around
                .iter()
                .map(|around| ROUNDING * around * reach)
                .collect(),
        }
    }
}

/// A body built standing at a place.
type Carried = Box<dyn Fn(DVec3) -> Body>;

/// A body with one thing about it moved, and which.
type Moved = (String, Body);

/// How far a body moved each way `moved` gives, at each of [`PLACES`], stands
/// from the size it had there: past `room` on its volume or on an area, and
/// what rounding leaves.
fn off_by_more_than(
    room: [f64; 2],
    built: impl Fn(DVec3) -> Body,
    moved: impl Fn(&Body) -> Vec<Moved>,
) -> Vec<String> {
    let mut wrong = Vec::new();
    for place in PLACES {
        let body = built(place);
        let was = Size::of(&body);
        for (what, moved) in moved(&body) {
            let (is, rounding) = (Size::of(&moved), Size::rounding(&moved));
            let mut held = |of: String, is: f64, was: f64, bound: f64| {
                let off = is - was;
                if off.is_nan() || off.abs() > bound {
                    wrong.push(format!(
                        "{what}, {place} away: {of} is {off:+.3e} off {was}, past {bound:.1e}"
                    ));
                }
            };
            held(
                "the volume".into(),
                is.volume,
                was.volume,
                room[0] + rounding.volume,
            );
            for face in 0..was.areas.len() {
                held(
                    format!("the area of face {face}"),
                    is.areas[face],
                    was.areas[face],
                    room[1] + rounding.areas[face],
                );
            }
        }
    }
    wrong
}

fn assert_none(wrong: Vec<String>) {
    assert!(
        wrong.is_empty(),
        "{} are not what the closed boundary holds:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

fn assert_unchanged(built: impl Fn(DVec3) -> Body, moved: impl Fn(&Body) -> Vec<Moved>) {
    assert_none(off_by_more_than([0.0, SEGMENT], built, moved));
}

fn cornered(body: &Body) -> impl Iterator<Item = (EdgeId, usize, VertexId)> + '_ {
    body.edge_ids()
        .filter_map(|edge| Some((edge, body.edge(edge).ends?)))
        .flat_map(|(edge, [start, end])| [(edge, 0, start), (edge, 1, end)])
}

/// The body with the edge drawn back along its own curve by [`NUDGE`] at its
/// start, `end` nought, or at its end, the corner there left where it stands.
fn cut_short(body: &Body, edge: EdgeId, end: usize) -> Body {
    let stretch = body.edge(edge);
    let at = [stretch.from, stretch.to][end];
    let speed = body.curve(stretch.curve).derivative(at).length();
    let back = NUDGE / speed * (stretch.to - stretch.from).signum();
    let mut short = body.clone();
    let stretch = &mut short.edges[edge.0 as usize];
    match end {
        0 => stretch.from += back,
        _ => stretch.to -= back,
    }
    short
}

/// Every end of every edge in turn, [`cut_short`].
fn each_edge_cut_short(body: &Body) -> Vec<Moved> {
    cornered(body)
        .map(|(edge, end, _)| {
            let side = ["start", "end"][end];
            let what = format!("edge {} short of its {side}", edge.0);
            (what, cut_short(body, edge, end))
        })
        .collect()
}

/// Every corner in turn moved off the end of its edges.
fn each_corner_moved(body: &Body) -> Vec<Moved> {
    body.vertex_ids()
        .flat_map(|corner| [(corner, 1.0), (corner, -1.0)])
        .map(|(corner, way)| {
            let mut moved = body.clone();
            moved.vertices[corner.0 as usize].point += ASIDE * NUDGE * way;
            (format!("corner {} moved by {way}", corner.0), moved)
        })
        .collect()
}

/// Every end of every edge in turn cut short of a corner moved too.
fn each_edge_cut_short_of_a_corner_moved(body: &Body) -> Vec<Moved> {
    cornered(body)
        .flat_map(|(edge, end, corner)| [1.0, -1.0].map(|way| (edge, end, corner, way)))
        .map(|(edge, end, corner, way)| {
            let mut short = cut_short(body, edge, end);
            short.vertices[corner.0 as usize].point += ASIDE * NUDGE * way;
            let what = format!(
                "edge {} short of corner {}, moved by {way}",
                edge.0, corner.0
            );
            (what, short)
        })
        .collect()
}

/// `profile`, laid from the line along Y through a place, turned by a quarter
/// about it from `starts` degrees.
fn quarter(profile: Straight, starts: f64) -> impl Fn(DVec3) -> Body {
    turned_from(profile, starts, 90.0)
}

fn turned_from(profile: Straight, starts: f64, degrees: f64) -> impl Fn(DVec3) -> Body {
    move |place| {
        let (sin, cos) = starts.to_radians().sin_cos();
        let frame = Frame {
            origin: place,
            u: DVec3::new(cos, 0.0, -sin),
            v: DVec3::Y,
        };
        let turned = Body::turned(&profile, frame, &about_y(degrees));
        within_the_tolerance(turned.expect("the profile turns"))
    }
}

/// The body, its tolerance twice the nudge.
fn within_the_tolerance(body: Body) -> Body {
    Body {
        scale: Scale::of(REACH),
        ..body
    }
}

fn straight(corners: &[[f64; 2]]) -> Straight {
    let laid: Vec<_> = corners.iter().map(|&corner| (corner, None)).collect();
    bent(&[&laid])
}

fn shaft() -> Straight {
    straight(&[[2.0, 0.0], [10.0, 0.0], [10.0, 5.0], [2.0, 5.0]])
}

fn frustum() -> Straight {
    straight(&[[2.0, 0.0], [6.0, 0.0], [6.0, 3.0], [2.0, 7.0]])
}

/// How far from the axis the tube rounding the edge of [`rounded_edge`] is
/// centred, and its radius.
const ROUNDED: [f64; 2] = [4.0, 2.0];

/// A shaft of radius 6 whose far edge is rounded: a quarter of a tube, from
/// its crest to the top of the shaft.
fn rounded_edge() -> Straight {
    let [ring, tube] = ROUNDED;
    bent(&[&[
        ([2.0, 0.0], None),
        ([2.0, ring + tube], None),
        ([8.0, ring + tube], Some(([8.0, ring], -FRAC_PI_2))),
        ([8.0 + tube, ring], None),
        ([8.0 + tube, 0.0], None),
    ]])
}

/// A quarter of a shaft of elliptic section standing along Z, 8 high, its
/// section cut out from `starts` degrees of the ellipse's own angle.
fn oval_quarter(starts: f64) -> impl Fn(DVec3) -> Body {
    const RADII: DVec2 = DVec2::new(6.0, 3.5);
    move |place| {
        let rim = |degrees: f64| DVec2::from_angle(degrees.to_radians()) * RADII;
        let sector = Contour {
            corners: vec![DVec2::ZERO, rim(starts), rim(starts + 90.0)],
            runs: vec![
                Run::Straight,
                Run::Oval {
                    center: DVec2::ZERO,
                    first: DVec2::X * RADII.x,
                    second: RADII.y,
                    turn: FRAC_PI_2,
                },
                Run::Straight,
            ],
        };
        let frame = Frame {
            origin: place,
            ..ground()
        };
        let raised = Body::raised(&sector, &[], frame, DVec3::Z * 8.0);
        within_the_tolerance(raised.expect("the sector raises"))
    }
}

/// How far from nought the loops of the body's curved faces run round their
/// axes.
fn furthest_round(body: &Body) -> f64 {
    body.face_ids()
        .filter(|&face| !matches!(body.surface(body.face(face).surface), Surface::Plane(_)))
        .flat_map(|face| body.traces(face).expect("the face has its traces"))
        .flatten()
        .flat_map(|trace| [trace.start().x, trace.end().x])
        .fold(0.0, |furthest, angle| f64::max(furthest, angle.abs()))
}

#[test]
fn an_edge_short_of_its_corner_changes_nothing_on_a_cylinder() {
    assert_unchanged(quarter(shaft(), 25.0), each_edge_cut_short);
}

#[test]
fn an_edge_short_of_its_corner_changes_nothing_on_an_elliptic_wall() {
    assert_unchanged(oval_quarter(25.0), each_edge_cut_short);
}

#[test]
fn an_edge_short_of_its_corner_changes_nothing_on_a_cone() {
    assert_unchanged(quarter(frustum(), 25.0), each_edge_cut_short);
}

#[test]
fn an_edge_short_of_its_corner_changes_nothing_on_a_sphere() {
    assert_unchanged(quarter(zone(), 25.0), each_edge_cut_short);
}

#[test]
fn an_edge_short_of_its_corner_changes_nothing_on_a_torus() {
    assert_unchanged(quarter(rounded_edge(), 25.0), each_edge_cut_short);
}

#[test]
fn a_corner_beside_the_apex_of_a_cone_changes_nothing() {
    for degrees in [90.0, 180.0, 270.0] {
        let point = turned_from(straight(&POINT), 25.0, degrees);
        assert_unchanged(point, each_corner_moved);
    }
}

#[test]
fn a_corner_beside_a_pole_of_a_sphere_changes_nothing() {
    for degrees in [90.0, 180.0, 270.0] {
        assert_unchanged(turned_from(cap(), 25.0, degrees), each_corner_moved);
        assert_unchanged(turned_from(ball(), 25.0, degrees), each_corner_moved);
    }
}

#[test]
fn a_corner_beside_a_pole_of_a_torus_changes_nothing() {
    for degrees in [90.0, 180.0, 270.0] {
        assert_unchanged(turned_from(apple(), 25.0, degrees), each_corner_moved);
    }
}

#[test]
fn a_corner_past_or_on_the_cut_of_the_angle_about_the_axis_changes_nothing() {
    let mut wrong = Vec::new();
    for (starts, reached) in [(90.0, PI), (135.0, 1.25 * PI), (180.0, 1.5 * PI)] {
        let bodies: [(&str, Carried); 5] = [
            ("a cylinder", Box::new(quarter(shaft(), starts))),
            ("an elliptic wall", Box::new(oval_quarter(starts))),
            ("a cone", Box::new(quarter(frustum(), starts))),
            ("a sphere", Box::new(quarter(zone(), starts))),
            ("a torus", Box::new(quarter(rounded_edge(), starts))),
        ];
        for (kind, built) in bodies {
            let furthest = furthest_round(&built(DVec3::ZERO));
            assert!(
                (furthest - reached).abs() <= 1e-9,
                "{kind} from {starts} runs to {furthest} about its axis, not to {reached}"
            );
            for moved in [each_edge_cut_short, each_corner_moved] {
                let off = off_by_more_than([0.0, SEGMENT], &built, moved);
                wrong.extend(off.into_iter().map(|off| format!("{kind}, {off}")));
            }
        }
    }
    assert_none(wrong);
}

/// A quarter of a shaft whose edge is rounded, the chart of its torus cut at
/// the angle `cut` along the tube.
fn rounded_edge_recut(cut: f64) -> impl Fn(DVec3) -> Body {
    let built = quarter(rounded_edge(), 25.0);
    move |place| {
        let mut body = built(place);
        for surface in &mut body.surfaces {
            if let Surface::Torus(torus) = surface {
                torus.seam = cut - PI;
            }
        }
        body
    }
}

#[test]
fn a_meridian_run_through_the_cut_of_a_ring_s_chart_changes_nothing() {
    for moved in [each_edge_cut_short, each_corner_moved] {
        assert_unchanged(rounded_edge_recut(FRAC_PI_2 / 2.0), moved);
    }
}

#[test]
fn a_corner_across_the_cut_of_a_ring_s_chart_from_its_edges_changes_nothing() {
    let a_hair_past_the_corner = FRAC_PI_2 + NUDGE / ROUNDED[1] / 8.0;
    let between_the_edge_and_the_corner = [NUDGE * NUDGE * NUDGE, NUDGE * NUDGE];
    assert_none(off_by_more_than(
        between_the_edge_and_the_corner,
        rounded_edge_recut(a_hair_past_the_corner),
        each_edge_cut_short_of_a_corner_moved,
    ));
}

/// The size of the block one upright edge of which is laid beside its corner.
const BLOCK: DVec3 = DVec3::new(9.0, 7.0, 8.0);

/// The block standing at `place`, its upright edge furthest from there laid
/// `aside` of where its two walls meet, and those walls, square to X and to Y.
fn block_with_an_edge_laid(aside: DVec2, place: DVec3) -> (Body, [FaceId; 2]) {
    let frame = Frame {
        origin: place,
        ..ground()
    };
    let section = Contour::rectangle(DVec2::ZERO, BLOCK.truncate());
    let raised = Body::raised(&section, &[], frame, DVec3::Z * BLOCK.z).expect("a block raises");
    let mut body = within_the_tolerance(raised);
    let corner = place + BLOCK.with_z(0.0);
    let upright = body
        .edge_ids()
        .find(|&edge| {
            let stretch = body.edge(edge);
            [stretch.from, stretch.to].iter().all(|&t| {
                let from = body.point_on(edge, t) - corner;
                from.truncate().length() < NUDGE
            })
        })
        .expect("an edge stands on the corner");
    let walls: Vec<FaceId> = [DVec3::X, DVec3::Y]
        .into_iter()
        .flat_map(|normal| {
            let uses = body.uses(upright);
            let surface = |face: FaceId| body.surface(body.face(face).surface);
            uses.into_iter().map(|(face, _)| face).find(|&face| {
                matches!(surface(face), Surface::Plane(plane) if plane.normal.dot(normal).abs() > 0.5)
            })
        })
        .collect();
    let curve = body.edge(upright).curve;
    let Curve::Line(line) = &mut body.curves[curve.0 as usize] else {
        unreachable!("the edge of a block is a line")
    };
    line.origin += aside.extend(0.0);
    (body, walls.try_into().expect("two walls hold the edge"))
}

#[test]
fn an_upright_edge_laid_beside_the_corner_of_two_walls_takes_the_rectangle_between_them() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (x, y) in [
            (1.0, 0.0),
            (0.0, 1.0),
            (1.0, 1.0),
            (1.0, -1.0),
            (-1.0, -1.0),
        ] {
            let aside = DVec2::new(x, y) * NUDGE;
            let (body, [square_to_x, square_to_y]) = block_with_an_edge_laid(aside, place);
            let rounding = Size::rounding(&body);
            let volume = BLOCK.element_product() - aside.x * aside.y * BLOCK.z;
            let mut held = |what: &str, is: f64, promised: f64, bound: f64| {
                if (is - promised).abs() > bound {
                    wrong.push(format!(
                        "{aside} aside, {place} away: {what} is {is} for {promised}, {:+.3e} off, \
                         where rounding leaves {bound:.1e}",
                        is - promised
                    ));
                }
            };
            held("the volume", body.volume(), volume, rounding.volume);
            for (what, face, along) in [
                ("the wall square to X", square_to_x, BLOCK.y + aside.y),
                ("the wall square to Y", square_to_y, BLOCK.x + aside.x),
            ] {
                let bound = rounding.areas[face.0 as usize];
                held(what, body.area(face), along * BLOCK.z, bound);
            }
        }
    }
    assert_none(wrong);
}

/// The body with every rim, a whole circle or a whole ellipse, moved in turn
/// along each axis either way, and how long the rim is.
fn each_rim_moved(body: &Body) -> Vec<(Moved, f64)> {
    let rims = body
        .edge_ids()
        .filter(|&edge| body.edge(edge).ends.is_none());
    rims.flat_map(|edge| {
        let ways = DVec3::AXES.into_iter().flat_map(|axis| [axis, -axis]);
        ways.map(move |way| (edge, way))
    })
    .map(|(edge, way)| {
        let mut moved = body.clone();
        match &mut moved.curves[body.edge(edge).curve.0 as usize] {
            Curve::Circle(circle) => circle.center += way * NUDGE,
            Curve::Conic(conic) => conic.anchor += way * NUDGE,
            Curve::Line(_) | Curve::Meet(_) | Curve::Spline(_) => {
                unreachable!("a rim is a circle or an ellipse")
            }
        }
        let long = body.stretch(edge).length();
        ((format!("rim {} moved along {way}", edge.0), moved), long)
    })
    .collect()
}

/// What moving a rim off its two faces changes: at the origin, no more than
/// the matter between the rim, its feet on them and where they meet, whose
/// section is two right triangles standing on one hypotenuse, the nudge,
/// `h²/4` at most each; and wherever the body stands, what it is there.
fn assert_changed_by_the_same(kind: &str, built: impl Fn(DVec3) -> Body) {
    let changed = |place: DVec3| -> Vec<(String, f64, f64, f64)> {
        let body = built(place);
        each_rim_moved(&body)
            .into_iter()
            .map(|((what, moved), long)| {
                let changed = moved.volume() - body.volume();
                let between = NUDGE * NUDGE / 2.0 * (long + 1.0);
                (what, changed, between, Size::rounding(&moved).volume)
            })
            .collect()
    };
    let here = changed(DVec3::ZERO);
    assert!(!here.is_empty(), "{kind} has no rim");
    let mut wrong = Vec::new();
    for place in PLACES {
        for ((what, there, between, rounding), (_, here, _, _)) in
            changed(place).into_iter().zip(&here)
        {
            if there.abs() > between + rounding || (there - here).abs() > rounding {
                wrong.push(format!(
                    "{kind}, {what}, {place} away: the volume changes by {there:+.3e}, by \
                     {here:+.3e} at the origin, where {between:.1e} lies between and rounding \
                     leaves {rounding:.1e}"
                ));
            }
        }
    }
    assert_none(wrong);
}

#[test]
fn a_rim_standing_off_its_faces_changes_the_same_wherever_the_body_stands() {
    for (kind, profile) in [
        ("a cylinder", shaft()),
        ("a cone", frustum()),
        ("a sphere", zone()),
        ("a torus", rounded_edge()),
    ] {
        assert_changed_by_the_same(kind, turned_from(profile, 0.0, 360.0));
    }
}

/// `profile` turned whole, all of it above the plane through `h` on its axis
/// cut off, the plane leaning by 15 degrees.
fn cut_at_a_slant(profile: Straight, h: f64) -> impl Fn(DVec3) -> Body {
    move |place| {
        let (sin, cos) = 15f64.to_radians().sin_cos();
        let up = DVec3::new(sin, cos, 0.0);
        let frame = Frame {
            origin: place + DVec3::Y * h,
            u: DVec3::Z,
            v: up.cross(DVec3::Z),
        };
        let wide = Contour::rectangle(DVec2::splat(-30.0), DVec2::splat(30.0));
        let above = Body::raised(&wide, &[], frame, up * 30.0).expect("a block raises");
        let about = Frame {
            origin: place,
            ..ground()
        };
        let whole = Body::turned(&profile, about, &about_y(360.0)).expect("the profile turns");
        within_the_tolerance(whole.cut_by(&above).expect("the block cuts it"))
    }
}

#[test]
fn a_slanted_rim_standing_off_its_faces_changes_the_same_wherever_the_body_stands() {
    for (kind, profile, h) in [
        ("a cylinder", shaft(), 6.0),
        ("a cone", frustum(), 4.0),
        ("a sphere", zone(), 0.5),
    ] {
        assert_changed_by_the_same(kind, cut_at_a_slant(profile, h));
    }
}

/// The radius of the pin whose edges touch its wall at some places and leave
/// it between them: so small that a chord of it, its ends moved by [`NUDGE`],
/// bows off the wall by several times what an edge may stand off by and
/// still lie on it.
const PIN: f64 = 0.5;

/// How long the pin is.
const LONG: f64 = 8.0;

fn pin() -> Straight {
    straight(&[[2.0, 0.0], [2.0 + LONG, 0.0], [2.0 + LONG, PIN], [2.0, PIN]])
}

/// The round wall an edge of the pin bounds, if it bounds it.
fn wall_beside(body: &Body, edge: EdgeId) -> Option<Cylinder> {
    let surfaces = body.uses(edge).into_iter();
    surfaces
        .map(|(face, _)| body.surface(body.face(face).surface))
        .find_map(|surface| match surface {
            Surface::Cylinder(wall) => Some(*wall),
            _ => None,
        })
}

/// Whether an edge lies on the pin's wall, as far as a volume tells, at each
/// of these shares of its length.
fn touching<const N: usize>(body: &Body, edge: EdgeId, shares: [f64; N]) -> [bool; N] {
    let wall = wall_beside(body, edge).expect("the edge bounds the wall");
    let stretch = body.edge(edge);
    shares.map(|share| {
        let point = body.point_on(edge, stretch.from + (stretch.to - stretch.from) * share);
        wall.point(wall.parameters(point)).distance(point) <= body.told()
    })
}

/// How far off the pin's wall a chord of it stands halfway, its ends on the
/// wall and [`NUDGE`] round it from one ruling, either side: `r (1 − cos δ)`,
/// `δ` the angle of that nudge.
fn sagitta() -> f64 {
    2.0 * PIN * (NUDGE / PIN / 2.0).sin().powi(2)
}

/// Every ruling that bounds the pin's wall in turn, swung about its middle
/// either way to the chord whose ends stand on the wall [`NUDGE`] round it
/// from the ruling's own. Below its middle it is as far to one side of the
/// ruling as to the other above, and gives the one half what it takes from
/// the other: the pin holds what it held, and its flat side alone is less, by
/// the [`sagitta`] all along.
fn each_ruling_laid_as_a_chord(body: &Body) -> Vec<Moved> {
    body.edge_ids()
        .filter(|&edge| matches!(body.curve(body.edge(edge).curve), Curve::Line(_)))
        .filter_map(|edge| Some((edge, wall_beside(body, edge)?)))
        .flat_map(|(edge, wall)| [1.0, -1.0].map(|way| (edge, wall, way)))
        .map(|(edge, wall, way)| {
            let mut moved = body.clone();
            let stretch = &mut moved.edges[edge.0 as usize];
            let [start, end] = [(stretch.from, way), (stretch.to, -way)].map(|(t, way)| {
                let at = wall.parameters(body.point_on(edge, t));
                wall.point(at + DVec2::X * (way * NUDGE / PIN))
            });
            let chord = Line::through(start, end - start);
            [stretch.from, stretch.to] = [start, end].map(|end| chord.parameter(end));
            moved.curves[stretch.curve.0 as usize] = Curve::Line(chord);
            assert_eq!(
                touching(&moved, edge, [0.0, 0.5, 1.0]),
                [true, false, true],
                "a chord lies on the wall at its two ends alone"
            );
            (format!("edge {} laid as a chord by {way}", edge.0), moved)
        })
        .collect()
}

#[test]
fn a_chord_of_a_round_wall_that_touches_it_at_its_ends_alone_changes_nothing() {
    let built = quarter(pin(), 25.0);
    assert_eq!(
        each_ruling_laid_as_a_chord(&built(DVec3::ZERO)).len(),
        4,
        "two rulings bound the wall, each swung two ways"
    );
    let bowed = [0.0, sagitta() * LONG];
    assert_none(off_by_more_than(bowed, built, each_ruling_laid_as_a_chord));
}

/// The half-axes of the ellipse a rim of the pin is flattened to, the longer
/// one [`NUDGE`] past its radius: their squares add up to twice the radius's,
/// so that it crosses the rim halfway between them, at every quarter turn.
fn flattened() -> [f64; 2] {
    let major = PIN + NUDGE;
    [major, (2.0 * PIN * PIN - major * major).sqrt()]
}

/// Every rim of the pin in turn [`flattened`] in the plane of its cap, and
/// run from a place it crosses the wall at. All that lies between it and the
/// wall is in that plane: the pin holds what it held, and the cap alone is
/// less, by what the ellipse is less than the disc.
fn each_rim_flattened(body: &Body) -> Vec<Moved> {
    body.edge_ids()
        .filter(|&edge| body.edge(edge).ends.is_none())
        .map(|edge| {
            let mut moved = body.clone();
            let stretch = &mut moved.edges[edge.0 as usize];
            let Curve::Circle(rim) = *body.curve(stretch.curve) else {
                unreachable!("a rim of the pin is a circle")
            };
            let [major, minor] = flattened();
            let (cap, _) = Plane::through(rim.center, rim.axis);
            let oval = EllipticCylinder::about(rim.center, rim.axis, rim.u * major, minor);
            let flat = Conic::rim(&cap, &oval);
            let turn = flat.period().expect("an ellipse closes");
            [stretch.from, stretch.to] = [turn / 8.0, turn / 8.0 + turn];
            moved.curves[stretch.curve.0 as usize] = Curve::Conic(flat);
            assert_eq!(
                touching(&moved, edge, [0.0, 0.125, 0.25, 0.5, 0.75, 1.0]),
                [true, false, true, true, true, true],
                "the ellipse crosses the wall at every quarter turn, and leaves it between"
            );
            (format!("rim {} flattened", edge.0), moved)
        })
        .collect()
}

#[test]
fn a_rim_that_crosses_its_wall_at_every_quarter_turn_changes_nothing() {
    let built = turned_from(pin(), 0.0, 360.0);
    assert_eq!(
        each_rim_flattened(&built(DVec3::ZERO)).len(),
        2,
        "the pin has two rims"
    );
    let [major, minor] = flattened();
    let less = [0.0, PI * (PIN * PIN - major * minor)];
    assert_none(off_by_more_than(less, built, each_rim_flattened));
}
