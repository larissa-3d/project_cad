//! Whether triangles close, held on a box and on what can be done to it: a
//! triangle taken away, a triangle turned over, a corner one bit off, and a
//! corner written as negative zero.

use super::super::closed;
use crate::soundness::tests::unit_cube;

#[test]
fn a_box_is_closed() {
    assert!(closed(&unit_cube()));
}

#[test]
fn a_box_missing_a_triangle_is_not_closed() {
    let mut open = unit_cube();
    open.pop();
    assert!(!closed(&open));
}

#[test]
fn a_box_with_a_triangle_turned_over_is_not_closed() {
    let mut turned = unit_cube();
    turned[0].swap(1, 2);
    assert!(!closed(&turned));
}

#[test]
fn a_box_with_a_corner_one_bit_away_in_one_triangle_is_not_closed() {
    let mut moved = unit_cube();
    let corner = &mut moved[0][0];
    corner.x = f64::from_bits(corner.x.to_bits() + 1);
    assert!(!closed(&moved));
}

#[test]
fn a_corner_written_as_negative_zero_is_the_corner_written_as_zero() {
    let mut written = unit_cube();
    written[0] = written[0].map(|corner| corner.to_array().map(negative_where_zero).into());
    assert!(
        written[0]
            .iter()
            .any(|corner| corner.to_array().iter().any(|axis| axis.is_sign_negative())),
        "one triangle does write a negative zero, where its neighbours write a zero",
    );
    assert!(closed(&written));
}

fn negative_where_zero(axis: f64) -> f64 {
    if axis == 0.0 { -0.0 } else { axis }
}
