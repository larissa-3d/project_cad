//! A circular pattern already laid is given other values: its copies stand
//! where laying those values from scratch would put them, the ones that stay
//! keep their rank, and what was drawn after the pattern still speaks of the
//! same elements.
//!
//! Closes #931.
//! - Double-clicking a copy in its sketch, or the pattern's entry in the part
//!   tree, reopens the panel of four steps on the pattern's own values — no
//!   test: the interface's half, in `crates/app/tests/` written after this
//!   file; the part's half is that the values in effect are readable, held by
//!   `a_change_is_read_back_as_the_values_in_effect`
//! - While the panel is reopened the view shows the pattern as laid, the
//!   copies dashed and not drawn twice — no test: the interface's half, in
//!   `crates/app/tests/` written after this file
//! - « Valider ↵ » lays the copies again with the new values, one line in the
//!   history, one undo gives back the pattern as it was —
//!   `more_copies_stand_where_laying_them_from_scratch_would_put_them`,
//!   `another_step_puts_the_copies_where_laying_it_from_scratch_would`,
//!   `another_centre_puts_the_copies_where_laying_it_from_scratch_would`,
//!   `one_undo_gives_back_the_pattern_as_it_was_and_one_redo_the_change`; the
//!   line reading the new values is the interface's, in `crates/app/tests/`
//! - « Annuler » and Escape leave everything as it was — no test: the
//!   interface's half, in `crates/app/tests/` written after this file; nothing
//!   is recorded until Validate, so there is nothing for the part to hold
//! - Reducing the count removes the copies it drops, with their dimensions and
//!   rules, and says how many went —
//!   `fewer_copies_are_gone_with_their_dimensions_and_rules_and_say_how_many`,
//!   `six_then_two_then_six_lays_four_fresh_copies`,
//!   `a_change_that_takes_nothing_away_says_nothing`; the sentence is the
//!   interface's, in `crates/app/tests/`
//! - The copies that stay keep their dimensions and rules, and what was drawn,
//!   measured or ruled after the pattern still speaks of the same elements —
//!   `a_dimension_and_a_rule_on_a_kept_copy_still_hold_on_it`,
//!   `what_was_drawn_after_the_pattern_speaks_of_the_same_elements_whatever_the_count`,
//!   `a_trait_drawn_from_a_dropped_copy_s_end_survives_with_its_point`; a rule
//!   laid after the pattern on traits drawn after it holds through 4 to 6 and
//!   6 to 2 — the same test as the second
//! - A copy deleted by hand stays deleted; a copy moved by hand is put back
//!   unless a dimension holds it elsewhere —
//!   `a_copy_deleted_by_hand_stays_deleted`,
//!   `a_copy_moved_by_hand_goes_back_to_its_place`,
//!   `a_circle_resized_by_hand_goes_back_to_its_original_s_radius`,
//!   `a_copy_held_elsewhere_by_a_dimension_keeps_the_dimension_true`
//! - The part tree lists the pattern once, with its copies under it — no test:
//!   the interface's half, in `crates/app/tests/`; the part's half is that the
//!   copies of a pattern are readable, held by
//!   `pattern_that_laid_knows_a_copy_and_a_copy_s_point_never_an_original`
//! - All of it survives save and reopening, replay, undo and redo; the mirror
//!   and the rectangular pattern keep their panel —
//!   `a_changed_pattern_is_the_same_saved_and_opened_replayed_undone_and_redone`,
//!   `a_changed_pattern_written_from_a_variable_is_the_same_once_the_history_is_compacted`;
//!   the mirror and the rectangular pattern are held by `patterning_a_selection.rs`
//!
//! What must not break:
//! - a change made while the part is read back to an earlier step goes in
//!   there, and the later steps replay on top, still speaking of the same
//!   elements (#737) —
//!   `a_change_made_while_the_part_is_read_back_goes_in_there_and_the_later_steps_replay_on_top`
//!
//! What the rule also holds, beyond the criteria:
//! - an original added, taken out, deleted, moved or rounded since is followed —
//!   `an_original_added_since_is_copied_at_every_rank_sharing_its_corner`,
//!   `an_original_taken_out_or_deleted_has_its_copies_go`,
//!   `an_original_moved_since_has_its_copies_follow`,
//!   `a_corner_rounded_since_is_rounded_on_every_copy`
//! - what a hand did to the copies or beside them is met —
//!   `a_neighbour_deleted_by_hand_leaves_the_other_copy_right`,
//!   `ends_of_copies_merged_by_hand_are_laid_apart_again_at_their_places`,
//!   `an_original_drawn_from_a_copy_s_end_is_copied_at_the_places_a_turn_of_it_gives`,
//!   `a_symmetry_between_an_original_and_its_copy_holds_when_the_pattern_is_changed`,
//!   `a_fillet_re_cut_on_the_original_is_re_cut_on_the_copies`,
//!   `a_fillet_taken_off_the_original_is_taken_off_the_copies`,
//!   `a_fillet_taken_off_a_copy_by_hand_stays_off`
//! - a circle, an arc and an ellipse are changed as traits are —
//!   `a_circle_an_arc_and_an_ellipse_are_changed_as_traits_are`
//! - values that lay nothing leave the drawing, and say so under the pattern's
//!   own number —
//!   `values_that_lay_nothing_leave_the_drawing_untouched`,
//!   `a_count_of_one_is_reported_broken_under_the_pattern_s_own_number`,
//!   `a_step_of_nothing_is_reported_broken_under_the_pattern_s_own_number`
//! - a change that caps at a full turn is read by `capped_at`, and no more once
//!   it is changed to a sound one —
//!   `a_change_past_a_full_turn_is_capped_under_the_pattern_s_own_number`,
//!   `a_pattern_laid_capped_and_changed_to_a_sound_one_is_capped_no_more`
//! - a change naming no pattern of that sketch is refused —
//!   `a_change_naming_something_else_than_a_pattern_of_that_sketch_is_refused`

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use glam::DVec2;
use larissa_part::history::{CutAsked, CutChange, PatternChange};
use larissa_part::{
    Broken, ExtrusionMode, FileError, Files, Formula, Operation, Outcome, PartDocument, PartState,
    PointRef, Refused, VariableChange, VariableId,
};
use larissa_sketch::{
    ArcId, ChosenAxis, CircleId, Constraint, Corner, CornerCutId, CutShape, DimensionTarget,
    Element, EllipseId, PointId, SegmentId, Sketch, SketchAxis, Symmetry, WorkPlane,
};

#[derive(Default)]
struct Memory(RefCell<BTreeMap<PathBuf, Vec<u8>>>);

