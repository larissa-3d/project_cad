//! An outline of lines and arcs its rules hold tangent is raised, turned or cut
//! out tangent to what the kernel needs, however far off tangent the solver
//! left the drawing; and the drawing itself stays where the solver left it.
//!
//! Closes #1407.
//! - A slot and a rounded rectangle drawn with lines and arcs, held by tangent
//!   rules and dragged by a corner, are within 1e-8 of tangent once the drag
//!   ends, read on the matter raised from them —
//!   `a_slot_and_a_rounded_rectangle_dragged_by_a_corner_are_raised_tangent`,
//!   and after a value is typed or the rules laid on a drawing a hair off, by
//!   `an_outline_is_raised_tangent_after_a_value_typed_past_a_drag` and
//!   `an_outline_drawn_a_hair_off_and_given_its_rules_is_raised_tangent`; turned
//!   or cut out, by `an_outline_turned_or_cut_out_is_tangent_too`
//! - Raised, the top edge of each is rounded the whole way round —
//!   `the_top_of_a_dragged_outline_is_blended_the_whole_way_round_and_opens_again`,
//!   and a blend laid before the drag stays built, by
//!   `a_blend_laid_before_the_drag_goes_round_the_outline_after_it`
//! - The drag itself is not slower to the hand — no test: here, the solver's
//!   work is counted where it is done, and
//!   `a_frame_of_a_drag_settles_in_no_more_sweeps` holds it in
//!   `crates/sketch/src/solver/effort/tests.rs`
//!
//! The drawing is left as the solve leaves it, to the last bit, by
//! `a_drawing_stands_where_the_solve_alone_leaves_it`, which is what keeps its
//! freedoms, its answers and its drags what they were. What is raised is not
//! quite what is drawn, and the two may not part: held by
//! `a_volume_previewed_is_the_one_its_step_makes`,
//! `two_steps_on_one_outline_share_its_walls`,
//! `an_outline_drawn_again_on_the_raised_face_carries_its_walls_on` and
//! `each_area_is_raised_under_the_name_it_was_clicked_by`.

use std::cell::RefCell;
use std::f64::consts::{PI, TAU};
use std::path::Path;

use glam::{DVec2, DVec3};
use larissa_part::dragging::{PointDrag, pull_of};
use larissa_part::history::{BlendShape, FaceAnchor, Operation, PointRef};
use larissa_part::{
    DimensionOutcome, ExtrusionMode, FileError, Files, Outcome, PartDocument, RevolutionAxis,
};
use larissa_sketch::{
    ArcId, Area, Constraint, DimensionTarget, LaidFrom, LengthOutcome, PointId, SegmentId, Sketch,
    SketchAxis, WorkPlane,
};
use larissa_solid::{Body, EdgeLaid, EdgeName};

/// How near tangent an outline is held, as the sine of the angle its lines
/// make with its arcs where they meet: a hundredth of what the kernel reads as
/// tangent.
const TANGENT: f64 = 1e-8;

const HIGH: f64 = 6.0;
const SIZE: f64 = 0.5;

fn at_nine() -> chrono::DateTime<chrono::Utc> {
    "2026-12-30T09:00:00Z".parse().expect("a date")
}

fn a_part() -> PartDocument {
    let mut part = PartDocument::new("Plate", at_nine());
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    part
}

/// Lines, each joined to the next by an arc about a centre; the first rules
/// laid once the lines are drawn, before the arcs.
fn joined(
    part: &mut PartDocument,
    sketch: usize,
    (lines, centres): (&[[DVec2; 2]], &[DVec2]),
    first: &[Constraint],
) -> [usize; 2] {
    let drawing = &part.sketches()[sketch];
    let from = [drawing.segments().len(), drawing.arcs().len()];
    for [start, end] in lines {
        part.apply(Operation::AddSegment {
            sketch,
            start: PointRef::New(*start),
            end: PointRef::New(*end),
            construction: false,
        });
    }
    for rule in first {
        hold(part, sketch, *rule);
    }
    for (rank, centre) in centres.iter().enumerate() {
        let lines = &part.sketches()[sketch].segments()[from[0]..];
        let (start, end) = (lines[rank].end, lines[(rank + 1) % lines.len()].start);
        part.apply(Operation::AddArc {
            sketch,
            center: PointRef::New(*centre),
            start: PointRef::Existing(start),
            end: PointRef::Existing(end),
            construction: false,
        });
    }
    from
}

