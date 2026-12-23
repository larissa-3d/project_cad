//! A torus the file writes a hair off the circles that bound its face, built
//! again from those circles. Another program fits the torus of a rounded edge
//! more loosely than its edges: a few hundred of the kernel's tolerances off
//! them, yet within the distance the file declares two points one under. The
//! circle its tube was drawn as is then no meridian of it, and no trace of the
//! face closes.

use glam::{DVec2, DVec3};

use crate::brep::{Circle, Curve, Listing, Surface, Torus};

/// How many stretches of one length an edge is sampled over.
const STRETCHES: u32 = 8;

/// Each torus an edge of its face stands off by more than `eps`, the
/// tolerance of the body, built again from the circles bounding that face
/// where every edge of it then lies on it within `eps` and no point of it is
/// moved further than `uncertainty`; left as the file writes it where not.
pub(super) fn refitted(listing: &mut Listing, uncertainty: f64, eps: f64) {
    for face in &mut listing.faces {
        let Surface::Torus(torus) = face.surface else {
            continue;
        };
        let edges = || (face.loops.iter().flatten()).map(|&(rank, _)| &listing.edges[rank]);
        let points: Vec<DVec3> = edges()
            .flat_map(|edge| {
                let step = (edge.to - edge.from) / f64::from(STRETCHES);
                (0..=STRETCHES).map(move |place| {
                    let at = edge.from + step * f64::from(place);
                    edge.curve.point(at)
                })
            })
            .collect();
        let holds =
            |torus: &Torus| (points.iter()).all(|&point| torus.distance(point).abs() <= eps);
        if holds(&torus) {
            continue;
        }
        let circles: Vec<Circle> = edges()
            .filter_map(|edge| match edge.curve {
                Curve::Circle(circle) => Some(circle),
                _ => None,
            })
            .collect();
        if let Some(fitted) = through(&torus, &circles)
            && holds(&fitted)
            && moved(&torus, &fitted) <= uncertainty
        {
            face.surface = Surface::Torus(fitted);
        }
    }
}

/// The torus along the axis of `torus` that `circles` bound a face of: its
/// tube the first of them round it, its axis through the centre of one about
/// that axis, or where the planes of two round the tube cross. None where no
/// circle runs round the tube, or nothing tells where the axis stands.
fn through(torus: &Torus, circles: &[Circle]) -> Option<Torus> {
    let axis = torus.axis;
    let (round_the_tube, about_the_axis): (Vec<&Circle>, Vec<&Circle>) =
        (circles.iter()).partition(|circle| circle.axis.dot(axis).abs() < 0.5);
    let tube = round_the_tube.first()?;
    let foot = match about_the_axis.first() {
        Some(circle) => circle.center,
        None => (round_the_tube.iter()).find_map(|other| crossing(axis, tube, other))?,
    };
    let from = tube.center - foot;
    let h = from.dot(axis);
    let center = DVec2::new(h, (from - axis * h).length().copysign(torus.center.y));
    let crest = center + DVec2::new(0.0, tube.radius);
    Some(Torus::through(foot, axis, center, tube.radius, crest))
}

/// The point on the plane through the origin square to `axis` where the planes
/// of two circles round a tube about it cross: none where they are one plane,
/// or nearly.
fn crossing(axis: DVec3, one: &Circle, other: &Circle) -> Option<DVec3> {
    let turn = one.axis.cross(other.axis).dot(axis);
    let [near, far] = [one, other].map(|circle| circle.axis.dot(circle.center));
    (turn.abs() > 1e-3).then(|| (other.axis.cross(axis) * near + axis.cross(one.axis) * far) / turn)
}

/// No less than how far any point of one of two tori about one direction
/// stands from the other.
fn moved(from: &Torus, to: &Torus) -> f64 {
    from.origin.distance(to.origin)
        + from.center.distance(to.center)
        + (from.radius - to.radius).abs()
}
