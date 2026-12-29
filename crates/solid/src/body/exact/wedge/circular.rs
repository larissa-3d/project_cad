//! A circular edge (#700): a whole circle between a plane square to its axis
//! and a cylinder or a cone about that axis — the rim of a bore, the top of a
//! shaft, the foot of a boss, the rim of a countersink. Read as the wedge its
//! section through the axis is, at one point of it, and cut off — or filled
//! in, where its faces meet inwards — by the section a straight edge's prism
//! is raised over, turned whole about the axis instead: a cone for a
//! chamfer, a torus for a fillet.

use std::collections::BTreeSet;
use std::f64::consts::TAU;

use glam::{DVec2, DVec3};

use super::Wedge;
use super::step::Kind;
use crate::body::exact::{Exact, root};
use crate::brep::{self, Circle, Curve, Declined, EdgeId, EdgeName, FaceId, Surface};
use crate::profile::{Contour, Frame, Run};
use crate::turning::{Axis, Straight, Turn};

/// A circular edge read as a wedge: the wedge of its section through the
/// axis where the edge starts, its reach read round the whole circle, and the
/// axis its cut is turned about, through the circle's centre.
pub(super) struct Circular {
    wedge: Wedge,
    centre: DVec3,
    axis: DVec3,
}

impl Exact {
    /// The circular edge the one name of `names` finds, as
    /// [`Circular::read`] reads it; none where the list holds another number
    /// of names or the edge is not a circle, for a step to read as it reads a
    /// straight edge. Declined `Lost` where the name no longer finds its
    /// edge.
    pub(super) fn circular(&self, names: &[EdgeName]) -> Result<Option<Circular>, Declined> {
        let [name] = names else {
            return Ok(None);
        };
        let edge = (self.brep)
            .find_rooted(name, |number| root(&self.roots, number))
            .map_err(Declined::Lost)?;
        match self.brep.curve(self.brep.edge(edge).curve) {
            Curve::Circle(circle) => Circular::read(&self.brep, edge, circle).map(Some),
            _ => Ok(None),
        }
    }

    /// The body with the circular edge cut off, or filled in where its faces
    /// meet inwards, by the section the kind's `tool` draws over its wedge
    /// for the value taken — `asked`, or what the kind's `most` says its two
    /// faces give — cut back to its side of the axis, as [`this_side`] cuts
    /// it, and turned whole about the axis, its face on the section's first
    /// run numbered where the steps' numbers ended; and that value. A fill's
    /// faces merged into the body's answer to the body's numbers alone, as
    /// [`Exact::merged_at`] reads them: the wall squared off a face taken
    /// whole lies on the face beyond it, the top of a boss whose wall the
    /// fill takes whole. Declined `Unsupported` where the section cannot be
    /// turned, the cut left anything else than that one face, as
    /// [`Exact::laid_alone`] reads it, or a corner of it stands off the edge's
    /// two faces, as [`Exact::cornered_on`] reads it.
    pub(super) fn turned_off(
        &self,
        circular: &Circular,
        asked: f64,
        kind: &Kind,
    ) -> Result<(Exact, f64), Declined> {
        let wedge = &circular.wedge;
        let taken = asked.min((kind.most)(wedge));
        let scale = self.brep.scale();
        let bounds = self.brep.bounds().ok_or(Declined::Unsupported)?;
        let (section, raised, _) = (kind.tool)(wedge, taken, scale, bounds)?;
        let frame = Frame {
            origin: wedge.point,
            ..raised
        };
        let flat = |way: DVec3| DVec2::new(way.dot(frame.u), way.dot(frame.v));
        let turn = Turn {
            axis: Axis {
                origin: flat(circular.centre - wedge.point),
                direction: flat(circular.axis),
            },
            angle: TAU,
            resolution: 0.0,
            on_the_axis: scale.eps(),
        };
        let section = this_side(&section, turn.axis, scale.eps()).ok_or(Declined::Unsupported)?;
        let straight =
            Straight::of(&section, &[], frame, &turn, self.reach()).ok_or(Declined::Unsupported)?;
        let tool = Exact::turned(&straight, frame, &turn, 1)?;
        let laid = if wedge.inwards {
            self.joined_in_a_step(tool)?.merged_at(&[])
        } else {
            self.cut_in_a_step(tool)
        }?;
        let consumable: BTreeSet<u32> = wedge.numbers.iter().flatten().copied().collect();
        if laid.laid_alone(self, 1, &consumable) && laid.cornered_on(self, wedge.faces) {
            Ok((laid, taken))
        } else {
            Err(Declined::Unsupported)
        }
    }

