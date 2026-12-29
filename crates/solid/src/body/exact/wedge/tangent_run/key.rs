//! A key, two parallel lines and a half round at each end, blended at half its
//! width (#1431): the lines set back meet, the ends come to a point, and the
//! flat face is gone. A fillet leaves half a cylinder and a quarter of a ball
//! at each end, a chamfer two slants up to a ridge and half a cone at each.

use glam::DVec3;

use super::foot::Foot;
use super::laid::{Trimmed, set_back};
use super::{Section, TangentRun};
use crate::body::exact::wedge::chain::ways;
use crate::body::exact::wedge::too_short;
use crate::brep::{
    self, Circle, Coedge, Curve, Cylinder, Declined, Face, Line, Scale, Sphere, Surface, VertexId,
};

pub(super) struct Key {
    /// One line and what runs round the end after it, then the other: the
    /// sides of the run by rank, the line first.
    halves: [Vec<usize>; 2],
    /// The point each of those ends comes to.
    points: [DVec3; 2],
}

fn turned(coedge: Coedge) -> Coedge {
    Coedge {
        forward: !coedge.forward,
        ..coedge
    }
}

impl Key {
    /// The key `run` is where a blend of `value` leaves nothing of its flat
    /// face: all of it but two lines set back to two points further apart than
    /// the kernel's shortest cut. Tangent to both ends, square to the
    /// way from one point to the other, the lines are twice the value apart.
    ///
    /// The ends are held to the value by its billionth, not by the kernel's
    /// tolerance: metres from the origin that is some microns, and a sliver of
    /// flat face that wide would be lost along the whole key.
    pub fn of(body: &brep::Body, run: &TangentRun, value: f64) -> Option<Key> {
        let points = run.points(body, value);
        let count = run.sides.len();
        let lines: Vec<usize> = (0..count)
            .filter(|rank| !points.contains_key(rank))
            .collect();
        let [one, other] = lines[..] else {
            return None;
        };
        let tight = |rank: usize| match body.curve(body.edge(run.sides[rank].edge).curve) {
            Curve::Circle(circle) => {
                points.contains_key(&rank) && circle.radius - value <= Scale::RELATIVE * value
            }
            _ => !points.contains_key(&rank),
        };
        let halves = [one..other, other..one + count]
            .map(|half| half.map(|rank| rank % count).collect::<Vec<usize>>());
        let [Some(&far), Some(&near)] = halves.each_ref().map(|half| points.get(half.last()?))
        else {
            return None;
        };
        let along = far - near;
        let square = |point: DVec3, rank: usize| {
            let across = body.vertex(run.corners[rank % count].vertex).point - point;
            across.dot(along).abs() <= body.scale().eps() * along.length()
        };
        let squared = (square(near, one) && square(far, one + 1))
            && (square(far, other) && square(near, other + 1));
        let apart = !too_short(along.length(), body.scale());
        (apart && squared && (0..count).all(tight)).then_some(Key {
            halves,
            points: [far, near],
        })
    }