impl Files for Memory {
    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        self.0
            .borrow()
            .get(path)
            .cloned()
            .ok_or_else(|| FileError::Absent(path.to_path_buf()))
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        self.0
            .borrow_mut()
            .insert(path.to_path_buf(), bytes.to_vec());
        Ok(())
    }

    fn exists(&self, path: &Path) -> bool {
        self.0.borrow().contains_key(path)
    }
}

const ANOTHER_CENTRE: PointId = PointId(1);
const ORIGINAL: Element = Element::Segment(SegmentId(0));
const FAR_END: PointId = PointId(4);
const NEAR: f64 = 1e-6;

#[derive(Clone)]
struct Ring {
    elements: Vec<Element>,
    centre: PointId,
    degrees: f64,
    count: usize,
}

fn ring(degrees: f64, count: usize) -> Ring {
    Ring {
        elements: vec![ORIGINAL],
        centre: Sketch::ORIGIN,
        degrees,
        count,
    }
}

fn a_trait_beside_two_centres() -> PartDocument {
    let mut document = PartDocument::new("Anneau", "2026-01-02T09:00:00Z".parse().expect("a date"));
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddPoint {
        sketch: 0,
        position: DVec2::new(0.0, 6.0),
        on: Vec::new(),
    });
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(10.0, 0.0)),
        end: PointRef::New(DVec2::new(20.0, 0.0)),
        construction: false,
    });
    document
}

fn a_corner_drawn_from_the_trait() -> Operation {
    Operation::AddSegment {
        sketch: 0,
        start: PointRef::Existing(PointId(3)),
        end: PointRef::New(DVec2::new(20.0, 6.0)),
        construction: false,
    }
}

fn a_trait_a_circle_an_arc_and_an_ellipse() -> PartDocument {
    let mut document = a_trait_beside_two_centres();
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::New(DVec2::new(15.0, 5.0)),
        radius: 2.0,
        rim: Vec::new(),
        construction: false,
    });
    document.apply(Operation::AddArc {
        sketch: 0,
        center: PointRef::New(DVec2::new(4.0, 0.0)),
        start: PointRef::New(DVec2::new(5.0, 0.0)),
        end: PointRef::New(DVec2::new(4.0, 1.0)),
        construction: false,
    });
    document.apply(Operation::AddEllipse {
        sketch: 0,
        center: PointRef::New(DVec2::new(30.0, 0.0)),
        first: [
            PointRef::New(DVec2::new(35.0, 0.0)),
            PointRef::New(DVec2::new(25.0, 0.0)),
        ],
        second: [
            PointRef::New(DVec2::new(30.0, 3.0)),
            PointRef::New(DVec2::new(30.0, -3.0)),
        ],
        construction: false,
        drawn: None,
    });
    document
}

fn the_curved_ring(degrees: f64, count: usize) -> Ring {
    Ring {
        elements: vec![
            Element::Circle(CircleId(0)),
            Element::Arc(ArcId(0)),
            Element::Ellipse(EllipseId(0)),
        ],
        centre: Sketch::ORIGIN,
        degrees,
        count,
    }
}

fn lay(document: &mut PartDocument, ring: &Ring) -> u32 {
    document.apply(Operation::CircularPattern {
        sketch: 0,
        elements: ring.elements.clone(),
        centre: ring.centre,
        degrees: ring.degrees.into(),
        count: (ring.count as f64).into(),
    });
    *document
        .patterns_of(0)
        .last()
        .expect("the pattern is in effect")
}

fn change_to(document: &mut PartDocument, number: u32, ring: &Ring) -> Option<Outcome> {
    document.apply(Operation::PatternChange(PatternChange {
        laid_by: number,
        sketch: 0,
        elements: ring.elements.clone(),
        centre: ring.centre,
        degrees: ring.degrees.into(),
        count: (ring.count as f64).into(),
    }))
}

fn laid_from_scratch(before: &[Operation], ring: &Ring) -> PartDocument {
    let mut document = a_trait_a_circle_an_arc_and_an_ellipse();
    for operation in before {
        document.apply(operation.clone());
    }
    lay(&mut document, ring);
    document
}

fn a_plain_scratch(before: &[Operation], ring: &Ring) -> PartDocument {
    let mut document = a_trait_beside_two_centres();
    for operation in before {
        document.apply(operation.clone());
    }
    lay(&mut document, ring);
    document
}

fn grid(value: f64) -> i64 {
    (value * 1e4).round() as i64
}

fn place(sketch: &Sketch, point: PointId) -> String {
    let at = sketch.point(point);
    format!("{},{}", grid(at.x), grid(at.y))
}

fn line(sketch: &Sketch, id: SegmentId) -> String {
    let (_, held) = sketch
        .live_segments()
        .find(|(found, _)| *found == id)
        .expect("drawn");
    format!(
        "{} -> {}",
        place(sketch, held.start),
        place(sketch, held.end)
    )
}

fn lines(sketch: &Sketch) -> Vec<String> {
    let mut lines: Vec<String> = sketch
        .live_segments()
        .map(|(id, _)| line(sketch, id))
        .collect();
    lines.sort();
    lines
}

fn drawing(sketch: &Sketch) -> Vec<String> {
    let mut drawn: Vec<String> = sketch
        .live_points()
        .map(|(id, _)| format!("point {}", place(sketch, id)))
        .collect();
    drawn.extend(
        sketch
            .live_segments()
            .map(|(id, _)| format!("segment {}", line(sketch, id))),
    );
    drawn.extend(sketch.live_circles().map(|(_, circle)| {
        format!(
            "circle {} {}",
            place(sketch, circle.center),
            grid(circle.radius)
        )
    }));
    drawn.extend(sketch.live_arcs().map(|(_, arc)| {
        format!(
            "arc {} {} {}",
            place(sketch, arc.center),
            place(sketch, arc.start),
            place(sketch, arc.end)
        )
    }));
    drawn.extend(sketch.live_ellipses().map(|(_, ellipse)| {
        format!(
            "ellipse {} {} {}",
            place(sketch, ellipse.center),
            line(sketch, ellipse.first),
            line(sketch, ellipse.second)
        )
    }));
    drawn.extend(
        sketch
            .live_corner_cuts()
            .map(|(_, cut)| format!("cut {:?}", cut.shape)),
    );
    drawn.sort();
    drawn
}

fn drawn(document: &PartDocument) -> Vec<String> {
    drawing(&document.sketches()[0])
}

#[derive(Debug, PartialEq)]
struct Stands {
    drawing: Vec<String>,
    patterns: Vec<u32>,
    copies: Vec<Element>,
    values: Option<PatternChange>,
}

