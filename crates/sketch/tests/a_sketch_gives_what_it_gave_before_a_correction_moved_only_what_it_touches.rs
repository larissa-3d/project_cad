//! What a sketch gives where the solver's corrections creep or carry whole
//! shapes, held to what it gave before #1473: where its points land, how large
//! its circles are, which points are settled and how many freedoms are left.
//!
//! It goes with `a_sketch_gives_what_it_gave_before_its_rows_were_read_by_column.rs`,
//! whose drawings are small and mostly apart. Here each seed is one of six: a
//! long outline of steps with every side sized; a slot whose end is dragged,
//! among sized rectangles; closed shapes hanging from a trait, carried whole
//! when it is resized or dragged; circles held to traits, to points and to each
//! other's size; an ellipse brushed by a trait and holding a point; three
//! shapes hinged one on the next by two angles, retyped together. One value is
//! retyped, and one point dragged over a few frames.
//!
//! Places are compared within a tolerance, for two machines do not round a sine
//! the same way; a drawing that throws the last bits further is left out. That
//! the results are the same to the bit is checked on one machine, by the
//! campaigns of `docs/agents/sketch/campaigns.md`.

#[allow(dead_code, unused_imports)]
mod random_sketches;

use glam::DVec2;
use larissa_sketch::{
    CircleId, Constraint, DimensionTarget, Element, LaidFrom, PointId, SegmentId, Sketch,
    SolveOutcome, WorkPlane,
};
use random_sketches::Random;

const SCALE: f64 = 1.0;
/// A nanometre; the places are written to a hundredth of it.
const SAME_PLACE: f64 = 1e-6;
/// A line a drawing: the seed; how the value and each frame landed; the
/// freedoms left and whether each point is settled, once dragged; then the
/// places of its points, but for the origin, and the radii.
const BEFORE: &str = include_str!("fixtures/sketches_settled_before_1473.txt");

struct Hand {
    random: Random,
    sketch: Sketch,
    /// The values retyped, then the point dragged.
    retyped: Vec<DimensionTarget>,
    dragged: PointId,
}

