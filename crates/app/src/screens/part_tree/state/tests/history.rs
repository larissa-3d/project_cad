//! What the history at the bottom of the Part panel lists, worked out from the
//! part with no window.
//!
//! Closes #735 — the whole transcription is here; the bullets only the panel
//! drawn shows are transcribed again, checked, in
//! `crates/app/tests/the_history.rs`.
//! - At the bottom of the Part panel, « ▸ Historique · N actions » is folded by
//!   default; a click on it unfolds it, and H folds and unfolds it — the count,
//!   every line listed undone or not, `every_action_is_a_line_numbered_from_one_and_counted`
//!   and `a_single_action_is_counted_in_the_singular`; the folding, held in
//!   `crates/app/tests/the_history.rs` by
//!   `the_history_sits_folded_at_the_bottom_of_the_part_panel`,
//!   `a_click_on_the_history_header_unfolds_it` and
//!   `h_folds_and_unfolds_the_history`
//! - Unfolded, it is a flat list with no groups per step, at most 230 px high
//!   and scrolling. Each line shows the number in monospace and the name, with
//!   the detail on a second line (« 120 × 80 mm »,
//!   « ajout de matière · 10 mm ») — one list, one line per action, a
//!   section's step taking no line and no number,
//!   `every_action_is_a_line_numbered_from_one_and_counted`,
//!   `a_section_takes_no_line_and_no_number_in_the_history`; the names and
//!   details of screen 06, decided by Tom on 2026-11-10 — a name numbered per
//!   kind for a sketch and an extrusion, a short detail —
//!   `the_history_reads_the_first_three_lines_of_screen_06`,
//!   `a_sketch_on_a_face_and_a_circle_read_as_on_screen_06`,
//!   `a_cut_reads_removing_matter_and_its_depth`, a sketch and a volume named
//!   as their rows above name them,
//!   `a_sketch_and_a_volume_read_the_names_their_rows_in_the_part_panel_give_them`;
//!   the kinds the screen does not show keep their name and are given a short
//!   detail in the same spirit, which nothing pins; the two lines, the 230 px
//!   and the scrolling, held in `crates/app/tests/the_history.rs` by
//!   `an_unfolded_line_reads_its_name_above_its_detail` and
//!   `a_long_history_unfolds_no_taller_than_230_points`; the monospace number
//!   is the font it is painted in, which neither the presenter nor the
//!   accessibility tree carries
//! - A click on a line goes back to that action, as today; undone lines stay
//!   dimmed — what an undone line is, `an_undone_action_stays_listed_and_reads_undone`;
//!   the click, held in `crates/app/tests/the_history.rs` by
//!   `a_click_on_a_line_puts_the_part_back_to_that_action`; the dimming is the
//!   colour the view paints from that flag, which no assertion here reaches
//! - « Modifier l'esquisse » stays on the right click of a sketch's line — no
//!   test: here, the menu is the view's; held in
//!   `crates/app/tests/the_history.rs` by
//!   `a_right_click_on_a_sketch_s_line_offers_to_edit_it_and_reopens_it`
//! - « Compacter l'historique… » is a quiet link at the bottom of the unfolded
//!   list, and its confirmation stays — no test: here, the link and its
//!   question are the view's; held in `crates/app/tests/the_history.rs` by
//!   `the_compact_link_at_the_bottom_asks_before_compacting`
//! - The separate history panel is gone — no test: here, the presenter never
//!   drew a panel; held in `crates/app/tests/the_history.rs` by
//!   `no_history_panel_of_its_own_opens_beside_the_part`
//! - `rewind_to`, undo, redo and compacting behave as before — no test: here;
//!   the document's own are unchanged and held by `rewinding_reproduces_the_earlier_state`
//!   in `crates/part/tests/replaying.rs`, `one_undo_takes_back_everything_one_gesture_laid`
//!   and `compacting_a_gesture_keeps_everything_it_laid` in
//!   `crates/part/tests/a_gesture_is_undone_whole.rs`, among others; reached
//!   from the panel, in `crates/app/tests/the_history.rs`
//! - found in review: a sketch named in a detail counts from one, as its
//!   line and its row do —
//!   `a_detail_names_its_sketch_counting_from_one_as_the_line_above_it_does`
//! - found in review: an undone sketch's line offers no sketch to reopen —
//!   `an_undone_sketch_s_line_offers_no_sketch_to_reopen`
//! - found in review: a revolution reads « Révolution N » and its mode and
//!   turn — `a_revolution_reads_its_rank_and_how_far_it_turned`
//!
//! Closes #920 — the whole transcription is in
//! `crates/part/tests/an_edge_is_chamfered_or_rounded.rs`; these bullets are
//! what the history's line says of the step.
//! - An edge chosen, a value typed and « Appliquer » pressed, the part is
//!   chamfered or rounded on that edge and one new line appears in the
//!   history — the line, « Arête chanfreinée » or « Arête arrondie » under
//!   the next number —
//!   `a_chamfered_or_rounded_edge_reads_its_size_or_both_values_when_the_kernel_reduced_it`
//! - When the kernel reduced the value, that history line reads both values,
//!   as « 5 mm demandé, 2 mm appliqué »; otherwise only the value — read in
//!   the line's detail, which is where every other line says its size —
//!   `a_chamfered_or_rounded_edge_reads_its_size_or_both_values_when_the_kernel_reduced_it`
//!
//! Closes #979 — the whole transcription is in
//! `crates/app/tests/several_edges_in_one_step.rs`; found on rendered frames,
//! beyond the issue's eight:
//! - a step of several edges reads how many it holds, « 4 arêtes arrondies »
//!   or « 3 arêtes chanfreinées », then its size or both values as a step of
//!   one does; a step of one edge reads as before —
//!   `a_blend_of_several_edges_reads_how_many_edges_it_holds_then_its_size_or_both_values`
//!
//! Closes #1034.
//! - Erasing one trait of a held mirror's pair shows a history line counting
//!   both traits — `erasing_one_trait_of_a_mirrored_pair_reads_both_traits_erased`
//! - An erase with no twin reads as it does today —
//!   `erasing_a_trait_with_no_twin_reads_as_it_always_has`
//!
//! Closes #931, the history line of criterion 3.
//! - The history keeps one line for a circular pattern, reading the new values
//!   once it is changed, and a change is not counted among the actions —
//!   `a_pattern_changed_reads_its_new_values_on_its_one_line`,
//!   `a_pattern_changed_is_not_counted_in_the_actions`
//! - Going back to the pattern's line keeps the change, and the line standing
//!   current is the right one, after an undo of the change and with steps laid
//!   between the pattern and its change —
//!   `going_back_to_the_pattern_s_line_keeps_the_change`,
//!   `after_an_undo_of_the_change_the_pattern_s_line_is_current_and_reads_its_former_values`,
//!   `a_change_belongs_to_the_line_before_it_whatever_stands_between_it_and_the_pattern`