    /// Whether every corner of the face the step laid on `before` lies on
    /// the surface of one of the edge's two faces there, `faces` — the plane
    /// or the wall its blend leaves along a circle — within the tolerance:
    /// read on the true surfaces, where [`Exact::off_its_sides`] would read a
    /// circular edge's wall as its tangent plane at one point. Such a corner
    /// stands where a circle of the blend touches another face, a bore beside
    /// it or the block's side; one anywhere else is a face cutting into it.
    fn cornered_on(&self, before: &Exact, faces: [FaceId; 2]) -> bool {
        let eps = self.brep.scale().eps();
        let surfaces = faces.map(|face| before.brep.surface(before.brep.face(face).surface));
        (self.named(before.next as usize))
            .flat_map(|face| self.brep.face(face).loops.iter().flatten())
            .flat_map(|coedge| self.brep.edge(coedge.edge).ends.into_iter().flatten())
            .all(|corner| {
                let at = self.brep.vertex(corner).point;
                (surfaces.iter()).any(|surface| surface.distance(at).abs() <= eps)
            })
    }
}

/// The section cut back to the side of `axis` the edge stands on, the
/// origin: a run leaving that side stops on the axis, within `band` of it,
/// and the axis closes the section from there to where a run comes back. A
/// chamfer's section carried past the axis — a shaft's top taken to its
/// centre — so turns into a cone ending on a point there. None where an arc
/// leaves that side.
fn this_side(section: &Contour, axis: Axis, band: f64) -> Option<Contour> {
    let side = axis.side(DVec2::ZERO).signum();
    let off = |at: DVec2| axis.side(at) * side;
    let count = section.corners.len();
    let mut clipped = Contour {
        corners: Vec::new(),
        runs: Vec::new(),
    };
    for (rank, (&from, &run)) in section.corners.iter().zip(&section.runs).enumerate() {
        let to = section.corners[(rank + 1) % count];
        let (here, there) = (off(from), off(to));
        let crossing = from + (to - from) * (here / (here - there));
        let leaves = here.min(there) < -band;
        if leaves && !matches!(run, Run::Straight) {
            return None;
        }
        if here >= -band {
            clipped.corners.push(from);
            clipped.runs.push(run);
        }
        if leaves && here.max(there) > band {
            clipped.corners.push(crossing);
            clipped
                .runs
                .push(if here > there { Run::Straight } else { run });
        }
    }
    Some(clipped)
}

