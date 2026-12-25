//! A bent pipe read from a STEP file opens as the solid the file describes
//! wherever it stands and however many times it bends: a rim is drawn once for
//! the two faces it parts, and each of them can be laid out along it.
//!
//! Every pipe is written by `step_reader/bent_pipes.rs`, 5 in radius and bent
//! at a radius of 8, to ten decimals, its volume by Pappus: its section carried
//! along its middle, and a frustum for a reducer. "Opens exact" is what
//! `step_reader/held.rs` holds: the body is exact, encloses that volume, has the
//! faces of the pipe and is drawn closed and uncrossed. Two bends one after the
//! other the same way are one face of a ring, and the pipe has one face fewer.
//!
//! A rim is written as four circles or as the four B-splines NIST's CTC-04
//! writes such a rim as, a few ten-thousandths of a millimetre off the circle,
//! or as two half circles, or two B-splines no further off the circle than the
//! four are. A file of B-splines then declares the uncertainty CTC-04 does, and
//! its rims are to be read as the circle the two faces touch along.
//!
//! Closes #1311.
//! - Each of the four shapes above opens exact at its closed-form volume (by
//!   Pappus), square to the axes and at twenty random turns, with circles for
//!   rims: one bend between two straight pipes —
//!   `a_pipe_bent_once_opens_exact_wherever_it_stands`; one bend ending on a
//!   ball — `a_pipe_bent_once_and_ending_on_a_ball_opens_exact_wherever_it_stands`;
//!   two bends in one plane, turned back as an S is, or the same way as a U
//!   is, its bends following each other or with a straight stretch between
//!   them —
//!   `a_pipe_bent_twice_in_one_plane_opens_exact_wherever_it_stands`,
//!   `a_pipe_bent_twice_the_same_way_in_one_plane_opens_exact_wherever_it_stands`;
//!   two bends in two planes —
//!   `a_pipe_bent_twice_in_two_planes_opens_exact_wherever_it_stands`. The
//!   turns are drawn once for all from one seed, so that a pipe that fails can
//!   be found again
//! - the same, with B-splines for rims, at the same twenty turns —
//!   `the_four_pipes_open_exact_wherever_they_stand_their_rims_written_as_b_splines`,
//!   `a_pipe_bent_twice_the_same_way_opens_exact_wherever_it_stands_its_rims_written_as_b_splines`;
//!   and alone, square to the axes, the rims the reader found no circle of:
//!   between a bend and a ball —
//!   `a_bend_ending_on_a_ball_opens_exact_its_rims_written_as_b_splines`;
//!   between two bends, in one plane or in two —
//!   `two_bends_in_one_plane_or_in_two_open_exact_their_rims_written_as_b_splines`;
//!   and between a bend and a cone, which the issue does not name —
//!   `a_bend_running_on_into_a_reducer_opens_exact_its_rims_written_either_way`
//! - the same, however a rim is written: in two half circles, or in two
//!   B-splines, rather than in four arcs, square to the axes and at the first
//!   few of the same turns —
//!   `the_pipes_open_exact_square_and_at_a_few_turns_their_rims_written_in_two_half_circles`,
//!   `the_pipes_open_exact_square_and_at_a_few_turns_their_rims_written_in_two_b_splines`
//! - Its triangles are closed, uncrossed and enclose that volume within what the
//!   drawing promises — held of each pipe that opens, by `each_opens_exact`,
//!   which every test of this file but one goes through,
//!   `a_pipe_bent_once_opens_exact_wherever_it_stands` and the others; the one
//!   that does not, `a_b_spline_lifted_off_the_rim_a_bend_shares_with_a_ball_or_a_bend_is_declined_by_its_number`,
//!   only reads its files, and holds what each is answered by
//! - found on the way, the three rims that were drawn for one of their two faces
//!   only, each on a pipe nothing else declined: between a straight stretch and a
//!   bend — `a_pipe_running_on_into_a_bend_turned_a_degree_about_it_opens_exact`;
//!   between a bend and a ball —
//!   `a_bend_of_sixty_degrees_turned_a_degree_and_ending_on_a_ball_opens_exact`;
//!   and between two bends —
//!   `two_bends_following_each_other_open_exact_whatever_the_angle_between_their_planes`,
//!   after a straight stretch of 2, since after one of 10 the planes square to
//!   one another opened by luck
//! - found on the way, a rim standing half a turn about the axis of its bend: the
//!   file's rounding has one of its arcs read at half a turn and another at minus
//!   half a turn, which are one angle —
//!   `two_bends_whose_planes_are_five_degrees_apart_open_exact_wherever_they_are_set_down`,
//!   not turned, at four places each declined for that alone
//! - The bent pipes that open today do not break, one of them bored —
//!   `a_pipe_bent_once_square_to_the_axes_opens_exact_bored_or_not`
//! - A rim that is no circle its two faces touch along is still declined, by the
//!   number of its B-spline, where the same rim laid on that circle opens —
//!   `a_b_spline_lifted_off_the_rim_a_bend_shares_with_a_ball_or_a_bend_is_declined_by_its_number`
//! - The rounds read as rings of NIST's parts do not break — no test: here, they
//!   are held in
//!   `a_part_of_analytic_faces_a_commercial_cad_program_wrote_opens_exact.rs`
//!   and `the_forms_nist_s_ctc_04_and_ctc_05_are_written_in_read_from_step.rs`

