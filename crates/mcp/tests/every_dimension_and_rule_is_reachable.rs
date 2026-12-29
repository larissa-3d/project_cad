//! Everything a user can lay in a sketch with the application's tools, a model
//! can lay by name, and the part ends up as the application's own reading of the
//! same clicks says.
//!
//! The two tables below hold every `DimensionTarget` and every `Constraint` of
//! `larissa_sketch`. A function matches each variant with no wildcard, so that
//! a variant added breaks this file's build; and the variants are read again
//! from the source of the enum, so that a variant the tables forget fails the
//! test by name. Each case is laid by a command on a fresh drawing, its
//! expectation worked out by the application's own functions
//! (`measure_pick`'s `corner_angle`, `angle_between_traits`, `angle_to_axis`,
//! `rule_intent`) on the drawing as it stood before.
//!
//! - every dimension target is laid by `set_dimension`, the one the
//!   application's tool would pick, listed under the label a model reads —
//!   `every_dimension_a_user_can_lay_is_reachable_by_name`
//! - every rule the rule tool lays is laid by `add_rule`, equal to what
//!   `rule_intent` makes of the same picks, and a point held on an axis by
//!   `draw_point` —
//!   `every_rule_a_user_can_lay_is_reachable_by_name`
//! - what is laid by other commands than the rule tool (trim, fillet, mirror)
//!   is named, and those commands exist —
//!   `the_rules_laid_by_other_commands_have_their_command`
//! - every sketch gesture the application's tools write besides the drawing,
//!   dimensioning, rule and corner cut ones held above (the copies, the drags,
//!   the resizes) is named with the command that answers it, the operation read
//!   again from the source of `Operation` so that a rename fails by name —
//!   `the_copies_and_the_drags_of_the_hand_have_their_command`

mod a_model_at_work;

use a_model_at_work::a_drawing::{Rich, a_rich_sketch, described, point_at};
use a_model_at_work::{entry, is_near, texts};
use larissa_mcp::Command;
use larissa_sketch::{
    ArcId, CircleId, Constraint, DimensionTarget, Element, EllipseId, PointId, Rule, RuleIntent,
    RulePick, SegmentId, Sketch, SketchAxis, rule_intent,
};
use serde_json::{Value, json};

const CONSTRAINTS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../sketch/src/constraints.rs"
));

fn target_name(target: &DimensionTarget) -> &'static str {
    match target {
        DimensionTarget::Length(_) => "Length",
        DimensionTarget::Distance { .. } => "Distance",
        DimensionTarget::Angle { .. } => "Angle",
        DimensionTarget::AngleBetween { .. } => "AngleBetween",
        DimensionTarget::AxisAngle { .. } => "AxisAngle",
        DimensionTarget::PointToSegment { .. } => "PointToSegment",
        DimensionTarget::Projected { .. } => "Projected",
        DimensionTarget::Radius(_) => "Radius",
        DimensionTarget::Diameter(_) => "Diameter",
        DimensionTarget::ArcRadius(_) => "ArcRadius",
        DimensionTarget::ArcSweep(_) => "ArcSweep",
    }
}

fn constraint_name(constraint: &Constraint) -> &'static str {
    match constraint {
        Constraint::Perpendicular { .. } => "Perpendicular",
        Constraint::Parallel { .. } => "Parallel",
        Constraint::Equal { .. } => "Equal",
        Constraint::EqualRadius { .. } => "EqualRadius",
        Constraint::EqualRadiusArc { .. } => "EqualRadiusArc",
        Constraint::EqualRadiusArcCircle { .. } => "EqualRadiusArcCircle",
        Constraint::OnSegment { .. } => "OnSegment",
        Constraint::Collinear { .. } => "Collinear",
        Constraint::Tangent { .. } => "Tangent",
        Constraint::ArcTangent { .. } => "ArcTangent",
        Constraint::OnCircle { .. } => "OnCircle",
        Constraint::OnArc { .. } => "OnArc",
        Constraint::EllipseTangent { .. } => "EllipseTangent",
        Constraint::OnEllipse { .. } => "OnEllipse",
        Constraint::AtCutPoint { .. } => "AtCutPoint",
        Constraint::OnCut { .. } => "OnCut",
        Constraint::CutTangent { .. } => "CutTangent",
        Constraint::OnAxis { .. } => "OnAxis",
        Constraint::Midpoint { .. } => "Midpoint",
        Constraint::AxisCollinear { .. } => "AxisCollinear",
        Constraint::AxisParallel { .. } => "AxisParallel",
        Constraint::AxisPerpendicular { .. } => "AxisPerpendicular",
        Constraint::Fixed { .. } => "Fixed",
        Constraint::Symmetric(_) => "Symmetric",
        Constraint::SymmetricCircles(_) => "SymmetricCircles",
    }
}

