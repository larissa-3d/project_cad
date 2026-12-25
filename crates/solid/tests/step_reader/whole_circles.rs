//! A file whose whole circles start, and close, at another of their points: the
//! corner STEP gives a closed edge stands anywhere on it, and says nothing of
//! the solid.

use std::collections::BTreeMap;

use glam::DVec3;

use super::geometry::{at, number_of, reference};
use super::text::parse;

/// `text` with the corner of each edge that runs once round a circle at the
/// point of that circle furthest along `way`.
pub fn closing_towards(text: &str, way: DVec3) -> String {
    let moved = corners_moved(text, way).expect("a file of whole circles");
    assert!(!moved.is_empty(), "no edge of the file is a whole circle");
    let lines: Vec<String> = (text.lines())
        .map(|line| {
            let number = line.split_once('=').map(|(number, _)| number);
            match number.and_then(|number| moved.get(number)) {
                Some([x, y, z]) => {
                    let number = number.unwrap_or_default();
                    format!("{number}=CARTESIAN_POINT('',({x:?},{y:?},{z:?}));")
                }
                None => line.to_owned(),
            }
        })
        .collect();
    lines.join("\n") + "\n"
}

/// Where the point of each such corner goes, by the number it is written at.
fn corners_moved(text: &str, way: DVec3) -> Result<BTreeMap<String, [f64; 3]>, String> {
    let exchange = parse(text)?;
    let mut moved = BTreeMap::new();
    for &edge in exchange.instances.keys() {
        let Ok(record) = exchange.simple(edge, &["EDGE_CURVE"]) else {
            continue;
        };
        let start = reference(at(record, 1)?)?;
        let curve = reference(at(record, 3)?)?;
        let Ok(circle) = exchange.simple(curve, &["CIRCLE"]) else {
            continue;
        };
        if start != reference(at(record, 2)?)? {
            continue;
        }
        let seat = exchange.placement(reference(at(circle, 1)?)?)?;
        let radius = number_of(at(circle, 2)?)?;
        let level = way - seat.z * way.dot(seat.z);
        let corner = seat.origin + level.normalize() * radius;
        let point = reference(at(exchange.simple(start, &["VERTEX_POINT"])?, 1)?)?;
        moved.insert(format!("#{point}"), corner.to_array());
    }
    Ok(moved)
}
