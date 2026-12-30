//! What a sketch gives, held to what it gave before #1453: where its points
//! land, which of them are settled, how many freedoms are left, and whether a
//! length more would say anything new.
//!
//! Closes #1453.
//! - what a sketch gives is the same as before, over random sketches and their
//!   drags — `random_sketches_and_their_drags_give_what_they_gave`
//!
//! Each drawing is one to four shapes: rectangles, a connected outline of steps
//! and slots whose two arcs touch their sides, apart or drawn from the origin,
//! leaning or not, with sizes or not, tied together or not by a parallel or by
//! equal lengths; a rule or a size said twice, or two that contradict each
//! other. One value is retyped, then one point dragged over a few frames.
//!
//! Places are compared within a tolerance, for two machines do not round a sine
//! the same way. That the results are the same to the bit is checked on one
//! machine, by the campaigns of `docs/agents/sketch/campaigns.md`.

#[allow(dead_code, unused_imports)]
mod random_sketches;

use glam::DVec2;
use larissa_sketch::{
    Constraint, DimensionTarget, LaidFrom, PointId, SegmentId, Sketch, WorkPlane,
};
use random_sketches::Random;

const SCALE: f64 = 1.0;
/// A nanometre, a thousand times what the last bits of a sine move in the
/// drawings held; one they threw further is left out. Places are written to a
/// tenth of it.
const SAME_PLACE: f64 = 1e-6;
/// What the drawings gave before, a line a drawing: the seed; how the value and
/// each frame landed; the freedoms left, whether each point is settled, and
/// whether a length more is redundant, once drawn and once dragged; then the
/// places of its points, but for the origin, and the radii.
const BEFORE: &str = include_str!("fixtures/sketches_settled_before_1453.txt");

/// The ways a shape leans, their cosine and sine written out: a seed draws the
/// same on every machine.
const LEANS: [DVec2; 4] = [
    DVec2::new(1.0, 0.0),
    DVec2::new(1.0, 0.0),
    DVec2::new(0.8, 0.6),
    DVec2::new(0.96, -0.28),
];

struct Hand {
    random: Random,
    sketch: Sketch,
    sides: Vec<SegmentId>,
    /// Every size a shape needs is given, so that what hangs from the origin
    /// is settled.
    sized_whole: bool,
}

