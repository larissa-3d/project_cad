//! Every STEP file of `tests/fixtures/`, and what each that opens opened as
//! before a body could carry a slack (#1290): its faces, its edges, its corners
//! and the matter it encloses, read off the kernel as it stood then. Two are of a
//! later date, the NIST parts of #1209, which opened as nothing before it and are
//! held to what they first opened as, `nist_ctc_01_asme1_rd.stp` and
//! `nist_ftc_06_asme1_rd.stp`. So is one volume, that of
//! `nist_ctc_03_asme1_rc.stp`, whose edges stand up
//! to 4.6e-6 mm off its faces and its corners as far off its edges: the kernel
//! read it over a boundary left open there until #1317, 0.16 mm³ short. The one
//! held here is the kernel's too, read over the closed boundary, and held so
//! that nothing moves it unseen. No test works it out again: that was done once,
//! the day it was written, from the file's own planes, cylinders, lines and
//! circles and no code of the kernel's, and gave 331938.32446475. OpenCascade
//! reads 331938.272. Of a later date too are the eight parts whose wall touches,
//! or just breaks through, a face of theirs (#1342): seven opened as nothing, and are
//! held to what they opened as with the vertices written at one place made one by
//! hand in their text. Names, text and numbers alone, so that the tests inside the
//! crate, which see the scale a body is laid at, go through the same files as
//! those outside it.

pub struct Fixture {
    pub name: &'static str,
    pub text: &'static str,
    /// Its faces, its edges and its corners.
    pub counts: [usize; 3],
    pub volume: f64,
}

macro_rules! fixture {
    ($name:literal, $counts:expr, $volume:literal) => {
        Fixture {
            name: $name,
            text: include_str!(concat!("../fixtures/", $name)),
            counts: $counts,
            volume: $volume,
        }
    };
}

/// The fixtures the reader declines, each held to its reason where it is read:
/// two write a unit it makes no sense of, one a face on an offset of a
/// B-spline surface.
pub static DECLINED: [&str; 3] = [
    "a_box_with_a_countersunk_hole_written_with_its_plane_angles_in_steradians.step",
    "a_box_with_a_hole_whose_top_is_an_offset_of_a_b_spline_surface.step",
    "a_box_with_a_hole_written_the_way_open_cascade_writes_it_in_grams.step",
];

