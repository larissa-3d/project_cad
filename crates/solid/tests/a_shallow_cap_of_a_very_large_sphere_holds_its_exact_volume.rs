//! A body carrying a shallow cap of a very large sphere, or a shallow slice of
//! a torus of a very large tube, holds the volume of its arithmetic, at radii
//! from 200 to 200 000, resting on the origin and carried 1 000 away from it.
//!
//! Nothing is held here further out: the kernel's own tolerance grows with how
//! far a body reaches, and the dome of 200 000 carried 10 000 away reads two
//! hundred-thousandths off.
//!
//! The exact volume of a round face is a flux through it, and over a cap of a
//! sphere of radius `R` it is a sum of terms of the order of `R` cubed, which
//! cancel down to the cap. A dome turned from its profile, on a foot of radius
//! 5.3 and a wall 2.1 high, its top an arc of a sphere, is left 185 of them: on
//! a sphere of 200 000, where `R` cubed is 8e15 and a double keeps 1e-16 of
//! what it holds, `Body::volume` read 184.28 for 185.32 the day this was
//! written. The faces, the corners and the triangles are right. Every body is
//! asked first whether the exact kernel holds it, so that none is read off its
//! triangles instead.
//!
//! The arithmetic never subtracts large numbers: how far a sphere stands below
//! its top at a radius `r` is written `r² / (R + sqrt(R² - r²))`, and how far an
//! arc of a tube stands over its chord, `(a² - w²) / (sqrt(R² - w²) + sqrt(R² -
//! a²))`. What is no closed form is summed by Simpson's rule. Each volume was
//! worked out once another way, in decimals of eighty digits, and its figures
//! are held by the last test: nothing here is held to a number the kernel wrote.
//!
//! The area of a round face lost its digits the same way, which the issue did
//! not say: the cap of the dome on a sphere of 200 000 read 88.2473741 for
//! 88.2473377 the day this was written, four ten-millionths off, and the crown
//! of the ring 1.5e-5 off, so it is held to 1e-9 as the volume is.
//!
//! Closes #1316.
//! - The dome above, turned from its profile, at sphere radii of 200, 2 000,
//!   20 000 and 200 000, holds the arithmetic's volume to 1e-9 relative,
//!   resting on the origin and carried 1 000 away from it —
//!   `a_dome_of_a_very_large_sphere_holds_the_volume_its_arithmetic_gives`
//! - The same for a dome cut by a half ring, at each of the four radii, which
//!   all build, and for a shallow slice of a torus of a large tube, as the
//!   crown of a ring and as the crowned edge of a plate —
//!   `a_dome_of_a_very_large_sphere_cut_by_a_half_ring_holds_the_volume_its_arithmetic_gives`,
//!   `a_ring_crowned_by_a_very_large_tube_holds_the_volume_its_arithmetic_gives`,
//!   `a_plate_whose_edge_is_crowned_by_a_very_large_tube_holds_the_volume_its_arithmetic_gives`;
//!   and, held in
//!   `crates/solid/tests/a_slice_of_a_very_large_tube_turned_part_way_holds_its_exact_volume.rs`,
//!   the same slice turned only part of a full turn,
//!   `a_ring_crowned_by_a_very_large_tube_turned_part_way_holds_its_volume_and_its_top`,
//!   hollowed instead of crowned,
//!   `a_ring_hollowed_by_a_very_large_tube_turned_part_way_holds_its_volume_and_its_top`,
//!   under the body instead of over it,
//!   `a_ring_standing_on_its_arc_turned_part_way_holds_its_volume_and_its_foot`,
//!   and both over and under it,
//!   `a_ring_of_one_circle_holds_its_volume_and_its_top_turned_whole_and_part_way`
//! - from the same criterion, a cap that reaches no pole of its sphere, the top
//!   of a slab the dome is cut down to beside its axis, whose flux closes along
//!   its edges alone —
//!   `a_slab_of_a_dome_beside_its_axis_holds_the_volume_its_arithmetic_gives`
//! - The test of #1209 that holds a very shallow dome by its triangles alone
//!   holds it by `Body::volume` too — no test: it is held in
//!   `crates/solid/tests/a_very_shallow_dome_cut_along_two_rims_a_hair_apart_is_drawn.rs`,
//!   by `a_very_shallow_dome_cut_along_two_rims_a_hair_apart_is_drawn_closed_uncrossed_and_of_its_volume`
//! - from the issue's "What must not break", the volume of every other body to
//!   1e-12 relative: a ball, half a ball, a zone of a ball, a ring and a quarter
//!   of a ring, resting on the origin and carried 100 away, leaning —
//!   `a_ball_half_a_ball_a_zone_a_ring_and_a_quarter_ring_keep_their_volume`;
//!   bodies of planes alone carried 1 000 away are in
//!   `crates/solid/tests/a_box_carried_a_thousand_away_holds_its_volume.rs`,
//!   and the volumes of the other bodies are held by the whole suite, first by
//!   `the_volume_and_the_areas_are_read_over_a_closed_boundary.rs` and
//!   `a_step_part_whose_corners_stand_off_its_edges.rs`
//! - from the issue's "What must not break", the area, which lost its digits
//!   the same way: the round face of each body above holds its arithmetic's area
//!   to 1e-9 relative, and every face of the ordinary bodies to 1e-12 —
//!   `the_round_face_of_each_body_above_holds_the_area_its_arithmetic_gives`,
//!   `a_ball_half_a_ball_a_zone_a_ring_and_a_quarter_ring_keep_the_area_of_each_face`
//! - the arithmetic the volumes and the areas are held to is not the kernel's —
//!   held to a computation in decimals —
//!   `the_arithmetic_the_figures_are_held_to_agrees_with_a_decimal_computation`

