//! A ring turned from a profile with two ridges — the circles of 4 about its
//! axis at z = 1 and z = 3, where its three arcs meet — beside a block whose
//! side stands along the axis near x = 4. To let a fillet's round touch a
//! bore or a block's side beside it, #700 let the boolean through a band of a
//! torus that only touches a plane along its axis or a cylinder of a parallel
//! axis. A review found the rule passing a ridge standing a few of the
//! kernel's tolerances past the side as a touch, and building two shells
//! that cut into each other, which the listing alone passes.
//!
//! Closes #700 — the whole transcription is in
//! `a_circular_edge_is_chamfered_or_rounded.rs`; these bullets hold the part
//! of its "What must not break" that the touch it lets through reaches.
//! - The soundness checks. A ring whose ridges stand past a block's side by
//!   more than the kernel's tolerance is never built as two shells cutting
//!   into each other —
//!   `a_ring_whose_ridges_stand_past_a_block_s_side_by_more_than_the_kernel_s_tolerance_is_declined_or_built_whole_never_as_two_shells_cutting_into_each_other`.
//!   Read as: the side at 4 less 3.5, 2 and 1.0001 times the tolerance two
//!   operands are read at, the larger of their scales' — 1.4e-8 beside the
//!   ring, 1e-8 around it; the ring joined to the block beside it and that
//!   block to the ring, each cut from the other, the block standing around
//!   it less the ring and the ring joined to it. Each declined, or built
//!   listed sound, holding what the arithmetic leaves to its billionth —
//!   which the two shells hold too, the matter they share being some 1e-15 —
//!   and whole: a join or a cavity one shell, the ring less the block a face
//!   on the block's side, the block less the ring and the ring joined to the
//!   block around it a face on the ring's torus
//! - A ring touching the block's side within the tolerance is still built,
//!   sound and of the arithmetic's volume, whichever operand holds it —
//!   `a_ring_whose_ridges_touch_a_block_s_side_within_the_kernel_s_tolerance_is_built_sound_and_of_the_arithmetic_s_volume_whichever_operand_holds_it`.
//!   Read as: the side at 4 and at half the tolerance past it, the six
//!   operations of the bullet above
//! - The rule's geometry, not only its pair of surfaces, decides: a ring
//!   crossing the block's side well past the tolerance is declined or built
//!   right, beside the same ring touching it —
//!   `a_ring_crossing_a_block_s_side_well_past_the_kernel_s_tolerance_is_declined_or_built_whole_of_the_arithmetic_s_volume_beside_the_same_ring_touching_it`.
//!   Read as: the side at 3.6, 3.9 and 3.99, held as the first bullet holds
//!   its crossings, and at 4, held as the second holds its touches. Found in
//!   review: the rule's last line reduced to the pair of surfaces alone
//!   passed the whole suite, building the ring less the block at 3.6 as the
//!   ring whole, 41.353, where the arithmetic leaves 40.933

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::brep::{Body, Curve, Declined, Listing, Surface};
use larissa_solid::profile::{Contour, Frame, Run};
use larissa_solid::soundness::listed;
use larissa_solid::turning::{Axis, Straight, Turn};

/// How near the arithmetic an exact volume comes, as a fraction of it: the
/// kernel's billionth.
const EXACT: f64 = 1e-9;

/// The ring's ridges stand this far from its axis.
const RIDGE: f64 = 4.0;

/// The block beside the ring, or around it, reaches from the side to this x.
const FAR: f64 = 14.0;
const AROUND_FROM: f64 = -10.0;

/// How many steps Simpson's rule sums each of the ring's three arcs over.
const STEPS: usize = 1 << 16;

/// The ring's profile in `(ρ, z)`: an arc of √2.5 about (4.5, −0.5) from
/// (3, 0) out to the ridge at (4, 1), one of 1.25 about (4.75, 2) dipping in
/// to 3.5 and out to the ridge at (4, 3), one of √2.5 about (4.5, 4.5) to
/// (3, 4), and the wall at 3 back down. Every arc turns in from its ends, so
/// the ridges stand furthest from the axis.
fn two_ridges() -> Contour {
    let small = -2.0 * 0.5f64.atan();
    let dip = -2.0 * 1.0f64.atan2(0.75);
    Contour {
        corners: vec![
            DVec2::new(3.0, 0.0),
            DVec2::new(RIDGE, 1.0),
            DVec2::new(RIDGE, 3.0),
            DVec2::new(3.0, 4.0),
        ],
        runs: vec![
            Run::Round {
                center: DVec2::new(4.5, -0.5),
                turn: small,
            },
            Run::Round {
                center: DVec2::new(4.75, 2.0),
                turn: dip,
            },
            Run::Round {
                center: DVec2::new(4.5, 4.5),
                turn: small,
            },
            Run::Straight,
        ],
    }
}