use larissa_part::history::{BlendShape, MirrorAsked};
use larissa_sketch::ChosenAxis;

use super::*;
use crate::screens::part_tree::state::History;

fn numbers(history: &History) -> Vec<usize> {
    history.lines.iter().map(|line| line.number).collect()
}

#[test]
fn every_action_is_a_line_numbered_from_one_and_counted() {
    let history = History::of(&a_part(), &french());

    assert_eq!(
        numbers(&history),
        [1, 2, 3, 4, 5],
        "a sketch, a rectangle, a dimension, an extrusion and a second sketch \
         are five actions, one line each, numbered as the list reads",
    );
    assert_eq!(history.actions, "5 actions");
}

#[test]
fn an_undone_action_stays_listed_and_reads_undone() {
    let mut document = a_part();
    document.undo();
    document.undo();

    let history = History::of(&document, &french());

    let undone: Vec<(usize, bool)> = history
        .lines
        .iter()
        .map(|line| (line.number, line.undone))
        .collect();
    assert_eq!(
        undone,
        [(1, false), (2, false), (3, false), (4, true), (5, true)],
        "two undos leave the extrusion and the second sketch listed, undone",
    );
    assert_eq!(history.actions, "5 actions");
}

#[test]
fn a_section_takes_no_line_and_no_number_in_the_history() {
    let mut document = a_part();
    document.apply(Operation::SaveSection(SectionAsked {
        plane: WorkPlane::YZ,
        on: None,
        offset: 5.0,
        behind: SideDrawing::SeeThrough,
        in_front: SideDrawing::Opaque,
        tilt_about_u_degrees: 0.0,
        tilt_about_v_degrees: 0.0,
        pivot: DVec3::ZERO,
    }));
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::YZ,
        on: None,
    });

    let history = History::of(&document, &french());

    assert_eq!(
        numbers(&history),
        [1, 2, 3, 4, 5, 6],
        "the section kept between the second and the third sketch is a way of \
         looking, not an action",
    );
    assert_eq!(history.actions, "6 actions");
}

