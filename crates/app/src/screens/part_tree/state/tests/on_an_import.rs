//! The tree, the history and the step reader of a part whose first step is an
//! import: what each says of it, and that all three count its steps alike.
//!
//! Closes #1196 — the whole transcription is in
//! `crates/app/tests/making_an_import_editable.rs`; these bullets are the ones
//! the Part panel's presenters hold.
//! - The interface marks the import and the steps on it as experimental — no
//!   test: here, the mark is read off the panel; held in
//!   `crates/app/tests/making_an_import_editable.rs` by
//!   `the_import_and_every_step_on_it_say_they_are_experimental`
//! - from the design: the import is the first box of the step reader, and each
//!   box names its own step — as many boxes as the part has key steps,
//!   `the_step_reader_of_a_part_on_an_import_has_a_box_for_each_key_step_the_import_first`
//! - found in review of the part's half: the reader left the import out, so
//!   that each box read the part to the step before its own, and a step drawn
//!   there went in one place too early — what is read through a box,
//!   `each_box_of_a_part_on_an_import_reads_it_through_the_step_it_names`;
//!   where a step drawn there goes,
//!   `a_step_drawn_while_an_imported_part_is_read_to_a_box_goes_right_after_that_box_s_step`
//! - from the design: the import stands first under « VOLUMES » — the heading
//!   is there though no volume was raised,
//!   `a_part_of_an_import_alone_is_not_empty_and_shows_its_volumes`; the row,
//!   held in `crates/app/tests/making_an_import_editable.rs` by
//!   `the_import_heads_the_volumes_and_has_no_eye`
//! - the import takes no number from the volumes raised on it: the first one is
//!   « Extrusion 1 » in the tree, the history and the reader alike —
//!   `the_first_volume_raised_on_an_import_is_the_first_of_its_kind_everywhere`

use std::path::Path;

use larissa_part::history::StepKind;
use larissa_part::{Files as _, InMemoryFiles};

use super::*;
use crate::screens::part_tree::state::{History, StepReader};

/// What the tree, the history and the reader call the import.
const THE_IMPORT: &str = "Import — bracket.step";

/// The key steps of `an_import_with_steps_on_it`, in the order of the part.
const ITS_STEPS: [&str; 4] = [THE_IMPORT, "Esquisse 1", "Extrusion 1", "Esquisse 2"];

/// Draws a rectangle on XY from `low` to `high` in a sketch of its own, and
/// raises it 10.
fn raise_a_rectangle(document: &mut PartDocument, low: DVec2, high: DVec2) {
    let sketch = document.sketches().len();
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddRectangle {
        sketch,
        corner: PointRef::New(low),
        opposite: PointRef::New(high),
        construction: false,
    });
    document.apply(Operation::Extrude {
        sketch,
        areas: document.areas_at(sketch, &[(low + high) / 2.0]),
        distance: 10.0.into(),
        mode: ExtrusionMode::Add,
    });
}

/// The part `bracket.step` becomes once made editable, nothing done to it
/// since: a block of 30 by 20 by 10.
fn an_import_alone() -> PartDocument {
    let mut drawn = PartDocument::new("Bloc", at("2026-12-23T09:00:00Z"));
    raise_a_rectangle(&mut drawn, DVec2::ZERO, DVec2::new(30.0, 20.0));
    let text = larissa_solid::step::of(drawn.body(), 1.0).expect("the bracket is written");
    let files = InMemoryFiles::default();
    let path = Path::new("/imports/bracket.step");
    files
        .write(path, text.as_bytes())
        .expect("the file is laid");
    PartDocument::imported(&files, path, at("2026-12-23T10:00:00Z"))
        .expect("the bracket's STEP opens")
        .made_editable(at("2026-12-23T10:00:00Z"))
        .expect("the bracket is made editable")
}

/// The same part, a block raised beside the bracket off a sketch of its own,
/// then a sketch with nothing on it.
fn an_import_with_steps_on_it() -> PartDocument {
    let mut document = an_import_alone();
    raise_a_rectangle(&mut document, DVec2::new(40.0, 0.0), DVec2::new(50.0, 10.0));
    document.apply(a_sketch_on_xz());
    document
}

fn a_sketch_on_xz() -> Operation {
    Operation::CreateSketch {
        plane: WorkPlane::XZ,
        on: None,
    }
}

fn names(reader: &StepReader) -> Vec<String> {
    reader.boxes.iter().map(|step| step.name.clone()).collect()
}

#[test]
fn the_step_reader_of_a_part_on_an_import_has_a_box_for_each_key_step_the_import_first() {
    let document = an_import_with_steps_on_it();

    let reader = StepReader::of(&document, &french());

    let boxes: Vec<(StepKind, &str)> = reader
        .boxes
        .iter()
        .map(|step| (step.kind, step.name.as_str()))
        .collect();
    assert_eq!(
        boxes,
        [
            (StepKind::Import, THE_IMPORT),
            (StepKind::Sketch, "Esquisse 1"),
            (StepKind::Extrusion, "Extrusion 1"),
            (StepKind::Sketch, "Esquisse 2"),
        ],
        "the reader's boxes are not the part's {} key steps in its order, the import first",
        document.history.key_steps().count(),
    );
}

