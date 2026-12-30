//! A model's operation taken back from under what the user did after it leaves
//! the part as if it had never been done, and put back, as it was.
//!
//! Slice 1 of #1436, its "What must not break": "Undoing a task out of order
//! leaves the part as if it had never been done: same names, same matter". The
//! whole transcription is in `each_undoes_their_own.rs`, with the names asserted.
//!
//! What the user does after is the same for every kind of operation: it names
//! points, lines, an area, a sketch, faces, an edge, a section, a step and a
//! variable, each found by where it stands. All of them were given after the
//! model's, so that a rank, or the number of a face, that shifted when the
//! model's went is another thing of the part.
//!
//! - `each_kind_of_operation_out_of_the_middle_was_never_done`
//! - `every_kind_the_format_knows_is_tried`: the kinds are read from the source
//!   of `Operation`, so one added later fails until it has a line in the table
//! - `what_the_user_laid_on_something_gone_waits_for_it`: it goes on no other
//!   line meanwhile
//! - `a_sketch_the_model_drew_in_goes_and_comes_back_whole`
//!
//! Settled after slice 1, of what the user did on something the model's undo
//! takes away:
//! - an erase that names something out still erases the rest, for what is out is
//!   gone already; moving, turning and taking corner cuts off go the same way —
//!   `what_lays_nothing_is_done_to_the_rest`
//! - a mirror, a pattern, a fillet, a chamfer and a split name what they lay by
//!   its order: the rest alone would take the names of what is missing. They
//!   wait whole, and are said broken — `what_lays_something_waits_whole`
//! - a sketch on a section taken out stays where it was, adrift, as one whose
//!   face is lost — `a_sketch_on_a_section_taken_out_stays_adrift`
//! - what is undone had made something else lay less: each later operation acts
//!   on what it meant, or is said broken by its number in `broken_steps`, and
//!   only one that names something laid since may be —
//!   `a_count_that_grows_back_moves_no_name_in_silence`, and once the model
//!   redoes it with something drawn meanwhile,
//!   `a_count_that_shrinks_again_moves_no_name_in_silence`; a drawing on a face
//!   raised after it stays on it, or is said adrift,
//!   `a_count_that_grows_back_lays_no_drawing_on_another_face`

mod two_at_work;

use std::collections::BTreeSet;

use glam::{DVec2, DVec3};
use larissa_part::history::{
    BlendShape, ChamferAsked, CutAsked, CutChange, EllipseResize, FaceAnchor, MirrorAsked,
    PatternChange, RepeatsAsked, SectionAsked, SideDrawing,
};
use larissa_part::{
    ExtrusionMode, Operation, PartDocument, PointRef, RevolutionAxis, VariableChange, erasure_of,
};
use larissa_sketch::{
    ArcId, ChosenAxis, CircleId, Constraint, Corner, CornerCutId, DimensionTarget, Element,
    EllipseId, PointId, SegmentId, Selection, SketchAxis, Support, WorkPlane,
};
use larissa_solid::EdgeName;
use two_at_work::{
    Standing, a_line, a_line_at, a_sketch, an_empty_part, by_a_model, by_hand, in_effect, is_there,
    point_at, reopened, segment_at, standing, the_model_redoes, the_model_undoes,
};

/// The rank of the drawing both work in, and of the one with areas to raise.
const DRAWING: usize = 0;
const AREAS: usize = 1;

fn new(x: f64, y: f64) -> PointRef {
    PointRef::New(DVec2::new(x, y))
}

fn a_rectangle(sketch: usize, low: (f64, f64), high: (f64, f64)) -> Operation {
    Operation::AddRectangle {
        sketch,
        corner: new(low.0, low.1),
        opposite: new(high.0, high.1),
        construction: false,
    }
}

fn a_circle(x: f64, y: f64, radius: f64) -> Operation {
    Operation::AddCircle {
        sketch: DRAWING,
        center: new(x, y),
        radius,
        rim: Vec::new(),
        construction: false,
    }
}

fn raised(
    part: &PartDocument,
    sketch: usize,
    at: (f64, f64),
    distance: f64,
    mode: ExtrusionMode,
) -> Operation {
    let areas = part.areas_at(sketch, &[at.into()]);
    assert_eq!(areas.len(), 1, "no area of sketch {sketch} at {at:?}");
    Operation::Extrude {
        sketch,
        areas,
        distance: distance.into(),
        mode,
    }
}

fn a_section(plane: WorkPlane, offset: f64) -> SectionAsked {
    SectionAsked {
        plane,
        on: None,
        offset,
        behind: SideDrawing::SeeThrough,
        in_front: SideDrawing::Opaque,
        tilt_about_u_degrees: 0.0,
        tilt_about_v_degrees: 0.0,
        pivot: DVec3::ZERO,
    }
}

fn circle_at(part: &PartDocument, x: f64, y: f64) -> CircleId {
    let drawing = &part.sketches()[DRAWING];
    let mut circles = drawing.live_circles();
    let found = circles.find(|(_, circle)| {
        let center = drawing.points()[circle.center.0];
        center.distance(DVec2::new(x, y)) < 1e-6
    });
    found.expect("a circle there").0
}

/// The face met from there, going that way.
fn face_met(part: &PartDocument, from: DVec3, going: DVec3) -> usize {
    part.body().ray_hit(from, going).expect("a face there").face
}

fn edge_between(part: &PartDocument, one: usize, other: usize) -> EdgeName {
    let sides = [one, other].map(|face| face as u32);
    let mut names = part.body().edge_names().into_iter();
    let found = names.find(|name| {
        let is_beside = |face: &u32| name.between.iter().any(|side| side.contains(face));
        sides.iter().all(is_beside)
    });
    found.expect("an edge between the two")
}

/// The edge over the side that looks to -x, of the block whose top is over
/// `(x, y)`.
fn an_edge_of_the_top(part: &PartDocument, x: f64, y: f64) -> EdgeName {
    let above = DVec3::new(x, y, 1000.0);
    let beside = DVec3::new(x - 15.0, y, 5.0);
    // From just outside the block, so that nothing else is met.
    edge_between(
        part,
        face_met(part, above, DVec3::NEG_Z),
        face_met(part, beside, DVec3::X),
    )
}