/// The part of screen 06: a 120 × 80 rectangle on XY raised 10 mm, then a
/// sketch on its top face holding a circle 24 across, raised 30 mm.
fn the_part_of_screen_06() -> PartDocument {
    let mut document = PartDocument::new("Test", at("2026-01-02T09:00:00Z"));
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::new(120.0, 80.0)),
        construction: false,
    });
    raise(&mut document, 0, 10.0, ExtrusionMode::Add);
    a_circle_on_the_top_face(&mut document);
    raise(&mut document, 1, 30.0, ExtrusionMode::Add);
    document
}

fn raise(document: &mut PartDocument, sketch: usize, distance: f64, mode: ExtrusionMode) {
    let areas = document.areas_at(sketch, &[DVec2::new(60.0, 40.0)]);
    document.apply(Operation::Extrude {
        sketch,
        areas,
        distance: distance.into(),
        mode,
    });
}

/// A sketch laid on the top face of the 10 mm block, and a circle 24 across
/// in its middle.
fn a_circle_on_the_top_face(document: &mut PartDocument) {
    document.apply(Operation::CreateSketch {
        plane: WorkPlane {
            origin: DVec3::new(0.0, 0.0, 10.0),
            u: DVec3::X,
            v: DVec3::Y,
        },
        on: Some(FaceAnchor {
            face: 0,
            up: DVec3::Y,
        }),
    });
    document.apply(Operation::AddCircle {
        sketch: 1,
        center: PointRef::New(DVec2::new(60.0, 40.0)),
        radius: 12.0,
        rim: Vec::new(),
        construction: false,
    });
}

fn read(history: &History) -> Vec<(usize, &str, &str)> {
    history
        .lines
        .iter()
        .map(|line| (line.number, line.name.as_str(), line.detail.as_str()))
        .collect()
}

#[test]
fn the_history_reads_the_first_three_lines_of_screen_06() {
    let history = History::of(&the_part_of_screen_06(), &french());

    assert_eq!(
        read(&history)[..3],
        [
            (1, "Esquisse 1", "Plan XY"),
            (2, "Rectangle", "120 × 80 mm"),
            (3, "Extrusion 1", "ajout de matière · 10 mm"),
        ],
    );
}

#[test]
fn a_sketch_on_a_face_and_a_circle_read_as_on_screen_06() {
    let history = History::of(&the_part_of_screen_06(), &french());

    assert_eq!(
        read(&history)[3..],
        [
            (4, "Esquisse 2", "Face de la pièce"),
            (5, "Cercle", "Ø 24 mm"),
            (6, "Extrusion 2", "ajout de matière · 30 mm"),
        ],
    );
}

#[test]
fn a_sketch_and_a_volume_read_the_names_their_rows_in_the_part_panel_give_them() {
    let document = the_part_of_screen_06();
    let lang = french();
    let history = History::of(&document, &lang);
    let tree = PartTree::of(&document, &lang);

    let named = |number: usize| history.lines[number - 1].name.as_str();
    assert_eq!(
        [named(1), named(3), named(4), named(6)],
        [
            tree.sketches[0].name.as_str(),
            tree.bodies[0].name.as_str(),
            tree.sketches[1].name.as_str(),
            tree.bodies[1].name.as_str(),
        ],
        "the history and the rows above it call one sketch or one volume by \
         two names",
    );
}

#[test]
fn a_cut_reads_removing_matter_and_its_depth() {
    let mut document = PartDocument::new("Test", at("2026-01-02T09:00:00Z"));
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::new(120.0, 80.0)),
        construction: false,
    });
    raise(&mut document, 0, 10.0, ExtrusionMode::Add);
    a_circle_on_the_top_face(&mut document);
    raise(&mut document, 1, 5.0, ExtrusionMode::Cut);

    let history = History::of(&document, &french());

    assert_eq!(
        read(&history)[5],
        (6, "Extrusion 2", "enlèvement de matière · 5 mm"),
    );
}