fn stands(document: &PartDocument) -> Stands {
    let patterns = document.patterns_of(0);
    let first = patterns.first().copied();
    Stands {
        drawing: drawn(document),
        copies: first.map(|n| document.copies_of(n)).unwrap_or_default(),
        values: first.and_then(|n| document.pattern_as_it_stands(n)),
        patterns,
    }
}

fn segment(element: Element) -> SegmentId {
    match element {
        Element::Segment(id) => id,
        other => panic!("a trait expected, got {other:?}"),
    }
}

fn length_of(document: &PartDocument, id: SegmentId) -> f64 {
    let (from, to) = document.sketches()[0].endpoints(id);
    from.distance(to)
}

fn dimension(document: &mut PartDocument, id: SegmentId, value: f64) {
    document.apply(Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Length(id),
        value: value.into(),
        placement: None,
    });
}

fn equal(document: &mut PartDocument, first: SegmentId, second: SegmentId) {
    document.apply(Operation::Constrain {
        sketch: 0,
        constraint: Constraint::Equal { first, second },
    });
}

fn erase(document: &mut PartDocument, elements: Vec<Element>) {
    document.apply(Operation::EraseMany {
        sketch: 0,
        elements,
        dimensions: Vec::new(),
        constraints: Vec::new(),
    });
}

fn the_targets(document: &PartDocument) -> Vec<DimensionTarget> {
    document.sketches()[0]
        .dimensions()
        .iter()
        .map(|dimension| dimension.target)
        .collect()
}

fn changed_is_as_laid(before: Ring, after: Ring) {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &before);

    let said = change_to(&mut document, number, &after);

    assert_eq!(said, None, "nothing is lost by laying more");
    let scratch = a_plain_scratch(&[], &after);
    assert_eq!(drawn(&document), drawn(&scratch));
    assert_eq!(document.copies_of(number).len(), after.count - 1);
}

#[test]
fn more_copies_stand_where_laying_them_from_scratch_would_put_them() {
    changed_is_as_laid(ring(60.0, 3), ring(60.0, 6));
}

#[test]
fn another_step_puts_the_copies_where_laying_it_from_scratch_would() {
    changed_is_as_laid(ring(60.0, 4), ring(45.0, 4));
}

#[test]
fn another_centre_puts_the_copies_where_laying_it_from_scratch_would() {
    let moved = Ring {
        centre: ANOTHER_CENTRE,
        ..ring(90.0, 4)
    };
    changed_is_as_laid(ring(90.0, 4), moved);
}

#[test]
fn one_undo_gives_back_the_pattern_as_it_was_and_one_redo_the_change() {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(60.0, 3));
    let was = stands(&document);
    let steps = document.history.operations().len();

    change_to(&mut document, number, &ring(60.0, 6));

    assert_eq!(document.history.operations().len(), steps + 1);
    let changed = stands(&document);
    assert_ne!(changed.drawing, was.drawing);
    assert_eq!(changed.copies.len(), 5);
    assert!(document.undo());
    assert_eq!(stands(&document), was);
    assert!(document.redo());
    assert_eq!(stands(&document), changed);
}

#[test]
fn a_change_is_read_back_as_the_values_in_effect() {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(60.0, 3));
    let laid = document.pattern_as_it_stands(number).expect("the values");
    assert_eq!((laid.laid_by, laid.count), (number, Formula::Number(3.0)));

    change_to(&mut document, number, &ring(-45.0, 5));

    let now = document.pattern_as_it_stands(number).expect("the values");
    assert_eq!(now.laid_by, number);
    assert_eq!(now.degrees, Formula::Number(-45.0));
    assert_eq!(now.count, Formula::Number(5.0));
    assert_eq!(now.elements, vec![ORIGINAL]);
    assert_eq!(document.patterns_of(0), vec![number]);
}

fn five_held(values: bool, rules: bool) -> (PartDocument, u32, Vec<Element>) {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(60.0, 5));
    let copies = document.copies_of(number);
    let [first, second, third, fourth] = [0, 1, 2, 3].map(|k| segment(copies[k]));
    dimension(&mut document, first, 10.0);
    equal(&mut document, first, second);
    if values {
        dimension(&mut document, fourth, 12.0);
    }
    if rules {
        equal(&mut document, third, fourth);
    }
    (document, number, copies)
}

#[test]
fn fewer_copies_are_gone_with_their_dimensions_and_rules_and_say_how_many() {
    for (values, rules) in [(true, false), (false, true), (true, true)] {
        let (mut document, number, copies) = five_held(values, rules);

        let said = change_to(&mut document, number, &ring(60.0, 3));

        assert_eq!(
            said,
            Some(Outcome::PatternChanged {
                rules: usize::from(rules),
                values: usize::from(values),
            })
        );
        assert_eq!(document.copies_of(number), copies[..2].to_vec());
        assert_eq!(
            the_targets(&document),
            vec![DimensionTarget::Length(segment(copies[0]))],
            "only the kept copy's value is left"
        );
        let held = document.sketches()[0].constraints();
        assert_eq!(held.len(), 1, "only the rule between kept copies is left");
        assert!(matches!(
            held[0],
            Constraint::Equal { first, second }
                if (first, second) == (segment(copies[0]), segment(copies[1]))
        ));
        assert_eq!(
            drawn(&document),
            drawn(&a_plain_scratch(&[], &ring(60.0, 3)))
        );
    }
}

#[test]
fn a_change_that_takes_nothing_away_says_nothing() {
    let (mut document, number, _) = five_held(false, false);

    assert_eq!(change_to(&mut document, number, &ring(60.0, 3)), None);
    assert_eq!(change_to(&mut document, number, &ring(60.0, 8)), None);
}

#[test]
fn six_then_two_then_six_lays_four_fresh_copies() {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(60.0, 6));
    let first_laid = document.copies_of(number);
    dimension(&mut document, segment(first_laid[0]), 10.0);
    dimension(&mut document, segment(first_laid[2]), 12.0);

    change_to(&mut document, number, &ring(60.0, 2));
    change_to(&mut document, number, &ring(60.0, 6));

    let copies = document.copies_of(number);
    assert_eq!(copies.len(), 5);
    assert_eq!(copies[0], first_laid[0], "the first copy never went");
    for fresh in &copies[1..] {
        assert!(
            !first_laid[1..].contains(fresh),
            "{fresh:?} is a new element"
        );
    }
    assert_eq!(
        the_targets(&document),
        vec![DimensionTarget::Length(segment(first_laid[0]))]
    );
    assert_eq!(
        drawn(&document),
        drawn(&a_plain_scratch(&[], &ring(60.0, 6)))
    );
}

