//! A drawing cut behind a plane and filled there: what closes a section where
//! the kernel does not cut a free form.

use glam::{DVec2, DVec3};

use super::Drawn;
use super::corner_normals::{CornerNormals, Points};
use crate::brep::{self, FaceId};

/// The flat that fills a cut. It is no face of the body: its number is past
/// all of the body's, and answers to a ray alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::body) struct Cap {
    pub number: usize,
    pub normal: DVec3,
}

impl Drawn {
    /// The cap a triangle is a piece of; none for one on a face of the body.
    /// Caps are counted down from the last id, which no body reaches.
    pub(super) fn cap(&self, id: FaceId) -> Option<&Cap> {
        self.caps.get((u32::MAX - id.0) as usize)
    }

    /// The triangles clipped to `normal · p ≤ offset`, a corner within `eps` of
    /// the plane being on it, and the cut filled by a cap numbered from `end`
    /// on. Left open where its outline bounds no region, and as it was where
    /// nothing of it stands in front.
    ///
    /// Both triangles along a side cut it at one place, to the bit, for its
    /// ends are taken in one order: the outline is made of those very places.
    pub fn filled_behind(&self, normal: DVec3, offset: f64, eps: f64, end: usize) -> Drawn {
        let off = |at: DVec3| {
            let off = at.dot(normal) - offset;
            if off.abs() <= eps { 0.0 } else { off }
        };
        if (self.triangles.iter().flatten()).all(|&corner| off(corner) <= 0.0) {
            return self.clone();
        }
        let mut left = Drawn {
            triangles: Vec::new(),
            faces: Vec::new(),
            whole: false,
            cutting: self.cutting,
            caps: self.caps.clone(),
            normals: CornerNormals::default(),
        };
        for (triangle, &id) in self.triangles.iter().zip(&self.faces) {
            // One lying on the plane bounds what is behind when it faces the
            // front, and stays its face's; the other way, it bounds what is
            // taken away.
            let on_the_plane = triangle.iter().all(|&corner| off(corner) == 0.0);
            let bounds_behind = on_the_plane && facing(triangle).dot(normal) > 0.0;
            if !bounds_behind && triangle.iter().all(|&corner| off(corner) >= 0.0) {
                continue;
            }
            let kept = kept(triangle, off);
            for index in 1..kept.len() - 1 {
                left.triangles.push([kept[0], kept[index], kept[index + 1]]);
                left.faces.push(id);
            }
        }
        left.weld(eps, |corner| off(corner) == 0.0);
        let on_the_plane = (left.triangles.iter())
            .flat_map(|&[a, b, c]| [[a, b], [b, c], [c, a]])
            .filter(|side| side.iter().all(|&end| off(end) == 0.0))
            .collect();
        if let Some(filling) = filling(on_the_plane, normal) {
            let id = FaceId(u32::MAX - left.caps.len() as u32);
            let number = end + left.caps.len();
            left.caps.push(Cap { number, normal });
            left.faces.extend(filling.iter().map(|_| id));
            left.triangles.extend(filling);
        }
        left
    }

    /// Puts the corners `on` the plane within `eps` of each other at one place: a
    /// needle is cut twice a few ulps apart, and its two cuts may lie along the
    /// outline in the wrong order, which then crosses itself.
    fn weld(&mut self, eps: f64, on: impl Fn(DVec3) -> bool) {
        let mut corners: Vec<DVec3> = self.triangles.iter().flatten().copied().collect();
        corners.retain(|&corner| on(corner));
        in_order(&mut corners);
        let mut points = Points::new(eps);
        let welded: Vec<usize> = (corners.iter())
            .map(|&corner| points.one(0, corner))
            .collect();
        for corner in self.triangles.iter_mut().flatten() {
            if on(*corner) {
                *corner = points.at[welded[rank(&corners, *corner)]];
            }
        }
    }
}

fn facing([a, b, c]: &[DVec3; 3]) -> DVec3 {
    (b - a).cross(c - a)
}

fn in_order(corners: &mut Vec<DVec3>) {
    corners.sort_by_key(|&corner| brep::place(corner));
    corners.dedup();
}

/// Where `corner` stands among `corners`, which are in order and hold it.
fn rank(corners: &[DVec3], corner: DVec3) -> usize {
    corners.partition_point(|&other| brep::place(other) < brep::place(corner))
}

/// The corners of what of a triangle is behind the plane, turned as it is.
fn kept(triangle: &[DVec3; 3], off: impl Fn(DVec3) -> f64) -> Vec<DVec3> {
    let mut kept = Vec::with_capacity(4);
    for index in 0..3 {
        let (from, to) = (triangle[index], triangle[(index + 1) % 3]);
        if off(from) <= 0.0 {
            kept.push(from);
        }
        if off(from) * off(to) < 0.0 {
            let (low, high) = if brep::place(from) < brep::place(to) {
                (from, to)
            } else {
                (to, from)
            };
            kept.push(low + (high - low) * (off(low) / (off(low) - off(high))));
        }
    }
    kept
}

/// The triangles that close what is left open along `sides`, facing `normal`;
/// none where those sides are met already, or bound no region.
fn filling(sides: Vec<[DVec3; 2]>, normal: DVec3) -> Option<Vec<[DVec3; 3]>> {
    let missing = brep::unmet(sides.into_iter());
    let mut corners: Vec<DVec3> = missing.iter().flatten().copied().collect();
    in_order(&mut corners);
    let segments: Vec<[usize; 2]> = (missing.iter())
        .map(|side| side.map(|end| rank(&corners, end)))
        .collect();
    let u = normal.any_orthonormal_vector();
    let v = normal.cross(u);
    let flat: Vec<DVec2> = (corners.iter())
        .map(|corner| DVec2::new(corner.dot(u), corner.dot(v)))
        .collect();
    let filling = brep::region(&flat, &segments).filter(|filling| !filling.is_empty())?;
    let placed = |triangle: [usize; 3]| triangle.map(|corner| corners[corner]);
    Some(filling.into_iter().map(placed).collect())
}