#[test]
fn a_single_action_is_counted_in_the_singular() {
    let mut document = PartDocument::new("Test", at("2026-01-02T09:00:00Z"));
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });

    assert_eq!(History::of(&document, &french()).actions, "1 action");
}

#[test]
fn a_detail_names_its_sketch_counting_from_one_as_the_line_above_it_does() {
    let mut document = the_part_of_screen_06();
    document.apply(Operation::AddPoint {
        sketch: 1,
        position: DVec2::new(30.0, 20.0),
        on: Vec::new(),
    });
    let mut one_sketch = PartDocument::new("Test", at("2026-01-02T09:00:00Z"));
    one_sketch.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    one_sketch.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::ZERO),
        end: PointRef::New(DVec2::new(40.0, 0.0)),
        construction: false,
    });

    let segment = &History::of(&one_sketch, &french()).lines[1];
    let point = History::of(&document, &french())
        .lines
        .last()
        .cloned()
        .expect("the point's line");

    assert!(
        segment.detail.starts_with("Esquisse 1 · "),
        "a trait of « Esquisse 1 » reads {:?}",
        segment.detail,
    );
    assert!(
        point.detail.starts_with("Esquisse 2 · "),
        "a point of « Esquisse 2 » reads {:?}",
        point.detail,
    );
}

#[test]
fn an_undone_sketch_s_line_offers_no_sketch_to_reopen() {
    let mut document = a_part();
    document.undo();

    let history = History::of(&document, &french());

    let offered: Vec<(usize, Option<usize>)> = history
        .lines
        .iter()
        .filter(|line| line.name.starts_with("Esquisse"))
        .map(|line| (line.number, line.sketch))
        .collect();
    assert_eq!(
        offered,
        [(1, Some(0)), (5, None)],
        "the second sketch, undone, has nothing left to reopen",
    );
}

#[test]
fn a_revolution_reads_its_rank_and_how_far_it_turned() {
    let mut document = PartDocument::new("Test", at("2026-01-02T09:00:00Z"));
    a_ball(&mut document, DVec3::ZERO, 4.0);

    let history = History::of(&document, &french());

    assert_eq!(
        read(&history).last().copied(),
        Some((4, "Révolution 1", "ajout de matière · 360°")),
    );
}

/// The block of screen 06, 120 along X, 80 along Y and 10 high, its edge
/// between the top and the front chamfered or rounded by `size`.
fn the_block_of_screen_06_with_its_top_front_edge(shape: BlendShape, size: f64) -> PartDocument {
    let mut document = PartDocument::new("Test", at("2026-01-02T09:00:00Z"));
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::new(120.0, 80.0)),
        construction: false,
    });
    raise(&mut document, 0, 10.0, ExtrusionMode::Add);
    let edge = document
        .body()
        .drawn_edges()
        .into_iter()
        .find(|edge| {
            edge.points
                .iter()
                .all(|point| point.y.abs() < 1e-9 && (point.z - 10.0).abs() < 1e-9)
        })
        .expect("the edge between the top and the front")
        .name;
    document.apply(Operation::Blend {
        edges: vec![edge],
        shape,
        size: size.into(),
    });
    document
}

#[test]
fn a_chamfered_or_rounded_edge_reads_its_size_or_both_values_when_the_kernel_reduced_it() {
    for (shape, name) in [
        (BlendShape::Chamfer, "Arête chanfreinée"),
        (BlendShape::Fillet, "Arête arrondie"),
    ] {
        let fits = the_block_of_screen_06_with_its_top_front_edge(shape, 2.0);
        assert_eq!(
            read(&History::of(&fits, &french()))[3..],
            [(4, name, "2 mm")],
            "{shape:?} of 2 on an edge whose front is 10 high",
        );

        let reduced = the_block_of_screen_06_with_its_top_front_edge(shape, 50.0);
        assert_eq!(
            read(&History::of(&reduced, &french()))[3..],
            [(4, name, "50 mm demandé, 10 mm appliqué")],
            "{shape:?} of 50 on an edge whose front is 10 high",
        );
    }
}

