//! An outline of lines and arcs its rules hold tangent, dragged by one of its
//! corners through the operations the application writes, is tangent to what
//! the kernel needs once it is dropped.
//!
//! Closes #1407.
//! - A slot and a rounded rectangle drawn with lines and arcs, held by tangent
//!   rules and dragged by a corner, are within 1e-8 of tangent once the drag
//!   ends — `a_slot_and_a_rounded_rectangle_dragged_by_a_corner_are_tangent_once_dropped`,
//!   and once a value is typed after it or the rules are laid on a drawing a
//!   hair off, by `a_value_typed_after_a_drag_leaves_the_outline_tangent` and
//!   `rules_laid_on_an_outline_drawn_a_hair_off_leave_it_tangent`
//! - Raised, the top edge of each is rounded the whole way round —
//!   `the_top_of_a_dragged_outline_is_blended_the_whole_way_round_and_opens_again`,
//!   and a blend laid before the drag stays built, by
//!   `a_blend_laid_before_the_drag_goes_round_the_outline_after_it`
//! - The drag itself is not slower to the hand — no test: here, the solver's
//!   work is counted where it is done, and
//!   `a_frame_of_a_drag_settles_in_no_more_sweeps` holds it in
//!   `crates/sketch/src/solver/effort/tests.rs`
//!
//! What must not break: a drop shows what the last frame did, by
//! `a_drop_lands_where_its_last_frame_showed_it` and
//! `what_the_drag_does_not_touch_is_not_moved_by_the_drop`; an undo gives the
//! places back, by `an_undo_gives_back_the_places_from_before_the_drag`; and a
//! value too many is answered as before, by
//! `a_value_too_many_on_a_dragged_outline_is_answered_as_before`.
//!
//! Many a drag of these outlines is refused today, the drawing left as the
//! press found it. Nothing here asks for more of them to land, only that as
//! many do and that each that lands comes out tangent.

use std::cell::RefCell;
use std::f64::consts::{PI, TAU};
use std::path::Path;

use glam::{DVec2, DVec3};
use larissa_part::dragging::{PointDrag, pull_of};
use larissa_part::history::{BlendShape, Operation, PointRef};
use larissa_part::{DimensionOutcome, ExtrusionMode, FileError, Files, Outcome, PartDocument};
use larissa_sketch::{
    ArcId, Constraint, DimensionTarget, LaidFrom, LengthOutcome, PointId, SegmentId, Sketch,
    SketchAxis, WorkPlane,
};
use larissa_solid::EdgeName;

/// How near tangent an outline is held, as the sine of the angle its lines
/// make with its arcs where they meet: a hundredth of what the kernel reads as
/// tangent.
const TANGENT: f64 = 1e-8;

/// How far a drop may put a point from where the last frame showed it, in
/// millimetres, on outlines some 25 across: one twenty-five-thousandth of the
/// drawing, a tenth of a pixel where it fills a screen.
const UNSEEN: f64 = 1e-3;

const HIGH: f64 = 6.0;
const SIZE: f64 = 0.5;

fn at_nine() -> chrono::DateTime<chrono::Utc> {
    "2026-12-30T09:00:00Z".parse().expect("a date")
}