impl Hand {
    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.random.unit()
    }

    fn point(&mut self, x: f64, y: f64) -> PointId {
        self.sketch.add_point(DVec2::new(x, y))
    }

    fn sized(&mut self, side: SegmentId) -> DimensionTarget {
        let (start, end) = self.sketch.endpoints(side);
        let target = DimensionTarget::Length(side);
        (self.sketch).set_dimension(target, start.distance(end), false);
        target
    }

    fn joined(&mut self, points: &[PointId]) -> Vec<SegmentId> {
        (points.windows(2))
            .map(|ends| self.sketch.add_segment(ends[0], ends[1]))
            .collect()
    }

    fn squared(&mut self, sides: &[SegmentId]) {
        for corner in sides.windows(2) {
            self.sketch.add_constraint(Constraint::Perpendicular {
                first: corner[0],
                second: corner[1],
            });
        }
    }

    /// Steps run from the origin, every corner square and every side sized.
    fn steps(&mut self) {
        let count = 6 + self.random.below(8);
        let mut points = vec![Sketch::ORIGIN];
        let mut here = DVec2::ZERO;
        for _ in 0..count {
            here.x += self.between(5.0, 15.0);
            points.push(self.point(here.x, here.y));
            here.y += self.between(4.0, 12.0);
            points.push(self.point(here.x, here.y));
        }
        let sides = self.joined(&points);
        self.squared(&sides);
        let sizes: Vec<DimensionTarget> = sides.iter().map(|side| self.sized(*side)).collect();
        self.retyped = vec![*self.random.pick(&sizes)];
        self.dragged = points[points.len() - 1];
    }

    fn slot(&mut self) {
        for index in 0..self.random.below(4) {
            let at = 90.0 + index as f64 * 40.0;
            let (wide, high) = (self.between(10.0, 30.0), self.between(8.0, 30.0));
            let corners = [
                self.point(at, 5.0),
                self.point(at + wide, 5.0),
                self.point(at + wide, 5.0 + high),
                self.point(at, 5.0 + high),
            ];
            let sides = self.joined(&[corners[0], corners[1], corners[2], corners[3], corners[0]]);
            self.squared(&sides);
            self.sized(sides[0]);
        }
        let (long, half) = (self.between(15.0, 40.0), self.between(3.0, 8.0));
        let low = [self.point(20.0, 20.0), self.point(20.0 + long, 20.0)];
        let up = 20.0 + 2.0 * half;
        let high = [self.point(20.0 + long, up), self.point(20.0, up)];
        let middles = [
            self.point(20.0 + long, 20.0 + half),
            self.point(20.0, 20.0 + half),
        ];
        let sides = [low, high].map(|[start, end]| self.sketch.add_segment(start, end));
        let arcs = [(middles[0], low[1], high[0]), (middles[1], high[1], low[0])]
            .map(|(centre, start, end)| self.sketch.add_arc(centre, start, end));
        for arc in arcs {
            for segment in sides {
                self.sketch.add_constraint(Constraint::ArcTangent {
                    arc,
                    segment,
                    at: None,
                    from: LaidFrom::Curve,
                });
            }
        }
        let reach = DimensionTarget::ArcRadius(arcs[0]);
        self.sketch.set_dimension(reach, half, false);
        self.retyped = vec![reach];
        self.dragged = low[1];
    }

    /// A closed shape hanging from a point by one of its own.
    fn hung(&mut self, from: PointId, lean: DVec2) -> PointId {
        let at = self.sketch.point(from);
        let mut corners = vec![from];
        for along in [[12.0, 3.0], [15.0, 14.0], [4.0, 11.0]] {
            let along = DVec2::from(along) * self.between(0.8, 1.2);
            let place = at + lean.rotate(along);
            corners.push(self.point(place.x, place.y));
        }
        let far = corners[2];
        corners.push(from);
        self.joined(&corners);
        far
    }

    /// A trait with shapes hanging from both ends, one from another.
    fn carried(&mut self) {
        let (long, rise) = (self.between(30.0, 50.0), self.between(-8.0, 8.0));
        let ends = [self.point(20.0, 20.0), self.point(20.0 + long, 20.0 + rise)];
        let bar = self.joined(&ends)[0];
        let far = self.hung(ends[1], DVec2::new(0.8, 0.6));
        let further = self.hung(far, DVec2::new(0.96, -0.28));
        self.hung(ends[0], DVec2::new(-0.6, 0.8));
        if self.random.chance(0.5) {
            let tie = self.joined(&[ends[0], Sketch::ORIGIN])[0];
            self.sized(tie);
        }
        self.retyped = vec![self.sized(bar)];
        self.dragged = *self.random.pick(&[ends[1], far, further]);
    }

    /// Three elbows run end to end, the corners between them told their angle:
    /// each is a block, and turning the first carries the last, which its row
    /// says nothing of.
    fn hinged(&mut self) {
        let mut points = vec![Sketch::ORIGIN];
        let mut here = DVec2::ZERO;
        for way in [0.1, 0.9, -0.4, 0.5, 1.3, 0.2, -0.6] {
            let way = way + self.between(-0.1, 0.1);
            here += DVec2::from_angle(way) * self.between(12.0, 20.0);
            points.push(self.point(here.x, here.y));
        }
        let sides = self.joined(&points);
        for corner in [2, 5] {
            let target = DimensionTarget::corner(sides[corner - 1], sides[corner]);
            let ends = [corner - 1, corner + 1].map(|end| self.sketch.point(points[end]));
            let at = self.sketch.point(points[corner]);
            let angle = (ends[0] - at).angle_to(ends[1] - at).abs().to_degrees();
            self.sketch.set_dimension(target, angle, false);
            self.retyped.push(target);
        }
        self.dragged = points[4];
    }

    fn circles(&mut self) {
        let ends = [self.point(10.0, 10.0), self.point(70.0, 16.0)];
        let under = self.joined(&ends)[0];
        self.hung(ends[1], DVec2::new(0.8, 0.6));
        let radius = self.between(5.0, 9.0);
        let first = self.point(30.0, 13.0 + radius);
        let second = self.point(self.sketch.point(first).x + 22.0, 40.0);
        let [first, second] =
            [(first, radius), (second, radius + 1.0)].map(|(at, r)| self.sketch.add_circle(at, r));
        self.sketch.add_constraint(Constraint::Tangent {
            circle: first,
            segment: under,
            at: None,
            from: LaidFrom::Curve,
        });
        self.sketch
            .add_constraint(Constraint::EqualRadius { first, second });
        let rim = self.point(52.0 + radius + 1.0, 40.0);
        let away = self.point(75.0, 60.0);
        self.joined(&[rim, away]);
        self.sketch.add_constraint(Constraint::OnCircle {
            point: rim,
            circle: second,
            from: LaidFrom::Curve,
        });
        self.sketch.resolve(SCALE);
        let sized: CircleId = *self.random.pick(&[first, second]);
        let target = DimensionTarget::Radius(sized);
        let reach = self.sketch.circles()[sized.0].radius;
        self.sketch.set_dimension(target, reach, false);
        self.retyped = vec![target];
        self.dragged = *self.random.pick(&[rim, ends[1], away]);
    }

    fn ellipse(&mut self) {
        let (wide, high) = (self.between(18.0, 28.0), self.between(9.0, 15.0));
        let at = DVec2::new(50.0, 40.0);
        let centre = self.point(at.x, at.y);
        let [west, east] = [-wide, wide].map(|along| self.point(at.x + along, at.y));
        let [south, north] = [-high, high].map(|up| self.point(at.x, at.y + up));
        let ellipse = (self.sketch).add_ellipse(centre, [west, east], [south, north]);
        let ends = [self.point(15.0, 36.0 - high), self.point(90.0, 41.0 - high)];
        let under = self.joined(&ends)[0];
        self.sketch.add_ellipse_tangency(ellipse, under);
        self.hung(ends[1], DVec2::new(0.8, 0.6));
        let slant = DVec2::new(0.6 * wide, 0.8 * high);
        let rim = self.point(at.x + slant.x, at.y + slant.y);
        let away = self.point(at.x + 40.0, at.y + 30.0);
        self.joined(&[rim, away]);
        self.sketch.add_constraint(Constraint::OnEllipse {
            point: rim,
            ellipse,
            from: LaidFrom::Curve,
        });
        self.sketch.resolve(SCALE);
        let half = DimensionTarget::Distance {
            from: centre,
            to: east,
        };
        self.sketch.set_dimension(half, wide, false);
        self.retyped = vec![half];
        self.dragged = *self.random.pick(&[centre, north, ends[1], rim]);
    }
}