mod large_rounds;

use std::f64::consts::{FRAC_PI_2, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::Body;

use large_rounds::arithmetic::{
    cut_dome_cap_area, cut_dome_volume, dome_cap_area, dome_volume, plate_edge_area, plate_volume,
    ring_top_area, ring_volume, slab_top_area, slab_volume,
};
use large_rounds::bodies::{Arc, cut_dome, dome, plate, ring, slab_of_dome};
use large_rounds::decimals::decimals;
use large_rounds::kernel::{Ray, START, turned, upright};
use large_rounds::ordinary::{ordinary, ordinary_places};
use large_rounds::{RADII, WITHIN};

const PLACES: [(&str, DVec3); 2] = [
    ("resting on the origin", DVec3::ZERO),
    ("carried 1000 away", DVec3::new(600.0, 640.0, 480.0)),
];

/// What the issue asks of every other body, a thousand times tighter.
const ROUNDING: f64 = 1e-12;

fn whole_dome(sphere: f64, by: DVec3) -> Body {
    dome(sphere, upright(by), TAU)
}

fn crowned_ring(tube: f64, by: DVec3) -> Body {
    ring(Arc::Crowned, tube, upright(by), TAU)
}

fn crowned_plate(tube: f64, by: DVec3) -> Body {
    plate(Arc::Crowned, tube, upright(by), TAU)
}

fn volumes_off(
    shape: impl Fn(f64, DVec3) -> Body,
    arithmetic: impl Fn(f64) -> f64,
    what: &str,
) -> String {
    let mut wrong = Vec::new();
    for (place, by) in PLACES {
        for sphere in RADII {
            let (read, expected) = (shape(sphere, by).volume(), arithmetic(sphere));
            let off = (read - expected) / expected;
            if off.abs() > WITHIN {
                wrong.push(format!(
                    "{what} of radius {sphere}, {place}: {read} for {expected}, {off:+.3e} off"
                ));
            }
        }
    }
    wrong.join("\n")
}

#[test]
fn a_dome_of_a_very_large_sphere_holds_the_volume_its_arithmetic_gives() {
    let wrong = volumes_off(whole_dome, dome_volume, "a dome");
    assert!(
        wrong.is_empty(),
        "the volume of a dome is not its arithmetic's to {WITHIN:e}:\n{wrong}"
    );
}

#[test]
fn a_dome_of_a_very_large_sphere_cut_by_a_half_ring_holds_the_volume_its_arithmetic_gives() {
    let wrong = volumes_off(cut_dome, cut_dome_volume, "a dome cut by a half ring");
    assert!(
        wrong.is_empty(),
        "the volume of a dome cut by a half ring is not its arithmetic's to {WITHIN:e}:\n{wrong}"
    );
}

#[test]
fn a_slab_of_a_dome_beside_its_axis_holds_the_volume_its_arithmetic_gives() {
    let wrong = volumes_off(slab_of_dome, slab_volume, "a slab of a dome");
    assert!(
        wrong.is_empty(),
        "the volume of a slab of a dome is not its arithmetic's to {WITHIN:e}:\n{wrong}"
    );
}

#[test]
fn a_ring_crowned_by_a_very_large_tube_holds_the_volume_its_arithmetic_gives() {
    let wrong = volumes_off(
        crowned_ring,
        |tube| ring_volume(Arc::Crowned, tube),
        "a ring crowned by a tube",
    );
    assert!(
        wrong.is_empty(),
        "the volume of a crowned ring is not its arithmetic's to {WITHIN:e}:\n{wrong}"
    );
}

#[test]
fn a_plate_whose_edge_is_crowned_by_a_very_large_tube_holds_the_volume_its_arithmetic_gives() {
    let wrong = volumes_off(
        crowned_plate,
        |tube| plate_volume(Arc::Crowned, tube),
        "a plate crowned by a tube",
    );
    assert!(
        wrong.is_empty(),
        "the volume of a crowned plate is not its arithmetic's to {WITHIN:e}:\n{wrong}"
    );
}

/// A body, the ray that meets its round face, `around` the axis from the first
/// of the axes and not from where the turns start, and the arithmetic of that
/// face's area.
struct Round {
    what: &'static str,
    shape: fn(f64, DVec3) -> Body,
    ray: Ray,
    around: f64,
    area: fn(f64) -> f64,
}

#[test]
fn the_round_face_of_each_body_above_holds_the_area_its_arithmetic_gives() {
    let down = |out: f64| Ray {
        from: DVec2::new(out, 10.0),
        towards: DVec2::NEG_Y,
    };
    let rounds = [
        Round {
            what: "the cap of a dome",
            shape: whole_dome,
            ray: down(0.6),
            around: FRAC_PI_2,
            area: dome_cap_area,
        },
        Round {
            what: "the cap of a dome cut by a half ring",
            shape: cut_dome,
            ray: down(0.6),
            around: FRAC_PI_2,
            area: cut_dome_cap_area,
        },
        Round {
            what: "the top of a slab of a dome",
            shape: slab_of_dome,
            ray: down(2.0),
            around: 0.0,
            area: slab_top_area,
        },
        Round {
            what: "the crown of a ring",
            shape: crowned_ring,
            ray: down(12.8),
            around: 0.0,
            area: ring_top_area,
        },
        Round {
            what: "the crowned edge of a plate",
            shape: crowned_plate,
            ray: Ray {
                from: DVec2::new(40.0, 1.7),
                towards: DVec2::NEG_X,
            },
            around: 0.0,
            area: |tube| plate_edge_area(Arc::Crowned, tube),
        },
    ];
    let mut wrong = Vec::new();
    for round in rounds {
        for (place, by) in PLACES {
            for radius in RADII {
                let body = (round.shape)(radius, by);
                let read = round.ray.area_met(&body, upright(by), round.around - START);
                let expected = (round.area)(radius);
                let off = (read - expected) / expected;
                if off.abs() > WITHIN {
                    wrong.push(format!(
                        "{} of radius {radius}, {place}: {read} for {expected}, {off:+.3e} off",
                        round.what
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "the area of a round face is not its arithmetic's to {WITHIN:e}:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn a_ball_half_a_ball_a_zone_a_ring_and_a_quarter_ring_keep_their_volume() {
    let mut wrong = Vec::new();
    for body in ordinary() {
        for (place, frame) in ordinary_places() {
            let read = turned(body.outline.clone(), frame, body.angle).volume();
            let off = (read - body.volume) / body.volume;
            if off.abs() > ROUNDING {
                wrong.push(format!(
                    "{} {place}: {read} for {}, {off:+.3e} off",
                    body.name, body.volume
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "an ordinary body does not keep its volume to {ROUNDING:e}:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn a_ball_half_a_ball_a_zone_a_ring_and_a_quarter_ring_keep_the_area_of_each_face() {
    let mut wrong = Vec::new();
    for body in ordinary() {
        for (place, frame) in ordinary_places() {
            let turned = turned(body.outline.clone(), frame, body.angle);
            let read: Vec<f64> = (0..turned.faces_end())
                .filter_map(|face| turned.area_of(face))
                .collect();
            if read.len() != body.areas.len() {
                wrong.push(format!(
                    "{} {place}: {} faces are named, not {}",
                    body.name,
                    read.len(),
                    body.areas.len()
                ));
                continue;
            }
            for (number, (read, expected)) in read.into_iter().zip(&body.areas).enumerate() {
                let off = (read - expected) / expected;
                if off.abs() > ROUNDING {
                    wrong.push(format!(
                        "{} {place}, face {number} of those named: {read} for {expected}, \
                         {off:+.3e} off",
                        body.name
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "an ordinary body does not keep the area of its faces to {ROUNDING:e}:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn the_arithmetic_the_figures_are_held_to_agrees_with_a_decimal_computation() {
    let mut wrong = Vec::new();
    for figure in decimals() {
        for (radius, expected) in RADII.into_iter().zip(figure.figures) {
            let read = (figure.arithmetic)(radius);
            let off = (read - expected) / expected;
            if off.abs() > 1e-13 {
                wrong.push(format!(
                    "{} of radius {radius}: {read} for {expected}, {off:+.3e} off",
                    figure.what
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "the arithmetic is not the decimals':\n{}",
        wrong.join("\n")
    );
}
