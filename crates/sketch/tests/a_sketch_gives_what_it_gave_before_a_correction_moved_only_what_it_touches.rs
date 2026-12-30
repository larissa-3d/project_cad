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
    CircleId, Constraint, DimensionTarget, LaidFrom, PointId, SegmentId, Sketch, WorkPlane,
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

fn drawn(seed: u64) -> Hand {
    let mut hand = Hand {
        random: Random::seeded(seed),
        sketch: Sketch::new(WorkPlane::XY),
        retyped: Vec::new(),
        dragged: Sketch::ORIGIN,
    };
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
fn given(seed: u64) -> (Vec<String>, Vec<f64>) {
    let mut hand = drawn(seed);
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
    let settled: String = (sketch.settled_points(SCALE).iter())
        .map(|settled| if *settled { 's' } else { '-' })
        .collect();
    let left = sketch.freedom(SCALE).degrees_of_freedom;
    let places = (sketch.points()[1..].iter())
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
        let (said, places) = given(seed);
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
