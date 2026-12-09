//! A « Tangence » laid in the whole application, on a drawing made with its
//! own tools, the rules they lay by themselves included.
//!
//! Closes #1167.
//! - The drawing of the reopening comment, built with the app's own tools
//!   (corner rules included), lands in both click orders with the arc's radius
//!   20 kept and the tangency true, the outline's sides and right angles kept
//!   and the arc's sweep as drawn — read back from the part the application
//!   put away —
//!   `a_tangency_to_the_rounded_corner_of_an_outline_drawn_with_the_tools_lands_with_the_radius_kept_in_both_click_orders`

mod driver;

use glam::DVec2;
use larissa_sketch::{ArcId, Constraint, Element, SegmentId};

const ON_THE_TRAIT: DVec2 = DVec2::new(80.0, 70.0);
const ON_THE_ARC: DVec2 = DVec2::new(54.142, 54.142);

fn with_a_tool(app: &mut driver::App, tool: &str, clicks: &[DVec2]) {
    driver::click_exactly(app, tool);
    for &at in clicks {
        driver::click_at_sketch_point(app, at);
    }
    if tool == "Ligne (L)" {
        driver::press(app, egui::Key::Escape);
    }
    driver::click_exactly(app, "Sélection (S)");
    app.run();
}

fn with_a_rule(app: &mut driver::App, rule: &str, clicks: &[DVec2]) {
    driver::click_exactly(app, "Contraintes ⌄");
    driver::click_exactly(app, rule);
    for &at in clicks {
        driver::click_at_sketch_point(app, at);
    }
    app.run();
    driver::click_exactly(app, "Sélection (S)");
    app.run();
}

/// What is wrong with the part put away once the « Tangence » is laid,
/// clicked in `order`.
fn what_the_tangency_leaves(test: &str, order: [DVec2; 2]) -> Vec<String> {
    let mut app = driver::open_on(test, egui::vec2(1700.0, 1100.0));
    driver::create_a_part(&mut app, "Équerre");
    driver::start_a_sketch(&mut app);
    with_a_tool(
        &mut app,
        "Ligne (L)",
        &[DVec2::new(80.0, -40.0), DVec2::new(80.0, 80.0)],
    );
    with_a_rule(&mut app, "Fixe", &[ON_THE_TRAIT]);
    with_a_tool(
        &mut app,
        "Arc",
        &[
            DVec2::new(40.0, 40.0),
            DVec2::new(60.0, 40.0),
            DVec2::new(40.0, 60.0),
        ],
    );
    with_a_tool(
        &mut app,
        "Ligne (L)",
        &[
            DVec2::new(40.0, 60.0),
            DVec2::new(-20.0, 60.0),
            DVec2::new(-20.0, -20.0),
            DVec2::new(60.0, -20.0),
            DVec2::new(60.0, 40.0),
        ],
    );
    with_a_rule(&mut app, "Tangence", &order);
    let part = driver::the_part_put_away(&mut app, test, "Équerre");

    let sketch = &part.sketches()[0];
    let mut found = Vec::new();
    let (wall, arc) = (SegmentId(0), ArcId(0));
    let sides = [
        (SegmentId(1), 60.0),
        (SegmentId(2), 80.0),
        (SegmentId(3), 80.0),
        (SegmentId(4), 60.0),
    ];
    if sketch.segments().len() != 5 || sketch.arcs().len() != 1 {
        return vec![format!(
            "the tools drew {} traits and {} arcs, not 5 and 1",
            sketch.segments().len(),
            sketch.arcs().len()
        )];
    }
    let shape = sketch.arcs()[0];
    let (first, last) = (sketch.segments()[1], sketch.segments()[4]);
    if first.start != shape.end || last.end != shape.start {
        found.push(format!(
            "the outline is not joined to the arc: it runs from {:?} to {:?}, the arc from {:?} \
             to {:?}",
            first.start, last.end, shape.start, shape.end
        ));
    }
    let wall_fixed = Constraint::Fixed {
        element: Element::Segment(wall),
    };
    if !sketch.constraints().contains(&wall_fixed) {
        found.push(format!(
            "the first trait is not fixed: the part holds {:?}",
            sketch.constraints()
        ));
    }
    let squares = sketch
        .constraints()
        .iter()
        .filter(|held| matches!(held, Constraint::Perpendicular { .. }))
        .count();
    if squares != 3 {
        found.push(format!(
            "the « Ligne » tool laid {squares} right angles, not 3"
        ));
    }
    if !sketch.constraints().iter().any(|held| {
        matches!(held, Constraint::ArcTangent { arc: on, segment, .. } if *on == arc && *segment == wall)
    }) {
        found.push(format!(
            "the tangency did not land: the part holds {:?}",
            sketch.constraints()
        ));
    }
    let centre = sketch.point(shape.center);
    for (end, at) in [("start", shape.start), ("end", shape.end)] {
        let reach = sketch.point(at).distance(centre);
        if (reach - 20.0).abs() > 1e-6 {
            found.push(format!(
                "the arc's {end} lies {reach} from its centre {centre}, not 20"
            ));
        }
    }
    let (foot, head) = sketch.endpoints(wall);
    if foot.distance(DVec2::new(80.0, -40.0)) > 1e-9 || head.distance(DVec2::new(80.0, 80.0)) > 1e-9
    {
        found.push(format!("the fixed trait moved, to {foot} → {head}"));
    }
    let across = (head - foot).normalize().perp_dot(centre - foot).abs();
    if (across - 20.0).abs() > 1e-6 {
        found.push(format!(
            "the trait's line stands {across} from the arc's centre, not its radius 20"
        ));
    }
    let sweep = sketch.arc_sweep(arc);
    if (sweep - std::f64::consts::FRAC_PI_2).abs() > 1e-6 {
        found.push(format!(
            "the arc sweeps {sweep} rad, not the quarter turn drawn"
        ));
    }
    for (side, drawn) in sides {
        let length = sketch.segment_length(side);
        if (length - drawn).abs() > 1e-6 {
            found.push(format!("the side {side:?} is {length} long, not {drawn}"));
        }
    }
    let along = |side: SegmentId| {
        let (start, end) = sketch.endpoints(side);
        (end - start).normalize()
    };
    for pair in sides.windows(2) {
        let skew = along(pair[0].0).dot(along(pair[1].0));
        if skew.abs() > 1e-6 {
            found.push(format!(
                "the corner between {:?} and {:?} is no longer square: cos {skew}",
                pair[0].0, pair[1].0
            ));
        }
    }
    found
}

#[test]
fn a_tangency_to_the_rounded_corner_of_an_outline_drawn_with_the_tools_lands_with_the_radius_kept_in_both_click_orders()
 {
    let mut complaints = Vec::new();
    for (order, clicks) in [
        ("the trait first", [ON_THE_TRAIT, ON_THE_ARC]),
        ("the arc first", [ON_THE_ARC, ON_THE_TRAIT]),
    ] {
        let test = format!("a_tangency_to_a_rounded_corner_{}", order.replace(' ', "_"));
        for complaint in what_the_tangency_leaves(&test, clicks) {
            complaints.push(format!("{order}: {complaint}"));
        }
    }

    assert!(complaints.is_empty(), "{complaints:#?}");
}