/// The ring: [`two_ridges`] turned whole about the vertical through the
/// origin, by the exact kernel.
fn ring() -> Body {
    let frame = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Z,
    };
    let turn = Turn {
        axis: Axis {
            origin: DVec2::ZERO,
            direction: DVec2::Y,
        },
        angle: TAU,
        resolution: 0.0,
        on_the_axis: 1e-3 * RIDGE,
    };
    let straight =
        Straight::of(&two_ridges(), &[], frame, &turn, 15.0).expect("the profile is straight");
    Body::turned(&straight, frame, &turn).expect("the ring turns")
}

/// A block from x = `from` to `to`, 20 across y and from z = −5 to 9, taking
/// in the ring's height of 4 and more.
fn block(from: f64, to: f64) -> Body {
    Body::raised(
        &Contour::rectangle(DVec2::new(from, -10.0), DVec2::new(to, 10.0)),
        &[],
        Frame {
            origin: DVec3::Z * -5.0,
            u: DVec3::X,
            v: DVec3::Y,
        },
        DVec3::Z * 14.0,
    )
    .expect("the block raises")
}

fn block_volume(from: f64, to: f64) -> f64 {
    (to - from) * 20.0 * 14.0
}

/// How far the ring's outer side stands from its axis at height `z`, from 0
/// to 4: on the first arc up to the ridge at 1, on the second to the ridge at
/// 3, on the third above.
fn outer(z: f64) -> f64 {
    let on = |centre: DVec2, radius: f64| {
        centre.x - (radius * radius - (z - centre.y).powi(2)).max(0.0).sqrt()
    };
    match z {
        z if z <= 1.0 => on(DVec2::new(4.5, -0.5), 2.5f64.sqrt()),
        z if z <= 3.0 => on(DVec2::new(4.75, 2.0), 1.25),
        _ => on(DVec2::new(4.5, 4.5), 2.5f64.sqrt()),
    }
}

/// `f` summed from `low` to `high` by Simpson's rule in `steps`.
fn simpson(f: &impl Fn(f64) -> f64, (low, high): (f64, f64), steps: usize) -> f64 {
    let step = (high - low) / steps as f64;
    let inner: f64 = (1..steps)
        .map(|index| f(low + step * index as f64) * if index % 2 == 1 { 4.0 } else { 2.0 })
        .sum();
    (f(low) + inner + f(high)) * step / 3.0
}

/// `f` summed over the ring's height, arc by arc, and the quadrature's own
/// error, the gap to the same sum at half its steps.
fn over_the_height(f: impl Fn(f64) -> f64) -> (f64, f64) {
    let at = |steps| {
        [(0.0, 1.0), (1.0, 3.0), (3.0, 4.0)]
            .into_iter()
            .map(|piece| simpson(&f, piece, steps))
            .sum::<f64>()
    };
    let (fine, coarse) = (at(STEPS), at(STEPS / 2));
    (fine, (fine - coarse).abs())
}

/// The ring's matter, π∫(ρ² − 3²)dz.
fn ring_volume() -> (f64, f64) {
    let (sum, error) = over_the_height(|z| outer(z).powi(2) - 9.0);
    (PI * sum, PI * error)
}

/// The ring's matter past the plane x = `side`: over each height, the part of
/// the ring's disc of radius ρ past it less the part of its hole's, the hole
/// of 3 never reaching it — the circular segment r² acos(d/r) − d√(r² − d²).
fn ring_past(side: f64) -> (f64, f64) {
    let segment = |radius: f64| {
        if radius <= side {
            0.0
        } else {
            radius * radius * (side / radius).acos() - side * (radius * radius - side * side).sqrt()
        }
    };
    over_the_height(|z| segment(outer(z)))
}

/// An operation between the ring and a block, the ring in either operand.
#[derive(Clone, Copy, Debug)]
enum Step {
    RingJoinedToTheBlockBeside,
    TheBlockBesideJoinedToTheRing,
    RingLessTheBlockBeside,
    TheBlockBesideLessTheRing,
    TheBlockAroundLessTheRing,
    RingJoinedToTheBlockAround,
}

const STEPS_TAKEN: [Step; 6] = [
    Step::RingJoinedToTheBlockBeside,
    Step::TheBlockBesideJoinedToTheRing,
    Step::RingLessTheBlockBeside,
    Step::TheBlockBesideLessTheRing,
    Step::TheBlockAroundLessTheRing,
    Step::RingJoinedToTheBlockAround,
];

/// What a step left whole holds that two shells merely laid together, or one
/// operand left as it was, do not.
enum Whole {
    OneShell,
    AFaceOnTheSide,
    AFaceOnTheRing,
}