/// The variants of an enum of `constraints.rs`, as its source names them.
fn variants_of(enum_name: &str) -> Vec<String> {
    let start = CONSTRAINTS
        .find(&format!("pub enum {enum_name} {{"))
        .unwrap_or_else(|| panic!("no enum {enum_name} in constraints.rs"));
    let body = &CONSTRAINTS[start..];
    let body = &body[..body.find("\n}\n").expect("the enum closes")];
    body.lines()
        .skip(1)
        .filter(|text| text.starts_with("    ") && !text.starts_with("     "))
        .map(|text| {
            text.trim()
                .chars()
                .take_while(|letter| letter.is_alphanumeric())
                .collect::<String>()
        })
        .filter(|name| name.chars().next().is_some_and(char::is_uppercase))
        .collect()
}

fn same_names(mut found: Vec<String>, mut wanted: Vec<String>, what: &str) {
    found.sort_unstable();
    found.dedup();
    wanted.sort_unstable();
    assert_eq!(
        found, wanted,
        "the table of {what} is not the variants of the enum: a variant is missing or no more"
    );
}

fn element_of(name: &str) -> Element {
    if name == "origin" {
        return Element::Point(PointId(0));
    }
    let (kind, number) = name.rsplit_once(' ').expect("a kind and a number");
    let number: usize = number.parse().expect("a number");
    match kind {
        "point" => Element::Point(PointId(number)),
        "line" => Element::Segment(SegmentId(number - 1)),
        "circle" => Element::Circle(CircleId(number - 1)),
        "arc" => Element::Arc(ArcId(number - 1)),
        "ellipse" => Element::Ellipse(EllipseId(number - 1)),
        other => panic!("{other} is not a kind of element"),
    }
}

fn pick_of(name: &str) -> RulePick {
    match name {
        "x axis" => RulePick::Axis(SketchAxis::U),
        "y axis" => RulePick::Axis(SketchAxis::V),
        _ => RulePick::Element(element_of(name)),
    }
}

fn point(name: &str) -> PointId {
    match element_of(name) {
        Element::Point(id) => id,
        other => panic!("{name} is {other:?}, not a point"),
    }
}

struct DimensionCase {
    asked: Value,
    expected: fn(&Sketch, &[String]) -> DimensionTarget,
    label: &'static str,
    of: Vec<&'static str>,
    value: f64,
}

