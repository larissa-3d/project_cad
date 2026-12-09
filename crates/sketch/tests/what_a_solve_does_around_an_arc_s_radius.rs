//! What a solve does today around the size of an arc or a circle, pinned
//! before #1167 gives the solver a hold on an arc's radius: `solver.rs` has no
//! net of its own, and these drawings are the ones such a change could move.
//!
//! The places are those the solver reached on the day they were written. A
//! solve that holds nobody's size must reach them still; a tangency that holds
//! a circle's must keep landing where it did.

use glam::DVec2;
use larissa_sketch::{
    ArcId, Constraint, DimensionTarget, Element, LaidFrom, LengthOutcome, Rule, RuleIntent,
    RulePick, SegmentId, Sketch, SolveOutcome, WorkPlane, rule_intent,
};

/// Far under the drawing's tolerance on these hundred-unit drawings, and far
/// over what two runs of the same deterministic solve tell apart.
const SAME_PLACE: f64 = 1e-6;

fn an_arc(end: DVec2) -> (Sketch, ArcId) {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let centre = sketch.add_point(DVec2::new(20.0, 15.0));
    let start = sketch.add_point(DVec2::new(45.0, 15.0));
    let end = sketch.add_point(end);
    let arc = sketch.add_arc(centre, start, end);
    (sketch, arc)
}

fn a_trait(sketch: &mut Sketch, from: DVec2, to: DVec2) -> SegmentId {
    let from = sketch.add_point(from);
    let to = sketch.add_point(to);
    sketch.add_segment(from, to)
}

fn tangency(sketch: &Sketch, first: Element, second: Element) -> Constraint {
    match rule_intent(
        Rule::Tangent,
        &[RulePick::Element(first), RulePick::Element(second)],
        sketch,
    ) {
        Some(RuleIntent::Constrain(rule)) => rule,
        other => panic!("the tool offers no tangency for {first:?} and {second:?}: {other:?}"),
    }
}

fn stands_at(sketch: &Sketch, places: &[(f64, f64)]) {
    let now: Vec<DVec2> = sketch.points().to_vec();
    assert_eq!(now.len(), places.len(), "the drawing has {now:?}");
    for (index, (at, was)) in now.iter().zip(places).enumerate() {
        assert!(
            at.distance(DVec2::new(was.0, was.1)) < SAME_PLACE,
            "point {index} stands at {at}, not {was:?}; the drawing is now {now:?}",
        );
    }
}

fn the_arc_s_ends_lie_at(sketch: &Sketch, arc: ArcId, radius: f64) {
    let arc = sketch.arcs()[arc.0];
    let centre = sketch.point(arc.center);
    for end in [arc.start, arc.end] {
        let reach = sketch.point(end).distance(centre);
        assert!(
            (reach - radius).abs() < SAME_PLACE,
            "an end of the arc lies {reach} from its centre, not {radius}",
        );
    }
}

fn keeps_a_tangency_to(sketch: &Sketch, segment: SegmentId) -> bool {
    sketch.constraints().iter().any(|held| {
        matches!(
            *held,
            Constraint::Tangent { segment: along, .. } | Constraint::ArcTangent { segment: along, .. }
                if along == segment
        )
    })
}

fn off_the_line(sketch: &Sketch, at: DVec2, segment: SegmentId) -> f64 {
    let (start, end) = sketch.endpoints(segment);
    (end - start).normalize().perp_dot(at - start).abs()
}

#[test]
fn an_arc_drawn_true_is_left_as_drawn() {
    let (mut sketch, arc) = an_arc(DVec2::new(20.0, 40.0));

    let outcome = sketch.solve(1.0);

    assert_eq!(outcome, SolveOutcome::Solved);
    stands_at(
        &sketch,
        &[(0.0, 0.0), (20.0, 15.0), (45.0, 15.0), (20.0, 40.0)],
    );
    the_arc_s_ends_lie_at(&sketch, arc, 25.0);
}

#[test]
fn an_arc_whose_end_is_drawn_off_its_radius_is_brought_round_with_its_centre_and_start_moving() {
    let (mut sketch, arc) = an_arc(DVec2::new(20.0, 45.0));

    let outcome = sketch.solve(1.0);

    assert_eq!(outcome, SolveOutcome::Solved);
    stands_at(
        &sketch,
        &[
            (0.0, 0.0),
            (19.849433241279, 14.887074930959),
            (47.192783220224, 11.700585965196),
            (23.035922207043, 42.230424909904),
        ],
    );
    the_arc_s_ends_lie_at(&sketch, arc, 27.528394431932);
}