/// Lines, each joined to the next by an arc about a centre, every arc held
/// tangent to the line before it and the line after; the first rules laid once
/// the lines are drawn, before the arcs.
fn an_outline(lines: &[[DVec2; 2]], centres: &[DVec2], first: &[Constraint]) -> PartDocument {
    let sketch = 0;
    let mut part = PartDocument::new("Plate", at_nine());
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    for [start, end] in lines {
        part.apply(Operation::AddSegment {
            sketch,
            start: PointRef::New(*start),
            end: PointRef::New(*end),
            construction: false,
        });
    }
    let hold = |part: &mut PartDocument, constraint: Constraint| {
        let outcome = part.apply(Operation::Constrain { sketch, constraint });
        assert_eq!(outcome, None, "{constraint:?} is laid");
    };
    for rule in first {
        hold(&mut part, *rule);
    }
    let count = lines.len();
    for (rank, centre) in centres.iter().enumerate() {
        let end = part.sketches()[sketch].segments()[rank].end;
        let start = part.sketches()[sketch].segments()[(rank + 1) % count].start;
        part.apply(Operation::AddArc {
            sketch,
            center: PointRef::New(*centre),
            start: PointRef::Existing(end),
            end: PointRef::Existing(start),
            construction: false,
        });
    }
    for rank in 0..count {
        for line in [rank, (rank + 1) % count] {
            hold(
                &mut part,
                Constraint::ArcTangent {
                    arc: ArcId(rank),
                    segment: SegmentId(line),
                    at: None,
                    from: LaidFrom::Curve,
                },
            );
        }
    }
    part
}

fn along(line: usize, axis: SketchAxis) -> Constraint {
    Constraint::AxisParallel {
        segment: SegmentId(line),
        axis,
    }
}

fn length(line: usize, value: f64) -> Operation {
    Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Length(SegmentId(line)),
        value: value.into(),
        placement: None,
    }
}

/// Two lines 12 long and 8 apart joined by half circles, turned by `turned`
/// about its middle, the centres of its arcs `off` where they stand.
fn a_slot(turned: f64, middle: DVec2, off: DVec2, first: &[Constraint]) -> PartDocument {
    let place = |x: f64, y: f64| middle + DVec2::from_angle(turned).rotate(DVec2::new(x, y));
    an_outline(
        &[
            [place(-6.0, -4.0), place(6.0, -4.0)],
            [place(6.0, 4.0), place(-6.0, 4.0)],
        ],
        &[place(6.0, 0.0) + off, place(-6.0, 0.0) + off],
        first,
    )
}

/// A rectangle 30 by 20 whose corners are arcs of 4, their centres `off` where
/// they stand.
fn a_rounded_rectangle(off: DVec2, first: &[Constraint]) -> PartDocument {
    let place = |x: f64, y: f64| DVec2::new(3.1 + x, 2.3 + y);
    let (wide, high, corner) = (30.0, 20.0, 4.0);
    an_outline(
        &[
            [place(corner, 0.0), place(wide - corner, 0.0)],
            [place(wide, corner), place(wide, high - corner)],
            [place(wide - corner, high), place(corner, high)],
            [place(0.0, high - corner), place(0.0, corner)],
        ],
        &[
            place(wide - corner, corner) + off,
            place(wide - corner, high - corner) + off,
            place(corner, high - corner) + off,
            place(corner, corner) + off,
        ],
        first,
    )
}

struct Case {
    what: &'static str,
    drawn: PartDocument,
    /// As many of its drags as land, a few fewer than do today: one at the
    /// edge of what the drawing takes may turn on how a machine rounds.
    lands: usize,
    /// How free a drawing of its rules is: its coordinates less one for each.
    free: usize,
}

/// The outlines, their first line dimensioned.
fn cases() -> [Case; 3] {
    let [across, up] = [SketchAxis::U, SketchAxis::V];
    let sides = [
        along(0, across),
        along(1, up),
        along(2, across),
        along(3, up),
    ];
    let drawn = [
        a_slot(0.0, DVec2::new(20.0, 10.0), DVec2::ZERO, &sides[..1]),
        a_slot(0.3, DVec2::new(1.7, 5.3), DVec2::ZERO, &[]),
        a_rounded_rectangle(DVec2::ZERO, &sides),
    ];
    let mut rest = [
        ("a slot", 12.0, 14, 4),
        ("a turned slot", 12.0, 8, 5),
        ("a rounded rectangle", 22.0, 13, 7),
    ]
    .into_iter();
    drawn.map(|mut drawn| {
        let (what, long, lands, free) = rest.next().expect("as many of each");
        drawn.apply(length(0, long));
        Case {
            what,
            drawn,
            lands,
            free,
        }
    })
}

