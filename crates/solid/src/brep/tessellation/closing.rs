use std::cmp::Ordering;
use std::collections::HashMap;

use glam::DVec3;

/// Where a point is, compared exactly.
pub(crate) fn place(at: DVec3) -> [u64; 3] {
    // Adding zero turns -0 into 0, which a clear text file may write for the same place.
    (at + 0.0).to_array().map(f64::to_bits)
}

/// Whether every edge of `triangles` is run by as many of them one way as the
/// other, the corners compared exactly.
pub(crate) fn closed(triangles: &[[DVec3; 3]]) -> bool {
    let sides = (triangles.iter()).flat_map(|&[a, b, c]| [[a, b], [b, c], [c, a]]);
    runs(sides).values().all(|&run| run == 0)
}

/// What `sides` lack to be run as many times one way as the other, in an order
/// that hangs on where they are alone.
pub(crate) fn unmet(sides: impl Iterator<Item = [DVec3; 2]>) -> Vec<[DVec3; 2]> {
    let mut runs: Vec<_> = runs(sides).into_iter().collect();
    runs.sort_unstable();
    (runs.into_iter())
        .flat_map(|(ends, run)| {
            let [low, high] = ends.map(|end| DVec3::from_array(end.map(f64::from_bits)));
            let lacking = if run > 0 { [high, low] } else { [low, high] };
            std::iter::repeat_n(lacking, run.unsigned_abs() as usize)
        })
        .collect()
}

/// How many more times each side is run from its lower end than from its
/// higher one.
fn runs(sides: impl Iterator<Item = [DVec3; 2]>) -> HashMap<[[u64; 3]; 2], i64> {
    let mut runs = HashMap::new();
    for side in sides {
        let [from, to] = side.map(place);
        match from.cmp(&to) {
            Ordering::Less => *runs.entry([from, to]).or_default() += 1,
            Ordering::Greater => *runs.entry([to, from]).or_default() -= 1,
            Ordering::Equal => {}
        }
    }
    runs
}