impl Step {
    fn around(self) -> bool {
        matches!(
            self,
            Step::TheBlockAroundLessTheRing | Step::RingJoinedToTheBlockAround
        )
    }

    /// The block this step takes, its side at `side`.
    fn block(self, side: f64) -> Body {
        if self.around() {
            block(AROUND_FROM, side)
        } else {
            block(side, FAR)
        }
    }

    fn on(self, ring: &Body, block: &Body) -> Result<Body, Declined> {
        match self {
            Step::RingJoinedToTheBlockBeside | Step::RingJoinedToTheBlockAround => {
                ring.joined(block)
            }
            Step::TheBlockBesideJoinedToTheRing => block.joined(ring),
            Step::RingLessTheBlockBeside => ring.cut_by(block),
            Step::TheBlockBesideLessTheRing | Step::TheBlockAroundLessTheRing => block.cut_by(ring),
        }
    }

    /// The matter the step leaves, the block's side at `side`, and the error
    /// of the arithmetic.
    fn leaves(self, side: f64) -> (f64, f64) {
        let ((ring, ring_error), (past, past_error)) = (ring_volume(), ring_past(side));
        let error = ring_error + past_error;
        let (beside, around) = (block_volume(side, FAR), block_volume(AROUND_FROM, side));
        let kept = match self {
            Step::RingJoinedToTheBlockBeside | Step::TheBlockBesideJoinedToTheRing => {
                ring + beside - past
            }
            Step::RingLessTheBlockBeside => ring - past,
            Step::TheBlockBesideLessTheRing => beside - past,
            Step::TheBlockAroundLessTheRing => around - (ring - past),
            Step::RingJoinedToTheBlockAround => around + past,
        };
        (kept, error)
    }

    /// What the step leaves whole where the ring crosses the block's side.
    fn whole(self) -> Whole {
        match self {
            Step::RingJoinedToTheBlockBeside
            | Step::TheBlockBesideJoinedToTheRing
            | Step::TheBlockAroundLessTheRing => Whole::OneShell,
            Step::RingLessTheBlockBeside => Whole::AFaceOnTheSide,
            Step::TheBlockBesideLessTheRing | Step::RingJoinedToTheBlockAround => {
                Whole::AFaceOnTheRing
            }
        }
    }
}

/// How many shells the listing's faces make, two faces of one shell sharing
/// an edge.
fn shells(listing: &Listing) -> usize {
    let mut of: Vec<usize> = (0..listing.faces.len()).collect();
    fn root(of: &mut [usize], face: usize) -> usize {
        let mut at = face;
        while of[at] != at {
            of[at] = of[of[at]];
            at = of[at];
        }
        at
    }
    for edge in &listing.edges {
        let mut sides = edge.sides.iter().map(|&(face, _)| face);
        if let Some(first) = sides.next() {
            for other in sides {
                let (one, two) = (root(&mut of, first), root(&mut of, other));
                of[one] = two;
            }
        }
    }
    (0..listing.faces.len())
        .filter(|&face| root(&mut of, face) == face)
        .count()
}

/// Whether some face of the listing lies on the plane x = `side`.
fn a_face_on_the_side(listing: &Listing, side: f64) -> bool {
    listing.faces.iter().any(|face| match face.surface {
        Surface::Plane(plane) => {
            plane.normal.cross(DVec3::X).length() < 1e-12
                && plane.distance(DVec3::X * side).abs() < 1e-12
        }
        _ => false,
    })
}

fn a_face_on_a_torus(listing: &Listing) -> bool {
    listing
        .faces
        .iter()
        .any(|face| matches!(face.surface, Surface::Torus(_)))
}

/// What is wrong with a step built: not listed sound, or not holding what
/// the arithmetic leaves to its billionth widened by the arithmetic's own
/// error.
fn unsound_or_off(body: &Body, (kept, error): (f64, f64)) -> Option<String> {
    if let Err(fault) = listed(&body.listing(), body.scale().reach()) {
        return Some(format!("built, but not listed sound: {fault:?}"));
    }
    let off = (body.volume() - kept).abs();
    (off > EXACT * kept + error).then(|| {
        format!(
            "built, holding {}, where the arithmetic leaves {kept}: {:e} of it apart",
            body.volume(),
            off / kept
        )
    })
}