fn drawing(part: &PartDocument) -> &Sketch {
    &part.sketches()[0]
}

/// The widest sine, over the lines and the arcs of the outline, between the
/// two where they meet; every rule of tangency found holding a pair of them.
fn off_tangent(sketch: &Sketch) -> f64 {
    let mut widest = 0.0_f64;
    let mut read = 0;
    for rule in sketch.constraints() {
        let Constraint::ArcTangent { arc, segment, .. } = *rule else {
            continue;
        };
        let arc = sketch.arcs()[arc.0];
        let line = sketch.segments()[segment.0];
        let (start, end) = sketch.endpoints(segment);
        let way = (end - start).normalize();
        for met in [arc.start, arc.end] {
            if met == line.start || met == line.end {
                let out = sketch.point(met) - sketch.point(arc.center);
                widest = widest.max(out.normalize().dot(way).abs());
                read += 1;
            }
        }
    }
    assert_eq!(
        read,
        2 * sketch.arcs().len(),
        "an arc meets a line at each end"
    );
    widest
}

/// The drag of `point` by `by`, as the application makes it: each frame lays
/// the drawing the press found, and the drop writes one step. What the last
/// frame showed, or nothing where the drawing refused the drag.
fn dragged(part: &mut PartDocument, point: PointId, by: DVec2) -> Option<Sketch> {
    let pressed = drawing(part).clone();
    let scale = part.scale();
    let pull = pull_of(&pressed, point, false, scale);
    let drag = PointDrag {
        sketch: &pressed,
        index: 0,
        point,
        pull: &pull,
        letting_go: false,
        scale,
    };
    let from = pressed.point(point);
    let mut shown = None;
    for frame in 1..=2 {
        let hand = from + by * f64::from(frame) / 2.0;
        shown = Some((drag.settled(hand), hand));
    }
    let (last, hand) = shown.expect("a frame");
    let step = drag.dropped(&last, hand, 0.0)?;
    part.apply(step);
    Some(last)
}

/// The drags tried on each outline: each end of its first two lines, eight
/// ways round.
fn drags(part: &PartDocument) -> Vec<(PointId, DVec2)> {
    let lines = &drawing(part).segments()[..2];
    (lines.iter().flat_map(|line| [line.start, line.end]))
        .flat_map(|point| {
            (0..8).map(move |way| {
                let way = 0.1 + f64::from(way) * PI / 4.0;
                (point, DVec2::from_angle(way) * 2.0)
            })
        })
        .collect()
}

/// Every drag that lands, on its own copy, with what its last frame showed.
fn each_drag(case: &Case, mut read: impl FnMut(&str, &mut PartDocument, &Sketch)) {
    let mut landed = 0;
    for (point, by) in drags(&case.drawn) {
        let mut part = case.drawn.clone();
        if let Some(last) = dragged(&mut part, point, by) {
            landed += 1;
            let what = format!("{} dragged by {point:?} by {by:.2}", case.what);
            read(&what, &mut part, &last);
        }
    }
    assert!(
        landed >= case.lands,
        "{}: {landed} drags land, where {} did",
        case.what,
        case.lands
    );
}

fn told(complaints: &[String]) {
    let shown = complaints.len().min(12);
    assert!(
        complaints.is_empty(),
        "{} complaints, among them:\n{}",
        complaints.len(),
        complaints[..shown].join("\n")
    );
}

#[test]
fn a_slot_and_a_rounded_rectangle_dragged_by_a_corner_are_tangent_once_dropped() {
    let mut coarse = Vec::new();
    for case in cases() {
        assert!(
            off_tangent(drawing(&case.drawn)) <= TANGENT,
            "{}",
            case.what
        );
        each_drag(&case, |what, part, _| {
            let off = off_tangent(drawing(part));
            if off > TANGENT {
                coarse.push(format!("{what}: {off:.1e} off tangent"));
            }
        });
    }
    told(&coarse);
}

