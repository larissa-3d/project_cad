//! A distance from a point to a side, retyped, moves no fixed point the drawing
//! can do without moving, and turns nothing where one of the two can go
//! straight.
//!
//! Found by the review of the first cure of #1439, whose transcription is in
//! `a_plate_keeps_the_sizes_nobody_typed.rs`. The fixed points and the drawings
//! named one by one stood so before it, but for the loose plates; over two
//! shapes at random some turned already.
//!
//! - a fixed point went, square to a trait whose free end could swing —
//!   `a_fixed_point_stays_where_the_free_end_of_the_side_can_swing`,
//!   `no_fixed_point_held_before_moves_over_drawings_at_random`
//! - a shape leant where the other could go straight —
//!   `nothing_turns_where_one_of_the_two_can_go_straight`,
//!   `nothing_turns_over_two_shapes_drawn_at_random` —, and jumped as the
//!   value went on —
//!   `a_value_going_on_by_small_steps_moves_nothing_by_a_jump`
//! - a loose shape tied to the side that goes by a distance leant instead of
//!   going with it, and did not come back —
//!   `a_loose_plate_measured_from_the_side_that_goes_goes_straight_with_it`

mod distances_to_a_side;

use distances_to_a_side::{
    LANDED, a_circle, a_fixed_point, a_trait, an_outline, blank, moved, sketch, to_the, typed,
};
use glam::DVec2;
use larissa_part::PartDocument;
use larissa_part::history::PointRef;
use larissa_sketch::{Constraint, DimensionTarget, Element, PointId, SegmentId, Sketch};
use larissa_solid::soundness::Random;

/// A micrometre: the solver stops at a thousandth of a percent of the
/// drawing's size, far inside that.
const SETTLED: f64 = 1e-3;
/// A thousandth of a degree, in radians.
const STRAIGHT: f64 = 1.7e-5;

/// A drawing whose distance is typed as it stands.
#[derive(Clone)]
struct Drawing {
    document: PartDocument,
    target: DimensionTarget,
    stands: f64,
}

impl Drawing {
    fn of(mut document: PartDocument, target: DimensionTarget) -> Self {
        let stands = document.measured(0, target).expect("it is measured");
        assert!(typed(&mut document, target, stands).is_some());
        Self {
            document,
            target,
            stands,
        }
    }

    fn sketch(&self) -> &Sketch {
        sketch(&self.document)
    }

    fn at(&self, value: f64) -> Option<PartDocument> {
        let mut document = self.document.clone();
        (typed(&mut document, self.target, value) == LANDED).then_some(document)
    }

    /// How far the trait that turned most did, in radians.
    fn turned(&self, after: &Sketch) -> f64 {
        (self.sketch().live_segments())
            .map(|(side, _)| {
                let [was, is] = [self.sketch(), after].map(|sketch| {
                    let (start, end) = sketch.endpoints(side);
                    end - start
                });
                was.angle_to(is).abs()
            })
            .fold(0.0, f64::max)
    }

    /// How far the fixed point that moved most went.
    fn fixed_moved(&self, after: &Sketch) -> f64 {
        (self.sketch().constraints().iter())
            .filter_map(|rule| match rule {
                Constraint::Fixed {
                    element: Element::Point(point),
                } => Some(self.sketch().point(*point).distance(after.point(*point))),
                _ => None,
            })
            .fold(0.0, f64::max)
    }
}

fn new(x: f64, y: f64) -> PointRef {
    PointRef::New(DVec2::new(x, y))
}

fn start_of(document: &PartDocument, side: SegmentId) -> PointId {
    sketch(document).segments()[side.0].start
}

/// A rectangle by its corners, round from the first, three of them square.
fn a_plate(document: &mut PartDocument, corners: [PointRef; 4]) -> Vec<SegmentId> {
    an_outline(document, &corners, true, &[1, 2, 3])
}

