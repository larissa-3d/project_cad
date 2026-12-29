//! Files with more than one vertex where a part touches itself: two shells that
//! touch at one point, or the lines a pocket's wall touches two sides along,
//! each with vertices of its own there. Written by our own export, which gives
//! them one vertex, then parted in their text.

use glam::{DQuat, DVec3};
use larissa_solid::Body;
use larissa_solid::step;

use super::geometry::{at, list, reference};
use super::held::{instance_of, instances, the_last_of};
use super::text::{Exchange, parse};
use super::thin_features::{cuboid, post};

/// A plate 20 by 16 and 10 thick.
pub fn plate() -> Body {
    cuboid([0.0; 3], [20.0, 16.0, 10.0])
}

pub fn written(what: &str, body: &Body) -> String {
    step::of(body, 1.0).unwrap_or_else(|unwritten| panic!("{what}: not written, {unwritten:?}"))
}

/// The file with `from`, which it writes once, written `to`.
pub fn rewritten(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from} in the file");
    text.replacen(from, to, 1)
}

/// The number of the one vertex the file writes at `place`, and of its point.
fn vertex_at(exchange: &Exchange, place: DVec3) -> [usize; 2] {
    let mut there = (exchange.instances.keys()).filter_map(|&number| {
        let vertex = exchange.simple(number, &["VERTEX_POINT"]).ok()?;
        let point = reference(at(vertex, 1).ok()?).ok()?;
        (exchange.point(point) == Ok(place)).then_some([number, point])
    });
    let found = there.next().expect("a vertex stands there");
    assert_eq!(there.next(), None, "two vertices stand at {place}");
    found
}

/// The instances of `keyword` an instance lists at `rank`.
fn listed(exchange: &Exchange, number: usize, keyword: &str, rank: usize) -> Vec<usize> {
    let record = exchange.simple(number, &[keyword]).expect("it is listed");
    let values = list(at(record, rank).expect("it lists")).expect("a list");
    (values.iter())
        .map(|value| reference(value).expect("an instance"))
        .collect()
}

/// The points an edge runs between.
fn ends(exchange: &Exchange, edge: usize) -> [DVec3; 2] {
    let edge = exchange.simple(edge, &["EDGE_CURVE"]).expect("an edge");
    [1, 2].map(|rank| {
        let end = reference(at(edge, rank).expect("an end")).expect("a vertex");
        let end = exchange.simple(end, &["VERTEX_POINT"]).expect("a vertex");
        let point = reference(at(end, 1).expect("its point")).expect("a point");
        exchange.point(point).expect("a point")
    })
}

/// The file with a vertex of its own at `corner` for the box that touches the
/// plate there: the edges that end there and run within the box end on it.
fn parted_at(text: &str, corner: DVec3, within: impl Fn(DVec3) -> bool) -> String {
    let exchange = parse(text).expect("a file of ours is read back");
    let [vertex, point] = vertex_at(&exchange, corner);
    let own = 1 + the_last_of(text);
    let mut parted = 0;
    let lines: Vec<String> = (text.lines())
        .map(|line| {
            if !line.contains("=EDGE_CURVE(") {
                return line.to_owned();
            }
            let ends = ends(&exchange, instance_of(line));
            if !ends.contains(&corner) || !ends.into_iter().all(&within) {
                return line.to_owned();
            }
            parted += 1;
            line.replacen(&format!("#{vertex},"), &format!("#{own},"), 1)
        })
        .collect();
    assert_eq!(parted, 3, "the edges of the box at its corner {corner}");
    let added = format!("#{own}=VERTEX_POINT('',#{point});\n");
    with_instances(&(lines.join("\n") + "\n"), &added)
}

fn with_instances(text: &str, added: &str) -> String {
    let data = "\nDATA;\n";
    rewritten(text, data, &format!("{data}{added}"))
}

/// The plate and a box of side 4 that touch at the plate's far corner alone,
/// written with a vertex there for each.
pub fn boxes_touching_at_a_corner() -> String {
    let corner = DVec3::new(20.0, 16.0, 10.0);
    let second = cuboid(corner.to_array(), (corner + DVec3::splat(4.0)).to_array());
    let both = plate().union(&second).expect("the two boxes are joined");
    let beyond = |end: DVec3| end.cmpge(corner).all();
    parted_at(&written("two boxes", &both), corner, beyond)
}

