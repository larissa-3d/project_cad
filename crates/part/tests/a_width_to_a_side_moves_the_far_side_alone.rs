//! The width of an outline, set from a corner to the side across, retyped: the
//! far side goes and nothing else does, though a step between the two is
//! typed.
//!
//! Found by the second review of #1434, whose cure had the side nearest the
//! origin go instead, and the outline cross itself — on a stepped profile,
//! `the_width_of_a_stepped_profile_moves_its_far_side_alone`, and on outlines
//! drawn at random,
//! `the_width_of_an_outline_drawn_at_random_moves_its_far_side_alone` — and the
//! same on a plate a free trait stands on,
//! `the_height_of_a_plate_a_trait_stands_on_moves_its_top`. All of them landed
//! so before #1434, and land so between two points.

use glam::DVec2;
use larissa_part::history::{Operation, PointRef};
use larissa_part::{DimensionOutcome, Outcome, PartDocument, shapes};
use larissa_sketch::{
    Constraint, DimensionTarget, Element, LengthOutcome, PointId, SegmentId, Sketch, SketchAxis,
    Support, WorkPlane,
};
use larissa_solid::soundness::Random;

/// A micrometre: the solver stops at a thousandth of a percent of the
/// drawing's size, far inside that.
const SETTLED: f64 = 1e-3;
const LANDED: Option<Outcome> = Some(Outcome::Dimension(DimensionOutcome::Geometry(
    LengthOutcome::Exact,
)));

fn blank() -> PartDocument {
    let date = "2026-01-02T09:00:00Z".parse().expect("a date");
    let mut document = PartDocument::new("Outline", date);
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document
}

fn typed(document: &mut PartDocument, target: DimensionTarget, value: f64) -> Option<Outcome> {
    document.apply(Operation::SetDimension {
        sketch: 0,
        target,
        value: value.into(),
        placement: None,
    })
}

/// How the step of an outline is kept where it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Typed,
    Fixed,
}

/// A closed outline of level and upright sides, each held so: corner `n` is
/// point `n + 1`, and side `n` runs from corner `n` to the next.
struct Outline {
    corners: Vec<DVec2>,
    /// The corner the width is measured from, on the far side.
    from: usize,
    /// The side it is measured to, nearest the origin.
    near: usize,
    /// The far side.
    far: usize,
    /// The corner kept where it is drawn, on a side between the two.
    step: usize,
    /// The way across, from the near side to the far one.
    axis: SketchAxis,
}

impl Outline {
    fn width(&self) -> DimensionTarget {
        DimensionTarget::PointToSegment {
            point: PointId(self.from + 1),
            segment: SegmentId(self.near),
        }
    }

    /// From the near side to a corner, on the side the far one is.
    fn out(&self, corner: usize) -> f64 {
        let way = self.axis.direction();
        let near = self.corners[self.near].dot(way);
        let side = (self.corners[self.from].dot(way) - near).signum();
        (self.corners[corner].dot(way) - near) * side
    }

    /// The outline drawn, its step kept and `width` typed as it stands.
    fn drawn(&self, step: Step, width: DimensionTarget) -> PartDocument {
        let mut document = blank();
        let count = self.corners.len();
        for side in 0..count {
            let end = |corner: usize| match corner < document.sketches()[0].points().len() - 1 {
                true => PointRef::Existing(PointId(corner + 1)),
                false => PointRef::New(self.corners[corner]),
            };
            let (start, end) = (end(side), end((side + 1) % count));
            document.apply(Operation::AddSegment {
                sketch: 0,
                start,
                end,
                construction: false,
            });
            let way = self.corners[(side + 1) % count] - self.corners[side];
            let axis = match way.x.abs() > way.y.abs() {
                true => SketchAxis::U,
                false => SketchAxis::V,
            };
            let refused = document.apply(Operation::Constrain {
                sketch: 0,
                constraint: Constraint::AxisParallel {
                    segment: SegmentId(side),
                    axis,
                },
            });
            assert_eq!(refused, None, "side {side} is held along {axis:?}");
        }
        let corner = PointId(self.step + 1);
        let answer = match step {
            Step::Typed => {
                let from = self.corners[self.step].dot(self.axis.direction()).abs();
                typed(
                    &mut document,
                    DimensionTarget::Projected {
                        from: Sketch::ORIGIN,
                        to: corner,
                        axis: self.axis,
                    },
                    from,
                )
            }
            Step::Fixed => document.apply(Operation::Constrain {
                sketch: 0,
                constraint: Constraint::Fixed {
                    element: Element::Point(corner),
                },
            }),
        };
        assert_eq!(
            answer.is_some(),
            step == Step::Typed,
            "{step:?}: {answer:?}"
        );
        assert!(typed(&mut document, width, self.out(self.from)).is_some());
        for (corner, drawn) in self.corners.iter().enumerate() {
            let at = document.sketches()[0].point(PointId(corner + 1));
            assert!(at.distance(*drawn) < SETTLED, "drawn at {at} for {drawn}");
        }
        document
    }

