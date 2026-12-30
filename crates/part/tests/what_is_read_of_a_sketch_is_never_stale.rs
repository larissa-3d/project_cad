//! The areas and the crossings of a sketch of a part, read after each operation
//! that alters them: what is kept of a drawing is never given for another.
//!
//! Closes #1458.
//! - each change that alters the areas or the crossings is followed by what a
//!   fresh walk gives — `what_is_read_after_each_operation_is_what_a_fresh_walk_gives`,
//!   `an_undo_and_a_redo_are_followed_by_what_a_fresh_walk_gives`,
//!   `two_sketches_read_in_turn_are_told_apart`,
//!   `another_part_opened_is_read_afresh`,
//!   `a_part_copied_then_changed_on_one_side_is_read_on_each`,
//!   `a_drag_laid_on_a_copy_at_each_frame_is_read_at_each_frame`,
//!   `after_each_of_many_random_gestures_what_is_read_is_what_a_fresh_walk_gives`;
//!   field by field, and how many walks each causes, in
//!   `crates/sketch/src/regions/tests/kept.rs`
//!
//! The fresh walk is that of the sketch written to JSON and read back, which
//! gives every number to the last bit and nothing kept, on a thread of its own.
//! Where an operation is said to alter what is read, that is checked too: a
//! fresh walk that were not fresh would agree with a stale one.

use std::cell::RefCell;
use std::path::Path;

use glam::DVec2;
use larissa_part::history::{
    ChamferAsked, CutAsked, CutChange, EllipseResize, PatternChange, RepeatsAsked,
};
use larissa_part::{FileError, Files, Operation, PartDocument, PointRef};
use larissa_sketch::{
    ArcId, ChosenAxis, CircleId, Corner, CornerCutId, DimensionTarget, Element, EllipseId, PointId,
    SegmentId, Sketch, SketchAxis, WorkPlane,
};
use larissa_solid::soundness::Random;

/// All that is read of a sketch, to the last bit.
fn read(sketch: &Sketch) -> String {
    format!("{:?}\n{:?}", sketch.regions(), sketch.crossings())
}

fn fresh(sketch: &Sketch) -> String {
    let written = serde_json::to_string(sketch).expect("a sketch is written");
    std::thread::spawn(move || {
        read(&serde_json::from_str::<Sketch>(&written).expect("a sketch is read back"))
    })
    .join()
    .expect("the sketch is read")
}

/// The file last written, whatever its path.
#[derive(Default)]
struct OneFile(RefCell<Vec<u8>>);

impl Files for OneFile {
    fn read(&self, _: &Path) -> Result<Vec<u8>, FileError> {
        Ok(self.0.borrow().clone())
    }

    fn write(&self, _: &Path, bytes: &[u8]) -> Result<(), FileError> {
        *self.0.borrow_mut() = bytes.to_vec();
        Ok(())
    }

    fn exists(&self, _: &Path) -> bool {
        true
    }
}

fn new_part() -> PartDocument {
    let date = "2026-01-02T09:00:00Z".parse().expect("a date");
    PartDocument::new("Plate", date)
}

fn at(x: f64, y: f64) -> PointRef {
    PointRef::New(DVec2::new(x, y))
}

const LEFT: SegmentId = SegmentId(3);
const BOTTOM: SegmentId = SegmentId(0);
const DISC: CircleId = CircleId(0);
const ACROSS: SegmentId = SegmentId(4);
const HALF: ArcId = ArcId(0);
const OVAL: EllipseId = EllipseId(0);
const CUT: CornerCutId = CornerCutId(0);

