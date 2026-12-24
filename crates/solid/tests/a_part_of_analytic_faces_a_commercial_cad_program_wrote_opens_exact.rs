//! A part a commercial CAD program wrote, built of planes, cylinders, cones,
//! spheres and tori only, opens from STEP as one exact body, or is declined by
//! a case that says what is missing.
//!
//! The parts are test parts of the NIST MBE PMI Validation and Conformance
//! Testing Project, courtesy of the National Institute of Standards and
//! Technology. A commercial CAD program exported each; NIST removed which one.
//! NIST states that they can be used without any restrictions, and asks to be
//! credited for them, which this paragraph is. Two are kept here as NIST
//! publishes them, from its AP203 geometry-only set:
//! `tests/fixtures/nist_ctc_01_asme1_rd.stp`, a plate on four feet whose
//! rounds end on one another, and `tests/fixtures/nist_ftc_06_asme1_rd.stp`, a
//! bracket whose posts stand on rounded feet and whose wall has half a ball
//! cut into its top. What each part of the set failed on is held besides on
//! the smallest body that fails the same way, its volume known from arithmetic.
//!
//! The others are read from the folder `LARISSA_NIST_STEP` names, which holds
//! NIST's set as its archive unpacks, by an ignored test that prints what each
//! opens as and how long it took:
//!
//! ```text
//! LARISSA_NIST_STEP=<folder> cargo test -p larissa_solid --test \
//!     a_part_of_analytic_faces_a_commercial_cad_program_wrote_opens_exact -- \
//!     --ignored --nocapture
//! ```
//!
//! Closes #1209.
//! - Each part above opens exact, with its face count, or is declined by a
//!   named case that has its own follow-up issue —
//!   `the_part_nist_published_as_ctc_01_opens_exact`,
//!   `the_part_nist_published_as_ftc_06_opens_exact`; and the others, which are
//!   not kept here, each at its faces and its volume, from NIST's own files —
//!   `the_parts_of_analytic_faces_nist_publishes_open_exact`. Each volume is
//!   held besides to the one OpenCascade reads in the same file. CTC-04's two
//!   files the issue names and STC-08 open at one to three faces fewer than
//!   their files hold: the others are planes and fills, each in an open shell
//!   of its own beside the solid, and none of the solid's. A part that opens
//!   is one the next step takes: the two kept here are bored where the faces
//!   that stopped them meet, and clear of every round —
//!   `the_part_nist_published_as_ctc_01_is_bored_where_its_rounds_meet_and_through_its_boss`,
//!   at (250, -150, -60), where the curve an upright and a lying round meet
//!   along crosses itself on the side of a foot, which the bore parts in two,
//!   and across that edge at another foot, the lying round there being one the
//!   file writes askew by a rounding;
//!   `the_part_nist_published_as_ftc_06_is_bored_at_its_half_ball_round_a_post_and_through_its_slab`,
//!   down through a pole of the ball, both of which its rim runs through, and
//!   up the axis of each post, taking with it the inner equator that bounds the
//!   ring at its foot, a bore beside that axis across the ring being declined
//! - found by a review: a part opens however it is turned in space, at the same
//!   faces and the same volume, a face bounded by whole circles being read on
//!   its own plane and on no other one that holds a chord of them. FTC-06 was
//!   refused at every turn held here, one of them an ulp of its length, and
//!   CTC-01, which lists no such face beside such a plane, at none —
//!   `the_part_nist_published_as_ftc_06_opens_exact_however_it_is_turned`,
//!   `the_part_nist_published_as_ctc_01_opens_exact_however_it_is_turned`;
//!   the part turned is one the next step takes —
//!   `the_part_nist_published_as_ftc_06_is_bored_through_its_slab_however_it_is_turned`;
//!   and on a part of ours, not turned, whose post ends in a disc that a
//!   leaning wall's plane runs through, along any chord of its rim —
//!   `the_flat_end_of_a_post_is_read_flat_whichever_chord_of_its_rim_a_leaning_wall_runs_through`
//! - NIST publishes CTC-04 as AP242 too, a file the issue does not name: it is
//!   of analytic faces as well, and writes rims as B-splines run along two
//!   faces that touch, which #1208 reads. It joins the list once #1208 and
//!   #1209 are both there, at its faces and its volume, which OpenCascade reads
//!   besides — `the_parts_of_analytic_faces_nist_publishes_open_exact`
//! - CTC-04 reads in a time a user can wait for: what made it wait, the walls
//!   faced with one another pair by pair and every pair looked for among them
//!   all, is held on a plate of as many bores —
//!   `a_plate_of_four_times_the_bores_opens_in_less_than_sixteen_times_as_long`;
//!   the time CTC-04 itself takes, read alone, is held under a ceiling fifteen
//!   times as high, for a machine under load, and printed beside the others',
//!   all of them before any part is held, by
//!   `the_parts_of_analytic_faces_nist_publishes_open_exact`
//! - The files are in NIST's public set, "usable without restriction" (see
//!   #1198's decision comment); a test credits NIST — no test: the credit is
//!   the paragraph above
//! - found on the way, in CTC-01's AP242 file: a saved view of the part, which
//!   is a mapped item whose map starts from a camera, places no solid —
//!   `a_saved_view_of_a_solid_does_not_place_it`;
//!   and a solid placed a second time is still declined as one, a saved view
//!   beside it or not —
//!   `a_solid_placed_a_second_time_beside_a_saved_view_is_declined_as_placed`
//! - found on the way, in every version of CTC-01: an edge ends where the curve
//!   it runs on crosses itself, as where two rounds run into one side, and is
//!   read on the passage it takes there —
//!   `two_rounds_running_into_one_side_read_back_from_our_own_file`,
//!   `two_rounds_running_into_one_side_and_slotted_read_back_from_our_own_file`,
//!   whichever way the file runs the edge —
//!   `an_edge_ending_where_its_curve_crosses_itself_reads_back_written_against_its_curve`;
//!   the same body can then be cut across that edge and at the crossing —
//!   `a_bore_across_the_edge_two_rounds_meet_along_cuts_the_body_read_back`
//! - found beside it: an edge that leaves the crossing round one lobe of its
//!   curve and ends on the same crossing runs that lobe alone —
//!   `a_block_whose_two_bores_touch_reads_back_from_our_own_file`,
//!   `a_bore_across_either_lobe_two_bores_meet_along_cuts_the_block_read_back`
//! - found on the way, in FTC-06's AP242 file: a rim written in several arcs,
//!   each on a circle whose centre stands an ulp off the others', is one rim,
//!   round a torus —
//!   `a_rounded_rim_written_in_arcs_an_ulp_apart_reads_exact`
//!   and round a ball —
//!   `a_rim_round_a_ball_written_in_arcs_an_ulp_apart_reads_exact`;
//!   the ball can then be bored through that rim —
//!   `a_bore_through_a_rim_round_a_ball_written_in_arcs_an_ulp_apart_cuts_the_body_read`
//!   and the rounded shaft halved through it, along its axis, every bore tried
//!   across a rounded rim being declined, be that rim in one arc or in several
//!   on one circle —
//!   `a_shaft_whose_rounded_rim_is_written_in_arcs_an_ulp_apart_is_halved_through_that_rim`
//! - found beside it: two equal bores crossing in a block, whose curves are two
//!   ellipses crossing at two points and whose edges each run half an ellipse
//!   from one crossing to the other, read back as the faces and the volume
//!   they were written with, and bored across the crossing —
//!   `two_equal_bores_crossing_read_back_from_our_own_file_are_cut_across_their_crossing`
//! - found on the way, in the drawing of that rim: the angle of a round's
//!   latitude circles is made one only within what the kernel's tolerance
//!   leaves at the round's radius, never within the billionth of a radian the
//!   meridians' is — no test: held beside the drawing of rounds, not here, as
//!   a dome of ours is no part another program wrote, by
//!   `a_very_shallow_dome_cut_along_two_rims_a_hair_apart_is_drawn_closed_uncrossed_and_of_its_volume`
//!   in `a_very_shallow_dome_cut_along_two_rims_a_hair_apart_is_drawn.rs`
//! - found on the way, on CTC-04, FTC-06, FTC-08, STC-06 and STC-08: a ring
//!   bounded by its own inner equator is read; on FTC-06, a ball whose rim runs
//!   through the poles of its axis is; and beside them, a solid that would be read at another volume than its own is
//!   declined — no test: here, each being held on parts of its own in
//!   `a_step_ring_or_ball_whose_chart_is_cut_along_an_edge_reads_exact.rs`, and
//!   the check that declines the last in `src/step/tests.rs`
//! - found on the way, in CTC-01's AP203 files: two walls that are one but for
//!   a rounding in the axis of either, written (1.11e-15, -1, 0) for
//!   (0, -1, 0), are read as one —
//!   `two_walls_one_but_for_a_rounding_in_the_axis_of_either_read_exact`;
//!   and the body read is cut across each of them, across the edge a bore cuts
//!   in one, and across the edges the slot parting them leaves on both, for
//!   they share none —
//!   `two_walls_one_but_for_a_rounding_in_the_axis_of_either_are_cut_across_their_edges`;
//!   and where one of them touches the round it runs into from within, as in
//!   those files, whichever of the two the shell lists first: there the body
//!   read is of the right volume and yet no cut of it is made —
//!   `a_round_touching_another_and_askew_by_a_rounding_is_cut_once_read`
//! - found on the way, in STC-08: a rounded rim whose torus stands 2e-5 off the
//!   circles that bound it, in a file that declares 0.01, is read on the torus
//!   of those circles —
//!   `a_rounded_rim_on_a_torus_a_hair_off_its_circles_reads_exact`;
//!   then halved along its axis —
//!   `a_shaft_whose_rounded_rim_is_on_a_torus_a_hair_off_its_circles_is_halved`;
//!   and a torus further off its circles than the file declares is still
//!   declined —
//!   `a_torus_further_off_its_circles_than_the_file_declares_is_declined`
//! - found beside it: a cylinder, a cone or a ball as far off its circles is
//!   read on no other surface — no test: one bounded by whole circles, a
//!   cylinder or a cone, reads and is cut as #1290 decided, its volume within
//!   what the hair times the wall's area makes; a cylinder written in halves
//!   and a ball are declined as unsupported
//! - found by a review: a half ball cut by a shaft along its
//!   own axis, a hair under its radius, up to its centre, written by us and
//!   read back, is the body that was written — the same volume and faces, a
//!   drawing closed and uncrossed, and no more than a quarter more triangles
//!   than the one written, which is what a ball read about another axis than
//!   its shaft's costs when the ring between them folds and the folds are
//!   taken out over finer and finer drawings —
//!   `a_half_ball_cut_up_to_its_centre_by_a_shaft_a_hair_under_its_radius_reads_back_as_it_was_written`
//!
//! Closes #1328.
//! - FTC-08 AP242 opens exact at the five moves above, with 247 faces and the
//!   volume it has where NIST wrote it: once turned, moved by nothing, a tenth,
//!   three tenths, the whole and one and a half times a move of 960 inches —
//!   `the_part_nist_published_as_ftc_08_opens_exact_wherever_it_is_placed`,
//!   which reads NIST's own file. The parts a gate can afford, and where the
//!   roots of a surface are asked, are told in
//!   `a_part_with_a_torus_opens_wherever_it_stands.rs`