#[test]
fn a_dimension_and_a_rule_on_a_kept_copy_still_hold_on_it() {
    for (before, after) in [(4, 6), (6, 4)] {
        let mut document = a_trait_beside_two_centres();
        let number = lay(&mut document, &ring(60.0, before));
        let copies = document.copies_of(number);
        let [first, second, third] = [0, 1, 2].map(|k| segment(copies[k]));
        dimension(&mut document, first, 10.0);
        dimension(&mut document, second, 14.0);
        equal(&mut document, second, third);

        change_to(&mut document, number, &ring(60.0, after));

        assert_eq!(document.copies_of(number).len(), after - 1);
        assert_eq!(&document.copies_of(number)[..3], &copies[..3]);
        let targets = the_targets(&document);
        assert!(targets.contains(&DimensionTarget::Length(first)));
        assert!(targets.contains(&DimensionTarget::Length(second)));
        assert!(
            document.sketches()[0].constraints().iter().any(|rule| matches!(
                rule,
                Constraint::Equal { first, second: other } if (*first, *other) == (second, third)
            ))
        );
        assert!((length_of(&document, first) - 10.0).abs() < NEAR);
        assert!((length_of(&document, second) - 14.0).abs() < NEAR);
        assert!((length_of(&document, third) - 14.0).abs() < NEAR);
        for fresh in &document.copies_of(number)[3..] {
            assert!((length_of(&document, segment(*fresh)) - 10.0).abs() < NEAR);
        }
    }
}

#[test]
fn what_was_drawn_after_the_pattern_speaks_of_the_same_elements_whatever_the_count() {
    for (before, after) in [(4, 6), (6, 2), (5, 5)] {
        let mut document = a_trait_beside_two_centres();
        let number = lay(&mut document, &ring(60.0, before));
        document.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::New(DVec2::new(30.0, 10.0)),
            end: PointRef::New(DVec2::new(40.0, 10.0)),
            construction: false,
        });
        document.apply(Operation::AddCircle {
            sketch: 0,
            center: PointRef::New(DVec2::new(30.0, -10.0)),
            radius: 3.0,
            rim: Vec::new(),
            construction: false,
        });
        let later = document.sketches()[0]
            .live_segments()
            .map(|(id, _)| id)
            .max()
            .expect("a trait");
        dimension(&mut document, later, 10.0);
        document.apply(Operation::SetDimension {
            sketch: 0,
            target: DimensionTarget::Radius(CircleId(0)),
            value: 3.0.into(),
            placement: None,
        });
        document.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::New(DVec2::new(30.0, 20.0)),
            end: PointRef::New(DVec2::new(42.0, 20.0)),
            construction: false,
        });
        let ruled = document.sketches()[0]
            .live_segments()
            .map(|(id, _)| id)
            .max()
            .expect("a trait");
        equal(&mut document, later, ruled);
        assert!(
            (length_of(&document, ruled) - 10.0).abs() < NEAR,
            "the fixture's rule holds"
        );
        let line_was = line(&document.sketches()[0], later);
        let ruled_was = line(&document.sketches()[0], ruled);
        let circle_was = drawing(&document.sketches()[0])
            .into_iter()
            .filter(|drawn| drawn.starts_with("circle"))
            .collect::<Vec<_>>();
        let targets_were = the_targets(&document);

        change_to(&mut document, number, &ring(60.0, after));

        assert_eq!(line(&document.sketches()[0], later), line_was);
        assert_eq!(line(&document.sketches()[0], ruled), ruled_was);
        assert!(
            document.sketches()[0]
                .constraints()
                .iter()
                .any(|rule| matches!(
                    rule,
                    Constraint::Equal { first, second } if (*first, *second) == (later, ruled)
                )),
            "the rule laid after the pattern still speaks of the same two traits, {before} to {after}"
        );
        assert!((length_of(&document, ruled) - 10.0).abs() < NEAR);
        assert_eq!(document.pattern_that_laid(0, Element::Segment(ruled)), None);
        let circle_now = drawn(&document)
            .into_iter()
            .filter(|drawn| drawn.starts_with("circle"))
            .collect::<Vec<_>>();
        assert_eq!(circle_now, circle_was);
        assert_eq!(the_targets(&document), targets_were);
        assert_eq!(document.pattern_that_laid(0, Element::Segment(later)), None);
        assert_eq!(
            document.pattern_that_laid(0, Element::Circle(CircleId(0))),
            None
        );
        assert_eq!(document.copies_of(number).len(), after - 1);
    }
}

#[test]
fn a_change_made_while_the_part_is_read_back_goes_in_there_and_the_later_steps_replay_on_top() {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(60.0, 4));
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(30.0, 10.0)),
        end: PointRef::New(DVec2::new(40.0, 10.0)),
        construction: false,
    });
    let later = document.sketches()[0]
        .live_segments()
        .map(|(id, _)| id)
        .max()
        .expect("a trait");
    dimension(&mut document, later, 10.0);
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddRectangle {
        sketch: 1,
        corner: PointRef::New(DVec2::new(100.0, 0.0)),
        opposite: PointRef::New(DVec2::new(110.0, 10.0)),
        construction: false,
    });
    document.apply(Operation::Extrude {
        sketch: 1,
        areas: document.areas_at(1, &[DVec2::new(105.0, 5.0)]),
        distance: 4.0.into(),
        mode: ExtrusionMode::Add,
    });
    let volume = document.body().volume();
    assert!(
        (volume - 400.0).abs() < 1e-3,
        "the fixture raises 400, got {volume}"
    );
    let line_was = line(&document.sketches()[0], later);
    let targets_were = the_targets(&document);
    let second_sketch_was = drawing(&document.sketches()[1]);
    let steps = document.history.operations().len();

    let said = document.insert_after(
        0,
        Operation::PatternChange(PatternChange {
            laid_by: number,
            sketch: 0,
            elements: vec![ORIGINAL],
            centre: Sketch::ORIGIN,
            degrees: 60.0.into(),
            count: 6.0.into(),
        }),
    );

    assert_eq!(said, None);
    assert_eq!(document.history.operations().len(), steps + 1);
    assert_eq!(document.copies_of(number).len(), 5);
    let scratch = a_plain_scratch(
        &[Operation::AddSegment {
            sketch: 0,
            start: PointRef::New(DVec2::new(30.0, 10.0)),
            end: PointRef::New(DVec2::new(40.0, 10.0)),
            construction: false,
        }],
        &ring(60.0, 6),
    );
    assert_eq!(drawn(&document), drawn(&scratch));
    assert_eq!(line(&document.sketches()[0], later), line_was);
    assert_eq!(the_targets(&document), targets_were);
    assert_eq!(drawing(&document.sketches()[1]), second_sketch_was);
    assert_eq!(document.pattern_that_laid(0, Element::Segment(later)), None);
    assert!(
        (document.body().volume() - volume).abs() < 1e-3,
        "the extrusion after it replays on top, whole"
    );
    assert!(document.undo());
    assert_eq!(document.copies_of(number).len(), 3);
    assert!((document.body().volume() - volume).abs() < 1e-3);
}