impl Hand {
    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.random.unit()
    }

    fn length(&self, side: SegmentId) -> f64 {
        let (start, end) = self.sketch.endpoints(side);
        start.distance(end)
    }

    fn square(&mut self, first: SegmentId, second: SegmentId) {
        self.sketch
            .add_constraint(Constraint::Perpendicular { first, second });
    }

    fn sized(&mut self, side: SegmentId) {
        let long = self.length(side);
        self.sketch
            .set_dimension(DimensionTarget::Length(side), long, false);
    }

    /// The traits through `places`, closed.
    fn outline(&mut self, places: &[DVec2]) -> Vec<SegmentId> {
        let points: Vec<PointId> = places
            .iter()
            .map(|place| match *place == DVec2::ZERO {
                true => Sketch::ORIGIN,
                false => self.sketch.add_point(*place),
            })
            .collect();
        (0..points.len())
            .map(|side| {
                self.sketch
                    .add_segment(points[side], points[(side + 1) % points.len()])
            })
            .collect()
    }

    fn rectangle(&mut self, at: DVec2, lean: DVec2) {
        let (wide, high) = (self.between(10.0, 40.0), self.between(8.0, 30.0));
        let sides = self.outline(
            &[[0.0, 0.0], [wide, 0.0], [wide, high], [0.0, high]]
                .map(|along| at + lean.rotate(DVec2::from(along))),
        );
        // The fourth right angle says what the three others do.
        let squared = *self.random.pick(&[3, 3, 4]);
        for side in 0..squared {
            self.square(sides[side], sides[(side + 1) % 4]);
        }
        for (index, side) in sides.iter().take(3).enumerate() {
            // The third is the first said again.
            if self.random.chance(0.3) || (self.sized_whole && index < 2) {
                self.sized(*side);
            }
        }
        self.sides.extend(sides);
    }

    fn steps(&mut self, at: DVec2, lean: DVec2) {
        let count = 2 + self.random.below(3);
        let mut places = vec![DVec2::ZERO];
        let mut here = DVec2::ZERO;
        for _ in 0..count {
            here.x += self.between(5.0, 15.0);
            places.push(here);
            here.y += self.between(4.0, 12.0);
            places.push(here);
        }
        places.push(DVec2::new(0.0, here.y));
        for place in &mut places {
            *place = at + lean.rotate(*place);
        }
        let sides = self.outline(&places);
        for side in 0..sides.len() - 1 {
            self.square(sides[side], sides[side + 1]);
            // The last two follow from the others.
            let follows = side + 2 >= sides.len();
            if self.random.chance(0.15) || (self.sized_whole && !follows) {
                self.sized(sides[side]);
            }
        }
        self.sides.extend(sides);
    }

    fn slot(&mut self, at: DVec2, lean: DVec2) {
        let (long, half) = (self.between(12.0, 40.0), self.between(3.0, 8.0));
        let mut place = |x: f64, y: f64| self.sketch.add_point(at + lean.rotate(DVec2::new(x, y)));
        let [left, right] = [place(0.0, 0.0), place(long, 0.0)];
        let low = [place(0.0, -half), place(long, -half)];
        let high = [place(long, half), place(0.0, half)];
        let sides = [low, high].map(|[start, end]| self.sketch.add_segment(start, end));
        let arcs = [(right, low[1], high[0]), (left, high[1], low[0])]
            .map(|(center, start, end)| self.sketch.add_arc(center, start, end));
        for (arc, contacts) in arcs.into_iter().zip([[low[1], high[0]], [low[0], high[1]]]) {
            for (segment, contact) in sides.into_iter().zip(contacts) {
                self.sketch.add_constraint(Constraint::ArcTangent {
                    arc,
                    segment,
                    at: Some(contact),
                    from: LaidFrom::default(),
                });
            }
        }
        if self.random.chance(0.5) {
            self.sketch
                .set_dimension(DimensionTarget::ArcRadius(arcs[0]), half, false);
        }
        if self.random.chance(0.5) {
            self.sized(sides[0]);
        }
        self.sides.extend(sides);
    }

    fn circle(&mut self, at: DVec2) {
        let radius = self.between(3.0, 9.0);
        let center = self.sketch.add_point(at);
        let circle = self.sketch.add_circle(center, radius);
        if self.random.chance(0.5) {
            self.sketch
                .set_dimension(DimensionTarget::Radius(circle), radius, false);
        }
        if self.random.chance(0.5) {
            self.sketch.set_dimension(
                DimensionTarget::Distance {
                    from: Sketch::ORIGIN,
                    to: center,
                },
                at.length(),
                false,
            );
        }
    }
}

fn drawn(seed: u64) -> Hand {
    let mut hand = Hand {
        random: Random::seeded(seed),
        sketch: Sketch::new(WorkPlane::XY),
        sides: Vec::new(),
        sized_whole: false,
    };
    hand.sized_whole = hand.random.chance(0.4);
    let from_the_origin = hand.random.chance(0.5);
    for shape in 0..1 + hand.random.below(4) {
        let at = match shape {
            0 if from_the_origin => DVec2::ZERO,
            _ => DVec2::new(
                shape as f64 * 70.0 + hand.between(5.0, 15.0),
                hand.between(12.0, 40.0),
            ),
        };
        let lean = *hand.random.pick(&LEANS);
        match hand.random.below(4) {
            0 => hand.rectangle(at, lean),
            1 => hand.steps(at, lean),
            // Its centre is a point of its own, never the origin.
            2 => hand.slot(at + DVec2::new(0.0, 1.0), lean),
            _ => hand.circle(at + DVec2::new(0.0, 1.0)),
        }
    }
    let sides = hand.sides.clone();
    if sides.len() > 1 && hand.random.chance(0.5) {
        let (first, second) = (sides[0], sides[sides.len() - 1]);
        let tie = match hand.random.chance(0.5) {
            true => Constraint::Parallel { first, second },
            false => Constraint::Equal { first, second },
        };
        hand.sketch.add_constraint(tie);
        hand.sketch.resolve_keeping_places(SCALE);
    }
    // Two lengths of one rectangle that cannot both be.
    if sides.len() > 3 && hand.random.chance(0.15) {
        let long = hand.length(sides[0]);
        for (side, long) in [(sides[0], long), (sides[2], long * 1.3)] {
            (hand.sketch).set_dimension(DimensionTarget::Length(side), long, false);
        }
        hand.sketch.resolve_keeping_places(SCALE);
    }
    hand
}

