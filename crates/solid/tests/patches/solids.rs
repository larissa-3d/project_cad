//! The solids the files hold.

use std::f64::consts::{FRAC_1_SQRT_2, PI};

use glam::{DVec2, DVec3};

use super::Patch;
use super::draft::{Corner, Draft, Unit};

/// A box of 30 by 20 by 10 whose top and bottom bulge: a biquadratic whose
/// middle pole is raised 5 holds a ninth of 30·20·5 above its rim.
pub const BULGING_BOX_VOLUME: f64 = 6000.0 + 2.0 * 5.0 * 600.0 / 9.0;

/// The area of one bulge, by quadrature of its closed form.
pub const BULGE_AREA: f64 = 604.785_279_921_817_7;

/// A box of 30 by 20 by 10 less what a round of radius 4 takes off one long
/// edge.
pub const ROUNDED_BOX_VOLUME: f64 = 6000.0 - 30.0 * (16.0 - 4.0 * PI);

pub const ROUND_AREA: f64 = 2.0 * PI * 30.0;

/// The biquadratic over the rectangle from the origin to `size`, `height`
/// high along its rim, its middle pole raised by `rise`.
pub fn the_bulge(size: DVec2, height: f64, rise: f64) -> Patch {
    let row = |i: usize| {
        (0..3)
            .map(|j| {
                let across = size * DVec2::new(i as f64, j as f64) / 2.0;
                across.extend(height + if (i, j) == (1, 1) { rise } else { 0.0 })
            })
            .collect()
    };
    Patch::bezier((0..3).map(row).collect())
}

/// The solid between `base`, a polygon run anticlockwise on the ground, and
/// the same one `height` up, its ends on the planes there or on patches: the
/// faces 'Bottom', 'Top', and 'Side 0' on from the polygon's first side.
pub fn prism(
    unit: Unit,
    base: &[DVec2],
    height: f64,
    [bottom, top]: [Option<&Patch>; 2],
) -> String {
    let mut draft = Draft::new(unit);
    let count = base.len();
    let ring = |draft: &mut Draft, z: f64| -> (Vec<Corner>, Vec<usize>) {
        let corners: Vec<Corner> = (base.iter()).map(|at| draft.vertex(at.extend(z))).collect();
        let sides = (0..count)
            .map(|side| draft.line(corners[side], corners[(side + 1) % count]))
            .collect();
        (corners, sides)
    };
    let (low, under) = ring(&mut draft, 0.0);
    let (high, over) = ring(&mut draft, height);
    let posts: Vec<usize> = (low.iter().zip(&high))
        .map(|(&low, &high)| draft.line(low, high))
        .collect();
    let mut faces = Vec::new();
    for (name, patch, z, facing) in [
        ("Bottom", bottom, 0.0, DVec3::NEG_Z),
        ("Top", top, height, DVec3::Z),
    ] {
        let (surface, agrees) = match patch {
            Some(patch) => (draft.patch(patch), patch.facing().dot(facing) > 0.0),
            None => (draft.plane(base[0].extend(z), facing), true),
        };
        let lap: Vec<(usize, bool)> = match name {
            "Top" => over.iter().map(|&edge| (edge, true)).collect(),
            _ => under.iter().rev().map(|&edge| (edge, false)).collect(),
        };
        faces.push(draft.face(name, surface, agrees, &lap));
    }
    for side in 0..count {
        let next = (side + 1) % count;
        let along = base[next] - base[side];
        let plane = draft.plane(
            base[side].extend(0.0),
            DVec2::new(along.y, -along.x).normalize().extend(0.0),
        );
        let lap = [
            (under[side], true),
            (posts[next], true),
            (over[side], false),
            (posts[side], false),
        ];
        faces.push(draft.face(&format!("Side {side}"), plane, true, &lap));
    }
    draft.file(&faces)
}

fn rectangle(size: DVec2) -> [DVec2; 4] {
    [
        DVec2::ZERO,
        DVec2::new(size.x, 0.0),
        size,
        DVec2::new(0.0, size.y),
    ]
}

/// The box of 30 by 20 by 10, its top on `top`.
pub fn box_with_a_top(top: &Patch) -> String {
    let base = rectangle(DVec2::new(30.0, 20.0));
    prism(Unit::Millimetres, &base, 10.0, [None, Some(top)])
}

/// The box of 30 by 20 by 10 whose top and bottom bulge, `scale` times as
/// large, each patch standing `off` the edges round it.
pub fn scaled(scale: f64, off: f64) -> String {
    let size = DVec2::new(30.0, 20.0) * scale;
    let bottom = the_bulge(size, -off, -5.0 * scale);
    let top = the_bulge(size, 10.0 * scale + off, 5.0 * scale);
    let ends = [Some(&bottom), Some(&top)];
    prism(Unit::Millimetres, &rectangle(size), 10.0 * scale, ends)
}

pub fn bulging_box() -> String {
    scaled(1.0, 0.0)
}