fn hold(part: &mut PartDocument, sketch: usize, constraint: Constraint) {
    let outcome = part.apply(Operation::Constrain { sketch, constraint });
    assert_eq!(outcome, None, "{constraint:?} is laid");
}

/// The tangencies of an outline of `count` lines and as many arcs, numbered
/// from those: every arc held to the line before it and the line after.
fn tangencies([line, arc]: [usize; 2], count: usize) -> Vec<Constraint> {
    (0..count)
        .flat_map(|rank| [(rank, rank), (rank, (rank + 1) % count)])
        .map(|(round, straight)| Constraint::ArcTangent {
            arc: ArcId(arc + round),
            segment: SegmentId(line + straight),
            at: None,
            from: LaidFrom::Curve,
        })
        .collect()
}

fn an_outline(lines: &[[DVec2; 2]], centres: &[DVec2], first: &[Constraint]) -> PartDocument {
    let mut part = a_part();
    let from = joined(&mut part, 0, (lines, centres), first);
    for rule in tangencies(from, lines.len()) {
        hold(&mut part, 0, rule);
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
        ("a slot", 12.0, 14),
        ("a turned slot", 12.0, 8),
        ("a rounded rectangle", 22.0, 13),
    ]
    .into_iter();
    drawn.map(|mut drawn| {
        let (what, long, lands) = rest.next().expect("as many of each");
        drawn.apply(length(0, long));
        Case { what, drawn, lands }
    })
}

fn drawing(part: &PartDocument) -> &Sketch {
    &part.sketches()[0]
}

/// The widest sine, over the arcs of what a body lays on the plane of its first
/// drawing, between each and the lines it meets there; and at how many ends one
/// met a line. An arc's way at its ends is read off how long it runs for its
/// chord, bent the way its neighbours are the nearer to.
fn off_tangent(body: &Body) -> (f64, usize) {
    let mut rim = body.edges();
    rim.retain(|edge| edge.ends.iter().all(|end| end.z.abs() < 1e-9));
    let flat = |edge: &EdgeLaid| edge.ends.map(|end| end.truncate());
    let bent = |edge: &EdgeLaid| {
        let [start, end] = flat(edge);
        edge.length - start.distance(end) > 1e-9 * edge.length
    };
    let (mut widest, mut met) = (0.0_f64, 0);
    for arc in rim.iter().filter(|edge| bent(edge)) {
        let [start, end] = flat(arc);
        let chord = end - start;
        let (mut low, mut high) = (0.0, PI);
        for _ in 0..80 {
            let half = (low + high) / 2.0;
            match half.sin() / half > chord.length() / arc.length {
                true => low = half,
                false => high = half,
            }
        }
        let off = |way: f64| {
            let mut off: Vec<f64> = Vec::new();
            for (at, turned) in [(start, -low), (end, low)] {
                let along = DVec2::from_angle(way * turned).rotate(chord.normalize());
                for line in rim.iter().filter(|edge| !bent(edge)) {
                    let [one, other] = flat(line);
                    if one == at || other == at {
                        off.push((other - one).normalize().perp_dot(along).abs());
                    }
                }
            }
            off
        };
        let widest_of = |off: &[f64]| off.iter().copied().fold(0.0, f64::max);
        let (one, other) = (off(1.0), off(-1.0));
        met += one.len();
        widest = widest.max(widest_of(&one).min(widest_of(&other)));
    }
    (widest, met)
}

/// What is wrong with an outline of `arcs` as a body lays it.
fn not_tangent(body: &Body, arcs: usize) -> Option<String> {
    if !(body.is_exact() && body.is_closed()) {
        return Some("not one exact, closed body".to_owned());
    }
    match off_tangent(body) {
        (off, met) if met == 2 * arcs => (off > TANGENT).then(|| format!("{off:.1e} off tangent")),
        (_, met) => Some(format!(
            "its arcs meet lines at {met} ends, for {}",
            2 * arcs
        )),
    }
}

