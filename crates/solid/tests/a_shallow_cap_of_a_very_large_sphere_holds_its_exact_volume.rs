//! A body carrying a shallow cap of a very large sphere, or a shallow slice of
//! a torus of a very large tube, holds the volume of its arithmetic, whatever
//! the radius and wherever the body stands.
//!
//! The exact volume of a round face is a flux through it, and over a cap of a
//! sphere of radius `R` it is a sum of terms of the order of `R` cubed, which
//! cancel down to the cap. A dome turned from its profile, on a foot of radius
//! 5.3 and a wall 2.1 high, its top an arc of a sphere, is left 185 of them: on
//! a sphere of 200 000, where `R` cubed is 8e15 and a double keeps 1e-16 of
//! what it holds, `Body::volume` read 184.28 for 185.32 the day this was
//! written. The faces, the corners and the triangles are right.
//!
//! The arithmetic never subtracts large numbers: how far a sphere stands below
//! its top at a radius `r` is written `r² / (R + sqrt(R² - r²))`, and how far an
//! arc of a tube stands over its chord, `(a² - w²) / (sqrt(R² - w²) + sqrt(R² -
//! a²))`. What is no closed form is summed by Simpson's rule. Each volume was
//! worked out once another way, in closed forms and decimals of eighty digits,
//! and its figures are held by the last test: nothing here is held to a number
//! the kernel wrote.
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
//!   `a_plate_whose_edge_is_crowned_by_a_very_large_tube_holds_the_volume_its_arithmetic_gives`
//! - The test of #1209 that holds a very shallow dome by its triangles alone
//!   holds it by `Body::volume` too — no test: that test is on the branch of
//!   #1209, which comes on top of this one, and holds the volume there once
//!   this one is closed
//! - from the issue's "What must not break", the volume of every other body to
//!   1e-12 relative: a ball, half a ball, a zone of a ball, a ring and a quarter
//!   of a ring, resting on the origin and carried 100 away, leaning —
//!   `a_ball_half_a_ball_a_zone_a_ring_and_a_quarter_ring_keep_their_volume`
//! - from the issue's "What must not break", the area, which lost its digits
//!   the same way: the face of the dome, of the cut dome, of the ring's crown and
//!   of the plate's edge holds its arithmetic's area to 1e-9 relative, and every
//!   face of the ordinary bodies to 1e-12 —
//!   `the_round_face_of_each_body_above_holds_the_area_its_arithmetic_gives`,
//!   `a_ball_half_a_ball_a_zone_a_ring_and_a_quarter_ring_keep_the_area_of_each_face`
//! - the arithmetic the volumes and the areas are held to is not the kernel's —
//!   held to a computation in decimals —
//!   `the_arithmetic_the_figures_are_held_to_agrees_with_a_decimal_computation`

mod large_rounds;

use glam::DVec3;
use larissa_solid::Body;

use large_rounds::arithmetic::{
    crown_area, crowned_plate_volume, crowned_ring_volume, cut_dome_cap_area, cut_dome_volume,
    dome_cap_area, dome_volume, plate_edge_area,
};
use large_rounds::bodies::{crowned_plate, crowned_ring, cut_dome, dome, turned};
use large_rounds::ordinary::{ordinary, ordinary_places};

const SPHERES: [f64; 4] = [200.0, 2000.0, 20_000.0, 200_000.0];

const PLACES: [(&str, DVec3); 2] = [
    ("resting on the origin", DVec3::ZERO),
    ("carried 1000 away", DVec3::new(600.0, 640.0, 480.0)),
];

/// What the issue asks of the volume of a body carrying a large round face, and
/// what is asked here of its area.
const WITHIN: f64 = 1e-9;

/// What the issue asks of every other body, a thousand times tighter.
const ROUNDING: f64 = 1e-12;

