//! What app · screens/viewport/input/copying.rs is held to.
//!
//! Closes #175.
//! - the steps and counts of the patterns keep the formula typed —
//!   `a_count_written_from_a_variable_is_kept_as_written_when_it_comes_out_whole`
//! - a count that comes out as anything but a positive whole number is
//!   refused — `a_count_written_from_a_variable_that_does_not_come_out_whole_is_refused`
//!
//! Closes #522.
//! - a count typed above the cap is brought down —
//!   `a_count_typed_above_a_full_turn_is_brought_down_to_it`
//! - with the line saying why — no test: its words are held in
//!   `wording/pattern`, and the fields it is written under have no net
//! - changing the angle with a count already typed brings it down the same way
//!   — `an_angle_typed_after_the_count_brings_the_count_down_too`
//! - an angle that never comes back round leaves the count alone —
//!   `an_angle_that_never_comes_back_round_leaves_the_count_as_typed`
//!
//! Closes #931 — the whole transcription is in
//! `crates/app/tests/a_circular_pattern_is_reopened.rs`; this is the count the
//! panel gives back once a later step allows it.
//! - a count brought down is given back in full when the step allows it —
//!   `a_count_brought_down_is_given_back_when_a_later_step_allows_it`
//! - given back in part when the step allows only part of it —
//!   `a_count_brought_down_is_given_back_in_part_while_the_step_still_holds_it_down`
//! - a count retyped after it was brought down stays as retyped —
//!   `a_count_retyped_after_it_was_brought_down_is_not_given_back`
//! - a count typed under the full turn is never raised —
//!   `a_count_under_the_full_turn_is_never_raised`
//! - the count asked for is remembered through two bringings down, and given
//!   back whole —
//!   `a_count_brought_down_twice_is_given_back_as_it_was_asked`

use larissa_sketch::{SketchAxis, WorkPlane};

use super::*;

pub(super) mod bench;
mod ends;
mod mirror_and_rectangular_steps;
mod panel;
mod steps;

/// A trait standing well clear of both sketch axes.
fn a_drawing() -> (Sketch, larissa_sketch::SegmentId) {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let low = sketch.add_point(DVec2::new(4.0, -5.0));
    let high = sketch.add_point(DVec2::new(4.0, 5.0));
    let trait_ = sketch.add_segment(low, high);
    (sketch, trait_)
}

#[test]
fn a_click_on_a_trait_names_that_trait_as_the_axis() {
    let (sketch, trait_) = a_drawing();

    assert_eq!(
        axis_at(&sketch, DVec2::new(4.0, 1.0), 0.5),
        Some(ChosenAxis::Trait(trait_))
    );
}

#[test]
fn a_click_on_nothing_but_a_sketch_axis_names_that_axis() {
    let (sketch, _) = a_drawing();

    assert_eq!(
        axis_at(&sketch, DVec2::new(20.0, 0.0), 0.5),
        Some(ChosenAxis::Sketch(SketchAxis::U))
    );
}

#[test]
fn a_trait_wins_over_the_axis_it_is_lying_on() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let west = sketch.add_point(DVec2::new(-5.0, 0.0));
    let east = sketch.add_point(DVec2::new(5.0, 0.0));
    let along = sketch.add_segment(west, east);

    assert_eq!(
        axis_at(&sketch, DVec2::new(1.0, 0.0), 0.5),
        Some(ChosenAxis::Trait(along)),
        "the trait is the smaller target, and the one the user drew"
    );
}

#[test]
fn a_click_far_from_anything_names_no_axis() {
    let (sketch, _) = a_drawing();

    assert_eq!(axis_at(&sketch, DVec2::new(20.0, 20.0), 0.5), None);
}

#[test]
fn a_pattern_waits_for_both_its_values() {
    let some = |count, degrees| LockedInput {
        first: count,
        second: degrees,
    };

    assert_eq!(turned(some(Some(6.0), None)), None);
    assert_eq!(turned(some(None, Some(30.0))), None);
    assert_eq!(
        turned(some(Some(6.0), Some(30.0))),
        Some((30.0, 6)),
        "the number of copies is typed first, then the step"
    );
}

#[test]
fn a_grid_waits_for_all_four_of_its_values() {
    let full = [Some(20.0), Some(4.0), Some(15.0), Some(3.0)];

    assert_eq!(
        filled(full),
        Some((
            Repeats {
                step: 20.0,
                count: 4
            },
            Repeats {
                step: 15.0,
                count: 3
            }
        ))
    );
    for rank in 0..4 {
        let mut missing = full;
        missing[rank] = None;
        assert_eq!(filled(missing), None, "value {rank} left empty");
    }
}

#[test]
fn a_grid_of_one_by_one_is_no_pattern_at_all() {
    assert_eq!(filled([Some(20.0), Some(1.0), Some(15.0), Some(1.0)]), None);
    assert!(
        filled([Some(20.0), Some(4.0), Some(15.0), Some(1.0)]).is_some(),
        "a single row is a pattern like any other"
    );
}

#[test]
fn a_count_under_two_is_no_pattern_at_all() {
    let some = |count, degrees| LockedInput {
        first: count,
        second: degrees,
    };

    assert_eq!(turned(some(Some(1.0), Some(30.0))), None);
    assert_eq!(
        turned(some(Some(1.6), Some(30.0))),
        Some((30.0, 2)),
        "a count is a whole number of copies, so what was typed is rounded to one"
    );
}