    /// The corners once the width is `value`, the far side alone moved.
    fn at_width(&self, value: f64) -> Vec<DVec2> {
        let count = self.corners.len();
        let across = self.corners[self.from] - self.corners[self.near];
        let way = self.axis.direction();
        let way = way * across.dot(way).signum();
        let shift = way * (value - self.out(self.from));
        (self.corners.iter().enumerate())
            .map(
                |(corner, at)| match corner == self.far || corner == (self.far + 1) % count {
                    true => *at + shift,
                    false => *at,
                },
            )
            .collect()
    }

    /// What is wrong once the width is retyped `value`, then typed back.
    fn wrong_at(
        &self,
        document: &PartDocument,
        target: DimensionTarget,
        value: f64,
    ) -> Vec<String> {
        let mut changed = document.clone();
        let mut wrong = Vec::new();
        for (what, value) in [("", value), (", typed back", self.out(self.from))] {
            let answer = typed(&mut changed, target, value);
            if answer != LANDED {
                wrong.push(format!("{what} {answer:?}"));
                break;
            }
            let landed: Vec<DVec2> = (0..self.corners.len())
                .map(|corner| changed.sketches()[0].point(PointId(corner + 1)))
                .collect();
            let expected = self.at_width(value);
            for (corner, (at, expected)) in landed.iter().zip(&expected).enumerate() {
                if at.distance(*expected) > SETTLED {
                    wrong.push(format!(
                        "{what} corner {corner} is at {at:.3} for {expected:.3}"
                    ));
                }
            }
        }
        wrong
    }
}

/// The profile of the review: how far across its near side, its step and its
/// far side stand.
fn stepped(places: [f64; 3]) -> Outline {
    let [near, step, far] = places;
    Outline {
        corners: [
            (near, 55.0),
            (far, 55.0),
            (far, 42.0),
            (step, 42.0),
            (step, 24.0),
            (near, 24.0),
        ]
        .map(DVec2::from)
        .to_vec(),
        from: 1,
        near: 5,
        far: 1,
        step: 3,
        axis: SketchAxis::U,
    }
}

#[test]
fn the_width_of_a_stepped_profile_moves_its_far_side_alone() {
    let mut complaints = Vec::new();
    for (name, astride, outline) in [
        ("the profile", false, stepped([10.0, 28.0, 55.0])),
        ("mirrored", false, stepped([-10.0, -28.0, -55.0])),
        (
            "mirrored, astride the axis",
            true,
            stepped([10.0, -8.0, -35.0]),
        ),
    ] {
        for step in [Step::Typed, Step::Fixed] {
            let document = outline.drawn(step, outline.width());
            let between = DimensionTarget::Distance {
                from: PointId(1),
                to: PointId(2),
            };
            let two_points = outline.drawn(step, between);
            for value in [40.0, 30.0, 25.0, 15.0, 60.0] {
                // Between two points a step typed 8 from the origin, whichever
                // way, comes out on its other side: not asked of them there.
                assert!(
                    astride || outline.wrong_at(&two_points, between, value).is_empty(),
                    "{name}, step {step:?}, {value}: it lands so between two points"
                );
                let wrong = outline.wrong_at(&document, outline.width(), value);
                complaints.extend(
                    wrong
                        .iter()
                        .map(|wrong| format!("{name}, step {step:?}, {value}:{wrong}")),
                );
            }
        }
    }
    assert!(complaints.is_empty(), "{}", complaints.join("\n"));
}