/// What the user had done before: a plate raised from (0, 0) to (40, 30), and
/// along y = 0, from x = 100 on, one shape for each thing a model may do to one.
fn a_workshop() -> PartDocument {
    let mut part = an_empty_part();
    let four = VariableChange::Added {
        name: "base".to_string(),
        formula: 4.0.into(),
    };
    by_hand(&mut part, Operation::Variable(four));
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_rectangle(DRAWING, (0.0, 0.0), (40.0, 30.0)));
    let plate = raised(&part, DRAWING, (20.0, 15.0), 10.0, ExtrusionMode::Add);
    by_hand(&mut part, plate);
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_rectangle(AREAS, (0.0, -100.0), (10.0, -90.0)));
    by_hand(&mut part, a_rectangle(AREAS, (60.0, -100.0), (80.0, -90.0)));
    for (plane, offset) in [(WorkPlane::XZ, -5.0), (WorkPlane::YZ, 5.0)] {
        by_hand(&mut part, Operation::SaveSection(a_section(plane, offset)));
    }

    by_hand(&mut part, a_rectangle(DRAWING, (100.0, 0.0), (120.0, 10.0)));
    let on_its_rim = Operation::AddCircle {
        sketch: DRAWING,
        center: new(150.0, 0.0),
        radius: 8.0,
        rim: vec![new(158.0, 0.0), new(150.0, 8.0)],
        construction: false,
    };
    by_hand(&mut part, on_its_rim);
    by_hand(&mut part, an_arc(180.0, 0.0));
    by_hand(&mut part, an_ellipse(220.0, 0.0));
    by_hand(&mut part, a_line(DRAWING, (250.0, -10.0), (250.0, 10.0)));
    by_hand(&mut part, a_line(DRAWING, (240.0, 0.0), (270.0, 0.0)));
    by_hand(&mut part, a_line(DRAWING, (280.0, 0.0), (310.0, 0.0)));
    let on_the_line = Operation::AddPoint {
        sketch: DRAWING,
        position: DVec2::new(290.0, 0.0),
        on: vec![Support::Segment(segment_at(&part, DRAWING, 295.0, 0.0))],
    };
    by_hand(&mut part, on_the_line);
    for x in [320.0, 321.0] {
        by_hand(&mut part, a_point(x, 0.0));
    }
    by_hand(&mut part, a_line(DRAWING, (340.0, 0.0), (360.0, 0.0)));
    let size = Operation::SetDimension {
        sketch: DRAWING,
        target: DimensionTarget::Length(segment_at(&part, DRAWING, 350.0, 0.0)),
        value: 20.0.into(),
        placement: None,
    };
    by_hand(&mut part, size);
    // The model turns the second one.
    for x in [380.0, 420.0] {
        by_hand(&mut part, a_circle(x, 0.0, 2.0));
        by_hand(&mut part, a_point(x, 20.0));
    }
    let turned = a_pattern_of(&part, 380.0);
    by_hand(&mut part, turned);
    by_hand(&mut part, a_rectangle(DRAWING, (440.0, 0.0), (460.0, 10.0)));
    let rounded = Operation::Fillet {
        sketch: DRAWING,
        corners: vec![Corner::At(point_at(&part, DRAWING, 440.0, 0.0))],
        radius: 2.0.into(),
        construction: false,
    };
    by_hand(&mut part, rounded);
    by_hand(&mut part, a_line(DRAWING, (480.0, 0.0), (500.0, 0.0)));
    by_hand(&mut part, a_line(DRAWING, (510.0, -10.0), (510.0, 10.0)));
    by_hand(&mut part, a_line(DRAWING, (520.0, 0.0), (540.0, 0.0)));
    by_hand(&mut part, a_line(DRAWING, (520.0, 5.0), (540.0, 7.0)));
    part
}

fn a_point(x: f64, y: f64) -> Operation {
    Operation::AddPoint {
        sketch: DRAWING,
        position: DVec2::new(x, y),
        on: Vec::new(),
    }
}

fn an_arc(x: f64, y: f64) -> Operation {
    Operation::AddArc {
        sketch: DRAWING,
        center: new(x, y),
        start: new(x + 10.0, y),
        end: new(x, y + 10.0),
        construction: false,
    }
}

fn an_ellipse(x: f64, y: f64) -> Operation {
    Operation::AddEllipse {
        sketch: DRAWING,
        center: new(x, y),
        first: [new(x - 10.0, y), new(x + 10.0, y)],
        second: [new(x, y - 5.0), new(x, y + 5.0)],
        construction: false,
        drawn: None,
    }
}

fn a_pattern_of(part: &PartDocument, x: f64) -> Operation {
    Operation::CircularPattern {
        sketch: DRAWING,
        elements: vec![Element::Circle(circle_at(part, x, 0.0))],
        centre: point_at(part, DRAWING, x, 20.0),
        degrees: 90.0.into(),
        count: 3.0.into(),
    }
}

fn corner(part: &PartDocument, x: f64, y: f64) -> Corner {
    Corner::At(point_at(part, DRAWING, x, y))
}

/// What the model may do in the workshop, one of each kind, some twice.
fn what_a_model_does(part: &PartDocument) -> Vec<Operation> {
    let point = |x, y| point_at(part, DRAWING, x, y);
    let segment = |x, y| segment_at(part, DRAWING, x, y);
    let (arc, ellipse) = (ArcId(0), EllipseId(0));
    let lone = segment(490.0, 0.0);
    let axis = ChosenAxis::Trait(segment(510.0, 0.0));
    let section = part.sections()[0].cutting_plane().expect("it cuts");
    let plate = part.history.number_at(3).expect("the plate");
    let repeated = |step: f64, count: f64| RepeatsAsked {
        step: step.into(),
        count: count.into(),
    };
    vec![
        Operation::Gesture(vec![
            a_point(100.0, 60.0),
            a_line(DRAWING, (110.0, 60.0), (120.0, 60.0)),
        ]),
        Operation::Variable(VariableChange::Added {
            name: "of_the_model".to_string(),
            formula: 9.0.into(),
        }),
        Operation::Variable(VariableChange::Edited {
            variable: part.variables().named("base").expect("it is there"),
            name: "base".to_string(),
            formula: 6.0.into(),
        }),
        Operation::CreateSketch {
            plane: WorkPlane::YZ,
            on: None,
        },
        Operation::CreateSketchOnSection {
            section: 0,
            plane: section,
        },
        a_point(100.0, 60.0),
        a_line(DRAWING, (100.0, 60.0), (120.0, 60.0)),
        Operation::AddSymmetricSegment {
            sketch: DRAWING,
            middle: new(110.0, 60.0),
            end: new(120.0, 60.0),
            construction: false,
        },
        a_rectangle(DRAWING, (100.0, 60.0), (120.0, 70.0)),
        a_circle(110.0, 60.0, 5.0),
        an_arc(110.0, 60.0),
        an_ellipse(110.0, 60.0),
        Operation::MovePoint {
            sketch: DRAWING,
            point: point(480.0, 0.0),
            position: DVec2::new(478.0, 4.0),
            merged_into: None,
            on: Vec::new(),
            let_go: false,
        },
        Operation::ResizeCircle {
            sketch: DRAWING,
            circle: circle_at(part, 150.0, 0.0),
            reach: 9.0,
        },
        Operation::ResizeArc {
            sketch: DRAWING,
            arc,
            reach: 12.0,
        },
        Operation::ResizeEllipse(EllipseResize {
            sketch: DRAWING,
            ellipse,
            reach: 1.5,
        }),
        Operation::MoveMany {
            sketch: DRAWING,
            points: vec![point(480.0, 0.0), point(500.0, 0.0)],
            by: DVec2::new(1.0, 3.0),
        },
        Operation::MoveSegment {
            sketch: DRAWING,
            segment: segment(110.0, 10.0),
            by: DVec2::new(0.0, 4.0),
        },
        Operation::TurnShape {
            sketch: DRAWING,
            points: vec![point(480.0, 0.0), point(500.0, 0.0)],
            about: DVec2::new(490.0, 0.0),
            angle: 0.5,
        },
        Operation::MoveDimension {
            sketch: DRAWING,
            target: DimensionTarget::Length(segment(350.0, 0.0)),
            offset: DVec2::new(3.0, 9.0),
        },
        Operation::SetDimension {
            sketch: DRAWING,
            target: DimensionTarget::Length(lone),
            value: 22.0.into(),
            placement: None,
        },
        raised(part, AREAS, (70.0, -95.0), 5.0, ExtrusionMode::Add),
        Operation::MergePoints {
            sketch: DRAWING,
            kept: point(320.0, 0.0),
            dropped: point(321.0, 0.0),
        },
        Operation::Constrain {
            sketch: DRAWING,
            constraint: Constraint::Parallel {
                first: segment(530.0, 0.0),
                second: segment(530.0, 6.0),
            },
        },
        Operation::EraseMany {
            sketch: DRAWING,
            elements: vec![Element::Segment(lone)],
            dimensions: Vec::new(),
            constraints: Vec::new(),
        },
        Operation::Trim {
            sketch: DRAWING,
            segment: segment(295.0, 0.0),
            from: point(280.0, 0.0),
            to: point(290.0, 0.0),
        },
        Operation::TrimArc {
            sketch: DRAWING,
            arc,
            from: point(190.0, 0.0),
            to: point(180.0, 10.0),
        },
        Operation::TrimCircle {
            sketch: DRAWING,
            circle: circle_at(part, 150.0, 0.0),
            between: Some((point(158.0, 0.0), point(150.0, 8.0))),
        },
        Operation::TrimEllipse {
            sketch: DRAWING,
            ellipse,
            between: None,
        },
        Operation::Split {
            sketch: DRAWING,
            segments: vec![segment(250.0, 0.0), segment(255.0, 0.0)],
            arcs: Vec::new(),
            at: DVec2::new(250.0, 0.0),
        },
        Operation::Chamfer {
            sketch: DRAWING,
            corners: vec![corner(part, 100.0, 0.0)],
            mode: ChamferAsked::Equal(2.0.into()),
            construction: false,
        },
        Operation::Mirror {
            sketch: DRAWING,
            elements: vec![Element::Segment(lone)],
            axis,
        },
        Operation::HeldMirror(MirrorAsked {
            sketch: DRAWING,
            elements: vec![Element::Segment(lone)],
            axis,
        }),
        a_pattern_of(part, 420.0),
        Operation::RectangularPattern {
            sketch: DRAWING,
            elements: vec![Element::Circle(circle_at(part, 420.0, 0.0))],
            direction: ChosenAxis::Sketch(SketchAxis::U),
            along: repeated(5.0, 2.0),
            across: repeated(-30.0, 2.0),
        },
        Operation::Fillet {
            sketch: DRAWING,
            corners: vec![corner(part, 100.0, 0.0)],
            radius: 2.0.into(),
            construction: false,
        },
        Operation::Revolve {
            sketch: AREAS,
            areas: part.areas_at(AREAS, &[DVec2::new(5.0, -95.0)]),
            axis: RevolutionAxis::Sketch(SketchAxis::U),
            angle: 90.0.into(),
            mode: ExtrusionMode::Add,
        },
        Operation::Blend {
            edges: vec![an_edge_of_the_top(part, 10.0, 15.0)],
            shape: BlendShape::Fillet,
            size: 1.0.into(),
        },
        Operation::CutChange(CutChange::Reshape {
            sketch: DRAWING,
            cut: part.sketches()[DRAWING]
                .live_corner_cuts()
                .next()
                .expect("a corner is rounded")
                .0,
            value: CutAsked::Fillet(3.0.into()),
        }),
        Operation::PatternChange(PatternChange {
            laid_by: part.patterns_of(DRAWING)[0],
            sketch: DRAWING,
            elements: vec![Element::Circle(circle_at(part, 380.0, 0.0))],
            centre: point(380.0, 20.0),
            degrees: 60.0.into(),
            count: 5.0.into(),
        }),
        Operation::EditMatter {
            raised_by: plate,
            to: Box::new(raised(
                part,
                DRAWING,
                (20.0, 15.0),
                14.0,
                ExtrusionMode::Add,
            )),
        },
        Operation::SaveSection(a_section(WorkPlane::XY, 5.0)),
        Operation::EditSection {
            section: 0,
            to: a_section(WorkPlane::XZ, -7.0),
        },
        Operation::DeleteSection { section: 1 },
    ]
}