#[test]
fn a_value_typed_after_a_drag_leaves_the_outline_tangent() {
    let mut coarse = Vec::new();
    for case in cases() {
        let mut typed = 0;
        each_drag(&case, |what, part, _| {
            for value in [13.7, 10.2] {
                let outcome = part.apply(length(0, value));
                if outcome != Some(LANDED) {
                    return;
                }
                typed += 1;
                let off = off_tangent(drawing(part));
                if off > TANGENT {
                    coarse.push(format!("{what}, then {value} long: {off:.1e} off tangent"));
                }
            }
        });
        assert!(typed >= 10, "{}: {typed} values land", case.what);
    }
    told(&coarse);
}

const LANDED: Outcome = Outcome::Dimension(DimensionOutcome::Geometry(LengthOutcome::Exact));

/// Drawn nearer than a hand draws: further off, some of the rules are refused.
#[test]
fn rules_laid_on_an_outline_drawn_a_hair_off_leave_it_tangent() {
    let mut coarse = Vec::new();
    let way = DVec2::new(1.0, 0.4);
    let middle = DVec2::new(20.0, 10.0);
    for off in [1e-3, 1e-2] {
        let part = a_slot(0.3, middle, way * off, &[]);
        let sine = off_tangent(drawing(&part));
        if sine > TANGENT {
            coarse.push(format!("a slot drawn {off} off: {sine:.1e} off tangent"));
        }
    }
    for off in [1e-5, 1e-4, 3e-4] {
        let part = a_rounded_rectangle(way * off, &[]);
        let sine = off_tangent(drawing(&part));
        if sine > TANGENT {
            coarse.push(format!(
                "a rectangle drawn {off} off: {sine:.1e} off tangent"
            ));
        }
    }
    told(&coarse);
}

/// Raises the outline and hands back the edges of its top.
fn raised(part: &mut PartDocument) -> Vec<EdgeName> {
    let ends = drawing(part).segments();
    let across = [ends[0], ends[ends.len() / 2]].map(|line| drawing(part).point(line.start));
    let areas = part.areas_at(0, &[(across[0] + across[1]) / 2.0]);
    assert_eq!(areas.len(), 1, "one area to raise");
    let outcome = part.apply(Operation::Extrude {
        sketch: 0,
        areas,
        distance: HIGH.into(),
        mode: ExtrusionMode::Add,
    });
    assert_eq!(outcome, None, "raised");
    (part.body().drawn_edges().into_iter())
        .filter(|edge| (edge.points.iter()).all(|point| (point.dot(DVec3::Z) - HIGH).abs() < 1e-6))
        .map(|edge| edge.name)
        .collect()
}

/// How long the outline is and what it closes, from its lines and its arcs.
fn measured(sketch: &Sketch) -> (f64, f64) {
    let (mut around, mut area) = (0.0, 0.0);
    for rank in 0..sketch.segments().len() {
        let (start, end) = sketch.endpoints(SegmentId(rank));
        around += start.distance(end);
        area += start.perp_dot(end) / 2.0;
    }
    for (rank, arc) in sketch.arcs().iter().enumerate() {
        let (radius, sweep) = (
            sketch.arc_radius(ArcId(rank)),
            sketch.arc_sweep(ArcId(rank)),
        );
        around += radius * sweep;
        let chord = sketch.point(arc.start).perp_dot(sketch.point(arc.end));
        area += chord / 2.0 + radius * radius * (sweep - sweep.sin()) / 2.0;
    }
    (around, area)
}

/// What the part holds once its top is blended the whole way round, by Pappus:
/// the blend's section times the length its centroid goes, a full turn taking
/// `2π` times how far back it stands off the outline.
fn once_blended(sketch: &Sketch, shape: BlendShape) -> f64 {
    let (section, back) = match shape {
        BlendShape::Chamfer => (SIZE * SIZE / 2.0, SIZE / 3.0),
        BlendShape::Fillet => (
            SIZE * SIZE * (1.0 - PI / 4.0),
            SIZE * (10.0 - 3.0 * PI) / (12.0 - 3.0 * PI),
        ),
    };
    let (around, area) = measured(sketch);
    area * HIGH - section * (around - TAU * back)
}

