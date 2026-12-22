use std::cmp::Ordering;
use std::collections::HashMap;

use glam::DVec3;

/// Whether every edge of `triangles` is run by as many of them one way as the
/// other, the corners compared exactly.
pub(crate) fn closed(triangles: &[[DVec3; 3]]) -> bool {
    let mut runs: HashMap<[[u64; 3]; 2], i64> = HashMap::new();
    for triangle in triangles {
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
