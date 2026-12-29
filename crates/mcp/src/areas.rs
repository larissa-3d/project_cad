//! The closed areas of a sketch, each named by a place inside it.

use glam::DVec2;
use larissa_part::PartDocument;
use larissa_sketch::{Area, Region, area_under};

use crate::names;
use crate::place::Spot;
use crate::refusal::Refusal;

/// A place inside an area: the middle of its largest triangle, the hollows of
/// the area left out.
pub(crate) fn inside(region: &Region) -> Option<DVec2> {
    region
        .face_triangles()
        .into_iter()
        .max_by(|one, other| triangle_size(one).total_cmp(&triangle_size(other)))
        .map(|[a, b, c]| (a + b + c) / 3.0)
        .filter(|place| region.contains(*place))
}

fn triangle_size([a, b, c]: &[DVec2; 3]) -> f64 {
    (*b - *a).perp_dot(*c - *a).abs()
}

/// The areas a step of matter is asked to stand on, as a click in each names
/// them; the only one there is when the model named none.
pub(crate) fn asked(
    document: &PartDocument,
    sketch: usize,
    places: Option<&[Spot]>,
) -> Result<Vec<Area>, Refusal> {
    let regions = document.sketches()[sketch].regions();
    let within = match places {
        None => vec![the_only_one(document, sketch, &regions)?],
        Some([]) => return Err(Refusal::NothingNamed),
        Some(places) => each_apart(document, &regions, places)?,
    };
    Ok(document.areas_at(sketch, &within))
}

fn the_only_one(
    document: &PartDocument,
    sketch: usize,
    regions: &[Region],
) -> Result<DVec2, Refusal> {
    let none = || Refusal::NoAreaAtAll(names::sketch_number(document, sketch));
    match regions {
        [] => Err(none()),
        [region] => inside(region).ok_or_else(none),
        several => Err(Refusal::SeveralAreas(several.len())),
    }
}

/// The places in the units of the drawing, once each is known to be in an area
/// no other is in.
fn each_apart(
    document: &PartDocument,
    regions: &[Region],
    places: &[Spot],
) -> Result<Vec<DVec2>, Refusal> {
    let mut taken: Vec<usize> = Vec::with_capacity(places.len());
    let mut within = Vec::with_capacity(places.len());
    for spot in places {
        let place = spot.in_units(document)?;
        let rank = area_under(regions, place).ok_or(Refusal::NoAreaThere(*spot))?;
        if taken.contains(&rank) {
            return Err(Refusal::AreaTwice(*spot));
        }
        taken.push(rank);
        within.push(place);
    }
    Ok(within)
}
