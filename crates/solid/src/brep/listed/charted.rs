//! The chart each ring and each ball of a body read from a file is read in
//! (#1209). A file says where the axis of either runs and nothing of where its
//! chart is cut: every ring is read cut round its inner equator, and every
//! ball with its poles on the axis its program happened to write. Where an
//! edge runs there, one place of it is two in the chart — the bottom and the
//! top of the window, or every angle at once — and the face is measured or
//! drawn as another face of the same surface. An operation never lays one so;
//! it moves the cut or the axis (`combine/seamed.rs`, `combine/charted.rs`),
//! and so does this, before the body is first laid.
//!
//! A ring with the end of an edge on its cut, or with a loop a cylinder bores
//! its tube along across it, is cut in the middle of the widest band its edges
//! leave free; or, where they leave none, the rim of a bent rod running all
//! round the tube, of the widest between two of their ends: a rim crosses the
//! cut wherever it is, and only a corner of it may not stand there. A ring an
//! oval lies on that a plane cuts it along at a slant keeps its cut, which
//! that oval is read from.
//!
//! A ball whose rim runs through a pole, or straight on past one where two of
//! its arcs join, is read about the axis whose poles stand furthest from the
//! circles on it, those it has for latitudes aside. Two arcs turning a corner
//! at a pole, as those of a ball turned part of the way do, are meridians of
//! that chart, and it is kept.
//!
//! Two arcs joined at the pole itself, within the tolerance, are two meridians
//! too, straight on or not, and the ball keeps its axis there where a cylinder
//! of the body stands on it: the grids of the two are lined up only while they
//! share that axis (`tessellation/sampling/cone/lined_up.rs`), and on any other
//! the thin ring a shaft a hair under a ball's radius leaves of it folded, and
//! took minutes to draw. With no cylinder there the ball is turned: a pin
//! under half a ball written about a line across the pin was drawn, and no
//! longer once bored along its own axis, the one the turn gives the ball. A
//! cone on the axis keeps nothing, no grid being lined up with a cone's. An arc
//! that runs on past the pole is no meridian there, and the ball is turned
//! whatever stands on its axis.
//!
//! Every face on that ring or that ball is read so with it, to lie on one
//! surface; a body none of whose edges runs so is left as it was, to the bit.

use std::f64::consts::{PI, TAU};

use glam::DVec3;

use crate::brep::chart::{self, edged, off_the_poles};
use crate::brep::curve::{Curve, Wall};
use crate::brep::relation::{Relation, relation};
use crate::brep::scale::Scale;
use crate::brep::surface::{Sphere, Surface, Torus};
use crate::brep::topology::{Body, Coedge, Edge, FaceId};

impl Body {
    /// The body with each ring cut, and each ball given its poles, clear of
    /// the edges on it, as the module says.
    pub(super) fn charted(mut self) -> Body {
        let scale = Scale::of(self.reach());
        for face in self.face_ids().collect::<Vec<_>>() {
            match self.surface_of(face) {
                Surface::Torus(torus) => self.cut_off_the_edges(face, &torus, scale),
                Surface::Sphere(sphere) => self.turned_off_the_poles(face, &sphere, scale),
                Surface::Plane(_)
                | Surface::Cylinder(_)
                | Surface::Cone(_)
                | Surface::Elliptic(_) => {}
            }
        }
        self
    }

    fn surface_of(&self, face: FaceId) -> Surface {
        *self.surface(self.face(face).surface)
    }

    fn cut_off_the_edges(&mut self, face: FaceId, torus: &Torus, scale: Scale) {
        let (eps, hair) = (scale.eps(), scale.hair());
        if torus.center.y.abs() <= torus.radius
            || !(self.edges_of(&[face])).any(|edge| self.cut_through(edge, torus, hair))
        {
            return;
        }
        let lying = self.lying_with(face, scale);
        let oval = |curve: Curve| matches!(curve, Curve::Meet(meet) if matches!(meet.first, Wall::Plane(_)));
        if edged(self, &lying).any(oval) {
            return;
        }
        let spans: Vec<Vec<f64>> = (self.edges_of(&lying))
            .map(|edge| torus.spanned(self.curve(edge.curve), [edge.from, edge.to]))
            .collect();
        let bored = (self.edges_of(&lying)).filter_map(|edge| self.bored(edge, torus));
        let ends = (spans.iter()).flat_map(|span| [span[0], span[span.len() - 1]]);
        let angles: Vec<f64> = (ends.chain(bored.flatten()))
            .map(|angle| angle.rem_euclid(TAU))
            .collect();
        let free = |&(_, middle): &(f64, f64)| {
            !(spans.iter()).any(|span| torus.runs_over(span, middle, hair))
        };
        let Some(cut) = chart::widest(chart::bands(angles.clone()).filter(free))
            .or_else(|| chart::widest(chart::bands(angles)))
        else {
            return;
        };
        for face in lying {
            let on = self.face(face).surface.0 as usize;
            if let Surface::Torus(ring) = self.surfaces[on] {
                self.surfaces[on] = Surface::Torus(ring.cut_at(cut));
            }
        }
        chart::followed(&mut self.curves, &self.surfaces, eps);
    }

    /// Whether `edge` of a face on `torus` ends on the cut of its chart, or
    /// bores the tube across it.
    fn cut_through(&self, edge: &Edge, torus: &Torus, hair: f64) -> bool {
        let cut = torus.seam + PI;
        [edge.from, edge.to].into_iter().any(|at| {
            let end = self.curve(edge.curve).point(at);
            torus.on_the_cut(torus.parameters(end).y, hair)
        }) || (self.bored(edge, torus)).is_some_and(|span| torus.runs_over(&span, cut, hair))
    }

