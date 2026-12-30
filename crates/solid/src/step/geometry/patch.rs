//! A free-form surface, written as the file it came from wrote it.

use crate::brep::{SplineSurface, WrittenSurface};
use crate::step::instances::{Instances, real};

/// One record, or, where the poles are weighed, a complex instance: no record
/// holds both the knots and the weights.
pub fn written(instances: &mut Instances, patch: &SplineSurface) -> usize {
    let WrittenSurface {
        degrees: [along, across],
        counts,
        poles,
        weights,
        knots,
    } = patch.written();
    let row = counts[1];
    let poles: Vec<String> = (poles.iter())
        .map(|&pole| format!("#{}", instances.point(pole)))
        .collect();
    let poles = format!("{along},{across},{}", rows(&poles, row));
    let form = ".UNSPECIFIED.,.F.,.F.,.F.";
    let knots = format!(
        "{},{},.UNSPECIFIED.",
        knots.each_ref().map(|way| times(way)).join(","),
        knots.each_ref().map(|way| places(way)).join(",")
    );
    instances.add(match weights {
        None => format!("B_SPLINE_SURFACE_WITH_KNOTS('',{poles},{form},{knots})"),
        Some(weights) => {
            let weights: Vec<String> = weights.iter().copied().map(real).collect();
            format!(
                "(BOUNDED_SURFACE()B_SPLINE_SURFACE({poles},{form})\
                 B_SPLINE_SURFACE_WITH_KNOTS({knots})GEOMETRIC_REPRESENTATION_ITEM()\
                 RATIONAL_B_SPLINE_SURFACE({})REPRESENTATION_ITEM('')SURFACE())",
                rows(&weights, row)
            )
        }
    })
}

fn rows(values: &[String], row: usize) -> String {
    let rows: Vec<String> = values.chunks(row).map(listed).collect();
    listed(&rows)
}

fn times(knots: &[(f64, usize)]) -> String {
    let times: Vec<String> = knots.iter().map(|(_, times)| times.to_string()).collect();
    listed(&times)
}

fn places(knots: &[(f64, usize)]) -> String {
    let places: Vec<String> = knots.iter().map(|&(at, _)| real(at)).collect();
    listed(&places)
}

fn listed(values: &[String]) -> String {
    format!("({})", values.join(","))
}