/// What the user does after: nothing of it touches what the model did, and all
/// of it is named by a rank or a number given after the model's.
fn what_the_user_does_next(part: &mut PartDocument) {
    let set_later = |part: &PartDocument, value: f64| match part.variables().named("later") {
        None => VariableChange::Added {
            name: "later".to_string(),
            formula: value.into(),
        },
        Some(variable) => VariableChange::Edited {
            variable,
            name: "later".to_string(),
            formula: value.into(),
        },
    };
    let added = set_later(part, 12.0);
    by_hand(part, Operation::Variable(added));
    by_hand(part, a_line(DRAWING, (600.0, 0.0), (620.0, 0.0)));
    let from_its_end = Operation::AddSegment {
        sketch: DRAWING,
        start: PointRef::Existing(point_at(part, DRAWING, 620.0, 0.0)),
        end: new(620.0, 20.0),
        construction: false,
    };
    by_hand(part, from_its_end);
    let upright = segment_at(part, DRAWING, 620.0, 10.0);
    let along = segment_at(part, DRAWING, 610.0, 0.0);
    by_hand(
        part,
        Operation::Constrain {
            sketch: DRAWING,
            constraint: Constraint::Perpendicular {
                first: along,
                second: upright,
            },
        },
    );
    let twice = part.variables().read("later * 2").expect("it reads");
    by_hand(
        part,
        Operation::SetDimension {
            sketch: DRAWING,
            target: DimensionTarget::Length(upright),
            value: twice,
            placement: None,
        },
    );

    by_hand(part, a_rectangle(DRAWING, (600.0, 50.0), (620.0, 70.0)));
    let block = raised(part, DRAWING, (610.0, 60.0), 10.0, ExtrusionMode::Add);
    let block = by_hand(part, block);
    let over = DVec3::new(610.0, 60.0, 1000.0);
    let face = face_met(part, over, DVec3::NEG_Z);
    let top = part.body().plane_of(face).expect("the top is flat");
    let plane = WorkPlane::from_face(&top.corners, top.normal, DVec3::Y);
    let on = Some(FaceAnchor { face, up: DVec3::Y });
    by_hand(part, Operation::CreateSketch { plane, on });
    let sketch = part.sketches().len() - 1;
    let from_its_origin = DVec3::new(610.0, 60.0, 10.0) - plane.origin;
    let middle = DVec2::new(from_its_origin.dot(plane.u), from_its_origin.dot(plane.v));
    by_hand(
        part,
        Operation::AddCircle {
            sketch,
            center: PointRef::New(middle),
            radius: 3.0,
            rim: Vec::new(),
            construction: false,
        },
    );
    let hole = raised(part, sketch, middle.into(), -5.0, ExtrusionMode::Cut);
    by_hand(part, hole);
    let edge = an_edge_of_the_top(part, 605.0, 65.0);
    by_hand(
        part,
        Operation::Blend {
            edges: vec![edge],
            shape: BlendShape::Fillet,
            size: 1.0.into(),
        },
    );

    let across = Operation::SaveSection(a_section(WorkPlane::XZ, -60.0));
    by_hand(part, across);
    let section = part.sections().pop().expect("it was just saved");
    let plane = section.cutting_plane().expect("it cuts");
    let section = section.id;
    by_hand(part, Operation::CreateSketchOnSection { section, plane });
    by_hand(part, a_line_at(part.sketches().len() - 1, 5.0));
    let higher = raised(part, DRAWING, (610.0, 60.0), 12.0, ExtrusionMode::Add);
    by_hand(
        part,
        Operation::EditMatter {
            raised_by: block,
            to: Box::new(higher),
        },
    );
    let edited = set_later(part, 10.0);
    by_hand(part, Operation::Variable(edited));
}

/// The name of the kind an operation is of, as the format writes it.
fn kind(operation: &Operation) -> String {
    let written = format!("{operation:?}");
    let ends = written.find(|letter: char| !letter.is_alphanumeric());
    written[..ends.unwrap_or(written.len())].to_string()
}

/// A part stands on its import for good.
const NEVER_TAKEN_OUT: &str = "Import";

#[test]
fn every_kind_the_format_knows_is_tried() {
    let source = include_str!("../src/history/operation.rs");
    let (_, listed) = source.split_once("pub enum Operation {").expect("the enum");
    let (listed, _) = listed.split_once("\n}").expect("its end");
    let known: BTreeSet<String> = listed
        .lines()
        .filter_map(|line| line.strip_prefix("    "))
        .filter(|line| line.starts_with(|letter: char| letter.is_ascii_uppercase()))
        .map(|line| {
            let name = line.split(|letter: char| !letter.is_alphanumeric()).next();
            name.expect("a name").to_string()
        })
        .collect();
    assert!(known.contains("AddSegment"), "not read: {known:?}");

    let mut tried: BTreeSet<String> = what_a_model_does(&a_workshop()).iter().map(kind).collect();
    tried.insert(NEVER_TAKEN_OUT.to_string());

    assert_eq!(tried, known, "give a kind its line in `what_a_model_does`");
}