#[test]
fn a_trait_drawn_from_a_dropped_copy_s_end_survives_with_its_point() {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(60.0, 5));
    let dropped = segment(document.copies_of(number)[3]);
    let (_, shed) = document.sketches()[0]
        .live_segments()
        .find(|(id, _)| *id == dropped)
        .expect("drawn");
    let end = shed.end;
    let end_at = place(&document.sketches()[0], end);
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::Existing(end),
        end: PointRef::New(DVec2::new(-30.0, -30.0)),
        construction: false,
    });
    let drawn_from_it = document.sketches()[0]
        .live_segments()
        .map(|(id, _)| id)
        .max()
        .expect("a trait");
    let line_was = line(&document.sketches()[0], drawn_from_it);

    change_to(&mut document, number, &ring(60.0, 3));

    let sketch = &document.sketches()[0];
    assert!(
        !sketch.is_drawn(Element::Segment(dropped)),
        "the copy is gone"
    );
    assert!(
        sketch.is_drawn(Element::Point(end)),
        "the point it stood on stays"
    );
    assert_eq!(place(sketch, end), end_at);
    assert_eq!(line(sketch, drawn_from_it), line_was);
    assert_eq!(document.copies_of(number).len(), 2);
}

#[test]
fn a_copy_deleted_by_hand_stays_deleted() {
    for after in [5, 7] {
        let mut document = a_trait_beside_two_centres();
        let number = lay(&mut document, &ring(60.0, 5));
        let deleted = document.copies_of(number)[1];
        let gone_from = line(&document.sketches()[0], segment(deleted));
        erase(&mut document, vec![deleted]);

        change_to(&mut document, number, &ring(60.0, after));

        let sketch = &document.sketches()[0];
        assert!(!sketch.is_drawn(deleted));
        let mut expected = lines(
            a_plain_scratch(&[], &ring(60.0, after))
                .sketches()
                .first()
                .expect("a sketch"),
        );
        let at = expected
            .iter()
            .position(|line| *line == gone_from)
            .expect("that place is on the ring");
        expected.remove(at);
        assert_eq!(lines(sketch), expected);
        assert!(!document.copies_of(number).contains(&deleted));
    }
}

#[test]
fn a_copy_moved_by_hand_goes_back_to_its_place() {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(60.0, 5));
    let moved = segment(document.copies_of(number)[2]);
    let (_, held) = document.sketches()[0]
        .live_segments()
        .find(|(id, _)| *id == moved)
        .expect("drawn");
    document.apply(Operation::MoveMany {
        sketch: 0,
        points: vec![held.start, held.end],
        by: DVec2::new(3.0, 4.0),
    });
    assert_ne!(
        drawn(&document),
        drawn(&a_plain_scratch(&[], &ring(60.0, 5)))
    );

    change_to(&mut document, number, &ring(60.0, 5));

    assert_eq!(
        drawn(&document),
        drawn(&a_plain_scratch(&[], &ring(60.0, 5)))
    );
}

#[test]
fn a_circle_resized_by_hand_goes_back_to_its_original_s_radius() {
    let ring = the_curved_ring(120.0, 3);
    let mut document = a_trait_a_circle_an_arc_and_an_ellipse();
    let number = lay(&mut document, &ring);
    let copy = document
        .copies_of(number)
        .into_iter()
        .find_map(|copy| match copy {
            Element::Circle(id) => Some(id),
            _ => None,
        })
        .expect("a circle among the copies");
    document.apply(Operation::ResizeCircle {
        sketch: 0,
        circle: copy,
        reach: 5.0,
    });
    assert_ne!(drawn(&document), drawn(&laid_from_scratch(&[], &ring)));

    change_to(&mut document, number, &ring);

    assert_eq!(drawn(&document), drawn(&laid_from_scratch(&[], &ring)));
    let (_, circle) = document.sketches()[0]
        .live_circles()
        .find(|(id, _)| *id == copy)
        .expect("the copy is still there");
    assert!((circle.radius - 2.0).abs() < NEAR);
}

#[test]
fn a_copy_held_elsewhere_by_a_dimension_keeps_the_dimension_true() {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(60.0, 5));
    let copies = document.copies_of(number);
    dimension(&mut document, segment(copies[0]), 10.0);
    let (_, held) = document.sketches()[0]
        .live_segments()
        .find(|(id, _)| *id == segment(copies[1]))
        .expect("drawn");
    let target = DimensionTarget::Distance {
        from: Sketch::ORIGIN,
        to: held.end,
    };
    document.apply(Operation::SetDimension {
        sketch: 0,
        target,
        value: 30.0.into(),
        placement: None,
    });

    change_to(&mut document, number, &ring(60.0, 5));

    let sketch = &document.sketches()[0];
    assert!(the_targets(&document).contains(&target));
    let reach = sketch
        .point(Sketch::ORIGIN)
        .distance(sketch.point(held.end));
    assert!(
        (reach - 30.0).abs() < NEAR,
        "held at {reach}, not at the ring"
    );
}

#[test]
fn an_original_added_since_is_copied_at_every_rank_sharing_its_corner() {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(90.0, 4));
    document.apply(a_corner_drawn_from_the_trait());
    let added = Element::Segment(
        document.sketches()[0]
            .live_segments()
            .map(|(id, _)| id)
            .max()
            .expect("a trait"),
    );
    let both = Ring {
        elements: vec![ORIGINAL, added],
        ..ring(90.0, 4)
    };

    change_to(&mut document, number, &both);

    let scratch = a_plain_scratch(
        &[a_corner_drawn_from_the_trait()],
        &Ring {
            elements: vec![ORIGINAL, Element::Segment(SegmentId(1))],
            ..ring(90.0, 4)
        },
    );
    assert_eq!(drawn(&document), drawn(&scratch));
    assert_eq!(
        document.sketches()[0].live_points().count(),
        scratch.sketches()[0].live_points().count(),
        "the copies share their corners as the originals do"
    );
}

