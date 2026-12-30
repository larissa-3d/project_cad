//! What the file says of the names an earlier step moved: little for a part with
//! many such changes, and nothing for one with none.
//!
//! Beyond the *Done when* of #1435, which
//! `a_name_stays_on_its_thing_when_an_earlier_step_changes.rs` transcribes:
//! - many changes, a name laid after each, weigh little more than the same with
//!   none of them under a name: what is said is what differs, never how many faces
//!   every step made — `many_changes_beneath_weigh_little`
//! - with no step that ever makes another number of faces, the part is written as
//!   it was before, to the byte —
//!   `a_part_whose_steps_keep_their_faces_is_written_as_it_was`
//! - nor is anything said where no name is counted among the faces that changed, or
//!   once the change is undone — `a_hole_no_name_feels_says_nothing`

mod a_change_beneath;
mod blocks;
mod two_at_work;

use std::path::Path;

use a_change_beneath::{
    Block, Laid, Side, a_blend, a_block, a_sketch_at, a_sketch_below, edge_between, moved,
    none_moved,
};
use blocks::{a_circle, a_rectangle, raised};
use glam::{DVec2, DVec3};
use larissa_part::history::BlendShape;
use larissa_part::{Files, Operation, PartDocument};
use larissa_sketch::{DimensionTarget, SegmentId};
use two_at_work::{a_line, a_sketch, an_empty_part, by_hand, entry, reopened, saved, version_in};

const INDEX: &str = "design/history.json";

const CHANGES: usize = 25;

/// Enough that what they all made, said over for each change, would weigh.
const BLOCKS: usize = 12;

fn a_plate() -> PartDocument {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_rectangle(0, (0.0, 0.0), (1020.0, 80.0)));
    let plate = raised(&part, 0, (1.0, 1.0), 10.0);
    by_hand(&mut part, plate);
    part
}

fn a_hole(part: &mut PartDocument, nth: usize) {
    by_hand(part, a_circle(0, (20.0 + 20.0 * nth as f64, 60.0), 3.0));
}

/// That many blocks beside the plate, each a step of its own.
fn some_blocks(part: &mut PartDocument, many: usize) -> Vec<Block> {
    let sketch = a_sketch_below(part);
    let low = |nth: usize| (10.0 + 20.0 * nth as f64, 100.0, 0.0);
    let blocks = (0..many).map(|nth| Block::new(low(nth), (10.0, 10.0, 10.0)));
    let blocks: Vec<Block> = blocks.collect();
    for block in &blocks {
        a_block(part, sketch, block);
    }
    blocks
}

fn a_sketch_on(part: &mut PartDocument, laid: &mut Laid, block: &Block, nth: usize) {
    let at = block.low + DVec3::new(5.0, 0.0, 5.0);
    let what = format!("sketch {nth} on a side");
    laid.sketch(part, &what, at, Side::Front);
}

/// The whole tables said for each change put the index at 1.7 times what it is
/// without, where what differs puts it under 1.2. The file, being compressed, does
/// not tell the two apart: it is only held not to grow.
#[test]
fn many_changes_beneath_weigh_little() {
    let (mut part, mut laid) = (a_plate(), Laid::default());
    let (mut without, mut nowhere) = (a_plate(), Laid::default());
    (0..CHANGES).for_each(|nth| a_hole(&mut without, nth));
    let blocks = some_blocks(&mut part, BLOCKS);
    some_blocks(&mut without, BLOCKS);
    for nth in 0..CHANGES {
        let block = &blocks[nth % blocks.len()];
        a_sketch_on(&mut part, &mut laid, block, nth);
        a_hole(&mut part, nth);
        a_sketch_on(&mut without, &mut nowhere, block, nth);
    }
    let meant = nowhere.places(&without);
    none_moved(moved(&meant, &laid.places(&part), "the holes"));
    none_moved(moved(
        &meant,
        &laid.places(&reopened(&part)),
        "opened again",
    ));

    let weighed = [&part, &without].map(|part| {
        let files = saved(part);
        let file = files.read(Path::new("/parts/Bracket.lpart"));
        (file.expect("a file").len(), entry(&files, INDEX).len())
    });
    let [(file, index), (file_without, index_without)] = weighed;
    assert!(
        10 * file <= 11 * file_without && 10 * index <= 13 * index_without,
        "the file is {file} bytes against {file_without}, its index {index} against {index_without}",
    );
}

/// Every kind of name on faces, and changes under them that leave each step its
/// number of faces.
fn a_part_whose_steps_keep_their_faces() -> PartDocument {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_rectangle(0, (0.0, 0.0), (100.0, 80.0)));
    let plate = raised(&part, 0, (1.0, 1.0), 10.0);
    let plate = by_hand(&mut part, plate);
    let sketch = a_sketch_at(&mut part, DVec3::new(30.0, 60.0, 10.0), Side::Top);
    let block = Block::new((20.0, 20.0, 10.0), (20.0, 20.0, 10.0));
    a_block(&mut part, sketch, &block);
    let edge = edge_between(part.body(), &block, [Side::Top, Side::Front]);
    by_hand(&mut part, a_blend(vec![edge], BlendShape::Chamfer, 1.0));
    by_hand(&mut part, a_line(0, (200.0, 0.0), (230.0, 0.0)));
    let longer = Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Length(SegmentId(0)),
        value: 100.0.into(),
        placement: Some(DVec2::new(0.0, -10.0)),
    };
    by_hand(&mut part, longer);
    let thicker = Operation::EditMatter {
        raised_by: plate,
        to: Box::new(raised(&part, 0, (1.0, 1.0), 12.0)),
    };
    by_hand(&mut part, thicker);
    assert!(part.broken_steps().is_empty() && !part.is_adrift(1));
    part
}

/// Written by the application as it stood before #1435.
const AS_IT_WAS: &str = include_str!("fixtures/a_part_whose_steps_keep_their_faces.txt");

const ENTRIES: [&str; 5] = [
    INDEX,
    "design/sketch-0/steps.json",
    "design/extrusion-0/steps.json",
    "design/sketch-1/steps.json",
    "design/blend-0/steps.json",
];

#[test]
fn a_part_whose_steps_keep_their_faces_is_written_as_it_was() {
    let files = saved(&a_part_whose_steps_keep_their_faces());
    let written = ENTRIES.map(|name| format!("== {name}\n{}\n", entry(&files, name)));
    assert_eq!(version_in(&files), 1);
    assert_eq!(written.concat(), AS_IT_WAS);
}

fn says_nothing(part: &PartDocument, when: &str) {
    let files = saved(part);
    assert_eq!(version_in(&files), 1, "{when}");
    assert!(!entry(&files, INDEX).contains("layouts"), "{when}");
}

#[test]
fn a_hole_no_name_feels_says_nothing() {
    let mut part = a_plate();
    let blocks = some_blocks(&mut part, 2);
    a_hole(&mut part, 0);
    says_nothing(&part, "no face is named");

    let mut laid = Laid::default();
    a_sketch_on(&mut part, &mut laid, &blocks[1], 0);
    says_nothing(&part, "a face named after the hole");
    a_hole(&mut part, 1);
    assert!(part.undo());
    says_nothing(&part, "a hole undone");
}
