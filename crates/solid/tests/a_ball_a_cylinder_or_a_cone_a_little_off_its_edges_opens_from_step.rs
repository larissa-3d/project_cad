//! A ball, a cylinder or a cone of a STEP file whose surface is written a
//! little off the edges that bound it opens, as a torus does: a program rounds
//! the numbers of a surface and those of a circle each on its own, and the file
//! says how far apart they may stand.
//!
//! Every body is written by `step_reader/loose_walls.rs` from the circles that
//! bound it, every number in full, and one of its surfaces set off them by the
//! gap: its radius, its place along the axis or across it, or the half angle of
//! a cone. The gap moves no point of the body further than itself, so that the
//! volume read may stand off the closed form of the circles by the gap times
//! the area of the body, and by no more. Its walls count as one face each,
//! however many the file parts them in. The bore each body then takes, of
//! radius 1, runs right through its loose wall and its axis. The walls of a
//! hollow are held to the same, cut into a round block whose own surfaces are on
//! their edges.
//!
//! Closes #1330.
//! - Half a ball of radius 5, in one face and in two, its radius off by
//!   0.000001, 0.00001 and 0.0001 in a file declaring 0.001, opens exact at
//!   261.799387799, within what the gap itself moves —
//!   `half_a_ball_a_little_off_its_edges_opens_in_one_face`,
//!   `half_a_ball_a_little_off_its_edges_opens_in_two_faces`, which move its
//!   centre as well, along the axis and across it
//! - The ball on a neck, off by the same, opens at 589.015299872, within the
//!   same — `a_ball_on_a_neck_opens_a_little_off_its_edges`, its neck off as
//!   well or not
//! - A cylinder of radius 5 and height 10 in two half faces, its axis off by the
//!   same towards 0°, 17°, 30°, 71°, 90° and 133°, opens at 785.398163397,
//!   within the same —
//!   `a_cylinder_in_two_half_faces_opens_whichever_way_its_axis_is_off`; and in
//!   one face all the way round, with a seam or without —
//!   `a_cylinder_in_one_face_opens_whichever_way_its_axis_is_off`
//! - Each body read is closed and uncrossed, and takes a bore — `Loose::amiss`
//!   holds it of every body the tests above and below open;
//!   `the_bodies_open_a_little_off_their_edges_wherever_they_stand` does so
//!   turned and set down off the axes
//! - The same files with the ball or the cylinder off by ten times what they
//!   declare are refused with a reason —
//!   `a_ball_ten_times_further_off_than_the_file_declares_is_refused`,
//!   `a_cylinder_ten_times_further_off_than_the_file_declares_is_refused`
//! - a cone is laid back the same way, which the issue says of it under "What it
//!   does" and leaves out here: a frustum and a cone up to its tip, the radius,
//!   the axis or the half angle off by the same —
//!   `a_frustum_a_little_off_its_edges_opens`,
//!   `a_cone_up_to_its_tip_a_little_off_its_edges_opens`; one all but a cylinder,
//!   whose surface opens the other way within what the file declares, solid and
//!   hollow, keeps the side it faces —
//!   `a_cone_all_but_a_cylinder_opens_where_its_surface_opens_the_other_way`; and
//!   one ten times further off than the file declares is refused, its radius by
//!   the number of an edge of its wall and its axis as a shape the kernel does
//!   not build —
//!   `a_cone_ten_times_further_off_than_the_file_declares_is_refused`
//! - a wall that faces the hollow it bounds is laid back as one that faces out,
//!   which the issue does not tell apart: a pocket of a ball, less than half of
//!   it, half and more, a countersink with a hole going on below it and without,
//!   a hole, blind and through, and a hollow cone —
//!   `a_loose_pocket_of_a_ball_opens_however_much_of_the_ball_it_is`,
//!   `a_loose_countersink_opens_with_a_hole_going_on_below_it_and_without`,
//!   `a_loose_hole_opens_blind_and_through`,
//!   `a_loose_hollow_cone_opens_down_to_its_tip`; ten times further off than the
//!   file declares, in the three tests of the refusals above
//! - What must not break: a file whose axis runs along a diagonal of two world
//!   axes, and is written there an ulp off the axis of its circles, opens as it
//!   did, whichever of the two the kernel then reads its direction by —
//!   `a_loose_cone_opens_along_a_diagonal_whichever_way_its_axis_is_rounded`,
//!   `a_loose_hollow_cone_opens_along_a_diagonal_whichever_way_its_axis_is_rounded`,
//!   `a_loose_cylinder_or_ball_opens_along_a_diagonal_whichever_way_its_axis_is_rounded`,
//!   `a_loose_hole_or_pocket_of_a_ball_opens_along_a_diagonal_whichever_way_its_axis_is_rounded`
//! - What it does: within what the file declares, which is how far the face
//!   moves and not how far the centre of its ball does —
//!   `a_ball_is_laid_back_where_its_centre_moves_far_and_its_face_hardly`,
//!   `a_ball_whose_face_would_move_further_than_the_file_declares_is_not_laid_back`
//! - What it does: the walls are laid back onto the circles that bound them,
//!   where a cylinder or a cone too wide opened at the volume of its own surface
//!   —
//!   `a_cylinder_and_a_frustum_open_at_the_volume_of_their_circles`
//! - What must not break: a file whose surfaces hold their edges is read to the
//!   same numbers as today —
//!   `a_surface_that_holds_its_edges_is_read_to_the_numbers_of_the_file`,
//!   `bodies_whose_surfaces_hold_their_edges_open_and_take_a_bore`
//! - What must not break: an edge further off than the file declares is still
//!   refused, by its number —
//!   `an_edge_further_off_than_the_file_declares_is_refused_by_its_number`
//! - What must not break: two walls of one file that share a surface still share
//!   it once laid back — every test above counts the faces of a wall written in
//!   two halves, on one surface or on two of the same numbers, and
//!   `bodies_whose_surfaces_hold_their_edges_open_and_take_a_bore` those of one
//!   that is not off
//! - What must not break: what the torus reads today —
//!   `a_torus_as_loose_as_opened_before_opens`, and the tests of
//!   `a_part_of_analytic_faces_a_commercial_cad_program_wrote_opens_exact.rs`
//! - What must not break: a cone or a ball off its circles by little more than
//!   the kernel's tolerance, cut by a bore or a plane along a curve that is no
//!   circle, opens at the volume of the body drawn, as it did before its walls
//!   were laid back —
//!   `a_cone_a_hair_off_its_edges_opens_where_a_bore_or_a_plane_crosses_it`,
//!   `a_ball_a_hair_off_its_edges_opens_where_a_bore_crosses_it`
//! - a wall that carries more than circles, a cylinder crossed by a bore or a
//!   ball by a cylinder off its axis, or whose circles no one cylinder goes
//!   through, is never a wrong solid —
//!   `a_loose_wall_a_bore_crosses_opens_right_or_is_refused`,
//!   `a_cylinder_between_two_circles_of_two_radii_opens_right_or_is_refused`