#[test]
fn an_original_taken_out_or_deleted_has_its_copies_go() {
    let both = Ring {
        elements: vec![ORIGINAL, Element::Segment(SegmentId(1))],
        ..ring(90.0, 4)
    };

    let mut taken_out = a_trait_beside_two_centres();
    taken_out.apply(a_corner_drawn_from_the_trait());
    let number = lay(&mut taken_out, &both);
    change_to(&mut taken_out, number, &ring(90.0, 4));
    let scratch = a_plain_scratch(&[a_corner_drawn_from_the_trait()], &ring(90.0, 4));
    assert_eq!(drawn(&taken_out), drawn(&scratch));

    let mut deleted = a_trait_beside_two_centres();
    deleted.apply(a_corner_drawn_from_the_trait());
    let number = lay(&mut deleted, &both);
    let erasing = Operation::EraseMany {
        sketch: 0,
        elements: vec![Element::Segment(SegmentId(1))],
        dimensions: Vec::new(),
        constraints: Vec::new(),
    };
    deleted.apply(erasing.clone());
    change_to(&mut deleted, number, &both);
    let scratch = a_plain_scratch(&[a_corner_drawn_from_the_trait(), erasing], &ring(90.0, 4));
    assert_eq!(drawn(&deleted), drawn(&scratch));
}

#[test]
fn an_original_moved_since_has_its_copies_follow() {
    let both = Ring {
        elements: vec![ORIGINAL, Element::Segment(SegmentId(1))],
        ..ring(90.0, 4)
    };
    let drag = Operation::MoveMany {
        sketch: 0,
        points: vec![FAR_END],
        by: DVec2::new(2.0, 3.0),
    };
    let mut document = a_trait_beside_two_centres();
    document.apply(a_corner_drawn_from_the_trait());
    let number = lay(&mut document, &both);
    document.apply(drag.clone());

    change_to(&mut document, number, &both);

    let scratch = a_plain_scratch(&[a_corner_drawn_from_the_trait(), drag], &both);
    assert_eq!(drawn(&document), drawn(&scratch));
}

#[test]
fn a_corner_rounded_since_is_rounded_on_every_copy() {
    let both = Ring {
        elements: vec![ORIGINAL, Element::Segment(SegmentId(1))],
        ..ring(90.0, 4)
    };
    let round = Operation::Fillet {
        sketch: 0,
        corners: vec![Corner::At(PointId(3))],
        radius: 2.0.into(),
        construction: false,
    };
    let mut document = a_trait_beside_two_centres();
    document.apply(a_corner_drawn_from_the_trait());
    let number = lay(&mut document, &both);
    document.apply(round.clone());
    assert_eq!(document.sketches()[0].live_corner_cuts().count(), 1);

    change_to(&mut document, number, &both);

    let scratch = a_plain_scratch(&[a_corner_drawn_from_the_trait(), round], &both);
    assert_eq!(document.sketches()[0].live_corner_cuts().count(), 4);
    assert_eq!(drawn(&document), drawn(&scratch));
}

#[test]
fn a_circle_an_arc_and_an_ellipse_are_changed_as_traits_are() {
    let mut document = a_trait_a_circle_an_arc_and_an_ellipse();
    let number = lay(&mut document, &the_curved_ring(120.0, 3));

    for (degrees, count) in [(72.0, 5), (72.0, 2), (120.0, 3), (-90.0, 4)] {
        let after = the_curved_ring(degrees, count);
        change_to(&mut document, number, &after);
        assert_eq!(
            drawn(&document),
            drawn(&laid_from_scratch(&[], &after)),
            "{count} copies at {degrees}°"
        );
    }
}

#[test]
fn values_that_lay_nothing_leave_the_drawing_untouched() {
    for (degrees, count) in [(60.0, 1), (0.0, 4)] {
        let mut document = a_trait_beside_two_centres();
        let number = lay(&mut document, &ring(90.0, 4));
        let was = drawn(&document);
        let copies = document.copies_of(number);

        let said = change_to(&mut document, number, &ring(degrees, count));

        assert_eq!(said, None);
        assert_eq!(drawn(&document), was, "{count} at {degrees}°");
        assert_eq!(document.copies_of(number), copies);
    }
}

fn a_change_held_by_a_variable(
    name: &str,
    value: f64,
    ring_with: impl Fn(Formula) -> PatternChange,
) -> (PartDocument, u32, u32) {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(90.0, 4));
    document
        .change_variable(VariableChange::Added {
            name: name.to_string(),
            formula: Formula::Number(value),
        })
        .expect("a variable");
    let held = document.variables().read(name).expect("it reads");
    let change = document.history.next_number();
    document.apply(Operation::PatternChange(ring_with(held)));
    (document, number, change)
}

fn broken_under_the_pattern(document: &mut PartDocument, name: &str, number: u32, change: u32) {
    let edited = document.change_variable(VariableChange::Edited {
        variable: VariableId(0),
        name: name.to_string(),
        formula: Formula::Number(if name == "n" { 1.0 } else { 0.0 }),
    });
    let Err(Refused::Breaks(broken)) = edited else {
        panic!("a value that lays nothing is refused, got {edited:?}");
    };
    assert!(broken.contains(&Broken::Operation(number)), "{broken:?}");
    assert!(!broken.contains(&Broken::Operation(change)), "{broken:?}");
}

#[test]
fn a_count_of_one_is_reported_broken_under_the_pattern_s_own_number() {
    let (mut document, number, change) =
        a_change_held_by_a_variable("n", 3.0, |count| PatternChange {
            laid_by: 4,
            sketch: 0,
            elements: vec![ORIGINAL],
            centre: Sketch::ORIGIN,
            degrees: 90.0.into(),
            count,
        });
    assert_eq!(number, 4);

    broken_under_the_pattern(&mut document, "n", number, change);
}

#[test]
fn a_step_of_nothing_is_reported_broken_under_the_pattern_s_own_number() {
    let (mut document, number, change) =
        a_change_held_by_a_variable("step", 60.0, |degrees| PatternChange {
            laid_by: 4,
            sketch: 0,
            elements: vec![ORIGINAL],
            centre: Sketch::ORIGIN,
            degrees,
            count: 4.0.into(),
        });
    assert_eq!(number, 4);

    broken_under_the_pattern(&mut document, "step", number, change);
}

#[test]
fn a_change_past_a_full_turn_is_capped_under_the_pattern_s_own_number() {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(60.0, 6));
    assert!(document.capped_at(number).is_none());

    change_to(&mut document, number, &ring(90.0, 6));

    let capped = document
        .capped_at(number)
        .expect("the step says it lays fewer");
    assert_eq!((capped.asked, capped.laid), (6, 4));
    assert_eq!(
        drawn(&document),
        drawn(&a_plain_scratch(&[], &ring(90.0, 6)))
    );
    assert_eq!(document.copies_of(number).len(), 3);
}