/// The plate, notched 8 by 8 by 5 at its far corner and hollowed by a box of
/// side 4 whose far corner reaches the inner one of the notch, written as a
/// shell and a void with a vertex there for each.
pub fn void_reaching_a_notch() -> String {
    let reached = DVec3::new(12.0, 8.0, 5.0);
    let from = reached - DVec3::splat(4.0);
    let notch = cuboid(reached.to_array(), [21.0, 17.0, 11.0]);
    let hollow = cuboid(from.to_array(), reached.to_array());
    let made = (plate().difference(&notch)).and_then(|notched| notched.difference(&hollow));
    let made = made.expect("the plate is notched and hollowed");
    let within = |end: DVec3| end.cmpge(from).all() && end.cmple(reached).all();
    let text = parted_at(&written("a hollow plate", &made), reached, within);

    let exchange = parse(&text).expect("a file of ours is read back");
    let shell = instances(&text, "CLOSED_SHELL")[0];
    let solid = instances(&text, "MANIFOLD_SOLID_BREP")[0];
    let faces = listed(&exchange, shell, "CLOSED_SHELL", 1);
    let of_the_hollow = |face: usize| {
        let bound = listed(&exchange, face, "ADVANCED_FACE", 1)[0];
        let bound = exchange.simple(bound, &["FACE_BOUND", "FACE_OUTER_BOUND"]);
        let lap = reference(at(bound.expect("a bound"), 1).expect("a loop")).expect("a loop");
        (listed(&exchange, lap, "EDGE_LOOP", 1).into_iter()).all(|used| {
            let used = exchange.simple(used, &["ORIENTED_EDGE"]).expect("a use");
            let edge = reference(at(used, 3).expect("its edge")).expect("an edge");
            ends(&exchange, edge).into_iter().all(within)
        })
    };
    let (void, outer): (Vec<usize>, Vec<usize>) =
        (faces.iter()).partition(|&&face| of_the_hollow(face));
    assert_eq!([outer.len(), void.len()], [9, 6], "the faces of each shell");
    let named = |faces: &[usize]| {
        let named: Vec<String> = faces.iter().map(|face| format!("#{face}")).collect();
        named.join(",")
    };
    let inner = 1 + the_last_of(&text);
    let turned = 1 + inner;
    let text = rewritten(&text, &named(&faces), &named(&outer));
    let whole = format!("#{solid}=MANIFOLD_SOLID_BREP('',#{shell})");
    let voided = format!("#{solid}=BREP_WITH_VOIDS('',#{shell},(#{turned}))");
    let added = format!(
        "#{inner}=CLOSED_SHELL('',({}));\n#{turned}=ORIENTED_CLOSED_SHELL('',*,#{inner},.T.);\n",
        named(&void)
    );
    with_instances(&rewritten(&text, &whole, &voided), &added)
}

/// The plate with a pocket 5 deep reaching two of its sides, its wall in two
/// faces divided along the lines it touches them by. Each line has vertices of
/// its own at its foot and at its top, `off` round the rims from their corners,
/// against the clock, and is the first edge the reader meets or the last.
pub fn pocket_whose_dividing_lines_end(off: [[f64; 2]; 2], first: bool) -> String {
    let made = plate().difference(&post([17.0, 13.0], 3.0, 5.0, 11.0));
    let mut text = written("a pocket", &made.expect("the plate is pocketed"));
    for (rank, foot) in [DVec3::new(20.0, 13.0, 0.0), DVec3::new(17.0, 16.0, 0.0)]
        .into_iter()
        .enumerate()
    {
        let corners = [5.0, 10.0].map(|height| foot + DVec3::Z * height);
        let exchange = parse(&text).expect("a file of ours is read back");
        let edges = instances(&text, "EDGE_CURVE");
        let numbered = if first {
            edges[rank]
        } else {
            edges[edges.len() - 1 - rank]
        };
        let line = (edges.iter().copied())
            .find(|&edge| ends(&exchange, edge) == corners)
            .expect("the wall is divided there");
        let [below, above] = corners.map(|corner| vertex_at(&exchange, corner)[0]);
        let own = 1 + the_last_of(&text);
        let its_own = rewritten(
            &text,
            &format!("#{line}=EDGE_CURVE('',#{below},#{above},"),
            &format!("#{line}=EDGE_CURVE('',#{own},#{},", own + 1),
        );
        let axis = DVec3::new(17.0, 13.0, 0.0);
        let round = [0, 1].map(|end| {
            let turned = DQuat::from_rotation_z(off[rank][end] / 3.0);
            (axis + turned * (corners[end] - axis)).to_array()
        });
        let point = |[x, y, z]: [f64; 3]| format!("CARTESIAN_POINT('',({x:?},{y:?},{z:?}))");
        let uses: Vec<usize> = (instances(&text, "ORIENTED_EDGE").into_iter())
            .filter(|&used| {
                let used = exchange.simple(used, &["ORIENTED_EDGE"]).expect("a use");
                reference(at(used, 3).expect("its edge")) == Ok(line)
            })
            .collect();
        let there_and_back: Vec<String> = (uses.windows(2))
            .map(|pair| format!("#{},#{},", pair[0], pair[1]))
            .filter(|pair| its_own.contains(pair.as_str()))
            .collect();
        let [spur] = &there_and_back[..] else {
            panic!("{} loops run up the line and back", there_and_back.len());
        };
        let its_own = rewritten(&its_own, spur, "");
        let added = format!(
            "#{own}=VERTEX_POINT('',#{});\n#{}=VERTEX_POINT('',#{});\n#{}={};\n#{}={};\n",
            own + 2,
            own + 1,
            own + 3,
            own + 2,
            point(round[0]),
            own + 3,
            point(round[1]),
        );
        text = exchanged(&with_instances(&its_own, &added), line, numbered);
    }
    text
}

/// The file with the numbers of two of its instances given to each other.
fn exchanged(text: &str, one: usize, other: usize) -> String {
    let mut parts = text.split('#');
    let mut written = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let digits = part.len()
            - part
                .trim_start_matches(|sign: char| sign.is_ascii_digit())
                .len();
        let number = match part[..digits].parse::<usize>() {
            Ok(number) if number == one => other.to_string(),
            Ok(number) if number == other => one.to_string(),
            _ => part[..digits].to_owned(),
        };
        written += &format!("#{number}{}", &part[digits..]);
    }
    written
}
