//! A distance from a point to a side, retyped, changes no size nobody typed
//! and turns nothing: what stands on the side that goes goes with it, and what
//! stays does not move at all.
//!
//! Closes #1439.
//! - the plate, in the four quadrants and hung on a fixed point, keeps its
//!   sides where they lay, for a distance to any side, made smaller or larger —
//!   `a_plate_hung_by_its_corner_keeps_its_sides_where_they_lay`,
//!   `a_plate_whose_hole_is_placed_between_two_sides_keeps_its_other_size`
//! - its far side goes and the plate changes height, or the hole goes, as the
//!   ranks say, and the sizes already typed hold —
//!   `a_plate_hung_by_its_corner_keeps_its_sides_where_they_lay`
//! - what lands without turning today lands the same — no test: it is held in
//!   `distances_to_a_side_over_drawings_at_random.rs`
//!
//! The third review of #1434 widened it: what stands on the side that goes —
//! `what_stands_on_the_side_that_goes_goes_with_it`,
//! `a_circle_resting_on_the_side_that_goes_keeps_its_size` —, the side that
//! stays, which slid along itself and stretched —
//! `the_side_that_stays_neither_slides_nor_stretches`. A free trait nearest the
//! origin still goes, straight, rather than have the point swing an arm it
//! hangs on — `a_free_trait_goes_straight_where_the_point_hangs_on_an_arm`.
//!
//! Which of the two goes is what `docs/agents/sketch/what_gives_way_first.md`
//! says: the one with the point nearest the origin stays. Once a far side has
//! come nearer the origin than the hole, the old value typed back moves the
//! hole, and the plate does not grow back.

mod distances_to_a_side;

use distances_to_a_side::{
    LANDED, a_circle, a_fixed_point, a_trait, an_outline, blank, moved, rule, sketch, to_the, typed,
};
use glam::DVec2;
use larissa_part::PartDocument;
use larissa_part::history::{Operation, PointRef};
use larissa_sketch::{
    CircleId, Constraint, DimensionTarget, EllipseId, LaidFrom, PointId, SegmentId, Sketch, Support,
};

/// A micrometre: the solver stops at a thousandth of a percent of the
/// drawing's size, far inside that.
const SETTLED: f64 = 1e-3;
const QUARTERS: [DVec2; 4] = [
    DVec2::new(1.0, 1.0),
    DVec2::new(-1.0, 1.0),
    DVec2::new(-1.0, -1.0),
    DVec2::new(1.0, -1.0),
];
const FIXED_AT: DVec2 = DVec2::new(10.0, 7.0);

/// Where a plate 60 by 40 and its hole stand: the hung corner, how far the
/// opposite one is from it, and the hole from it.
#[derive(Clone, Copy, Debug)]
struct Plate {
    corner: DVec2,
    size: DVec2,
    hole: DVec2,
}

/// The sides by number, from the hung corner round: across which axis each is
/// measured, and whether it is the one that can go.
const SIDES: [(usize, bool); 4] = [(1, false), (0, true), (1, true), (0, false)];

impl Plate {
    /// The hung corner, the three others round from it, then the hole.
    fn places(&self) -> [DVec2; 5] {
        let DVec2 { x, y } = self.size;
        [
            DVec2::ZERO,
            DVec2::new(x, 0.0),
            self.size,
            DVec2::new(0.0, y),
            self.hole,
        ]
        .map(|place| self.corner + place)
    }

    fn away(&self, side: usize) -> f64 {
        let (axis, goes) = SIDES[side];
        let at = if goes { self.size[axis] } else { 0.0 };
        (at - self.hole[axis]).abs()
    }

    /// The plate once the hole is `value` from `side`: that side goes where it
    /// can and the hole is nearer the origin than both its ends, the hole does
    /// otherwise.
    fn retyped(mut self, side: usize, value: f64, held: bool) -> Self {
        let (axis, goes) = SIDES[side];
        let places = self.places();
        let near = [places[side], places[(side + 1) % 4]]
            .map(DVec2::length)
            .into_iter()
            .fold(f64::INFINITY, f64::min);
        let way = self.size[axis].signum();
        if goes && !held && places[4].length() <= near {
            self.size[axis] = self.hole[axis] + way * value;
        } else if goes {
            self.hole[axis] = self.size[axis] - way * value;
        } else {
            self.hole[axis] = way * value;
        }
        self
    }