/// A trait fixed by its end at (10, 10) and free at (60, 10), and a fixed point
/// 30 over it.
fn a_trait_fixed_by_one_end(reversed: bool) -> Drawing {
    let mut document = blank();
    let foot = PointRef::Existing(a_fixed_point(&mut document, DVec2::splat(10.0)));
    let over = a_fixed_point(&mut document, DVec2::splat(40.0));
    let free = new(60.0, 10.0);
    let side = match reversed {
        true => a_trait(&mut document, free, foot),
        false => a_trait(&mut document, foot, free),
    };
    Drawing::of(document, to_the(side, over))
}

/// A triangle drawn from the origin, and a fixed hole 78.89 from the side that
/// comes back to it.
fn a_triangle_and_a_fixed_hole() -> Drawing {
    let mut document = blank();
    let corners = [
        PointRef::Existing(Sketch::ORIGIN),
        new(60.0, 0.0),
        new(30.0, 50.0),
    ];
    let sides = an_outline(&mut document, &corners, true, &[]);
    let hole = a_fixed_point(&mut document, DVec2::new(80.0, -20.0));
    Drawing::of(document, to_the(sides[2], hole))
}

/// A plate drawn from the origin and a free trait under it, 50 from its top.
fn a_plate_over_a_free_trait() -> Drawing {
    let mut document = blank();
    let corners = [
        PointRef::Existing(Sketch::ORIGIN),
        new(60.0, 0.0),
        new(60.0, 40.0),
        new(0.0, 40.0),
    ];
    let sides = a_plate(&mut document, corners);
    let under = a_trait(&mut document, new(10.0, -10.0), new(50.0, -10.0));
    let corner = start_of(&document, sides[2]);
    Drawing::of(document, to_the(under, corner))
}

/// Two plates, the second 10 higher than the top of the first and held so by a
/// value: the height of the first, from an end of its top. Where the second is
/// held by a fixed corner the value goes from its own corner to the first's
/// top, and from the first's corner to its bottom where it is loose.
fn two_plates(fixed: bool, end: usize) -> Drawing {
    let mut document = blank();
    let first = a_plate(
        &mut document,
        [
            new(10.0, 10.0),
            new(70.0, 10.0),
            new(70.0, 50.0),
            new(10.0, 50.0),
        ],
    );
    let far = DVec2::new(140.0, 80.0);
    let far = match fixed {
        true => PointRef::Existing(a_fixed_point(&mut document, far)),
        false => PointRef::New(far),
    };
    let corners = [new(100.0, 60.0), new(140.0, 60.0), far, new(100.0, 80.0)];
    let second = a_plate(&mut document, corners);
    let apart = match fixed {
        true => to_the(first[2], start_of(&document, second[0])),
        false => to_the(second[0], start_of(&document, first[2])),
    };
    let Drawing { document, .. } = Drawing::of(document, apart);
    let corner = start_of(&document, first[2 + end]);
    Drawing::of(document, to_the(first[0], corner))
}

fn assert_none(complaints: &[String], asked: usize) {
    assert!(
        complaints.is_empty(),
        "{} wrong of {asked}:\n{}",
        complaints.len(),
        complaints.join("\n")
    );
}

#[test]
fn a_fixed_point_stays_where_the_free_end_of_the_side_can_swing() {
    let mut complaints = Vec::new();
    let mut asked = 0;
    let trait_values = &[20.0, 28.0, 32.0, 40.0][..];
    for (name, drawing, values) in [
        ("a trait", a_trait_fixed_by_one_end(false), trait_values),
        (
            "a trait drawn back",
            a_trait_fixed_by_one_end(true),
            trait_values,
        ),
        (
            "a triangle",
            a_triangle_and_a_fixed_hole(),
            &[40.0, 60.0, 70.0, 75.0, 80.0],
        ),
    ] {
        for value in values {
            asked += 1;
            let Some(after) = drawing.at(*value) else {
                complaints.push(format!("{name} at {value}: not taken"));
                continue;
            };
            let gone = drawing.fixed_moved(sketch(&after));
            if gone > SETTLED {
                complaints.push(format!(
                    "{name} at {value}: a fixed point goes by {gone:.3}"
                ));
            }
        }
    }
    assert_none(&complaints, asked);
}