#[test]
fn each_kind_of_operation_out_of_the_middle_was_never_done() {
    let workshop = a_workshop();
    let mut never_done = workshop.clone();
    what_the_user_does_next(&mut never_done);
    let expected = standing(&never_done);
    assert_eq!(expected.broken, 0, "the fixture wants all of it to hold");
    assert_eq!(
        expected.drawings.len(),
        4,
        "the fixture wants four drawings"
    );

    let mut wrong = Vec::new();
    for operation in what_a_model_does(&workshop) {
        let kind = kind(&operation);
        let mut part = workshop.clone();
        let done = by_a_model(&mut part, operation);
        assert_ne!(
            standing(&part),
            standing(&workshop),
            "{kind}: the fixture wants the model to change the part",
        );
        what_the_user_does_next(&mut part);
        let before = part.clone();
        let user_s = |standing: Standing| {
            let drawings = standing.drawings.into_iter().flatten();
            let far = drawings.filter(|line| line.contains("(6"));
            far.collect::<Vec<_>>()
        };
        assert_eq!(
            (standing(&before).broken, user_s(standing(&before))),
            (0, user_s(expected.clone())),
            "{kind}: the fixture wants the two to work apart",
        );

        if !the_model_undoes(&mut part) || in_effect(&part).contains(&done) {
            wrong.push(format!("{kind}: not taken out"));
            continue;
        }
        let left = in_effect(&before).into_iter().filter(|one| *one != done);
        assert_eq!(in_effect(&part), left.collect::<Vec<_>>(), "{kind}");
        for (when, part) in [("taken out", &part), ("opened again", &reopened(&part))] {
            if standing(part) != expected {
                let now = standing(part);
                wrong.push(format!("{kind}, {when}: {now:?}\n  for {expected:?}"));
            }
        }

        assert!(the_model_redoes(&mut part), "{kind}: not put back");
        assert_eq!(part.history, before.history, "{kind}, put back");
        assert_eq!(standing(&part), standing(&before), "{kind}, put back");
        assert_eq!(
            format!("{:?}", part.sketches()),
            format!("{:?}", before.sketches()),
            "{kind}, put back: the names",
        );
    }

    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn what_the_user_laid_on_something_gone_waits_for_it() {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch());
    by_a_model(&mut part, a_line_at(0, 10.0));
    by_hand(&mut part, a_line_at(0, 20.0));
    let size = Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Length(segment_at(&part, 0, 15.0, 10.0)),
        value: 30.0.into(),
        placement: None,
    };
    let size = by_hand(&mut part, size);
    let before = part.clone();

    assert!(the_model_undoes(&mut part), "the line is not taken out");

    for (when, part) in [("live", &part), ("opened again", &reopened(&part))] {
        let drawing = &part.sketches()[0];
        assert_eq!(drawing.live_segments().count(), 1, "{when}");
        let sizes = drawing.dimensions();
        assert!(sizes.is_empty(), "{when}, on another line: {sizes:?}");
        assert!(part.broken_steps().contains(&size), "{when}: not told");
        assert!(in_effect(part).contains(&size), "{when}: the user's own");
    }
    assert!(the_model_redoes(&mut part), "nothing is put back");
    assert_eq!(standing(&part), standing(&before));
    assert_eq!(part.sketches()[0].dimensions().len(), 1);
}

#[test]
fn a_sketch_the_model_drew_in_goes_and_comes_back_whole() {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_line_at(0, 0.0));
    by_hand(&mut part, a_sketch());
    by_a_model(&mut part, a_line_at(1, 10.0));
    by_a_model(&mut part, a_sketch());
    by_a_model(&mut part, a_line_at(2, 20.0));
    let before = part.clone();

    assert!(part.undo(), "the sketch is not undone");

    for (when, part) in [("live", &part), ("opened again", &reopened(&part))] {
        let there = [0, 1, 2].map(|sketch| is_there(part, sketch));
        assert_eq!(there, [true, false, true], "{when}");
        let heights = [0, 2].map(|sketch| {
            let drawing = &part.sketches()[sketch];
            let (_, side) = drawing.live_segments().next().expect("its line");
            drawing.points()[side.start.0].y
        });
        assert!(heights[0].abs() < 1e-9, "{when}: {heights:?}");
        assert!((heights[1] - 20.0).abs() < 1e-9, "{when}: {heights:?}");
    }
    assert!(part.redo(), "the sketch does not come back");
    assert_eq!(part.history, before.history);
    assert_eq!(standing(&part), standing(&before));
}

fn a_circle_to_repeat(part: &mut PartDocument) {
    by_hand(part, a_circle(100.0, 0.0, 2.0));
    by_hand(part, a_point(100.0, 20.0));
}

fn a_variable(part: &mut PartDocument, name: &str, value: f64) {
    let added = VariableChange::Added {
        name: name.to_string(),
        formula: value.into(),
    };
    by_hand(part, Operation::Variable(added));
}

fn set_to(part: &PartDocument, name: &str, value: f64) -> Operation {
    Operation::Variable(VariableChange::Edited {
        variable: part.variables().named(name).expect("it is there"),
        name: name.to_string(),
        formula: value.into(),
    })
}

fn turned(part: &PartDocument, degrees: &str, count: &str) -> Operation {
    let read = |formula| part.variables().read(formula).expect("it reads");
    Operation::CircularPattern {
        sketch: DRAWING,
        elements: vec![Element::Circle(circle_at(part, 100.0, 0.0))],
        centre: point_at(part, DRAWING, 100.0, 20.0),
        degrees: read(degrees),
        count: read(count),
    }
}

fn turned_again(part: &PartDocument, count: f64) -> Operation {
    Operation::PatternChange(PatternChange {
        laid_by: part.patterns_of(DRAWING)[0],
        sketch: DRAWING,
        elements: vec![Element::Circle(circle_at(part, 100.0, 0.0))],
        centre: point_at(part, DRAWING, 100.0, 20.0),
        degrees: 30.0.into(),
        count: count.into(),
    })
}

fn a_stretch_out_of_the_ellipse(
    part: &PartDocument,
    from: (f64, f64),
    to: (f64, f64),
) -> Operation {
    let point = |(x, y)| point_at(part, DRAWING, x, y);
    Operation::TrimEllipse {
        sketch: DRAWING,
        ellipse: EllipseId(0),
        between: Some((point(from), point(to))),
    }
}

/// Something of the model's that leaves an operation of the user's laying less
/// than it does without it.
struct LaysLess {
    what: &'static str,
    drawn: fn(&mut PartDocument),
    by_the_model: fn(&PartDocument) -> Operation,
    /// Whether the names of the segments drawn after move with it, those of the
    /// points moving with each.
    moves_segments: bool,
    /// What lays less, when it was not drawn before.
    then_by_the_user: Option<fn(&PartDocument) -> Operation>,
}

