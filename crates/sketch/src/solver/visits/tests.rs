//! What a sweep of the solver goes through, counted rather than timed.
//!
//! Closes #1473.
//! - the points visited by a sweep of one shape's equations do not grow when
//!   separate rectangles are added to the sketch —
//!   `a_correction_goes_through_no_more_when_rectangles_stand_apart`, for a
//!   value changed and for the frames of a drag, and
//!   `a_rectangle_more_costs_a_sweep_what_the_one_before_it_did`
//! - what a sketch gives is the same as before, over random sketches and their
//!   drags — `the_sweeps_and_the_steps_are_as_many_as_before`; where its points
//!   land is held in
//!   `crates/sketch/tests/a_sketch_gives_what_it_gave_before_a_correction_moved_only_what_it_touches.rs`
//! - a sketch of a few curves is not slower —
//!   `a_shape_alone_is_gone_through_no_more_than_before`
//!
//! A visit is one column of a row, one point, one block or one circle that a
//! loop looks at, moved or not: a loop over every point of the sketch that
//! skips all but two has visited them all. `correcting` counts them from the
//! moment a row is found off: its length measured, its columns let go, the
//! movement worked out, made one of whole blocks, and laid. `reading` counts
//! what is gone through to write a row, off or not: the columns cleared and the
//! pins looked at. A sweep reads every row of the sketch, so that a rectangle
//! more is some reading more, and never a correction more.
//!
//! Not counted: the rows themselves, the few points a formula names, and what is
//! done before the first sweep of a solve and after its last.
//!
//! A loop written without its count would hide work.
//! `crates/sketch/tests/what_a_sweep_loops_over_is_counted.rs` reads the files a
//! sweep goes through and asks each function for as many counts as it has loops;
//! `what_a_correction_moves_is_counted` holds the count above what no way of
//! working can leave out. Neither sees a count that is given too small, nor what
//! keeping a list costs on a sketch too small to gain by it: the first is for the
//! reader of the change, the second for a clock.

use glam::DVec2;

use super::*;
use crate::constraints::{Constraint, DimensionTarget};
use crate::laid_from::LaidFrom;
use crate::plane::WorkPlane;
use crate::sketch::{PointId, SegmentId, Sketch};

const SCALE: f64 = 1.0;

/// The rectangles standing apart: few enough for the frames of a drag to be
/// polished with them as without.
const APART: [usize; 2] = [4, 16];

fn blank() -> Sketch {
    Sketch::new(WorkPlane::XY)
}

fn points<const COUNT: usize>(sketch: &mut Sketch, places: [[f64; 2]; COUNT]) -> [PointId; COUNT] {
    places.map(|place| sketch.add_point(DVec2::from(place)))
}

fn sized(sketch: &mut Sketch, side: SegmentId) {
    let long = sketch.segment_length(side);
    sketch.set_dimension(DimensionTarget::Length(side), long, false);
}

/// Square at three corners, its width and its height given.
fn a_rectangle(sketch: &mut Sketch, [x, y]: [f64; 2], [wide, high]: [f64; 2]) -> [SegmentId; 4] {
    let corners = points(
        sketch,
        [[x, y], [x + wide, y], [x + wide, y + high], [x, y + high]],
    );
    let sides = [0, 1, 2, 3].map(|side| sketch.add_segment(corners[side], corners[(side + 1) % 4]));
    for side in 0..3 {
        sketch.add_constraint(Constraint::Perpendicular {
            first: sides[side],
            second: sides[side + 1],
        });
    }
    sized(sketch, sides[0]);
    sized(sketch, sides[1]);
    sides
}

fn a_lone_rectangle() -> Sketch {
    let mut sketch = blank();
    a_rectangle(&mut sketch, [10.0, 10.0], [30.0, 20.0]);
    sketch
}

