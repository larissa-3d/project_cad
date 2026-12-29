//! The faces of a blended run laid straight into the body: a plane or a
//! cylinder along each line, a cone or a torus along each arc, each meeting
//! the next along the section square to the run between them. The flat face
//! and the walls are drawn back to where they start, and the uprights with
//! them; no other face is touched. A blend down to the foot of the walls takes
//! them whole, and ends on the edges they stood on.

use std::collections::BTreeMap;
use std::f64::consts::FRAC_1_SQRT_2;

use glam::{DVec2, DVec3};

use super::foot::Foot;
use super::{Section, TangentRun};
use crate::body::exact::wedge::chain::ways;
use crate::brep::{
    self, Circle, Coedge, Cone, Curve, Cylinder, Declined, EdgeId, Face, FaceId, Line, Plane,
    Sphere, Surface, Torus, VertexId,
};

/// The body with the run blended at `value`, every face laid numbered
/// `number`: each corner of the run gone for one on the flat face and one down
/// the upright, the value from it both ways. An arc that comes to a point on
/// the flat face ([`TangentRun::points`]) has that one corner there for both of
/// its own, and a cone up to its apex or a piece of a ball. Where the value
/// reaches the `foot`, its corners and its edges stand for those down the
/// uprights and the walls, which are gone. Declined
/// `Unsupported` where the run is so far from tangent that these do not lie on
/// the faces they bound.
pub(super) fn laid(
    body: &brep::Body,
    run: &TangentRun,
    (value, foot): (f64, Option<&Foot>),
    section: Section,
    number: u32,
) -> Result<brep::Body, Declined> {
    let down = -run.up * value;
    let points = run.points(body, value);
    let mut laid = body.clone();
    let mut uprights: BTreeMap<EdgeId, EdgeId> = BTreeMap::new();
    let mut ends: Vec<[VertexId; 2]> = Vec::new();
    let mut across: Vec<Coedge> = Vec::new();
    let count = run.sides.len();
    let mut shared: Vec<(DVec3, VertexId)> = Vec::new();
    for (rank, corner) in run.corners.iter().enumerate() {
        let at = body.vertex(corner.vertex).point;
        let point = [rank, (rank + count - 1) % count]
            .into_iter()
            .find_map(|side| points.get(&side).copied());
        let back = point.map_or(-corner.outward * value, |point| point - at);
        let between = [point.unwrap_or(at + back), at + down];
        let set_back = match shared.iter().find(|(held, _)| Some(*held) == point) {
            Some(&(_, held)) => held,
            None => laid.corner_added(between[0]),
        };
        shared.extend(point.map(|point| (point, set_back)));
        let lowered = match foot {
            Some(foot) => foot.corners[rank],
            None => {
                let lowered = laid.corner_added(between[1]);
                let edge = body.edge(corner.upright);
                let left = (edge.ends.ok_or(Declined::Unsupported)?)
                    .map(|end| if end == corner.vertex { lowered } else { end });
                let upright = body.curve(edge.curve).clone();
                uprights.insert(
                    corner.upright,
                    laid.edge_beside(corner.upright, upright, left),
                );
                lowered
            }
        };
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
    let mut drawn_back: BTreeMap<EdgeId, [Option<EdgeId>; 2]> = BTreeMap::new();
    for (rank, side) in run.sides.iter().enumerate() {
        let next = (rank + 1) % run.sides.len();
        let along = Coedge {
            edge: side.edge,
            forward: side.forward,
        };
        let outward = ways(body, along)[0].cross(run.up);
        let start = body.vertex(run.corners[rank].vertex).point;
        let along_it = body.curve(body.edge(side.edge).curve);
        let point = points.contains_key(&rank);
        let ([back, lowered], surface) =
            set_back(along_it, outward, start, run.up, (value, point), section)
                .ok_or(Declined::Unsupported)?;
        let mut drawn = |curve: Curve, place: usize| {
            let [from, to] = [rank, next].map(|corner| ends[corner][place]);
            let ends = if side.forward { [from, to] } else { [to, from] };
            laid.edge_beside(side.edge, curve, ends)
        };
        let edges = [
            (!point).then(|| drawn(back, 0)),
            foot.is_none().then(|| drawn(lowered, 1)),
        ];
        drawn_back.insert(side.edge, edges);
        let under = laid.vertex(ends[rank][1]).point;
        let normal = surface.normal(surface.parameters(under));
        let turned = |coedge: Coedge| Coedge {
            forward: !coedge.forward,
            ..coedge
        };
        let [top, down] = edges.map(|edge| edge.map(|edge| Coedge { edge, ..along }));
        let lap = [
            top.map(turned),
            Some(across[rank]),
            foot.map_or(down, |foot| Some(foot.edges[rank])),
            Some(turned(across[next])),
        ];
        faces.push(Face {
            surface: laid.surface_added(surface),
            flipped: normal.dot(outward + run.up) < 0.0,
            loops: vec![lap.into_iter().flatten().collect()],
            numbers: vec![number],
            poles: Vec::new(),
        });
    }

    let gone = |id: &FaceId| foot.is_some() && run.sides.iter().any(|side| side.wall == *id);
    let kept = body.face_ids().filter(|id| !gone(id)).map(|id| {
        let mut face = body.face(id).clone();
        for lap in &mut face.loops {
            lap.retain_mut(|coedge| {
                let left = match drawn_back.get(&coedge.edge) {
                    Some([set_back, _]) if id == run.top => *set_back,
                    Some([_, lowered]) => *lowered,
                    None => uprights.get(&coedge.edge).copied().or(Some(coedge.edge)),
                };
                coedge.edge = left.unwrap_or(coedge.edge);
                left.is_some()
            });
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
/// run whose wall faces `outward` at `start`, one end of it, and where it lies:
/// the curve set back in the flat face, which faces `up`, the one down the
/// wall, and the surface through both, a cone to its apex or a ball where the
/// first is but a `point`. None where the curve is no line nor circle.
fn set_back(
    curve: &Curve,
    outward: DVec3,
    start: DVec3,
    up: DVec3,
    (value, point): (f64, bool),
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
            let radius = if point {
                0.0
            } else {
                circle.radius - out * value
            };
            let set_back = Circle { radius, ..*circle };
            let center = circle.center + down;
            let lowered = Circle { center, ..*circle };
            let [top, foot] = [DVec2::new(0.0, radius), DVec2::new(-value, circle.radius)];
            let surface = match section {
                Section::Flat => Surface::Cone(Cone::through(circle.center, up, [top, foot])),
                Section::Round if point => {
                    Surface::Sphere(Sphere::through(circle.center, up, -value, value))
                }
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