const LAY_LESS: [LaysLess; 8] = [
    LaysLess {
        what: "the variable that counts a circular pattern",
        drawn: |part| {
            a_variable(part, "copies", 5.0);
            a_circle_to_repeat(part);
            by_hand(part, turned(part, "30", "copies"));
        },
        by_the_model: |part| set_to(part, "copies", 3.0),
        moves_segments: false,
        then_by_the_user: None,
    },
    LaysLess {
        what: "the variable that turns a pattern, onto a full turn of fewer",
        drawn: |part| {
            a_variable(part, "turn", 60.0);
            a_circle_to_repeat(part);
            by_hand(part, turned(part, "turn", "6"));
        },
        by_the_model: |part| set_to(part, "turn", 90.0),
        moves_segments: false,
        then_by_the_user: None,
    },
    LaysLess {
        what: "the variable that counts a rectangular pattern",
        drawn: |part| {
            a_variable(part, "rows", 3.0);
            a_circle_to_repeat(part);
            let rows = part.variables().read("rows").expect("it reads");
            let rows = Operation::RectangularPattern {
                sketch: DRAWING,
                elements: vec![Element::Circle(circle_at(part, 100.0, 0.0))],
                direction: ChosenAxis::Sketch(SketchAxis::U),
                along: RepeatsAsked {
                    step: 8.0.into(),
                    count: 2.0.into(),
                },
                across: RepeatsAsked {
                    step: (-9.0).into(),
                    count: rows,
                },
            };
            by_hand(part, rows);
        },
        by_the_model: |part| set_to(part, "rows", 2.0),
        moves_segments: false,
        then_by_the_user: None,
    },
    LaysLess {
        what: "an edit of a pattern, edited again by the user",
        drawn: |part| {
            a_circle_to_repeat(part);
            by_hand(part, turned(part, "30", "3"));
        },
        by_the_model: |part| turned_again(part, 5.0),
        moves_segments: false,
        then_by_the_user: Some(|part| turned_again(part, 6.0)),
    },
    LaysLess {
        what: "a trim of an ellipse, beside the user's",
        drawn: |part| {
            by_hand(part, an_ellipse(100.0, 0.0));
            by_hand(
                part,
                a_stretch_out_of_the_ellipse(part, (100.0, -5.0), (110.0, 0.0)),
            );
        },
        by_the_model: |part| a_stretch_out_of_the_ellipse(part, (90.0, 0.0), (100.0, -5.0)),
        moves_segments: false,
        then_by_the_user: Some(|part| {
            a_stretch_out_of_the_ellipse(part, (100.0, 5.0), (90.0, 0.0))
        }),
    },
    LaysLess {
        what: "two ends made one, mirrored by the user",
        drawn: |part| {
            by_hand(part, a_line(DRAWING, (100.0, 0.0), (110.0, 0.0)));
            by_hand(part, a_line(DRAWING, (110.5, 0.0), (120.0, 5.0)));
        },
        by_the_model: |part| Operation::MergePoints {
            sketch: DRAWING,
            kept: point_at(part, DRAWING, 110.0, 0.0),
            dropped: point_at(part, DRAWING, 110.5, 0.0),
        },
        moves_segments: false,
        then_by_the_user: Some(|part| Operation::Mirror {
            sketch: DRAWING,
            elements: part.sketches()[DRAWING]
                .live_segments()
                .filter(|(_, side)| part.sketches()[DRAWING].points()[side.start.0].x > 90.0)
                .map(|(segment, _)| Element::Segment(segment))
                .collect(),
            axis: ChosenAxis::Sketch(SketchAxis::V),
        }),
    },
    LaysLess {
        what: "an end moved onto the axis the user mirrors about",
        drawn: |part| {
            by_hand(part, a_line(DRAWING, (3.0, 100.0), (33.0, 100.0)));
        },
        by_the_model: |part| Operation::MovePoint {
            sketch: DRAWING,
            point: point_at(part, DRAWING, 3.0, 100.0),
            position: DVec2::new(0.0, 100.0),
            merged_into: None,
            on: Vec::new(),
            let_go: false,
        },
        moves_segments: false,
        then_by_the_user: Some(|part| {
            let far = point_at(part, DRAWING, 33.0, 100.0);
            let mut segments = part.sketches()[DRAWING].live_segments();
            let line = segments.find(|(_, side)| side.end == far);
            Operation::HeldMirror(MirrorAsked {
                sketch: DRAWING,
                elements: vec![Element::Segment(line.expect("the line").0)],
                axis: ChosenAxis::Sketch(SketchAxis::V),
            })
        }),
    },
    LaysLess {
        what: "an end moved onto the crossing the user splits at",
        drawn: |part| {
            by_hand(part, a_line(DRAWING, (100.0, 0.0), (130.0, 0.0)));
            by_hand(part, a_line(DRAWING, (110.0, -10.0), (110.0, 10.0)));
        },
        by_the_model: |part| Operation::MovePoint {
            sketch: DRAWING,
            point: point_at(part, DRAWING, 130.0, 0.0),
            position: DVec2::new(110.0, 0.0),
            merged_into: None,
            on: Vec::new(),
            let_go: false,
        },
        moves_segments: true,
        then_by_the_user: Some(|part| {
            let from = point_at(part, DRAWING, 100.0, 0.0);
            let mut segments = part.sketches()[DRAWING].live_segments();
            let along = segments.find(|(_, side)| side.start == from);
            Operation::Split {
                sketch: DRAWING,
                segments: vec![
                    along.expect("the line").0,
                    segment_at(part, DRAWING, 110.0, 0.0),
                ],
                arcs: Vec::new(),
                at: DVec2::new(110.0, 0.0),
            }
        }),
    },
];

fn a_length(part: &PartDocument, middle: (f64, f64), value: f64) -> Operation {
    Operation::SetDimension {
        sketch: DRAWING,
        target: DimensionTarget::Length(segment_at(part, DRAWING, middle.0, middle.1)),
        value: value.into(),
        placement: None,
    }
}

/// What an operation names of what was drawn just before it.
#[derive(Clone, Copy, PartialEq)]
enum Names {
    Nothing,
    Segments,
    OtherElements,
}

struct Later {
    what: &'static str,
    names: Names,
    operation: fn(&PartDocument) -> Operation,
}

const fn later(
    what: &'static str,
    names: Names,
    operation: fn(&PartDocument) -> Operation,
) -> Later {
    Later {
        what,
        names,
        operation,
    }
}

/// What the user does after, in this order.
const LATER: [Later; 15] = [
    later("a line", Names::Nothing, |_| a_line_at(DRAWING, 600.0)),
    later("another", Names::Nothing, |_| a_line_at(DRAWING, 610.0)),
    later("a third", Names::Nothing, |_| a_line_at(DRAWING, 620.0)),
    later("a circle", Names::Nothing, |_| a_circle(300.0, 600.0, 5.0)),
    later("another circle", Names::Nothing, |_| {
        a_circle(330.0, 600.0, 5.0)
    }),
    later("a rectangle", Names::Nothing, |_| {
        a_rectangle(DRAWING, (400.0, 600.0), (420.0, 610.0))
    }),
    later("a size on the line", Names::Segments, |part| {
        a_length(part, (15.0, 600.0), 42.0)
    }),
    later("the other moved", Names::Segments, |part| {
        Operation::MoveSegment {
            sketch: DRAWING,
            segment: segment_at(part, DRAWING, 15.0, 610.0),
            by: DVec2::new(0.0, 3.0),
        }
    }),
    later("the third erased", Names::Segments, |part| {
        erasing(
            &[segment_at(part, DRAWING, 15.0, 620.0)],
            Vec::new(),
            Vec::new(),
        )
    }),
    later("the circle resized", Names::OtherElements, |part| {
        Operation::ResizeCircle {
            sketch: DRAWING,
            circle: circle_at(part, 300.0, 600.0),
            reach: 7.0,
        }
    }),
    later("the other circle moved", Names::OtherElements, |part| {
        Operation::MoveMany {
            sketch: DRAWING,
            points: vec![point_at(part, DRAWING, 330.0, 600.0)],
            by: DVec2::new(5.0, 0.0),
        }
    }),
    later("an ellipse", Names::Nothing, |_| an_ellipse(500.0, 600.0)),
    later("the ellipse resized", Names::OtherElements, |part| {
        let drawing = &part.sketches()[DRAWING];
        let mut ellipses = drawing.live_ellipses();
        let far = ellipses.find(|(_, one)| drawing.points()[one.center.0].x > 400.0);
        Operation::ResizeEllipse(EllipseResize {
            sketch: DRAWING,
            ellipse: far.expect("the ellipse").0,
            reach: 1.5,
        })
    }),
    later("the rectangle raised", Names::Segments, |part| {
        raised(part, DRAWING, (410.0, 605.0), 10.0, ExtrusionMode::Add)
    }),
    later("a size on a line of before", Names::Nothing, |part| {
        a_length(part, (15.0, -50.0), 36.0)
    }),
];

