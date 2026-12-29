//! A torus, a ball, a cylinder or a cone the file writes a hair off the
//! circles that bound its faces, built again from those circles. Another
//! program rounds the numbers of a surface and those of its edges each on its
//! own, or fits the one more loosely than the other: a few hundred of the
//! kernel's tolerances apart, yet within the distance the file declares two
//! points one under. A circle the surface was drawn round is then no line of
//! its chart, no trace of the face closes, and a cut stops between the two.
//!
//! What the circles do not say stays as the file writes it, and so does the
//! whole surface where its edges lie on it already, where they lie together on
//! no surface of its kind, or where the one they lie on would move a face
//! further than the file declares. The faces written on one ball, one cylinder
//! or one cone are taken together, on the circles of them all, and either all
//! go onto the one surface that holds every edge of theirs or all stay as
//! written: parted, they would be one wall no more. A torus is taken face by
//! face (#1209, #1330). Each face keeps the side it faces, whichever way the
//! normal of its new surface points.
//!
//! Only a line and a circle are read as the file writes them. An edge along any
//! other curve is the kernel's own cut of the surfaces as written, and is the
//! cut of no other, however near it lies: a ball, a cylinder or a cone one of
//! whose faces it bounds stays as written. A torus is still taken where that
//! edge lies on it.

mod ball;
mod torus;
mod wall;

use std::f64::consts::TAU;

use glam::DVec3;

use crate::brep::{Circle, Curve, ListedEdge, Listing, Surface};

/// How many stretches of one length an edge is sampled over to tell whether
/// it lies on a surface.
const STRETCHES: u32 = 8;

/// The same to tell how far a face moves, which turns with the angle about an
/// axis: the most of it is then found to a part in a thousand round a whole
/// circle.
const FINE_STRETCHES: u32 = 64;

/// The sine of the angle under which two axes are too near one direction to
/// tell where they cross.
const PARALLEL: f64 = 1e-3;

/// Each torus, ball, cylinder and cone an edge of one of its faces stands off
/// by more than `eps`, the tolerance of the body, built again from the circles
/// bounding those faces where every edge of theirs then lies on it within
/// `eps`, being a line or a circle unless it is a torus', and no point of them
/// is moved further than `uncertainty`; left as the file writes it where not.
pub(super) fn refitted(listing: &mut Listing, uncertainty: f64, eps: f64) {
    for rank in 0..listing.faces.len() {
        let written = &listing.faces[rank].surface;
        if matches!(written, Surface::Plane(_) | Surface::Elliptic(_)) {
            continue;
        }
        let mut outline = Outline {
            listing,
            faces: vec![rank],
        };
        if outline.lies_on(written, eps) {
            continue;
        }
        if !matches!(written, Surface::Torus(_)) {
            outline.faces = (0..listing.faces.len())
                .filter(|&other| listing.faces[other].surface == *written)
                .collect();
            if outline.is_cut_by_the_kernel() {
                continue;
            }
        }
        if let Some(fitted) = outline.fitted(written, uncertainty, eps) {
            let faces = outline.faces;
            let turned_over = turned_over(written, &fitted);
            for face in faces {
                let face = &mut listing.faces[face];
                face.surface = fitted.clone();
                face.outward ^= turned_over;
            }
        }
    }
}

/// Whether the normal of `to`, of the kind of `from` and all but where it is,
/// points to the other side. That of a ball, a cylinder or a torus points away
/// from the centre, the axis or the middle of the tube, whichever way its axis
/// is laid; that of a cone turns with its axis.
fn turned_over(from: &Surface, to: &Surface) -> bool {
    match (from, to) {
        (Surface::Cone(from), Surface::Cone(to)) => wall::cone_turned_over(from, to),
        _ => false,
    }
}

/// The faces of one surface, by rank, seen by what bounds them.
struct Outline<'a> {
    listing: &'a Listing,
    faces: Vec<usize>,
}