/// The reading point is a rank among the history's key steps, and the reader
/// hands over the rank of the box clicked: the two have to count alike.
#[test]
fn each_box_of_a_part_on_an_import_reads_it_through_the_step_it_names() {
    let document = an_import_with_steps_on_it();
    let lang = french();
    let boxes = StepReader::of(&document, &lang).boxes.len();

    let read: Vec<(String, Vec<usize>, f64)> = (0..boxes)
        .map(|rank| {
            let mut viewport = ViewportState::default();
            viewport.read_to(rank, boxes);
            let reader = StepReader::seen(&document, &viewport, &lang);
            let named = reader.boxes.iter().find(|step| step.current);
            let through = (0..document.history.key_steps().count())
                .rev()
                .find(|&step| viewport.reads_through(step))
                .expect("the first key step is always read");
            let shown = document.shown_through(&Default::default(), through);
            (
                named.map(|step| step.name.clone()).unwrap_or_default(),
                viewport.sketches_read(&document),
                shown.body.volume().round(),
            )
        })
        .collect();

    let expected = [
        (THE_IMPORT, vec![], 6000.0),
        ("Esquisse 1", vec![0], 6000.0),
        ("Extrusion 1", vec![0], 7000.0),
        ("Esquisse 2", vec![0, 1], 7000.0),
    ]
    .map(|(name, sketches, volume)| (name.to_string(), sketches, volume));
    assert_eq!(
        read, expected,
        "a box does not read the part through the step it names, as (the box read to, the \
         sketches read, the volume shown in mm³)",
    );
}

#[test]
fn a_step_drawn_while_an_imported_part_is_read_to_a_box_goes_right_after_that_box_s_step() {
    let lang = french();
    let boxes = StepReader::of(&an_import_with_steps_on_it(), &lang)
        .boxes
        .len();

    let drawn: Vec<(String, Vec<String>, Option<String>)> = (0..boxes)
        .map(|rank| {
            let mut document = an_import_with_steps_on_it();
            let mut viewport = ViewportState::default();
            viewport.read_to(rank, boxes);
            let read_to = names(&StepReader::of(&document, &lang))[rank].clone();
            viewport.record_where_read(&mut document, a_sketch_on_xz());
            let reader = StepReader::seen(&document, &viewport, &lang);
            let current = reader.boxes.iter().find(|step| step.current);
            (
                read_to,
                names(&reader),
                current.map(|step| step.name.clone()),
            )
        })
        .collect();

    let expected: Vec<(String, Vec<String>, Option<String>)> = ITS_STEPS
        .iter()
        .enumerate()
        .map(|(rank, read_to)| {
            let mut steps = ITS_STEPS.map(str::to_string).to_vec();
            steps.insert(rank + 1, "Esquisse 3".to_string());
            (read_to.to_string(), steps, Some("Esquisse 3".to_string()))
        })
        .collect();
    assert_eq!(
        drawn, expected,
        "a sketch drawn while the part is read to a box does not go right after that box's \
         step and become the one read to, as (the box read to, the boxes after, the one read \
         to after)",
    );
}

#[test]
fn a_part_of_an_import_alone_is_not_empty_and_shows_its_volumes() {
    let tree = PartTree::of(&an_import_alone(), &french());

    assert!(
        !tree.is_empty(),
        "a part holding an import is said to hold nothing yet",
    );
    assert_eq!(
        tree.rubrics(),
        [Rubric::Sketches, Rubric::Volumes, Rubric::Variables],
        "the import has no heading to stand under",
    );
}

#[test]
fn the_first_volume_raised_on_an_import_is_the_first_of_its_kind_everywhere() {
    let document = an_import_with_steps_on_it();
    let lang = french();
    let is_a_volume = |name: &String| name.starts_with("Extrusion ");

    let tree: Vec<String> = PartTree::of(&document, &lang)
        .bodies
        .into_iter()
        .map(|body| body.name)
        .filter(is_a_volume)
        .collect();
    let history: Vec<String> = History::of(&document, &lang)
        .lines
        .into_iter()
        .map(|line| line.name)
        .filter(is_a_volume)
        .collect();
    let mut reader = names(&StepReader::of(&document, &lang));
    reader.retain(is_a_volume);

    assert_eq!(
        [tree, history, reader],
        [["Extrusion 1"]; 3].map(|named| named.map(str::to_string).to_vec()),
        "the volume raised on an import is not « Extrusion 1 » in the tree, the history and \
         the reader alike",
    );
}
