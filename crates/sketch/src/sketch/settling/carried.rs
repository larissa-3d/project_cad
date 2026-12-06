//! What comes with a curve brought across to brush a trait.

use super::super::{Element, PointId, Sketch};

impl Sketch {
    /// The curve's own points and every point joined to them, by a trait or by
    /// a curve — an arc's end brings its centre and its other end, a centre
    /// its curve — so that a length, an angle or a radius tied to the curve
    /// comes with it. Never through the origin; and when that takes in the
    /// trait it comes to or anything fixed, the curve comes alone.
    pub(super) fn carried_with(
        &self,
        curve: &[PointId],
        side: &[PointId],
        pinned: &[bool],
    ) -> Vec<PointId> {
        let groups = self.groups_joined(false);
        let wholes: Vec<Vec<PointId>> = self
            .live_arcs()
            .map(|(arc, _)| Element::Arc(arc))
            .chain(
                self.live_circles()
                    .map(|(circle, _)| Element::Circle(circle)),
            )
            .chain(
                self.live_ellipses()
                    .map(|(ellipse, _)| Element::Ellipse(ellipse)),
            )
            .map(|element| self.points_it_leans_on(element))
            .collect();
        let mut carried: Vec<usize> = curve.iter().map(|point| groups[point.0]).collect();
        loop {
            let grown: Vec<usize> = wholes
                .iter()
                .filter(|whole| whole.iter().any(|point| carried.contains(&groups[point.0])))
                .flatten()
                .map(|point| groups[point.0])
                .filter(|group| !carried.contains(group))
                .collect();
            if grown.is_empty() {
                break;
            }
            carried.extend(grown);
        }
        let tied: Vec<PointId> = self
            .live_points()
            .map(|(point, _)| point)
            .filter(|point| carried.contains(&groups[point.0]))
            .collect();
        let held = tied.iter().any(|point| {
            side.contains(point) || pinned[point.0] || self.is_held(Element::Point(*point))
        });
        match held {
            true => curve.to_vec(),
            false => tied,
        }
    }
}