    /// The body with the key blended at `value`, half its width, every face
    /// laid numbered `number`, as [`super::laid::laid`] lays any other run.
    pub fn laid(
        &self,
        body: &brep::Body,
        run: &TangentRun,
        (value, foot): (f64, Option<&Foot>),
        section: Section,
        number: u32,
    ) -> Result<brep::Body, Declined> {
        let down = -run.up * value;
        let mut laid = body.clone();
        let mut trimmed = Trimmed::default();
        let corners = match foot {
            Some(foot) => foot.corners.clone(),
            None => (run.corners.iter())
                .map(|corner| trimmed.lowered(&mut laid, body, corner, down))
                .collect::<Result<Vec<VertexId>, Declined>>()?,
        };
        let count = run.sides.len();
        let mut feet = Vec::new();
        let mut surfaces = Vec::new();
        for (rank, side) in run.sides.iter().enumerate() {
            let along = Coedge {
                edge: side.edge,
                forward: side.forward,
            };
            let outward = ways(body, along)[0].cross(run.up);
            let start = body.vertex(run.corners[rank].vertex).point;
            let curve = body.curve(body.edge(side.edge).curve);
            let point = matches!(curve, Curve::Circle(_));
            let ([_, lowered], surface) =
                set_back(curve, outward, start, run.up, (value, point), section)
                    .ok_or(Declined::Unsupported)?;
            surfaces.push((surface, outward + run.up));
            let ends = [corners[rank], corners[(rank + 1) % count]];
            let ends = if side.forward {
                ends
            } else {
                [ends[1], ends[0]]
            };
            feet.push(match foot {
                Some(foot) => {
                    trimmed.drawn_back.insert(side.edge, [None; 2]);
                    foot.edges[rank]
                }
                None => {
                    let edge = laid.edge_beside(side.edge, lowered, ends);
                    trimmed.drawn_back.insert(side.edge, [None, Some(edge)]);
                    Coedge { edge, ..along }
                }
            });
        }

        let [far, near] = self.points;
        let along = far - near;
        let tops = match section {
            Section::Flat => self.points.map(|point| laid.corner_added(point)).to_vec(),
            Section::Round => Vec::new(),
        };
        let over = self.over(&mut laid, &corners, &tops, (value, down));
        let feet_of = |half: &[usize]| half.iter().map(|&rank| feet[rank]).collect::<Vec<_>>();
        let mut faces: Vec<(Surface, usize, Vec<Coedge>)> = Vec::new();
        for (half, ranks) in self.halves.iter().enumerate() {
            let arc = ranks[1];
            let surface = match section {
                Section::Flat => surfaces[arc].0.clone(),
                Section::Round => {
                    let feet = [arc, self.halves[1 - half][0]]
                        .map(|rank| laid.vertex(corners[rank]).point);
                    let centre = self.points[half] + down;
                    Surface::Sphere(Sphere::through(centre, feet[1] - feet[0], 0.0, value))
                }
            };
            let back = over[half].iter().rev().copied().map(turned);
            faces.push((
                surface,
                arc,
                feet_of(&ranks[1..]).into_iter().chain(back).collect(),
            ));
        }
        let lines = [0, 1].map(|half| self.halves[half][0]);
        match section {
            Section::Round => {
                let lap = [0, 1].map(|half| [vec![feet[lines[half]]], over[half].clone()].concat());
                let shaft = Cylinder::about(near + down, along, value);
                faces.push((Surface::Cylinder(shaft), lines[0], lap.concat()));
            }
            Section::Flat => {
                let line = Curve::Line(Line::through(near, along));
                let ridge = laid.edge_between(line, [tops[0], tops[1]], near.midpoint(far));
                for (half, ridge) in [ridge, turned(ridge)].into_iter().enumerate() {
                    let lap = vec![feet[lines[half]], over[half][0], ridge, over[1 - half][1]];
                    faces.push((surfaces[lines[half]].0.clone(), lines[half], lap));
                }
            }
        }
        let faces: Vec<Face> = faces
            .into_iter()
            .map(|(surface, rank, lap)| {
                let foot = laid.vertex(corners[rank]).point;
                let normal = surface.normal(surface.parameters(foot));
                Face {
                    flipped: normal.dot(surfaces[rank].1) < 0.0,
                    surface: laid.surface_added(surface),
                    loops: vec![lap],
                    numbers: vec![number],
                    poles: Vec::new(),
                }
            })
            .collect();
        trimmed.closed(laid, body, run, foot.is_some(), faces)
    }

    /// Over each end, from the foot of the line before it to that of the line
    /// after: a chamfer's two segments through the end's corner in `tops`, or,
    /// where there is none, a fillet's half circle through its point.
    fn over(
        &self,
        laid: &mut brep::Body,
        corners: &[VertexId],
        tops: &[VertexId],
        (value, down): (f64, DVec3),
    ) -> [Vec<Coedge>; 2] {
        let along = self.points[0] - self.points[1];
        [0, 1].map(|half| {
            let point = self.points[half];
            let ends = [self.halves[half][1], self.halves[1 - half][0]].map(|rank| corners[rank]);
            let Some(&top) = tops.get(half) else {
                let circle = Circle::about(point + down, along, value);
                return vec![laid.edge_between(Curve::Circle(circle), ends, point)];
            };
            [[ends[0], top], [top, ends[1]]]
                .map(|ends| {
                    let [from, to] = ends.map(|end| laid.vertex(end).point);
                    let line = Line::through(from, to - from);
                    laid.edge_between(Curve::Line(line), ends, from.midpoint(to))
                })
                .to_vec()
        })
    }
}