/// In `sketch`: a rectangle with a corner cut, a trait across it, a disc over
/// its right side, half a disc closed by a trait, and an ellipse over its top.
fn draw(part: &mut PartDocument, sketch: usize) {
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    let construction = false;
    for operation in [
        Operation::AddRectangle {
            sketch,
            corner: at(10.0, 10.0),
            opposite: at(50.0, 40.0),
            construction,
        },
        Operation::AddSegment {
            sketch,
            start: at(2.0, 18.0),
            end: at(60.0, 21.0),
            construction,
        },
        Operation::AddCircle {
            sketch,
            center: at(50.0, 30.0),
            radius: 6.0,
            rim: Vec::new(),
            construction,
        },
        Operation::AddArc {
            sketch,
            center: at(80.0, 20.0),
            start: at(90.0, 20.0),
            end: at(70.0, 20.0),
            construction,
        },
        Operation::AddSegment {
            sketch,
            start: at(68.0, 24.0),
            end: at(92.0, 24.0),
            construction,
        },
        Operation::AddEllipse {
            sketch,
            center: at(25.0, 40.0),
            first: [at(17.0, 40.0), at(33.0, 40.0)],
            second: [at(25.0, 36.0), at(25.0, 44.0)],
            construction,
            drawn: None,
        },
    ] {
        part.apply(operation);
    }
    let corner = Corner::Between(BOTTOM.into(), LEFT.into());
    part.apply(Operation::Chamfer {
        sketch,
        corners: vec![corner],
        mode: ChamferAsked::Sided {
            first: 3.0.into(),
            second: 5.0.into(),
        },
        construction,
    });
    assert_eq!(part.sketches()[sketch].live_corner_cuts().count(), 1);
}

fn drawn() -> PartDocument {
    let mut part = new_part();
    draw(&mut part, 0);
    part
}

fn length(target: DimensionTarget, value: f64) -> Operation {
    Operation::SetDimension {
        sketch: 0,
        target,
        value: value.into(),
        placement: None,
    }
}

fn erased(element: Element) -> Operation {
    Operation::EraseMany {
        sketch: 0,
        elements: vec![element],
        dimensions: Vec::new(),
        constraints: Vec::new(),
    }
}

fn ring(count: f64) -> Operation {
    Operation::CircularPattern {
        sketch: 0,
        elements: vec![Element::Circle(DISC)],
        centre: Sketch::ORIGIN,
        degrees: 40.0.into(),
        count: count.into(),
    }
}

/// One operation for each way of the issue to alter the areas or the crossings.
fn operations() -> Vec<(&'static str, Operation)> {
    let sketch = 0;
    vec![
        (
            "a point dragged",
            Operation::MovePoint {
                sketch,
                point: far_end_of_the_trait(),
                position: DVec2::new(61.0, 34.0),
                merged_into: None,
                on: Vec::new(),
                let_go: false,
            },
        ),
        (
            "a point moved by a length",
            length(DimensionTarget::Length(BOTTOM), 55.0),
        ),
        (
            "a trait added",
            Operation::AddSegment {
                sketch,
                start: at(20.0, 5.0),
                end: at(22.0, 50.0),
                construction: false,
            },
        ),
        ("a trait erased", erased(Element::Segment(ACROSS))),
        ("a circle erased", erased(Element::Circle(DISC))),
        ("an arc erased", erased(Element::Arc(HALF))),
        ("an ellipse erased", erased(Element::Ellipse(OVAL))),
        (
            "a radius pulled",
            Operation::ResizeCircle {
                sketch,
                circle: DISC,
                reach: 8.0,
            },
        ),
        ("a radius typed", length(DimensionTarget::Radius(DISC), 7.0)),
        (
            "an ellipse's axes",
            Operation::ResizeEllipse(EllipseResize {
                sketch,
                ellipse: OVAL,
                reach: 1.5,
            }),
        ),
        (
            "an arc's end",
            Operation::MovePoint {
                sketch,
                point: end_of_the_arc(),
                position: DVec2::new(80.0, 9.0),
                merged_into: None,
                on: Vec::new(),
                let_go: false,
            },
        ),
        (
            "an arc's radius",
            Operation::ResizeArc {
                sketch,
                arc: HALF,
                reach: 8.0,
            },
        ),
        (
            "a cut made construction",
            Operation::CutChange(CutChange::Construction {
                sketch,
                cut: CUT,
                construction: true,
            }),
        ),
        (
            "a cut of another size",
            Operation::CutChange(CutChange::Reshape {
                sketch,
                cut: CUT,
                value: CutAsked::Chamfer(ChamferAsked::Equal(4.0.into())),
            }),
        ),
        (
            "a cut measured from its other side",
            Operation::CutChange(CutChange::SwapSides { sketch, cut: CUT }),
        ),
        (
            "a cut taken off",
            Operation::CutChange(CutChange::TakeOff {
                sketch,
                cuts: vec![CUT],
            }),
        ),
        ("a pattern round a point", ring(3.0)),
        (
            "a pattern along an axis",
            Operation::RectangularPattern {
                sketch,
                elements: vec![Element::Circle(DISC)],
                direction: ChosenAxis::Sketch(SketchAxis::U),
                along: RepeatsAsked {
                    step: 9.0.into(),
                    count: 3.0.into(),
                },
                across: RepeatsAsked {
                    step: 9.0.into(),
                    count: 1.0.into(),
                },
            },
        ),
        (
            "a disc mirrored",
            Operation::Mirror {
                sketch,
                elements: vec![Element::Circle(DISC)],
                axis: ChosenAxis::Trait(ACROSS),
            },
        ),
    ]
}

