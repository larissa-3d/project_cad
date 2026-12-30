//! How a chart of another surface than a sphere reads the triangles the
//! refinement cuts on it (#624), which a sphere's reads exactly from its
//! centre: whether one sags, whether a side is cut the other way, and the
//! area one covers, which the budget is read from.

use glam::{DVec2, DVec3};

/// The measures a chart of another surface than a sphere reads a triangle
/// of `corners` among `points` of the chart, standing for `places`, by.
pub(in crate::brep::tessellation::outline) trait Measured {
    /// Whether the triangle, `bounded` its sides on the boundary, faces the
    /// inside of the surface where none is, or stands further from it than
    /// `tolerance` and than the chord of any of those sides.
    fn sags(
        &self,
        corners: [usize; 3],
        bounded: &[[usize; 2]],
        read: (&[DVec2], &[DVec3]),
        tolerance: f64,
    ) -> bool;

    /// Whether `point` stands where the triangle's first side is cut the
    /// other way.
    fn beyond(&self, corners: [usize; 3], point: usize, points: &[DVec2]) -> bool;

    /// The area the triangle covers, never less than on the surface.
    fn area(&self, corners: [usize; 3], points: &[DVec2]) -> f64;

    /// How long a side is, the longest of a triangle being cut: across space.
    fn length(&self, [one, other]: [usize; 2], (_, places): (&[DVec2], &[DVec3])) -> f64 {
        places[one].distance(places[other])
    }
}