#[test]
fn an_arc_whose_end_is_held_on_a_trait_meets_it_halfway_its_radius_growing() {
    let (mut sketch, arc) = an_arc(DVec2::new(20.0, 40.0));
    let segment = a_trait(&mut sketch, DVec2::new(0.0, 50.0), DVec2::new(60.0, 50.0));
    let end = sketch.arcs()[arc.0].end;
    sketch.add_constraint(Constraint::OnSegment {
        point: end,
        segment,
        from: LaidFrom::Nowhere,
    });

    let outcome = sketch.solve(1.0);

    assert_eq!(outcome, SolveOutcome::Solved);
    stands_at(
        &sketch,
        &[
            (0.0, 0.0),
            (18.809161027812, 16.143679994439),
            (47.506528166732, 12.972607007514),
            (21.866565431088, 44.853379799717),
            (1.959887539917, 44.853379799781),
            (61.959887539917, 44.853379799781),
        ],
    );
    the_arc_s_ends_lie_at(&sketch, arc, 28.872038109465);
    assert!(off_the_line(&sketch, sketch.point(end), segment) < SAME_PLACE);
}

#[test]
fn an_arc_given_a_radius_by_a_value_takes_it_its_centre_and_both_ends_moving() {
    let (mut sketch, arc) = an_arc(DVec2::new(20.0, 40.0));
    sketch.set_dimension(DimensionTarget::ArcRadius(arc), 30.0, false);

    let outcome = sketch.solve(1.0);

    assert_eq!(outcome, SolveOutcome::Solved);
    stands_at(
        &sketch,
        &[
            (0.0, 0.0),
            (17.178186243049, 12.883639682287),
            (47.013674168011, 16.021100483261),
            (19.372227020664, 42.803301863942),
        ],
    );
    the_arc_s_ends_lie_at(&sketch, arc, 30.0);
}

#[test]
fn a_tangency_picked_arc_first_brings_the_trait_down_to_it() {
    let (mut sketch, arc) = an_arc(DVec2::new(20.0, 40.0));
    let segment = a_trait(&mut sketch, DVec2::new(0.0, 60.0), DVec2::new(40.0, 60.0));
    let rule = tangency(&sketch, Element::Arc(arc), Element::Segment(segment));

    let outcome = sketch.lay_rule(rule, 1.0);

    assert_eq!(outcome, LengthOutcome::Exact);
    assert!(
        keeps_a_tangency_to(&sketch, segment),
        "the tangency is kept"
    );
    stands_at(
        &sketch,
        &[
            (0.0, 0.0),
            (20.0, 15.0),
            (45.0, 15.0),
            (20.0, 40.0),
            (0.0, 40.0),
            (40.0, 40.0),
        ],
    );
}

#[test]
fn a_tangency_picked_trait_first_carries_the_arc_up_to_it_whole() {
    let (mut sketch, arc) = an_arc(DVec2::new(20.0, 40.0));
    let segment = a_trait(&mut sketch, DVec2::new(0.0, 60.0), DVec2::new(40.0, 60.0));
    let rule = tangency(&sketch, Element::Segment(segment), Element::Arc(arc));

    let outcome = sketch.lay_rule(rule, 1.0);

    assert_eq!(outcome, LengthOutcome::Exact);
    assert!(
        keeps_a_tangency_to(&sketch, segment),
        "the tangency is kept"
    );
    stands_at(
        &sketch,
        &[
            (0.0, 0.0),
            (20.0, 35.0),
            (45.0, 35.0),
            (20.0, 60.0),
            (0.0, 60.0),
            (40.0, 60.0),
        ],
    );
}

fn a_circle_below_a_level_trait() -> (Sketch, Element, SegmentId) {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let centre = sketch.add_point(DVec2::new(20.0, 15.0));
    let circle = Element::Circle(sketch.add_circle(centre, 25.0));
    let segment = a_trait(&mut sketch, DVec2::new(0.0, 60.0), DVec2::new(40.0, 60.0));
    (sketch, circle, segment)
}