mod step_reader;

use glam::{DAffine3, DVec3};
use larissa_solid::Body;
use larissa_solid::brep::Scale;
use larissa_solid::soundness::{Random, enclosed};
use larissa_solid::step::{self, Unread};
use step_reader::bent_pipes::{End, Pipe, Stand, Stretch};
use step_reader::hand_written::Arc;
use step_reader::held::{declaring, instances, is_sound, told};

/// The drawing's tolerance, as a share of the reach of a body's own box:
/// `body/drawn.rs`'s, which no public constant gives.
const DRAWN: f64 = 2e-4;

const TURNS: usize = 20;
const A_FEW_TURNS: usize = 5;
const SEED: u64 = 1311;

/// The ball's own axis, square to nothing it stands beside.
const ASLANT: DVec3 = DVec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);

const STRAIGHT: Stretch = Stretch::Straight(10.0);

/// How the rims of a pipe are written: as what, and in how many arcs each.
#[derive(Clone, Copy)]
struct Written {
    rims: Arc,
    arcs: usize,
}

const CIRCLES: Written = Written {
    rims: Arc::Circle,
    arcs: 4,
};
const B_SPLINES: Written = Written {
    rims: Arc::Spline { lifted: 0.0 },
    arcs: 4,
};
const CIRCLES_IN_HALVES: Written = Written { arcs: 2, ..CIRCLES };
const B_SPLINES_IN_HALVES: Written = Written {
    arcs: 2,
    ..B_SPLINES
};

/// The uncertainty CTC-04 declares, which its B-splines keep within.
const LOOSE: &str = "0.005";

/// A pipe, how it stands in its file, and both in a few words.
type Stood = (String, Pipe, Stand);

fn bend(through: f64, turned: f64) -> Stretch {
    Stretch::Bend {
        radius: 8.0,
        through,
        turned,
    }
}

fn pipe(stretches: &[Stretch], last: End) -> Pipe {
    Pipe {
        radius: 5.0,
        bore: None,
        stretches: stretches.to_vec(),
        ends: [End::Flat, last],
    }
}

fn bent_once() -> Pipe {
    pipe(&[STRAIGHT, bend(90.0, 0.0), STRAIGHT], End::Flat)
}

fn bent_once_and_ending_on_a_ball() -> Pipe {
    pipe(&[STRAIGHT, bend(90.0, 0.0)], End::Ball(ASLANT))
}

/// Bent twice, the planes of its bends `apart` degrees apart.
fn bent_twice(apart: f64) -> Pipe {
    pipe(&[STRAIGHT, bend(90.0, 0.0), bend(90.0, apart)], End::Flat)
}

/// Bent twice the same way in one plane, with nothing between its bends: they
/// are one half circle, and one face.
fn bent_twice_the_same_way() -> Pipe {
    pipe(
        &[STRAIGHT, bend(90.0, 0.0), bend(90.0, 0.0), STRAIGHT],
        End::Flat,
    )
}