fn far_end_of_the_trait() -> PointId {
    drawn().sketches()[0].segments()[ACROSS.0].end
}

fn end_of_the_arc() -> PointId {
    drawn().sketches()[0].arcs()[HALF.0].end
}

#[test]
fn what_is_read_after_each_operation_is_what_a_fresh_walk_gives() {
    for (what, operation) in operations() {
        let mut part = drawn();
        let before = read(&part.sketches()[0]);
        part.apply(operation);
        let after = read(&part.sketches()[0]);
        assert_ne!(after, before, "{what} alters what is read");
        assert_eq!(after, fresh(&part.sketches()[0]), "{what}");
    }

    let mut part = drawn();
    part.apply(ring(3.0));
    let number = part.patterns_of(0)[0];
    let before = read(&part.sketches()[0]);
    part.apply(Operation::PatternChange(PatternChange {
        laid_by: number,
        sketch: 0,
        elements: vec![Element::Circle(DISC)],
        centre: Sketch::ORIGIN,
        degrees: 40.0.into(),
        count: 4.0.into(),
    }));
    let after = read(&part.sketches()[0]);
    assert_ne!(after, before, "a pattern changed alters what is read");
    assert_eq!(after, fresh(&part.sketches()[0]), "a pattern changed");
}

#[test]
fn an_undo_and_a_redo_are_followed_by_what_a_fresh_walk_gives() {
    for (what, operation) in operations() {
        let mut part = drawn();
        let before = read(&part.sketches()[0]);
        part.apply(operation);
        let after = read(&part.sketches()[0]);
        for turn in 0..2 {
            assert!(part.undo(), "{what}, turn {turn}");
            assert_eq!(read(&part.sketches()[0]), before, "{what} taken back");
            assert!(part.redo(), "{what}, turn {turn}");
            assert_eq!(read(&part.sketches()[0]), after, "{what} done again");
        }
    }
}

#[test]
fn two_sketches_read_in_turn_are_told_apart() {
    for (what, operation) in operations() {
        let mut part = drawn();
        draw(&mut part, 1);
        let same = read(&part.sketches()[1]);
        assert_eq!(read(&part.sketches()[0]), same, "the two are drawn alike");
        part.apply(operation);
        for turn in 0..2 {
            let changed = read(&part.sketches()[0]);
            assert_ne!(changed, same, "{what}, turn {turn}");
            assert_eq!(changed, fresh(&part.sketches()[0]), "{what}, turn {turn}");
            assert_eq!(read(&part.sketches()[1]), same, "{what}, turn {turn}");
        }
    }
}