/// The block of screen 06 with the edges of its top chamfered or rounded
/// together by `size`: all four, or the three but the back one.
fn the_block_of_screen_06_with_its_top_edges(
    shape: BlendShape,
    size: f64,
    all_four: bool,
) -> PartDocument {
    let mut document = PartDocument::new("Test", at("2026-01-02T09:00:00Z"));
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::new(120.0, 80.0)),
        construction: false,
    });
    raise(&mut document, 0, 10.0, ExtrusionMode::Add);
    let edges: Vec<_> = document
        .body()
        .drawn_edges()
        .into_iter()
        .filter(|edge| {
            edge.points
                .iter()
                .all(|point| (point.z - 10.0).abs() < 1e-9)
                && (all_four
                    || edge
                        .points
                        .iter()
                        .any(|point| (point.y - 80.0).abs() > 1e-9))
        })
        .map(|edge| edge.name)
        .collect();
    assert_eq!(
        edges.len(),
        if all_four { 4 } else { 3 },
        "the top edges blended"
    );
    let outcome = document.apply(Operation::Blend {
        edges,
        shape,
        size: size.into(),
    });
    assert_eq!(
        outcome, None,
        "{shape:?} of {size} on the top edges is built"
    );
    document
}

#[test]
fn a_blend_of_several_edges_reads_how_many_edges_it_holds_then_its_size_or_both_values() {
    for (shape, four, three) in [
        (
            BlendShape::Chamfer,
            "4 arêtes chanfreinées",
            "3 arêtes chanfreinées",
        ),
        (
            BlendShape::Fillet,
            "4 arêtes arrondies",
            "3 arêtes arrondies",
        ),
    ] {
        let fits = the_block_of_screen_06_with_its_top_edges(shape, 2.0, true);
        assert_eq!(
            read(&History::of(&fits, &french()))[3..],
            [(4, four, "2 mm")],
            "{shape:?} of 2 on the four top edges of a block 10 high",
        );

        let fits = the_block_of_screen_06_with_its_top_edges(shape, 2.0, false);
        assert_eq!(
            read(&History::of(&fits, &french()))[3..],
            [(4, three, "2 mm")],
            "{shape:?} of 2 on three top edges of a block 10 high",
        );

        let reduced = the_block_of_screen_06_with_its_top_edges(shape, 50.0, true);
        assert_eq!(
            read(&History::of(&reduced, &french()))[3..],
            [(4, four, "50 mm demandé, 10 mm appliqué")],
            "{shape:?} of 50 on the four top edges of a block 10 high",
        );
    }
}

fn a_trait(document: &mut PartDocument, from: DVec2, to: DVec2) {
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(from),
        end: PointRef::New(to),
        construction: false,
    });
}

/// A trait east of the V axis, held mirrored across it, then two traits above
/// it held parallel and mirrored by nothing.
fn a_sketch_with_a_mirrored_pair_and_a_parallel_pair() -> PartDocument {
    let mut document = PartDocument::new("Test", at("2026-01-02T09:00:00Z"));
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    a_trait(&mut document, DVec2::new(2.0, 1.0), DVec2::new(6.0, 1.0));
    document.apply(Operation::HeldMirror(MirrorAsked {
        sketch: 0,
        elements: vec![Element::Segment(SegmentId(0))],
        axis: ChosenAxis::Sketch(SketchAxis::V),
    }));
    let alone = document.sketches()[0].segments().len();
    a_trait(&mut document, DVec2::new(2.0, 5.0), DVec2::new(6.0, 5.0));
    a_trait(&mut document, DVec2::new(2.0, 8.0), DVec2::new(6.0, 9.0));
    document.apply(Operation::Constrain {
        sketch: 0,
        constraint: Constraint::Parallel {
            first: SegmentId(alone),
            second: SegmentId(alone + 1),
        },
    });
    document
}

fn erased_traits(document: &PartDocument) -> Vec<SegmentId> {
    let sketch = &document.sketches()[0];
    (0..sketch.segments().len())
        .map(SegmentId)
        .filter(|segment| sketch.is_erased_segment(*segment))
        .collect()
}

fn erase_the_traits(document: &mut PartDocument, segments: &[SegmentId]) {
    document.apply(Operation::EraseMany {
        sketch: 0,
        elements: segments.iter().copied().map(Element::Segment).collect(),
        dimensions: Vec::new(),
        constraints: Vec::new(),
    });
}