impl Circular {
    /// The whole circle `circle` of `edge`, between a plane and a cylinder or
    /// a cone — which a circle on both stands square to and about the axis
    /// of — read as the wedge of its section where it starts, as
    /// [`Wedge::faced`] reads a straight edge's, its reach the nearer its
    /// faces run from it, as [`reach`] reads it. Declined `Unsupported` for
    /// an arc of a circle, a circle between any other two faces, and one
    /// whose faces run on into each other.
    fn read(body: &brep::Body, edge: EdgeId, circle: &Circle) -> Result<Circular, Declined> {
        let stretch = body.edge(edge);
        let uses = body.uses(edge);
        let [(one, one_way), (other, other_way)] = uses[..] else {
            return Err(Declined::Unsupported);
        };
        let walls = [one, other].map(|face| body.surface(body.face(face).surface));
        let walled = matches!(
            walls,
            [Surface::Plane(_), Surface::Cylinder(_) | Surface::Cone(_)]
                | [Surface::Cylinder(_) | Surface::Cone(_), Surface::Plane(_)]
        );
        if stretch.ends.is_some() || !walled {
            return Err(Declined::Unsupported);
        }
        let point = circle.point(stretch.from);
        let along =
            (circle.derivative(stretch.from) * (stretch.to - stretch.from).signum()).normalize();
        let side = |face: FaceId, forward: bool| {
            let held = body.face(face);
            let surface = body.surface(held.surface);
            let normal = surface.normal(surface.parameters(point));
            let outward = if held.flipped { -normal } else { normal };
            let running = if forward { along } else { -along };
            (outward, outward.cross(running))
        };
        let [(first, into_first), (second, into_second)] =
            [side(one, one_way), side(other, other_way)];
        let towards = into_first.dot(second);
        if towards == 0.0 {
            return Err(Declined::Unsupported);
        }
        let mut wedge = Wedge {
            point,
            along,
            faces: [one, other],
            numbers: [one, other].map(|face| body.numbers(face).to_vec()),
            outward: [first, second],
            into: [into_first, into_second],
            reach: f64::INFINITY,
            dip: 0.0,
            inwards: towards > 0.0,
            crossed: Vec::new(),
        };
        let reaches =
            [0, 1].map(|rank| reach(body, edge, circle, wedge.faces[rank], wedge.into[rank]));
        let [Some(first), Some(second)] = reaches else {
            return Err(Declined::Unsupported);
        };
        wedge.reach = first.min(second);
        Ok(Circular {
            wedge,
            centre: circle.center,
            axis: circle.axis,
        })
    }
}

/// How far `face` runs from the circular `edge` along `into`, read round the
/// whole circle in its section through the axis, `h` along the axis and `ρ`
/// from it: the least that any other edge of the face, or a pole it holds,
/// stands off the circle along `into` there — a line where it comes nearest
/// the axis, a circle where it does or stands furthest from it — and, for a
/// face running in towards the axis, how far it runs before reaching it.
/// Endless where nothing stands that way. None where the face is bounded by
/// a curve other than a line or a circle, whose nearest no closed form says.
fn reach(
    body: &brep::Body,
    edge: EdgeId,
    circle: &Circle,
    face: FaceId,
    into: DVec3,
) -> Option<f64> {
    let (centre, axis, radius) = (circle.center, circle.axis, circle.radius);
    let square = |at: DVec3| at - axis * axis.dot(at);
    let radial = square(body.point_on(edge, body.edge(edge).from) - centre) / radius;
    let into = DVec2::new(into.dot(axis), into.dot(radial));
    let off = |at: DVec3| {
        let from = at - centre;
        into.dot(DVec2::new(axis.dot(from), square(from).length() - radius))
    };
    let held = body.face(face);
    let mut points: Vec<DVec3> = held
        .poles
        .iter()
        .map(|&pole| body.vertex(pole).point)
        .collect();
    for coedge in held
        .loops
        .iter()
        .flatten()
        .filter(|coedge| coedge.edge != edge)
    {
        let stretch = body.edge(coedge.edge);
        let (low, high) = (stretch.from.min(stretch.to), stretch.from.max(stretch.to));
        points.push(body.point_on(coedge.edge, stretch.from));
        points.extend((stretch.ends.into_iter().flatten()).map(|end| body.vertex(end).point));
        match body.curve(stretch.curve) {
            Curve::Line(line) => {
                let way = square(line.direction);
                let nearest = -square(line.origin - centre).dot(way) / way.length_squared();
                if way.length_squared() > 0.0 && (low..=high).contains(&nearest) {
                    points.push(line.point(nearest));
                }
            }
            Curve::Circle(other) => {
                let towards = square(centre - other.center);
                let towards = towards - other.axis * other.axis.dot(towards);
                let turning = towards.dot(other.v).atan2(towards.dot(other.u));
                for at in [turning, turning + TAU / 2.0] {
                    let at = at + ((low - at) / TAU).ceil() * TAU;
                    if at <= high {
                        points.push(other.point(at));
                    }
                }
            }
            Curve::Meet(_) | Curve::Conic(_) | Curve::Spline(_) => return None,
        }
    }
    let eps = body.scale().eps();
    let axis_reached = (into.y < 0.0).then(|| radius / -into.y);
    Some(
        (points.into_iter().map(off))
            .chain(axis_reached)
            .filter(|&off| off > eps)
            .fold(f64::INFINITY, f64::min),
    )
}
