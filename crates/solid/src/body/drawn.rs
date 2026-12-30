//! The triangles an exact body is drawn with, each knowing the face it was cut
//! from: what the view draws, lights and picks in, and what is left of the
//! body behind a plane where the kernel declines to cut it there; or the
//! triangles a mesh file holds, with no exact body behind them.

mod caps;
pub(super) mod corner_normals;

use glam::DVec3;

use super::FaceHit;
use crate::brep::{self, Cutting, FaceId};
use caps::Cap;
use corner_normals::CornerNormals;

/// How far the triangles may stand from the exact surfaces, as a share of the
/// body's size ([`brep::Body::reach_of_its_own`]).
///
/// The flats cut every circle into 48 steps whatever its size, which stands
/// a chord 0.21 % of the radius inside it. A fifth of a thousandth of the
/// reach cuts a circle a tenth as wide as the part into 52 steps and one as
/// wide as the part into 160: no circle of a tenth of the part or more is
/// drawn coarser than the flats drew it; a smaller one, which the view shows
/// small, may be. The eighteen cases of `a_bored_cylinder_on_two_kernels`
/// are drawn this fine closed and uncrossed, each in a millisecond or two.
pub(super) const DRAWN: f64 = brep::VIEWED;

/// How far the triangles of `body` may stand from its exact surfaces: what
/// they are asked at, and [`Drawn::cutting`] how they were cut.
pub(super) fn tolerance(body: &brep::Body) -> f64 {
    DRAWN * body.reach_of_its_own()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Drawn {
    pub triangles: Vec<[DVec3; 3]>,
    faces: Vec<FaceId>,
    whole: bool,
    /// How the triangles were cut; none where no exact body was cut.
    pub cutting: Option<Cutting>,
    caps: Vec<Cap>,
    normals: CornerNormals,
}

impl Drawn {
    /// The triangles of a body, each beside the face it was cut from.
    pub fn of(body: &brep::Body) -> Drawn {
        let cut = body.triangles_by_face(tolerance(body));
        Drawn {
            triangles: cut.triangles,
            faces: cut.faces,
            whole: cut.uncut.is_empty(),
            cutting: Some(cut.cutting),
            caps: Vec::new(),
            normals: CornerNormals::default(),
        }
    }

    /// Triangles with no exact body behind them, each a face of its own.
    pub fn of_triangles(triangles: Vec<[DVec3; 3]>) -> Drawn {
        Drawn {
            faces: (0..triangles.len() as u32).map(FaceId).collect(),
            triangles,
            whole: false,
            cutting: None,
            caps: Vec::new(),
            normals: CornerNormals::default(),
        }
    }

    /// Whether every face of the body could be cut into triangles, which
    /// leaves the drawing closed.
    pub fn is_whole(&self) -> bool {
        self.whole
    }

    /// The nearest triangle a ray crosses names the face; the face's own
    /// surface, not the triangle, says which way it faces there.
    pub fn ray_hit(&self, body: &brep::Body, origin: DVec3, direction: DVec3) -> Option<FaceHit> {
        let (distance, id) = self
            .triangles
            .iter()
            .zip(&self.faces)
            .filter_map(|(triangle, id)| Some((ray_triangle(origin, direction, *triangle)?, *id)))
            .min_by(|(near, _), (far, _)| near.total_cmp(far))?;
        if let Some(cap) = self.cap(id) {
            return Some(FaceHit {
                distance,
                face: cap.number,
                normal: cap.normal,
            });
        }
        let face = body.face(id);
        let surface = body.surface(face.surface);
        let normal = surface.normal(surface.parameters(origin + direction * distance));
        Some(FaceHit {
            distance,
            face: *face.numbers.first()? as usize,
            normal: if face.flipped { -normal } else { normal },
        })
    }

    /// Every triangle, beside the number [`Drawn::ray_hit`] answers with there.
    pub fn numbered(&self, body: &brep::Body) -> Vec<(Option<usize>, [DVec3; 3])> {
        let number = |id: &FaceId| match self.cap(*id) {
            Some(cap) => Some(cap.number),
            None => body.numbers(*id).first().map(|number| *number as usize),
        };
        let faces = self.faces.iter().map(number);
        faces.zip(self.triangles.iter().copied()).collect()
    }

    pub fn of_face<'a>(
        &'a self,
        body: &'a brep::Body,
        number: usize,
    ) -> impl Iterator<Item = [DVec3; 3]> + 'a {
        self.triangles
            .iter()
            .zip(&self.faces)
            .filter(|(_, id)| self.cap(**id).is_none())
            .filter(move |(_, id)| body.numbers(**id).iter().any(|&n| n as usize == number))
            .map(|(triangle, _)| *triangle)
    }

    /// The triangles clipped to `normal · p ≤ offset`, each piece on the face
    /// it was cut from, left open where the plane went through.
    pub fn behind(&self, normal: DVec3, offset: f64) -> Drawn {
        let (triangles, faces) = self
            .triangles
            .iter()
            .zip(&self.faces)
            .flat_map(|(triangle, id)| {
                clipped(*triangle, normal, offset)
                    .into_iter()
                    .map(move |piece| (piece, *id))
            })
            .unzip();
        Drawn {
            triangles,
            faces,
            whole: false,
            cutting: self.cutting,
            caps: Vec::new(),
            normals: CornerNormals::default(),
        }
    }

    /// Whether every edge is run by as many triangles one way as the other,
    /// the corners compared exactly.
    pub fn is_closed(&self) -> bool {
        brep::closed(&self.triangles)
    }

    /// The volume the triangles enclose, from the signed volumes of the
    /// tetrahedra they make with the origin.
    pub fn volume(&self) -> f64 {
        let volume: f64 = (self.triangles.iter())
            .map(|[a, b, c]| a.dot(b.cross(*c)) / 6.0)
            .sum();
        // The sum of no float is -0.0, which adding 0.0 turns to 0.0.
        volume + 0.0
    }

    /// What the triangles of each of a body's `count` faces enclose with
    /// `middle`, and their area, by the face's rank.
    pub fn shares(&self, middle: DVec3, count: usize) -> Vec<[f64; 2]> {
        let mut shares = vec![[0.0; 2]; count];
        for (triangle, face) in self.triangles.iter().zip(&self.faces) {
            let [a, b, c] = triangle.map(|corner| corner - middle);
            let across = (b - a).cross(c - a);
            let [volume, area] = &mut shares[face.0 as usize];
            *volume += a.dot(across) / 6.0;
            *area += across.length() / 2.0;
        }
        shares
    }

    /// The lowest and the highest corner of the box the triangles fit in.
    pub fn bounds(&self) -> Option<(DVec3, DVec3)> {
        let first = self.triangles.first()?[0];
        Some(
            self.triangles
                .iter()
                .flatten()
                .fold((first, first), |(low, high), corner| {
                    (low.min(*corner), high.max(*corner))
                }),
        )
    }
}