/// A quarter turn of radius 4 about the line along X through `(0, 4, 6)`,
/// from the front of the box to its top, thirty long.
pub fn the_round() -> Patch {
    let row = |y: f64, z: f64| vec![DVec3::new(0.0, y, z), DVec3::new(30.0, y, z)];
    let poles = vec![row(0.0, 6.0), row(0.0, 10.0), row(4.0, 10.0)];
    Patch::bezier(poles).weighing(vec![vec![1.0; 2], vec![FRAC_1_SQRT_2; 2], vec![1.0; 2]])
}

/// The box of 30 by 20 by 10, its long edge at the front of its top rounded
/// to a radius of 4 by the face 'Round', on `round`.
pub fn rounded_box(unit: Unit, round: &Patch) -> String {
    let mut draft = Draft::new(unit);
    let outline = [
        (4.0, 10.0),
        (0.0, 6.0),
        (0.0, 0.0),
        (20.0, 0.0),
        (20.0, 10.0),
    ];
    let count = outline.len();
    let mut end = |x: f64| -> (Vec<Corner>, Vec<usize>) {
        let corners: Vec<Corner> = (outline.iter())
            .map(|&(y, z)| draft.vertex(DVec3::new(x, y, z)))
            .collect();
        let edges = (0..count)
            .map(|side| {
                let (from, to) = (corners[side], corners[(side + 1) % count]);
                match side {
                    0 => draft.arc(DVec3::new(x, 4.0, 6.0), DVec3::X, from, to),
                    _ => draft.line(from, to),
                }
            })
            .collect();
        (corners, edges)
    };
    let (near, left) = end(0.0);
    let (far, right) = end(30.0);
    let along: Vec<usize> = (near.iter().zip(&far))
        .map(|(&near, &far)| draft.line(near, far))
        .collect();
    let mut faces = Vec::new();
    let facings = [DVec3::ZERO, DVec3::NEG_Y, DVec3::NEG_Z, DVec3::Y, DVec3::Z];
    for side in 0..count {
        let next = (side + 1) % count;
        let (surface, agrees) = match side {
            0 => {
                let outward = DVec3::new(0.0, -1.0, 1.0);
                (draft.patch(round), round.facing().dot(outward) > 0.0)
            }
            _ => (draft.plane(near[side].1, facings[side]), true),
        };
        // The outline runs anticlockwise about X.
        let lap = [
            (left[side], true),
            (along[next], true),
            (right[side], false),
            (along[side], false),
        ];
        let name = ["Round", "Front", "Bottom", "Back", "Top"][side];
        faces.push(draft.face(name, surface, agrees, &lap));
    }
    let left_plane = draft.plane(DVec3::ZERO, DVec3::NEG_X);
    let lap: Vec<(usize, bool)> = left.iter().rev().map(|&edge| (edge, false)).collect();
    faces.push(draft.face("Left", left_plane, true, &lap));
    let right_plane = draft.plane(DVec3::X * 30.0, DVec3::X);
    let lap: Vec<(usize, bool)> = right.iter().map(|&edge| (edge, true)).collect();
    faces.push(draft.face("Right", right_plane, true, &lap));
    draft.file(&faces)
}

/// The whole wall of a shaft about Z, a rational patch of four quarter turns,
/// its last row of poles standing `slit` short of its first.
pub fn the_ring(radius: f64, height: f64, slit: f64) -> Patch {
    let turn = [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
        (1, 0),
    ];
    let poles = (turn.iter().enumerate())
        .map(|(rank, &(x, y))| {
            let short = if rank == 8 { slit } else { 0.0 };
            let at = DVec2::new(f64::from(x), f64::from(y)) * radius - DVec2::Y * short;
            vec![at.extend(0.0), at.extend(height)]
        })
        .collect();
    let weights = (0..9)
        .map(|rank| vec![if rank % 2 == 0 { 1.0 } else { FRAC_1_SQRT_2 }; 2])
        .collect();
    Patch {
        degrees: [2, 1],
        poles,
        weights: Some(weights),
        knots: [
            vec![(0.0, 3), (1.0, 2), (2.0, 2), (3.0, 2), (4.0, 3)],
            vec![(0.0, 2), (1.0, 2)],
        ],
    }
}

/// The shaft of `radius` by `height` about Z, its wall, the face 'Wall', on
/// `wall` and closed along a seam.
pub fn shaft_walled_by(wall: &Patch, radius: f64, height: f64) -> String {
    let mut draft = Draft::new(Unit::Millimetres);
    let low = draft.vertex(DVec3::X * radius);
    let high = draft.vertex(DVec3::new(radius, 0.0, height));
    let under = draft.arc(DVec3::ZERO, DVec3::Z, low, low);
    let over = draft.arc(DVec3::Z * height, DVec3::Z, high, high);
    let seam = draft.line(low, high);
    let surface = draft.patch(wall);
    let agrees = wall.facing().dot(DVec3::X) > 0.0;
    let lap = [(under, true), (seam, true), (over, false), (seam, false)];
    let round = draft.face("Wall", surface, agrees, &lap);
    let ground = draft.plane(DVec3::ZERO, DVec3::NEG_Z);
    let bottom = draft.face("Bottom", ground, true, &[(under, false)]);
    let ceiling = draft.plane(DVec3::Z * height, DVec3::Z);
    let top = draft.face("Top", ceiling, true, &[(over, true)]);
    draft.file(&[round, bottom, top])
}