/// Those of the later operations not left out by name, done by the user: the
/// number of each, what it is, and whether its name may have moved.
fn each_done(
    case: &LaysLess,
    part: &mut PartDocument,
    left_out: &BTreeSet<&str>,
) -> Vec<(u32, &'static str, bool)> {
    let asked = LATER.iter().filter(|one| !left_out.contains(one.what));
    let done = asked.map(|one| {
        let operation = (one.operation)(part);
        let may_wait = match one.names {
            Names::Nothing => false,
            Names::Segments => case.moves_segments,
            Names::OtherElements => true,
        };
        (by_hand(part, operation), one.what, may_wait)
    });
    done.collect()
}
/// Nothing if each of these did what it meant or is said broken, the part
/// being what `without` makes of it with the broken ones never done.
fn told_from(
    part: &PartDocument,
    done: &[(u32, &'static str, bool)],
    without: impl Fn(&BTreeSet<&str>) -> PartDocument,
) -> Option<String> {
    let broken = part.broken_steps();
    let said = done.iter().filter(|(number, ..)| broken.contains(number));
    let said: Vec<_> = said.collect();
    if let Some((_, what, _)) = said.iter().find(|(_, _, may_wait)| !may_wait) {
        return Some(format!("{what:?} is said broken: its name does not move"));
    }
    if broken.len() != said.len() {
        return Some(format!("{broken:?} are said broken, of {done:?}"));
    }
    let left_out: BTreeSet<&str> = said.iter().map(|(_, what, _)| *what).collect();
    let (stands, meant) = (standing(part), standing(&without(&left_out)));
    if stands.volume != meant.volume {
        let (now, then) = (&stands.volume, &meant.volume);
        return Some(format!("raised {now} for {then}, {left_out:?} said broken"));
    }
    let [now, then] = [&stands, &meant].map(|one| one.drawings.concat());
    let only_in = |one: &[String], other: &[String]| -> Vec<String> {
        let only = one.iter().filter(|line| !other.contains(line));
        only.cloned().collect()
    };
    (now != then).then(|| {
        let (there, missing) = (only_in(&now, &then), only_in(&then, &now));
        format!("{left_out:?} said broken, there: {there:?}, missing: {missing:?}")
    })
}

/// What is wrong with one case, or that the part could not be read at all, so
/// that one does not hide the others.
fn told_whole(what: &str, tries: impl FnOnce() -> Vec<String>) -> Vec<String> {
    let told = std::panic::catch_unwind(std::panic::AssertUnwindSafe(tries));
    told.unwrap_or_else(|_| vec![format!("{what}: it panics, as said above")])
}

fn all_told(wrong: &[String]) {
    let all = wrong.join("\n");
    assert!(wrong.is_empty(), "{} wrong:\n{all}", wrong.len());
}

/// The part before the model comes, with the line of before, and the size that
/// says what a millimetre is: a first one among what is done later would.
fn drawn_before(case: &LaysLess) -> PartDocument {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_line_at(DRAWING, -80.0));
    let first = a_length(&part, (15.0, -80.0), 30.0);
    by_hand(&mut part, first);
    by_hand(&mut part, a_line_at(DRAWING, -50.0));
    (case.drawn)(&mut part);
    part
}

fn the_model_comes(case: &LaysLess, part: &mut PartDocument) {
    let operation = (case.by_the_model)(part);
    by_a_model(part, operation);
}

fn the_user_goes_on(case: &LaysLess, part: &mut PartDocument) {
    if let Some(operation) = case.then_by_the_user {
        by_hand(part, operation(part));
    }
}

/// The part the model never came to, or the one it never undid anything in, with
/// some of what the user does after left out.
fn worked_on(case: &LaysLess, with_the_model: bool, left_out: &BTreeSet<&str>) -> PartDocument {
    let mut part = drawn_before(case);
    if with_the_model {
        the_model_comes(case, &mut part);
    }
    the_user_goes_on(case, &mut part);
    each_done(case, &mut part, left_out);
    part
}

fn grown_back(case: &LaysLess) -> Vec<String> {
    let what = case.what;
    let mut part = drawn_before(case);
    the_model_comes(case, &mut part);
    the_user_goes_on(case, &mut part);
    let done = each_done(case, &mut part, &BTreeSet::new());
    let before = part.clone();
    assert_eq!(standing(&before).broken, 0, "{what}: the fixture holds");

    assert!(the_model_undoes(&mut part), "{what}: not taken out");

    let mut wrong = Vec::new();
    for (when, part) in [("live", &part), ("opened again", &reopened(&part))] {
        let told = told_from(part, &done, |left_out| worked_on(case, false, left_out));
        wrong.extend(told.map(|told| format!("{what}, {when}: {told}")));
    }
    assert!(the_model_redoes(&mut part), "{what}: not put back");
    assert_eq!(part.history, before.history, "{what}, put back");
    assert_eq!(standing(&part), standing(&before), "{what}, put back");
    wrong
}

#[test]
fn a_count_that_grows_back_moves_no_name_in_silence() {
    let each = LAY_LESS.iter();
    let wrong = each.flat_map(|case| told_whole(case.what, || grown_back(case)));
    all_told(&wrong.collect::<Vec<_>>());
}

fn shrunk_again(case: &LaysLess) -> Vec<String> {
    let what = case.what;
    let mut part = drawn_before(case);
    the_model_comes(case, &mut part);
    the_user_goes_on(case, &mut part);
    assert!(the_model_undoes(&mut part), "{what}: not taken out");
    let done = each_done(case, &mut part, &BTreeSet::new());
    assert_eq!(standing(&part).broken, 0, "{what}: the fixture holds");

    assert!(the_model_redoes(&mut part), "{what}: not put back");

    let mut wrong = Vec::new();
    for (when, part) in [("live", &part), ("opened again", &reopened(&part))] {
        let told = told_from(part, &done, |left_out| worked_on(case, true, left_out));
        wrong.extend(told.map(|told| format!("{what}, {when}: {told}")));
    }
    wrong
}

#[test]
fn a_count_that_shrinks_again_moves_no_name_in_silence() {
    let each = LAY_LESS.iter();
    let wrong = each.flat_map(|case| told_whole(case.what, || shrunk_again(case)));
    all_told(&wrong.collect::<Vec<_>>());
}

/// The faces of the block from (200, 0) to (230, 30), 20 high: from where each
/// is met, going which way.
const FACES: [(&str, DVec3, DVec3); 5] = [
    ("top", DVec3::new(215.0, 15.0, 1000.0), DVec3::NEG_Z),
    ("left", DVec3::new(190.0, 15.0, 15.0), DVec3::X),
    ("right", DVec3::new(1000.0, 15.0, 15.0), DVec3::NEG_X),
    ("front", DVec3::new(215.0, -1000.0, 15.0), DVec3::Y),
    ("back", DVec3::new(215.0, 1000.0, 15.0), DVec3::NEG_Y),
];

/// A block raised after a plate a pattern pierces, and a drawing on one of its
/// faces: they are numbered on from those of the plate.
#[test]
fn a_count_that_grows_back_lays_no_drawing_on_another_face() {
    let mut pierced = an_empty_part();
    a_variable(&mut pierced, "copies", 5.0);
    by_hand(&mut pierced, a_sketch());
    a_circle_to_repeat(&mut pierced);
    let pattern = turned(&pierced, "30", "copies");
    by_hand(&mut pierced, pattern);
    by_hand(
        &mut pierced,
        a_rectangle(DRAWING, (60.0, -20.0), (140.0, 60.0)),
    );
    let plate = raised(&pierced, DRAWING, (65.0, -15.0), 10.0, ExtrusionMode::Add);
    by_hand(&mut pierced, plate);

    let mut wrong = Vec::new();
    for (named, from, going) in FACES {
        let draws = |part: &mut PartDocument| {
            by_hand(part, a_sketch());
            by_hand(part, a_rectangle(1, (200.0, 0.0), (230.0, 30.0)));
            let block = raised(part, 1, (215.0, 15.0), 20.0, ExtrusionMode::Add);
            by_hand(part, block);
            let face = face_met(part, from, going);
            let flat = part.body().plane_of(face).expect("it is flat");
            let up = match going.z == 0.0 {
                true => DVec3::Z,
                false => DVec3::Y,
            };
            let plane = WorkPlane::from_face(&flat.corners, flat.normal, up);
            let on = Some(FaceAnchor { face, up });
            by_hand(part, Operation::CreateSketch { plane, on });
        };
        let mut never_done = pierced.clone();
        draws(&mut never_done);
        let mut part = pierced.clone();
        let fewer = set_to(&part, "copies", 3.0);
        by_a_model(&mut part, fewer);
        draws(&mut part);
        assert!(!part.is_adrift(2), "{named}: the fixture holds");

        assert!(the_model_undoes(&mut part), "{named}: not taken out");

        let meant = never_done.sketches()[2].plane;
        for (when, part) in [("live", &part), ("opened again", &reopened(&part))] {
            let plane = part.sketches()[2].plane;
            if plane != meant && !part.is_adrift(2) {
                wrong.push(format!("{named}, {when}: on {plane:?}, not {meant:?}"));
            }
        }
    }
    all_told(&wrong);
}

/// What the user drew: two lines, a rectangle rounded at one corner, a circle
/// and the point it turns about.
fn drawn_by_the_user() -> PartDocument {
    let mut part = an_empty_part();
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_line_at(DRAWING, 0.0));
    by_hand(&mut part, a_line_at(DRAWING, 20.0));
    by_hand(&mut part, a_rectangle(DRAWING, (50.0, 0.0), (80.0, 20.0)));
    let rounded = rounding(&part, &[(50.0, 0.0)]);
    by_hand(&mut part, rounded);
    a_circle_to_repeat(&mut part);
    part
}