mod step_reader;

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use glam::{DAffine3, DQuat, DVec2, DVec3};
use larissa_solid::brep::Scale;
use larissa_solid::profile::{Contour, Frame, Profile};
use larissa_solid::soundness::{Random, closed, uncrossed};
use larissa_solid::step::{self, Unread};
use larissa_solid::{Body, Declined, Loop};
use step_reader::bent_pipes::Stand;
use step_reader::hand_written::{Head, a_shaft_in_parts};
use step_reader::held::{alone, declaring, faces, instances, is_sound, moved_by_its_place, told};
use step_reader::loose_walls::{
    Kind, Longer, Off, Parted, Rim, Turned, arguments, leaning, loosened, named, number, triple,
};
use step_reader::{carried, turned};

/// What the files declare two points one under, and how far off a surface of
/// theirs stands.
const DECLARED: &str = "1.E-03";
const GAPS: [f64; 3] = [1e-6, 1e-5, 1e-4];
const TEN_TIMES_DECLARED: f64 = 1e-2;

/// The share of a volume the kernel's sums and the arithmetic may differ by.
const WITHIN: f64 = 1e-9;

/// What the tip of a cone is worked out within from where it is placed.
const ROUNDING: f64 = 1e-13;

/// How near its own the centre of a ball of radius 1000 is found from the
/// circles of a wall a few hundredths high.
const LAID_BACK: f64 = 1e-6;

const BORE: f64 = 1.0;
/// The way a bore runs through a body as it is drawn, in degrees from X.
const BORED_TOWARDS: f64 = 20.0;

const TURNS: usize = 3;
const SEED: u64 = 1330;

const ACROSS: [Way; 6] = [
    Way::Towards(0.0),
    Way::Towards(17.0),
    Way::Towards(30.0),
    Way::Towards(71.0),
    Way::Towards(90.0),
    Way::Towards(133.0),
];

const IN_ONE: [Parted; 2] = [Parted::Whole, Parted::Seamed];
const IN_TWO: [Parted; 2] = [Parted::Halved, Parted::HalvedApart];
const IN_ONE_OR_IN_HALVES: [Parted; 2] = [Parted::Whole, Parted::Halved];
const IN_ONE_AND_IN_TWO: [Parted; 4] = [
    Parted::Whole,
    Parted::Seamed,
    Parted::Halved,
    Parted::HalvedApart,
];

/// How a body along a diagonal is parted and off its edges: each way at one of
/// [`GAPS`].
const OFF_A_DIAGONAL: [(Parted, Way, f64); 2] = [
    (Parted::Whole, Way::Wider, 1e-4),
    (Parted::Halved, Way::Towards(71.0), 1e-5),
];
const OFF_A_DIAGONAL_CONE: [(Parted, Way, f64); 3] = [
    OFF_A_DIAGONAL[0],
    OFF_A_DIAGONAL[1],
    (Parted::Seamed, Way::HalfAngle, 1e-6),
];

/// Where a body is drawn coarser than on the origin, a ball some ten times: its
/// bore and the soundness of its drawing are found as much sooner.
const FAR_AWAY: DVec3 = DVec3::new(120.0, -80.0, 40.0);

/// What of a surface is off its edges.
#[derive(Clone, Copy, Debug)]
enum Way {
    Wider,
    Narrower,
    Along,
    /// Across the axis, that many degrees from X.
    Towards(f64),
    /// The half angle of a cone, its far end then off by the whole gap.
    HalfAngle,
}

impl Way {
    fn off(self, gap: f64, shape: &Turned) -> Off {
        let none = Off::default();
        match self {
            Way::Wider => Off {
                radius: gap,
                ..none
            },
            Way::Narrower => Off {
                radius: -gap,
                ..none
            },
            Way::Along => Off {
                moved: DVec3::Z * gap,
                ..none
            },
            Way::Towards(degrees) => Off {
                moved: towards(degrees) * gap,
                ..none
            },
            Way::HalfAngle => {
                let [low, high] = the_last_two_rims(shape);
                let slant = (high.height - low.height).hypot(high.radius - low.radius);
                Off {
                    half_angle: gap / slant,
                    ..none
                }
            }
        }
    }
}

fn towards(degrees: f64) -> DVec3 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    DVec3::new(cos, sin, 0.0)
}

fn the_last_two_rims(shape: &Turned) -> [Rim; 2] {
    *shape.rims.last_chunk().expect("a wall has two rims")
}

/// A body whose surfaces are off its edges, and where it stands.
#[derive(Clone)]
struct Loose {
    what: String,
    shape: Turned,
    parted: Parted,
    off: Vec<Off>,
    gap: f64,
    placed: DAffine3,
    /// Of the axis of its last wall, on a diagonal.
    longer: Option<Longer>,
}

impl Loose {
    /// The last wall of `shape` off its edges, and any other on its own.
    fn new(shape: &Turned, parted: Parted, way: Way, gap: f64) -> Loose {
        let mut off = vec![Off::default(); shape.walls.len()];
        *off.last_mut().expect("a body has walls") = way.off(gap, shape);
        Loose {
            what: format!("{}, {parted:?}, off by {gap:e}, {way:?}", shape.what),
            shape: shape.clone(),
            parted,
            off,
            gap,
            placed: DAffine3::IDENTITY,
            longer: None,
        }
    }

    fn on_its_edges(shape: &Turned, parted: Parted) -> Loose {
        Loose {
            what: format!("{}, {parted:?}, on its edges", shape.what),
            ..Loose::new(shape, parted, Way::Wider, 0.0)
        }
    }

    fn every_wall_off(self) -> Loose {
        let last = *self.off.last().expect("a body has walls");
        Loose {
            what: format!("{}, every wall", self.what),
            off: vec![last; self.off.len()],
            ..self
        }
    }

    fn at_a_few_turns(self) -> Vec<Loose> {
        let mut random = Random::seeded(SEED);
        (1..=TURNS)
            .map(|turn| Loose {
                what: format!("{}, at turn {turn}", self.what),
                placed: Stand::at_random(&mut random).placed,
                ..self.clone()
            })
            .collect()
    }

    /// Its axis along each diagonal of two world axes, that of its loose wall
    /// written an ulp off it either way.
    fn on_every_diagonal(self) -> Vec<Loose> {
        let about = [
            (
                "X",
                DQuat::from_rotation_x as fn(f64) -> DQuat,
                DQuat::IDENTITY,
            ),
            ("Y", DQuat::from_rotation_y, DQuat::IDENTITY),
            (
                "Z",
                DQuat::from_rotation_z,
                DQuat::from_rotation_y(FRAC_PI_2),
            ),
        ];
        let mut bodies = Vec::new();
        for (name, turn, laid) in about {
            for eighths in [1.0, 3.0] {
                for longer in [Longer::First, Longer::Second] {
                    let degrees = 45.0 * eighths;
                    bodies.push(Loose {
                        what: format!(
                            "{}, turned {degrees}° about {name}, its axis longer on the {longer:?}",
                            self.what
                        ),
                        placed: DAffine3::from_quat(turn(FRAC_PI_4 * eighths) * laid),
                        longer: Some(longer),
                        ..self.clone()
                    });
                }
            }
        }
        bodies
    }