fn dimension_cases(rich: &mut Rich) -> Vec<(&'static str, Vec<String>, DimensionCase)> {
    let drawn = described(&mut rich.model);
    let corner_far = point_at(&drawn, 80.0, 10.0);
    let corner_high = point_at(&drawn, 20.0, 30.0);
    let case = |asked: Value,
                expected: fn(&Sketch, &[String]) -> DimensionTarget,
                label: &'static str,
                of: Vec<&'static str>,
                value: f64| DimensionCase {
        asked,
        expected,
        label,
        of,
        value,
    };
    let names = vec![corner_far.clone(), corner_high.clone()];
    vec![
        (
            "a line is a length",
            names.clone(),
            case(
                json!({"of": ["line 1"], "value": 33.0}),
                |_, _| DimensionTarget::Length(SegmentId(0)),
                "length",
                vec!["line 1"],
                33.0,
            ),
        ),
        (
            "two points are a distance",
            names.clone(),
            case(
                json!({"of": [corner_far, corner_high], "value": 70.0}),
                |_, points| DimensionTarget::Distance {
                    from: point(&points[0]),
                    to: point(&points[1]),
                },
                "distance",
                vec![],
                70.0,
            ),
        ),
        (
            "two lines at a corner are the angle of the corner",
            names.clone(),
            case(
                json!({"of": ["line 1", "line 2"], "value": 60.0}),
                |sketch, _| sketch.corner_angle(SegmentId(0), SegmentId(1)),
                "angle",
                vec!["line 1", "line 2"],
                60.0,
            ),
        ),
        (
            "two lines that cross are an angle between traits",
            names.clone(),
            case(
                json!({"of": ["line 1", "line 3"], "value": 70.0}),
                |sketch, _| {
                    sketch
                        .angle_already_between(SegmentId(0), SegmentId(2))
                        .unwrap_or_else(|| sketch.angle_between_traits(SegmentId(0), SegmentId(2)))
                },
                "angle",
                vec!["line 1", "line 3"],
                70.0,
            ),
        ),
        (
            "a line and an axis are an angle to the axis",
            names.clone(),
            case(
                json!({"of": ["line 1", "x axis"], "value": 30.0}),
                |sketch, _| sketch.angle_to_axis(SegmentId(0), SketchAxis::U),
                "angle",
                vec!["line 1", "x axis"],
                30.0,
            ),
        ),
        (
            "a point and a line are the distance from the line",
            names.clone(),
            case(
                json!({"of": [corner_far, "line 3"], "value": 55.0}),
                |_, points| DimensionTarget::PointToSegment {
                    point: point(&points[0]),
                    segment: SegmentId(2),
                },
                "distance",
                vec![],
                55.0,
            ),
        ),
        (
            "two points and an axis are the gap along the axis",
            names.clone(),
            case(
                json!({"of": [corner_far, corner_high, "x axis"], "value": 40.0}),
                |_, points| DimensionTarget::Projected {
                    from: point(&points[0]),
                    to: point(&points[1]),
                    axis: SketchAxis::U,
                },
                "projected_distance",
                vec![],
                40.0,
            ),
        ),
        (
            "a slanted line and an axis are the width of the line",
            names.clone(),
            case(
                json!({"of": ["line 1", "x axis"], "kind": "projected_distance", "value": 30.0}),
                |sketch, _| {
                    let drawn = sketch.segments()[0];
                    DimensionTarget::Projected {
                        from: drawn.start,
                        to: drawn.end,
                        axis: SketchAxis::U,
                    }
                },
                "projected_distance",
                vec![],
                30.0,
            ),
        ),
        (
            "a circle is asked its radius",
            names.clone(),
            case(
                json!({"of": ["circle 1"], "kind": "radius", "value": 6.0}),
                |_, _| DimensionTarget::Radius(CircleId(0)),
                "radius",
                vec!["circle 1"],
                6.0,
            ),
        ),
        (
            "a circle is a diameter",
            names.clone(),
            case(
                json!({"of": ["circle 1"], "value": 14.0}),
                |_, _| DimensionTarget::Diameter(CircleId(0)),
                "diameter",
                vec!["circle 1"],
                14.0,
            ),
        ),
        (
            "an arc is a radius",
            names.clone(),
            case(
                json!({"of": ["arc 1"], "value": 12.0}),
                |_, _| DimensionTarget::ArcRadius(ArcId(0)),
                "radius",
                vec!["arc 1"],
                12.0,
            ),
        ),
        (
            "an arc is asked its sweep",
            names,
            case(
                json!({"of": ["arc 1"], "kind": "sweep", "value": 120.0}),
                |_, _| DimensionTarget::ArcSweep(ArcId(0)),
                "sweep",
                vec!["arc 1"],
                120.0,
            ),
        ),
    ]
}

#[test]
fn every_dimension_a_user_can_lay_is_reachable_by_name() {
    let mut reached = Vec::new();
    let count = {
        let mut rich = a_rich_sketch();
        dimension_cases(&mut rich).len()
    };
    for number in 0..count {
        let mut rich = a_rich_sketch();
        let (why, points, case) = dimension_cases(&mut rich).remove(number);
        let before = rich.model.in_the_file();
        let expected = (case.expected)(&before.sketches()[0], &points);
        let mut asked = case.asked.clone();
        asked["sketch"] = json!(1);

        let report = rich
            .model
            .ask("set_dimension", asked.clone())
            .unwrap_or_else(|said| panic!("{why}: {asked} was refused: {said}"));

        let file = rich.model.in_the_file();
        let laid = file.sketches()[0]
            .dimension_of(expected)
            .unwrap_or_else(|| panic!("{why}: the part does not hold {expected:?}"));
        assert!(
            is_near(laid.value, case.value) && !laid.driven,
            "{why}: {expected:?} holds {} (driven {})",
            laid.value,
            laid.driven
        );
        let sketch = described(&mut rich.model);
        let name = report
            .made
            .first()
            .unwrap_or_else(|| panic!("{why}: nothing made"));
        let listed = entry(&sketch, "dimensions", name);
        assert_eq!(listed["dimension"], case.label, "{why}: {listed}");
        if !case.of.is_empty() {
            let mut of = texts(&listed["of"]);
            let mut wanted = case.of.clone();
            of.sort_unstable();
            wanted.sort_unstable();
            assert_eq!(
                of, wanted,
                "{why}: the description does not name what is measured"
            );
        }
        reached.push(target_name(&expected).to_string());
    }
    same_names(reached, variants_of("DimensionTarget"), "dimensions");
}

