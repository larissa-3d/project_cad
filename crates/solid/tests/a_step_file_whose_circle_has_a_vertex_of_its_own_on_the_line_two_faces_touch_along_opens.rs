//! A STEP file whose circle has a vertex of its own on the line two faces touch
//! along opens as the part it was drawn as.
//!
//! OpenCascade writes such a circle from a vertex of its own to the line's, or
//! in two arcs from the one to the other and back, the two standing at one
//! place. The files are FreeCAD's exports of parts drawn so.
//!
//! Closes #1342.
//! - The eight solids above, as OpenCascade writes them, open exact at their
//!   volume, closed and uncrossed —
//!   `the_parts_a_wall_touches_a_face_of_open_as_open_cascade_writes_them`
//! - A solid with an edge a little longer than the tolerance keeps both its
//!   ends — `an_edge_a_little_longer_than_the_uncertainty_keeps_both_its_ends`,
//!   and two corners as close with no edge between them,
//!   `a_hole_a_little_further_than_the_uncertainty_from_a_corner_keeps_its_own`
//! - What must not break: a file whose loop does not close stays refused —
//!   `a_circle_whose_own_vertex_is_not_on_the_line_or_whose_line_is_missing_stays_refused`,
//!   beside the files of ours that are wrong, in
//!   `a_part_whose_bore_touches_a_face_of_it_reads_back_from_step.rs`
//! - What must not break beside it: two shells touching at a point —
//!   `two_shells_touching_at_a_point_keep_a_vertex_each`; two vertices are one
//!   up to the kernel's tolerance and no further —
//!   `a_circle_whose_own_vertex_is_half_the_tolerance_off_the_line_opens`,
//!   `a_circle_whose_own_vertex_is_three_tolerances_off_the_line_stays_refused`;
//!   and a wall in two faces, whose dividing lines end a hair off the corners
//!   of its rims, opened before and still does —
//!   `a_pocket_whose_wall_is_divided_by_lines_ending_a_hair_off_its_corners_opens`

mod step_reader;

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Run};
use larissa_solid::soundness::{closed, uncrossed};
use larissa_solid::step::{self, Unread};
use larissa_solid::{Body, Declined};
use step_reader::fixtures::OPEN;
use step_reader::held::{alone, is_sound, told};
use step_reader::thin_features::{cuboid, post, raised};
use step_reader::touching_shells::{
    boxes_touching_at_a_corner, plate, pocket_whose_dividing_lines_end, rewritten,
    void_reaching_a_notch, written,
};
use step_reader::turned_features::turned_about;
use step_reader::whole_circles::closing_towards;

/// A plate 20 by 16 and 10 thick, and a shaft of radius 10 and 20 long.
const PLATE: f64 = 20.0 * 16.0 * 10.0;
const SHAFT: f64 = 2000.0 * PI;

/// How much longer than the uncertainty an edge a little longer is.
const A_LITTLE_LONGER: f64 = 1.1;

/// The uncertainty OpenCascade writes the shaft bored along its wall with, the
/// widest of its eight files.
const WIDEST: f64 = 2e-5;

/// Two places closer than this are one to the kernel in a part reaching 20 from
/// the origin.
const TOLERANCE: f64 = 2e-8;

const UPRIGHT: Frame = Frame {
    origin: DVec3::ZERO,
    u: DVec3::X,
    v: DVec3::Y,
};

fn fixture(part: &str) -> &'static str {
    let name = format!("a_{part}_exported_by_freecad.step");
    let found = OPEN.iter().find(|fixture| fixture.name == name);
    found.unwrap_or_else(|| panic!("no fixture {name}")).text
}

