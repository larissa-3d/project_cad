//! The version of a part: a number that says whether it was changed since it
//! was last looked at.
//!
//! Slice 1 of #1370, its criterion "Every change, an undo included, raises the
//! part's version number". That a command made on an old version is refused is
//! `larissa_mcp`'s.
//!
//! The names asserted: `PartDocument::version(&self) -> u64`. It only goes up,
//! by one or more a change, so that a part undone back to what it was is not
//! mistaken for the one it was. A copy starts from the version of the part it
//! was made from. It is in memory alone: no file holds it, and two parts that
//! differ by it alone are unchanged since one another.
//!
//! - raised by everything that changes the part, whichever way it is changed —
//!   `every_change_raises_the_version`
//! - left alone by reading and by saving — `reading_and_saving_leave_the_version`
//! - left alone by what was refused, or did nothing —
//!   `what_changed_nothing_leaves_the_version`
//! - not in the file, nor in what tells two parts apart —
//!   `the_version_is_in_no_file_and_tells_no_part_from_another`
//!
//! That a gesture refused because a model holds what it touches leaves it alone
//! is in `what_is_held_is_not_changed_by_hand.rs`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use std::path::Path;

use glam::DVec2;
use larissa_part::history::BlendShape;
use larissa_part::{
    ExtrusionMode, FileError, Files, Operation, Outcome, PartDocument, PointRef, VariableChange,
    VariableId,
};
use larissa_sketch::{Constraint, SegmentId, WorkPlane};

const PART: &str = "/parts/Bracket.lpart";

fn long_ago() -> chrono::DateTime<chrono::Utc> {
    "2026-12-29T09:00:00Z".parse().expect("a date")
}

fn on(plane: WorkPlane) -> Operation {
    Operation::CreateSketch { plane, on: None }
}

fn a_square_at(from: f64) -> Operation {
    Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::new(from, 0.0)),
        opposite: PointRef::New(DVec2::new(from + 10.0, 10.0)),
        construction: false,
    }
}

fn raised(part: &PartDocument, distance: f64) -> Operation {
    Operation::Extrude {
        sketch: 0,
        areas: part.areas_at(0, &[DVec2::splat(5.0)]),
        distance: distance.into(),
        mode: ExtrusionMode::Add,
    }
}

/// `size` at 4, a sketch, a square in it, and that square raised by 10.
fn a_block() -> PartDocument {
    let mut part = PartDocument::new("Bracket", long_ago());
    part.change_variable(VariableChange::Added {
        name: "size".to_string(),
        formula: 4.0.into(),
    })
    .expect("nothing to refuse");
    part.apply(on(WorkPlane::XY));
    part.apply(a_square_at(0.0));
    let extrusion = raised(&part, 10.0);
    part.apply(extrusion);
    part
}

fn size_at(value: f64) -> VariableChange {
    VariableChange::Edited {
        variable: VariableId(0),
        name: "size".to_string(),
        formula: value.into(),
    }
}

/// The number of the block's extrusion.
fn the_extrusion(part: &PartDocument) -> u32 {
    part.history.number_at(3).expect("the extrusion")
}