/// Bent twice the same way in one plane with a straight stretch between its
/// bends, which are then two faces of two rings.
fn bent_twice_the_same_way_with_a_base() -> Pipe {
    let base = Stretch::Straight(6.0);
    let stretches = [STRAIGHT, bend(90.0, 0.0), base, bend(90.0, 0.0), STRAIGHT];
    pipe(&stretches, End::Flat)
}

/// The four shapes the issue names.
fn the_four_pipes() -> Vec<(&'static str, Pipe)> {
    vec![
        ("bent once", bent_once()),
        ("bent, then a ball", bent_once_and_ending_on_a_ball()),
        ("bent twice in one plane", bent_twice(180.0)),
        ("bent twice in two planes", bent_twice(90.0)),
    ]
}

/// The two that bend twice in one plane the same way.
fn the_pipes_bent_the_same_way() -> Vec<(&'static str, Pipe)> {
    vec![
        ("bent twice the same way", bent_twice_the_same_way()),
        (
            "bent twice the same way, a base between",
            bent_twice_the_same_way_with_a_base(),
        ),
    ]
}

fn wherever_they_stand(pipes: &[(&str, Pipe)]) -> Vec<Stood> {
    (pipes.iter())
        .flat_map(|(what, pipe)| wherever_it_stands(what, pipe))
        .collect()
}

fn as_drawn(what: &str, pipe: Pipe) -> Stood {
    (what.to_owned(), pipe, Stand::AS_DRAWN)
}

fn wherever_it_stands(what: &str, pipe: &Pipe) -> Vec<Stood> {
    turned_so_many_times(what, pipe, TURNS)
}

fn turned_so_many_times(what: &str, pipe: &Pipe, turns: usize) -> Vec<Stood> {
    let mut random = Random::seeded(SEED);
    let square = format!("{what}, square to the axes");
    let mut stood = vec![as_drawn(&square, pipe.clone())];
    stood.extend((1..=turns).map(|turn| {
        let stand = Stand::at_random(&mut random);
        (format!("{what}, at turn {turn}"), pipe.clone(), stand)
    }));
    stood
}

fn a_few_turns_of_each_pipe() -> Vec<Stood> {
    (the_four_pipes().into_iter())
        .chain(the_pipes_bent_the_same_way())
        .flat_map(|(what, pipe)| turned_so_many_times(what, &pipe, A_FEW_TURNS))
        .collect()
}

fn file_of(pipe: &Pipe, stand: Stand, written: Written) -> String {
    let text = pipe.written(stand, |_| vec![written.rims; written.arcs]);
    match written.rims {
        Arc::Circle => text,
        Arc::Spline { .. } => declaring(&text, LOOSE),
    }
}

fn each_opens_exact(stood: &[Stood], written: Written) {
    let answered: Vec<_> = (stood.iter())
        .map(|(_, pipe, stand)| step::read(&file_of(pipe, *stand, written), 1.0))
        .collect();
    let declined: Vec<String> = (stood.iter().zip(&answered))
        .filter(|(_, answered)| answered.is_err())
        .map(|((what, ..), answered)| format!("{what}: {}", told(answered)))
        .collect();
    assert!(
        declined.is_empty(),
        "{} of {} pipes do not open:\n{}",
        declined.len(),
        stood.len(),
        declined.join("\n")
    );

    for ((what, pipe, _), read) in stood.iter().zip(answered.iter().flatten()) {
        let [body] = read.as_slice() else {
            panic!("{what}: one pipe read as {} solids", read.len());
        };
        is_sound(what, body, pipe.faces(), pipe.volume());
        is_drawn_within_its_promise(what, body, pipe);
    }
}

/// Holds that the triangles of `body` enclose what `pipe` holds within what the
/// drawing promises over its round faces: each triangle within the drawing's
/// tolerance of its face.
fn is_drawn_within_its_promise(what: &str, body: &Body, pipe: &Pipe) {
    let (low, high) = body.bounds().expect("a body has a box");
    let reach = Scale::of(low.abs().max(high.abs()).max_element()).reach();
    let promised = DRAWN * reach * pipe.round_area();
    let (enclosed, held) = (enclosed(&body.triangles()), pipe.volume());
    assert!(
        (enclosed - held).abs() <= promised,
        "{what}: its triangles enclose {enclosed} mm³ instead of {held}, further off than the \
         {promised} the drawing promises"
    );
}