/// The seeds under `HUNG` in which a fixed point went before #1439, the value
/// being out of reach without it.
const MOVED_BEFORE: &[u64] = &[
    0, 7, 37, 43, 69, 70, 79, 82, 87, 102, 106, 110, 116, 125, 126, 132, 139, 140, 148, 151, 152,
    157, 160, 162, 171, 176, 189, 193, 195, 203, 211, 212, 215, 217, 231, 242, 244, 245, 248, 252,
    260, 269, 293, 312, 319, 320, 327, 350, 351, 359, 362, 363, 365, 386, 388, 391, 392, 413, 417,
    423, 426, 427, 434, 441, 464, 473, 476, 490, 493, 509, 513, 516, 529, 532, 535, 536, 539, 561,
    568, 573, 579, 580, 592, 604, 605, 609, 618, 620, 621, 622, 643, 646, 663, 674, 686, 688, 698,
    701, 722, 728, 742, 753, 762, 772, 788, 793, 794, 797, 809, 820, 826, 830, 837, 838, 846, 847,
    857, 865, 869, 870, 874, 892, 893, 903, 916, 921, 922, 924, 926, 932, 936, 938, 944, 949, 950,
    963, 967, 968, 984, 987, 988, 992, 993,
];
const HUNG: u64 = 1000;

/// A trait, a triangle, four free traits or a plate, hung by a corner on the
/// origin or a fixed point, and a fixed hole measured to one of its sides.
fn hung_beside_a_fixed_hole(random: &mut Random) -> Drawing {
    let mut document = blank();
    let away = DVec2::new(random.between(-40.0, 40.0), random.between(-40.0, 40.0));
    let (corner, at) = match random.chance(0.4) {
        true => (Sketch::ORIGIN, DVec2::ZERO),
        false => (a_fixed_point(&mut document, away), away),
    };
    let corner = PointRef::Existing(corner);
    let mut place = |x: [f64; 2], y: [f64; 2]| {
        at + DVec2::new(random.between(x[0], x[1]), random.between(y[0], y[1]))
    };
    let right = place([30.0, 80.0], [-10.0, 10.0]);
    let over = place([30.0, 80.0], [30.0, 60.0]);
    let left = place([-10.0, 15.0], [25.0, 60.0]);
    let hole = place([-60.0, 120.0], [-60.0, 100.0]);
    let [right_, over_, left_] = [right, over, left].map(PointRef::New);
    let sides = match random.below(4) {
        0 => vec![a_trait(&mut document, corner, right_)],
        1 => an_outline(&mut document, &[corner, right_, over_], true, &[]),
        2 => an_outline(&mut document, &[corner, right_, over_, left_], true, &[]),
        _ => {
            let square = [DVec2::new(over.x, at.y), over, DVec2::new(at.x, over.y)];
            let [right, over, left] = square.map(PointRef::New);
            a_plate(&mut document, [corner, right, over, left])
        }
    };
    let hole = a_fixed_point(&mut document, hole);
    Drawing::of(document, to_the(*random.pick(&sides), hole))
}

/// Another value, smaller or larger.
fn another(stands: f64, random: &mut Random) -> f64 {
    stands
        * match random.chance(0.5) {
            true => random.between(0.3, 0.97),
            false => random.between(1.03, 1.6),
        }
}

#[test]
fn no_fixed_point_held_before_moves_over_drawings_at_random() {
    let mut complaints = Vec::new();
    let mut asked = 0;
    for seed in 0..HUNG {
        let mut random = Random::seeded(seed);
        let drawing = hung_beside_a_fixed_hole(&mut random);
        let value = another(drawing.stands, &mut random);
        if MOVED_BEFORE.contains(&seed) {
            continue;
        }
        asked += 1;
        let gone = drawing
            .at(value)
            .map(|after| drawing.fixed_moved(sketch(&after)));
        if gone.is_none_or(|gone| gone > SETTLED) {
            complaints.push(format!(
                "seed {seed}, {:.3} to {value:.3}: a fixed point goes by {gone:.3?}",
                drawing.stands
            ));
        }
    }
    assert_none(&complaints, asked);
}

