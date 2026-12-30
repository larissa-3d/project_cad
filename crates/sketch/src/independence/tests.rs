//! What sketch · independence.rs is held to.
//!
//! Closes #1453.
//! - the products summed for a settle, for the settled points and for the
//!   freedoms grow at most 5 times from 20 separate rectangles to 40 —
//!   `the_settled_points_cost_no_more_than_the_square_of_the_sketch`,
//!   `the_freedoms_cost_no_more_than_the_square_of_the_sketch`,
//!   `a_value_settled_costs_no_more_than_the_square_of_the_sketch`,
//!   `a_drag_settled_costs_no_more_than_the_square_of_the_sketch`
//!
//! What is counted, by `counting::read`, is every column of a row gone through
//! in `independence.rs` and in `solver/orientation.rs`, a row being as wide as
//! the sketch or the columns kept of one: a column multiplied, summed,
//! subtracted or divided is one, and so is a column looked at only to learn
//! that it holds nought. A projection and what it takes away are two. A row
//! copied or cleared is not counted, nor are the solver's sweeps, which are not
//! of this issue.
//!
//! A loop written there without its count would hide work. Two tests stand
//! against it: `what_multiplies_a_row_counts_it` reads the two files, and asks
//! of each function as many counts as it has sums; and
//! `the_products_that_cannot_be_done_without_are_counted` holds the count, over
//! one long outline, above the products no way of working can leave out. Neither
//! sees a loop that only looks at columns, nor one laid in a third file beside
//! work that is still counted: those are for the reader of the change.

use super::*;

use glam::DVec2;

use crate::constraints::{Constraint, DimensionTarget};
use crate::plane::WorkPlane;
use crate::sketch::{PointId, Sketch};

const POINTS: usize = 2;
const UNKNOWNS: usize = POINTS * 2;