#[test]
fn another_part_opened_is_read_afresh() {
    let files = OneFile::default();
    let now = "2026-01-02T10:00:00Z".parse().expect("a date");
    let first = drawn();
    for (what, operation) in operations() {
        let mut second = drawn();
        second.apply(operation);
        let expected = fresh(&second.sketches()[0]);
        let place = Path::new("/parts/another.lpart");
        second
            .put_away(&files, place, now)
            .expect("the part is written");
        let before = read(&first.sketches()[0]);
        let opened = PartDocument::load(&files, place).expect("the part opens");
        assert_ne!(before, expected, "{what}");
        assert_eq!(read(&opened.sketches()[0]), expected, "{what}");
        assert_eq!(read(&first.sketches()[0]), before, "{what}");
    }
}

#[test]
fn a_part_copied_then_changed_on_one_side_is_read_on_each() {
    for (what, operation) in operations() {
        let mut part = drawn();
        let before = read(&part.sketches()[0]);
        let mut copy = part.clone();
        copy.apply(operation.clone());
        let after = read(&copy.sketches()[0]);
        assert_eq!(after, fresh(&copy.sketches()[0]), "{what} on the copy");
        assert_eq!(read(&part.sketches()[0]), before, "{what}: the part");
        part.apply(operation);
        assert_eq!(read(&part.sketches()[0]), after, "{what} on the part");
    }
}

/// As the hand drags: each frame settles the drawing the press found, copied,
/// and what the copy gives is drawn.
#[test]
fn a_drag_laid_on_a_copy_at_each_frame_is_read_at_each_frame() {
    let part = drawn();
    let pressed = &part.sketches()[0];
    let before = read(pressed);
    let (point, scale) = (far_end_of_the_trait(), part.scale());
    let from = pressed.point(point);
    let mut last = before.clone();
    for frame in 1..=10 {
        let mut dragged = pressed.clone();
        dragged.settle_around(point, from + DVec2::new(0.1, 1.3) * frame as f64, scale);
        let now = read(&dragged);
        assert_ne!(now, last, "frame {frame}");
        assert_eq!(now, fresh(&dragged), "frame {frame}");
        assert_eq!(read(pressed), before, "the drawing pressed, frame {frame}");
        last = now;
    }
}

fn one_of<T>(random: &mut Random, found: impl Iterator<Item = T>) -> Option<T> {
    let mut found: Vec<T> = found.collect();
    (!found.is_empty()).then(|| found.swap_remove(random.below(found.len())))
}

fn place(random: &mut Random) -> DVec2 {
    DVec2::new(random.between(0.0, 60.0), random.between(0.0, 40.0)).round()
}