/// What is wrong with a step taken where the ring crosses the block's side
/// at `side`: nothing if it is declined; if built, not sound, off the
/// arithmetic, or not whole — two shells laid together, or an operand left
/// as it was.
fn crossed_wrongly(step: Step, side: f64) -> Option<String> {
    let ring = ring();
    let block = step.block(side);
    let body = step.on(&ring, &block).ok()?;
    if let Some(wrong) = unsound_or_off(&body, step.leaves(side)) {
        return Some(wrong);
    }
    let listing = body.listing();
    match step.whole() {
        Whole::OneShell => (shells(&listing) != 1).then(|| {
            format!(
                "built as {} shells laid together, {} faces",
                shells(&listing),
                listing.faces.len()
            )
        }),
        Whole::AFaceOnTheSide => (!a_face_on_the_side(&listing, side)).then(|| {
            format!(
                "built with no face on the block's side: the ring left as it was, {} faces",
                listing.faces.len()
            )
        }),
        Whole::AFaceOnTheRing => (!a_face_on_a_torus(&listing)).then(|| {
            format!(
                "built with no face on the ring's torus: the block left as it was, {} faces",
                listing.faces.len()
            )
        }),
    }
}

/// What is wrong with a step taken where the ring touches the block's side
/// at `side`: declined, not sound, or off the arithmetic.
fn touched_wrongly(step: Step, side: f64) -> Option<String> {
    let ring = ring();
    let block = step.block(side);
    match step.on(&ring, &block) {
        Err(declined) => Some(format!("declined {declined:?}")),
        Ok(body) => unsound_or_off(&body, step.leaves(side)),
    }
}

/// The tolerance the ring and the block of `step` are read at together, the
/// block's side at the ridges: the larger of their scales'.
fn tolerance(step: Step) -> f64 {
    ring().scale().joined(step.block(RIDGE).scale()).eps()
}

#[test]
fn the_ring_holds_what_the_arithmetic_says_and_reaches_4_from_its_axis_at_its_ridges() {
    let ring = ring();
    let (kept, error) = ring_volume();
    assert!(
        (ring.volume() - kept).abs() <= EXACT * kept + error,
        "the ring holds {}, where π∫(ρ² − 9)dz is {kept}",
        ring.volume()
    );
    let ridges: Vec<f64> = ring
        .listing()
        .edges
        .iter()
        .filter_map(|edge| match edge.curve {
            Curve::Circle(circle) => Some(circle.radius),
            _ => None,
        })
        .collect();
    assert!(
        ridges
            .iter()
            .filter(|&&radius| (radius - RIDGE).abs() < 1e-12)
            .count()
            == 2
            && ridges.iter().all(|&radius| radius <= RIDGE + 1e-12),
        "the ring's edges are circles of {ridges:?}, two of them its ridges of 4 and none further"
    );
}

#[test]
fn a_ring_whose_ridges_stand_past_a_block_s_side_by_more_than_the_kernel_s_tolerance_is_declined_or_built_whole_never_as_two_shells_cutting_into_each_other()
 {
    let mut wrong = Vec::new();
    for step in STEPS_TAKEN {
        let eps = tolerance(step);
        for times in [3.5, 2.0, 1.0001] {
            let side = RIDGE - times * eps;
            if let Some(what) = crossed_wrongly(step, side) {
                wrong.push(format!(
                    "{step:?}, the side {times} tolerances of {eps:e} inside the ridges: {what}"
                ));
            }
        }
    }

    assert!(
        wrong.is_empty(),
        "a ring crossing a block's side past the tolerance:\n  {}",
        wrong.join("\n  ")
    );
}

#[test]
fn a_ring_whose_ridges_touch_a_block_s_side_within_the_kernel_s_tolerance_is_built_sound_and_of_the_arithmetic_s_volume_whichever_operand_holds_it()
 {
    let mut wrong = Vec::new();
    for step in STEPS_TAKEN {
        let eps = tolerance(step);
        for times in [0.0, -0.5] {
            let side = RIDGE - times * eps;
            if let Some(what) = touched_wrongly(step, side) {
                wrong.push(format!(
                    "{step:?}, the side {} tolerances of {eps:e} past the ridges: {what}",
                    -times
                ));
            }
        }
    }

    assert!(
        wrong.is_empty(),
        "a ring touching a block's side within the tolerance:\n  {}",
        wrong.join("\n  ")
    );
}

#[test]
fn a_ring_crossing_a_block_s_side_well_past_the_kernel_s_tolerance_is_declined_or_built_whole_of_the_arithmetic_s_volume_beside_the_same_ring_touching_it()
 {
    let mut wrong = Vec::new();
    for step in STEPS_TAKEN {
        for side in [3.6, 3.9, 3.99] {
            if let Some(what) = crossed_wrongly(step, side) {
                wrong.push(format!("{step:?}, the side at {side}: {what}"));
            }
        }
        if let Some(what) = touched_wrongly(step, RIDGE) {
            wrong.push(format!("{step:?}, the side at the ridges' 4: {what}"));
        }
    }

    assert!(
        wrong.is_empty(),
        "a ring crossing a block's side, or touching it:\n  {}",
        wrong.join("\n  ")
    );
}
