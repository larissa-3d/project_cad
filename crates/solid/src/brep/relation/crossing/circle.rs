//! Where a circle crosses a surface: its own plane cut by its own cylinder,
//! what the surface makes with the one or the other, against the circle.

use glam::DVec3;

use crate::brep::curve::{Circle, Curve, Line};
use crate::brep::relation::cylinders::{crossed, cylinders};
use crate::brep::relation::elliptic::plane_and_elliptic;
use crate::brep::relation::planar::{plane_and_cylinder, planes};
use crate::brep::relation::walls::round_beside_elliptic;
use crate::brep::relation::{Relation, parallel, relation, square};
use crate::brep::scale::Scale;
use crate::brep::surface::{Cylinder, EllipticCylinder, Plane, Surface};

use super::cut::Cut;
use super::{Crossings, Solved, Touches, crossings_given, touches};

/// A circle is its own plane cut by its own cylinder: what the surface makes
/// with the one or the other — decided as the relation of that pair decides
/// it — is lines, and those lines against the circle are the crossings. A
/// line the surface only touches gives only touches, but where a wall of
/// parallel axis is a hair through the circle (`circle_and_parallel_wall`,
/// `circle_and_parallel_oval`).
pub(super) fn circle_and_surface(
    circle: &Circle,
    surface: &Surface,
    scale: Scale,
    touching: &Touches,
) -> Solved {
    let (own_plane, _) = Plane::through(circle.center, circle.axis);
    let own_cylinder = Cylinder::about(circle.center, circle.axis, circle.radius);
    let (relation, across, cut) = match surface {
        Surface::Elliptic(wall) if square(circle.axis, wall.axis, scale) => {
            (plane_and_elliptic(&own_plane, wall, scale), true, None)
        }
        Surface::Plane(plane) => (planes(&own_plane, plane, scale), true, None),
        Surface::Cylinder(cylinder) if parallel(circle.axis, cylinder.axis, scale) => {
            return circle_and_parallel_wall(circle, cylinder, scale, touching);
        }
        Surface::Cylinder(cylinder) if !square(circle.axis, cylinder.axis, scale) => {
            return through_the_meet(circle, &own_plane, own_cylinder, surface, scale, touching);
        }
        Surface::Elliptic(wall) if !parallel(circle.axis, wall.axis, scale) => {
            return through_the_meet(circle, &own_plane, own_cylinder, surface, scale, touching);
        }
        Surface::Cylinder(cylinder) => (
            plane_and_cylinder(&own_plane, cylinder, scale),
            true,
            Some(Cut {
                cylinder,
                plane: &own_plane,
            }),
        ),
        Surface::Elliptic(wall) => {
            return circle_and_parallel_oval(circle, wall, scale, touching);
        }
        Surface::Sphere(sphere) => {
            return super::round::circle_and_sphere(circle, sphere, scale, touching);
        }
        Surface::Torus(torus) => {
            return super::round::circle_and_torus(circle, torus, scale, touching);
        }
        Surface::Cone(_) | Surface::Spline(_) => return Solved::Unsupported,
    };
    circle_through(circle, relation, (across, cut), scale, touching)
}

/// A circle against a wall about an axis parallel to its own: the rulings
/// its own cylinder and the wall meet along, crossing its plane. The two are
/// decided to touch within the tolerance inside or out, which does not hold
/// for the circle: its own cylinder need be no surface of the body, as for
/// the rim two cones share. A hair through the wall, the circle crosses it
/// twice, by the rule of any curve (`touches`), unless a surface it does lie
/// on was decided to touch the wall there (#853).
pub(super) fn circle_and_parallel_wall(
    circle: &Circle,
    wall: &Cylinder,
    scale: Scale,
    touching: &Touches,
) -> Solved {
    let own = Cylinder::about(circle.center, circle.axis, circle.radius);
    let mut relation = cylinders(&own, wall, scale);
    if let Relation::Tangent(line) = &relation
        && !touching.here(in_the_plane(circle, line), scale)
    {
        let (rulings, half) = crossed(&own, wall);
        if half > scale.eps() {
            relation = Relation::Lines(rulings);
        }
    }
    circle_through(circle, relation, (false, None), scale, touching)
}

/// A circle against an elliptic wall about an axis parallel to its own, by
/// the same rule: the two pass within the tolerance of each other at up to
/// four places, each a touch or the crossings beside it on its own (#871).
fn circle_and_parallel_oval(
    circle: &Circle,
    wall: &EllipticCylinder,
    scale: Scale,
    touching: &Touches,
) -> Solved {
    let own = Cylinder::about(circle.center, circle.axis, circle.radius);
    let decided = |line: &Line| touching.here(in_the_plane(circle, line), scale);
    let relation = round_beside_elliptic(&own, wall, scale, &decided);
    circle_through(circle, relation, (false, None), scale, touching)
}