pub static OPEN: [Fixture; 55] = [
    fixture!(
        "a_ball_drilled_beside_its_centre_exported_by_freecad.step",
        [2, 2, 0],
        11938.59108719594
    ),
    fixture!(
        "a_ball_exported_by_freecad.step",
        [1, 0, 2],
        14137.16694115407
    ),
    fixture!(
        "a_box_bored_along_its_floor_exported_by_freecad.step",
        [9, 19, 12],
        2948.672587712816
    ),
    fixture!(
        "a_box_bored_twice_side_by_side_exported_by_freecad.step",
        [9, 19, 12],
        2948.672587712816
    ),
    fixture!(
        "a_box_with_a_boss_reaching_its_edge_exported_by_freecad.step",
        [8, 15, 9],
        3341.3716694115406
    ),
    fixture!(
        "a_box_with_a_countersunk_hole_written_in_degrees.step",
        [8, 15, 8],
        19637.310541103994
    ),
    fixture!(
        "a_box_with_a_countersunk_hole_written_the_way_open_cascade_writes_it.step",
        [8, 15, 8],
        19637.310541104005
    ),
    fixture!(
        "a_box_with_a_countersunk_hole_written_with_every_edge_against_its_curve.step",
        [8, 15, 8],
        19637.310541104005
    ),
    fixture!(
        "a_box_with_a_cubic_void_exported_by_freecad.step",
        [12, 24, 16],
        63000.0
    ),
    fixture!(
        "a_box_with_a_hole_exported_by_freecad.step",
        [7, 14, 8],
        21738.053289415348
    ),
    fixture!(
        "a_box_with_a_hole_whose_edges_are_trimmed_curves_and_polylines.step",
        [7, 14, 8],
        21738.053289415348
    ),
    fixture!(
        "a_box_with_a_hole_whose_faces_are_offsets_of_analytic_surfaces.step",
        [7, 14, 8],
        21738.053289415348
    ),
    fixture!(
        "a_box_with_a_hole_whose_faces_are_offsets_of_analytic_surfaces_in_inches.step",
        [7, 14, 8],
        21738.053289414856
    ),
    fixture!(
        "a_box_with_a_hole_whose_rims_are_written_as_b_splines.step",
        [7, 14, 8],
        19700.0885200531
    ),
    fixture!(
        "a_box_with_a_hole_whose_rims_are_written_as_rational_b_splines.step",
        [7, 14, 8],
        19700.0885200531
    ),
    fixture!(
        "a_box_with_a_hole_whose_straight_edges_are_written_as_b_splines.step",
        [7, 14, 8],
        19700.0885200531
    ),
    fixture!(
        "a_box_with_a_hole_written_the_way_open_cascade_writes_it.step",
        [7, 14, 8],
        19700.0885200531
    ),
    fixture!(
        "a_box_with_a_hole_written_the_way_open_cascade_writes_it_in_inches.step",
        [7, 14, 8],
        19700.088520049092
    ),
    fixture!(
        "a_box_with_a_hole_written_the_way_open_cascade_writes_it_in_metres.step",
        [7, 14, 8],
        19700.0885200531
    ),
    fixture!(
        "a_box_with_a_hole_written_with_every_edge_against_its_curve.step",
        [7, 14, 8],
        19700.0885200531
    ),
    fixture!(
        "a_box_with_a_hole_written_with_surfaces_of_linear_extrusion.step",
        [7, 14, 8],
        21738.053289415348
    ),
    fixture!(
        "a_box_with_a_hole_written_with_surfaces_of_linear_extrusion_in_inches.step",
        [7, 14, 8],
        21738.053289415875
    ),
    fixture!(
        "a_box_with_a_pocket_reaching_its_edge_exported_by_freecad.step",
        [8, 15, 9],
        3058.6283305884594
    ),
    fixture!(
        "a_box_with_a_spherical_void_exported_by_freecad.step",
        [7, 12, 10],
        59811.2097952136
    ),
    fixture!(
        "a_box_with_every_edge_rounded_exported_by_freecad.step",
        [26, 48, 24],
        22849.60441529714
    ),
    fixture!(
        "a_box_with_rounded_upright_edges_exported_by_freecad.step",
        [10, 24, 16],
        23725.309649148734
    ),
    fixture!(
        "a_chamfered_shaft_exported_by_freecad.step",
        [4, 3, 0],
        9307.491835035127
    ),
    fixture!(
        "a_chamfered_shaft_whose_seams_are_written_as_b_splines.step",
        [4, 3, 0],
        9307.491835035127
    ),
    fixture!(
        "a_cone_to_a_point_exported_by_freecad.step",
        [2, 1, 1],
        2617.993877994258
    ),
    fixture!(
        "a_half_ball_bored_a_hair_through_its_flat_exported_by_freecad.step",
        [5, 9, 8],
        235.7871433602712
    ),
    fixture!(
        "a_half_ball_bored_along_its_flat_near_its_middle_exported_by_freecad.step",
        [5, 8, 6],
        232.0111603772617
    ),
    fixture!(
        "a_half_ball_bored_along_its_flat_off_its_middle_exported_by_freecad.step",
        [5, 8, 6],
        235.78626470142285
    ),
    fixture!(
        "a_plate_with_a_countersunk_hole_exported_by_freecad.step",
        [8, 15, 8],
        15052.286216166789
    ),
    fixture!(
        "a_ring_exported_by_freecad.step",
        [1, 0, 0],
        9869.604401089355
    ),
    fixture!(
        "a_shaft_bored_along_its_wall_exported_by_freecad.step",
        [4, 5, 2],
        5717.6986295334245
    ),
    fixture!(
        "a_shaft_cut_at_a_slant_exported_by_freecad.step",
        [3, 2, 0],
        7853.981633978113
    ),
    fixture!(
        "a_shaft_drilled_beside_its_axis_exported_by_freecad.step",
        [4, 6, 3],
        11631.37341777786
    ),
    fixture!(
        "a_shaft_drilled_from_the_side_exported_by_freecad.step",
        [4, 5, 2],
        11581.590926328625
    ),
    fixture!(
        "a_shaft_drilled_from_the_side_whose_meets_are_written_as_rational_b_splines.step",
        [4, 5, 2],
        11581.590926328625
    ),
    fixture!(
        "a_shaft_split_in_halves_along_b_spline_edges.step",
        [4, 4, 4],
        9424.77796076938
    ),
    fixture!(
        "a_thin_plate_with_a_hole_exported_by_freecad.step",
        [7, 14, 8],
        385.86283305884587
    ),
    fixture!(
        "a_turned_dome_exported_by_freecad.step",
        [3, 2, 1],
        21205.750411731104
    ),
    fixture!(
        "a_turned_dome_whose_faces_are_offsets_of_analytic_surfaces.step",
        [3, 2, 1],
        21205.750411731104
    ),
    fixture!(
        "a_turned_dome_written_with_surfaces_of_revolution.step",
        [3, 2, 1],
        21205.750411731104
    ),
    fixture!(
        "a_turned_dome_written_with_surfaces_of_revolution_the_ball_s_axis_against_its_own.step",
        [3, 2, 1],
        21205.750411731104
    ),
    fixture!(
        "a_turned_dome_written_with_surfaces_of_revolution_the_ball_s_axis_and_circle_along_its_own.step",
        [3, 2, 1],
        21205.750411731104
    ),
    fixture!(
        "a_turned_dome_written_with_surfaces_of_revolution_the_ball_s_circle_against_its_own.step",
        [3, 2, 1],
        21205.750411731104
    ),
    fixture!(
        "a_turned_shaft_with_a_cone_exported_by_freecad.step",
        [5, 4, 0],
        29086.9591820388
    ),
    fixture!(
        "a_turned_shaft_with_a_cone_written_with_surfaces_of_revolution.step",
        [5, 4, 0],
        29086.959182039023
    ),
    fixture!(
        "a_turned_shaft_with_a_rounded_shoulder_exported_by_freecad.step",
        [5, 4, 0],
        33978.46506865861
    ),
    fixture!(
        "a_turned_shaft_with_a_rounded_shoulder_written_with_surfaces_of_revolution.step",
        [5, 4, 0],
        33978.46506865861
    ),
    fixture!(
        "nist_ctc_01_asme1_rd.stp",
        [139, 370, 230],
        14642817.64743719
    ),
    fixture!(
        "nist_ctc_03_asme1_rc.stp",
        [139, 390, 240],
        331938.32446473796
    ),
    fixture!(
        "nist_ftc_06_asme1_rd.stp",
        [144, 310, 165],
        3323546.070784991
    ),
    fixture!("nist_ftc_11_asme1_rb.stp", [6, 6, 0], 5129.386136422676),
];