fn rounding(part: &PartDocument, corners: &[(f64, f64)]) -> Operation {
    let corners = corners.iter().map(|(x, y)| corner(part, *x, *y));
    Operation::Fillet {
        sketch: DRAWING,
        corners: corners.collect(),
        radius: 2.0.into(),
        construction: false,
    }
}

fn erasing(
    elements: &[SegmentId],
    dimensions: Vec<DimensionTarget>,
    constraints: Vec<Constraint>,
) -> Operation {
    Operation::EraseMany {
        sketch: DRAWING,
        elements: elements.iter().map(|one| Element::Segment(*one)).collect(),
        dimensions,
        constraints,
    }
}

/// Something the model does, and what the user does to it and to something of
/// theirs in one operation: told whether the model's is there, since without it
/// the user does it to theirs alone, or to nothing.
struct OnBoth {
    what: &'static str,
    by_the_model: fn(&mut PartDocument),
    by_the_user: fn(&PartDocument, bool) -> Option<Operation>,
}

fn the_model_s_line(part: &mut PartDocument) {
    by_a_model(part, a_line_at(DRAWING, 10.0));
}

fn segments_of_both(part: &PartDocument, with_the_model_s: bool) -> Vec<SegmentId> {
    let heights = [10.0, 0.0].into_iter();
    let heights = heights.filter(|height| with_the_model_s || *height == 0.0);
    heights
        .map(|height| segment_at(part, DRAWING, 15.0, height))
        .collect()
}

fn ends_of_both(part: &PartDocument, with_the_model_s: bool) -> Vec<PointId> {
    let sides = segments_of_both(part, with_the_model_s).into_iter();
    let ends = sides.flat_map(|side| {
        let side = part.sketches()[DRAWING].segments()[side.0];
        [side.start, side.end]
    });
    ends.collect()
}

fn every_cut(part: &PartDocument) -> Vec<CornerCutId> {
    let cuts = part.sketches()[DRAWING].live_corner_cuts();
    cuts.map(|(cut, _)| cut).collect()
}

const LAYING_NOTHING: [OnBoth; 8] = [
    OnBoth {
        what: "both lines erased",
        by_the_model: the_model_s_line,
        by_the_user: |part, both| {
            Some(erasing(
                &segments_of_both(part, both),
                Vec::new(),
                Vec::new(),
            ))
        },
    },
    OnBoth {
        what: "the model's line alone erased",
        by_the_model: the_model_s_line,
        by_the_user: |part, both| {
            let line = both.then(|| segment_at(part, DRAWING, 15.0, 10.0))?;
            Some(erasing(&[line], Vec::new(), Vec::new()))
        },
    },
    OnBoth {
        what: "a size of the model's erased with a line",
        by_the_model: |part| {
            the_model_s_line(part);
            by_a_model(part, a_length(part, (15.0, 10.0), 30.0));
        },
        by_the_user: |part, both| {
            let size = || DimensionTarget::Length(segment_at(part, DRAWING, 15.0, 10.0));
            let sizes = both.then(size).into_iter().collect();
            let line = segment_at(part, DRAWING, 15.0, 0.0);
            Some(erasing(&[line], sizes, Vec::new()))
        },
    },
    OnBoth {
        what: "a rule of the model's erased with a line",
        by_the_model: |part| {
            the_model_s_line(part);
            let constraint = the_rule_of_the_model_s(part);
            by_a_model(
                part,
                Operation::Constrain {
                    sketch: DRAWING,
                    constraint,
                },
            );
        },
        by_the_user: |part, both| {
            let rules = both.then(|| the_rule_of_the_model_s(part));
            let line = segment_at(part, DRAWING, 15.0, 0.0);
            Some(erasing(&[line], Vec::new(), rules.into_iter().collect()))
        },
    },
    OnBoth {
        what: "a fillet of the model's taken off and a line erased",
        by_the_model: |part| {
            by_a_model(part, rounding(part, &[(80.0, 20.0)]));
        },
        by_the_user: |part, both| {
            let selection = every_cut(part).into_iter().skip(1).map(Selection::Cut);
            let line = segment_at(part, DRAWING, 15.0, 0.0);
            let line = Selection::Element(Element::Segment(line));
            let selection: Vec<Selection> = selection.chain([line]).collect();
            assert_eq!(selection.len(), 1 + usize::from(both), "the selection");
            erasure_of(DRAWING, &selection)
        },
    },
    OnBoth {
        what: "both fillets taken off",
        by_the_model: |part| {
            by_a_model(part, rounding(part, &[(80.0, 20.0)]));
        },
        by_the_user: |part, both| {
            let cuts = every_cut(part);
            assert_eq!(cuts.len(), 1 + usize::from(both), "the cuts");
            Some(Operation::CutChange(CutChange::TakeOff {
                sketch: DRAWING,
                cuts,
            }))
        },
    },
    OnBoth {
        what: "both lines moved",
        by_the_model: the_model_s_line,
        by_the_user: |part, both| {
            Some(Operation::MoveMany {
                sketch: DRAWING,
                points: ends_of_both(part, both),
                by: DVec2::new(3.0, -7.0),
            })
        },
    },
    OnBoth {
        what: "both lines turned",
        by_the_model: the_model_s_line,
        by_the_user: |part, both| {
            Some(Operation::TurnShape {
                sketch: DRAWING,
                points: ends_of_both(part, both),
                about: DVec2::new(15.0, 5.0),
                angle: 0.5,
            })
        },
    },
];

fn the_rule_of_the_model_s(part: &PartDocument) -> Constraint {
    Constraint::Parallel {
        first: segment_at(part, DRAWING, 15.0, 10.0),
        second: segment_at(part, DRAWING, 15.0, 20.0),
    }
}

fn the_model_undoes_all(part: &mut PartDocument) {
    assert!(the_model_undoes(part), "not taken out");
    while the_model_undoes(part) {}
}

fn the_model_redoes_all(part: &mut PartDocument) {
    assert!(the_model_redoes(part), "not put back");
    while the_model_redoes(part) {}
}

#[test]
fn what_lays_nothing_is_done_to_the_rest() {
    let mut wrong = Vec::new();
    for OnBoth {
        what,
        by_the_model,
        by_the_user,
    } in LAYING_NOTHING
    {
        let mut to_the_rest = drawn_by_the_user();
        if let Some(operation) = by_the_user(&to_the_rest, false) {
            by_hand(&mut to_the_rest, operation);
        }
        let mut part = drawn_by_the_user();
        by_the_model(&mut part);
        let operation = by_the_user(&part, true).expect("it does something to both");
        let done = by_hand(&mut part, operation);
        let before = part.clone();

        the_model_undoes_all(&mut part);

        assert!(in_effect(&part).contains(&done), "{what}: the user's own");
        for (when, part) in [("live", &part), ("opened again", &reopened(&part))] {
            let (now, meant) = (standing(part), standing(&to_the_rest));
            if now != meant {
                let broken = part.broken_steps();
                wrong.push(format!(
                    "{what}, {when}: {broken:?} said broken, {:?}\n  for {:?}",
                    now.drawings, meant.drawings,
                ));
            }
        }
        the_model_redoes_all(&mut part);
        assert_eq!(part.history, before.history, "{what}, put back");
        assert_eq!(standing(&part), standing(&before), "{what}, put back");
    }
    all_told(&wrong);
}