#[test]
fn a_tangency_picked_circle_first_brings_the_trait_down_to_it() {
    let (mut sketch, circle, segment) = a_circle_below_a_level_trait();
    let rule = tangency(&sketch, circle, Element::Segment(segment));

    let outcome = sketch.lay_rule(rule, 1.0);

    assert_eq!(outcome, LengthOutcome::Exact);
    assert!(
        keeps_a_tangency_to(&sketch, segment),
        "the tangency is kept"
    );
    stands_at(
        &sketch,
        &[
            (0.0, 0.0),
            (20.0, 15.0),
            (0.0, 40.0),
            (40.0, 40.0),
            (20.0, 40.0),
        ],
    );
    assert!((sketch.circles()[0].radius - 25.0).abs() < SAME_PLACE);
}

#[test]
fn a_tangency_picked_trait_first_carries_the_circle_up_to_it_its_radius_held() {
    let (mut sketch, circle, segment) = a_circle_below_a_level_trait();
    let rule = tangency(&sketch, Element::Segment(segment), circle);

    let outcome = sketch.lay_rule(rule, 1.0);

    assert_eq!(outcome, LengthOutcome::Exact);
    assert!(
        keeps_a_tangency_to(&sketch, segment),
        "the tangency is kept"
    );
    stands_at(
        &sketch,
        &[
            (0.0, 0.0),
            (20.0, 35.0),
            (0.0, 60.0),
            (40.0, 60.0),
            (20.0, 60.0),
        ],
    );
    assert!((sketch.circles()[0].radius - 25.0).abs() < SAME_PLACE);
}

#[test]
fn a_tangency_picked_trait_first_slides_a_circle_held_on_an_upright_its_radius_held() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let centre = sketch.add_point(DVec2::new(20.0, 15.0));
    let circle = Element::Circle(sketch.add_circle(centre, 25.0));
    let upright = a_trait(&mut sketch, DVec2::new(20.0, -10.0), DVec2::new(20.0, 80.0));
    sketch.add_constraint(Constraint::OnSegment {
        point: centre,
        segment: upright,
        from: LaidFrom::Nowhere,
    });
    let segment = a_trait(&mut sketch, DVec2::new(0.0, 60.0), DVec2::new(40.0, 70.0));
    let rule = tangency(&sketch, Element::Segment(segment), circle);

    let outcome = sketch.lay_rule(rule, 1.0);

    assert_eq!(outcome, LengthOutcome::Exact);
    assert!(
        keeps_a_tangency_to(&sketch, segment),
        "the tangency is kept"
    );
    stands_at(
        &sketch,
        &[
            (0.0, 0.0),
            (17.056016382276, 38.494593935459),
            (17.265496855791, -10.002738284553),
            (16.876752447148, 79.996422143669),
            (0.0, 60.0),
            (40.0, 70.0),
            (10.992625756368, 62.748156439092),
        ],
    );
    let radius = sketch.circles()[0].radius;
    assert!((radius - 25.0).abs() < SAME_PLACE, "the radius is {radius}");
    let gap = off_the_line(&sketch, sketch.point(centre), segment);
    assert!((gap - 25.0).abs() < SAME_PLACE, "the trait lies {gap} off");
    assert!(off_the_line(&sketch, sketch.point(centre), upright) < SAME_PLACE);
}

#[test]
fn a_tangency_laid_from_nowhere_shares_the_gap_between_the_trait_and_a_circle_s_radius() {
    let (mut sketch, _, segment) = a_circle_below_a_level_trait();
    let rule = Constraint::Tangent {
        circle: larissa_sketch::CircleId(0),
        segment,
        at: None,
        from: LaidFrom::Nowhere,
    };

    let outcome = sketch.lay_rule(rule, 1.0);

    assert_eq!(outcome, LengthOutcome::Exact);
    stands_at(
        &sketch,
        &[
            (0.0, 0.0),
            (20.0, 23.571428571414),
            (0.0, 57.142857142862),
            (40.0, 57.142857142862),
            (20.0, 57.142857142862),
        ],
    );
    let radius = sketch.circles()[0].radius;
    assert!(
        (radius - 33.571428571414).abs() < SAME_PLACE,
        "the radius is {radius}"
    );
}
