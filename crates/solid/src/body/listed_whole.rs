//! The faces and the edges of a body gone through one by one, for whoever has
//! no view to point in: what each is, where it lies, and which way it faces.

use std::collections::BTreeSet;

use glam::DVec3;

use super::Body;
use super::caught::quietly;
use crate::brep::{EdgeName, Surface};

/// What a face is a piece of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceKind {
    Flat,
    Cylinder,
    Cone,
    Sphere,
    Torus,
    /// The wall an ellipse raises.
    Elliptic,
    /// A surface with no simpler name, as an imported file may hold.
    FreeForm,
}

/// A place on a face, off its edges and out of its holes, and which way the
/// face looks there: out of the matter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FacePoint {
    pub at: DVec3,
    pub normal: DVec3,
}

/// An edge as it lies: its two ends, the same place twice for a closed one,
/// how long it runs, and the faces it lies between, numbered as
/// [`Body::faces`] numbers them.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeLaid {
    pub name: EdgeName,
    pub ends: [DVec3; 2],
    pub length: f64,
    pub between: Vec<usize>,
}

impl Body {
    /// Every face of the body, ascending, each by the number a ray meeting it
    /// answers with; none on a drawing clipped behind a plane, nor on a mesh.
    pub fn faces(&self) -> Vec<usize> {
        let numbers: BTreeSet<usize> = self
            .brep()
            .into_iter()
            .flat_map(|brep| brep.face_ids().filter_map(|id| brep.numbers(id).first()))
            .map(|number| *number as usize)
            .collect();
        numbers.into_iter().collect()
    }

    /// Every triangle the body is drawn with, beside the number of its face, the
    /// one a ray meeting it there answers with; a mesh has none to give.
    pub fn triangles_by_face(&self) -> Vec<(Option<usize>, [DVec3; 3])> {
        match self.whole() {
            Some(whole) => self.drawing().numbered(whole.brep()),
            None => (self.triangles().into_iter())
                .map(|triangle| (None, triangle))
                .collect(),
        }
    }

    /// What a face is a piece of, or `None` when the body has no such face.
    pub fn kind_of(&self, face: usize) -> Option<FaceKind> {
        let exact = self.exact()?;
        let brep = exact.brep();
        let id = exact.named(face).next()?;
        Some(match brep.surface(brep.face(id).surface) {
            Surface::Plane(_) => FaceKind::Flat,
            Surface::Cylinder(_) => FaceKind::Cylinder,
            Surface::Cone(_) => FaceKind::Cone,
            Surface::Sphere(_) => FaceKind::Sphere,
            Surface::Torus(_) => FaceKind::Torus,
            Surface::Elliptic(_) => FaceKind::Elliptic,
            Surface::Spline(_) => FaceKind::FreeForm,
        })
    }

    /// A place well inside a face, on its true surface, or `None` when the
    /// body has no such face or reading it stops on a bug.
    pub fn point_on(&self, face: usize) -> Option<FacePoint> {
        let exact = self.exact()?;
        let brep = exact.brep();
        quietly(|| {
            exact.named(face).find_map(|id| {
                let at = brep.point_inside(id).ok()??;
                let face = brep.face(id);
                let surface = brep.surface(face.surface);
                let normal = surface.normal(at);
                Some(FacePoint {
                    at: surface.point(at),
                    normal: if face.flipped { -normal } else { normal },
                })
            })
        })
        .flatten()
    }

    /// Every edge of the body, in the order of [`Body::edge_names`]; none on a
    /// drawing clipped behind a plane, nor on a mesh, nor where reading them
    /// stops on a bug.
    pub fn edges(&self) -> Vec<EdgeLaid> {
        let Some(exact) = self.exact() else {
            return Vec::new();
        };
        let brep = exact.brep();
        let read = || {
            let mut between = vec![Vec::new(); exact.edge_names().len()];
            for face in brep.face_ids() {
                let number = brep.numbers(face).first().map(|number| *number as usize);
                for coedge in brep.face(face).loops.iter().flatten() {
                    between[coedge.edge.0 as usize].extend(number);
                }
            }
            let named = brep.edge_ids().zip(exact.edge_names()).zip(between);
            let mut edges: Vec<EdgeLaid> = named
                .map(|((id, name), between)| {
                    let edge = brep.edge(id);
                    EdgeLaid {
                        name: name.clone(),
                        ends: match edge.ends {
                            Some(ends) => ends.map(|end| brep.vertex(end).point),
                            None => [brep.point_on(id, edge.from); 2],
                        },
                        length: brep.stretch(id).length(),
                        between,
                    }
                })
                .collect();
            edges.sort_by(|one, other| one.name.cmp(&other.name));
            edges
        };
        quietly(read).unwrap_or_default()
    }
}