struct RuleCase {
    why: &'static str,
    rule: &'static str,
    of: Vec<String>,
    labelled: &'static str,
}

fn rule_of(name: &str) -> Rule {
    match name {
        "perpendicular" => Rule::Perpendicular,
        "parallel" => Rule::Parallel,
        "equal" => Rule::Equal,
        "coincident" => Rule::Coincident,
        "collinear" => Rule::Collinear,
        "tangent" => Rule::Tangent,
        "midpoint" => Rule::Midpoint,
        "fixed" => Rule::Fixed,
        "concentric" => Rule::Concentric,
        other => panic!("{other} is not a rule of the application"),
    }
}

fn rule_cases(free: &str) -> Vec<RuleCase> {
    let case = |why, rule, of: &[&str], labelled| RuleCase {
        why,
        rule,
        of: of.iter().map(|name| name.to_string()).collect(),
        labelled,
    };
    let free = free.to_string();
    let mut cases = vec![
        case(
            "two lines at right angles",
            "perpendicular",
            &["line 1", "line 3"],
            "perpendicular",
        ),
        case(
            "two lines side by side",
            "parallel",
            &["line 1", "line 3"],
            "parallel",
        ),
        case("two lines as long", "equal", &["line 1", "line 3"], "equal"),
        case(
            "two circles as big",
            "equal",
            &["circle 1", "circle 2"],
            "equal_radius",
        ),
        case(
            "two arcs as big",
            "equal",
            &["arc 1", "arc 2"],
            "equal_radius",
        ),
        case(
            "two lines on one line",
            "collinear",
            &["line 1", "line 3"],
            "collinear",
        ),
        case(
            "a line on an axis",
            "collinear",
            &["line 1", "x axis"],
            "on_axis",
        ),
        case(
            "a line along an axis",
            "parallel",
            &["line 2", "x axis"],
            "parallel_to_axis",
        ),
        case(
            "a line square to an axis",
            "perpendicular",
            &["line 1", "x axis"],
            "perpendicular_to_axis",
        ),
        case(
            "a line brushing a circle",
            "tangent",
            &["line 3", "circle 1"],
            "tangent",
        ),
        case(
            "an arc brushing a line",
            "tangent",
            &["arc 1", "line 3"],
            "tangent",
        ),
        case(
            "a line brushing an ellipse",
            "tangent",
            &["line 3", "ellipse 1"],
            "tangent",
        ),
        case("a line held still", "fixed", &["line 1"], "fixed"),
        case("a circle held still", "fixed", &["circle 1"], "fixed"),
    ];
    for (why, rule, curve, labelled) in [
        ("a point on a line", "coincident", "line 3", "on_line"),
        ("a point on a circle", "coincident", "circle 1", "on_curve"),
        ("a point on an arc", "coincident", "arc 2", "on_curve"),
        (
            "a point on an ellipse",
            "coincident",
            "ellipse 1",
            "on_curve",
        ),
        (
            "a point at the middle of a line",
            "midpoint",
            "line 1",
            "midpoint",
        ),
    ] {
        cases.push(RuleCase {
            why,
            rule,
            of: vec![free.clone(), curve.to_string()],
            labelled,
        });
    }
    cases
}

fn without_contact(constraint: Constraint) -> Constraint {
    match constraint {
        Constraint::Tangent {
            circle,
            segment,
            from,
            ..
        } => Constraint::Tangent {
            circle,
            segment,
            at: None,
            from,
        },
        Constraint::ArcTangent {
            arc, segment, from, ..
        } => Constraint::ArcTangent {
            arc,
            segment,
            at: None,
            from,
        },
        Constraint::EllipseTangent {
            ellipse,
            segment,
            from,
            ..
        } => Constraint::EllipseTangent {
            ellipse,
            segment,
            at: None,
            from,
        },
        other => other,
    }
}