/// The volume of half a ball of radius 5, standing along +Y, bored by radius 1
/// along x at `[y, z]`, as the kernel builds it.
fn half_ball_bored(at: [f64; 2]) -> f64 {
    let quarter = Contour {
        corners: vec![DVec2::ZERO, DVec2::X * 5.0, DVec2::Y * 5.0],
        runs: vec![
            Run::Straight,
            Run::Round {
                center: DVec2::ZERO,
                turn: FRAC_PI_2,
            },
            Run::Straight,
        ],
    };
    let about_y = Frame {
        origin: DVec3::ZERO,
        u: DVec3::Z,
        v: DVec3::Y,
    };
    let across = Frame {
        origin: DVec3::X * -8.0,
        u: DVec3::Y,
        v: DVec3::Z,
    };
    let bore = raised(Contour::circle(DVec2::from(at), 1.0), across, 16.0);
    let bored = turned_about(about_y, quarter, &[]).difference(&bore);
    bored.expect("the half ball is bored").volume()
}

/// The uncertainty a file of ours declares, as it is written.
fn declared(text: &str) -> &str {
    let (_, after) = (text.split_once("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE("))
        .expect("the file declares its uncertainty");
    let (measure, _) = after.split_once(')').expect("the measure closes");
    measure
}

fn declaring(text: &str, uncertainty: f64) -> String {
    let written = format!("LENGTH_MEASURE({})", declared(text));
    rewritten(text, &written, &format!("LENGTH_MEASURE({uncertainty:E})"))
}

/// The shaft bored along its wall, the vertex the bore's upper rim has of its
/// own standing `off` round that rim from the line.
fn round_the_rim(off: f64) -> String {
    let (sin, cos) = (off / 3.0).sin_cos();
    let [x, y] = [7.0 + 3.0 * cos, 3.0 * sin];
    rewritten(
        fixture("shaft_bored_along_its_wall"),
        "#59 = CARTESIAN_POINT('',(10.,-2.449293598295E-15,20.));",
        &format!("#59 = CARTESIAN_POINT('',({x:?},{y:?},20.));"),
    )
}

/// Why a file is not answered by the pocket reaching two sides of the plate,
/// where it is not.
fn not_the_pocket(answered: &Result<Vec<Body>, Unread>) -> Option<String> {
    let Ok([read]) = answered.as_deref() else {
        return Some(told(answered));
    };
    let volume = PLATE - 45.0 * PI;
    let triangles = read.triangles();
    if !read.is_exact() || (read.volume() - volume).abs() > 1e-9 * volume {
        Some(format!("{} mm³ instead of {volume}", read.volume()))
    } else if closed(&triangles).is_err() {
        Some("drawn open".to_owned())
    } else if uncrossed(&triangles).is_err() {
        Some("drawn crossed".to_owned())
    } else {
        None
    }
}

/// The edges and the corners a body has.
fn edges_and_corners(body: &Body) -> [usize; 2] {
    [body.edge_names().len(), body.vertex_names().len()]
}

/// A part with a short edge as long as it is asked, its volume then, and the
/// faces, the edges and the corners it has.
struct Shortened {
    what: &'static str,
    made: fn(f64) -> Body,
    volume: fn(f64) -> f64,
    counts: [usize; 3],
}

const SHORTENED: [Shortened; 2] = [
    Shortened {
        what: "a plate with a step in its side",
        made: stepped,
        volume: |short| PLATE + 8.0 * 10.0 * short,
        counts: [8, 18, 12],
    },
    Shortened {
        what: "a shaft with a fin down its side",
        made: finned,
        volume: |short| SHAFT / 2.0 + 4.0 * 10.0 * short,
        counts: [6, 12, 8],
    },
];

/// The plate, the first 8 of its side standing `short` further out.
fn stepped(short: f64) -> Body {
    let corners = [
        [0.0, 0.0],
        [20.0, 0.0],
        [20.0, 16.0],
        [8.0, 16.0],
        [8.0, 16.0 + short],
        [0.0, 16.0 + short],
    ];
    let outline = Contour {
        corners: corners.map(DVec2::from).to_vec(),
        runs: vec![Run::Straight; 6],
    };
    raised(outline, UPRIGHT, 10.0)
}