/// A quadrilateral square at one corner, two sides of it as long as each other.
fn a_leaning_shape() -> Sketch {
    let mut sketch = blank();
    let [a, b, c, d] = points(
        &mut sketch,
        [[10.0, 10.0], [40.0, 10.0], [48.0, 32.0], [10.0, 40.0]],
    );
    let sides = [[a, b], [b, c], [c, d], [d, a]].map(|[from, to]| sketch.add_segment(from, to));
    sketch.add_constraint(Constraint::Perpendicular {
        first: sides[3],
        second: sides[0],
    });
    sketch.add_constraint(Constraint::Equal {
        first: sides[3],
        second: sides[0],
    });
    sized(&mut sketch, sides[1]);
    sketch
}

/// Traits run end to end from the origin, square at every corner and each as
/// long as it is told.
fn stairs() -> Sketch {
    let mut sketch = blank();
    let mut from = Sketch::ORIGIN;
    let sides: Vec<SegmentId> = (0..12)
        .map(|step| {
            let [along, up] = [step / 2 + 1, (step + 1) / 2].map(f64::from);
            let to = sketch.add_point(DVec2::new(along * 6.0, up * 5.0));
            let side = sketch.add_segment(from, to);
            from = to;
            side
        })
        .collect();
    for corner in sides.windows(2) {
        sketch.add_constraint(Constraint::Perpendicular {
            first: corner[0],
            second: corner[1],
        });
    }
    for side in sides {
        sized(&mut sketch, side);
    }
    sketch
}

/// Two traits closed by two arcs held tangent to them, one end given its reach.
fn a_slot() -> Sketch {
    let mut sketch = blank();
    let [a, b, c, d, right, left] = points(
        &mut sketch,
        [
            [20.0, 30.0],
            [50.0, 30.0],
            [50.0, 42.0],
            [20.0, 42.0],
            [50.0, 36.0],
            [20.0, 36.0],
        ],
    );
    let sides = [sketch.add_segment(a, b), sketch.add_segment(c, d)];
    let arcs = [sketch.add_arc(right, b, c), sketch.add_arc(left, d, a)];
    for arc in arcs {
        for segment in sides {
            sketch.add_constraint(Constraint::ArcTangent {
                arc,
                segment,
                at: None,
                from: LaidFrom::Curve,
            });
        }
    }
    sketch.set_dimension(DimensionTarget::ArcRadius(arcs[0]), 6.0, false);
    sketch
}

/// A circle held against a trait, and a loose shape hanging from the trait's
/// end: carried whole, it is a block.
fn a_circle_against_a_trait() -> Sketch {
    let mut sketch = blank();
    let [a, b, centre, one, two, three] = points(
        &mut sketch,
        [
            [10.0, 10.0],
            [60.0, 14.0],
            [30.0, 20.0],
            [80.0, 20.0],
            [85.0, 40.0],
            [66.0, 35.0],
        ],
    );
    let under = sketch.add_segment(a, b);
    for [from, to] in [[b, one], [one, two], [two, three], [three, b]] {
        sketch.add_segment(from, to);
    }
    let circle = sketch.add_circle(centre, 7.0);
    sketch.add_constraint(Constraint::Tangent {
        circle,
        segment: under,
        at: None,
        from: LaidFrom::Curve,
    });
    sketch.solve(SCALE);
    sized(&mut sketch, under);
    sketch.set_dimension(DimensionTarget::Radius(circle), 7.0, false);
    sketch
}

/// Three elbows run end to end, the two corners between them told their angle.
/// Each is a block: the row of the first corner says nothing of the third
/// elbow, which the second carries along.
fn elbows() -> Sketch {
    let mut sketch = blank();
    let corners = points(
        &mut sketch,
        [
            [15.0, 2.0],
            [25.0, 14.0],
            [40.0, 9.0],
            [54.0, 16.0],
            [58.0, 31.0],
            [73.0, 34.0],
            [85.0, 25.0],
        ],
    );
    let mut from = Sketch::ORIGIN;
    let sides = corners.map(|to| {
        let side = sketch.add_segment(from, to);
        from = to;
        side
    });
    for [before, corner, after] in [[1, 2, 3], [4, 5, 6]] {
        let [before, at, after] =
            [before, corner, after].map(|rank| sketch.point(corners[rank - 1]));
        let angle = (before - at).angle_to(after - at).abs().to_degrees();
        let target = DimensionTarget::corner(sides[corner - 1], sides[corner]);
        sketch.set_dimension(target, angle, false);
    }
    sketch
}