    /// The plate as the application draws it, its corners round from the hung
    /// one, and its hole.
    fn drawn(&self) -> (PartDocument, Vec<SegmentId>, PointId) {
        let mut document = blank();
        let corner = match self.corner == DVec2::ZERO {
            true => Sketch::ORIGIN,
            false => a_fixed_point(&mut document, self.corner),
        };
        let [_, second, third, fourth, hole] = self.places();
        let corners = [
            PointRef::Existing(corner),
            PointRef::New(second),
            PointRef::New(third),
            PointRef::New(fourth),
        ];
        let sides = an_outline(&mut document, &corners, true, &[1, 2, 3]);
        let hole = a_circle(&mut document, hole, 2.0);
        (document, sides, hole)
    }

    /// What does not stand where this plate does.
    fn off(&self, document: &PartDocument, sides: &[SegmentId], hole: PointId) -> Option<String> {
        let sketch = sketch(document);
        let corners = sides.iter().map(|side| sketch.endpoints(*side).0);
        let stand: Vec<DVec2> = corners.chain([sketch.point(hole)]).collect();
        let far = (stand.iter().zip(self.places()))
            .map(|(is, expected)| is.distance(expected))
            .fold(0.0, f64::max);
        (far > SETTLED).then(|| format!("it stands at {stand:.3?} for {:.3?}", self.places()))
    }
}

