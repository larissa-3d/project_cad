//! The places of a piece a shadow is drawn through, and the polynomial through
//! them.

use std::f64::consts::PI;
use std::sync::LazyLock;

use crate::brep::knots::Net;
use crate::brep::trace::PLACES;

/// The poles of a shadow, from its values at [`share`] of each rank.
pub(super) static POLES: LazyLock<[[f64; PLACES]; PLACES]> = LazyLock::new(poles);

/// Where the place of this `rank` among `count` stands, closer together
/// towards the two ends: a polynomial through them swings no wider between two
/// than it has to.
pub(super) fn share(rank: usize, count: usize) -> f64 {
    match rank {
        0 => 0.0,
        _ if rank + 1 == count => 1.0,
        _ => (1.0 - (PI * rank as f64 / (count - 1) as f64).cos()) / 2.0,
    }
}

/// The matrix that gives the poles of a polynomial from its values at the
/// places it is held at: that of the values over the poles, turned round by
/// elimination.
fn poles() -> [[f64; PLACES]; PLACES] {
    let mut rows: [[f64; 2 * PLACES]; PLACES] = std::array::from_fn(|rank| {
        let at = share(rank, PLACES);
        std::array::from_fn(|column| {
            if column >= PLACES {
                return f64::from(u8::from(column - PLACES == rank));
            }
            let mut one = Net {
                counts: [PLACES, 1],
                poles: vec![0.0; PLACES],
            };
            one.poles[column] = 1.0;
            one.at([at, 0.0])
        })
    });
    for pivot in 0..PLACES {
        let best = (pivot..PLACES)
            .max_by(|&one, &other| rows[one][pivot].abs().total_cmp(&rows[other][pivot].abs()))
            .unwrap_or(pivot);
        rows.swap(pivot, best);
        let scale = rows[pivot][pivot];
        rows[pivot].iter_mut().for_each(|value| *value /= scale);
        let row = rows[pivot];
        for (rank, other) in rows.iter_mut().enumerate() {
            if rank != pivot {
                let share = other[pivot];
                (other.iter_mut().zip(row)).for_each(|(value, taken)| *value -= taken * share);
            }
        }
    }
    rows.map(|row| std::array::from_fn(|column| row[PLACES + column]))
}