fn saying(gradient: [f64; UNKNOWNS]) -> Equation {
    let mut equation = Equation::new(UNKNOWNS);
    for (point, slopes) in gradient.chunks(2).enumerate() {
        equation.add(PointId(point), DVec2::from_slice(slopes));
    }
    equation
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn loose() -> [bool; 2] {
    [false, false]
}

#[test]
fn a_row_the_basis_already_covers_leaves_nothing_behind() {
    let basis = [saying([1.0, 0.0, 0.0, 0.0])];
    assert!(is_dependent(&basis, &saying([1.0, 0.0, 0.0, 0.0])));
    assert!(
        is_dependent(&basis, &saying([7.0, 0.0, 0.0, 0.0])),
        "a row seven times longer points the same way and adds as little",
    );
}

#[test]
fn a_row_that_holds_nothing_down_leaves_nothing_behind() {
    assert_eq!(rank(&[saying([0.0; UNKNOWNS])]), 0);
}

#[test]
fn what_is_left_is_a_unit_row_at_right_angles_to_the_basis() {
    let basis = [saying([3.0, 4.0, 0.0, 0.0]), saying([0.0, 0.0, 5.0, 0.0])];
    let left = null_space(&basis, &loose(), UNKNOWNS);

    assert_eq!(left.len(), 2, "two rows leave two of the four ways");
    for row in &left {
        assert!((norm(row) - 1.0).abs() < 1e-9, "what is left is normalised");
        for said in &basis {
            assert!(
                dot(row, &said.gradient).abs() < 1e-9,
                "and holds none of what the basis already said",
            );
        }
    }
}

#[test]
fn an_equation_repeated_is_counted_once() {
    let alone = saying([1.0, 0.0, 0.0, 0.0]);
    let again = saying([1.0, 0.0, 0.0, 0.0]);
    let scaled = saying([-2.0, 0.0, 0.0, 0.0]);

    assert_eq!(rank(std::slice::from_ref(&alone)), 1);
    assert_eq!(rank(&[alone, again, scaled]), 1);
}

#[test]
fn each_direction_none_of_the_others_reach_raises_the_rank() {
    assert_eq!(rank(&[]), 0);
    assert_eq!(rank(&[saying([1.0, 0.0, 0.0, 0.0])]), 1);
    assert_eq!(
        rank(&[saying([1.0, 0.0, 0.0, 0.0]), saying([0.0, 1.0, 0.0, 0.0])]),
        2,
    );
    assert_eq!(
        rank(&[
            saying([1.0, 0.0, 0.0, 0.0]),
            saying([0.0, 1.0, 0.0, 0.0]),
            saying([1.0, 1.0, 0.0, 0.0]),
        ]),
        2,
        "the third is the first two added together, and says nothing more",
    );
}

#[test]
fn the_rank_never_passes_the_number_of_unknowns() {
    let system = [
        saying([1.0, 0.0, 0.0, 0.0]),
        saying([0.0, 1.0, 0.0, 0.0]),
        saying([0.0, 0.0, 1.0, 0.0]),
        saying([0.0, 0.0, 0.0, 1.0]),
        saying([1.0, -2.0, 3.0, 0.5]),
    ];
    assert_eq!(rank(&system), UNKNOWNS);
}

#[test]
fn the_order_the_equations_come_in_does_not_change_what_they_say() {
    let forwards = rank(&[
        saying([1.0, 1.0, 0.0, 0.0]),
        saying([0.0, 1.0, 1.0, 0.0]),
        saying([1.0, 2.0, 1.0, 0.0]),
    ]);
    let backwards = rank(&[
        saying([1.0, 2.0, 1.0, 0.0]),
        saying([0.0, 1.0, 1.0, 0.0]),
        saying([1.0, 1.0, 0.0, 0.0]),
    ]);

    assert_eq!(forwards, 2);
    assert_eq!(backwards, forwards);
}

#[test]
fn an_equation_the_others_already_imply_says_nothing_new() {
    let system = [saying([1.0, 0.0, 0.0, 0.0]), saying([0.0, 1.0, 0.0, 0.0])];

    assert!(is_dependent(&system, &saying([1.0, 0.0, 0.0, 0.0])));
    assert!(
        is_dependent(&system, &saying([2.0, -3.0, 0.0, 0.0])),
        "any mixture of the two is already covered",
    );
    assert!(
        is_dependent(&system, &saying([0.0; UNKNOWNS])),
        "an equation that holds nothing down adds nothing either",
    );
    assert!(!is_dependent(&system, &saying([0.0, 0.0, 1.0, 0.0])));
}

#[test]
fn saying_nothing_new_is_exactly_leaving_the_rank_where_it_was() {
    let held = rank(&[saying([1.0, 1.0, 0.0, 0.0]), saying([0.0, 1.0, 1.0, 0.0])]);

    for gradient in [
        [1.0, 2.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
        [3.0, 3.0, 0.0, 0.0],
        [0.5, 0.0, -0.5, 0.0],
    ] {
        let system = [saying([1.0, 1.0, 0.0, 0.0]), saying([0.0, 1.0, 1.0, 0.0])];
        let grown = [
            saying([1.0, 1.0, 0.0, 0.0]),
            saying([0.0, 1.0, 1.0, 0.0]),
            saying(gradient),
        ];
        assert_eq!(
            is_dependent(&system, &saying(gradient)),
            rank(&grown) == held,
            "an equation says nothing new exactly when adding it moves no rank",
        );
    }
}

#[test]
fn with_nothing_asked_of_it_the_drawing_moves_every_way_it_can() {
    assert_eq!(null_space(&[], &loose(), UNKNOWNS).len(), UNKNOWNS);
}

#[test]
fn moving_along_a_free_direction_breaks_none_of_the_equations() {
    let system = [saying([1.0, 1.0, 0.0, 0.0]), saying([0.0, 0.0, 1.0, 0.0])];
    let free = null_space(&system, &loose(), UNKNOWNS);

    for direction in &free {
        for equation in &system {
            assert!(
                dot(direction, &equation.gradient).abs() < 1e-9,
                "a direction the constraints allow changes no error",
            );
        }
    }
}

#[test]
fn no_free_direction_repeats_another() {
    let free = null_space(&[saying([1.0, 0.0, 0.0, 0.0])], &loose(), UNKNOWNS);

    for (index, direction) in free.iter().enumerate() {
        assert!((norm(direction) - 1.0).abs() < 1e-9);
        for other in &free[index + 1..] {
            assert!(dot(direction, other).abs() < 1e-9);
        }
    }
}

#[test]
fn a_pinned_point_is_not_a_direction_to_move_in() {
    let free = null_space(&[], &[true, false], UNKNOWNS);

    assert_eq!(free.len(), 2, "only the loose point is still free to move");
    for direction in &free {
        assert!(
            direction[0].abs() < 1e-9 && direction[1].abs() < 1e-9,
            "and no direction asks the pinned point to budge",
        );
    }
}

#[test]
fn a_row_a_shade_off_one_the_basis_holds_is_dust_rather_than_information() {
    let held = [saying([1.0, 0.0, 0.0, 0.0])];

    assert!(
        is_dependent(&held, &saying([1.0, 1e-6, 0.0, 0.0])),
        "what is left over is judged against the row it came from, not              against an absolute size: a millionth of a unit is rounding",
    );
    assert!(!is_dependent(&held, &saying([1.0, 0.1, 0.0, 0.0])));
}

#[test]
fn the_size_of_a_circle_is_free_though_only_points_can_be_pinned() {
    let circles = 1;
    let free = null_space(&[], &[true, false], UNKNOWNS + circles);

    assert_eq!(
        free.len(),
        3,
        "the loose point moves two ways, and the radius is a third",
    );
    assert!(
        free.iter().any(|direction| direction[UNKNOWNS].abs() > 0.5),
        "a column past the last point is nobody's coordinate, and free",
    );
}

#[test]
fn what_is_held_and_what_is_free_add_up_to_the_whole() {
    for system in [
        vec![],
        vec![saying([1.0, 0.0, 0.0, 0.0])],
        vec![saying([1.0, 1.0, 0.0, 0.0]), saying([0.0, 1.0, 1.0, 0.0])],
        vec![
            saying([1.0, 0.0, 0.0, 0.0]),
            saying([0.0, 1.0, 0.0, 0.0]),
            saying([1.0, 1.0, 0.0, 0.0]),
        ],
    ] {
        let free = null_space(&system, &loose(), UNKNOWNS);
        assert_eq!(
            rank(&system) + free.len(),
            UNKNOWNS,
            "every unknown is either held by an equation or free to move",
        );
    }
}

const SCALE: f64 = 1.0;

/// Rectangles apart from one another, held square by three right angles each,
/// every other one with its width and its height given.
fn rectangles(count: usize) -> Sketch {
    let mut sketch = Sketch::new(WorkPlane::XY);
    for index in 0..count {
        let corner = DVec2::new((index % 8) as f64 * 30.0, (index / 8) as f64 * 20.0 + 5.0);
        let [wide, high] = [12.0 + index as f64 * 0.1, 7.0 + index as f64 * 0.05];
        let corners = [[0.0, 0.0], [wide, 0.0], [wide, high], [0.0, high]]
            .map(|along| sketch.add_point(corner + DVec2::from(along)));
        let sides =
            [0, 1, 2, 3].map(|side| sketch.add_segment(corners[side], corners[(side + 1) % 4]));
        for side in 0..3 {
            sketch.add_constraint(Constraint::Perpendicular {
                first: sides[side],
                second: sides[side + 1],
            });
        }
        if index % 2 == 0 {
            sketch.set_dimension(DimensionTarget::Length(sides[0]), wide, false);
            sketch.set_dimension(DimensionTarget::Length(sides[1]), high, false);
        }
    }
    sketch
}

/// The columns gone through by `work` on 20 rectangles, then on 40.
fn counted(work: impl Fn(&mut Sketch)) -> [usize; 2] {
    [20, 40].map(|count| {
        let mut sketch = rectangles(count);
        let before = counting::so_far();
        work(&mut sketch);
        counting::so_far() - before
    })
}

fn assert_square(what: &str, [small, large]: [usize; 2]) {
    assert!(small > 0, "{what}: nothing is counted");
    assert!(
        large <= small * 5,
        "{what}: {small} columns for 20 rectangles and {large} for 40, {:.2} times as many",
        large as f64 / small as f64
    );
}

/// One closed outline of thirty steps, square at every corner: its rows run
/// into one another, so that stripping them is nearly all there is to do.
fn stairs() -> Sketch {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let mut corners = Vec::new();
    for step in 0..30 {
        let at = DVec2::splat(5.0 + step as f64 * 4.0);
        corners.push(sketch.add_point(at));
        corners.push(sketch.add_point(at + DVec2::new(4.0, 0.0)));
    }
    corners.push(sketch.add_point(DVec2::new(5.0, 121.0)));
    let sides: Vec<_> = (0..corners.len())
        .map(|side| sketch.add_segment(corners[side], corners[(side + 1) % corners.len()]))
        .collect();
    for side in sides.windows(2).take(corners.len() - 3) {
        sketch.add_constraint(Constraint::Perpendicular {
            first: side[0],
            second: side[1],
        });
    }
    sketch
}

/// The products of two numbers that are not nought, over the rows of a sketch
/// each stripped of the ones before it: what no way of doing it can leave out.
fn needed_to_strip(sketch: &Sketch, free_ways_too: bool) -> usize {
    let mut rows: Vec<Vec<f64>> = (sketch.anchored_system(SCALE).into_iter())
        .map(|equation| equation.gradient)
        .collect();
    if free_ways_too {
        rows.extend((2..sketch.variables()).map(|free| {
            let mut row = vec![0.0; sketch.variables()];
            row[free] = 1.0;
            row
        }));
    }
    let mut needed = 0;
    let mut basis: Vec<Vec<f64>> = Vec::new();
    for mut row in rows {
        let original = dot(&row, &row).sqrt();
        for base in &basis {
            needed += (row.iter().zip(base))
                .filter(|(value, base)| value.abs() > 1e-12 && base.abs() > 1e-12)
                .count();
            let along = dot(&row, base);
            for (value, base) in row.iter_mut().zip(base) {
                *value -= along * base;
            }
        }
        let left = dot(&row, &row).sqrt();
        if left > original * 1e-4 {
            basis.push(row.iter().map(|value| value / left).collect());
        }
    }
    needed
}

#[test]
fn the_settled_points_cost_no_more_than_the_square_of_the_sketch() {
    let counted = counted(|sketch| {
        let settled = sketch.settled_points(SCALE);
        assert_eq!(settled.iter().filter(|settled| **settled).count(), 1);
    });
    assert_square("the settled points", counted);
}

#[test]
fn the_freedoms_cost_no_more_than_the_square_of_the_sketch() {
    let counted = counted(|sketch| {
        let rectangles = sketch.points().len() / 4;
        let left = sketch.freedom(SCALE).degrees_of_freedom;
        assert_eq!(
            left,
            rectangles * 3,
            "two ways to go, and half of two sizes"
        );
    });
    assert_square("the freedoms", counted);
}

#[test]
fn a_value_settled_costs_no_more_than_the_square_of_the_sketch() {
    let counted = counted(|sketch| {
        let width = sketch.dimensions()[0].target;
        sketch.set_dimension(width, 15.0, false);
        sketch.solve(SCALE);
        let [start, end] = [1, 2].map(|point| sketch.point(PointId(point)));
        assert!((start.distance(end) - 15.0).abs() < 1e-3, "it is taken");
    });
    assert_square("a value settled", counted);
}

#[test]
fn a_drag_settled_costs_no_more_than_the_square_of_the_sketch() {
    let counted = counted(|sketch| {
        let corner = PointId(7);
        let there = sketch.point(corner) + DVec2::new(2.0, 1.0);
        sketch.settle_around(corner, there, SCALE);
        assert!(sketch.point(corner).distance(there) < 1e-3, "it follows");
    });
    assert_square("a drag settled", counted);
}

#[test]
fn the_products_that_cannot_be_done_without_are_counted() {
    for free_ways_too in [true, false] {
        let sketch = stairs();
        let before = counting::so_far();
        match free_ways_too {
            true => drop(sketch.settled_points(SCALE)),
            false => drop(sketch.freedom(SCALE)),
        }
        let counted = counting::so_far() - before;
        let needed = needed_to_strip(&sketch, free_ways_too);
        assert!(
            counted >= needed,
            "{counted} columns are counted, and {needed} products cannot be done without"
        );
    }
}

/// Every function of the two files counts as often as it sums, takes away or
/// divides over the columns of a row.
#[test]
fn what_multiplies_a_row_counts_it() {
    let mut found = 0;
    for (file, source) in [
        ("independence.rs", include_str!("../independence.rs")),
        (
            "solver/orientation.rs",
            include_str!("../solver/orientation.rs"),
        ),
    ] {
        for function in source.split("fn ").skip(1) {
            let name = function.split('(').next().unwrap_or_default();
            if name == "read" {
                continue;
            }
            let sums: usize = [".sum", ".fold(", "+=", "-=", "*=", "/="]
                .iter()
                .map(|sign| function.matches(sign).count())
                .sum();
            let counts = function.matches("counting::read(").count();
            assert!(
                counts >= sums,
                "{file}: {name} goes through rows {sums} times and counts {counts}"
            );
            found += sums;
        }
    }
    assert!(found > 0, "the functions that sum are found");
}