fn every_hung_plate() -> impl Iterator<Item = Plate> {
    [DVec2::ZERO, FIXED_AT].into_iter().flat_map(|corner| {
        QUARTERS.map(|quarter| Plate {
            corner,
            size: DVec2::new(60.0, 40.0) * quarter,
            hole: DVec2::new(25.0, 20.0) * quarter,
        })
    })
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
fn a_plate_hung_by_its_corner_keeps_its_sides_where_they_lay() {
    let mut complaints = Vec::new();
    let mut asked = 0;
    for plate in every_hung_plate() {
        for [wide, high] in [[false, false], [true, false], [false, true], [true, true]] {
            let (mut document, sides, hole) = plate.drawn();
            for (side, given) in [(0, wide), (1, high)] {
                if given {
                    let long = sketch(&document).segment_length(sides[side]);
                    typed(&mut document, DimensionTarget::Length(sides[side]), long);
                }
            }
            for side in 0..4 {
                let target = to_the(sides[side], hole);
                let was = plate.away(side);
                let held = [wide, high][SIDES[side].0];
                for value in [5.0, 10.0, was + 3.0, was + 12.0] {
                    let mut changed = document.clone();
                    typed(&mut changed, target, was);
                    let mut expected = plate;
                    for value in [value, was] {
                        asked += 1;
                        expected = expected.retyped(side, value, held);
                        let answer = typed(&mut changed, target, value);
                        let wrong = match answer == LANDED {
                            true => expected.off(&changed, &sides, hole),
                            false => Some(format!("{answer:?}")),
                        };
                        if let Some(wrong) = wrong {
                            complaints.push(format!(
                                "hung at {} towards {}, wide typed {wide}, high typed {high}, \
                                 side {side} from {was} to {value}: {wrong}",
                                plate.corner, plate.size
                            ));
                            break;
                        }
                    }
                }
            }
        }
    }
    assert_none(&complaints, asked);
}

/// The hole given a distance to a side and to the one across: where it goes the
/// far side goes with it, and the size the other way is nobody's to change.
#[test]
fn a_plate_whose_hole_is_placed_between_two_sides_keeps_its_other_size() {
    let mut complaints = Vec::new();
    let mut asked = 0;
    for plate in every_hung_plate() {
        for all in [false, true] {
            for side in 0..4 {
                let (axis, goes) = SIDES[side];
                let was = plate.away(side);
                for value in [5.0, 10.0, was + 3.0, was + 12.0] {
                    let (mut document, sides, hole) = plate.drawn();
                    let others =
                        (0..4).filter(|other| *other != side && (all || other % 2 == side % 2));
                    for given in others.chain([side]) {
                        typed(&mut document, to_the(sides[given], hole), plate.away(given));
                    }
                    let way = plate.size[axis].signum() * (value - was);
                    let mut expected = plate;
                    expected.size[axis] += way;
                    if !goes {
                        expected.hole[axis] += way;
                    }
                    for (value, expected) in [(value, expected), (was, plate)] {
                        asked += 1;
                        let answer = typed(&mut document, to_the(sides[side], hole), value);
                        let wrong = match answer == LANDED {
                            true => expected.off(&document, &sides, hole),
                            false => Some(format!("{answer:?}")),
                        };
                        if let Some(wrong) = wrong {
                            complaints.push(format!(
                                "hung at {} towards {}, all four typed {all}, side {side} from \
                                 {was} to {value}: {wrong}",
                                plate.corner, plate.size
                            ));
                            break;
                        }
                    }
                }
            }
        }
    }
    assert_none(&complaints, asked);
}

fn held_on(at: DVec2, side: SegmentId) -> PointRef {
    PointRef::Held {
        at,
        on: vec![Support::Segment(side)],
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Standing {
    Tab,
    Trait,
    Circle,
    Ellipse,
}

/// The plate of the review, (10, 10) to (70, 50), with something on its top.
struct Laden {
    document: PartDocument,
    bottom: SegmentId,
    /// The top's ends, the right one first.
    top: [PointId; 2],
}

fn laden(standing: Standing) -> Laden {
    let mut document = blank();
    let corners = [(10.0, 10.0), (70.0, 10.0), (70.0, 50.0), (10.0, 50.0)]
        .map(|corner| PointRef::New(corner.into()));
    let sides = an_outline(&mut document, &corners, true, &[1, 2, 3]);
    let top = sides[2];
    let new = |x: f64, y: f64| PointRef::New(DVec2::new(x, y));
    match standing {
        Standing::Tab => {
            let tab = [
                held_on(DVec2::new(30.0, 50.0), top),
                new(30.0, 65.0),
                new(45.0, 65.0),
                held_on(DVec2::new(45.0, 50.0), top),
            ];
            an_outline(&mut document, &tab, false, &[1, 2]);
        }
        Standing::Trait => {
            let foot = held_on(DVec2::new(40.0, 50.0), top);
            a_trait(&mut document, foot, new(40.0, 70.0));
        }
        Standing::Circle => {
            a_circle(&mut document, DVec2::new(40.0, 60.0), 10.0);
            rule(
                &mut document,
                Constraint::Tangent {
                    circle: CircleId(0),
                    segment: top,
                    at: None,
                    from: LaidFrom::Curve,
                },
            );
        }
        Standing::Ellipse => {
            document.apply(Operation::AddEllipse {
                sketch: 0,
                center: new(40.0, 56.0),
                first: [new(30.0, 56.0), new(50.0, 56.0)],
                second: [new(40.0, 50.0), new(40.0, 62.0)],
                construction: false,
                drawn: None,
            });
            rule(
                &mut document,
                Constraint::EllipseTangent {
                    ellipse: EllipseId(0),
                    segment: top,
                    at: None,
                    from: LaidFrom::Curve,
                },
            );
        }
    }
    let line = sketch(&document).segments()[top.0];
    Laden {
        document,
        bottom: sides[0],
        top: [line.start, line.end],
    }
}

/// What is wrong once the height is retyped `value`, then typed back: all that
/// stood at the top's height or above goes by as much, the rest stays.
fn wrong_with_the_height(laden: &Laden, target: DimensionTarget, value: f64) -> Vec<String> {
    let mut changed = laden.document.clone();
    typed(&mut changed, target, 40.0);
    let before = sketch(&changed).clone();
    let radii = |sketch: &Sketch| -> Vec<f64> {
        sketch
            .circles()
            .iter()
            .map(|circle| circle.radius)
            .collect()
    };
    let mut wrong = Vec::new();
    for value in [value, 40.0] {
        let answer = typed(&mut changed, target, value);
        if answer != LANDED {
            wrong.push(format!("at {value}: {answer:?}"));
            break;
        }
        let after = sketch(&changed);
        let mut expected = before.clone();
        for (point, at) in before.live_points() {
            if at.y > 50.0 - SETTLED {
                expected.move_point(point, at + DVec2::Y * (value - 40.0));
            }
        }
        let grown = (radii(&before).iter().zip(radii(after))).any(|(a, b)| (a - b).abs() > SETTLED);
        if moved(&expected, after) > SETTLED || grown {
            wrong.push(format!(
                "at {value}: {:.3?}, of radii {:.3?}, for {:.3?}, of radii {:.3?}",
                after.points(),
                radii(after),
                expected.points(),
                radii(&before)
            ));
        }
    }
    wrong
}

#[test]
fn what_stands_on_the_side_that_goes_goes_with_it() {
    let mut complaints = Vec::new();
    for standing in [Standing::Tab, Standing::Trait] {
        let laden = laden(standing);
        let bottom = sketch(&laden.document).segments()[laden.bottom.0];
        for (rank, across) in [(0, bottom.end), (1, bottom.start)] {
            let from = laden.top[rank];
            let between = DimensionTarget::Distance { from, to: across };
            for value in [20.0, 30.0, 60.0] {
                assert_eq!(
                    wrong_with_the_height(&laden, between, value),
                    Vec::<String>::new(),
                    "{standing:?}, {value}: it lands so between two points"
                );
                let wrong = wrong_with_the_height(&laden, to_the(laden.bottom, from), value);
                complaints.extend(
                    (wrong.iter()).map(|wrong| format!("{standing:?}, from {from:?}, {wrong}")),
                );
            }
        }
    }
    assert_none(&complaints, 24);
}

/// The same height typed between two points does not do it either: the circle
/// grows, or ends up under the side it rests on.
#[test]
fn a_circle_resting_on_the_side_that_goes_keeps_its_size() {
    let laden = laden(Standing::Circle);
    let mut complaints = Vec::new();
    for from in laden.top {
        for value in [20.0, 30.0, 60.0] {
            let wrong = wrong_with_the_height(&laden, to_the(laden.bottom, from), value);
            complaints.extend(wrong.iter().map(|wrong| format!("from {from:?}, {wrong}")));
        }
    }
    assert_none(&complaints, 12);
}

#[test]
fn the_side_that_stays_neither_slides_nor_stretches() {
    let mut complaints = Vec::new();
    let mut asked = 0;
    for standing in [
        Standing::Tab,
        Standing::Trait,
        Standing::Circle,
        Standing::Ellipse,
    ] {
        for wide in [false, true] {
            let laden = laden(standing);
            for from in laden.top {
                for value in [20.0, 30.0, 60.0] {
                    let mut document = laden.document.clone();
                    if wide {
                        typed(&mut document, DimensionTarget::Length(laden.bottom), 60.0);
                    }
                    let target = to_the(laden.bottom, from);
                    typed(&mut document, target, 40.0);
                    let answer = typed(&mut document, target, value);
                    let (start, end) = sketch(&document).endpoints(laden.bottom);
                    let off = [start - DVec2::new(10.0, 10.0), end - DVec2::new(70.0, 10.0)];
                    asked += 1;
                    if answer != LANDED || off.iter().any(|off| off.length() > SETTLED) {
                        complaints.push(format!(
                            "{standing:?}, its width typed {wide}, from {from:?} at {value}: \
                             {answer:?}, its ends off by {off:.3?}"
                        ));
                    }
                }
            }
        }
    }
    assert_none(&complaints, asked);
}

/// A point at the end of an arm 44.72 long about a fixed point, a free trait
/// nearer the origin: the point could swing to its distance, but that turns the
/// arm, where the trait turns nothing by going.
#[test]
fn a_free_trait_goes_straight_where_the_point_hangs_on_an_arm() {
    let mut document = blank();
    let near = a_trait(
        &mut document,
        PointRef::New(DVec2::new(5.0, 5.0)),
        PointRef::New(DVec2::new(45.0, 5.0)),
    );
    let pivot = a_fixed_point(&mut document, DVec2::splat(60.0));
    let hand = DVec2::new(20.0, 40.0);
    let arm = a_trait(
        &mut document,
        PointRef::New(hand),
        PointRef::Existing(pivot),
    );
    let long = sketch(&document).segment_length(arm);
    typed(&mut document, DimensionTarget::Length(arm), long);
    let point = sketch(&document).segments()[arm.0].start;
    typed(&mut document, to_the(near, point), 35.0);

    let mut complaints = Vec::new();
    for value in [30.0, 35.0, 45.0, 35.0] {
        let answer = typed(&mut document, to_the(near, point), value);
        let sketch = sketch(&document);
        let (start, end) = sketch.endpoints(near);
        let stand = [start, end, sketch.point(point)];
        let low = hand.y - value;
        let expected = [DVec2::new(5.0, low), DVec2::new(45.0, low), hand];
        let off = (stand.iter().zip(expected)).any(|(is, at)| is.distance(at) > SETTLED);
        if answer != LANDED || off {
            complaints.push(format!(
                "at {value}: {answer:?}, the trait and the point at {stand:.3?} for {expected:.3?}"
            ));
        }
    }
    assert_none(&complaints, 4);
}
