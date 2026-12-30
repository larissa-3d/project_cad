//! The areas of a drawing, their order and their names, held to what they were
//! before #1458: the steps of a part name an area by its curves, and the tree
//! numbers it by its rank.
//!
//! Closes #1458.
//! - the areas and their order are the same as before —
//!   `the_areas_and_the_crossings_of_random_drawings_are_what_they_were`; that
//!   they are walked once, and never kept for another drawing, is held in
//!   `crates/sketch/src/regions/tests/kept.rs`
//!
//! Each drawing is one of the campaign's, laid whole. Lengths are compared
//! within a tolerance, for two machines do not round a sine the same way; what
//! an area is called, how deep it lies, how many holes it has and its rank are
//! compared exactly.

// The drawings and their laying are the campaign's; this file only reads them.
#[allow(dead_code, unused_imports)]
mod random_sketches;

use glam::DVec2;
use larissa_sketch::{CurveId, Outline, Region, Sketch};
use random_sketches::{drawn, laid};

/// Of a length, or of the unit for one shorter: the fixture is written to a
/// tenth of it.
const SAME: f64 = 1e-6;

/// What the drawings gave before: the seed on a line, then an area a line in
/// their order — `depth holes borders measure x y`, the last three its measure
/// and the middle of its matter — then the crossings in theirs.
const BEFORE: &str = include_str!("fixtures/areas_found_before_1458.txt");

fn name(curve: &CurveId) -> String {
    match curve {
        CurveId::Segment(id) => format!("s{}", id.0),
        CurveId::Arc(id) => format!("a{}", id.0),
        CurveId::Circle(id) => format!("c{}", id.0),
        CurveId::Ellipse(id) => format!("e{}", id.0),
        CurveId::Corner(id) => format!("k{}", id.0),
    }
}

/// The measure of a loop, its side told by the sign, and the middle of its
/// matter: neither says at which point the loop begins.
fn measured(outline: &Outline) -> [f64; 3] {
    let points = &outline.points;
    let (mut twice, mut middle) = (0.0, DVec2::ZERO);
    for (rank, from) in points.iter().enumerate() {
        let (a, b) = (
            *from - points[0],
            points[(rank + 1) % points.len()] - points[0],
        );
        let wedge = a.perp_dot(b);
        twice += wedge;
        middle += (a + b) * wedge;
    }
    let middle = points[0] + middle / (3.0 * twice);
    [twice / 2.0, middle.x, middle.y]
}

fn said(region: &Region) -> (String, Vec<f64>) {
    let borders: Vec<String> = (region.bounds().iter())
        .map(|border| border.iter().map(name).collect::<Vec<_>>().join("+"))
        .collect();
    (
        format!(
            "{} {} {}",
            region.depth,
            region.holes.len(),
            borders.join(",")
        ),
        measured(&region.outline).to_vec(),
    )
}

/// Each area in its order, then the crossings in theirs.
fn read(sketch: &Sketch) -> Vec<(String, Vec<f64>)> {
    (sketch.regions().iter().map(said))
        .chain([(
            "crossings".to_string(),
            (sketch.crossings().iter())
                .flat_map(|place| place.to_array())
                .collect(),
        )])
        .collect()
}

/// A line of `BEFORE`: the words that say, then the lengths.
fn written(line: &str) -> (String, Vec<f64>) {
    let words: Vec<&str> = line.split(' ').collect();
    let saying = if words[0] == "crossings" { 1 } else { 3 };
    (
        words[..saying].join(" "),
        (words[saying..].iter())
            .map(|length| length.parse().expect("a length"))
            .collect(),
    )
}

#[test]
fn the_areas_and_the_crossings_of_random_drawings_are_what_they_were() {
    let mut otherwise = Vec::new();
    let drawings: Vec<&str> = BEFORE.split("seed ").skip(1).collect();
    for drawing in &drawings {
        let mut lines = drawing.lines();
        let seed: u64 = (lines.next().expect("a seed")).parse().expect("a seed");
        let before: Vec<(String, Vec<f64>)> = lines.map(written).collect();
        let now = read(&laid(&drawn(seed)));
        let same = before.len() == now.len()
            && before.iter().zip(&now).all(|(was, is)| {
                was.0 == is.0
                    && was.1.len() == is.1.len()
                    && (was.1.iter().zip(&is.1))
                        .all(|(was, is)| (was - is).abs() <= SAME * was.abs().max(1.0))
            });
        if !same {
            otherwise.push(format!("seed {seed}:\n{before:?}\nis now\n{now:?}"));
        }
    }
    assert_eq!(drawings.len(), 80, "the drawings held");
    assert!(otherwise.is_empty(), "{}", otherwise.join("\n\n"));
}