/// A pipe as it is drawn, one quarter of the rim its first stretch ends on
/// written as a B-spline whose inner poles are `lifted` along the pipe, the
/// file declaring an uncertainty that B-spline keeps the rim within and little
/// more.
fn one_quarter_a_b_spline(pipe: &Pipe, lifted: f64) -> String {
    let text = pipe.written(Stand::AS_DRAWN, |rim| {
        let first = match rim {
            1 => Arc::Spline { lifted },
            _ => Arc::Circle,
        };
        vec![first, Arc::Circle, Arc::Circle, Arc::Circle]
    });
    declaring(&text, "1.E-06")
}

#[test]
fn a_pipe_running_on_into_a_bend_turned_a_degree_about_it_opens_exact() {
    let pipe = pipe(&[STRAIGHT, bend(90.0, 1.0)], End::Flat);

    each_opens_exact(
        &[as_drawn("straight, then bent a quarter turn", pipe)],
        CIRCLES,
    );
}

#[test]
fn a_bend_of_sixty_degrees_turned_a_degree_and_ending_on_a_ball_opens_exact() {
    let pipe = pipe(&[bend(60.0, 1.0)], End::Ball(ASLANT));

    each_opens_exact(&[as_drawn("bent, then a ball", pipe)], CIRCLES);
}

#[test]
fn two_bends_following_each_other_open_exact_whatever_the_angle_between_their_planes() {
    let apart = [1.0, 6.0, 30.0, 37.0, 45.0, 90.0].map(|apart| {
        let pipe = pipe(
            &[Stretch::Straight(2.0), bend(90.0, 0.0), bend(90.0, apart)],
            End::Flat,
        );
        as_drawn(&format!("two bends, their planes {apart}° apart"), pipe)
    });

    each_opens_exact(&apart, CIRCLES);
}

#[test]
fn two_bends_whose_planes_are_five_degrees_apart_open_exact_wherever_they_are_set_down() {
    let pipe = pipe(&[bend(90.0, 0.0), bend(90.0, 5.0)], End::Flat);
    let set_down = [
        DVec3::new(-35.2334470334, -69.8301652151, 30.186894608),
        DVec3::new(0.0, 100.0, 30.0),
        DVec3::new(6.0, 42.0, 24.0),
        DVec3::new(-24.0, -88.0, -92.0),
    ]
    .map(|place| {
        let stand = Stand {
            placed: DAffine3::from_translation(place),
            ..Stand::AS_DRAWN
        };
        (
            format!("two bends set down at {place}"),
            pipe.clone(),
            stand,
        )
    });

    each_opens_exact(&set_down, CIRCLES);
}

#[test]
fn a_pipe_bent_once_opens_exact_wherever_it_stands() {
    each_opens_exact(&wherever_it_stands("bent once", &bent_once()), CIRCLES);
}

#[test]
fn a_pipe_bent_once_and_ending_on_a_ball_opens_exact_wherever_it_stands() {
    let pipe = bent_once_and_ending_on_a_ball();

    each_opens_exact(&wherever_it_stands("bent, then a ball", &pipe), CIRCLES);
}

#[test]
fn a_pipe_bent_twice_in_one_plane_opens_exact_wherever_it_stands() {
    let stood = wherever_it_stands("bent twice, turned back", &bent_twice(180.0));

    each_opens_exact(&stood, CIRCLES);
}

#[test]
fn a_pipe_bent_twice_the_same_way_in_one_plane_opens_exact_wherever_it_stands() {
    let mut stood = wherever_it_stands("bent twice the same way", &bent_twice_the_same_way());
    stood.extend(wherever_it_stands(
        "bent twice the same way, a base between",
        &bent_twice_the_same_way_with_a_base(),
    ));

    each_opens_exact(&stood, CIRCLES);
}