mod step_reader;

use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use glam::{DQuat, DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::soundness::{closed, uncrossed};
use larissa_solid::step::{self, Unread};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Declined, Loop};
use step_reader::hand_written::{self, Head, a_shaft_in_parts};
use step_reader::held::{moved_by_its_place, told};
use step_reader::{carried, turned};

const GROUND: Frame = Frame {
    origin: DVec3::ZERO,
    u: DVec3::X,
    v: DVec3::Y,
};

/// The share of a volume the kernel's sums and the arithmetic may differ by.
const WITHIN: f64 = 1e-9;

/// The block of 100 by 100 by 60 less what its two rounds take off its edges,
/// 100 (1 - PI/4) 10² and 60 (1 - PI/4) 25², what both take off counted once:
/// the integral over x from 0 to 10 of (25 - sqrt(25² - (25 - x)²)) by
/// (10 - sqrt(10² - (10 - x)²)).
const ROUNDED: f64 = 590_144.799_518;

/// `ROUNDED` less a slot 40 deep, 10 wide and 30 high, but for the
/// 10 (1 - PI/4) 10² the round had taken from it.
const SLOTTED: f64 = 578_359.401_354;

/// The block of 80 by 80 by 60 less its two bores, 60 PI 25² and 80 PI 10²,
/// what both take off counted once: the integral over x from 5 to 25 of
/// 4 sqrt(25² - x²) sqrt(10² - (x - 15)²).
const TWICE_BORED: f64 = 252_886.442_934;

/// The block of 80 by 80 by 60 less its two bores of equal radius, 80 PI 10²
/// along Y and 60 PI 10² along Z, what both take off counted once: the two
/// bores meet in a solid of 16 10³ / 3 that the block holds whole.
const EQUALLY_BORED: f64 = 345_351.036_183;

/// The bar of 40 by 60 by 30 less what its round takes off its edge,
/// 60 (1 - PI/4) 10², less the slot 10 wide and 20 deep that runs 15 into it,
/// but for the 10 (1 - PI/4) 10² the round had taken from it, and less the
/// bore: the integral over x from 2 to 8 of
/// 2 sqrt(3² - (x - 5)²) (20 + sqrt(10² - (10 - x)²)).
const BORED_ROUND: f64 = 67_121.760_757;

/// What a slot 20 wide, 6 into the bar and down to 22, takes on both sides of
/// the one of `BORED_ROUND`: 10 times the integral over x from
/// 10 - sqrt(10² - 2²) to 6 of sqrt(10² - (10 - x)²) - 2.
const WIDENED: f64 = 277.678_162;

/// A part as NIST publishes it: what it opens as, and the volume OpenCascade
/// 8.0.2 reads in the same file through FreeCAD 26.3.
struct Published {
    file: &'static str,
    faces: usize,
    volume: f64,
    opencascade: f64,
}

const fn published(file: &'static str, faces: usize, volume: f64, opencascade: f64) -> Published {
    Published {
        file,
        faces,
        volume,
        opencascade,
    }
}

const CTC_01: Published = published(
    "nist_ctc_01_asme1_rd.stp",
    139,
    14_642_817.647_4,
    14_642_823.557_4,
);

const FTC_06: Published = published(
    "nist_ftc_06_asme1_rd.stp",
    144,
    3_323_546.070_8,
    3_323_546.070_8,
);

const FTC_08: Published = published(
    "nist_ftc_08_asme1_ap242-e2.stp",
    247,
    503_633.020_6,
    503_633.020_6,
);

/// The files #1209's table names: CTC-01's three, CTC-04's two, FTC-06's two,
/// FTC-08's two, and STC-06's and STC-08's one each; and CTC-04's AP242 file,
/// which the issue does not name and which joins once #1208 and #1209 are both
/// there.
const PUBLISHED: [Published; 12] = [
    CTC_01,
    published(
        "nist_ctc_01_asme1_ap203.stp",
        139,
        14_642_817.647_4,
        14_642_823.557_4,
    ),
    published(
        "nist_ctc_01_asme1_ap242-e1.stp",
        117,
        14_644_822.627_8,
        14_644_823.305_6,
    ),
    published(
        "nist_ctc_04_asme1_rd.stp",
        517,
        17_519_087.927_6,
        17_519_087.703_8,
    ),
    published(
        "nist_ctc_04_asme1_ap203.stp",
        405,
        17_518_889.110_6,
        17_518_889.001_7,
    ),
    published(
        "nist_ctc_04_asme1_ap242-e1.stp",
        483,
        17_519_780.213_0,
        17_519_780.218_8,
    ),
    FTC_06,
    published(
        "nist_ftc_06_asme1_ap242-e2.stp",
        187,
        3_323_556.500_9,
        3_323_557.223_9,
    ),
    published(
        "nist_ftc_08_asme1_rc.stp",
        270,
        503_592.175_2,
        503_592.175_4,
    ),
    FTC_08,
    published(
        "nist_stc_06_asme1_ap242-e3.stp",
        144,
        3_323_540.520_3,
        3_323_540.520_3,
    ),
    published(
        "nist_stc_08_asme1_ap242-e3.stp",
        270,
        503_592.175_2,
        503_592.178_0,
    ),
];

/// CTC-04, as its files here name it, and the longest any may take to open: in
/// a debug build they take a few seconds, and took over two minutes before
/// #1209.
const CTC_04: &str = "nist_ctc_04_";
const LONGEST: Duration = Duration::from_secs(30);

fn raised(outline: Contour, frame: Frame, travel: DVec3) -> Body {
    raised_round(outline, Vec::new(), frame, travel)
}