#[test]
fn every_change_raises_the_version() {
    type Change = (&'static str, fn(&mut PartDocument));
    let changes: [Change; 10] = [
        ("a stroke in an earlier step", |part| {
            part.apply(a_square_at(20.0));
        }),
        ("a new step", |part| {
            part.apply(on(WorkPlane::XZ));
        }),
        ("a step put in among the others", |part| {
            part.insert_after(0, on(WorkPlane::YZ));
        }),
        ("a step of matter changed", |part| {
            let (raised_by, to) = (the_extrusion(part), Box::new(raised(part, 12.0)));
            part.apply(Operation::EditMatter { raised_by, to });
        }),
        ("an undo", |part| {
            part.undo();
        }),
        ("a redo", |part| {
            part.redo();
        }),
        ("going back to an earlier line", |part| part.rewind_to(4)),
        ("going forward again", |part| {
            part.rewind_to(part.history.operations().len());
        }),
        ("a variable", |part| {
            part.change_variable(size_at(5.0))
                .expect("nothing to refuse");
        }),
        ("compacting", PartDocument::compact_history),
    ];

    let mut part = a_block();
    for (what, change) in changes {
        let (before, was) = (part.version(), part.history.clone());
        change(&mut part);
        assert_ne!(part.history, was, "the fixture wants {what} to change it");
        assert!(
            part.version() > before,
            "{what} leaves the version at {}, where it was {before}",
            part.version(),
        );
    }

    let mut copy = part.clone();
    assert_eq!(copy.version(), part.version(), "a copy");
    copy.apply(a_square_at(60.0));
    assert!(
        copy.version() > part.version(),
        "a copy changed does not stand past the part it was made from",
    );
}

/// The one file these tests write, never on a disk.
#[derive(Default)]
struct OneFile(RefCell<Vec<u8>>);

impl Files for OneFile {
    fn read(&self, _: &Path) -> Result<Vec<u8>, FileError> {
        Ok(self.0.borrow().clone())
    }

    fn write(&self, _: &Path, bytes: &[u8]) -> Result<(), FileError> {
        self.0.replace(bytes.to_vec());
        Ok(())
    }

    fn exists(&self, _: &Path) -> bool {
        !self.0.borrow().is_empty()
    }
}

/// Every entry of the part once saved, in the order of the archive.
fn entries(part: &PartDocument) -> Vec<(String, Vec<u8>)> {
    let files = OneFile::default();
    part.save(&files, Path::new(PART), long_ago())
        .expect("the part is saved");
    let bytes = files.read(Path::new(PART)).expect("the part is there");
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("a part is a zip");
    (0..archive.len())
        .map(|rank| {
            let mut entry = archive.by_index(rank).expect("an entry");
            let mut held = Vec::new();
            entry.read_to_end(&mut held).expect("it reads");
            (entry.name().expect("a name").to_string(), held)
        })
        .collect()
}

#[test]
fn reading_and_saving_leave_the_version() {
    let part = a_block();
    let before = part.version();
    assert!(before > 0, "four changes left the version at nought");

    part.shown_through(&BTreeMap::new(), 0);
    part.rests_on(the_extrusion(&part));
    part.broken_steps();
    part.sections();
    part.uses_of(VariableId(0));
    part.since(&a_block());
    entries(&part);
    part.put_away(&OneFile::default(), Path::new(PART), long_ago())
        .expect("the part is put away");

    assert_eq!(part.version(), before);
}

#[test]
fn what_changed_nothing_leaves_the_version() {
    let mut part = a_block();
    let before = part.version();
    assert!(before > 0, "four changes left the version at nought");

    assert!(!part.redo(), "the fixture has nothing to redo");
    assert_eq!(part.version(), before, "a redo with nothing to redo");

    part.rewind_to(part.history.applied());
    assert_eq!(
        part.version(),
        before,
        "going back to where the part stands"
    );

    let refused = part.apply(Operation::Constrain {
        sketch: 0,
        constraint: Constraint::Parallel {
            first: SegmentId(0),
            second: SegmentId(1),
        },
    });
    assert_eq!(
        refused,
        Some(Outcome::RuleRefused),
        "the fixture wants two sides at a right angle refused parallel",
    );
    assert_eq!(part.version(), before, "a rule refused");

    let mut edge = part.body().edge_names().remove(0);
    edge.between = [vec![900], vec![901]];
    let blend = Operation::Blend {
        edges: vec![edge],
        shape: BlendShape::Fillet,
        size: 1.0.into(),
    };
    for declined in [part.apply(blend.clone()), part.insert_after(1, blend)] {
        assert!(
            matches!(declined, Some(Outcome::BlendDeclined(_))),
            "the fixture wants an edge the block does not have declined: {declined:?}",
        );
    }
    assert_eq!(part.version(), before, "a fillet declined");

    let nobody_s = Operation::EditMatter {
        raised_by: 900,
        to: Box::new(raised(&part, 3.0)),
    };
    part.apply(nobody_s);
    assert_eq!(
        part.version(),
        before,
        "a change of a step that is not there"
    );

    part.change_variable(VariableChange::Erased {
        variable: VariableId(9),
    })
    .expect_err("there is no such variable");
    assert_eq!(part.version(), before, "a change of a variable refused");

    while part.undo() {}
    let undone = part.version();
    assert!(undone > before, "undone whole");
    part.undo();
    assert_eq!(part.version(), undone, "an undo with nothing to undo");
}

#[test]
fn the_version_is_in_no_file_and_tells_no_part_from_another() {
    let part = a_block();
    let mut gone_round = part.clone();
    gone_round.undo();
    gone_round.redo();
    assert!(
        gone_round.version() > part.version(),
        "undone and redone, the part is at the version it was at",
    );

    assert!(gone_round.is_unchanged_since(&part) && part.is_unchanged_since(&gone_round));
    assert_eq!(
        entries(&gone_round),
        entries(&part),
        "the file holds something of the version",
    );
}