#[test]
fn a_pipe_bent_twice_in_two_planes_opens_exact_wherever_it_stands() {
    let stood = wherever_it_stands("bent twice in two planes", &bent_twice(90.0));

    each_opens_exact(&stood, CIRCLES);
}

#[test]
fn a_pipe_bent_once_square_to_the_axes_opens_exact_bored_or_not() {
    let whole = bent_once();
    let bored = Pipe {
        bore: Some(4.0),
        ..whole.clone()
    };

    each_opens_exact(
        &[as_drawn("whole", whole), as_drawn("bored at 4", bored)],
        CIRCLES,
    );
}

#[test]
fn a_bend_ending_on_a_ball_opens_exact_its_rims_written_as_b_splines() {
    let pipe = pipe(&[bend(90.0, 0.0)], End::Ball(ASLANT));

    each_opens_exact(&[as_drawn("bent, then a ball", pipe)], B_SPLINES);
}

#[test]
fn two_bends_in_one_plane_or_in_two_open_exact_their_rims_written_as_b_splines() {
    let apart = [180.0, 90.0].map(|apart| {
        let pipe = pipe(&[bend(90.0, 0.0), bend(90.0, apart)], End::Flat);
        as_drawn(&format!("two bends, their planes {apart}° apart"), pipe)
    });

    each_opens_exact(&apart, B_SPLINES);
}

#[test]
fn a_bend_running_on_into_a_reducer_opens_exact_its_rims_written_either_way() {
    let reducer = Stretch::Reducer {
        length: 6.0,
        to: 3.0,
    };
    let pipe = pipe(&[bend(90.0, 0.0), reducer], End::Flat);
    let stood = [as_drawn("bent, then a reducer", pipe)];

    each_opens_exact(&stood, CIRCLES);
    each_opens_exact(&stood, B_SPLINES);
}

#[test]
fn the_four_pipes_open_exact_wherever_they_stand_their_rims_written_as_b_splines() {
    each_opens_exact(&wherever_they_stand(&the_four_pipes()), B_SPLINES);
}

#[test]
fn a_pipe_bent_twice_the_same_way_opens_exact_wherever_it_stands_its_rims_written_as_b_splines() {
    let stood = wherever_they_stand(&the_pipes_bent_the_same_way());

    each_opens_exact(&stood, B_SPLINES);
}

#[test]
fn the_pipes_open_exact_square_and_at_a_few_turns_their_rims_written_in_two_half_circles() {
    each_opens_exact(&a_few_turns_of_each_pipe(), CIRCLES_IN_HALVES);
}

#[test]
fn the_pipes_open_exact_square_and_at_a_few_turns_their_rims_written_in_two_b_splines() {
    each_opens_exact(&a_few_turns_of_each_pipe(), B_SPLINES_IN_HALVES);
}

#[test]
fn a_b_spline_lifted_off_the_rim_a_bend_shares_with_a_ball_or_a_bend_is_declined_by_its_number() {
    let shared = [
        ("a ball", pipe(&[bend(90.0, 0.0)], End::Ball(ASLANT))),
        (
            "a bend back",
            pipe(&[bend(90.0, 0.0), bend(90.0, 180.0)], End::Flat),
        ),
    ];

    for (after, pipe) in &shared {
        let text = one_quarter_a_b_spline(pipe, 0.02);
        let splines = instances(&text, "B_SPLINE_CURVE_WITH_KNOTS");
        let answered = step::read(&text, 1.0);
        assert_eq!(splines.len(), 1, "one quarter alone is a B-spline");
        assert_eq!(
            answered.as_ref().err(),
            Some(&Unread::Unheld {
                entity: splines[0],
                keyword: "B_SPLINE_CURVE_WITH_KNOTS".to_owned(),
            }),
            "a rim lifted between a bend and {after}: {}",
            told(&answered)
        );
    }
    for (after, pipe) in &shared {
        let answered = step::read(&one_quarter_a_b_spline(pipe, 0.0), 1.0);
        assert!(
            answered.is_ok(),
            "a rim lifted by nothing between a bend and {after}: {}",
            told(&answered)
        );
    }
}