#[test]
fn a_pattern_laid_capped_and_changed_to_a_sound_one_is_capped_no_more() {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(90.0, 6));
    assert!(document.capped_at(number).is_some());

    change_to(&mut document, number, &ring(60.0, 6));

    assert!(document.capped_at(number).is_none());
    assert_eq!(document.copies_of(number).len(), 5);
}

#[test]
fn pattern_that_laid_knows_a_copy_and_a_copy_s_point_never_an_original() {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(90.0, 4));
    document.apply(a_corner_drawn_from_the_trait());
    let copy = segment(document.copies_of(number)[1]);
    let (_, held) = document.sketches()[0]
        .live_segments()
        .find(|(id, _)| *id == copy)
        .expect("drawn");

    assert_eq!(
        document.pattern_that_laid(0, Element::Segment(copy)),
        Some(number)
    );
    assert_eq!(
        document.pattern_that_laid(0, Element::Point(held.end)),
        Some(number)
    );
    assert_eq!(document.pattern_that_laid(0, ORIGINAL), None);
    assert_eq!(
        document.pattern_that_laid(0, Element::Point(PointId(2))),
        None
    );
    assert_eq!(
        document.pattern_that_laid(0, Element::Point(PointId(3))),
        None
    );
    assert_eq!(
        document.pattern_that_laid(0, Element::Segment(SegmentId(4))),
        None,
        "a trait drawn after the pattern is no copy"
    );
    erase(&mut document, vec![Element::Segment(copy)]);
    assert_eq!(document.pattern_that_laid(0, Element::Segment(copy)), None);
    assert_eq!(document.copies_of(number).len(), 2);
}

#[test]
fn a_change_naming_something_else_than_a_pattern_of_that_sketch_is_refused() {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(90.0, 4));
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    let steps = document.history.operations().len();
    let was = drawn(&document);
    let named = |laid_by: u32, sketch: usize| {
        Operation::PatternChange(PatternChange {
            laid_by,
            sketch,
            elements: vec![ORIGINAL],
            centre: Sketch::ORIGIN,
            degrees: 60.0.into(),
            count: 6.0.into(),
        })
    };

    let the_sketch_step = 1;
    for refused in [
        named(the_sketch_step, 0),
        named(999, 0),
        named(number, 1),
        named(number, 7),
    ] {
        assert_eq!(document.apply(refused), None);
        assert_eq!(document.history.operations().len(), steps);
        assert_eq!(drawn(&document), was);
    }
}

fn a_part_with_a_changed_pattern() -> PartDocument {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(60.0, 4));
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(30.0, 10.0)),
        end: PointRef::New(DVec2::new(40.0, 10.0)),
        construction: false,
    });
    change_to(&mut document, number, &ring(45.0, 6));
    change_to(&mut document, number, &ring(60.0, 3));
    document
}

#[test]
fn a_changed_pattern_is_the_same_saved_and_opened_replayed_undone_and_redone() {
    let mut document = a_part_with_a_changed_pattern();
    let was = stands(&document);
    assert_eq!(was.copies.len(), 2);
    let at = "2026-01-02T09:00:00Z".parse().expect("a date");
    let files = Memory::default();

    document
        .save(&files, Path::new("/parts/a.lpart"), at)
        .expect("saved");
    document
        .put_away(&files, Path::new("/parts/b.lpart"), at)
        .expect("put away");
    for path in ["/parts/a.lpart", "/parts/b.lpart"] {
        let opened = PartDocument::load(&files, Path::new(path)).expect("opened");
        assert_eq!(stands(&opened), was, "{path}");
    }

    let replayed = PartState::rebuild(&document.history);
    assert_eq!(drawing(&replayed.sketches[0]), was.drawing);
    assert!(document.undo());
    assert!(document.undo());
    assert!(document.redo());
    assert!(document.redo());
    assert_eq!(stands(&document), was);
}

#[test]
fn a_changed_pattern_written_from_a_variable_is_the_same_once_the_history_is_compacted() {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(60.0, 4));
    document
        .change_variable(VariableChange::Added {
            name: "n".to_string(),
            formula: Formula::Number(3.0),
        })
        .expect("a variable");
    let held = document.variables().read("n").expect("it reads");
    document.apply(Operation::PatternChange(PatternChange {
        laid_by: number,
        sketch: 0,
        elements: vec![ORIGINAL],
        centre: Sketch::ORIGIN,
        degrees: 60.0.into(),
        count: held,
    }));
    let was = stands(&document);
    assert_eq!(was.copies.len(), 2);

    document.compact_history();

    let now = stands(&document);
    assert_eq!(now.drawing, was.drawing);
    assert_eq!(now.copies.len(), 2);
    assert_eq!(now.patterns.len(), 1);
    let values = now.values.expect("the values in effect");
    let before = was.values.expect("the values in effect");
    assert_eq!(
        (values.degrees, values.count),
        (before.degrees, before.count)
    );
    assert_eq!(values.laid_by, now.patterns[0]);
}

fn both_traits() -> Ring {
    Ring {
        elements: vec![ORIGINAL, Element::Segment(SegmentId(1))],
        ..ring(90.0, 4)
    }
}

fn ends_of(document: &PartDocument, element: Element) -> (PointId, PointId) {
    let (_, held) = document.sketches()[0]
        .live_segments()
        .find(|(id, _)| *id == segment(element))
        .expect("drawn");
    (held.start, held.end)
}

#[test]
fn a_neighbour_deleted_by_hand_leaves_the_other_copy_right() {
    let both = both_traits();
    let mut probe = a_trait_beside_two_centres();
    probe.apply(a_corner_drawn_from_the_trait());
    let number = lay(&mut probe, &both);
    let ranks = probe.copies_of(number).len();
    assert!(ranks >= 6, "two traits sharing a corner, three ranks each");

    for deleted in 0..ranks {
        let mut document = a_trait_beside_two_centres();
        document.apply(a_corner_drawn_from_the_trait());
        let number = lay(&mut document, &both);
        let gone = document.copies_of(number)[deleted];
        let gone_from = line(&document.sketches()[0], segment(gone));
        erase(&mut document, vec![gone]);

        change_to(&mut document, number, &both);

        let scratch = a_plain_scratch(&[a_corner_drawn_from_the_trait()], &both);
        let mut expected = lines(&scratch.sketches()[0]);
        let at = expected
            .iter()
            .position(|line| *line == gone_from)
            .expect("that place is on the ring");
        expected.remove(at);
        assert_eq!(lines(&document.sketches()[0]), expected, "copy {deleted}");
        assert!(!document.sketches()[0].is_drawn(gone));
    }
}