/// The drag of `point` by `by` as the application makes it, each frame laid on
/// the drawing the press found: what the last one showed and the step the drop
/// writes, or nothing where the drawing refused the drag.
fn let_go(pressed: &Sketch, scale: f64, point: PointId, by: DVec2) -> Option<(Sketch, Operation)> {
    let pull = pull_of(pressed, point, false, scale);
    let drag = PointDrag {
        sketch: pressed,
        index: 0,
        point,
        pull: &pull,
        letting_go: false,
        scale,
    };
    let from = pressed.point(point);
    drag.settled(from + by / 2.0);
    let last = drag.settled(from + by);
    let step = drag.dropped(&last, from + by, 0.0)?;
    Some((last, step))
}

fn dragged(part: &mut PartDocument, point: PointId, by: DVec2) -> Option<Sketch> {
    let (last, step) = let_go(drawing(part), part.scale(), point, by)?;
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
fn a_slot_and_a_rounded_rectangle_dragged_by_a_corner_are_raised_tangent() {
    let mut coarse = Vec::new();
    for case in cases() {
        each_drag(&case, |what, part, _| {
            raised(part);
            let wrong = not_tangent(part.body(), drawing(part).arcs().len());
            coarse.extend(wrong.map(|wrong| format!("{what}: {wrong}")));
        });
    }
    told(&coarse);
}

#[test]
fn an_outline_is_raised_tangent_after_a_value_typed_past_a_drag() {
    let mut coarse = Vec::new();
    for case in cases() {
        let mut typed = 0;
        each_drag(&case, |what, part, _| {
            for value in [13.7, 10.2] {
                if part.apply(length(0, value)) != Some(LANDED) {
                    return;
                }
                typed += 1;
                let mut part = part.clone();
                raised(&mut part);
                let wrong = not_tangent(part.body(), drawing(&part).arcs().len());
                coarse.extend(wrong.map(|wrong| format!("{what}, then {value} long: {wrong}")));
            }
        });
        assert!(typed >= 10, "{}: {typed} values land", case.what);
    }
    told(&coarse);
}

const LANDED: Outcome = Outcome::Dimension(DimensionOutcome::Geometry(LengthOutcome::Exact));

/// Drawn nearer than a hand draws: further off, some of the rules are refused.
#[test]
fn an_outline_drawn_a_hair_off_and_given_its_rules_is_raised_tangent() {
    let way = DVec2::new(1.0, 0.4);
    let middle = DVec2::new(20.0, 10.0);
    let slots = [1e-3, 1e-2].map(|off| (off, a_slot(0.3, middle, way * off, &[])));
    let rectangles = [1e-5, 1e-4, 3e-4].map(|off| (off, a_rounded_rectangle(way * off, &[])));
    let mut coarse = Vec::new();
    for (off, mut part) in slots.into_iter().chain(rectangles) {
        let arcs = drawing(&part).arcs().len();
        let top = raised(&mut part);
        let wrong = not_tangent(part.body(), arcs).or_else(|| {
            let step = blended(&mut part, &top[0], BlendShape::Fillet);
            step.map_or_else(Some, |step| wrong_with(&part, step, BlendShape::Fillet))
        });
        coarse.extend(wrong.map(|wrong| format!("{arcs} arcs drawn {off} off: {wrong}")));
    }
    told(&coarse);
}

/// The outline's area, as a click inside it names it.
fn its_area(part: &PartDocument) -> Vec<Area> {
    let ends = drawing(part).segments();
    let across = [ends[0], ends[ends.len() / 2]].map(|line| drawing(part).point(line.start));
    let areas = part.areas_at(0, &[(across[0] + across[1]) / 2.0]);
    assert_eq!(areas.len(), 1, "one area to raise");
    areas
}

fn a_raise(part: &PartDocument, distance: f64, mode: ExtrusionMode) -> Operation {
    Operation::Extrude {
        sketch: 0,
        areas: its_area(part),
        distance: distance.into(),
        mode,
    }
}

/// A quarter turn about the axis across, which every outline here stands off.
fn a_turn(part: &PartDocument) -> Operation {
    Operation::Revolve {
        sketch: 0,
        areas: its_area(part),
        axis: RevolutionAxis::Sketch(SketchAxis::U),
        angle: 90.0.into(),
        mode: ExtrusionMode::Add,
    }
}

/// The cut is made in a block raised from a drawing of its own, on the same
/// plane, wide enough for every drag to stay inside.
#[test]
fn an_outline_turned_or_cut_out_is_tangent_too() {
    let mut coarse = Vec::new();
    for case in cases() {
        each_drag(&case, |what, part, _| {
            let arcs = drawing(part).arcs().len();
            // Leaning on its axis, the turned slot is no shape a turn takes.
            if case.what != "a turned slot" {
                let mut turned = part.clone();
                turned.apply(a_turn(part));
                let wrong = not_tangent(turned.body(), arcs);
                coarse.extend(wrong.map(|wrong| format!("{what}, turned: {wrong}")));
            }
            let mut cut = part.clone();
            cut.apply(Operation::CreateSketch {
                plane: WorkPlane::XY,
                on: None,
            });
            cut.apply(Operation::AddRectangle {
                sketch: 1,
                corner: PointRef::New(DVec2::splat(-40.0)),
                opposite: PointRef::New(DVec2::splat(80.0)),
                construction: false,
            });
            cut.apply(Operation::Extrude {
                sketch: 1,
                areas: cut.areas_at(1, &[DVec2::splat(-30.0)]),
                distance: HIGH.into(),
                mode: ExtrusionMode::Add,
            });
            let hole = a_raise(part, HIGH, ExtrusionMode::Cut);
            assert_eq!(cut.apply(hole), None, "{what}: cut");
            let wrong = not_tangent(cut.body(), arcs);
            coarse.extend(wrong.map(|wrong| format!("{what}, cut out: {wrong}")));
        });
    }
    told(&coarse);
}

/// A slot lying across, closed off by a trait where its cap begins, and a
/// rectangle beside it: the slot's own ends say which way the trait goes.
fn a_rectangle_beside_a_slot([low, high]: [DVec2; 2]) -> (PartDocument, SegmentId) {
    let level = [along(0, SketchAxis::U), along(1, SketchAxis::U)];
    let mut part = a_slot(0.0, DVec2::new(20.0, 10.0), DVec2::ZERO, &level);
    part.apply(length(0, 12.0));
    let cap = drawing(&part).arcs()[0];
    let across = SegmentId(drawing(&part).segments().len());
    part.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::Existing(cap.start),
        end: PointRef::Existing(cap.end),
        construction: false,
    });
    part.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(low),
        opposite: PointRef::New(high),
        construction: false,
    });
    (part, across)
}