/// What of a triangle lies on `normal · p ≤ offset`, cut into triangles
/// turned as it is.
fn clipped(corners: [DVec3; 3], normal: DVec3, offset: f64) -> Vec<[DVec3; 3]> {
    let mut kept = Vec::with_capacity(4);
    for index in 0..3 {
        let (from, to) = (corners[index], corners[(index + 1) % 3]);
        let (here, there) = (from.dot(normal) - offset, to.dot(normal) - offset);
        if here <= 0.0 {
            kept.push(from);
        }
        if (here < 0.0 && there > 0.0) || (here > 0.0 && there < 0.0) {
            kept.push(from + (to - from) * (here / (here - there)));
        }
    }
    (1..kept.len().saturating_sub(1))
        .map(|index| [kept[0], kept[index], kept[index + 1]])
        .collect()
}

/// Where a ray crosses a triangle, as a distance along the ray.
///
/// Möller–Trumbore: it solves for the barycentric coordinates directly, so the
/// test that the crossing lies inside the triangle falls out of the same
/// arithmetic instead of needing a second step.
fn ray_triangle(origin: DVec3, direction: DVec3, [a, b, c]: [DVec3; 3]) -> Option<f64> {
    let (edge_1, edge_2) = (b - a, c - a);
    let across = direction.cross(edge_2);
    let determinant = edge_1.dot(across);
    if determinant.abs() < 1e-9 {
        return None;
    }

    let inverse = 1.0 / determinant;
    let to_corner = origin - a;
    let u = to_corner.dot(across) * inverse;
    if !(-1e-5..=1.0 + 1e-5).contains(&u) {
        return None;
    }

    let along = to_corner.cross(edge_1);
    let v = direction.dot(along) * inverse;
    if v < -1e-5 || u + v > 1.0 + 1e-5 {
        return None;
    }

    let distance = edge_2.dot(along) * inverse;
    (distance > 1e-5).then_some(distance)
}