/// Where a line along the circle's axis passes the circle's plane.
fn in_the_plane(circle: &Circle, line: &Line) -> DVec3 {
    line.point((circle.center - line.origin).dot(circle.axis) / line.direction.dot(circle.axis))
}

/// A circle against a wall at a skew angle to its own cylinder: the curve
/// the two walls meet along, crossing the circle's own plane — the triple
/// read from its most degenerate pair, as the curve itself reaches that
/// corner (#577).
pub(super) fn through_the_meet(
    circle: &Circle,
    own_plane: &Plane,
    own_cylinder: Cylinder,
    surface: &Surface,
    scale: Scale,
    touching: &Touches,
) -> Solved {
    let meeting = match relation(&Surface::Cylinder(own_cylinder), surface, scale) {
        Relation::Apart => return Solved::At(Vec::new()),
        Relation::Meet(meeting) => meeting,
        _ => return Solved::Unsupported,
    };
    let eps = scale.eps();
    let plane = Surface::Plane(*own_plane);
    let mut points: Vec<(DVec3, bool)> = meeting
        .contact
        .filter(|contact| own_plane.distance(*contact).abs() <= eps)
        .map(|contact| (contact, true))
        .into_iter()
        .collect();
    for component in meeting.components {
        match crossings_given(&Curve::Meet(component), &plane, scale, touching) {
            Crossings::At(found) => points.extend(
                found
                    .into_iter()
                    .map(|crossing| (crossing.point, crossing.tangent)),
            ),
            Crossings::Along | Crossings::Unsupported => return Solved::Unsupported,
        }
    }
    let mut found: Vec<(DVec3, bool)> = Vec::new();
    for (point, tangent) in points {
        match found
            .iter_mut()
            .find(|(seen, _)| seen.distance(point) <= eps)
        {
            Some(seen) => seen.1 |= tangent,
            None => found.push((point, tangent)),
        }
    }
    Solved::At(
        found
            .into_iter()
            .map(|(point, tangent)| (circle.parameter(point), tangent))
            .collect(),
    )
}

/// What the circle's own plane, `across`, or its own cylinder makes with a
/// surface, against the circle: a line in its plane crosses it where it
/// passes through it, a line along its cylinder at its height. Lines the
/// plane cuts a cylinder along are read as that `cut`.
pub(super) fn circle_through(
    circle: &Circle,
    relation: Relation,
    (across, cut): (bool, Option<Cut>),
    scale: Scale,
    touching: &Touches,
) -> Solved {
    let lines: Vec<(Line, bool, Option<&Cut>)> = match &relation {
        Relation::Same { .. } => return Solved::Along,
        Relation::Apart => Vec::new(),
        Relation::Line(line) => vec![(*line, false, None)],
        Relation::Lines(lines) => lines.map(|line| (line, false, cut.as_ref())).to_vec(),
        Relation::Tangent(line) | Relation::Ruling { line, .. } => vec![(*line, true, None)],
        Relation::Parallel(rulings) => rulings
            .iter()
            .map(|ruled| (ruled.line, ruled.touching, None))
            .collect(),
        Relation::Circle(_)
        | Relation::Meet(_)
        | Relation::Rulings { .. }
        | Relation::Apex(_)
        | Relation::Rims(_)
        | Relation::Meridians { .. }
        | Relation::Conic(_)
        | Relation::Unsupported => {
            return Solved::Unsupported;
        }
    };
    let mut found = Vec::new();
    for (line, along_a_touch, cut) in lines {
        if across {
            found.extend(line_across_circle(
                &line,
                circle,
                (along_a_touch, cut),
                touching,
                scale,
            ));
        } else {
            found.push((circle.parameter(in_the_plane(circle, &line)), along_a_touch));
        }
    }
    Solved::At(found)
}

/// A line lying in the circle's plane passes the centre at its closest, and
/// touches the circle there when it passes within the tolerance of the
/// radius, as `touches` decides. A line a plane cuts a cylinder along is
/// measured as that `cut`.
fn line_across_circle(
    line: &Line,
    circle: &Circle,
    (along_a_touch, cut): (bool, Option<&Cut>),
    touching: &Touches,
    scale: Scale,
) -> Vec<(f64, bool)> {
    let closest = line.point(line.parameter(circle.center));
    let gap = cut.map_or_else(
        || (closest - circle.center).length() - circle.radius,
        |cut| cut.gap(line, circle.center, circle.axis, circle.radius),
    );
    if gap > scale.eps() {
        return Vec::new();
    }
    let half = (-gap * (2.0 * circle.radius + gap)).max(0.0).sqrt();
    if touches(gap, half, touching.here(closest, scale), scale) {
        return vec![(circle.parameter(closest), true)];
    }
    [-half, half]
        .map(|along| {
            (
                circle.parameter(closest + line.direction * along),
                along_a_touch,
            )
        })
        .to_vec()
}