type Gesture = fn(&mut Sketch);

fn typed(sketch: &mut Sketch, rank: usize, factor: f64) {
    let dimension = &sketch.dimensions()[rank];
    let (target, value) = (dimension.target, dimension.value * factor);
    sketch.set_dimension(target, value, false);
    sketch.solve(SCALE);
}

/// Three frames of a drag, each laid on the drawing the press found.
fn dragged(sketch: &mut Sketch, point: usize, by: [f64; 2]) {
    let point = PointId(point);
    let pull = sketch.pull(point, SCALE);
    let pressed = sketch.clone();
    for frame in 1..=3 {
        *sketch = pressed.clone();
        let there = pressed.point(point) + DVec2::from(by) * f64::from(frame);
        sketch.settle_pulled(&pull, there, SCALE);
    }
}

/// A shape, what is done to it, and what that cost before #1473 with the shape
/// alone: its sweeps, its Newton steps, and the visits of all the sweeps.
struct Case {
    what: &'static str,
    drawn: fn() -> Sketch,
    gesture: Gesture,
    before: [usize; 3],
}

const CASES: [Case; 8] = [
    Case {
        what: "a rectangle's side changed",
        drawn: a_lone_rectangle,
        gesture: |sketch| typed(sketch, 0, 1.3),
        before: [141, 0, 23_755],
    },
    Case {
        what: "a side of the stairs changed",
        drawn: stairs,
        gesture: |sketch| typed(sketch, 4, 1.4),
        before: [2800, 0, 5_278_256],
    },
    Case {
        what: "a slot's reach changed",
        drawn: a_slot,
        gesture: |sketch| typed(sketch, 0, 1.2),
        before: [1050, 0, 342_748],
    },
    Case {
        what: "a circle against a trait grown",
        drawn: a_circle_against_a_trait,
        gesture: |sketch| typed(sketch, 1, 1.3),
        before: [38, 0, 9816],
    },
    Case {
        what: "two corners between elbows opened",
        drawn: elbows,
        gesture: |sketch| {
            let [first, second] = [0, 1].map(|rank| sketch.dimensions()[rank].clone());
            sketch.set_dimension(first.target, first.value * 1.1, false);
            sketch.set_dimension(second.target, second.value * 0.9, false);
            sketch.solve(SCALE);
        },
        before: [185, 0, 36_180],
    },
    Case {
        what: "a shape's corner dragged",
        drawn: a_leaning_shape,
        gesture: |sketch| dragged(sketch, 2, [1.5, 1.0]),
        before: [6, 0, 570],
    },
    Case {
        what: "a slot's end dragged",
        drawn: a_slot,
        gesture: |sketch| dragged(sketch, 2, [1.0, 0.7]),
        before: [36_300, 33, 17_410_319],
    },
    Case {
        what: "a trait carrying a shape dragged",
        drawn: a_circle_against_a_trait,
        gesture: |sketch| dragged(sketch, 2, [1.0, -1.3]),
        before: [108, 0, 28_426],
    },
];

/// The sweeps a gesture makes, and how many Newton steps follow them.
fn swept(sketch: &mut Sketch, gesture: Gesture) -> (Vec<Visits>, usize) {
    SWEEPS.take();
    let steps = STEPS.get();
    gesture(sketch);
    (SWEEPS.take(), STEPS.get() - steps)
}

/// The shape of a case with `count` rectangles beside it, all within one
/// loose trait: the drawing is as large whatever their number.
fn beside(case: &Case, count: usize) -> Sketch {
    let mut sketch = (case.drawn)();
    let [low, far] = points(&mut sketch, [[-100.0, -100.0], [400.0, 300.0]]);
    sketch.add_segment(low, far);
    for index in 0..count {
        let at = [
            150.0 + (index % 6) as f64 * 40.0,
            (index / 6) as f64 * 30.0 - 80.0,
        ];
        a_rectangle(&mut sketch, at, [20.0 + index as f64 * 0.3, 12.0]);
    }
    sketch
}