fn raised_round(outline: Contour, holes: Vec<Contour>, frame: Frame, travel: DVec3) -> Body {
    let profile = Profile {
        exact: Some((outline, holes)),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    Body::default()
        .tool_raised(&profile, frame, travel)
        .expect("the outline is raised")
}

fn rod(foot: DVec3, (u, v): (DVec3, DVec3), radius: f64, length: f64) -> Body {
    let outline = Contour {
        corners: vec![DVec2::X * radius],
        runs: vec![Run::Round {
            center: DVec2::ZERO,
            turn: TAU,
        }],
    };
    let frame = Frame { origin: foot, u, v };
    raised(outline, frame, u.cross(v) * length)
}

const BORE: f64 = 2.0;

/// A bore along X, through anything within 200 of the origin.
fn bore_along_x((y, z): (f64, f64), radius: f64) -> Body {
    let foot = DVec3::new(-200.0, y, z);
    rod(foot, (DVec3::Y, DVec3::Z), radius, 400.0)
}

/// What `bore_along_x` takes from a body whose matter along X at a height is
/// `matter` long: the sum over the disc, ring by ring.
fn taken_by_the_bore((y, z): (f64, f64), radius: f64, matter: impl Fn(f64, f64) -> f64) -> f64 {
    const RINGS: u32 = 600;
    const SPOKES: u32 = 600;
    let (deep, wide) = (radius / f64::from(RINGS), TAU / f64::from(SPOKES));
    let mut taken = 0.0;
    for ring in 0..RINGS {
        let reach = (f64::from(ring) + 0.5) * deep;
        for spoke in 0..SPOKES {
            let (sin, cos) = ((f64::from(spoke) + 0.5) * wide).sin_cos();
            taken += matter(y + reach * cos, z + reach * sin) * reach * deep * wide;
        }
    }
    taken
}

/// A block of 100 by 100 by 60, its edge along Z at the origin rounded at 25,
/// its edge along Y above it rounded at 10: both rounds end on the side x = 0,
/// so the curve they meet along is a figure of eight crossing itself there, at
/// (0, 25, 50), and the edge runs on it from that crossing to the top.
fn two_rounds_running_into_one_side() -> Body {
    let (radius, beyond) = (25.0, 1.0);
    let block = Contour {
        corners: vec![
            DVec2::new(radius, 0.0),
            DVec2::new(100.0, 0.0),
            DVec2::splat(100.0),
            DVec2::new(0.0, 100.0),
            DVec2::new(0.0, radius),
        ],
        runs: vec![
            Run::Straight,
            Run::Straight,
            Run::Straight,
            Run::Straight,
            Run::Round {
                center: DVec2::splat(radius),
                turn: FRAC_PI_2,
            },
        ],
    };
    let off_the_edge = Contour {
        corners: vec![
            DVec2::new(-beyond, -beyond),
            DVec2::new(10.0, -beyond),
            DVec2::new(10.0, 0.0),
            DVec2::new(0.0, 10.0),
            DVec2::new(-beyond, 10.0),
        ],
        runs: vec![
            Run::Straight,
            Run::Straight,
            Run::Round {
                center: DVec2::splat(10.0),
                turn: -FRAC_PI_2,
            },
            Run::Straight,
            Run::Straight,
        ],
    };
    let down_from_the_top = Frame {
        origin: DVec3::new(0.0, -beyond, 60.0),
        u: DVec3::X,
        v: DVec3::NEG_Z,
    };
    raised(block, GROUND, DVec3::Z * 60.0)
        .difference(&raised(
            off_the_edge,
            down_from_the_top,
            DVec3::Y * (100.0 + 2.0 * beyond),
        ))
        .expect("the edge is rounded")
}

fn slotted(body: &Body) -> Body {
    let slot = Contour::rectangle(DVec2::new(-1.0, 55.0), DVec2::new(40.0, 65.0));
    let floor = Frame {
        origin: DVec3::Z * 30.0,
        ..GROUND
    };
    body.difference(&raised(slot, floor, DVec3::Z * 40.0))
        .expect("the slot is cut")
}

/// How much matter the two rounds leave along X, the slot being elsewhere.
fn along_x_between_the_rounds(y: f64, z: f64) -> f64 {
    let off = |radius: f64, into: f64| radius - (radius.powi(2) - into.max(0.0).powi(2)).sqrt();
    100.0 - off(25.0, 25.0 - y).max(off(10.0, z - 50.0))
}

/// A block of 80 by 80 by 60 about the origin, bored at 25 along Z, then at 10
/// along Y with its axis 15 aside: the second bore touches the first from
/// within along no more than the point (25, 0, 0), where the figure of eight
/// they meet along crosses itself. Each lobe of it is one edge, from that
/// point back to it.
fn a_block_whose_two_bores_touch() -> Body {
    let block = Contour::rectangle(DVec2::splat(-40.0), DVec2::splat(40.0));
    let ground = Frame {
        origin: DVec3::Z * -30.0,
        ..GROUND
    };
    let upright = rod(DVec3::Z * -31.0, (DVec3::X, DVec3::Y), 25.0, 62.0);
    let across = rod(
        DVec3::new(15.0, -41.0, 0.0),
        (DVec3::Z, DVec3::X),
        10.0,
        82.0,
    );
    raised(block, ground, DVec3::Z * 60.0)
        .difference(&upright)
        .and_then(|bored| bored.difference(&across))
        .expect("the block is bored twice")
}

/// How much matter the two bores leave along X, at a height both reach.
fn along_x_beside_the_bores(y: f64, z: f64) -> f64 {
    let upright = (25f64.powi(2) - y.powi(2)).sqrt();
    let across = 15.0 + (10f64.powi(2) - z.powi(2)).sqrt();
    80.0 - upright - upright.max(across)
}

/// A block of 80 by 80 by 60 about the origin, bored at 10 along Y, then at 10
/// along Z through the same point: the two walls are equal cylinders whose
/// axes cross, so they meet along two ellipses, in the planes y = z and
/// y = -z, that cross each other at (10, 0, 0) and (-10, 0, 0). Each edge
/// runs one half of an ellipse, from one crossing to the other.
fn a_block_whose_two_equal_bores_cross() -> Body {
    let block = Contour::rectangle(DVec2::splat(-40.0), DVec2::splat(40.0));
    let ground = Frame {
        origin: DVec3::Z * -30.0,
        ..GROUND
    };
    let along_y = rod(
        DVec3::new(0.0, -41.0, 0.0),
        (DVec3::Z, DVec3::X),
        10.0,
        82.0,
    );
    let along_z = rod(
        DVec3::new(0.0, 0.0, -31.0),
        (DVec3::X, DVec3::Y),
        10.0,
        62.0,
    );
    raised(block, ground, DVec3::Z * 60.0)
        .difference(&along_y)
        .and_then(|bored| bored.difference(&along_z))
        .expect("the block is bored twice")
}

/// How much matter the two equal bores leave along X, at a height both reach:
/// the bore along Y is open for |x| under the root of 10² - z², the bore along
/// Z for |x| under the root of 10² - y², and the wider of the two counts.
fn along_x_beside_the_equal_bores(y: f64, z: f64) -> f64 {
    let nearer = y.abs().min(z.abs());
    80.0 - 2.0 * (10f64.powi(2) - nearer.powi(2)).sqrt()
}

/// A bar of 40 by 60 by 30 whose edge along Y above the side x = 0 is rounded
/// at 10, bored upright at 3 through the round, then slotted across it beside
/// the bore: the round is two faces of one wall, and the bore cuts an edge in
/// one of them.
fn a_round_bored_and_parted_by_a_slot() -> Body {
    let section = Contour {
        corners: vec![
            DVec2::ZERO,
            DVec2::new(40.0, 0.0),
            DVec2::new(40.0, 30.0),
            DVec2::new(10.0, 30.0),
            DVec2::new(0.0, 20.0),
        ],
        runs: vec![
            Run::Straight,
            Run::Straight,
            Run::Straight,
            Run::Round {
                center: DVec2::new(10.0, 20.0),
                turn: FRAC_PI_2,
            },
            Run::Straight,
        ],
    };
    let across = Frame {
        v: DVec3::Z,
        ..GROUND
    };
    let bore = rod(
        DVec3::new(5.0, -15.0, -1.0),
        (DVec3::X, DVec3::Y),
        3.0,
        40.0,
    );
    let slot = a_slot_across_the_round((-40.0, -30.0), 15.0, 10.0);
    raised(section, across, DVec3::Y * -60.0)
        .difference(&bore)
        .and_then(|bored| bored.difference(&slot))
        .expect("the bar is bored and slotted")
}

/// A slot from above, down to `floor`, running `into` the bar from its side.
fn a_slot_across_the_round((from, to): (f64, f64), into: f64, floor: f64) -> Body {
    let outline = Contour::rectangle(DVec2::new(-1.0, from), DVec2::new(into, to));
    let frame = Frame {
        origin: DVec3::Z * floor,
        ..GROUND
    };
    raised(outline, frame, DVec3::Z * 30.0)
}

/// How much matter the round and the bore leave along X, at a height above 20
/// and away from the slot.
fn along_x_through_the_bored_round(y: f64, z: f64) -> f64 {
    let round = 10.0 - (10f64.powi(2) - (z - 20.0).powi(2)).sqrt();
    let half = (3f64.powi(2) - (y + 15.0).powi(2)).max(0.0).sqrt();
    let bored = 5.0 + half - (5.0 - half).max(round);
    40.0 - round - if half > 0.0 { bored.max(0.0) } else { 0.0 }
}

/// `text` with the axis of its `rank`-th cylinder of radius 10 written a
/// rounding askew, as CTC-01's AP203 files write it.
fn askew(text: &str, rank: usize) -> String {
    let named = |number: &str| {
        let head = format!("{number}=");
        text.lines()
            .find(|line| line.starts_with(&head))
            .expect("the entity is written")
    };
    let wall = text
        .lines()
        .filter(|line| line.contains("=CYLINDRICAL_SURFACE(") && line.ends_with(",10.0);"))
        .nth(rank)
        .expect("the wall is written");
    let seat = wall.split(',').nth(1).expect("it names its seat");
    let axis = named(seat).split(',').nth(2).expect("it names its axis");
    let leaning = format!("{axis}=DIRECTION('',(1.11E-15,-1.,0.));");
    text.replace(named(axis), &leaning)
}

/// `text` with the faces of its shell listed from the last to the first.
fn listed_backwards(text: &str) -> String {
    let opening = "=CLOSED_SHELL('',(";
    let (before, rest) = text.split_once(opening).expect("a shell is written");
    let (faces, after) = rest.split_once(')').expect("its list closes");
    let turned: Vec<&str> = faces.split(',').rev().collect();
    format!("{before}{opening}{}){after}", turned.join(","))
}

/// An ulp of 9.2, the height the rim of `a_shaft_in_parts` stands at.
const ULP: f64 = 1.8e-15;

/// A rim in two arcs, the second an ulp high or an ulp low, and in four.
const RIMS_AN_ULP_APART: [&[f64]; 3] = [
    &[0.0, ULP],
    &[0.0, -ULP],
    &[ULP, -ULP, 2.0 * ULP, -2.0 * ULP],
];

/// The faces `a_shaft_in_parts` is written in, and its volume: the shaft of
/// radius 3 up to 10 less the corner its round takes, a square of 0.8 less its
/// quarter disc carried round the axis, or up to 9.2 with the ball of radius 5
/// on it, 9 of its height left.
fn shaft_as_drawn(head: Head, parts: usize) -> (usize, f64) {
    match head {
        Head::Rounded => {
            let square = 0.8 * 0.8 * TAU * 2.6;
            let quarter = PI * 0.16 * TAU * (2.2 + 3.2 / (3.0 * PI));
            (2 + 2 * parts, 90.0 * PI - (square - quarter))
        }
        Head::Ball => (1 + 2 * parts, 82.8 * PI + 162.0 * PI),
    }
}

/// The radii the torus of a rounded rim is written with, 2.2 and 0.8 being
/// those of the circles that bound it: its tube wider or narrower by 2e-5, its
/// ring narrower, and both at once, the ring narrower and the tube wider, as
/// STC-08 writes it.
const TORI_A_HAIR_OFF: [&str; 4] = [
    "2.2,0.80002",
    "2.2,0.79998",
    "2.19998,0.8",
    "2.19998,0.80002",
];

/// The rounded shaft of `a_shaft_in_parts` on tori of `radii`, in a file that
/// declares `uncertainty`.
fn on_tori(radii: &str, uncertainty: &str, parts: usize) -> String {
    let text = a_shaft_in_parts(Head::Rounded, &vec![0.0; parts]);
    assert_eq!(text.matches(",2.2,0.8);").count(), parts, "a torus a part");
    assert!(text.contains("LENGTH_MEASURE(1.E-07)"));
    text.replace(",2.2,0.8);", &format!(",{radii});")).replace(
        "LENGTH_MEASURE(1.E-07)",
        &format!("LENGTH_MEASURE({uncertainty})"),
    )
}

/// Every half of a body beyond the plane y = 0 its axis stands in.
fn beyond_the_axis() -> Body {
    let half = Contour::rectangle(DVec2::new(-20.0, 0.0), DVec2::splat(20.0));
    let under = Frame {
        origin: DVec3::NEG_Z * 20.0,
        ..GROUND
    };
    raised(half, under, DVec3::Z * 40.0)
}

/// How much matter the ball on its neck holds along X, the neck up to 9.2 and
/// the ball about 13.2 above.
fn along_x_through_the_neck(y: f64, z: f64) -> f64 {
    let square = if z <= 9.2 {
        9.0
    } else {
        25.0 - (13.2 - z).powi(2)
    };
    2.0 * (square - y * y).sqrt()
}

/// A plate 1 thick through which `bores` holes of radius 1 are bored, twenty
/// to a row.
fn a_plate_of_bores(bores: u32) -> Body {
    let holes = (0..bores)
        .map(|rank| DVec2::new(f64::from(rank % 20), f64::from(rank / 20)) * 3.0)
        .map(|center| Contour::circle(center, 1.0))
        .collect();
    let far = DVec2::new(59.0, f64::from(bores.div_ceil(20)) * 3.0 - 1.0);
    let outline = Contour::rectangle(DVec2::splat(-2.0), far);
    raised_round(outline, holes, GROUND, DVec3::Z)
}

fn faces(body: &Body) -> usize {
    let numbered = (0..body.faces_end())
        .filter(|&face| body.has_face(face))
        .count();
    numbered + body.pieces().len()
}

fn is_sound(what: &str, body: &Body, expected_faces: usize, expected_volume: f64) {
    assert!(body.is_exact(), "{what}: not exact");
    assert_eq!(faces(body), expected_faces, "{what}: its faces");
    let volume = body.volume();
    assert!(
        (volume - expected_volume).abs() <= WITHIN * expected_volume,
        "{what}: {volume} mm³ instead of {expected_volume}"
    );
    let triangles = body.triangles();
    assert_eq!(closed(&triangles), Ok(()), "{what}: drawn open");
    assert_eq!(uncrossed(&triangles), Ok(()), "{what}: drawn crossed");
}

/// `body` is the part as it is known, and within a millionth of its volume the
/// one OpenCascade reads: OpenCascade sums its volumes by approximation, up to
/// 4e-7 of the part away from the arithmetic of these.
fn is_as_published(part: &Published, body: &Body) {
    is_sound(part.file, body, part.faces, part.volume);
    assert!(
        (body.volume() - part.opencascade).abs() <= 1e-6 * part.opencascade,
        "{}: {} mm³, OpenCascade reads {}",
        part.file,
        body.volume(),
        part.opencascade
    );
}

fn spans(what: &str, body: &Body, low: DVec3, high: DVec3) {
    let (from, to) = body.bounds().expect("the part holds matter");
    assert!(
        (from - low).abs().max_element() <= 1e-6 && (to - high).abs().max_element() <= 1e-6,
        "{what}: spans {from} to {to}, not {low} to {high}"
    );
}

/// `body` cut by `tool` is sound, has `more` faces and is `taken` lighter: the
/// matter taken is held by itself, to a millionth of a mm³, for a share of the
/// whole part would hide a bore of a wrong shape.
fn is_bored(what: &str, body: &Body, tool: &Body, more: usize, taken: f64) {
    let bored = body
        .difference(tool)
        .unwrap_or_else(|declined| panic!("{what}: {declined:?}"));
    is_sound(what, &bored, faces(body) + more, body.volume() - taken);
    let gone = body.volume() - bored.volume();
    assert!(
        (gone - taken).abs() <= 1e-6,
        "{what}: {gone} mm³ taken instead of {taken}"
    );
}

/// The integral of `along` over `from` to `to`, its midpoints crowded towards
/// both ends, where a round or the edge of a bore runs up steeply.
fn summed((from, to): (f64, f64), along: impl Fn(f64) -> f64) -> f64 {
    const PARTS: u32 = 100_000;
    let (half, step) = ((to - from) / 2.0, PI / f64::from(PARTS));
    (0..PARTS)
        .map(|part| ((f64::from(part) + 0.5) * step).sin_cos())
        .map(|(sin, cos)| along(from + half * (1.0 - cos)) * half * sin * step)
        .sum()
}

/// What an upright bore about (`x`, `y`) takes from CTC-01 beside the foot
/// that stands past x = 250, `y` counted from the middle of the part. Up to
/// 250 the plate is 50 thick, its underside running down to the foot along a
/// round of 10 about the line x = 240, z = -60, and it ends in y on a round of
/// 25 about the upright through (225, 150); past 250 the foot is 100 deep, and
/// the plate goes on beyond that round.
fn taken_beside_the_foot(x: f64, y: f64) -> f64 {
    let chord = |at: f64| (BORE.powi(2) - (at - x).powi(2)).max(0.0).sqrt();
    let round = |radius: f64, into: f64| (radius.powi(2) - into.powi(2)).max(0.0).sqrt();
    let plate = summed((x - BORE, 250f64.min(x + BORE)), |at| {
        let end = 150.0 - round(25.0, at - 225.0);
        let wide = (y + chord(at)).min(end) - (y - chord(at));
        wide.max(0.0) * (60.0 - round(10.0, at - 240.0))
    });
    let foot = summed((250.0, 250f64.max(x + BORE)), |at| 2.0 * chord(at) * 100.0);
    plate + foot
}

/// What a bore of radius 2 along Y, on the rim of FTC-06's half ball, takes:
/// the wall is 97.79 high, and a ball of radius 12.7 centred on its top is cut
/// out of it. Summed ring by ring about the upright through that centre, the
/// share of each ring the bore covers being an arc.
fn taken_at_the_rim_of_the_half_ball() -> f64 {
    let (rim, top) = (12.7f64, 97.79);
    let covered = |ring: f64| {
        let cos = (ring.powi(2) + rim.powi(2) - BORE.powi(2)) / (2.0 * ring * rim);
        2.0 * ring * cos.clamp(-1.0, 1.0).acos()
    };
    let hollow = |ring: f64| (rim.powi(2) - ring.powi(2)).max(0.0).sqrt();
    summed((rim - BORE, rim), |ring| {
        covered(ring) * (top - hollow(ring))
    }) + summed((rim, rim + BORE), |ring| covered(ring) * top)
}

/// What a blind bore of `radius` takes from under one of FTC-06's posts, on the
/// post's own axis and up to `top`: the post, of radius 11.43, and round it
/// what the slab, 31.75 thick, and the foot hold, the foot running up from the
/// slab to the post, 3.175 higher, along the inner side of a ring of radii
/// 14.605 and 3.175.
fn taken_from_under_a_post(radius: f64, top: f64) -> f64 {
    let (post, ring, tube) = (11.43f64, 14.605, 3.175f64);
    let foot = summed((post, radius), |at| {
        TAU * at * (31.75 + tube - (tube.powi(2) - (ring - at).powi(2)).max(0.0).sqrt())
    });
    PI * post.powi(2) * top + foot
}

fn exported(body: &Body) -> String {
    step::of(body, 1.0).expect("a body of ours is written")
}

fn alone(what: &str, text: &str) -> Body {
    let read = step::read(text, 1.0);
    let mut bodies = read.unwrap_or_else(|unread| panic!("{what}: not read, {unread:?}"));
    assert_eq!(bodies.len(), 1, "{what}: one solid read as several");
    bodies.remove(0)
}

/// `text` with every edge written from its end to its start, against its curve,
/// and run by each loop the other way: the same solid.
fn against_the_curves(text: &str) -> String {
    let other = |sense: &str| match sense {
        ".T." => ".F.",
        ".F." => ".T.",
        _ => panic!("{sense} is no sense"),
    };
    let turned = |line: &str| {
        let fields: Vec<&str> = line.trim_end_matches(");").split(',').collect();
        match fields[..] {
            [name, start, end, curve, sense] if name.contains("=EDGE_CURVE(") => {
                format!("{name},{end},{start},{curve},{});", other(sense))
            }
            [name, start, end, edge, sense] if name.contains("=ORIENTED_EDGE(") => {
                format!("{name},{start},{end},{edge},{});", other(sense))
            }
            _ => line.to_owned(),
        }
    };
    text.lines().map(turned).collect::<Vec<_>>().join("\n")
}

/// How many edges of `text` run on a B-spline from a vertex back to the same.
fn edges_back_to_their_start(text: &str) -> usize {
    let is_a_spline = |curve: &str| {
        text.lines()
            .any(|line| line.starts_with(&format!("{curve}=B_SPLINE_CURVE")))
    };
    text.lines()
        .filter(|line| line.contains("=EDGE_CURVE("))
        .filter(|line| {
            let fields: Vec<&str> = line.split(',').collect();
            fields[1] == fields[2] && is_a_spline(fields[3])
        })
        .count()
}

/// Entities written after those of a file, numbered far past them.
#[derive(Default)]
struct Added {
    written: usize,
    data: String,
}

impl Added {
    fn add(&mut self, entity: &str) -> usize {
        self.written += 1;
        let number = 900_000 + self.written;
        self.data += &format!("#{number}={entity};\n");
        number
    }

    fn seat(&mut self, origin: DVec3) -> usize {
        let DVec3 { x, y, z } = origin;
        let point = self.add(&format!("CARTESIAN_POINT('',({x:?},{y:?},{z:?}))"));
        self.add(&format!("AXIS2_PLACEMENT_3D('',#{point},$,$)"))
    }

    /// A saved view of `shape`, entity for entity as CTC-01's AP242 file writes
    /// its own.
    fn saved_view(&mut self, (shape, context): (usize, usize)) {
        let eye = self.seat(DVec3::splat(9.0));
        let corner = self.seat(DVec3::splat(-9.0));
        let sheet = self.add(&format!("PLANAR_BOX('MBD_0',18.,18.,#{corner})"));
        let center = self.add("CARTESIAN_POINT('',(0.,0.,0.))");
        let volume = self.add(&format!(
            "VIEW_VOLUME(.PARALLEL.,#{center},30.,0.,.F.,0.,.F.,.F.,#{sheet})"
        ));
        let camera = self.add(&format!("CAMERA_MODEL_D3('MBD_0',#{eye},#{volume})"));
        let map = self.add(&format!("REPRESENTATION_MAP(#{camera},#{shape})"));
        let onto = self.seat(DVec3::ZERO);
        let item = self.add(&format!("MAPPED_ITEM('',#{map},#{onto})"));
        self.add(&format!(
            "(CHARACTERIZED_OBJECT(*,*)CHARACTERIZED_REPRESENTATION()DRAUGHTING_MODEL()\
             REPRESENTATION('MBD_0',(#{camera},#{item}),#{context}))"
        ));
    }

    /// `shape` placed a second time, 40 further along X.
    fn second_placement(&mut self, (shape, context): (usize, usize)) {
        let from = self.seat(DVec3::ZERO);
        let map = self.add(&format!("REPRESENTATION_MAP(#{from},#{shape})"));
        let onto = self.seat(DVec3::X * 40.0);
        let item = self.add(&format!("MAPPED_ITEM('',#{map},#{onto})"));
        self.add(&format!("SHAPE_REPRESENTATION('',(#{item}),#{context})"));
    }

    fn to(self, text: &str) -> String {
        let (before, after) = text.rsplit_once("ENDSEC;").expect("the data closes");
        format!("{before}{}ENDSEC;{after}", self.data)
    }
}

/// The number of the representation holding the solid, and of its context.
fn shape_and_context(text: &str) -> (usize, usize) {
    let record = (text.split(';'))
        .find(|record| record.contains("=ADVANCED_BREP_SHAPE_REPRESENTATION("))
        .expect("a representation holds the solid")
        .trim();
    let (shape, rest) = record.split_once('=').expect("it is numbered");
    let (_, context) = rest.rsplit_once(',').expect("it names a context");
    let number = |name: &str| {
        name.trim_matches(['#', ')'])
            .parse()
            .expect("an instance number")
    };
    (number(shape), number(context))
}

#[test]
fn a_saved_view_of_a_solid_does_not_place_it() {
    let shaft = hand_written::cylinder();
    let (shaft_faces, shaft_volume) = (3, 20.0 * PI);
    is_sound(
        "the shaft alone",
        &alone("the shaft alone", &shaft),
        shaft_faces,
        shaft_volume,
    );
    let mut added = Added::default();
    added.saved_view(shape_and_context(&shaft));

    let read = alone("the shaft and a saved view of it", &added.to(&shaft));

    is_sound(
        "the shaft and a saved view of it",
        &read,
        shaft_faces,
        shaft_volume,
    );
}

#[test]
fn a_solid_placed_a_second_time_beside_a_saved_view_is_declined_as_placed() {
    let shaft = hand_written::cylinder();
    let shape = shape_and_context(&shaft);
    let mut placed = Added::default();
    placed.second_placement(shape);
    let mut seen_then_placed = Added::default();
    seen_then_placed.saved_view(shape);
    seen_then_placed.second_placement(shape);
    let mut placed_then_seen = Added::default();
    placed_then_seen.second_placement(shape);
    placed_then_seen.saved_view(shape);

    for (scene, added) in [
        ("no view", placed),
        ("the view first", seen_then_placed),
        ("the placement first", placed_then_seen),
    ] {
        let read = step::read(&added.to(&shaft), 1.0);

        assert_eq!(
            read.map(|bodies| bodies.len()),
            Err(Unread::PlacedSolids),
            "{scene}: a shaft placed 40 further is not declined as placed"
        );
    }
}

#[test]
fn two_rounds_running_into_one_side_read_back_from_our_own_file() {
    let body = two_rounds_running_into_one_side();
    is_sound("the body exported", &body, 8, ROUNDED);

    let read = alone("the body read back", &exported(&body));

    is_sound("the body read back", &read, 8, ROUNDED);
}

#[test]
fn two_rounds_running_into_one_side_and_slotted_read_back_from_our_own_file() {
    let body = slotted(&two_rounds_running_into_one_side());
    is_sound("the body exported", &body, 13, SLOTTED);

    let read = alone("the body read back", &exported(&body));

    is_sound("the body read back", &read, 13, SLOTTED);
}

#[test]
fn a_bore_across_the_edge_two_rounds_meet_along_cuts_the_body_read_back() {
    let rounded = two_rounds_running_into_one_side();
    let slotted = slotted(&rounded);
    for (shape, body, faces, volume) in [
        ("the two rounds", rounded, 8, ROUNDED),
        ("the two rounds slotted", slotted, 13, SLOTTED),
    ] {
        let read = alone(shape, &exported(&body));
        for (place, at) in [
            ("across the edge", (13.0, 57.0)),
            ("where the curve crosses itself", (25.0, 50.0)),
        ] {
            let what = format!("{shape}, bored {place}");
            let left = volume - taken_by_the_bore(at, BORE, along_x_between_the_rounds);

            let bored = read
                .difference(&bore_along_x(at, BORE))
                .unwrap_or_else(|declined| panic!("{what}: {declined:?}"));

            is_sound(&what, &bored, faces + 1, left);
        }
    }
}

#[test]
fn a_block_whose_two_bores_touch_reads_back_from_our_own_file() {
    let body = a_block_whose_two_bores_touch();
    is_sound("the block exported", &body, 9, TWICE_BORED);
    let text = exported(&body);
    assert_eq!(
        edges_back_to_their_start(&text),
        2,
        "each lobe is no longer written as one edge from the crossing back to it"
    );

    let read = alone("the block read back", &text);

    is_sound("the block read back", &read, 9, TWICE_BORED);
}

#[test]
fn a_bore_across_either_lobe_two_bores_meet_along_cuts_the_block_read_back() {
    let read = alone(
        "the block read back",
        &exported(&a_block_whose_two_bores_touch()),
    );
    for (place, at) in [
        ("across one lobe", (15.0, 7.5)),
        ("across the other lobe", (-15.0, 7.5)),
        ("where the lobes cross", (0.0, 0.0)),
    ] {
        let what = format!("the block bored {place}");
        let left = TWICE_BORED - taken_by_the_bore(at, BORE, along_x_beside_the_bores);

        let bored = read
            .difference(&bore_along_x(at, BORE))
            .unwrap_or_else(|declined| panic!("{what}: {declined:?}"));

        is_sound(&what, &bored, 11, left);
    }
}

#[test]
fn two_equal_bores_crossing_read_back_from_our_own_file_are_cut_across_their_crossing() {
    let body = a_block_whose_two_equal_bores_cross();
    is_sound("the block exported", &body, 10, EQUALLY_BORED);

    let read = alone("the block read back", &exported(&body));

    is_sound("the block read back", &read, 10, EQUALLY_BORED);
    let at = (0.0, 0.0);
    let left = EQUALLY_BORED - taken_by_the_bore(at, BORE, along_x_beside_the_equal_bores);
    let bored = read
        .difference(&bore_along_x(at, BORE))
        .unwrap_or_else(|declined| panic!("the block bored across the crossing: {declined:?}"));
    is_sound("the block bored across the crossing", &bored, 12, left);
}

#[test]
fn an_edge_ending_where_its_curve_crosses_itself_reads_back_written_against_its_curve() {
    for (what, body, faces, volume) in [
        (
            "the two rounds",
            two_rounds_running_into_one_side(),
            8,
            ROUNDED,
        ),
        (
            "the block bored twice",
            a_block_whose_two_bores_touch(),
            9,
            TWICE_BORED,
        ),
    ] {
        let text = against_the_curves(&exported(&body));

        is_sound(what, &alone(what, &text), faces, volume);
    }
}

fn reads_as_drawn(head: Head, hairs: &[f64]) {
    let what = format!("{head:?}, its rim in arcs {hairs:?} off");
    let (faces, volume) = shaft_as_drawn(head, hairs.len());

    let read = alone(&what, &a_shaft_in_parts(head, hairs));

    is_sound(&what, &read, faces, volume);
}

#[test]
fn a_rounded_rim_written_in_arcs_an_ulp_apart_reads_exact() {
    reads_as_drawn(Head::Rounded, &[0.0; 2]);
    for hairs in RIMS_AN_ULP_APART {
        reads_as_drawn(Head::Rounded, hairs);
    }
}

#[test]
fn a_rim_round_a_ball_written_in_arcs_an_ulp_apart_reads_exact() {
    reads_as_drawn(Head::Ball, &[0.0; 2]);
    for hairs in RIMS_AN_ULP_APART {
        reads_as_drawn(Head::Ball, hairs);
    }
}

#[test]
fn a_bore_through_a_rim_round_a_ball_written_in_arcs_an_ulp_apart_cuts_the_body_read() {
    let (at, radius) = ((1.0, 9.2), 0.3);
    let taken = taken_by_the_bore(at, radius, along_x_through_the_neck);
    for hairs in RIMS_AN_ULP_APART {
        let what = format!("a ball, its rim in arcs {hairs:?} off, bored");
        let (faces, volume) = shaft_as_drawn(Head::Ball, hairs.len());
        let read = alone(&what, &a_shaft_in_parts(Head::Ball, hairs));

        let bored = read
            .difference(&bore_along_x(at, radius))
            .unwrap_or_else(|declined| panic!("{what}: {declined:?}"));

        is_sound(&what, &bored, faces + 1, volume - taken);
    }
}

#[test]
fn a_shaft_whose_rounded_rim_is_written_in_arcs_an_ulp_apart_is_halved_through_that_rim() {
    let beyond = beyond_the_axis();
    for hairs in RIMS_AN_ULP_APART {
        let what = format!("a rounded shaft, its rim in arcs {hairs:?} off, halved");
        let (faces, volume) = shaft_as_drawn(Head::Rounded, hairs.len());
        let read = alone(&what, &a_shaft_in_parts(Head::Rounded, hairs));

        let halved = read
            .difference(&beyond)
            .unwrap_or_else(|declined| panic!("{what}: {declined:?}"));

        is_sound(&what, &halved, faces + 1, volume / 2.0);
    }
}

#[test]
fn two_walls_one_but_for_a_rounding_in_the_axis_of_either_read_exact() {
    let text = exported(&a_round_bored_and_parted_by_a_slot());
    is_sound("as written", &alone("as written", &text), 13, BORED_ROUND);

    for (what, rank) in [("the first wall askew", 0), ("the second wall askew", 1)] {
        let read = alone(what, &askew(&text, rank));

        is_sound(what, &read, 13, BORED_ROUND);
    }
}

#[test]
fn two_walls_one_but_for_a_rounding_in_the_axis_of_either_are_cut_across_their_edges() {
    let text = exported(&a_round_bored_and_parted_by_a_slot());
    let wider = a_slot_across_the_round((-45.0, -25.0), 6.0, 22.0);
    for (which, text) in [
        ("as written", text.clone()),
        ("the first wall askew", askew(&text, 0)),
        ("the second wall askew", askew(&text, 1)),
    ] {
        let read = alone(which, &text);
        for (place, at) in [
            ("the wall that is bored", (-6.0, 25.0)),
            ("the edge that bore cuts in it", (-17.0, 26.0)),
            ("the wall past the slot", (-50.0, 25.0)),
        ] {
            let what = format!("{which}, bored across {place}");
            let left = BORED_ROUND - taken_by_the_bore(at, BORE, along_x_through_the_bored_round);

            let bored = read
                .difference(&bore_along_x(at, BORE))
                .unwrap_or_else(|declined| panic!("{what}: {declined:?}"));

            is_sound(&what, &bored, 14, left);
        }
        let what = format!("{which}, slotted wider across the edges of the slot");

        let widened = read
            .difference(&wider)
            .unwrap_or_else(|declined| panic!("{what}: {declined:?}"));

        is_sound(&what, &widened, 19, BORED_ROUND - WIDENED);
    }
}

#[test]
fn a_round_touching_another_and_askew_by_a_rounding_is_cut_once_read() {
    let text = exported(&slotted(&two_rounds_running_into_one_side()));
    for (order, text) in [
        ("listed as we write it", text.clone()),
        ("listed backwards", listed_backwards(&text)),
    ] {
        for (which, text) in [
            ("as written", text.clone()),
            ("the first wall askew", askew(&text, 0)),
            ("the second wall askew", askew(&text, 1)),
        ] {
            let what = format!("{order}, {which}");
            let read = alone(&what, &text);
            is_sound(&what, &read, 13, SLOTTED);
            for (place, at) in [
                ("across the edge the rounds meet along", (13.0, 57.0)),
                ("where the rounds touch", (25.0, 50.0)),
                ("across the wall before the slot", (40.0, 55.0)),
                ("across the wall past the slot", (80.0, 55.0)),
            ] {
                let what = format!("{what}, bored {place}");
                let left = SLOTTED - taken_by_the_bore(at, BORE, along_x_between_the_rounds);

                let bored = read
                    .difference(&bore_along_x(at, BORE))
                    .unwrap_or_else(|declined| panic!("{what}: {declined:?}"));

                is_sound(&what, &bored, 14, left);
            }
        }
    }
}

/// Every torus a hair off its circles, on a shaft in one part, two and four,
/// in a file as uncertain as STC-08's and in one a hundred times less so: what
/// each is, its text, the faces it is drawn in and its volume.
fn shafts_on_tori_a_hair_off() -> Vec<(String, String, usize, f64)> {
    let mut shafts = Vec::new();
    for radii in TORI_A_HAIR_OFF {
        for uncertainty in ["1.E-02", "1.E-04"] {
            for parts in [1, 2, 4] {
                let (faces, volume) = shaft_as_drawn(Head::Rounded, parts);
                let what = format!("a torus of {radii}, in {parts}, {uncertainty} declared");
                let text = on_tori(radii, uncertainty, parts);
                shafts.push((what, text, faces, volume));
            }
        }
    }
    shafts
}

#[test]
fn a_rounded_rim_on_a_torus_a_hair_off_its_circles_reads_exact() {
    for (what, text, faces, volume) in shafts_on_tori_a_hair_off() {
        is_sound(&what, &alone(&what, &text), faces, volume);
    }
}

#[test]
fn a_shaft_whose_rounded_rim_is_on_a_torus_a_hair_off_its_circles_is_halved() {
    let beyond = beyond_the_axis();
    for (what, text, faces, volume) in shafts_on_tori_a_hair_off() {
        let read = alone(&what, &text);

        let halved = read
            .difference(&beyond)
            .unwrap_or_else(|declined| panic!("{what}, halved: {declined:?}"));

        is_sound(&what, &halved, faces + 1, volume / 2.0);
    }
}

#[test]
fn a_torus_further_off_its_circles_than_the_file_declares_is_declined() {
    let (faces, volume) = shaft_as_drawn(Head::Rounded, 2);
    for (radii, uncertainty) in [
        ("2.2,0.80002", "1.E-07"),
        ("2.2,0.80002", "1.E-05"),
        ("2.19998,0.80002", "1.E-05"),
        ("2.2,0.8002", "1.E-04"),
        ("2.2,0.82", "1.E-02"),
    ] {
        let what = format!("{uncertainty} declared, on its circles");
        let on_its_circles = alone(&what, &on_tori("2.2,0.8", uncertainty, 2));
        is_sound(&what, &on_its_circles, faces, volume);

        let read = step::read(&on_tori(radii, uncertainty, 2), 1.0);

        assert!(
            matches!(
                read,
                Err(Unread::Declined(Declined::Unsupported) | Unread::EdgeOffItsFaces { .. })
            ),
            "a torus of {radii}, {uncertainty} declared: {:?}",
            read.map(|bodies| bodies.iter().map(Body::volume).collect::<Vec<_>>())
        );
    }
}

#[test]
fn a_plate_of_four_times_the_bores_opens_in_less_than_sixteen_times_as_long() {
    let opening = |bores: u32| -> Duration {
        let text = exported(&a_plate_of_bores(bores));
        let started = Instant::now();
        let read = alone("the plate", &text);
        let took = started.elapsed();
        assert_eq!(faces(&read), 6 + bores as usize, "{bores} bores");
        took
    };

    let runs: Vec<[Duration; 2]> = (0..3).map(|_| [opening(80), opening(320)]).collect();

    let [few, many] = [0, 1].map(|size| runs.iter().map(|run| run[size]).min().unwrap());
    assert!(many < few * 16, "80 bores in {few:?}, 320 in {many:?}");
}

/// The radius of the ball below, about the origin, and the ball.
const BALL: f64 = 5.0;
const WHOLE_BALL: f64 = 4.0 * PI / 3.0 * BALL * BALL * BALL;

/// How far under the ball's radius each shaft below stands: 4e-4 first, where a
/// read that folds the ring between the two walls fails soonest, so that a run
/// that fails ends there; then 2e-4, 1e-5 and 1e-6, which it fails at later, and
/// 1e-2, past the band where the drawing of such a cut is crossed.
const HAIRS_UNDER_THE_BALL: [f64; 5] = [4e-4, 2e-4, 1e-5, 1e-6, 1e-2];

/// The half ball y >= 0 of radius 5, its sphere's axis along Z: the half disc
/// on the side of x, turned half a turn about Z.
fn half_a_ball_about_z() -> Body {
    let sampled: Vec<DVec2> = (0..=32)
        .map(|step| DVec2::from_angle(-FRAC_PI_2 + PI * f64::from(step) / 32.0) * BALL)
        .collect();
    let half = Contour {
        corners: vec![DVec2::new(0.0, -BALL), DVec2::new(0.0, BALL)],
        runs: vec![
            Run::Round {
                center: DVec2::ZERO,
                turn: PI,
            },
            Run::Straight,
        ],
    };
    let profile = Profile {
        exact: Some((half, Vec::new())),
        sampled: Loop::straight(&sampled),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let frame = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Z,
    };
    let along_v = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    Body::default()
        .tool_turned(&profile, frame, &Turn::of(along_v, PI, 0.0, &profile))
        .expect("the half ball is turned")
}

/// The half ball y >= 0 of radius 5 less a shaft along Z from z = -10 up to its
/// centre, `hair` under its radius.
fn half_a_ball_less_a_shaft(hair: f64) -> Body {
    let half = half_a_ball_about_z();
    let outline = Contour::circle(DVec2::ZERO, BALL - hair);
    let frame = Frame {
        origin: DVec3::Z * -BALL * 2.0,
        u: DVec3::X,
        v: DVec3::Y,
    };
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let shaft = half
        .tool_raised(&profile, frame, DVec3::Z * BALL * 2.0)
        .expect("the shaft raises");
    half.difference(&shaft).expect("the half ball is cut")
}

/// What `half_a_ball_less_a_shaft` leaves: the quarter of the ball above its
/// centre, and half the ring the shaft leaves of the ball under it, between
/// z = -a and 0 outside the wall, a = sqrt(r^2 - (r - h)^2): half of
/// 2 PI a^3 / 3.
fn left_by_the_shaft(hair: f64) -> f64 {
    let reach = (hair * (2.0 * BALL - hair)).sqrt();
    WHOLE_BALL / 4.0 + PI * reach.powi(3) / 3.0
}

#[test]
fn a_half_ball_cut_up_to_its_centre_by_a_shaft_a_hair_under_its_radius_reads_back_as_it_was_written()
 {
    for hair in HAIRS_UNDER_THE_BALL {
        let what = format!("the half ball less a shaft {hair:e} under its radius, read back");
        let written = half_a_ball_less_a_shaft(hair);
        let drawn = written.triangles().len();

        let read = alone(&what, &exported(&written));

        let redrawn = read.triangles().len();
        assert!(
            redrawn <= drawn + drawn / 4,
            "{what}: drawn in {redrawn} triangles, where the body written is drawn in {drawn}"
        );
        is_sound(&what, &read, 4, left_by_the_shaft(hair));
    }
}

#[test]
fn the_part_nist_published_as_ctc_01_opens_exact() {
    let part = alone("CTC-01", include_str!("fixtures/nist_ctc_01_asme1_rd.stp"));

    is_as_published(&CTC_01, &part);
    let (low, high) = (
        DVec3::new(-400.0, -225.0, -100.0),
        DVec3::new(400.0, 225.0, 50.0),
    );
    spans("CTC-01", &part, low, high);
}

#[test]
fn the_part_nist_published_as_ctc_01_is_bored_where_its_rounds_meet_and_through_its_boss() {
    let part = alone("CTC-01", include_str!("fixtures/nist_ctc_01_asme1_rd.stp"));
    let upright = |x: f64, y: f64| {
        let foot = DVec3::new(x, y, -200.0);
        rod(foot, (DVec3::X, DVec3::Y), BORE, 400.0)
    };

    is_bored(
        "CTC-01, where the curve of its two rounds crosses itself",
        &part,
        &upright(250.0, -150.0),
        2,
        taken_beside_the_foot(250.0, 150.0),
    );
    is_bored(
        "CTC-01, across the edge its two rounds meet along, the lying one askew",
        &part,
        &upright(247.0, 138.0),
        2,
        taken_beside_the_foot(247.0, 138.0),
    );
    is_bored(
        "CTC-01, through its boss, 100 of matter clear of every round",
        &part,
        &upright(0.0, 0.0),
        1,
        PI * BORE.powi(2) * 100.0,
    );
}

#[test]
fn the_part_nist_published_as_ftc_06_opens_exact() {
    let part = alone("FTC-06", include_str!("fixtures/nist_ftc_06_asme1_rd.stp"));

    is_as_published(&FTC_06, &part);
    let (low, high) = (
        DVec3::new(-152.4, 0.0, -247.65),
        DVec3::new(152.4, 97.79, 0.0),
    );
    spans("FTC-06", &part, low, high);
}

#[test]
fn the_part_nist_published_as_ftc_06_is_bored_at_its_half_ball_round_a_post_and_through_its_slab() {
    let part = alone("FTC-06", include_str!("fixtures/nist_ftc_06_asme1_rd.stp"));
    let up = |x: f64, z: f64, radius: f64, top: f64| {
        let foot = DVec3::new(x, -50.0, z);
        rod(foot, (DVec3::Z, DVec3::X), radius, 50.0 + top)
    };

    is_bored(
        "FTC-06, through the pole on the rim of its half ball",
        &part,
        &up(0.0, -3.175, BORE, 150.0),
        1,
        taken_at_the_rim_of_the_half_ball(),
    );
    for x in [114.3, -114.3] {
        is_bored(
            &format!("FTC-06, from under the post at x = {x}, wider than the post"),
            &part,
            &up(x, -107.95, 13.0, 40.0),
            2,
            taken_from_under_a_post(13.0, 40.0),
        );
    }
    is_bored(
        "FTC-06, through its slab, 31.75 of matter clear of every round",
        &part,
        &up(0.0, -180.0, BORE, 150.0),
        1,
        PI * BORE.powi(2) * 31.75,
    );
}

/// Turns about (3, -5, 8), in radians. The first moves no corner of a part 300
/// away by more than an ulp of where it stands.
const TURNS: [f64; 7] = [1e-16, 1e-12, 1e-3, 0.4, 1.1, 1.9, 2.8];

fn turn_by(angle: f64) -> DQuat {
    DQuat::from_axis_angle(DVec3::new(3.0, -5.0, 8.0).normalize(), angle)
}

/// How far the volume of `body` may move as the part is turned: its walls'
/// area by how far the turn's own arithmetic and the 17 digits it is written
/// with move a wall, under 16 ulp of the furthest corner.
fn moved_by_a_rounding(body: &Body) -> f64 {
    let area: f64 = (0..body.faces_end())
        .filter_map(|face| body.area_of(face))
        .sum();
    let (low, high) = body.bounds().expect("the part holds matter");
    let furthest = low.abs().max(high.abs()).length();
    area * 16.0 * f64::EPSILON * furthest
}

/// The part of `text` reads as `part` does however it is turned.
fn opens_alike_turned(part: &Published, text: &str) {
    let unturned = alone(part.file, text);
    let within = moved_by_a_rounding(&unturned);
    for angle in TURNS {
        let what = format!("{} turned by {angle:?}", part.file);
        let body = alone(&what, &turned(text, turn_by(angle)));
        is_sound(&what, &body, part.faces, part.volume);
        let off = body.volume() - unturned.volume();
        assert!(
            off.abs() <= within,
            "{what}: {off:e} mm³ off, not {within:e}"
        );
    }
}

#[test]
fn the_part_nist_published_as_ctc_01_opens_exact_however_it_is_turned() {
    opens_alike_turned(&CTC_01, include_str!("fixtures/nist_ctc_01_asme1_rd.stp"));
}

#[test]
fn the_part_nist_published_as_ftc_06_opens_exact_however_it_is_turned() {
    opens_alike_turned(&FTC_06, include_str!("fixtures/nist_ftc_06_asme1_rd.stp"));
}

#[test]
fn the_part_nist_published_as_ftc_06_is_bored_through_its_slab_however_it_is_turned() {
    let text = include_str!("fixtures/nist_ftc_06_asme1_rd.stp");
    for angle in TURNS {
        let what = format!("FTC-06 turned by {angle:?}, through its slab");
        let turn = turn_by(angle);
        let foot = turn * DVec3::new(0.0, -50.0, -180.0);
        let tool = rod(foot, (turn * DVec3::Z, turn * DVec3::X), BORE, 200.0);

        let part = alone(&what, &turned(text, turn));

        is_bored(&what, &part, &tool, 1, PI * BORE.powi(2) * 31.75);
    }
}

/// A block 40 wide and 20 high with a post of radius 6 standing on it, 35 up
/// along Z. One side of the block leans at 45 degrees over its upper 10, and
/// its plane goes on through the chord of the post's rim that runs from
/// `from` to `to`, in radians. Beside the block, its volume but for the post.
fn a_post_beside_a_leaning_wall(from: f64, to: f64) -> (Body, f64) {
    const RADIUS: f64 = 6.0;
    let middle = (from + to) / 2.0;
    let far = RADIUS * ((to - from) / 2.0).cos();
    let corners = [
        DVec2::new(-15.0, 0.0),
        DVec2::new(far + 25.0, 0.0),
        DVec2::new(far + 25.0, 10.0),
        DVec2::new(far + 15.0, 20.0),
        DVec2::new(-15.0, 20.0),
    ];
    let away = DVec3::new(middle.cos(), middle.sin(), 0.0);
    let along = away.cross(DVec3::Z);
    let side = Frame {
        origin: along * -20.0,
        u: away,
        v: DVec3::Z,
    };
    let block = raised(Contour::straight(corners.to_vec()), side, along * 40.0);
    let post = rod(DVec3::Z * 10.0, (DVec3::X, DVec3::Y), RADIUS, 25.0);
    let whole = block.union(&post).expect("the post stands on the block");
    let volume = 40.0 * (20.0 * (far + 40.0) - 50.0) + PI * RADIUS.powi(2) * 15.0;
    (whole, volume)
}

#[test]
fn the_flat_end_of_a_post_is_read_flat_whichever_chord_of_its_rim_a_leaning_wall_runs_through() {
    let twelfths = (0..12).flat_map(|from| (from + 1..12).map(move |to| (from, to)));
    for (from, to) in twelfths.filter(|(from, to)| to - from <= 6) {
        let what = format!("a wall through the chord from {from} to {to} twelfths of the rim");
        let [start, end] = [from, to].map(|twelfth| f64::from(twelfth) * TAU / 12.0);
        let (part, volume) = a_post_beside_a_leaning_wall(start, end);

        let read = alone(&what, &exported(&part));

        is_sound(&what, &read, 9, volume);
        let bore = rod(DVec3::Z * -10.0, (DVec3::X, DVec3::Y), BORE, 100.0);
        is_bored(&what, &read, &bore, 1, PI * BORE.powi(2) * 35.0);
    }
}

fn step_files_under(folder: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("{} is not read: {error}", folder.display()));
    let mut found: Vec<PathBuf> = entries
        .map(|entry| entry.expect("an entry of the folder").path())
        .flat_map(|path| match path.extension() {
            _ if path.is_dir() => step_files_under(&path),
            Some(kind) if kind == "stp" => vec![path],
            _ => Vec::new(),
        })
        .collect();
    found.sort();
    found
}