impl Outline<'_> {
    /// The surface of the kind of `written` that every edge lies on within
    /// `eps`, where one is found that moves no face by more than
    /// `uncertainty`.
    fn fitted(&self, written: &Surface, uncertainty: f64, eps: f64) -> Option<Surface> {
        let circles = self.circles();
        let candidates: Vec<(Surface, f64)> = match written {
            Surface::Plane(_) | Surface::Elliptic(_) | Surface::Spline(_) => Vec::new(),
            Surface::Torus(torus) => (torus::through(torus, &circles).into_iter())
                .map(|fitted| (Surface::Torus(fitted), torus::moved(torus, &fitted)))
                .collect(),
            Surface::Sphere(ball) => (ball::through(ball, &circles, uncertainty).into_iter())
                .map(|fitted| (Surface::Sphere(fitted), ball::moved(ball, &fitted, self)))
                .collect(),
            Surface::Cylinder(wall) => (wall::cylinders(&circles, uncertainty).into_iter())
                .map(|fitted| (Surface::Cylinder(fitted), wall::cylinder_moved(wall, self)))
                .collect(),
            Surface::Cone(cone) => (wall::cones(cone, self, uncertainty, eps).into_iter())
                .map(|fitted| (Surface::Cone(fitted), wall::cone_moved(cone, &fitted, self)))
                .collect(),
        };
        (candidates.into_iter())
            .find(|(fitted, moved)| *moved <= uncertainty && self.lies_on(fitted, eps))
            .map(|(fitted, _)| fitted)
    }

    fn lies_on(&self, surface: &Surface, eps: f64) -> bool {
        self.points()
            .all(|point| surface.distance(point).abs() <= eps)
    }

    /// Whether an edge runs along the kernel's own cut of two surfaces, rather
    /// than along a curve the file writes.
    fn is_cut_by_the_kernel(&self) -> bool {
        self.uses()
            .any(|(edge, _)| !matches!(edge.curve, Curve::Line(_) | Curve::Circle(_)))
    }

    /// Every edge as its loops use it, with the way they run along it.
    fn uses(&self) -> impl Iterator<Item = (&ListedEdge, bool)> {
        (self.faces.iter())
            .flat_map(|&face| self.listing.faces[face].loops.iter().flatten())
            .map(|&(edge, way)| (&self.listing.edges[edge], way))
    }

    fn circles(&self) -> Vec<Circle> {
        self.uses()
            .filter_map(|(edge, _)| match edge.curve {
                Curve::Circle(circle) => Some(circle),
                _ => None,
            })
            .collect()
    }

    fn points(&self) -> impl Iterator<Item = DVec3> {
        self.uses().flat_map(|(edge, _)| sampled(edge, STRETCHES))
    }

    /// The points the faces are held at away from every edge.
    fn poles(&self) -> impl Iterator<Item = DVec3> {
        (self.faces.iter())
            .flat_map(|&face| &self.listing.faces[face].poles)
            .map(|&vertex| self.listing.vertices[vertex])
    }

    /// The most `off` reads along the edges, either side of nought.
    fn furthest(&self, off: impl Fn(DVec3) -> f64) -> f64 {
        self.uses()
            .flat_map(|(edge, _)| sampled(edge, FINE_STRETCHES))
            .map(|point| off(point).abs())
            .fold(0.0, f64::max)
    }

    /// The angle about the line through `center` along the unit `axis` the
    /// edges run through, `weight` times over where each stands, the faces
    /// kept on their left as seen from the side the normal of their surface, as
    /// the file writes it, points to.
    fn around(&self, center: DVec3, axis: DVec3, weight: impl Fn(DVec3) -> f64) -> f64 {
        let (u, v) = axis.any_orthonormal_pair();
        let angle = |point: DVec3| {
            let from = point - center;
            from.dot(v).atan2(from.dot(u))
        };
        let run = |edge: &ListedEdge| -> f64 {
            let points: Vec<DVec3> = sampled(edge, FINE_STRETCHES).collect();
            (points.windows(2))
                .map(|pair| {
                    let turn = angle(pair[1]) - angle(pair[0]);
                    let turn = turn - TAU * (turn / TAU).round();
                    turn * (weight(pair[0]) + weight(pair[1])) / 2.0
                })
                .sum()
        };
        (self.faces.iter())
            .map(|&face| {
                let face = &self.listing.faces[face];
                let turned: f64 = (face.loops.iter().flatten())
                    .map(|&(edge, way)| {
                        let run = run(&self.listing.edges[edge]);
                        if way { run } else { -run }
                    })
                    .sum();
                if face.outward { turned } else { -turned }
            })
            .sum()
    }
}

/// The points at the ends of `stretches` stretches of one length of `edge`.
fn sampled(edge: &ListedEdge, stretches: u32) -> impl Iterator<Item = DVec3> {
    let step = (edge.to - edge.from) / f64::from(stretches);
    let (curve, from) = (&edge.curve, edge.from);
    (0..=stretches).map(move |place| {
        let at = from + step * f64::from(place);
        curve.point(at)
    })
}