    fn text(&self) -> String {
        let text = declaring(&self.shape.written(self.parted, &self.off), DECLARED);
        if self.placed == DAffine3::IDENTITY {
            return text;
        }
        let (_, turn, by) = self.placed.to_scale_rotation_translation();
        let placed = carried(&turned(&text, turn), by);
        let last = self.shape.walls.last().expect("a body has walls");
        match self.longer {
            Some(longer) => leaning(&placed, last.keyword(), longer),
            None => placed,
        }
    }

    fn read(&self) -> Result<Vec<Body>, Unread> {
        step::read(&self.text(), 1.0)
    }

    /// What is wrong with the body its file opens as, or with that body bored:
    /// nothing where it is right.
    fn amiss(&self) -> Option<String> {
        let read = match self.read() {
            Ok(read) => read,
            Err(unread) => return Some(format!("{}: declined for {unread:?}", self.what)),
        };
        let [body] = read.as_slice() else {
            return Some(format!("{}: read as {} solids", self.what, read.len()));
        };
        let (faces, volume) = (self.shape.faces(), self.shape.volume());
        let moved = self.gap * self.shape.area();
        let wrong = wrong_with(body, faces, volume, moved).or_else(|| {
            let height = midway_up_the_last_wall(&self.shape);
            let rod = rod(
                BORE,
                self.placed.transform_point3(DVec3::Z * height),
                self.placed.transform_vector3(towards(BORED_TOWARDS)),
            );
            let left = volume - taken_by_the_bore(&self.shape, height);
            let stretches = self.shape.stretches();
            match body.difference(&rod) {
                Ok(bored) => {
                    let moved = moved + fitted(&bored) * stretches as f64;
                    wrong_with(&bored, faces + stretches, left, moved)
                        .map(|wrong| format!("bored, {wrong}"))
                }
                Err(declined) => Some(format!("not bored, {declined:?}")),
            }
        });
        wrong.map(|wrong| format!("{}: {wrong}", self.what))
    }
}

/// What the two edges a stretch of a bore opens on may move the volume of `body`
/// by: each is fitted within a few of the kernel's tolerances of the wall it
/// crosses, along a bore no longer than the bodies here are wide.
fn fitted(body: &Body) -> f64 {
    const WIDEST: f64 = 10.0;
    let (low, high) = body.bounds().expect("a body has a box");
    let reach = low.abs().max(high.abs()).max_element();
    Scale::of(reach).hair() * TAU * BORE * WIDEST
}

/// What tells `body` from an exact one of so many faces, closed and uncrossed,
/// its volume off `volume` by no more than what its loose wall `moved`.
fn wrong_with(body: &Body, expected: usize, volume: f64, moved: f64) -> Option<String> {
    if !body.is_exact() {
        return Some("not exact".to_owned());
    }
    let within = moved + WITHIN * volume + moved_by_its_place(body, expected);
    let held = body.volume();
    if (held - volume).abs() > within {
        return Some(format!(
            "{held} mm³ instead of {volume}, further off than {within}"
        ));
    }
    let faces = faces("a body read", body);
    if faces != expected {
        return Some(format!("{faces} faces instead of {expected}"));
    }
    let triangles = body.triangles();
    if let Err(open) = closed(&triangles) {
        return Some(format!("drawn open, {open:?}"));
    }
    let crossed = uncrossed(&triangles).err()?;
    Some(format!("drawn crossed, {crossed:?}"))
}

fn none_is_amiss(bodies: &[Loose]) {
    let wrong: Vec<String> = bodies.iter().filter_map(Loose::amiss).collect();
    none_of(&wrong, bodies.len());
}