#[test]
fn every_rule_a_user_can_lay_is_reachable_by_name() {
    let free = a_rich_sketch().free_point;
    let mut reached = Vec::new();
    for case in rule_cases(&free) {
        let mut rich = a_rich_sketch();
        let before = rich.model.in_the_file();
        let picks: Vec<RulePick> = case.of.iter().map(|name| pick_of(name)).collect();
        let Some(RuleIntent::Constrain(expected)) =
            rule_intent(rule_of(case.rule), &picks, &before.sketches()[0])
        else {
            panic!(
                "{}: the application lays nothing from {:?}",
                case.why, case.of
            );
        };
        let asked = json!({"sketch": 1, "rule": case.rule, "of": case.of});

        let report = rich
            .model
            .ask("add_rule", asked.clone())
            .unwrap_or_else(|said| panic!("{}: {asked} was refused: {said}", case.why));

        let file = rich.model.in_the_file();
        let held = file.sketches()[0]
            .constraints()
            .last()
            .copied()
            .expect("a rule");
        assert_eq!(
            without_contact(held),
            without_contact(expected),
            "{}: the model's rule is not the application's",
            case.why
        );
        let sketch = described(&mut rich.model);
        let name = report
            .made
            .first()
            .unwrap_or_else(|| panic!("{}: nothing made", case.why));
        let listed = entry(&sketch, "rules", name);
        assert_eq!(listed["rule"], case.labelled, "{}: {listed}", case.why);
        let mut of = texts(&listed["of"]);
        let mut wanted: Vec<&str> = case.of.iter().map(String::as_str).collect();
        of.sort_unstable();
        wanted.sort_unstable();
        assert_eq!(
            of, wanted,
            "{}: the description does not name what is held",
            case.why
        );
        reached.push(constraint_name(&held).to_string());
    }

    let mut on_an_axis = a_rich_sketch();
    on_an_axis.model.done(
        "draw_point",
        json!({"sketch": 1, "at": {"x": 150.0, "y": 0.0, "on": ["x axis"]}}),
    );
    let file = on_an_axis.model.in_the_file();
    let held = file.sketches()[0]
        .constraints()
        .last()
        .copied()
        .expect("a rule");
    assert_eq!(
        constraint_name(&held),
        "OnAxis",
        "a point laid on an axis is not held on it: {held:?}"
    );
    reached.push(constraint_name(&held).to_string());

    for later in LATER {
        reached.push(later.rule.to_string());
    }
    same_names(reached, variants_of("Constraint"), "rules");
}

/// A rule the application lays by another tool than the rule tool, and the
/// command of the model that will.
struct Later {
    rule: &'static str,
    command: &'static str,
}

const LATER: [Later; 6] = [
    Later {
        rule: "EqualRadiusArcCircle",
        command: "trim",
    },
    Later {
        rule: "AtCutPoint",
        command: "fillet_corners",
    },
    Later {
        rule: "OnCut",
        command: "fillet_corners",
    },
    Later {
        rule: "CutTangent",
        command: "fillet_corners",
    },
    Later {
        rule: "Symmetric",
        command: "mirror",
    },
    Later {
        rule: "SymmetricCircles",
        command: "mirror",
    },
];

#[test]
fn the_rules_laid_by_other_commands_have_their_command() {
    let known: Vec<&str> = Command::tools().iter().map(|tool| tool.name).collect();
    for later in LATER {
        assert!(
            known.contains(&later.command),
            "{} is laid by {}, which is not a command yet",
            later.rule,
            later.command
        );
    }
}

const OPERATIONS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../part/src/history/operation.rs"
));

/// What the hand lays or drags in a sketch besides what the tables above hold,
/// the operation it writes and the command of the model that writes it too.
const GESTURES: [(&str, &str); 11] = [
    ("HeldMirror", "mirror"),
    ("CircularPattern", "circular_pattern"),
    ("RectangularPattern", "rectangular_pattern"),
    ("PatternChange", "change_circular_pattern"),
    ("MovePoint", "move_point"),
    ("MoveMany", "move_elements"),
    ("MoveSegment", "move_line"),
    ("TurnShape", "turn_elements"),
    ("ResizeCircle", "resize_curve"),
    ("ResizeArc", "resize_curve"),
    ("ResizeEllipse", "resize_curve"),
];

#[test]
fn the_copies_and_the_drags_of_the_hand_have_their_command() {
    let known: Vec<&str> = Command::tools().iter().map(|tool| tool.name).collect();
    for (operation, command) in GESTURES {
        assert!(
            OPERATIONS.contains(&format!("\n    {operation}")),
            "{operation} is no variant of Operation any more: the table of gestures is stale"
        );
        assert!(
            known.contains(&command),
            "{operation} is written by the application, and {command} is not a command yet"
        );
    }
}