/// The text of the one of `files` named `name`.
fn text_of(files: &[PathBuf], name: &str) -> String {
    let path = (files.iter())
        .find(|path| path.file_name().is_some_and(|file| file == name))
        .unwrap_or_else(|| panic!("the folder holds no {name}"));
    let bytes = std::fs::read(path).expect("the file is read");
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
#[ignore = "reads NIST's parts that open, from the folder LARISSA_NIST_STEP names"]
fn the_parts_of_analytic_faces_nist_publishes_open_exact() {
    let Some(folder) = std::env::var_os("LARISSA_NIST_STEP") else {
        eprintln!("LARISSA_NIST_STEP names no folder: nothing is read, and nothing held");
        return;
    };
    let files = step_files_under(Path::new(&folder));
    let mut outcomes = Vec::new();
    for part in &PUBLISHED {
        let text = text_of(&files, part.file);
        let started = Instant::now();
        let read = step::read(&text, 1.0);
        let took = started.elapsed();
        let seconds = took.as_secs_f64();
        match &read {
            Ok(bodies) => {
                for body in bodies {
                    let (faces, volume) = (faces(body), body.volume());
                    println!(
                        "{:32} {faces:4} faces {volume:17.4} mm³ {seconds:6.2} s",
                        part.file
                    );
                }
            }
            Err(unread) => println!("{:32} {unread:?} {seconds:6.2} s", part.file),
        }
        outcomes.push((part, read, took));
    }

    for (part, read, took) in outcomes {
        assert!(
            !part.file.starts_with(CTC_04) || took <= LONGEST,
            "{}: opened in {took:?}",
            part.file
        );
        match read.as_deref() {
            Ok([body]) => is_as_published(part, body),
            Ok(bodies) => panic!("{}: opens as {} solids", part.file, bodies.len()),
            Err(unread) => panic!("{}: does not open, {unread:?}", part.file),
        }
    }
}

/// The place FTC-08 is laid at in an assembly: its turn, and its move in
/// inches, the unit of its file.
const FTC_08_TURNED: (DVec3, f64) = (
    DVec3::new(
        -0.43814356701594354,
        0.8949019549396621,
        0.08473904488319746,
    ),
    3.0818729435639387,
);
const FTC_08_MOVED: DVec3 = DVec3::new(865.6255200347139, 408.68176906601684, 69.39261943070255);

#[test]
#[ignore = "reads one of NIST's parts, from the folder LARISSA_NIST_STEP names"]
fn the_part_nist_published_as_ftc_08_opens_exact_wherever_it_is_placed() {
    let Some(folder) = std::env::var_os("LARISSA_NIST_STEP") else {
        eprintln!("LARISSA_NIST_STEP names no folder: nothing is read, and nothing held");
        return;
    };
    let text = text_of(&step_files_under(Path::new(&folder)), FTC_08.file);
    is_as_published(&FTC_08, &alone(FTC_08.file, &text));
    let (axis, angle) = FTC_08_TURNED;
    let turned = turned(&text, DQuat::from_axis_angle(axis.normalize(), angle));
    let mut wrong = Vec::new();
    for times in [0.0, 0.1, 0.3, 1.0, 1.5] {
        let read = step::read(&carried(&turned, FTC_08_MOVED * times), 1.0);
        let Ok([body]) = read.as_deref() else {
            wrong.push(format!("{times} times its move: {}", told(&read)));
            continue;
        };
        let (faces, off) = (faces(body), body.volume() - FTC_08.volume);
        let within = WITHIN * FTC_08.volume + moved_by_its_place(body, FTC_08.faces);
        println!("{times} times its move: {faces} faces, {off:e} mm³ off of {within:e}");
        let triangles = body.triangles();
        let drawn = (closed(&triangles), uncrossed(&triangles));
        if !body.is_exact()
            || faces != FTC_08.faces
            || off.abs() > within
            || drawn != (Ok(()), Ok(()))
        {
            wrong.push(format!(
                "{times} times its move: exact is {}, {faces} faces, {off:e} mm³ off, drawn {drawn:?}",
                body.is_exact()
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