/// The rectangle turned whole about the trait across the slot, once the slot is
/// dragged: as drawn, the trait leans by a hair on the rectangle's sides, whose
/// walls would come out as cones; squared with the slot, it stands along them,
/// and each wall has two rims as long as each other.
#[test]
fn a_shape_is_turned_about_a_trait_of_an_outline_beside_it() {
    let sides = [DVec2::new(40.0, 3.0), DVec2::new(52.0, 11.0)];
    let (drawn, across) = a_rectangle_beside_a_slot(sides);
    let case = Case {
        what: "a slot beside a rectangle",
        drawn,
        lands: 18,
    };
    let (middle, size) = ((sides[0] + sides[1]) / 2.0, sides[1] - sides[0]);
    let mut wrong = Vec::new();
    each_drag(&case, |what, part, _| {
        let (start, end) = drawing(part).endpoints(across);
        part.apply(Operation::Revolve {
            sketch: 0,
            areas: part.areas_at(0, &[middle]),
            axis: RevolutionAxis::Segment(across),
            angle: 360.0.into(),
            mode: ExtrusionMode::Add,
        });
        let from_the_trait = middle.x - (start.x + end.x) / 2.0;
        let expected = size.x * size.y * TAU * from_the_trait;
        let volume = part.body().volume();
        let mut rims: Vec<f64> = (part.body().edges().iter()).map(|rim| rim.length).collect();
        rims.sort_by(f64::total_cmp);
        let even = rims.len() == 4
            && rims
                .chunks(2)
                .all(|two| two[1] - two[0] <= TANGENT * two[0]);
        if !part.body().is_exact() || !even || (volume - expected).abs() > 1e-6 * expected {
            wrong.push(format!(
                "{what}: rims of {rims:?}, holds {volume}, for {expected}"
            ));
        }
    });
    told(&wrong);
}