fn a_count_written_as(text: &str) -> Option<(Formula, f64)> {
    let mut variables = larissa_part::Variables::default();
    variables.change(&larissa_part::VariableChange::Added {
        name: "holes".to_string(),
        formula: Formula::Number(8.0),
    });
    variables.size_of(text).ok()
}

#[test]
fn a_count_written_from_a_variable_is_kept_as_written_when_it_comes_out_whole() {
    let typed = a_count_written_as("holes / 2");

    assert_eq!(
        count_as_typed(typed.clone(), 4),
        typed.map(|(written, _)| written)
    );
}

#[test]
fn a_count_written_from_a_variable_that_does_not_come_out_whole_is_refused() {
    assert_eq!(count_as_typed(a_count_written_as("holes / 3"), 3), None);
}

#[test]
fn a_count_typed_as_a_plain_number_is_rounded_as_it_always_was() {
    assert_eq!(
        count_as_typed(Some((Formula::Number(4.4), 4.4)), 4),
        Some(Formula::Number(4.0))
    );
}

/// The circular pattern's two fields: the number of copies first, then the
/// step, as the panel lays them out.
fn typed(count: &str, degrees: &str) -> crate::screens::sketch::LiveInput {
    let mut live = crate::screens::sketch::LiveInput::default();
    for (rank, text) in [(0, count), (1, degrees)] {
        live.field(rank).text = text.to_string();
        live.take(rank, &larissa_part::Variables::default(), None);
    }
    live
}

#[test]
fn a_count_typed_above_a_full_turn_is_brought_down_to_it() {
    let mut live = typed("6", "90");

    assert_eq!(
        count_brought_down(&mut live, &larissa_part::Variables::default()),
        Some(4)
    );
    assert_eq!(live.typed(0), Some(4.0));
    assert_eq!(live.field(0).text, "4");
}

#[test]
fn an_angle_typed_after_the_count_brings_the_count_down_too() {
    let mut live = typed("6", "");
    assert_eq!(
        count_brought_down(&mut live, &larissa_part::Variables::default()),
        None
    );

    live.field(1).text = "72".to_string();
    live.take(1, &larissa_part::Variables::default(), None);

    assert_eq!(
        count_brought_down(&mut live, &larissa_part::Variables::default()),
        Some(5)
    );
    assert_eq!(live.typed(0), Some(5.0));
}

#[test]
fn an_angle_that_never_comes_back_round_leaves_the_count_as_typed() {
    let mut live = typed("60", "7.3");

    assert_eq!(
        count_brought_down(&mut live, &larissa_part::Variables::default()),
        None
    );
    assert_eq!(live.typed(0), Some(60.0));
}

fn the_step_typed(live: &mut crate::screens::sketch::LiveInput, degrees: &str) {
    live.field(1).text = degrees.to_string();
    live.take(1, &larissa_part::Variables::default(), None);
}

#[test]
fn a_count_brought_down_is_given_back_when_a_later_step_allows_it() {
    let variables = larissa_part::Variables::default();
    let mut live = typed("6", "90");
    assert_eq!(count_brought_down(&mut live, &variables), Some(4));
    assert_eq!(live.typed(0), Some(4.0));

    the_step_typed(&mut live, "60");

    assert_eq!(count_brought_down(&mut live, &variables), None);
    assert_eq!(live.typed(0), Some(6.0));
    assert_eq!(live.field(0).text, "6");
}

#[test]
fn a_count_brought_down_is_given_back_in_part_while_the_step_still_holds_it_down() {
    let variables = larissa_part::Variables::default();
    let mut live = typed("12", "90");
    assert_eq!(count_brought_down(&mut live, &variables), Some(4));

    the_step_typed(&mut live, "60");

    assert_eq!(count_brought_down(&mut live, &variables), Some(6));
    assert_eq!(live.typed(0), Some(6.0));

    the_step_typed(&mut live, "30");

    assert_eq!(count_brought_down(&mut live, &variables), None);
    assert_eq!(live.typed(0), Some(12.0));
}

#[test]
fn a_count_retyped_after_it_was_brought_down_is_not_given_back() {
    let variables = larissa_part::Variables::default();
    let mut live = typed("6", "90");
    assert_eq!(count_brought_down(&mut live, &variables), Some(4));

    live.field(0).text = "3".to_string();
    live.take(0, &variables, None);
    assert_eq!(count_brought_down(&mut live, &variables), None);
    the_step_typed(&mut live, "60");

    assert_eq!(count_brought_down(&mut live, &variables), None);
    assert_eq!(live.typed(0), Some(3.0));
}

#[test]
fn a_count_under_the_full_turn_is_never_raised() {
    let variables = larissa_part::Variables::default();
    let mut live = typed("3", "90");
    assert_eq!(count_brought_down(&mut live, &variables), None);

    the_step_typed(&mut live, "60");

    assert_eq!(count_brought_down(&mut live, &variables), None);
    assert_eq!(live.typed(0), Some(3.0));
}

#[test]
fn a_count_brought_down_twice_is_given_back_as_it_was_asked() {
    let variables = larissa_part::Variables::default();
    let mut live = typed("6", "60");
    assert_eq!(count_brought_down(&mut live, &variables), None);
    the_step_typed(&mut live, "90");
    assert_eq!(count_brought_down(&mut live, &variables), Some(4));
    the_step_typed(&mut live, "180");
    assert_eq!(count_brought_down(&mut live, &variables), Some(2));
    assert_eq!(live.typed(0), Some(2.0));

    the_step_typed(&mut live, "60");

    assert_eq!(count_brought_down(&mut live, &variables), None);
    assert_eq!(live.typed(0), Some(6.0), "the 6 that was asked, not the 4");
}