/// A shaft of radius 10 and 10 long, a fin `short` thick standing 4 out of its
/// wall, which runs all but once round from the one root of it to the other.
fn finned(short: f64) -> Body {
    let half = short / 2.0;
    let root = (100.0 - half * half).sqrt();
    let corners = [[root, half], [root, -half], [14.0, -half], [14.0, half]];
    let round = Run::Round {
        center: DVec2::ZERO,
        turn: TAU - 2.0 * half.atan2(root),
    };
    let outline = Contour {
        corners: corners.map(DVec2::from).to_vec(),
        runs: vec![round, Run::Straight, Run::Straight, Run::Straight],
    };
    raised(outline, UPRIGHT, 10.0)
}

#[test]
fn the_parts_a_wall_touches_a_face_of_open_as_open_cascade_writes_them() {
    let parts = [
        ("box_bored_along_its_floor", 8, PLATE - 80.0 * PI),
        ("box_bored_twice_side_by_side", 8, PLATE - 80.0 * PI),
        ("shaft_bored_along_its_wall", 4, SHAFT - 180.0 * PI),
        ("box_with_a_boss_reaching_its_edge", 8, PLATE + 45.0 * PI),
        ("box_with_a_pocket_reaching_its_edge", 8, PLATE - 45.0 * PI),
        (
            "half_ball_bored_along_its_flat_off_its_middle",
            4,
            half_ball_bored([1.0, 2.5]),
        ),
        (
            "half_ball_bored_along_its_flat_near_its_middle",
            4,
            half_ball_bored([1.0, 1.0]),
        ),
        (
            "half_ball_bored_a_hair_through_its_flat",
            4,
            half_ball_bored([0.99, 2.5]),
        ),
    ];

    let refused: Vec<String> = (parts.iter())
        .map(|&(part, ..)| (part, step::read(fixture(part), 1.0)))
        .filter(|(_, read)| read.is_err())
        .map(|(part, read)| format!("{part}: {}", told(&read)))
        .collect();

    assert!(
        refused.is_empty(),
        "{} of {} parts do not open:\n{}",
        refused.len(),
        parts.len(),
        refused.join("\n")
    );
    for (part, faces, volume) in parts {
        is_sound(part, &alone(part, fixture(part)), faces, volume);
    }
}

#[test]
fn an_edge_a_little_longer_than_the_uncertainty_keeps_both_its_ends() {
    for part in SHORTENED {
        let what = part.what;
        let its_own = declared(&written(what, &(part.made)(1e-6))).to_owned();
        let its_own: f64 = its_own.parse().expect("a number");
        for uncertainty in [its_own, WIDEST] {
            let short = A_LITTLE_LONGER * uncertainty;
            let what = format!("{what}, {short:e} long for {uncertainty:e}");
            let text = declaring(&written(&what, &(part.made)(short)), uncertainty);

            let read = alone(&what, &text);

            let [faces, edges, corners] = part.counts;
            is_sound(&what, &read, faces, (part.volume)(short));
            assert_eq!(edges_and_corners(&read), [edges, corners], "{what}");
        }
    }
}

#[test]
fn a_hole_a_little_further_than_the_uncertainty_from_a_corner_keeps_its_own() {
    let notch = cuboid([12.0, 8.0, -1.0], [21.0, 17.0, 11.0]);
    let away = (3.0 + A_LITTLE_LONGER * WIDEST) * DVec2::ONE.normalize();
    let hole = post((DVec2::new(12.0, 8.0) - away).to_array(), 3.0, -1.0, 11.0);
    let made = (plate().difference(&notch)).and_then(|notched| notched.difference(&hole));
    let what = "a notched plate with a hole by the corner of its notch";
    let text = written(what, &made.expect("the plate is notched and bored"));
    let text = closing_towards(&declaring(&text, WIDEST), DVec3::new(1.0, 1.0, 0.0));

    let read = alone(what, &text);

    is_sound(what, &read, 9, PLATE - 8.0 * 8.0 * 10.0 - 90.0 * PI);
    assert_eq!(edges_and_corners(&read), [20, 12], "{what}");
}

