//! The faces of a blended run laid straight into the body: a plane or a
//! cylinder along each line, a cone or a torus along each arc, each meeting
//! the next along the section square to the run between them, or, at a tip, on
//! the plane halving it. The flat face
//! and the walls are drawn back to where they start, and the uprights with
//! them; no other face is touched. A blend down to the foot of the walls takes
//! them whole, and ends on the edges they stood on.

use std::collections::BTreeMap;
use std::f64::consts::FRAC_1_SQRT_2;

use glam::{DVec2, DVec3};

use super::foot::Foot;
use super::{Corner, Section, TangentRun};
use crate::body::exact::wedge::chain::ways;
use crate::brep::{
    self, Circle, Coedge, Cone, Curve, Cylinder, Declined, EdgeId, Face, FaceId, Line, Plane,
    Relation, Sphere, Surface, Torus, VertexId, relation,
};

/// What a blend changes of the faces that stay: the edges it draws back.
#[derive(Default)]
pub(super) struct Trimmed {
    /// For each edge of the run, the one that takes its place on the flat face
    /// and the one on the wall, none where it leaves that face.
    pub drawn_back: BTreeMap<EdgeId, [Option<EdgeId>; 2]>,
    uprights: BTreeMap<EdgeId, EdgeId>,
}

impl Trimmed {
    /// A corner added to `laid` the way `down` from a corner of the run, its
    /// upright shortened to it.
    pub fn lowered(
        &mut self,
        laid: &mut brep::Body,
        body: &brep::Body,
        corner: &Corner,
        down: DVec3,
    ) -> Result<VertexId, Declined> {
        let lowered = laid.corner_added(body.vertex(corner.vertex).point + down);
        let edge = body.edge(corner.upright);
        let left = (edge.ends.ok_or(Declined::Unsupported)?)
            .map(|end| if end == corner.vertex { lowered } else { end });
        let upright = body.curve(edge.curve).clone();
        let shortened = laid.edge_beside(corner.upright, upright, left);
        self.uprights.insert(corner.upright, shortened);
        Ok(lowered)
    }

    /// The body `faces` close, with those of `body` that stay: the walls gone
    /// where the blend goes `down_to_the_foot`, the flat face where no edge of
    /// it is left.
    pub fn closed(
        &self,
        laid: brep::Body,
        body: &brep::Body,
        run: &TangentRun,
        down_to_the_foot: bool,
        faces: Vec<Face>,
    ) -> Result<brep::Body, Declined> {
        let gone = |id: &FaceId| down_to_the_foot && run.sides.iter().any(|side| side.wall == *id);
        let kept = body.face_ids().filter(|id| !gone(id)).map(|id| {
            let mut face = body.face(id).clone();
            for lap in &mut face.loops {
                lap.retain_mut(|coedge| {
                    let left = match self.drawn_back.get(&coedge.edge) {
                        Some([set_back, _]) if id == run.top => *set_back,
                        Some([_, lowered]) => *lowered,
                        None => (self.uprights.get(&coedge.edge).copied()).or(Some(coedge.edge)),
                    };
                    coedge.edge = left.unwrap_or(coedge.edge);
                    left.is_some()
                });
            }
            face
        });
        let kept = kept
            .filter(|face| face.loops.is_empty() || face.loops.iter().any(|lap| !lap.is_empty()));
        let faces = kept.chain(faces).collect();
        (laid.relaid(body, faces)).map_err(|declined| match declined {
            Declined::Unverified => Declined::Unsupported,
            other => other,
        })
    }
}

/// The body with the run blended at `value`, every face laid numbered
/// `number`: each corner of the run gone for one on the flat face and one down
/// the upright, the value from it both ways, or at a tip from both its walls.
/// An arc that comes to a point on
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
    let bounds = (run.sides.iter().enumerate())
        .map(|(rank, side)| {
            let along = Coedge {
                edge: side.edge,
                forward: side.forward,
            };
            let outward = ways(body, along)[0].cross(run.up);
            let start = body.vertex(run.corners[rank].vertex).point;
            let curve = body.curve(body.edge(side.edge).curve);
            let point = points.contains_key(&rank);
            let (curves, surface) =
                set_back(curve, outward, start, run.up, (value, point), section)?;
            Some((outward, curves, surface))
        })
        .collect::<Option<Vec<_>>>()
        .ok_or(Declined::Unsupported)?;
    let mut laid = body.clone();
    let mut trimmed = Trimmed::default();
    let mut ends: Vec<[VertexId; 2]> = Vec::new();
    let mut across: Vec<Coedge> = Vec::new();
    let count = run.sides.len();
    let mut shared: Vec<(DVec3, VertexId)> = Vec::new();
    for (rank, corner) in run.corners.iter().enumerate() {
        let at = body.vertex(corner.vertex).point;
        let point = [rank, (rank + count - 1) % count]
            .into_iter()
            .find_map(|side| points.get(&side).copied());
        let back = point.map_or(-corner.outward * corner.set_back(value), |point| point - at);
        let top = point.unwrap_or(at + back);
        let set_back = match shared.iter().find(|(held, _)| Some(*held) == point) {
            Some(&(_, held)) => held,
            None => laid.corner_added(top),
        };
        shared.extend(point.map(|point| (point, set_back)));
        let lowered = match foot {
            Some(foot) => foot.corners[rank],
            None => trimmed.lowered(&mut laid, body, corner, down)?,
        };
        let centre = at + back + down;
        let curve = match section {
            Section::Flat => Curve::Line(Line::through(top, down - back)),
            Section::Round if corner.tip > 0.0 => {
                let (_, _, round) = &bounds[rank];
                let (halving, _) = Plane::through(centre, corner.outward.cross(run.up));
                match relation(round, &Surface::Plane(halving), body.scale()) {
                    Relation::Conic(conics) if conics.len() == 1 => Curve::Conic(conics[0]),
                    _ => return Err(Declined::Unsupported),
                }
            }
            Section::Round => {
                Curve::Circle(Circle::about(centre, corner.outward.cross(run.up), value))
            }
        };
        let through = centre - (back + down) * FRAC_1_SQRT_2;
        across.push(laid.edge_between(curve, [set_back, lowered], through));
        ends.push([set_back, lowered]);
    }

    let mut faces = Vec::new();
    for ((rank, side), (outward, [back, lowered], surface)) in
        run.sides.iter().enumerate().zip(bounds)
    {
        let next = (rank + 1) % run.sides.len();
        let along = Coedge {
            edge: side.edge,
            forward: side.forward,
        };
        let point = points.contains_key(&rank);
        let mut drawn = |curve: Curve, place: usize| {
            let [from, to] = [rank, next].map(|corner| ends[corner][place]);
            let ends = if side.forward { [from, to] } else { [to, from] };
            laid.edge_beside(side.edge, curve, ends)
        };
        let edges = [
            (!point).then(|| drawn(back, 0)),
            foot.is_none().then(|| drawn(lowered, 1)),
        ];
        trimmed.drawn_back.insert(side.edge, edges);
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

    trimmed.closed(laid, body, run, foot.is_some(), faces)
}

/// What the blend of `value` bounds itself by along `curve`, an edge of the
/// run whose wall faces `outward` at `start`, one end of it, and where it lies:
/// the curve set back in the flat face, which faces `up`, the one down the
/// wall, and the surface through both, a cone to its apex or a ball where the
/// first is but a `point`. None where the curve is no line nor circle.
pub(super) fn set_back(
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