fn the_last_line(document: &PartDocument) -> (String, String) {
    let history = History::of(document, &french());
    let line = history.lines.last().expect("the erase's line");
    (line.name.clone(), line.detail.clone())
}

#[test]
fn erasing_one_trait_of_a_mirrored_pair_reads_both_traits_erased() {
    let mut one_selected = a_sketch_with_a_mirrored_pair_and_a_parallel_pair();
    erase_the_traits(&mut one_selected, &[SegmentId(0)]);
    let pair = erased_traits(&one_selected);
    assert_eq!(
        pair.len(),
        2,
        "the twin did not go with its trait: {pair:?}"
    );
    let mut both_selected = a_sketch_with_a_mirrored_pair_and_a_parallel_pair();
    erase_the_traits(&mut both_selected, &pair);

    let (name, detail) = the_last_line(&one_selected);

    assert_eq!(
        detail, "Esquisse 1 · 2 tracé(s), 0 cote(s), 0 contrainte(s)",
        "one trait of a mirrored pair erased takes its twin along, and the line \
         reads only the one selected",
    );
    assert_eq!(
        (name, detail),
        the_last_line(&both_selected),
        "one trait of a mirrored pair erased reads otherwise than the pair \
         selected and erased together",
    );
}

#[test]
fn erasing_a_trait_with_no_twin_reads_as_it_always_has() {
    let mut document = a_sketch_with_a_mirrored_pair_and_a_parallel_pair();
    let alone = SegmentId(document.sketches()[0].segments().len() - 2);
    assert!(
        document.sketches()[0]
            .constraints()
            .iter()
            .any(|rule| matches!(rule, Constraint::Parallel { .. })),
        "the trait to erase holds no rule",
    );
    erase_the_traits(&mut document, &[alone]);
    assert_eq!(
        erased_traits(&document),
        [alone],
        "a trait no mirror speaks of took another along"
    );

    assert_eq!(
        the_last_line(&document),
        (
            "Trait supprimé".to_string(),
            "Esquisse 1 · 1 tracé(s), 0 cote(s), 0 contrainte(s)".to_string()
        ),
        "a trait no mirror speaks of, holding a rule nobody selected, erased \
         beside a mirrored pair left untouched",
    );
}

const THE_RING_AS_LAID: (f64, f64) = (90.0, 4.0);
const THE_RING_CHANGED: (f64, f64) = (60.0, 6.0);

fn a_sketch_with_a_trait() -> PartDocument {
    let mut document = PartDocument::new("Test", at("2026-01-02T09:00:00Z"));
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    a_trait(&mut document, DVec2::new(10.0, 0.0), DVec2::new(20.0, 0.0));
    document
}

fn the_ring((degrees, count): (f64, f64)) -> Operation {
    Operation::CircularPattern {
        sketch: 0,
        elements: vec![Element::Segment(SegmentId(0))],
        centre: larissa_sketch::Sketch::ORIGIN,
        degrees: degrees.into(),
        count: count.into(),
    }
}

fn change_the_ring(document: &mut PartDocument, (degrees, count): (f64, f64)) {
    let laid_by = *document
        .patterns_of(0)
        .last()
        .expect("the pattern is in effect");
    document.apply(Operation::PatternChange(
        larissa_part::history::PatternChange {
            laid_by,
            sketch: 0,
            elements: vec![Element::Segment(SegmentId(0))],
            centre: larissa_sketch::Sketch::ORIGIN,
            degrees: degrees.into(),
            count: count.into(),
        },
    ));
}

fn a_ring_laid(values: (f64, f64)) -> PartDocument {
    let mut document = a_sketch_with_a_trait();
    document.apply(the_ring(values));
    document
}

/// The line of the pattern, whatever stands after it.
fn the_ring_s_line(history: &History) -> &super::super::history::HistoryLine {
    history
        .lines
        .iter()
        .find(|line| line.name == "Réseau circulaire")
        .expect("the pattern has its line")
}