/// The drawing of that seed, laid after so many points nothing speaks of.
fn drawn(seed: u64, loose: usize) -> Hand {
    let mut hand = Hand {
        random: Random::seeded(seed),
        sketch: Sketch::new(WorkPlane::XY),
        retyped: Vec::new(),
        dragged: Sketch::ORIGIN,
    };
    for rank in 0..loose {
        hand.point(11.0 + 2.0 * rank as f64, -7.0);
    }
    match seed % 6 {
        0 => hand.steps(),
        1 => hand.slot(),
        2 => hand.carried(),
        3 => hand.circles(),
        4 => hand.ellipse(),
        _ => hand.hinged(),
    }
    hand
}

/// What a drawing gives: the words of its line in `BEFORE`, then its places.
fn given(hand: Hand) -> (Vec<String>, Vec<f64>) {
    given_past(hand, 0)
}

/// The same, the points laid before the drawing left out of what is said.
fn given_past(mut hand: Hand, loose: usize) -> (Vec<String>, Vec<f64>) {
    let mut landings = Vec::new();
    let factor = hand.between(0.8, 1.35);
    for target in hand.retyped.clone() {
        let value = (hand.sketch.dimensions().iter())
            .find(|dimension| dimension.target == target)
            .expect("a value to retype")
            .value;
        hand.sketch.set_dimension(target, value * factor, false);
    }
    landings.push(hand.sketch.land_value(hand.retyped[0], SCALE));
    let step = DVec2::new(hand.between(-1.5, 1.5), hand.between(-1.5, 1.5));
    let pull = hand.sketch.pull(hand.dragged, SCALE);
    let from = hand.sketch.point(hand.dragged);
    let pressed = hand.sketch.clone();
    for frame in 1..=2 {
        hand.sketch = pressed.clone();
        let there = from + step * f64::from(frame);
        landings.push(hand.sketch.settle_pulled(&pull, there, SCALE));
    }
    let sketch = &hand.sketch;
    let landings: String = (landings.iter())
        .map(|landing| format!("{landing:?}").remove(0))
        .collect();
    let settled: String = (sketch.settled_points(SCALE).iter().enumerate())
        .filter(|(rank, _)| *rank == 0 || *rank > loose)
        .map(|(_, settled)| if *settled { 's' } else { '-' })
        .collect();
    let left = sketch.freedom(SCALE).degrees_of_freedom - 2 * loose;
    let places = (sketch.points()[1 + loose..].iter())
        .flat_map(|point| point.to_array())
        .chain(sketch.circles().iter().map(|circle| circle.radius))
        .collect();
    (vec![landings, format!("{left}/{settled}")], places)
}

#[test]
fn creeping_and_carrying_corrections_land_where_they_did() {
    let mut otherwise = Vec::new();
    let mut kinds = [0; 6];
    for line in BEFORE.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        let seed: u64 = words[0].parse().expect("a seed");
        kinds[(seed % 6) as usize] += 1;
        let (said, places) = given(drawn(seed, 0));
        if said != words[1..3] {
            otherwise.push(format!("seed {seed}: {said:?} for {:?}", &words[1..3]));
            continue;
        }
        let before: Vec<f64> = (words[3..].iter())
            .map(|place| place.parse().expect("a place"))
            .collect();
        assert_eq!(before.len(), places.len(), "seed {seed}");
        let far = (before.iter().zip(&places))
            .map(|(was, is)| (was - is).abs())
            .fold(0.0, f64::max);
        if far > SAME_PLACE {
            otherwise.push(format!("seed {seed}: a place is {far:.3e} off"));
        }
    }
    assert_eq!(
        kinds,
        [8, 12, 12, 12, 12, 12],
        "the drawings held, of each kind"
    );
    assert!(otherwise.is_empty(), "{}", otherwise.join("\n"));
}