    /// The angles along the meridian of `edge` where a cylinder bores the
    /// tube of `torus` along it.
    fn bored(&self, edge: &Edge, torus: &Torus) -> Option<Vec<f64>> {
        match self.curve(edge.curve) {
            Curve::Meet(meet) => torus.bored(meet, [edge.from, edge.to]),
            Curve::Line(_) | Curve::Circle(_) | Curve::Conic(_) => None,
        }
    }

    fn turned_off_the_poles(&mut self, face: FaceId, sphere: &Sphere, scale: Scale) {
        let eps = scale.eps();
        let mut loops = self.face(face).loops.iter();
        if !loops.any(|lap| self.runs_through_a_pole(lap, sphere, eps)) {
            return;
        }
        let lying = self.lying_with(face, scale);
        let circles: Vec<_> = edged(self, &lying)
            .filter_map(|curve| match curve {
                Curve::Circle(circle) => Some(circle),
                Curve::Line(_) | Curve::Conic(_) | Curve::Meet(_) => None,
            })
            .collect();
        let clear = |about: &Sphere| {
            (circles.iter())
                .filter(|circle| !about.holds(circle, eps))
                .map(|circle| about.gap_to_a_pole(circle))
                .fold(f64::INFINITY, f64::min)
        };
        let corners = [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]]
            .map(|[x, y]| DVec3::new(x, y, 1.0).normalize());
        let axis = (circles.iter().map(|circle| circle.axis))
            .chain([DVec3::X, DVec3::Y, DVec3::Z])
            .chain(corners)
            .map(|axis| sphere.about(axis))
            .filter(|about| off_the_poles(about, edged(self, &lying), eps))
            .max_by(|one, other| clear(one).total_cmp(&clear(other)))
            .map(|about| about.axis);
        let Some(axis) = axis else {
            return;
        };
        for face in lying {
            let on = self.face(face).surface.0 as usize;
            if let Surface::Sphere(ball) = self.surfaces[on] {
                self.surfaces[on] = Surface::Sphere(ball.about(axis));
            }
        }
    }

    /// Whether the loop `lap` of a face on `sphere` runs straight on through a
    /// pole of its chart, along one arc or, no wall standing on that axis, from
    /// one onto another.
    fn runs_through_a_pole(&self, lap: &[Coedge], sphere: &Sphere, eps: f64) -> bool {
        let walled = self.walled_about(sphere, eps);
        [-1.0, 1.0].into_iter().any(|side| {
            let pole = sphere.middle() + sphere.axis * (side * sphere.radius);
            let arcs: Vec<Vec<DVec3>> = (lap.iter())
                .map(|coedge| self.ways_from(pole, self.edge(coedge.edge), eps))
                .collect();
            if walled {
                return arcs.iter().any(|ways| ways.len() == 2);
            }
            let ways = arcs.concat();
            (ways.iter().enumerate()).any(|(rank, one)| {
                (ways[rank + 1..].iter())
                    .any(|other| (*one + *other).length() * sphere.radius <= eps)
            })
        })
    }

    /// Whether a cylinder of the body stands on the axis of `sphere`.
    fn walled_about(&self, sphere: &Sphere, eps: f64) -> bool {
        self.surfaces.iter().any(|surface| {
            matches!(surface, Surface::Cylinder(wall)
                if wall.axis.cross(sphere.axis).length() * sphere.radius <= eps
                    && wall.axis.cross(sphere.middle() - wall.origin).length() <= eps)
        })
    }

    /// The unit directions `edge`, an arc through `point`, leaves it along:
    /// both ways, or one where it ends within `eps` of it; none of an edge that
    /// misses it.
    fn ways_from(&self, point: DVec3, edge: &Edge, eps: f64) -> Vec<DVec3> {
        let Curve::Circle(circle) = self.curve(edge.curve) else {
            return Vec::new();
        };
        let at = circle.parameter(point);
        if circle.point(at).distance(point) > eps {
            return Vec::new();
        }
        let beside = eps / circle.radius;
        [-1.0, 1.0]
            .into_iter()
            .filter(|way| (at + way * beside - edge.from).rem_euclid(TAU) < edge.to - edge.from)
            .map(|way| circle.derivative(at).normalize() * way)
            .collect()
    }

    /// The faces on the ring or the ball `face` lies on, itself among them,
    /// wherever the file of each says its axis runs through a ball.
    fn lying_with(&self, face: FaceId, scale: Scale) -> Vec<FaceId> {
        let own = self.surface_of(face);
        self.face_ids()
            .filter(|&other| {
                let on = self.surface_of(other);
                let one_way = match (own, on) {
                    (Surface::Torus(ring), Surface::Torus(torus)) => {
                        ring.axis.dot(torus.axis) > 0.0
                    }
                    (Surface::Sphere(_), Surface::Sphere(_)) => true,
                    _ => false,
                };
                one_way && matches!(relation(&own, &on, scale), Relation::Same { .. })
            })
            .collect()
    }

    fn edges_of<'a>(&'a self, faces: &'a [FaceId]) -> impl Iterator<Item = &'a Edge> {
        (faces.iter())
            .flat_map(|&face| self.face(face).loops.iter().flatten())
            .map(|coedge| self.edge(coedge.edge))
    }
}