#[test]
fn ends_of_copies_merged_by_hand_are_laid_apart_again_at_their_places() {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(90.0, 4));
    let copies = document.copies_of(number);
    let (_, first_end) = ends_of(&document, copies[0]);
    let (_, second_end) = ends_of(&document, copies[1]);
    document.apply(Operation::MergePoints {
        sketch: 0,
        kept: first_end,
        dropped: second_end,
    });
    assert_ne!(
        drawn(&document),
        drawn(&a_plain_scratch(&[], &ring(90.0, 4)))
    );

    change_to(&mut document, number, &ring(90.0, 4));

    assert_eq!(
        drawn(&document),
        drawn(&a_plain_scratch(&[], &ring(90.0, 4)))
    );
    assert_eq!(document.copies_of(number).len(), 3);
}

#[test]
fn an_original_drawn_from_a_copy_s_end_is_copied_at_the_places_a_turn_of_it_gives() {
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &ring(90.0, 4));
    let copy = document.copies_of(number)[0];
    let (_, end) = ends_of(&document, copy);
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::Existing(end),
        end: PointRef::New(DVec2::new(0.0, 30.0)),
        construction: false,
    });
    let drawn_from_it = document.sketches()[0]
        .live_segments()
        .map(|(id, _)| id)
        .max()
        .expect("a trait");
    let lines_were = lines(&document.sketches()[0]);
    let both = Ring {
        elements: vec![ORIGINAL, Element::Segment(drawn_from_it)],
        ..ring(90.0, 4)
    };

    change_to(&mut document, number, &both);

    let sketch = &document.sketches()[0];
    assert_eq!(
        line(sketch, drawn_from_it),
        "0,200000 -> 0,300000",
        "the original stays"
    );
    assert_eq!(
        document.pattern_that_laid(0, Element::Segment(drawn_from_it)),
        None
    );
    let mut expected = lines_were;
    expected.extend(
        [
            "-200000,0 -> -300000,0",
            "0,-200000 -> 0,-300000",
            "200000,0 -> 300000,0",
        ]
        .map(String::from),
    );
    expected.sort();
    assert_eq!(
        lines(sketch),
        expected,
        "earlier copies stay, three are added"
    );
    let once = drawn(&document);
    change_to(&mut document, number, &both);
    assert_eq!(drawn(&document), once, "changing again moves nothing");
}

#[test]
fn a_symmetry_between_an_original_and_its_copy_holds_when_the_pattern_is_changed() {
    let half_turn = ring(180.0, 2);
    let mut document = a_trait_beside_two_centres();
    let number = lay(&mut document, &half_turn);
    let copy = document.copies_of(number)[0];
    let (_, copy_end) = ends_of(&document, copy);
    let rule = Constraint::Symmetric(Symmetry {
        point: PointId(3),
        twin: copy_end,
        axis: ChosenAxis::Sketch(SketchAxis::V),
    });
    document.apply(Operation::Constrain {
        sketch: 0,
        constraint: rule,
    });

    for after in [ring(180.0, 2), ring(-180.0, 2)] {
        change_to(&mut document, number, &after);

        let sketch = &document.sketches()[0];
        assert!(sketch.constraints().contains(&rule), "the rule is kept");
        let (original, twin) = (sketch.point(PointId(3)), sketch.point(copy_end));
        assert!((original.x + twin.x).abs() < NEAR, "{original:?} {twin:?}");
        assert!((original.y - twin.y).abs() < NEAR, "{original:?} {twin:?}");
        assert_eq!(document.copies_of(number), vec![copy]);
    }
}

fn a_rounded_ring() -> (PartDocument, u32) {
    let mut document = a_trait_beside_two_centres();
    document.apply(a_corner_drawn_from_the_trait());
    let number = lay(&mut document, &both_traits());
    document.apply(Operation::Fillet {
        sketch: 0,
        corners: vec![Corner::At(PointId(3))],
        radius: 2.0.into(),
        construction: false,
    });
    change_to(&mut document, number, &both_traits());
    assert_eq!(document.sketches()[0].live_corner_cuts().count(), 4);
    (document, number)
}

fn the_radii(document: &PartDocument) -> Vec<CutShape> {
    document.sketches()[0]
        .live_corner_cuts()
        .map(|(_, cut)| cut.shape)
        .collect()
}

#[test]
fn a_fillet_re_cut_on_the_original_is_re_cut_on_the_copies() {
    let (mut document, number) = a_rounded_ring();
    let reshape = Operation::CutChange(CutChange::Reshape {
        sketch: 0,
        cut: CornerCutId(0),
        value: CutAsked::Fillet(3.0.into()),
    });
    document.apply(reshape.clone());

    change_to(&mut document, number, &both_traits());

    let round = Operation::Fillet {
        sketch: 0,
        corners: vec![Corner::At(PointId(3))],
        radius: 3.0.into(),
        construction: false,
    };
    let scratch = a_plain_scratch(&[a_corner_drawn_from_the_trait(), round], &both_traits());
    assert_eq!(drawn(&document), drawn(&scratch));
    assert_eq!(
        the_radii(&document),
        vec![CutShape::Fillet { radius: 3.0 }; 4]
    );
}

#[test]
fn a_fillet_taken_off_the_original_is_taken_off_the_copies() {
    let (mut document, number) = a_rounded_ring();
    document.apply(Operation::CutChange(CutChange::TakeOff {
        sketch: 0,
        cuts: vec![CornerCutId(0)],
    }));

    change_to(&mut document, number, &both_traits());

    let scratch = a_plain_scratch(&[a_corner_drawn_from_the_trait()], &both_traits());
    assert_eq!(drawn(&document), drawn(&scratch));
    assert_eq!(document.sketches()[0].live_corner_cuts().count(), 0);
}

#[test]
fn a_fillet_taken_off_a_copy_by_hand_stays_off() {
    let (mut document, number) = a_rounded_ring();
    document.apply(Operation::CutChange(CutChange::TakeOff {
        sketch: 0,
        cuts: vec![CornerCutId(2)],
    }));
    assert_eq!(document.sketches()[0].live_corner_cuts().count(), 3);

    change_to(&mut document, number, &both_traits());

    let sketch = &document.sketches()[0];
    assert_eq!(sketch.live_corner_cuts().count(), 3);
    assert!(
        sketch
            .live_corner_cuts()
            .all(|(id, _)| id != CornerCutId(2))
    );
}