/// What stands wrong with a part whose top is to be blended all round.
fn wrong_with(part: &PartDocument, step: u32, shape: BlendShape) -> Option<String> {
    if let Some(why) = part.declined_because(step) {
        return Some(format!("declined, {why:?}"));
    }
    let (volume, expected) = (part.body().volume(), once_blended(drawing(part), shape));
    let near = (volume - expected).abs() <= 1e-7 * expected;
    (!part.body().is_exact() || !near).then(|| format!("holds {volume}, for {expected}"))
}

fn blended(part: &mut PartDocument, edge: &EdgeName, shape: BlendShape) -> Result<u32, String> {
    let outcome = part.apply(Operation::Blend {
        edges: vec![edge.clone()],
        shape,
        size: SIZE.into(),
    });
    match outcome {
        None => Ok(part.history.steps().last().expect("a step").operations()[0]),
        Some(outcome) => Err(format!("{outcome:?}")),
    }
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

const SHAPES: [BlendShape; 2] = [BlendShape::Fillet, BlendShape::Chamfer];

#[test]
fn the_top_of_a_dragged_outline_is_blended_the_whole_way_round_and_opens_again() {
    let files = OneFile::default();
    let path = Path::new("/parts/Plate.lpart");
    let mut wrong = Vec::new();
    for case in cases() {
        each_drag(&case, |what, part, _| {
            let edges = raised(part);
            assert_eq!(edges.len(), 2 * drawing(part).arcs().len(), "{what}");
            for shape in SHAPES {
                let mut part = part.clone();
                let step = match blended(&mut part, &edges[0], shape) {
                    Ok(step) => step,
                    Err(why) => {
                        wrong.push(format!("{what}, {shape:?}: {why}"));
                        continue;
                    }
                };
                part.save(&files, path, at_nine()).expect("saved");
                let saved = PartDocument::load(&files, path).expect("opens");
                part.put_away(&files, path, at_nine()).expect("put away");
                let away = PartDocument::load(&files, path).expect("opens");
                for (how, part) in [("blended", &part), ("saved", &saved), ("put away", &away)] {
                    let off = off_tangent(drawing(part));
                    let why = wrong_with(part, step, shape)
                        .or_else(|| (off > TANGENT).then(|| format!("{off:.1e} off tangent")));
                    if let Some(why) = why {
                        wrong.push(format!("{what}, {shape:?}, {how}: {why}"));
                    }
                }
            }
        });
    }
    told(&wrong);
}

#[test]
fn a_blend_laid_before_the_drag_goes_round_the_outline_after_it() {
    let mut wrong = Vec::new();
    for mut case in cases() {
        let edges = raised(&mut case.drawn);
        let step = blended(&mut case.drawn, &edges[0], BlendShape::Fillet).expect("blended");
        assert_eq!(wrong_with(&case.drawn, step, BlendShape::Fillet), None);
        each_drag(&case, |what, part, _| {
            if let Some(why) = wrong_with(part, step, BlendShape::Fillet) {
                wrong.push(format!("{what}: {why}"));
            }
        });
    }
    told(&wrong);
}

/// How far apart two states of one drawing put the same point.
fn apart(one: &Sketch, other: &Sketch) -> f64 {
    assert_eq!(one.points().len(), other.points().len());
    (one.points().iter().zip(other.points()))
        .map(|(one, other)| one.distance(*other))
        .fold(0.0, f64::max)
}

#[test]
fn a_drop_lands_where_its_last_frame_showed_it() {
    for case in cases() {
        each_drag(&case, |what, part, last| {
            let moved = apart(drawing(part), last);
            assert!(
                moved <= UNSEEN,
                "{what}: the drop moves a point by {moved:.1e}"
            );
        });
    }
}

/// A line drawn apart from the outline is dragged; and an outline of lines
/// alone, which no tangency asks anything of.
#[test]
fn what_the_drag_does_not_touch_is_not_moved_by_the_drop() {
    const STILL: f64 = 1e-12;
    for case in cases() {
        let mut part = case.drawn.clone();
        let outline = drawing(&part).points().len();
        part.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::New(DVec2::new(60.0, 50.0)),
            end: PointRef::New(DVec2::new(75.0, 58.0)),
            construction: false,
        });
        let before = drawing(&part).points()[..outline].to_vec();
        let end = drawing(&part).segments().last().expect("the line").end;
        let last = dragged(&mut part, end, DVec2::new(3.0, 1.0)).expect("the line follows");
        assert!(apart(drawing(&part), &last) <= STILL, "{}", case.what);
        for (was, is) in before.iter().zip(drawing(&part).points()) {
            assert!(was.distance(*is) <= STILL, "{}: {was} is {is}", case.what);
        }
    }

    let mut part = PartDocument::new("Plate", at_nine());
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    part.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::new(3.1, 2.3)),
        opposite: PointRef::New(DVec2::new(33.1, 22.3)),
        construction: false,
    });
    part.apply(length(0, 27.0));
    let mut landed = 0;
    for (point, by) in drags(&part) {
        let mut part = part.clone();
        if let Some(last) = dragged(&mut part, point, by) {
            landed += 1;
            let moved = apart(drawing(&part), &last);
            assert!(
                moved <= STILL,
                "a rectangle: the drop moves it by {moved:.1e}"
            );
        }
    }
    assert_eq!(landed, 32, "the drags of the rectangle land");
}

