//! What a B-spline's curve and its surface write alike: counts, and knots each
//! with how many times it counts.

use super::text::Value;

/// Whether a number read is a whole count from `least` to `most`: checked
/// before it is cast, which would saturate a number past any count and
/// overflow what is added to it.
pub(super) fn counts(number: f64, least: usize, most: usize) -> bool {
    number.fract() == 0.0 && number >= least as f64 && number <= most as f64
}

/// Each knot with how many times it counts, `total` of them in all: none where
/// they are anything else.
pub(super) fn knots(
    multiplicities: &[Value],
    values: &[Value],
    total: usize,
) -> Option<Vec<(f64, usize)>> {
    let mut left = total;
    let mut knots = Vec::new();
    for (multiplicity, value) in multiplicities.iter().zip(values) {
        let (Value::Number(multiplicity), Value::Number(value)) = (multiplicity, value) else {
            return None;
        };
        if !counts(*multiplicity, 1, left) {
            return None;
        }
        left -= *multiplicity as usize;
        knots.push((*value, *multiplicity as usize));
    }
    (left == 0 && multiplicities.len() == values.len()).then_some(knots)
}