const LAYING_SOMETHING: [OnBoth; 8] = [
    OnBoth {
        what: "mirrored",
        by_the_model: the_model_s_line,
        by_the_user: |part, both| {
            Some(Operation::Mirror {
                sketch: DRAWING,
                elements: lines_of_both(part, both),
                axis: ChosenAxis::Sketch(SketchAxis::V),
            })
        },
    },
    OnBoth {
        what: "mirrored and held",
        by_the_model: the_model_s_line,
        by_the_user: |part, both| {
            Some(Operation::HeldMirror(MirrorAsked {
                sketch: DRAWING,
                elements: lines_of_both(part, both),
                axis: ChosenAxis::Sketch(SketchAxis::V),
            }))
        },
    },
    OnBoth {
        what: "turned into a pattern",
        by_the_model: the_model_s_line,
        by_the_user: |part, both| {
            Some(Operation::CircularPattern {
                sketch: DRAWING,
                elements: lines_of_both(part, both),
                centre: point_at(part, DRAWING, 100.0, 20.0),
                degrees: 90.0.into(),
                count: 3.0.into(),
            })
        },
    },
    OnBoth {
        what: "repeated in rows",
        by_the_model: the_model_s_line,
        by_the_user: |part, both| {
            Some(Operation::RectangularPattern {
                sketch: DRAWING,
                elements: lines_of_both(part, both),
                direction: ChosenAxis::Sketch(SketchAxis::U),
                along: RepeatsAsked {
                    step: 1.0.into(),
                    count: 1.0.into(),
                },
                across: RepeatsAsked {
                    step: (-60.0).into(),
                    count: 2.0.into(),
                },
            })
        },
    },
    OnBoth {
        what: "rounded",
        by_the_model: a_rectangle_of_the_model_s,
        by_the_user: |part, both| {
            let corners = [(50.0, 40.0), (80.0, 20.0)];
            Some(rounding(part, &corners[usize::from(!both)..]))
        },
    },
    OnBoth {
        what: "chamfered",
        by_the_model: a_rectangle_of_the_model_s,
        by_the_user: |part, both| {
            let corners = [(50.0, 40.0), (80.0, 20.0)].into_iter();
            let corners = corners.skip(usize::from(!both));
            Some(Operation::Chamfer {
                sketch: DRAWING,
                corners: corners.map(|(x, y)| corner(part, x, y)).collect(),
                mode: ChamferAsked::Equal(2.0.into()),
                construction: false,
            })
        },
    },
    OnBoth {
        what: "split",
        by_the_model: |part| {
            by_a_model(part, a_line(DRAWING, (10.0, -8.0), (10.0, 8.0)));
        },
        by_the_user: |part, both| {
            let crossing = both.then(|| segment_at(part, DRAWING, 10.0, 0.0));
            let own = segment_at(part, DRAWING, 15.0, 0.0);
            Some(Operation::Split {
                sketch: DRAWING,
                segments: crossing.into_iter().chain([own]).collect(),
                arcs: Vec::new(),
                at: DVec2::new(10.0, 0.0),
            })
        },
    },
    OnBoth {
        what: "taken into a pattern of before",
        by_the_model: |part| {
            by_hand(part, turned(part, "30", "3"));
            the_model_s_line(part);
        },
        by_the_user: |part, _| {
            let mut elements = lines_of_both(part, true);
            elements.push(Element::Circle(circle_at(part, 100.0, 0.0)));
            Some(Operation::PatternChange(PatternChange {
                laid_by: part.patterns_of(DRAWING)[0],
                sketch: DRAWING,
                elements,
                centre: point_at(part, DRAWING, 100.0, 20.0),
                degrees: 30.0.into(),
                count: 3.0.into(),
            }))
        },
    },
];

fn a_rectangle_of_the_model_s(part: &mut PartDocument) {
    by_a_model(part, a_rectangle(DRAWING, (50.0, 40.0), (80.0, 60.0)));
}

fn lines_of_both(part: &PartDocument, both: bool) -> Vec<Element> {
    let segments = segments_of_both(part, both).into_iter();
    segments.map(Element::Segment).collect()
}

#[test]
fn what_lays_something_waits_whole() {
    let mut wrong = Vec::new();
    for OnBoth {
        what,
        by_the_model,
        by_the_user,
    } in LAYING_SOMETHING
    {
        let mut part = drawn_by_the_user();
        by_the_model(&mut part);
        let mut without = part.clone();
        the_model_undoes_all(&mut without);
        let operation = by_the_user(&part, true).expect("it does something to both");
        let done = by_hand(&mut part, operation);
        // Named by a rank after all it laid.
        for part in [&mut part, &mut without] {
            by_hand(part, a_line_at(DRAWING, 600.0));
            let size = a_length(part, (15.0, 600.0), 42.0);
            by_hand(part, size);
        }
        let before = part.clone();

        the_model_undoes_all(&mut part);

        for (when, part) in [("live", &part), ("opened again", &reopened(&part))] {
            let broken: Vec<u32> = part.broken_steps().into_iter().collect();
            let [now, meant] = [part, &without].map(|one| standing(one).drawings);
            if broken != [done] || now != meant {
                wrong.push(format!(
                    "{what}, {when}: {broken:?} said broken for {done}, {now:?}\n  for {meant:?}",
                ));
            }
        }
        the_model_redoes_all(&mut part);
        assert_eq!(part.history, before.history, "{what}, put back");
        assert_eq!(standing(&part), standing(&before), "{what}, put back");
    }
    all_told(&wrong);
}

#[test]
fn a_sketch_on_a_section_taken_out_stays_adrift() {
    let mut part = an_empty_part();
    let kept = by_a_model(
        &mut part,
        Operation::SaveSection(a_section(WorkPlane::XY, 5.0)),
    );
    let section = part.sections()[0];
    let plane = section.cutting_plane().expect("it cuts");
    let on_it = Operation::CreateSketchOnSection {
        section: section.id,
        plane,
    };
    by_hand(&mut part, on_it);
    by_hand(&mut part, a_rectangle(0, (0.0, 0.0), (10.0, 10.0)));
    let block = raised(&part, 0, (5.0, 5.0), 10.0, ExtrusionMode::Add);
    by_hand(&mut part, block);
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_line_at(1, 20.0));
    let before = part.clone();
    let expected = Standing {
        sections: Vec::new(),
        ..standing(&before)
    };
    assert_eq!((expected.drawings.len(), expected.broken), (2, 0));
    assert!(!part.is_adrift(0), "its section stands");

    assert!(the_model_undoes(&mut part), "the section is not taken out");

    assert!(!in_effect(&part).contains(&kept));
    for (when, part) in [("live", &part), ("opened again", &reopened(&part))] {
        assert!(
            is_there(part, 0),
            "{when}: the sketch went with the section"
        );
        assert_eq!(standing(part), expected, "{when}");
        let adrift = [0, 1].map(|sketch| part.is_adrift(sketch));
        assert_eq!(adrift, [true, false], "{when}: said adrift");
        assert_eq!(part.sketches()[0].plane, plane, "{when}: where it was");
    }
    let mut drawn_on = part.clone();
    by_hand(&mut drawn_on, a_line_at(0, 30.0));
    assert!(drawn_on.is_adrift(0), "drawn in, it is still adrift");

    assert!(
        the_model_redoes(&mut part),
        "the section does not come back"
    );
    assert_eq!(part.history, before.history);
    assert_eq!(standing(&part), standing(&before));
    assert!(!part.is_adrift(0), "it follows its section again");
}