#[test]
fn two_shells_touching_at_a_point_keep_a_vertex_each() {
    let shells = [
        (
            "two boxes",
            boxes_touching_at_a_corner(),
            12,
            PLATE + 64.0,
            [24, 16],
        ),
        (
            "a void reaching the notch of a plate",
            void_reaching_a_notch(),
            15,
            PLATE - 320.0 - 64.0,
            [33, 22],
        ),
    ];

    for (what, text, faces, volume, counts) in shells {
        let read = alone(what, &text);
        is_sound(what, &read, faces, volume);
        assert_eq!(edges_and_corners(&read), counts, "{what}");
    }
}

#[test]
fn a_circle_whose_own_vertex_is_not_on_the_line_or_whose_line_is_missing_stays_refused() {
    let shaft = fixture("shaft_bored_along_its_wall");
    let boss = fixture("box_with_a_boss_reaching_its_edge");
    let wrong = [
        ("its own vertex a micron round the rim", round_the_rim(1e-3)),
        ("its own vertex across the rim", round_the_rim(3.0 * PI)),
        (
            "the line left out round the bore, one way",
            rewritten(shaft, "(#93,#94,#95,#96)", "(#93,#95,#96)"),
        ),
        (
            "the line left out round the bore, both ways",
            rewritten(shaft, "(#93,#94,#95,#96)", "(#93,#95)"),
        ),
        (
            "the rim left out of the boss's plate",
            rewritten(boss, "(#89,#115)", "(#89)"),
        ),
    ];

    let opened: Vec<String> = (wrong.iter())
        .map(|(what, text)| (what, step::read(text, 1.0)))
        .filter(|(_, answered)| answered.is_ok())
        .map(|(what, answered)| format!("{what}: {}", told(&answered)))
        .collect();

    assert!(opened.is_empty(), "{}", opened.join("\n"));
}

#[test]
fn a_circle_whose_own_vertex_is_half_the_tolerance_off_the_line_opens() {
    for off in [-0.5, 0.5] {
        let what = format!("the shaft, {off} tolerances off");
        let read = alone(&what, &round_the_rim(off * TOLERANCE));
        is_sound(&what, &read, 4, SHAFT - 180.0 * PI);
    }
}

#[test]
fn a_circle_whose_own_vertex_is_three_tolerances_off_the_line_stays_refused() {
    for off in [-3.0, 3.0] {
        let answered = step::read(&round_the_rim(off * TOLERANCE), 1.0);
        let refused = Err(Unread::Declined(Declined::Unverified));
        assert!(
            answered == refused,
            "{off} tolerances off: {}",
            told(&answered)
        );
    }
}

#[test]
fn a_pocket_whose_wall_is_divided_by_lines_ending_a_hair_off_its_corners_opens() {
    let ways = [-1.0, 0.0, 1.0];
    let each_end = ways.map(|foot| ways.map(|top| [foot, top])).concat();
    let mut amiss = Vec::new();
    let mut tried = 0;
    for hair in [0.05, 0.6] {
        for (rank, first) in [("first", true), ("last", false)] {
            for one in &each_end {
                for other in &each_end {
                    let off = [one, other].map(|line| line.map(|way| way * hair * TOLERANCE));
                    let answered = step::read(&pocket_whose_dividing_lines_end(off, first), 1.0);
                    tried += 1;
                    if let Some(why) = not_the_pocket(&answered) {
                        amiss.push(format!(
                            "{hair} tolerances off by {one:?} and {other:?}, read {rank}: {why}"
                        ));
                    }
                }
            }
        }
    }

    assert!(
        amiss.is_empty(),
        "{} of {tried} pockets do not open as drawn:\n{}",
        amiss.len(),
        amiss.join("\n")
    );
}
