//! The triangles an exact body is drawn with, each knowing the face it was cut
//! from: what the view draws, lights and picks in, and what is left of the
//! body behind a plane where the kernel declines to cut it there; or the
//! triangles a mesh file holds, with no exact body behind them.

pub(super) mod corner_normals;

use std::cmp::Ordering;
use std::collections::HashMap;

use glam::DVec3;

use super::FaceHit;
use crate::brep::{self, FaceId, Scale};
use corner_normals::CornerNormals;

/// How far the triangles may stand from the exact surfaces, as a share of the
/// body's reach.
///
/// The flats cut every circle into 48 steps whatever its size, which stands
/// a chord 0.21 % of the radius inside it. A fifth of a thousandth of the
/// reach cuts a circle a tenth as wide as the part into 52 steps and one as
/// wide as the part into 160: no circle of a tenth of the part or more is
/// drawn coarser than the flats drew it; a smaller one, which the view shows
/// small, may be. The eighteen cases of `a_bored_cylinder_on_two_kernels`
/// are drawn this fine closed and uncrossed, each in a millisecond or two.
pub(super) const DRAWN: f64 = 2e-4;

/// How far the triangles of `body` may stand from its exact surfaces.
pub(super) fn tolerance(body: &brep::Body) -> f64 {
    DRAWN * reach(body)
}

/// How far `body` itself reaches from the origin, as [`Scale`] reads a reach,
/// and never further than its scale's: what its triangles' tolerance is a
/// share of. The scale of a body cut by a tool wider than itself carries the
/// tool's reach, so that a later operation never decides finer than that
/// cut did (#824); the tool is gone, and the part is drawn at its own size.
fn reach(body: &brep::Body) -> f64 {
    let scale = body.scale().reach();
    body.bounds().map_or(scale, |(low, high)| {
        let own = Scale::of(low.abs().max(high.abs()).max_element());
        own.reach().min(scale)
    })
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Drawn {
    pub triangles: Vec<[DVec3; 3]>,
    faces: Vec<FaceId>,
    whole: bool,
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
            normals: CornerNormals::default(),
        }
    }

    /// Triangles with no exact body behind them, each a face of its own.
    pub fn of_triangles(triangles: Vec<[DVec3; 3]>) -> Drawn {
        Drawn {
            faces: (0..triangles.len() as u32).map(FaceId).collect(),
            triangles,
            whole: false,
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
        let face = body.face(id);
        let surface = body.surface(face.surface);
        let normal = surface.normal(surface.parameters(origin + direction * distance));
        Some(FaceHit {
            distance,
            face: *face.numbers.first()? as usize,
            normal: if face.flipped { -normal } else { normal },
        })
    }

    pub fn of_face<'a>(
        &'a self,
        body: &'a brep::Body,
        number: usize,
    ) -> impl Iterator<Item = [DVec3; 3]> + 'a {
        self.triangles
            .iter()
            .zip(&self.faces)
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
            normals: CornerNormals::default(),
        }
    }

    /// Whether every edge is run by as many triangles one way as the other,
    /// the corners compared exactly.
    pub fn is_closed(&self) -> bool {
        let mut runs: HashMap<[[u64; 3]; 2], i64> = HashMap::new();
        for triangle in &self.triangles {
            // Adding zero turns -0 into 0, which a clear text file may write for the same place.
            let corners = triangle.map(|corner| (corner + 0.0).to_array().map(f64::to_bits));
            for side in 0..3 {
                let (from, to) = (corners[side], corners[(side + 1) % 3]);
                match from.cmp(&to) {
                    Ordering::Less => *runs.entry([from, to]).or_default() += 1,
                    Ordering::Greater => *runs.entry([to, from]).or_default() -= 1,
                    Ordering::Equal => {}
                }
            }
        }
        runs.values().all(|&run| run == 0)
    }

    /// The volume the triangles enclose, from the signed volumes of the
    /// tetrahedra they make with the origin.
    pub fn volume(&self) -> f64 {
        self.triangles
            .iter()
            .map(|[a, b, c]| a.dot(b.cross(*c)) / 6.0)
            .sum()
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