/// A gesture of the hand on the drawing as it stands; none where it finds
/// nothing to act on.
fn gesture(random: &mut Random, part: &PartDocument) -> Option<Operation> {
    let (sketch, on) = (0, &part.sketches()[0]);
    let construction = random.chance(0.2);
    let mut corner = || PointRef::New(place(random));
    let [first, second] = [corner(), corner()];
    let some_curve = |random: &mut Random| {
        let curves = (on.live_segments().map(|(id, _)| Element::Segment(id)))
            .chain(on.live_circles().map(|(id, _)| Element::Circle(id)))
            .chain(on.live_arcs().map(|(id, _)| Element::Arc(id)))
            .chain(on.live_ellipses().map(|(id, _)| Element::Ellipse(id)));
        one_of(random, curves)
    };
    let cut = |random: &mut Random| one_of(random, on.live_corner_cuts().map(|(id, _)| id));
    Some(match random.below(16) {
        0 | 1 => Operation::AddRectangle {
            sketch,
            corner: first,
            opposite: second,
            construction,
        },
        2 | 3 => Operation::AddSegment {
            sketch,
            start: first,
            end: second,
            construction,
        },
        4 | 5 => Operation::AddCircle {
            sketch,
            center: first,
            radius: random.between(2.0, 14.0),
            rim: Vec::new(),
            construction,
        },
        6 => {
            let (center, reach) = (place(random), random.between(3.0, 12.0));
            Operation::AddArc {
                sketch,
                center: PointRef::New(center),
                start: PointRef::New(center + DVec2::new(reach, 0.0)),
                end: PointRef::New(center - DVec2::new(0.6, 0.8) * reach),
                construction,
            }
        }
        7 => {
            let (center, long) = (place(random), random.between(6.0, 14.0));
            let [along, across] = [DVec2::new(long, 0.0), DVec2::new(0.0, long * 0.6)];
            Operation::AddEllipse {
                sketch,
                center: PointRef::New(center),
                first: [center - along, center + along].map(PointRef::New),
                second: [center - across, center + across].map(PointRef::New),
                construction,
                drawn: None,
            }
        }
        8 | 9 => Operation::MovePoint {
            sketch,
            point: one_of(random, on.drawn_points().map(|(id, _)| id))?,
            position: place(random),
            merged_into: None,
            on: Vec::new(),
            let_go: false,
        },
        10 => Operation::ResizeCircle {
            sketch,
            circle: one_of(random, on.live_circles().map(|(id, _)| id))?,
            reach: random.between(2.0, 14.0),
        },
        11 => erased(some_curve(random)?),
        12 => {
            let segment = one_of(random, on.live_segments().map(|(id, _)| id))?;
            length(
                DimensionTarget::Length(segment),
                on.segment_length(segment) * random.between(0.7, 1.4),
            )
        }
        13 => {
            let sides = on.live_segments().map(|(id, segment)| (id, segment.end));
            let (first, end) = one_of(random, sides)?;
            let second = one_of(
                random,
                (on.live_segments())
                    .filter(|(_, segment)| segment.start == end)
                    .map(|(id, _)| id),
            )?;
            Operation::Fillet {
                sketch,
                corners: vec![Corner::Between(first.into(), second.into())],
                radius: random.between(1.0, 4.0).into(),
                construction,
            }
        }
        14 => Operation::CutChange(match random.chance(0.5) {
            true => CutChange::Construction {
                sketch,
                cut: cut(random)?,
                construction,
            },
            false => CutChange::Reshape {
                sketch,
                cut: cut(random)?,
                value: CutAsked::Fillet(random.between(1.0, 4.0).into()),
            },
        }),
        _ => Operation::Mirror {
            sketch,
            elements: vec![some_curve(random)?],
            axis: ChosenAxis::Sketch(SketchAxis::V),
        },
    })
}

#[test]
fn after_each_of_many_random_gestures_what_is_read_is_what_a_fresh_walk_gives() {
    const DRAWN: u64 = 60;
    const GESTURES: usize = 14;
    let mut altered = 0;
    for seed in 0..DRAWN {
        let mut random = Random::seeded(seed);
        let mut part = new_part();
        part.apply(Operation::CreateSketch {
            plane: WorkPlane::XY,
            on: None,
        });
        let steps = part.history.operations().len();
        let mut last = read(&part.sketches()[0]);
        for rank in 0..GESTURES {
            let laid = part.history.applied_operations().len() > steps;
            let what = match random.below(8) {
                0 if laid => format!("undone {}", part.undo()),
                1 => format!("redone {}", part.redo()),
                _ => match gesture(&mut random, &part) {
                    Some(operation) => {
                        let what = format!("{operation:?}");
                        part.apply(operation);
                        what
                    }
                    None => continue,
                },
            };
            let now = read(&part.sketches()[0]);
            assert!(
                now == fresh(&part.sketches()[0]),
                "seed {seed}, gesture {rank}: {what}"
            );
            altered += usize::from(now != last);
            last = now;
        }
    }
    assert!(altered > 200, "{altered} gestures altered what is read");
}