fn most(sweeps: &[Visits], count: fn(&Visits) -> usize) -> usize {
    sweeps.iter().map(count).max().unwrap_or_default()
}

/// The sweep that corrects the most, and all of them together, may not grow. A
/// twentieth is left for the last bits, which decide which row is off by a hair.
#[test]
fn a_correction_goes_through_no_more_when_rectangles_stand_apart() {
    let mut grown = Vec::new();
    for case in &CASES {
        let [few, many] = APART.map(|count| {
            let (sweeps, _) = swept(&mut beside(case, count), case.gesture);
            let all = sweeps.iter().map(|visits| visits.correcting).sum::<usize>();
            [most(&sweeps, |visits| visits.correcting), all]
        });
        assert!(few[0] > 0, "{}: nothing is counted", case.what);
        if (few.iter().zip(&many)).any(|(few, many)| many * 20 > few * 21) {
            grown.push(format!(
                "{}: {} visits in a sweep and {} in all beside {} rectangles, {} and {} beside {}",
                case.what, few[0], few[1], APART[0], many[0], many[1], APART[1]
            ));
        }
    }
    assert!(grown.is_empty(), "{}", grown.join("\n"));
}

#[test]
fn a_rectangle_more_costs_a_sweep_what_the_one_before_it_did() {
    let case = &CASES[0];
    let [few, more, many] = [10, 20, 30].map(|count| {
        let (sweeps, _) = swept(&mut beside(case, count), case.gesture);
        most(&sweeps, |visits| visits.reading)
    });
    assert!(
        (many - more) * 20 <= (more - few) * 21,
        "{few} columns and pins beside 10 rectangles, {more} beside 20, {many} beside 30"
    );
}

/// Within a twentieth and one, for a machine that rounds a sine otherwise.
#[test]
fn the_sweeps_and_the_steps_are_as_many_as_before() {
    let mut otherwise = Vec::new();
    for case in &CASES {
        let (sweeps, steps) = swept(&mut (case.drawn)(), case.gesture);
        for (what, is, was) in [
            ("sweeps", sweeps.len(), case.before[0]),
            ("steps", steps, case.before[1]),
        ] {
            if is.abs_diff(was) > was / 20 + 1 {
                otherwise.push(format!("{}: {is} {what}, for {was}", case.what));
            }
        }
    }
    assert!(otherwise.is_empty(), "{}", otherwise.join("\n"));
}

#[test]
fn a_shape_alone_is_gone_through_no_more_than_before() {
    let mut slower = Vec::new();
    for case in &CASES {
        let (sweeps, _) = swept(&mut (case.drawn)(), case.gesture);
        let visits: usize = (sweeps.iter())
            .map(|visits| visits.correcting + visits.reading)
            .sum();
        if visits * 20 > case.before[2] * 21 {
            slower.push(format!(
                "{}: {visits} visits, for {}",
                case.what, case.before[2]
            ));
        }
    }
    assert!(slower.is_empty(), "{}", slower.join("\n"));
}

/// A point corrected is gone through to weigh the row and to be moved; one
/// carried with its block, to say where the block stands and to be moved; a
/// circle, to weigh the row and to be grown.
#[test]
fn what_a_correction_moves_is_counted() {
    for case in &CASES[..4] {
        let mut sketch = beside(case, 1);
        let (points, circles) = (sketch.points().to_vec(), sketch.circles().to_vec());
        let (sweeps, _) = swept(&mut sketch, case.gesture);
        let moved = (points.iter().zip(sketch.points()))
            .filter(|(was, is)| was != is)
            .count();
        let grown = (circles.iter().zip(sketch.circles()))
            .filter(|(was, is)| was.radius != is.radius)
            .count();
        let counted: usize = sweeps.iter().map(|visits| visits.correcting).sum();
        assert!(moved > 0, "{}: nothing moves", case.what);
        assert!(
            counted >= (moved + grown) * 2,
            "{}: {counted} visits are counted, for {moved} points and {grown} circles",
            case.what
        );
    }
}