#[test]
fn an_undo_gives_back_the_places_from_before_the_drag() {
    for case in cases() {
        let before = drawing(&case.drawn);
        each_drag(&case, |what, part, _| {
            let after = drawing(part).clone();
            for _ in 0..2 {
                assert!(part.undo(), "{what}: undone");
                assert_eq!(apart(drawing(part), before), 0.0, "{what}: undone");
                assert!(part.redo(), "{what}: done again");
                assert_eq!(apart(drawing(part), &after), 0.0, "{what}: done again");
            }
        });
    }
}

/// The length of the line across says again what a slot's rules say of it, and
/// nothing of a rectangle's: it is taken or only read, and leaves the drawing
/// where it stands; one longer is refused, or lands at what it says.
#[test]
fn a_value_too_many_on_a_dragged_outline_is_answered_as_before() {
    let read = Some(Outcome::Dimension(DimensionOutcome::Reference));
    for case in cases() {
        let across = drawing(&case.drawn).segments().len() / 2;
        let freedom = |part: &PartDocument| {
            let left = drawing(part).freedom(part.scale());
            left.degrees_of_freedom
        };
        let undragged = freedom(&case.drawn);
        assert!(undragged >= case.free, "{}: {undragged}", case.what);
        each_drag(&case, |what, part, _| {
            let free = freedom(part);
            assert!(
                (case.free..=undragged).contains(&free),
                "{what}: {free} left free, for {} to {undragged}",
                case.free
            );
            let long = drawing(part).segment_length(SegmentId(across));
            for value in [long, long + 3.0] {
                let mut typed = part.clone();
                let outcome = typed.apply(length(across, value));
                let is = drawing(&typed).segment_length(SegmentId(across));
                let landed = outcome == Some(LANDED);
                if landed {
                    assert!((is - value).abs() <= 1e-6, "{what}: {is} for {value}");
                }
                if value == long || !landed {
                    let moved = apart(drawing(&typed), drawing(part));
                    assert!(
                        moved <= UNSEEN,
                        "{what}, {value}: {outcome:?}, moved {moved:.1e}"
                    );
                }
                assert!(
                    value != long || landed || outcome == read,
                    "{what}: {outcome:?}"
                );
            }
        });
    }
}