#[test]
fn nothing_turns_where_one_of_the_two_can_go_straight() {
    let mut complaints = Vec::new();
    let mut asked = 0;
    for (name, drawing, values) in [
        (
            "the plate over a free trait",
            a_plate_over_a_free_trait(),
            [20.0, 45.0, 60.0, 80.0],
        ),
        (
            "two plates, from the right",
            two_plates(true, 0),
            [20.0, 24.0, 39.0, 60.0],
        ),
        (
            "two plates, from the left",
            two_plates(true, 1),
            [20.0, 24.0, 39.0, 60.0],
        ),
    ] {
        for value in values {
            asked += 1;
            let what = format!("{name}, {:.0} to {value}", drawing.stands);
            let Some(mut document) = drawing.at(value) else {
                complaints.push(format!("{what}: not taken"));
                continue;
            };
            let turned = drawing.turned(sketch(&document));
            let answer = typed(&mut document, drawing.target, drawing.stands);
            let off = moved(drawing.sketch(), sketch(&document));
            if turned > STRAIGHT || answer != LANDED || off > SETTLED {
                complaints.push(format!(
                    "{what}: it turns by {:.2} degrees, and typed back, {answer:?}, stands off by \
                     {off:.3}",
                    turned.to_degrees()
                ));
            }
        }
    }
    assert_none(&complaints, asked);
}

/// A shape hung on the origin or a fixed point, and beside it a free
/// trait, a free plate or a free circle, a corner or the centre of
/// one measured to a side of the other: the free one can always go straight.
fn a_hung_shape_and_a_free_one(random: &mut Random) -> Drawing {
    let mut document = blank();
    let away = DVec2::new(random.between(-30.0, 30.0), random.between(-30.0, 30.0));
    let (corner, at) = match random.chance(0.5) {
        true => (Sketch::ORIGIN, DVec2::ZERO),
        false => (a_fixed_point(&mut document, away), away),
    };
    let corner = PointRef::Existing(corner);
    let (wide, high) = (random.between(30.0, 80.0), random.between(25.0, 60.0));
    let place = |x: f64, y: f64| PointRef::New(at + DVec2::new(x, y));
    let hung = match random.below(3) {
        0 => a_plate(
            &mut document,
            [
                corner,
                place(wide, 0.0),
                place(wide, high),
                place(0.0, high),
            ],
        ),
        1 => an_outline(
            &mut document,
            &[corner, place(wide, 5.0), place(wide * 0.6, high)],
            true,
            &[],
        ),
        _ => {
            let arm = a_trait(&mut document, corner, place(wide * 0.8, high * 0.6));
            let long = sketch(&document).segment_length(arm);
            typed(&mut document, DimensionTarget::Length(arm), long);
            vec![arm]
        }
    };
    let (x, y) = (random.between(-90.0, 90.0), -random.between(10.0, 50.0));
    let free = match random.below(3) {
        0 => {
            let rise = random.between(-8.0, 8.0);
            vec![a_trait(
                &mut document,
                place(x, y),
                place(x + 40.0, y + rise),
            )]
        }
        1 => a_plate(
            &mut document,
            [
                place(x, y - 30.0),
                place(x + 40.0, y - 30.0),
                place(x + 40.0, y),
                place(x, y),
            ],
        ),
        _ => {
            let hole = a_circle(&mut document, at + DVec2::new(x, y), 4.0);
            return Drawing::of(document, to_the(*random.pick(&hung), hole));
        }
    };
    // The far end of the first side of the hung shape, never its fixed corner.
    let from_the_hung = sketch(&document).segments()[hung[0].0].end;
    let target = match random.chance(0.6) {
        true => to_the(*random.pick(&free), from_the_hung),
        false => to_the(*random.pick(&hung), start_of(&document, free[0])),
    };
    Drawing::of(document, target)
}

