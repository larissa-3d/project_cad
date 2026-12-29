//! The faces of a blended run laid straight into the body: a plane or a
//! cylinder along each line, a cone or a torus along each arc, each meeting
//! the next along the section square to the run between them. The flat face
//! and the walls are drawn back to where they start, and the uprights with
//! them; no other face is touched.

use std::collections::BTreeMap;
use std::f64::consts::FRAC_1_SQRT_2;

use glam::{DVec2, DVec3};

use super::{Section, TangentRun};
use crate::body::exact::wedge::chain::ways;
use crate::brep::{
    self, Circle, Coedge, Cone, Curve, Cylinder, Declined, EdgeId, Face, Line, Plane, Surface,
    Torus, VertexId,
};

/// The body with the run blended at `value`, every face laid numbered
/// `number`: each corner of the run gone for one on the flat face and one down
/// the upright, the value from it both ways. Declined `Unsupported` where the
/// run is so far from tangent that these do not lie on the faces they bound.
pub(super) fn laid(
    body: &brep::Body,
    run: &TangentRun,
    value: f64,
    section: Section,
    number: u32,
) -> Result<brep::Body, Declined> {
    let down = -run.up * value;
    let mut laid = body.clone();
    let mut uprights: BTreeMap<EdgeId, EdgeId> = BTreeMap::new();
    let mut ends: Vec<[VertexId; 2]> = Vec::new();
    let mut across: Vec<Coedge> = Vec::new();
    for corner in &run.corners {
        let (at, back) = (body.vertex(corner.vertex).point, -corner.outward * value);
        let between = [at + back, at + down];
        let [set_back, lowered] = between.map(|point| laid.corner_added(point));
        let edge = body.edge(corner.upright);
        let left = (edge.ends.ok_or(Declined::Unsupported)?)
            .map(|end| if end == corner.vertex { lowered } else { end });
        let Curve::Line(line) = body.curve(edge.curve) else {
            return Err(Declined::Unsupported);
        };
        uprights.insert(
            corner.upright,
            laid.edge_beside(corner.upright, Curve::Line(*line), left),
        );
        let centre = at + back + down;
        let curve = match section {
            Section::Flat => Curve::Line(Line::through(between[0], down - back)),
            Section::Round => {
                Curve::Circle(Circle::about(centre, corner.outward.cross(run.up), value))
            }
        };
        let through = centre - (back + down) * FRAC_1_SQRT_2;
        across.push(laid.edge_between(curve, [set_back, lowered], through));
        ends.push([set_back, lowered]);
    }

    let mut faces = Vec::new();
    let mut drawn_back: BTreeMap<EdgeId, [EdgeId; 2]> = BTreeMap::new();
    for (rank, side) in run.sides.iter().enumerate() {
        let next = (rank + 1) % run.sides.len();
        let along = Coedge {
            edge: side.edge,
            forward: side.forward,
        };
        let outward = ways(body, along)[0].cross(run.up);
        let start = laid.vertex(ends[rank][0]).point;
        let along_it = body.curve(body.edge(side.edge).curve);
        let ([back, lowered], surface) = set_back(along_it, outward, start, run.up, value, section)
            .ok_or(Declined::Unsupported)?;
        let mut drawn = |curve: Curve, place: usize| {
            let [from, to] = [rank, next].map(|corner| ends[corner][place]);
            let ends = if side.forward { [from, to] } else { [to, from] };
            laid.edge_beside(side.edge, curve, ends)
        };
        let edges = [drawn(back, 0), drawn(lowered, 1)];
        drawn_back.insert(side.edge, edges);
        let normal = surface.normal(surface.parameters(start));
        let turned = |coedge: Coedge| Coedge {
            forward: !coedge.forward,
            ..coedge
        };
        let [top, foot] = edges.map(|edge| Coedge { edge, ..along });
        faces.push(Face {
            surface: laid.surface_added(surface),
            flipped: normal.dot(outward + run.up) < 0.0,
            loops: vec![vec![turned(top), across[rank], foot, turned(across[next])]],
            numbers: vec![number],
            poles: Vec::new(),
        });
    }

    let kept = body.face_ids().map(|id| {
        let mut face = body.face(id).clone();
        for coedge in face.loops.iter_mut().flatten() {
            if let Some(&[set_back, lowered]) = drawn_back.get(&coedge.edge) {
                coedge.edge = if id == run.top { set_back } else { lowered };
            } else if let Some(&upright) = uprights.get(&coedge.edge) {
                coedge.edge = upright;
            }
        }
        face
    });
    let faces = kept.chain(faces).collect();
    (laid.relaid(body, faces)).map_err(|declined| match declined {
        Declined::Unverified => Declined::Unsupported,
        other => other,
    })
}

/// What the blend of `value` bounds itself by along `curve`, an edge of the
/// run whose wall faces `outward` at one end of it, and where it lies: the
/// curve set back in the flat face, which faces `up` and holds `start` of it,
/// the one down the wall, and the surface through both. None where the curve
/// is no line nor circle.
fn set_back(
    curve: &Curve,
    outward: DVec3,
    start: DVec3,
    up: DVec3,
    value: f64,
    section: Section,
) -> Option<([Curve; 2], Surface)> {
    let (back, down) = (-outward * value, -up * value);
    match curve {
        Curve::Line(line) => {
            let moved = |by: DVec3| Curve::Line(Line::through(line.origin + by, line.direction));
            let surface = match section {
                Section::Flat => Surface::Plane(Plane::through(line.origin + back, outward + up).0),
                Section::Round => {
                    let axis = line.origin + back + down;
                    Surface::Cylinder(Cylinder::about(axis, line.direction, value))
                }
            };
            Some(([moved(back), moved(down)], surface))
        }
        Curve::Circle(circle) => {
            let out = outward.dot(start - circle.center).signum();
            let radius = circle.radius - out * value;
            let set_back = Circle { radius, ..*circle };
            let center = circle.center + down;
            let lowered = Circle { center, ..*circle };
            let [top, foot] = [DVec2::new(0.0, radius), DVec2::new(-value, circle.radius)];
            let surface = match section {
                Section::Flat => Surface::Cone(Cone::through(circle.center, up, [top, foot])),
                Section::Round => {
                    let tube = DVec2::new(-value, radius);
                    let middle = tube + DVec2::new(1.0, out) * (value * FRAC_1_SQRT_2);
                    Surface::Torus(Torus::through(circle.center, up, tube, value, middle))
                }
            };
            Some(([Curve::Circle(set_back), Curve::Circle(lowered)], surface))
        }
        Curve::Meet(_) | Curve::Conic(_) | Curve::Spline(_) => None,
    }
}