/// The freedoms left, `s` where a point is settled and `-` where it is not, and
/// whether each length not given would say nothing new.
fn verdicts(hand: &Hand) -> String {
    let sketch = &hand.sketch;
    let settled: String = (sketch.settled_points(SCALE).iter())
        .map(|settled| if *settled { 's' } else { '-' })
        .collect();
    let redundant: String = (hand.sides.iter().take(4))
        .map(
            |side| match sketch.would_be_redundant(DimensionTarget::Length(*side), SCALE) {
                true => 'r',
                false => '-',
            },
        )
        .collect();
    let left = sketch.freedom(SCALE).degrees_of_freedom;
    format!("{left}/{settled}/{redundant}")
}

/// What a drawing gives: the words of its line in `BEFORE`, then its places.
fn given(seed: u64) -> (Vec<String>, Vec<f64>) {
    let mut hand = drawn(seed);
    let at_first = verdicts(&hand);
    let mut landings = Vec::new();
    if let Some(dimension) = hand.sketch.dimensions().first().cloned() {
        let factor = hand.between(0.7, 1.4);
        hand.sketch
            .set_dimension(dimension.target, dimension.value * factor, false);
        landings.push(hand.sketch.land_value(dimension.target, SCALE));
    }
    let point = PointId(1 + hand.random.below(hand.sketch.points().len() - 1));
    let step = DVec2::new(hand.between(-3.0, 3.0), hand.between(-3.0, 3.0));
    let pull = hand.sketch.pull(point, SCALE);
    let from = hand.sketch.point(point);
    let pressed = hand.sketch.clone();
    for frame in 1..=3 {
        hand.sketch = pressed.clone();
        landings.push(
            hand.sketch
                .settle_pulled(&pull, from + step * frame as f64, SCALE),
        );
    }
    let landings: String = (landings.iter())
        .map(|landing| format!("{landing:?}").remove(0))
        .collect();
    let places = (hand.sketch.points()[1..].iter())
        .flat_map(|point| point.to_array())
        .chain(hand.sketch.circles().iter().map(|circle| circle.radius))
        .collect();
    (vec![landings, at_first, verdicts(&hand)], places)
}

#[test]
fn random_sketches_and_their_drags_give_what_they_gave() {
    let mut otherwise = Vec::new();
    for line in BEFORE.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        let (said, places) = given(words[0].parse().expect("a seed"));
        if said != words[1..4] {
            otherwise.push(format!(
                "seed {}: {said:?} for {:?}",
                words[0],
                &words[1..4]
            ));
            continue;
        }
        let before: Vec<f64> = (words[4..].iter())
            .map(|place| place.parse().expect("a place"))
            .collect();
        assert_eq!(before.len(), places.len(), "seed {}", words[0]);
        let far = (before.iter().zip(&places))
            .map(|(was, is)| (was - is).abs())
            .fold(0.0, f64::max);
        if far > SAME_PLACE {
            otherwise.push(format!("seed {}: a place is {far:.3e} off", words[0]));
        }
    }
    let read = BEFORE.lines().count();
    assert!(read == 100, "{read} drawings are held");
    assert!(otherwise.is_empty(), "of {read}:\n{}", otherwise.join("\n"));
}