fn volumes_off(
    shape: impl Fn(f64, DVec3) -> Body,
    arithmetic: impl Fn(f64) -> f64,
    what: &str,
) -> String {
    let mut wrong = Vec::new();
    for (place, by) in PLACES {
        for sphere in SPHERES {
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
    let wrong = volumes_off(dome, dome_volume, "a dome");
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
fn a_ring_crowned_by_a_very_large_tube_holds_the_volume_its_arithmetic_gives() {
    let wrong = volumes_off(
        crowned_ring,
        crowned_ring_volume,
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
        crowned_plate_volume,
        "a plate crowned by a tube",
    );
    assert!(
        wrong.is_empty(),
        "the volume of a crowned plate is not its arithmetic's to {WITHIN:e}:\n{wrong}"
    );
}

/// A body, the ray from `from` to `towards`, taken from where the body is
/// carried, that meets its round face, and the arithmetic of that face's area.
struct Round {
    what: &'static str,
    shape: fn(f64, DVec3) -> Body,
    from: DVec3,
    towards: DVec3,
    area: fn(f64) -> f64,
}

#[test]
fn the_round_face_of_each_body_above_holds_the_area_its_arithmetic_gives() {
    let rounds = [
        Round {
            what: "the cap of a dome",
            shape: dome,
            from: DVec3::new(0.5, 0.3, 10.0),
            towards: DVec3::NEG_Z,
            area: dome_cap_area,
        },
        Round {
            what: "the cap of a dome cut by a half ring",
            shape: cut_dome,
            from: DVec3::new(0.5, 0.3, 10.0),
            towards: DVec3::NEG_Z,
            area: cut_dome_cap_area,
        },
        Round {
            what: "the crown of a ring",
            shape: crowned_ring,
            from: DVec3::new(12.8, 0.4, 10.0),
            towards: DVec3::NEG_Z,
            area: crown_area,
        },
        Round {
            what: "the crowned edge of a plate",
            shape: crowned_plate,
            from: DVec3::new(40.0, 1.0, 2.0),
            towards: DVec3::NEG_X,
            area: plate_edge_area,
        },
    ];
    let mut wrong = Vec::new();
    for Round {
        what,
        shape,
        from,
        towards,
        area,
    } in rounds
    {
        for (place, by) in PLACES {
            for sphere in SPHERES {
                let body = shape(sphere, by);
                let hit = body
                    .ray_hit(by + from, towards)
                    .unwrap_or_else(|| panic!("no ray meets {what} of radius {sphere}"));
                assert!(!body.is_flat(hit.face), "{what} of radius {sphere} is flat");
                let read = body
                    .area_of(hit.face)
                    .unwrap_or_else(|| panic!("{what} of radius {sphere} has no area"));
                let expected = area(sphere);
                let off = (read - expected) / expected;
                if off.abs() > WITHIN {
                    wrong.push(format!(
                        "{what} of radius {sphere}, {place}: {read} for {expected}, {off:+.3e} off"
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
    type Figure = fn(f64) -> f64;
    let decimals: [(&str, Figure, [f64; 4]); 8] = [
        (
            "a dome",
            dome_volume,
            [
                188.41871929914106,
                185.62926823222432,
                185.35039488976224,
                185.3225076272519,
            ],
        ),
        (
            "a dome cut by a half ring",
            cut_dome_volume,
            [
                157.7164701047066,
                155.57121086926907,
                155.35673748204258,
                155.33529019583605,
            ],
        ),
        (
            "a ring crowned by a tube",
            crowned_ring_volume,
            [
                1574.8871339929087,
                1571.2053885300807,
                1570.837232949432,
                1570.8004174103312,
            ],
        ),
        (
            "a plate crowned by a tube",
            crowned_plate_volume,
            [
                5029.900048688582,
                5026.883355762651,
                5026.581756132428,
                5026.551596776503,
            ],
        ),
        (
            "the cap of a dome",
            dome_cap_area,
            [
                88.26283600489306,
                88.24749256911343,
                88.24733918862967,
                88.24733765483022,
            ],
        ),
        (
            "the cap of a dome cut by a half ring",
            cut_dome_cap_area,
            [
                58.269380248715386,
                58.260921177876135,
                58.26083661499047,
                58.26083576936439,
            ],
        ),
        (
            "the crown of a ring",
            crown_area,
            [
                392.70930895643045,
                392.69918396418194,
                392.69908272137803,
                392.6990817089507,
            ],
        ),
        (
            "the crowned edge of a plate",
            plate_edge_area,
            [
                502.83076084242884,
                502.67166351772994,
                502.6565009282136,
                502.6549921343527,
            ],
        ),
    ];
    let mut wrong = Vec::new();
    for (what, arithmetic, figures) in decimals {
        for (sphere, figure) in SPHERES.into_iter().zip(figures) {
            let off = (arithmetic(sphere) - figure) / figure;
            if off.abs() > 1e-13 {
                wrong.push(format!(
                    "{what} of radius {sphere}: {} for {figure}, {off:+.3e} off",
                    arithmetic(sphere)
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