/// Raises the outline and hands back the edges of its top.
fn raised(part: &mut PartDocument) -> Vec<EdgeName> {
    let step = a_raise(part, HIGH, ExtrusionMode::Add);
    assert_eq!(part.apply(step), None, "raised");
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
/// Read against the drawing, which the matter stands off by what the solver's
/// stop line leaves; a side left unblended would be off a hundred times more.
fn wrong_with(part: &PartDocument, step: u32, shape: BlendShape) -> Option<String> {
    if let Some(why) = part.declined_because(step) {
        return Some(format!("declined, {why:?}"));
    }
    let (volume, expected) = (part.body().volume(), once_blended(drawing(part), shape));
    let near = (volume - expected).abs() <= 2e-6 * expected;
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
                    let why = wrong_with(part, step, shape)
                        .or_else(|| not_tangent(part.body(), drawing(part).arcs().len()));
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

/// What a drawing answers: where it stands, how free it is, which of its points
/// are settled, which of its lengths would say nothing new, and where the next
/// drags land.
fn answers(sketch: &Sketch, scale: f64) -> String {
    let lengths = (0..sketch.segments().len()).map(|line| DimensionTarget::Length(SegmentId(line)));
    let redundant: Vec<bool> = lengths
        .map(|length| sketch.would_be_redundant(length, scale))
        .collect();
    let next: Vec<Option<Vec<DVec2>>> = (1..sketch.points().len().min(5))
        .map(|point| {
            let (point, by) = (PointId(point), DVec2::new(1.1, -0.7));
            let (last, _) = let_go(sketch, scale, point, by)?;
            Some(last.points().to_vec())
        })
        .collect();
    format!(
        "{:?}\n{:?}\n{:?}\n{redundant:?}\n{next:?}",
        sketch.points(),
        sketch.freedom(scale),
        sketch.settled_points(scale),
    )
}

/// The same drag, value and rules are given to the drawing through the part and
/// to a copy of it through the solver alone, and the two answer alike: a number
/// is written in full, so that no bit may differ.
#[test]
fn a_drawing_stands_where_the_solve_alone_leaves_it() {
    let mut moved = Vec::new();
    let mut read = |what: String, part: &PartDocument, alone: &Sketch| {
        if answers(drawing(part), part.scale()) != answers(alone, part.scale()) {
            moved.push(format!("{what}: {:.1e}", apart(drawing(part), alone)));
        }
    };
    for case in cases() {
        each_drag(&case, |what, part, last| {
            read(format!("{what}, dropped"), part, last);
            let (mut alone, scale) = (drawing(part).clone(), part.scale());
            let line = DimensionTarget::Length(SegmentId(0));
            if part.apply(length(0, 13.7)) == Some(LANDED) {
                alone.set_dimension(line, 13.7, false);
                alone.land_value(line, scale);
                read(format!("{what}, then 13.7 long"), part, &alone);
            }
            raised(part);
            read(format!("{what}, then raised"), part, &drawing(part).clone());
        });
    }
    let middle = DVec2::new(20.0, 10.0);
    let place = |x: f64, y: f64| middle + DVec2::from_angle(0.3).rotate(DVec2::new(x, y));
    let lines = [
        [place(-6.0, -4.0), place(6.0, -4.0)],
        [place(6.0, 4.0), place(-6.0, 4.0)],
    ];
    let mut part = a_part();
    let centres = [place(6.0, 0.0), place(-6.0, 0.0)].map(|at| at + DVec2::new(0.01, 0.004));
    let from = joined(&mut part, 0, (&lines, &centres), &[]);
    for rule in tangencies(from, 2) {
        let mut alone = drawing(&part).clone();
        alone.lay_rule(rule, part.scale());
        hold(&mut part, 0, rule);
        read(format!("{rule:?} laid"), &part, &alone);
    }
    told(&moved);
}

/// To the bit, on each edge: the panel shows what its button makes.
#[test]
fn a_volume_previewed_is_the_one_its_step_makes() {
    for case in cases() {
        each_drag(&case, |what, part, _| {
            let turn = a_turn(part);
            for step in [a_raise(part, HIGH, ExtrusionMode::Add), turn] {
                let previewed = part.tool_of(&step).map(|body| body.edges());
                let mut made = part.clone();
                made.apply(step.clone());
                let made = Some(made.body().edges()).filter(|edges| !edges.is_empty());
                assert_eq!(previewed, made, "{what}: {step:?}");
            }
        });
    }
}

/// Raised, then cut from under to half its height by a step of its own: a slab
/// is left with one wall to each curve. And parted by a line across, each half
/// raised by its own step: what they make together is what the whole makes.
#[test]
fn two_steps_on_one_outline_share_its_walls() {
    for case in cases() {
        each_drag(&case, |what, part, _| {
            let curves = drawing(part).segments().len() + drawing(part).arcs().len();
            let (_, area) = measured(drawing(part));
            let mut slab = part.clone();
            raised(&mut slab);
            let lower = a_raise(part, HIGH / 2.0, ExtrusionMode::Cut);
            assert_eq!(slab.apply(lower), None, "{what}: cut from under");
            assert_eq!(slab.body().faces().len(), curves + 2, "{what}: the slab");
            holds(slab.body(), area * HIGH / 2.0, &format!("{what}: the slab"));

            let mut halves = part.clone();
            let ends = [0, drawing(part).segments().len() / 2].map(|line| {
                let (start, end) = drawing(part).endpoints(SegmentId(line));
                (start + end) / 2.0
            });
            halves.apply(Operation::AddSegment {
                sketch: 0,
                start: PointRef::New(ends[0]),
                end: PointRef::New(ends[1]),
                construction: false,
            });
            let aside = (ends[1] - ends[0]).perp() * 0.1;
            for side in [aside, -aside] {
                let areas = halves.areas_at(0, &[(ends[0] + ends[1]) / 2.0 + side]);
                let half = Operation::Extrude {
                    sketch: 0,
                    areas,
                    distance: HIGH.into(),
                    mode: ExtrusionMode::Add,
                };
                assert_eq!(halves.apply(half), None, "{what}: a half");
            }
            let body = halves.body();
            holds(body, area * HIGH, &format!("{what}: the halves"));
        });
    }
}

/// Whether a body holds what the drawing measures: the two differ by what the
/// solver's stop line leaves, a hair of a millimetre along the outline.
fn holds(body: &Body, expected: f64, what: &str) {
    assert!(body.is_exact() && body.is_closed(), "{what}: not closed");
    let volume = body.volume();
    assert!(
        (volume - expected).abs() <= 1e-6 * expected,
        "{what} holds {volume}, for {expected}"
    );
}

/// The outline drawn a second time on the raised face, at the places the first
/// is shown at, under the same rules and under none, and raised on: as much
/// again, and no wall left standing out.
#[test]
fn an_outline_drawn_again_on_the_raised_face_carries_its_walls_on() {
    let mut wrong = Vec::new();
    for case in cases() {
        each_drag(&case, |what, part, _| {
            let first = drawing(part).clone();
            let (_, area) = measured(&first);
            raised(part);
            let top = (part.body().faces().into_iter())
                .find(|face| {
                    let at = part.body().point_on(*face).expect("a place on it");
                    part.body().is_flat(*face) && at.normal.z > 0.5
                })
                .expect("the top");
            part.apply(Operation::CreateSketch {
                plane: WorkPlane::XY,
                on: Some(FaceAnchor {
                    face: top,
                    up: DVec3::Y,
                }),
            });
            let plane = part.sketches()[1].plane;
            let shown = |place: DVec2| {
                let at = place.extend(HIGH) - plane.origin;
                DVec2::new(at.dot(plane.u), at.dot(plane.v))
            };
            let lines: Vec<[DVec2; 2]> = (0..first.segments().len())
                .map(|line| {
                    let (start, end) = first.endpoints(SegmentId(line));
                    [shown(start), shown(end)]
                })
                .collect();
            let centres: Vec<DVec2> = (first.arcs().iter())
                .map(|arc| shown(first.point(arc.center)))
                .collect();
            for ruled in [true, false] {
                let mut part = part.clone();
                let from = joined(&mut part, 1, (&lines, &centres), &[]);
                for rule in tangencies(from, lines.len()) {
                    // One the drawing already answers may be refused.
                    if ruled {
                        part.apply(Operation::Constrain {
                            sketch: 1,
                            constraint: rule,
                        });
                    }
                }
                let inside = (lines[0][0] + lines[lines.len() / 2][0]) / 2.0;
                let outcome = part.apply(Operation::Extrude {
                    sketch: 1,
                    areas: part.areas_at(1, &[inside]),
                    distance: HIGH.into(),
                    mode: ExtrusionMode::Add,
                });
                let step = part.history.steps().last().expect("a step").operations()[0];
                let (body, expected) = (part.body(), 2.0 * area * HIGH);
                let near = (body.volume() - expected).abs() <= 1e-5 * expected;
                let declined = part.declined_because(step);
                if outcome.is_some() || declined.is_some() || !body.is_closed() || !near {
                    wrong.push(format!(
                        "{what}, ruled {ruled}: {declined:?}, {} for {expected}",
                        body.volume()
                    ));
                }
            }
        });
    }
    told(&wrong);
}

/// A slot in a rounded rectangle, and a circle aside: three areas, one of them
/// hollow, and the rectangle dragged.
#[test]
fn each_area_is_raised_under_the_name_it_was_clicked_by() {
    let [_, _, rectangle] = cases();
    each_drag(&rectangle, |dragged, part, _| {
        let place = |x: f64, y: f64| DVec2::new(18.1 + x, 12.3 + y);
        let lines = [
            [place(-4.0, -3.0), place(4.0, -3.0)],
            [place(4.0, 3.0), place(-4.0, 3.0)],
        ];
        let centres = [place(4.0, 0.0), place(-4.0, 0.0)];
        let from = joined(part, 0, (&lines, &centres), &[]);
        for rule in tangencies(from, 2) {
            hold(part, 0, rule);
        }
        part.apply(Operation::AddCircle {
            sketch: 0,
            center: PointRef::New(DVec2::new(50.0, 10.0)),
            radius: 3.0,
            rim: Vec::new(),
            construction: false,
        });
        for (what, inside) in [
            ("the slot", place(0.0, 0.0)),
            ("the plate around it", DVec2::new(8.0, 5.0)),
            ("the circle", DVec2::new(50.0, 10.0)),
        ] {
            let areas = drawing(part).regions();
            let drawn = areas.iter().find(|area| area.contains(inside));
            let drawn = drawn.unwrap_or_else(|| panic!("{dragged}: {what} is an area"));
            let enclosed: f64 = (drawn.face_triangles().iter())
                .map(|[a, b, c]| (*b - *a).perp_dot(*c - *a).abs() / 2.0)
                .sum();
            let mut part = part.clone();
            let raise = Operation::Extrude {
                sketch: 0,
                areas: part.areas_at(0, &[inside]),
                distance: HIGH.into(),
                mode: ExtrusionMode::Add,
            };
            assert_eq!(part.apply(raise), None, "{dragged}: {what}");
            let volume = part.body().volume();
            // The triangles cut the curves' corners off.
            assert!(
                (volume - enclosed * HIGH).abs() <= 1e-2 * volume,
                "{dragged}: {what} holds {volume}, for {}",
                enclosed * HIGH
            );
        }
    });
}