#[test]
fn nothing_turns_over_two_shapes_drawn_at_random() {
    const DRAWN: u64 = 600;
    let mut complaints = Vec::new();
    for seed in 0..DRAWN {
        let mut random = Random::seeded(seed);
        let drawing = a_hung_shape_and_a_free_one(&mut random);
        let value = another(drawing.stands, &mut random);
        let turned = drawing
            .at(value)
            .map(|after| drawing.turned(sketch(&after)).to_degrees());
        if turned.is_none_or(|turned| turned > STRAIGHT.to_degrees()) {
            complaints.push(format!(
                "seed {seed}, {:.3} to {value:.3}: it turns by {turned:.3?} degrees",
                drawing.stands,
            ));
        }
    }
    assert_none(&complaints, DRAWN as usize);
}

/// No point goes by more than the step itself where one of the two goes
/// straight, nor by more than eight times it where a trait has to swing, which
/// is a little over what it did before #1439.
#[test]
fn a_value_going_on_by_small_steps_moves_nothing_by_a_jump() {
    const STEP: f64 = 0.1;
    let mut complaints = Vec::new();
    let mut asked = 0;
    for (name, drawing, [low, high], most) in [
        (
            "a trait",
            a_trait_fixed_by_one_end(false),
            [15.0, 41.5],
            8.0,
        ),
        (
            "a triangle",
            a_triangle_and_a_fixed_hole(),
            [40.0, 82.0],
            8.0,
        ),
        (
            "the plate over a free trait",
            a_plate_over_a_free_trait(),
            [20.0, 80.0],
            1.0,
        ),
        (
            "two plates, from the right",
            two_plates(true, 0),
            [15.0, 60.0],
            1.0,
        ),
        (
            "two plates, from the left",
            two_plates(true, 1),
            [15.0, 60.0],
            1.0,
        ),
        (
            "two loose plates, from the right",
            two_plates(false, 0),
            [15.0, 60.0],
            1.0,
        ),
        (
            "two loose plates, from the left",
            two_plates(false, 1),
            [15.0, 60.0],
            1.0,
        ),
    ] {
        let steps = ((high - low) / STEP).round() as usize;
        let mut last: Option<PartDocument> = None;
        for step in 0..=steps {
            asked += 1;
            let value = low + STEP * step as f64;
            let after = drawing.at(value);
            match (&last, &after) {
                (Some(last), Some(after)) => {
                    let went = moved(sketch(last), sketch(after));
                    if went > STEP * most + SETTLED {
                        complaints.push(format!(
                            "{name}, on to {value:.1}: a point goes by {went:.3}"
                        ));
                    }
                }
                (_, None) => complaints.push(format!("{name}, at {value:.1}: not taken")),
                (None, Some(_)) => {}
            }
            last = after;
        }
    }
    assert_none(&complaints, asked);
}

/// The top of the first plate goes, and the second whole with it: neither has a
/// size typed, and nothing is fixed.
#[test]
fn a_loose_plate_measured_from_the_side_that_goes_goes_straight_with_it() {
    let mut complaints = Vec::new();
    let mut asked = 0;
    for end in [0, 1] {
        let drawing = two_plates(false, end);
        for value in [20.0, 25.0, 30.0, 35.0, 39.0, 41.0, 45.0, 50.0, 55.0, 60.0] {
            let mut document = drawing.document.clone();
            for value in [value, drawing.stands] {
                asked += 1;
                let mut expected = drawing.sketch().clone();
                for (point, at) in drawing.sketch().live_points() {
                    if at.y > 49.0 {
                        expected.move_point(point, at + DVec2::Y * (value - drawing.stands));
                    }
                }
                let answer = typed(&mut document, drawing.target, value);
                let off = moved(&expected, sketch(&document));
                if answer != LANDED || off > SETTLED {
                    let turned = drawing.turned(sketch(&document)).to_degrees();
                    complaints.push(format!(
                        "from end {end}, {value}: {answer:?}, off by {off:.3}, turned by \
                         {turned:.2} degrees"
                    ));
                }
            }
        }
    }
    assert_none(&complaints, asked);
}
