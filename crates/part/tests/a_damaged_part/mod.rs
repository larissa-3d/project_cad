//! A block on a plate and all that can name a face or an edge laid on it, whole;
//! and as two files hold it whose names a hole in the plate had moved or lost.

#![allow(dead_code)]

use std::path::Path;

use glam::DVec3;
use larissa_part::{Files, PartDocument};

use crate::a_change_beneath::{
    Block, Laid, Side, a_block, a_circle_goes, a_sketch_at, a_triangle, moved,
};
use crate::blocks::{a_circle, a_rectangle, raised};
use crate::two_at_work::{
    OneFile, a_sketch, an_empty_part, by_a_model, by_hand, entry, opened, version_in,
};

pub const HOLE: (f64, f64) = (85.0, 15.0);

/// 100 by 80 and 10 thick, with a hole.
pub fn a_plate() -> PartDocument {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_rectangle(0, (0.0, 0.0), (100.0, 80.0)));
    by_hand(&mut part, a_circle(0, HOLE, 4.0));
    let plate = raised(&part, 0, (1.0, 1.0), 10.0);
    by_hand(&mut part, plate);
    part
}

pub fn the_plate() -> Block {
    Block::new((0.0, 0.0, 0.0), (100.0, 80.0, 10.0))
}

pub fn the_block() -> Block {
    Block::new((20.0, 20.0, 10.0), (20.0, 20.0, 10.0))
}

/// The smallest part that shows it: a block on the plate, and all that can name
/// a face or an edge laid on the block.
pub fn a_block_on_a_plate() -> (PartDocument, Laid) {
    let (mut part, mut laid) = (a_plate(), Laid::default());
    let sketch = a_sketch_at(&mut part, DVec3::new(30.0, 60.0, 10.0), Side::Top);
    a_block(&mut part, sketch, &the_block());
    laid.on_the_block(&mut part, &the_block());
    let of_the_plate = [Side::Top, Side::Front];
    laid.chamfer(
        &mut part,
        "the chamfer of the plate's own edge",
        &the_plate(),
        of_the_plate,
    );
    assert_eq!(laid.lost(&part), [""; 0], "the fixture");
    (part, laid)
}

pub type Changes = fn(&mut PartDocument);

pub const A_HOLE: [(&str, Changes); 4] = [
    ("a circle added", |part| {
        by_hand(part, a_circle(0, (70.0, 20.0), 5.0));
    }),
    ("a square added", |part| {
        by_hand(part, a_rectangle(0, (60.0, 60.0), (70.0, 70.0)));
    }),
    ("a triangle added", |part| {
        a_triangle(part, 0, [(80.0, 60.0), (90.0, 60.0), (85.0, 70.0)]);
    }),
    ("the first hole erased", |part| a_circle_goes(part, 0, HOLE)),
];

/// `a_block_on_a_plate` with a circle of 5 added at (70, 20) in the first sketch,
/// written by `PartDocument::save` at 31402954, before names were kept on their
/// things. Neither is ever to be written again.
const BY_HAND: &[u8] = include_bytes!("../fixtures/a_part_whose_names_had_moved.lpart");

/// The same, the circle being a model's.
const BY_A_MODEL: &[u8] = include_bytes!("../fixtures/a_part_whose_names_a_model_had_moved.lpart");

/// Two at work, by whose hand something is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    User,
    Model,
}

impl Hand {
    pub fn does(self, part: &mut PartDocument, operation: larissa_part::Operation) -> u32 {
        match self {
            Hand::User => by_hand(part, operation),
            Hand::Model => by_a_model(part, operation),
        }
    }
}

/// The part as the file holds it, the hole that moved its names being the last
/// thing done; the same without that hole, and what was laid on it.
#[derive(Clone)]
pub struct Damaged {
    pub part: PartDocument,
    pub whole: PartDocument,
    pub laid: Laid,
}

pub fn a_damaged_part(by: Hand) -> Damaged {
    let (whole, laid) = a_block_on_a_plate();
    let files = OneFile::default();
    let bytes = match by {
        Hand::User => BY_HAND,
        Hand::Model => BY_A_MODEL,
    };
    let written = files.write(Path::new("/parts/Bracket.lpart"), bytes);
    written.expect("the file is there");
    assert_eq!(version_in(&files), 1, "the fixture");
    let index = entry(&files, "design/history.json");
    assert!(!index.contains("layouts"), "the fixture");
    let part = opened(&files).expect("a part written before opens");
    let mut with_the_hole = whole.clone();
    by.does(&mut with_the_hole, a_circle(0, (70.0, 20.0), 5.0));
    let [read, meant] = [&part, &with_the_hole].map(|part| part.history.operations());
    assert_eq!(read, meant, "the fixture");
    let lost = laid.lost(&part).len();
    let wrong = moved(&laid.places(&whole), &laid.places(&part), "").len();
    assert!(0 < lost && lost < wrong, "some lost, others moved");
    Damaged { part, whole, laid }
}