/// A row keeps its first 64 points one way and those past them another. How many
/// points are laid before a drawing, which nothing speaks of: a few less than
/// 64, so that its shapes lie across; as many; and twice as many, for the
/// seats to come round again.
const LOOSE: [usize; 4] = [54, 60, 64, 128];

/// How far a drawing with loose points before it lands from the same without.
fn told_apart(seed: u64, prepare: impl Fn(&mut Hand)) -> Vec<String> {
    let past = |loose: usize| {
        let mut hand = drawn(seed, loose);
        prepare(&mut hand);
        given_past(hand, loose)
    };
    let (said, places) = past(0);
    let mut otherwise = Vec::new();
    for loose in LOOSE {
        let (said_past, places_past) = past(loose);
        let far = (places.iter().zip(&places_past))
            .map(|(was, is)| (was - is).abs())
            .fold(0.0, f64::max);
        if said != said_past || far > SAME_PLACE {
            otherwise.push(format!(
                "seed {seed} past {loose} points: {said_past:?} for {said:?}, a place {far:.3e} off"
            ));
        }
    }
    otherwise
}

fn seeds() -> impl Iterator<Item = u64> {
    (BEFORE.lines()).map(|line| {
        line.split(' ')
            .next()
            .unwrap_or_default()
            .parse()
            .expect("a seed")
    })
}

/// Circles are among them, whose sizes come after every point.
#[test]
fn a_drawing_lands_the_same_whatever_the_rank_of_its_points() {
    let otherwise: Vec<String> = seeds().flat_map(|seed| told_apart(seed, |_| {})).collect();
    assert!(otherwise.is_empty(), "{}", otherwise.join("\n"));
}

/// With one point of the drawing fixed, which its rows speak of and may not
/// move.
#[test]
fn a_fixed_point_is_left_alone_whatever_its_rank() {
    let mut otherwise = Vec::new();
    for seed in seeds() {
        otherwise.extend(told_apart(seed, |hand| {
            let last = hand.sketch.points().len() - 1;
            let fixed = (0..=last)
                .rev()
                .map(PointId)
                .find(|point| *point != hand.dragged);
            hand.sketch.add_constraint(Constraint::Fixed {
                element: Element::Point(fixed.expect("another point")),
            });
        }));
    }
    assert!(otherwise.is_empty(), "{}", otherwise.join("\n"));
}

/// Three elbows run end to end, both corners between them opened at once. The
/// first corner's row speaks of the first two elbows, and the third goes along
/// because it hinges on the second. Left behind, it holds its values as well,
/// and lies elsewhere: the places are the ones it had before #1473.
#[test]
fn an_elbow_hinged_on_a_carried_one_goes_along() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let mut points = vec![Sketch::ORIGIN];
    points.extend(ELBOWS.map(|place| sketch.add_point(DVec2::from(place))));
    let sides: Vec<SegmentId> = (points.windows(2))
        .map(|ends| sketch.add_segment(ends[0], ends[1]))
        .collect();
    for (corner, opened) in [(2, 1.2), (5, 0.8)] {
        let [before, at, after] = [corner - 1, corner, corner + 1].map(|r| sketch.point(points[r]));
        let angle = (before - at).angle_to(after - at).abs().to_degrees();
        let target = DimensionTarget::corner(sides[corner - 1], sides[corner]);
        sketch.set_dimension(target, angle * opened, false);
    }
    assert_eq!(sketch.solve(SCALE), SolveOutcome::Solved);
    let far = (sketch.points()[1..].iter().zip(OPENED))
        .map(|(is, was)| is.distance(DVec2::from(was)))
        .fold(0.0, f64::max);
    assert!(
        far <= SAME_PLACE,
        "{far:.3e} off: {:?}",
        &sketch.points()[1..]
    );
}

const ELBOWS: [[f64; 2]; 7] = [
    [15.0, 2.0],
    [25.0, 14.0],
    [40.0, 9.0],
    [54.0, 16.0],
    [58.0, 31.0],
    [73.0, 34.0],
    [85.0, 25.0],
];

const OPENED: [[f64; 2]; 7] = [
    [15.000000000, 2.000000000],
    [25.000000000, 14.000000000],
    [40.775906292, 15.058669297],
    [51.077972187, 26.842872210],
    [49.093921899, 42.239740217],
    [64.142757610, 44.984288221],
    [75.988012192, 35.781574280],
];