#[test]
fn a_pattern_changed_reads_its_new_values_on_its_one_line() {
    let mut document = a_ring_laid(THE_RING_AS_LAID);
    let before = History::of(&document, &french()).lines.len();
    change_the_ring(&mut document, THE_RING_CHANGED);

    let history = History::of(&document, &french());

    let from_scratch = History::of(&a_ring_laid(THE_RING_CHANGED), &french());
    assert_eq!(history.lines.len(), before, "the change takes no line");
    assert_eq!(
        history
            .lines
            .iter()
            .filter(|line| line.name == "Réseau circulaire")
            .count(),
        1,
        "one line for the pattern, none for its change: {:?}",
        read(&history),
    );
    assert_eq!(
        the_ring_s_line(&history).detail,
        the_ring_s_line(&from_scratch).detail,
        "the line reads the values in effect, as if the pattern had been laid with them",
    );
    assert!(
        the_ring_s_line(&history).detail.contains("6 fois"),
        "the new count is read: {:?}",
        the_ring_s_line(&history).detail,
    );
}

#[test]
fn a_pattern_changed_is_not_counted_in_the_actions() {
    let mut document = a_ring_laid(THE_RING_AS_LAID);
    let laid = History::of(&document, &french()).actions;
    assert_eq!(laid, "3 actions");
    change_the_ring(&mut document, THE_RING_CHANGED);

    let history = History::of(&document, &french());

    assert_eq!(history.actions, laid, "the list counts what it lists");
    assert_eq!(
        History::actions_of(&document, &french()),
        Some(laid),
        "and so does the folded header"
    );
    assert_eq!(numbers(&history), [1, 2, 3]);
}

#[test]
fn going_back_to_the_pattern_s_line_keeps_the_change() {
    let mut document = a_ring_laid(THE_RING_AS_LAID);
    change_the_ring(&mut document, THE_RING_CHANGED);
    let applied = document.history.applied();

    let history = History::of(&document, &french());

    let line = the_ring_s_line(&history);
    assert_eq!(
        line.back_to, applied,
        "going back to the pattern's line leaves the change applied"
    );
    assert!(
        line.current,
        "the part stands just after the pattern's line"
    );
    document.rewind_to(line.back_to);
    assert_eq!(
        the_ring_s_line(&History::of(&document, &french())).detail,
        line.detail,
        "and the values it read are still read"
    );
}

#[test]
fn after_an_undo_of_the_change_the_pattern_s_line_is_current_and_reads_its_former_values() {
    let mut document = a_ring_laid(THE_RING_AS_LAID);
    let as_laid = the_ring_s_line(&History::of(&document, &french()))
        .detail
        .clone();
    change_the_ring(&mut document, THE_RING_CHANGED);
    document.undo();

    let history = History::of(&document, &french());

    let line = the_ring_s_line(&history);
    assert_eq!(
        line.detail, as_laid,
        "the change is undone: the former values"
    );
    assert!(
        line.current,
        "the part stands right after the pattern's line"
    );
    assert!(!line.undone, "the pattern itself is still in effect");
    assert_eq!(
        history.actions, "3 actions",
        "an undone change is no action"
    );
    assert_eq!(line.back_to, document.history.applied());
}

#[test]
fn a_change_belongs_to_the_line_before_it_whatever_stands_between_it_and_the_pattern() {
    let mut document = a_ring_laid(THE_RING_AS_LAID);
    a_trait(&mut document, DVec2::new(30.0, 0.0), DVec2::new(40.0, 0.0));
    change_the_ring(&mut document, THE_RING_CHANGED);
    let applied = document.history.applied();

    let history = History::of(&document, &french());

    assert_eq!(numbers(&history), [1, 2, 3, 4], "no line for the change");
    let (pattern, after) = (&history.lines[2], &history.lines[3]);
    assert_eq!(pattern.name, "Réseau circulaire");
    assert!(
        after.current && !pattern.current,
        "the part stands after the line just before the change, the trait: {:?}",
        history
            .lines
            .iter()
            .map(|line| line.current)
            .collect::<Vec<_>>(),
    );
    assert_eq!(after.back_to, applied, "going back to it keeps the change");
    assert!(
        pattern.detail.contains("6 fois"),
        "the pattern's line reads the values in effect: {:?}",
        pattern.detail
    );
    document.rewind_to(pattern.back_to);
    let rewound = History::of(&document, &french());
    assert!(
        rewound.lines[2].current && rewound.lines[2].detail.contains("4 fois"),
        "going back to the pattern's line, before the trait that stands between, \
         leaves the change after it, taken back: the line reads the values it was laid with: {:?}",
        rewound.lines[2],
    );
}