fn none_of(wrong: &[String], bodies: usize) {
    assert!(
        wrong.is_empty(),
        "{} of {bodies} bodies are amiss:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// `shape` off by each of [`GAPS`] in each of these ways, parted in each of
/// these.
fn a_little_off(shape: &Turned, parted: &[Parted], ways: &[Way]) -> Vec<Loose> {
    let mut bodies = Vec::new();
    for &parted in parted {
        for &way in ways {
            bodies.extend(GAPS.map(|gap| Loose::new(shape, parted, way, gap)));
        }
    }
    bodies
}

/// `shape` along every diagonal, off its edges in each of these ways.
fn on_every_diagonal(shape: &Turned, off: &[(Parted, Way, f64)]) -> Vec<Loose> {
    (off.iter())
        .flat_map(|&(parted, way, gap)| Loose::new(shape, parted, way, gap).on_every_diagonal())
        .collect()
}

fn far_away(bodies: Vec<Loose>) -> Vec<Loose> {
    (bodies.into_iter())
        .map(|body| Loose {
            what: format!("{}, far away", body.what),
            placed: DAffine3::from_translation(FAR_AWAY) * body.placed,
            ..body
        })
        .collect()
}

fn rim(radius: f64, height: f64) -> Rim {
    Rim { radius, height }
}

fn half_a_ball() -> Turned {
    Turned::new(
        "half a ball",
        vec![rim(5.0, 0.0), rim(0.0, 5.0)],
        vec![Kind::Ball(0.0)],
    )
}

/// The part of a ball between its widest circle and another.
fn zone_of_a_ball() -> Turned {
    Turned::new(
        "a zone of a ball",
        vec![rim(5.0, 0.0), rim(3.0, 4.0)],
        vec![Kind::Ball(0.0)],
    )
}

fn ball_on_a_neck() -> Turned {
    let middle = 10.0;
    let neck = rim(2.0, middle - 21.0_f64.sqrt());
    Turned::new(
        "a ball on a neck",
        vec![rim(2.0, 0.0), neck, rim(0.0, middle + 5.0)],
        vec![Kind::Cylinder, Kind::Ball(middle)],
    )
}

fn cylinder() -> Turned {
    Turned::new(
        "a cylinder",
        vec![rim(5.0, 0.0), rim(5.0, 10.0)],
        vec![Kind::Cylinder],
    )
}

fn frustum() -> Turned {
    Turned::new(
        "a frustum",
        vec![rim(5.0, 0.0), rim(3.0, 10.0)],
        vec![Kind::Cone],
    )
}

fn cone_up_to_its_tip() -> Turned {
    Turned::new(
        "a cone up to its tip",
        vec![rim(5.0, 0.0), rim(0.0, 12.0)],
        vec![Kind::Cone],
    )
}

/// Two cones all but cylinders, one narrowing up and one widening, solid and
/// hollow.
fn cones_all_but_cylinders() -> [Turned; 4] {
    let narrowing = || vec![rim(5.0001, 0.0), rim(5.0, 10.0)];
    let widening = || vec![rim(5.0, 0.0), rim(5.0001, 10.0)];
    [
        Turned::new("a rod narrowing a hair", narrowing(), vec![Kind::Cone]),
        Turned::new("a rod widening a hair", widening(), vec![Kind::Cone]),
        Turned::hollow("a hole narrowing a hair", narrowing(), vec![Kind::Cone]),
        Turned::hollow("a hole widening a hair", widening(), vec![Kind::Cone]),
    ]
}

fn pockets_of_a_ball() -> [Turned; 3] {
    [
        Turned::hollow(
            "a pocket of less than half a ball",
            vec![rim(6.0, 0.0), rim(0.0, 4.0)],
            vec![Kind::Ball(-2.5)],
        ),
        Turned::hollow(
            "a pocket of half a ball",
            vec![rim(5.0, 0.0), rim(0.0, 5.0)],
            vec![Kind::Ball(0.0)],
        ),
        Turned::hollow(
            "a pocket of more than half a ball",
            vec![rim(3.0, 0.0), rim(0.0, 9.0)],
            vec![Kind::Ball(4.0)],
        ),
    ]
}

fn countersinks() -> [Turned; 2] {
    [
        Turned::hollow(
            "a countersink",
            vec![rim(6.5, 0.0), rim(2.5, 4.0)],
            vec![Kind::Cone],
        ),
        Turned::hollow(
            "a countersink at the end of a hole",
            vec![rim(2.5, 0.0), rim(2.5, 12.0), rim(6.5, 16.0)],
            vec![Kind::Cylinder, Kind::Cone],
        ),
    ]
}

fn holes() -> [Turned; 2] {
    [
        Turned::hollow(
            "a blind hole",
            vec![rim(3.0, 0.0), rim(3.0, 10.0)],
            vec![Kind::Cylinder],
        ),
        Turned::hollow(
            "a through hole",
            vec![rim(3.0, 0.0), rim(3.0, 16.0)],
            vec![Kind::Cylinder],
        ),
    ]
}

fn hollow_cone_down_to_its_tip() -> Turned {
    Turned::hollow(
        "a hollow cone down to its tip",
        vec![rim(5.0, 0.0), rim(0.0, 12.0)],
        vec![Kind::Cone],
    )
}

/// Bodies whose last wall is a sliver of a ball far wider than they are, each
/// with the centre and the radius of that ball: a zone between two circles, the
/// cap about its pole, and that cap sunk into a block.
fn shallow_walls_of_a_wide_ball() -> [(Turned, DVec3, f64); 3] {
    const WIDE: f64 = 1000.0;
    let deep = |radius: f64| (WIDE * WIDE - radius * radius).sqrt();
    let (over_the_drum, over_the_dish) = (10.0 - deep(10.0), -deep(6.0));
    let on_a_drum = |what, narrow: f64| {
        let head = rim(narrow, over_the_drum + deep(narrow));
        Turned::new(
            what,
            vec![rim(10.0, 0.0), rim(10.0, 10.0), head],
            vec![Kind::Cylinder, Kind::Ball(over_the_drum)],
        )
    };
    let dish = Turned::hollow(
        "a shallow dish",
        vec![rim(6.0, 0.0), rim(0.0, over_the_dish + WIDE)],
        vec![Kind::Ball(over_the_dish)],
    );
    [
        (on_a_drum("a drum under a thin zone", 5.0), over_the_drum),
        (on_a_drum("a drum under a shallow cap", 0.0), over_the_drum),
        (dish, over_the_dish),
    ]
    .map(|(shape, middle)| (shape, DVec3::Z * middle, WIDE))
}

/// `shape` with its last wall alone off its edges, by more than one of the ways
/// a wall is off at once.
fn off_in_its_last_wall(shape: &Turned, parted: Parted, off: Off) -> Loose {
    let mut loose = Loose::on_its_edges(shape, parted);
    loose.what = format!("{}, {parted:?}, {off:?}", shape.what);
    *loose.off.last_mut().expect("a body has walls") = off;
    loose
}

fn every_hollow() -> Vec<Turned> {
    let mut hollows = vec![hollow_cone_down_to_its_tip()];
    hollows.extend(pockets_of_a_ball());
    hollows.extend(countersinks());
    hollows.extend(holes());
    hollows
}

fn every_shape() -> [Turned; 5] {
    [
        half_a_ball(),
        ball_on_a_neck(),
        cylinder(),
        frustum(),
        cone_up_to_its_tip(),
    ]
}

/// A round rod of this radius through `middle` along `along`, past any body here
/// at both its ends.
fn rod(radius: f64, middle: DVec3, along: DVec3) -> Body {
    let u = along.any_orthonormal_vector();
    let foot = Frame {
        origin: middle - along * 20.0,
        u,
        v: along.cross(u),
    };
    let outline = Profile {
        exact: Some((Contour::circle(DVec2::ZERO, radius), Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    Body::default()
        .tool_raised(&outline, foot, along * 40.0)
        .expect("the rod is raised")
}

fn midway_up_the_last_wall(shape: &Turned) -> f64 {
    let [low, high] = the_last_two_rims(shape);
    low.height.midpoint(high.height)
}

/// What a bore through the axis of `shape` and square to it takes out of it at
/// `height`: the length of the body along the bore, summed over rings of its
/// section of one area each.
fn taken_by_the_bore(shape: &Turned, height: f64) -> f64 {
    const RINGS: u32 = 200;
    const SPOKES: u32 = 200;
    let mut lengths = 0.0;
    for ring in 0..RINGS {
        let reach = BORE * ((f64::from(ring) + 0.5) / f64::from(RINGS)).sqrt();
        for spoke in 0..SPOKES {
            let turn = TAU * (f64::from(spoke) + 0.5) / f64::from(SPOKES);
            let (up, aside) = (reach * turn.sin(), reach * turn.cos());
            lengths += shape.across(height + up, aside);
        }
    }
    PI * BORE * BORE * lengths / f64::from(RINGS * SPOKES)
}

/// Holds that each file is refused, for `reason` of its text.
fn each_is_refused(files: &[(String, String)], reason: impl Fn(&str) -> Unread) {
    for (what, text) in files {
        let answered = step::read(text, 1.0);
        assert_eq!(
            answered.as_ref().err(),
            Some(&reason(text)),
            "{what}: {}",
            told(&answered)
        );
    }
}

fn first_straight_edge(text: &str) -> usize {
    let straight = instances(text, "LINE");
    (instances(text, "EDGE_CURVE").into_iter())
        .find(|edge| straight.contains(&named(&arguments(text, *edge)[3])))
        .expect("an edge along a line")
}

fn ten_times_off(shape: &Turned, parted: &[Parted], ways: &[Way]) -> Vec<(String, String)> {
    let mut files = Vec::new();
    for &parted in parted {
        for &way in ways {
            let loose = Loose::new(shape, parted, way, TEN_TIMES_DECLARED);
            files.push((loose.what.clone(), loose.text()));
            for turned in loose.at_a_few_turns() {
                files.push((turned.what.clone(), turned.text()));
            }
        }
    }
    files
}

/// What a body is cut with through its loose wall.
#[derive(Clone, Copy, Debug)]
enum Cut {
    /// A bore of this radius square to the axis, that high and so far beside it.
    Across {
        radius: f64,
        height: f64,
        aside: f64,
    },
    /// A bore of this radius along the axis, so far beside it.
    Upright { radius: f64, aside: f64 },
    /// A plane through the axis that high, leaning so many degrees off level:
    /// it takes what stands above.
    Slant { height: f64, degrees: f64 },
}

impl Cut {
    fn tool(self) -> Body {
        /// Of a rod wider than any body here, whose foot is then a plane.
        const PAST_ANY_BODY: f64 = 30.0;
        let along = towards(BORED_TOWARDS);
        let sideways = DVec3::Z.cross(along);
        match self {
            Cut::Across {
                radius,
                height,
                aside,
            } => rod(radius, DVec3::Z * height + sideways * aside, along),
            Cut::Upright { radius, aside } => rod(radius, sideways * aside, DVec3::Z),
            Cut::Slant { height, degrees } => {
                let up = DQuat::from_axis_angle(sideways, degrees.to_radians()) * DVec3::Z;
                rod(PAST_ANY_BODY, DVec3::Z * height + up * 20.0, up)
            }
        }
    }
}

/// A body cut through its last wall as it is drawn, whose file is then written
/// with that wall off its edges.
struct Drawn {
    what: String,
    shape: Turned,
    body: Body,
}

impl Drawn {
    fn new(shape: &Turned, cut: Cut) -> Drawn {
        let what = format!("{}, {cut:?}", shape.what);
        let whole = alone(&what, &Loose::on_its_edges(shape, Parted::Whole).text());
        let body = (whole.difference(&cut.tool()))
            .unwrap_or_else(|declined| panic!("{what}: not cut, {declined:?}"));
        let drawn = Drawn {
            what,
            shape: shape.clone(),
            body,
        };
        let on_its_edges = alone(&drawn.what, &drawn.text(Off::default()));
        let faces = faces(&drawn.what, &drawn.body);
        is_sound(&drawn.what, &on_its_edges, faces, drawn.body.volume());
        drawn
    }

    /// The file it is written out as, declaring [`DECLARED`].
    fn text(&self, off: Off) -> String {
        let written = step::of(&self.body, 1.0).expect("the body is written out");
        let (before, rest) =
            (written.split_once("UNIT(LENGTH_MEASURE(")).expect("it declares one uncertainty");
        let (_, after) = rest.split_once(')').expect("a measure closes");
        let last = self.shape.walls.last().expect("a body has walls");
        loosened(
            &format!("{before}UNIT(LENGTH_MEASURE({DECLARED}){after}"),
            last.keyword(),
            off,
        )
    }

    fn read(&self, off: Off) -> Result<Vec<Body>, Unread> {
        step::read(&self.text(off), 1.0)
    }

    /// What tells `read` from the body drawn, its volume off by no more than
    /// what the wall `off` its edges moves.
    fn told_from(&self, read: &Body, off: Off) -> Option<String> {
        let [low, high] = the_last_two_rims(&self.shape);
        let slant = (high.height - low.height).hypot(high.radius - low.radius);
        let gap = off.radius.abs() + off.moved.length() + off.half_angle.abs() * slant;
        let (faces, volume) = (faces(&self.what, &self.body), self.body.volume());
        wrong_with(read, faces, volume, gap * self.shape.area())
            .map(|wrong| format!("{}, {off:?}: {wrong}", self.what))
    }
}

/// Holds that each of these, cut as it is drawn and written so far off its
/// edges, opens as the body drawn.
fn each_opens_as_drawn(files: &[(&Turned, Cut, Off)]) {
    let wrong: Vec<String> = (files.iter())
        .filter_map(|&(shape, cut, off)| {
            let drawn = Drawn::new(shape, cut);
            let answered = drawn.read(off);
            match answered.as_deref() {
                Ok([body]) => drawn.told_from(body, off),
                _ => Some(format!("{}, {off:?}: {}", drawn.what, told(&answered))),
            }
        })
        .collect();
    none_of(&wrong, files.len());
}

/// The numbers a file gives the surfaces it is written on: each cylinder, each
/// ball, and the tip and the half angle of each cone, which may be placed
/// anywhere along its axis.
type Numbers = (
    Vec<(DVec3, DVec3, f64)>,
    Vec<(DVec3, f64)>,
    Vec<(DVec3, f64)>,
);

fn numbers(text: &str) -> Numbers {
    let solid = step_reader::read(text).expect("the file reads by its text alone");
    let cones = (instances(text, "CONICAL_SURFACE").into_iter())
        .map(|cone| {
            let cone = arguments(text, cone);
            let seat = arguments(text, named(&cone[1]));
            let [at, axis] = [1, 2].map(|place| triple(&arguments(text, named(&seat[place]))));
            let [radius, half_angle] = [2, 3].map(|place| number(&cone[place]));
            (at - axis * radius / half_angle.tan(), half_angle)
        })
        .collect();
    (solid.cylinders, solid.spheres, cones)
}

#[test]
fn half_a_ball_a_little_off_its_edges_opens_in_one_face() {
    let ways = [
        Way::Wider,
        Way::Narrower,
        Way::Along,
        Way::Towards(0.0),
        Way::Towards(133.0),
    ];

    none_is_amiss(&a_little_off(&half_a_ball(), &IN_ONE, &ways));
}

#[test]
fn half_a_ball_a_little_off_its_edges_opens_in_two_faces() {
    let ways = [
        Way::Wider,
        Way::Narrower,
        Way::Along,
        Way::Towards(0.0),
        Way::Towards(133.0),
    ];

    none_is_amiss(&a_little_off(&half_a_ball(), &IN_TWO, &ways));
}

#[test]
fn a_ball_on_a_neck_opens_a_little_off_its_edges() {
    let ways = [Way::Wider, Way::Narrower, Way::Along, Way::Towards(17.0)];
    let mut bodies = a_little_off(
        &ball_on_a_neck(),
        &[Parted::Whole, Parted::Halved, Parted::HalvedApart],
        &ways,
    );
    let its_neck_too: Vec<Loose> = (bodies.iter())
        .filter(|body| body.parted != Parted::HalvedApart)
        .map(|body| body.clone().every_wall_off())
        .collect();
    bodies.extend(its_neck_too);

    none_is_amiss(&bodies);
}

#[test]
fn a_cylinder_in_two_half_faces_opens_whichever_way_its_axis_is_off() {
    none_is_amiss(&a_little_off(&cylinder(), &IN_TWO, &ACROSS));
}

#[test]
fn a_cylinder_in_one_face_opens_whichever_way_its_axis_is_off() {
    none_is_amiss(&a_little_off(&cylinder(), &IN_ONE, &ACROSS));
}

#[test]
fn a_frustum_a_little_off_its_edges_opens() {
    let ways = [
        Way::Wider,
        Way::Narrower,
        Way::Along,
        Way::HalfAngle,
        Way::Towards(0.0),
        Way::Towards(71.0),
    ];

    none_is_amiss(&a_little_off(&frustum(), &IN_ONE_AND_IN_TWO, &ways));
}

#[test]
fn a_cone_up_to_its_tip_a_little_off_its_edges_opens() {
    let ways = [
        Way::Wider,
        Way::Narrower,
        Way::Along,
        Way::HalfAngle,
        Way::Towards(0.0),
        Way::Towards(71.0),
    ];

    none_is_amiss(&a_little_off(
        &cone_up_to_its_tip(),
        &IN_ONE_AND_IN_TWO,
        &ways,
    ));
}

#[test]
fn a_cone_all_but_a_cylinder_opens_where_its_surface_opens_the_other_way() {
    let mut bodies = Vec::new();
    for shape in cones_all_but_cylinders() {
        for parted in IN_ONE_AND_IN_TWO {
            let other_way = Off {
                half_angle: -2e-5,
                ..Off::default()
            };
            let loose = Loose {
                gap: 2e-4,
                ..off_in_its_last_wall(&shape, parted, other_way)
            };
            bodies.extend(loose.clone().at_a_few_turns());
            bodies.push(loose);
        }
    }

    none_is_amiss(&bodies);
}

#[test]
fn the_bodies_open_a_little_off_their_edges_wherever_they_stand() {
    let mut bodies = Vec::new();
    for shape in every_shape() {
        for parted in [Parted::Whole, Parted::Halved] {
            for way in [Way::Wider, Way::Towards(17.0)] {
                bodies.extend(
                    (GAPS.into_iter())
                        .flat_map(|gap| Loose::new(&shape, parted, way, gap).at_a_few_turns()),
                );
            }
        }
    }

    none_is_amiss(&bodies);
}

#[test]
fn a_loose_cone_opens_along_a_diagonal_whichever_way_its_axis_is_rounded() {
    let mut bodies = Vec::new();
    for cone in [frustum(), cone_up_to_its_tip()] {
        bodies.extend(on_every_diagonal(&cone, &OFF_A_DIAGONAL_CONE));
    }

    none_is_amiss(&bodies);
}

#[test]
fn a_loose_hollow_cone_opens_along_a_diagonal_whichever_way_its_axis_is_rounded() {
    let mut bodies = Vec::new();
    for cone in countersinks()
        .iter()
        .chain([&hollow_cone_down_to_its_tip()])
    {
        bodies.extend(on_every_diagonal(cone, &OFF_A_DIAGONAL_CONE));
    }

    none_is_amiss(&far_away(bodies));
}

#[test]
fn a_loose_cylinder_or_ball_opens_along_a_diagonal_whichever_way_its_axis_is_rounded() {
    let mut bodies = Vec::new();
    for shape in [cylinder(), half_a_ball(), ball_on_a_neck()] {
        bodies.extend(on_every_diagonal(&shape, &OFF_A_DIAGONAL));
    }

    none_is_amiss(&far_away(bodies));
}

#[test]
fn a_loose_hole_or_pocket_of_a_ball_opens_along_a_diagonal_whichever_way_its_axis_is_rounded() {
    let mut bodies = Vec::new();
    for shape in holes().iter().chain(&pockets_of_a_ball()) {
        bodies.extend(on_every_diagonal(shape, &OFF_A_DIAGONAL));
    }

    none_is_amiss(&far_away(bodies));
}

#[test]
fn a_loose_pocket_of_a_ball_opens_however_much_of_the_ball_it_is() {
    let ways = [
        Way::Wider,
        Way::Narrower,
        Way::Along,
        Way::Towards(0.0),
        Way::Towards(133.0),
    ];
    let mut bodies = Vec::new();
    for pocket in pockets_of_a_ball() {
        bodies.extend(far_away(a_little_off(&pocket, &IN_ONE_OR_IN_HALVES, &ways)));
        bodies.push(Loose::new(&pocket, Parted::Whole, Way::Wider, 1e-4));
        bodies.push(Loose::new(&pocket, Parted::Halved, Way::Along, 1e-5));
    }

    none_is_amiss(&bodies);
}

#[test]
fn a_loose_countersink_opens_with_a_hole_going_on_below_it_and_without() {
    let ways = [
        Way::Wider,
        Way::Narrower,
        Way::Along,
        Way::HalfAngle,
        Way::Towards(0.0),
        Way::Towards(71.0),
    ];
    let mut bodies = Vec::new();
    for countersink in countersinks() {
        bodies.extend(a_little_off(&countersink, &IN_ONE_OR_IN_HALVES, &ways));
    }

    none_is_amiss(&bodies);
}

#[test]
fn a_loose_hole_opens_blind_and_through() {
    let ways = [
        Way::Wider,
        Way::Narrower,
        Way::Towards(0.0),
        Way::Towards(17.0),
        Way::Towards(90.0),
    ];
    let mut bodies = Vec::new();
    for hole in holes() {
        bodies.extend(a_little_off(&hole, &IN_ONE_OR_IN_HALVES, &ways));
    }

    none_is_amiss(&bodies);
}

#[test]
fn a_loose_hollow_cone_opens_down_to_its_tip() {
    let ways = [
        Way::Wider,
        Way::Narrower,
        Way::Along,
        Way::HalfAngle,
        Way::Towards(0.0),
        Way::Towards(71.0),
    ];

    none_is_amiss(&a_little_off(
        &hollow_cone_down_to_its_tip(),
        &IN_ONE_OR_IN_HALVES,
        &ways,
    ));
}

#[test]
fn a_ball_is_laid_back_where_its_centre_moves_far_and_its_face_hardly() {
    for (shape, center, radius) in shallow_walls_of_a_wide_ball() {
        for parted in [Parted::Seamed, Parted::Halved, Parted::HalvedApart] {
            for wider in [TEN_TIMES_DECLARED, -TEN_TIMES_DECLARED] {
                let off = Off {
                    radius: wider,
                    moved: DVec3::NEG_Z * wider,
                    half_angle: 0.0,
                };
                let loose = off_in_its_last_wall(&shape, parted, off);

                let body = alone(&loose.what, &loose.text());

                is_sound(&loose.what, &body, shape.faces(), shape.volume());
                let written = step::of(&body, 1.0).expect("the body is written out");
                let (_, balls, _) = numbers(&written);
                assert!(
                    !balls.is_empty()
                        && (balls.iter()).all(|(read, read_radius)| {
                            read.distance(center) <= LAID_BACK
                                && (read_radius - radius).abs() <= LAID_BACK
                        }),
                    "{}: laid on {balls:?}",
                    loose.what
                );
            }
        }
    }
}

#[test]
fn a_ball_whose_face_would_move_further_than_the_file_declares_is_not_laid_back() {
    for (shape, ..) in shallow_walls_of_a_wide_ball() {
        for parted in IN_ONE_AND_IN_TWO {
            for along in [TEN_TIMES_DECLARED, -TEN_TIMES_DECLARED] {
                let loose = off_in_its_last_wall(
                    &shape,
                    parted,
                    Off {
                        moved: DVec3::Z * along,
                        ..Off::default()
                    },
                );
                let (_, of_the_file, _) = numbers(&loose.text());

                let opened = loose.read().unwrap_or_default();

                for body in &opened {
                    let moved = TEN_TIMES_DECLARED * shape.area();
                    let wrong = wrong_with(body, shape.faces(), shape.volume(), moved);
                    assert_eq!(wrong, None, "{}", loose.what);
                    let written = step::of(body, 1.0).expect("the body is written out");
                    let (_, balls, _) = numbers(&written);
                    assert!(
                        balls.iter().all(|ball| of_the_file.contains(ball)),
                        "{}: laid on {balls:?}",
                        loose.what
                    );
                }
            }
        }
    }
}

#[test]
fn a_cylinder_and_a_frustum_open_at_the_volume_of_their_circles() {
    let gap = 1e-4;
    let too_wide = [
        (cylinder(), Way::Wider),
        (frustum(), Way::Wider),
        (frustum(), Way::HalfAngle),
    ];

    for (shape, way) in too_wide {
        for parted in IN_ONE_AND_IN_TWO {
            let loose = Loose::new(&shape, parted, way, gap);
            let body = alone(&loose.what, &loose.text());
            is_sound(&loose.what, &body, shape.faces(), shape.volume());
        }
    }
}

#[test]
fn bodies_whose_surfaces_hold_their_edges_open_and_take_a_bore() {
    let mut bodies = Vec::new();
    for shape in every_shape() {
        for parted in IN_ONE_AND_IN_TWO {
            let on_its_edges = Loose::on_its_edges(&shape, parted);
            bodies.extend(on_its_edges.clone().at_a_few_turns());
            bodies.push(on_its_edges);
        }
    }
    for hollow in every_hollow() {
        let on_its_edges = IN_ONE_AND_IN_TWO.map(|parted| Loose::on_its_edges(&hollow, parted));
        bodies.extend(far_away(on_its_edges.to_vec()));
    }

    none_is_amiss(&bodies);
}

#[test]
fn a_surface_that_holds_its_edges_is_read_to_the_numbers_of_the_file() {
    for shape in every_shape() {
        for gap in [0.0, 1e-9] {
            let way = match shape.what {
                "a ball on a neck" => Way::Wider,
                _ => Way::Towards(17.0),
            };
            let loose = Loose::new(&shape, Parted::Whole, way, gap);
            let text = loose.text();

            let body = alone(&loose.what, &text);

            let written = step::of(&body, 1.0).expect("the body is written out");
            let (cylinders, balls, cones) = numbers(&text);
            let (read_cylinders, read_balls, read_cones) = numbers(&written);
            assert_eq!(read_cylinders, cylinders, "{}", loose.what);
            assert_eq!(read_balls, balls, "{}", loose.what);
            assert_eq!(read_cones.len(), cones.len(), "{}", loose.what);
            for ((tip, half_angle), (read_tip, read_angle)) in cones.iter().zip(&read_cones) {
                assert!(
                    read_tip.distance(*tip) <= ROUNDING
                        && (read_angle - half_angle).abs() <= ROUNDING,
                    "{}: a tip at {read_tip} and {read_angle} instead of {tip} and {half_angle}",
                    loose.what
                );
            }
        }
    }
}

#[test]
fn a_ball_ten_times_further_off_than_the_file_declares_is_refused() {
    let ways = [Way::Wider, Way::Narrower, Way::Towards(17.0)];
    let unsupported = |_: &str| Unread::Declined(Declined::Unsupported);

    let [cap, half, pocket] = pockets_of_a_ball();
    for shape in [half_a_ball(), ball_on_a_neck(), cap, half, pocket] {
        each_is_refused(
            &ten_times_off(&shape, &[Parted::Whole, Parted::Halved], &ways),
            unsupported,
        );
        each_is_refused(
            &ten_times_off(&shape, &[Parted::Halved], &[Way::Along]),
            unsupported,
        );
    }
}

#[test]
fn a_cylinder_ten_times_further_off_than_the_file_declares_is_refused() {
    let ways: Vec<Way> = [Way::Wider, Way::Narrower]
        .into_iter()
        .chain(ACROSS)
        .collect();

    let [blind, through] = holes();
    for shape in [cylinder(), blind, through] {
        each_is_refused(&ten_times_off(&shape, &IN_ONE_AND_IN_TWO, &ways), |text| {
            Unread::CornerOffItsEdges {
                edge: instances(text, "EDGE_CURVE")[0],
            }
        });
    }
}

#[test]
fn a_cone_ten_times_further_off_than_the_file_declares_is_refused() {
    let [countersink, over_a_hole] = countersinks();
    let cones = [
        (frustum(), 0),
        (cone_up_to_its_tip(), 0),
        (hollow_cone_down_to_its_tip(), 0),
        (countersink, 0),
        (over_a_hole, 1),
    ];

    for (shape, foot) in cones {
        let [_, head] = the_last_two_rims(&shape);
        for parted in IN_ONE_AND_IN_TWO {
            let files = |way| ten_times_off(&shape, &[parted], &[way]);
            let first_of_its_foot = |text: &str| {
                let parts = if IN_TWO.contains(&parted) { 2 } else { 1 };
                instances(text, "EDGE_CURVE")[foot * parts]
            };
            let up_to_its_tip = head.radius == 0.0 && parted != Parted::Whole;

            each_is_refused(&files(Way::Wider), |text| Unread::CornerOffItsEdges {
                edge: first_of_its_foot(text),
            });
            each_is_refused(&files(Way::Narrower), |text| Unread::CornerOffItsEdges {
                edge: match up_to_its_tip {
                    true => first_straight_edge(text),
                    false => first_of_its_foot(text),
                },
            });
            each_is_refused(&files(Way::Towards(17.0)), |_| {
                Unread::Declined(Declined::Unsupported)
            });
        }
    }
}

#[test]
fn an_edge_further_off_than_the_file_declares_is_refused_by_its_number() {
    let first_of_its_wall = [
        (half_a_ball(), Parted::Whole, 0),
        (half_a_ball(), Parted::Halved, 0),
        (ball_on_a_neck(), Parted::Whole, 1),
        (ball_on_a_neck(), Parted::Halved, 2),
        (cylinder(), Parted::Whole, 0),
        (cylinder(), Parted::Halved, 0),
        (frustum(), Parted::Whole, 0),
        (frustum(), Parted::Halved, 0),
    ];

    for (shape, parted, edge) in first_of_its_wall {
        for way in [Way::Wider, Way::Narrower, Way::Towards(17.0)] {
            let loose = Loose::new(&shape, parted, way, 1e-3);
            let text = shape.written(parted, &loose.off);
            each_is_refused(&[(loose.what, text)], |text| Unread::EdgeOffItsFaces {
                edge: instances(text, "EDGE_CURVE")[edge],
            });
        }
    }
}

#[test]
fn a_torus_as_loose_as_opened_before_opens() {
    let square = 0.8 * 0.8 * TAU * 2.6;
    let quarter = PI * 0.16 * TAU * (2.2 + 3.2 / (3.0 * PI));
    let volume = 90.0 * PI - (square - quarter);
    let on_its_circles = a_shaft_in_parts(Head::Rounded, &[0.0]);
    assert_eq!(on_its_circles.matches(",2.2,0.8);").count(), 1, "one torus");

    for radii in ["2.2,0.805", "2.2,0.795"] {
        let loose = on_its_circles.replace(",2.2,0.8);", &format!(",{radii});"));
        let what = format!("a torus of {radii}");
        let body = alone(&what, &declaring(&loose, "1.E-02"));
        is_sound(&what, &body, 4, volume);
    }
}

#[test]
fn a_loose_wall_a_bore_crosses_opens_right_or_is_refused() {
    let across = |height, aside| Cut::Across {
        radius: BORE,
        height,
        aside,
    };
    let along_the_axis = Cut::Upright {
        radius: BORE,
        aside: 2.0,
    };
    let bored = [
        (cylinder(), across(5.0, 0.0)),
        (cylinder(), across(5.0, 2.0)),
        (half_a_ball(), across(2.5, 0.0)),
        (half_a_ball(), along_the_axis),
    ];

    let mut wrong = Vec::new();
    for (shape, cut) in &bored {
        let drawn = Drawn::new(shape, *cut);
        for way in [
            Way::Wider,
            Way::Narrower,
            Way::Along,
            Way::Towards(0.0),
            Way::Towards(BORED_TOWARDS),
            Way::Towards(71.0),
        ] {
            for gap in [1e-6, 1e-4, 1e-3, TEN_TIMES_DECLARED] {
                let off = way.off(gap, shape);
                let opened = drawn.read(off).unwrap_or_default();
                wrong.extend(opened.iter().filter_map(|body| drawn.told_from(body, off)));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_cone_a_hair_off_its_edges_opens_where_a_bore_or_a_plane_crosses_it() {
    let (frustum, cone, hollow) = (
        frustum(),
        cone_up_to_its_tip(),
        hollow_cone_down_to_its_tip(),
    );
    let [countersink, _] = countersinks();
    let across = |radius, height, aside| Cut::Across {
        radius,
        height,
        aside,
    };
    let upright = |radius, aside| Cut::Upright { radius, aside };
    let slant = |height, degrees| Cut::Slant { height, degrees };
    let off = |radius, half_angle| Off {
        radius,
        half_angle,
        ..Off::default()
    };

    each_opens_as_drawn(&[
        (&frustum, across(0.3, 2.5, 0.0), off(0.0, 1.96e-9)),
        (&frustum, across(0.5, 5.0, 1.2), off(0.0, -1.96e-9)),
        (&frustum, across(1.2, 2.5, 0.0), off(0.0, 1.96e-9)),
        (&cone, across(0.3, 10.8, 0.0), off(1e-7, 0.0)),
        (&cone, across(0.3, 10.8, 0.0), off(0.0, 7.69e-8)),
        (&cone, across(1.2, 6.0, 0.0), off(2e-8, 0.0)),
        (&cone, across(0.5, 10.8, 0.15), off(-1e-7, 8.55e-9)),
        (&cone, across(1.2, 3.0, 1.1), off(2e-8, -6.15e-9)),
        (&cone, upright(0.3, 2.5), off(-2e-8, 0.0)),
        (&countersink, across(0.3, 3.0, 0.0), off(0.0, 1.77e-8)),
        (&countersink, across(1.2, 2.0, 1.3), off(-2e-8, 7.07e-9)),
        (&countersink, upright(0.8, 4.5), off(0.0, 3.54e-9)),
        (&countersink, slant(2.0, 0.1), off(1e-6, -3.54e-7)),
        (&countersink, slant(3.0, 10.0), off(2e-8, 0.0)),
        (&hollow, across(0.3, 6.0, 0.7), off(0.0, -7.69e-8)),
        (&hollow, across(0.8, 9.0, 0.0), off(1e-7, 0.0)),
        (&hollow, across(1.2, 3.0, 0.0), off(-2e-8, 0.0)),
        (&hollow, upright(0.5, 2.5), off(1e-7, -3.08e-8)),
    ]);
}

#[test]
fn a_ball_a_hair_off_its_edges_opens_where_a_bore_crosses_it() {
    let zone = zone_of_a_ball();
    let across = |radius, height| Cut::Across {
        radius,
        height,
        aside: 0.0,
    };
    let along = |by| Off {
        moved: DVec3::Z * by,
        ..Off::default()
    };

    each_opens_as_drawn(&[
        (&zone, across(0.3, 0.08), along(6e-9)),
        (&zone, across(0.3, 0.2), along(-6e-9)),
        (&zone, across(0.3, 0.2), along(6e-9)),
        (&zone, across(0.5, 0.4), along(-6e-9)),
    ]);
}

#[test]
fn a_cylinder_between_two_circles_of_two_radii_opens_right_or_is_refused() {
    for gap in [1e-6, 1e-5, 1e-4, 1e-3, TEN_TIMES_DECLARED] {
        let shape = Turned {
            rims: vec![rim(5.0, 0.0), rim(5.0 + gap, 10.0)],
            ..cylinder()
        };
        for parted in IN_ONE_AND_IN_TWO {
            let loose = Loose {
                gap,
                ..Loose::on_its_edges(&shape, parted)
            };
            let wrong = (loose.read().unwrap_or_default().iter())
                .find_map(|body| wrong_with(body, 3, shape.volume(), gap * shape.area()));
            assert_eq!(wrong, None, "{parted:?}, a radius off by {gap:e}");
        }
    }
}