/// An outline of two to four columns side by side, each its own height, the
/// near side the first one's, laid towards any quarter and along either axis.
fn at_random(random: &mut Random) -> Outline {
    let mut across = vec![random.between(8.0, 30.0)];
    let foot = random.between(8.0, 30.0);
    let mut tops = Vec::new();
    for column in 0..2 + random.below(3) {
        across.push(across[column] + random.between(5.0, 25.0));
        let high = random.between(10.0, 22.0);
        tops.push(foot + if column % 2 == 0 { high } else { high + 15.0 });
    }
    let columns = tops.len();
    let mut corners = vec![
        DVec2::new(across[0], foot),
        DVec2::new(across[columns], foot),
    ];
    for column in (0..columns).rev() {
        corners.push(DVec2::new(across[column + 1], tops[column]));
        corners.push(DVec2::new(across[column], tops[column]));
    }
    let quarter = [0, 1].map(|_| if random.chance(0.5) { 1.0 } else { -1.0 });
    let turned = random.chance(0.5);
    for corner in &mut corners {
        *corner *= DVec2::from(quarter);
        if turned {
            *corner = DVec2::new(corner.y, corner.x);
        }
    }
    let axis = if turned { SketchAxis::V } else { SketchAxis::U };
    Outline {
        near: corners.len() - 1,
        corners,
        from: 1 + random.below(2),
        far: 1,
        step: 3 + 2 * random.below(columns - 1),
        axis,
    }
}

/// The far side goes anywhere past the last step, where no side has to be
/// reversed for the near one to stay.
#[test]
fn the_width_of_an_outline_drawn_at_random_moves_its_far_side_alone() {
    const DRAWN: u64 = 150;
    let mut complaints = Vec::new();
    for seed in 0..DRAWN {
        let mut random = Random::seeded(seed);
        let outline = at_random(&mut random);
        let step = match random.chance(0.7) {
            true => Step::Typed,
            false => Step::Fixed,
        };
        let document = outline.drawn(step, outline.width());
        let last = outline.out(3);
        let wide = outline.out(outline.from);
        for value in [
            random.between(last + 1.0, wide),
            random.between(wide, 2.0 * wide),
        ] {
            let wrong = outline.wrong_at(&document, outline.width(), value);
            if let Some(first) = wrong.first() {
                complaints.push(format!(
                    "seed {seed}, step {step:?}, {wide:.3} to {value:.3}:{first}, and {} more",
                    wrong.len() - 1
                ));
            }
        }
    }
    assert!(
        complaints.is_empty(),
        "{} of {}:\n{}",
        complaints.len(),
        2 * DRAWN,
        complaints.join("\n")
    );
}

/// Not asked: that its right side stay where it is, no width being typed. It
/// drifted before #1434.
#[test]
fn the_height_of_a_plate_a_trait_stands_on_moves_its_top() {
    const TOP: SegmentId = SegmentId(2);
    let mut document = blank();
    let corners = [(10.0, 10.0), (70.0, 50.0)].map(DVec2::from);
    let [corner, opposite] = corners.map(PointRef::New);
    for operation in shapes::rectangle(&document.sketches()[0], 0, corner, opposite, false) {
        document.apply(operation);
    }
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::Held {
            at: DVec2::new(40.0, 50.0),
            on: vec![Support::Segment(TOP)],
        },
        end: PointRef::New(DVec2::new(45.0, 70.0)),
        construction: false,
    });
    let bottom = document.sketches()[0].segments()[0];
    let top = document.sketches()[0].segments()[TOP.0];
    let mut complaints = Vec::new();
    for point in [top.start, top.end] {
        let height = DimensionTarget::PointToSegment {
            point,
            segment: SegmentId(0),
        };
        let mut set = document.clone();
        assert!(typed(&mut set, height, 40.0).is_some());
        for value in [10.0, 30.0, 60.0] {
            let mut changed = set.clone();
            for value in [value, 40.0] {
                let answer = typed(&mut changed, height, value);
                let sketch = &changed.sketches()[0];
                let nearest = sketch.point(bottom.start);
                let levels = [bottom.start, bottom.end, top.start, top.end]
                    .map(|corner| sketch.point(corner).y);
                let high = 10.0 + value;
                let off = (levels.iter().zip([10.0, 10.0, high, high]))
                    .any(|(level, expected)| (level - expected).abs() > SETTLED);
                if answer != LANDED || off || nearest.distance(corners[0]) > SETTLED {
                    complaints.push(format!(
                        "from {point:?}, {value}: {answer:?}, its corner at {nearest:.3}, the \
                         bottom's ends and the top's at {levels:.3?} high"
                    ));
                }
            }
        }
    }
    assert!(complaints.is_empty(), "{}", complaints.join("\n"));
}
