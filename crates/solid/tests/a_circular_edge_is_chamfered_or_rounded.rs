//! A circular edge of an exact body chamfered or rounded: the rim of a bore,
//! the top of a shaft, the foot of a boss, the rim of a countersink — a circle
//! between a plane square to its axis and a cylinder or a cone about that
//! axis. The chamfer cuts it off, or fills it in, by a cone, the fillet by a
//! torus, each set back by its value along both faces, as on a straight edge
//! (#696, #697). Until #700 the kernel declined every such edge
//! `Unsupported`, at the one place an edge is read.
//!
//! Closes #700 — the whole transcription is here; the bullets held elsewhere
//! are transcribed again, checked, beside the tests that hold them.
//! - A chamfer of the rim of a bore is built. A block with a through bore of
//!   radius `a`, a chamfer of distance `d` on the bore's rim at the top face,
//!   gives a body whose volume is the block's less `π·d²·(a + d/3)` (Pappus on
//!   the removed triangle), to the kernel's billionth; it is sound and
//!   written to STEP exactly —
//!   `a_chamfer_on_the_rim_of_a_bore_takes_off_the_ring_pappus_gives_and_leaves_a_sound_body_written_to_step_exactly`.
//!   Read as: a block 20 by 20 and 10 high, bored through at its middle by a
//!   hole of radius 3 drawn as one whole turn, so that its rim is one edge
//!   with no vertex on it, chamfered 0.8 on the edge between its top and the
//!   bore's wall; "the block's" read as the bored block's, 4000 − 90π, held
//!   first so that the part is the one the arithmetic names. 0.8 stays far
//!   inside the 7 the top gives to its nearest side and the 10 the wall
//!   gives, so that nothing is reduced and 0.8 is asked and taken; and it is
//!   not 1, whose square and cube would let a cut wrong in its power of `d`
//!   through. Sound read as the straight edges' chamfers read it: exact, its
//!   triangles closed, uncrossed, and enclosing its volume within the
//!   drawing's tolerance over its curved faces. Written to STEP exactly read
//!   as #624 reads it: in millimetres, read back by `step_reader` as one
//!   closed solid whose loops lie on their faces within the tolerance the
//!   file declares, no wider than the kernel's, enclosing the kernel's volume
//!   within that tolerance over its area; the chamfer written on a
//!   `CONICAL_SURFACE`, its edges a circle of 3.8 in the top and one of 3 on
//!   the wall 0.8 below it
//! - A chamfer of the top of a shaft and of the foot of a boss is built. The
//!   top of a shaft of radius `a` loses `π·d²·(a − d/3)`; the foot of a boss
//!   of radius `a` standing on a plane (a concave edge) gains
//!   `π·d²·(a + d/3)`. Same checks as 1 —
//!   `a_chamfer_on_the_top_of_a_shaft_takes_off_the_ring_pappus_gives_and_leaves_a_sound_body_written_to_step_exactly`
//!   and
//!   `a_chamfer_at_the_foot_of_a_boss_fills_in_the_ring_pappus_gives_and_leaves_a_sound_body_written_to_step_exactly`.
//!   Read as: a shaft of radius 3 raised 10 from the ground, and a boss of
//!   radius 3 raised 5 from the middle of the top of 1's block, each edge
//!   chamfered 0.8; the chamfer's edges the circles 0.8 along each face from
//!   the edge
//! - A fillet of the same three edges is built. The removed (or added) matter
//!   is the revolved area `d²·(1 − π/4)`, its volume computed in the test by
//!   an independent quadrature of the revolved region, to the quadrature's
//!   own error; sound, exact STEP —
//!   `a_fillet_on_the_rim_of_a_bore_takes_off_the_ring_a_quadrature_measures_and_leaves_a_sound_body_written_to_step_exactly`,
//!   `a_fillet_on_the_top_of_a_shaft_takes_off_the_ring_a_quadrature_measures_and_leaves_a_sound_body_written_to_step_exactly`
//!   and
//!   `a_fillet_at_the_foot_of_a_boss_fills_in_the_ring_a_quadrature_measures_and_leaves_a_sound_body_written_to_step_exactly`.
//!   Read as: the edges of 1 and 2 rounded 0.8. The region is the one between
//!   the edge's two faces and the arc of 0.8 tangent to both, whose area is
//!   `d²·(1 − π/4)`; its volume turned whole about the axis is summed in the
//!   test by Simpson's rule along its outline, π∮ρ²dz by Green's theorem,
//!   and the quadrature's own error read as the gap to the same sum at half
//!   its steps, added to the kernel's billionth. The round written on a
//!   `TOROIDAL_SURFACE`, its edges the circles where it leaves each face
//! - The rim of a countersink is built. The edge between a plane and a cone,
//!   chamfered and rounded, same checks —
//!   `a_chamfer_on_the_rim_of_a_countersink_takes_off_the_ring_pappus_gives_and_leaves_a_sound_body_written_to_step_exactly`
//!   and
//!   `a_fillet_on_the_rim_of_a_countersink_takes_off_the_ring_a_quadrature_measures_and_leaves_a_sound_body_written_to_step_exactly`.
//!   Read as: 1's bored block countersunk at 90°, a cone about the bore's
//!   axis from a radius of 5 in the top down to the bore's 3, 2 below; its
//!   rim, between the top and that cone, meets at 135° in the matter. `d` is
//!   the set-back along each face, as on a straight edge, so the triangle the
//!   chamfer takes off has its sides `d` along the top and `d` down the cone:
//!   for the cone's half-angle φ of 45°, its area is `d²·cos φ/2` and its
//!   centroid stands `5 + d·(1 − sin φ)/3` from the axis, and by Pappus the
//!   chamfer takes `π·d²·cos φ·(5 + d·(1 − sin φ)/3)`. The fillet of 0.8,
//!   tangent to both, set back `0.8/tan 67.5°` along each, its volume by 3's
//!   quadrature
//! - The value is reduced to what fits. A chamfer or a fillet asked wider
//!   than the wall or the face leaves holds is built with the value that
//!   fits, and both values are reported as `asked` and `taken`; one pin each
//!   for the bore's rim, the shaft's top and the boss's foot —
//!   `a_chamfer_or_a_fillet_on_the_rim_of_a_bore_asked_more_than_its_faces_give_takes_what_fits_and_reports_both_values`,
//!   `a_chamfer_or_a_fillet_on_the_top_of_a_shaft_asked_more_than_its_faces_give_takes_what_fits_and_reports_both_values`
//!   and
//!   `a_chamfer_or_a_fillet_at_the_foot_of_a_boss_asked_more_than_its_faces_give_takes_what_fits_and_reports_both_values`.
//!   Read as the straight edges read it (#696, #697): a value asked past what
//!   a face gives takes that face's whole width, the face taken whole. The
//!   bore's rim through a plate 2 thick, asked 5: the wall gives 2 and the
//!   top 7, so 2 is taken, the cone or the round running down to the floor.
//!   The shaft's top, radius 3 and 10 high, asked 5: the top gives its whole
//!   radius, 3, to the axis, so 3 is taken, the chamfer ending on a point of
//!   the axis and the round on a half ball — decided from that precedent
//!   rather than a value a hair short of the radius that keeps a sliver of
//!   top. The boss's foot, radius 3 and 2 high on 1's block, asked 5: the
//!   boss's wall gives 2, so 2 is taken, the fill running up to the boss's
//!   top. Each sound as 1 reads it, its volume by 3's quadrature, chamfer and
//!   fillet alike. Found in review: the room a face leaves may be set by
//!   another feature on it rather than by its own outline —
//!   `a_chamfer_or_a_fillet_on_the_rim_of_one_of_two_bores_1_apart_asked_more_than_the_top_between_them_gives_takes_the_gap_and_reports_both_values`,
//!   `a_chamfer_or_a_fillet_on_the_rim_of_a_bore_1_from_the_block_s_side_asked_more_than_the_top_gives_takes_the_gap_and_reports_both_values`
//!   and
//!   `a_chamfer_or_a_fillet_at_the_foot_of_a_boss_1_from_the_block_s_side_asked_more_than_the_top_gives_takes_the_gap_and_reports_both_values`.
//!   Read as a straight edge reads a hole bored behind it (#696's
//!   `a_chamfer_asked_more_than_the_top_gives_up_to_a_round_hole_takes_as_much_on_either_side_of_the_part`,
//!   and a fillet there, which takes the same): the value taken is the gap
//!   the top leaves between the rim and that feature, 1, the blend's circle
//!   in the top touching the feature at one point. Two bores of 3 in 1's
//!   block whose rims stand 1 apart, a bore and a boss of 3 whose rim and
//!   foot stand 1 from the block's side, each asked 5; neither the wall, 10
//!   or the boss's 5, nor the top's other sides give less. The same touch from
//!   a boss beside the boss, whose matter stands inside the cylinder the fill
//!   touches rather than outside it —
//!   `a_chamfer_or_a_fillet_at_the_foot_of_one_of_two_bosses_1_apart_asked_more_than_the_top_between_them_gives_takes_the_gap_and_reports_both_values`.
//!   And a neighbour within the kernel's tolerance, a bore whose rim stands
//!   1e-7 from the block's side or touches it, asked 5: never a wrong body —
//!   declined, or built exact taking no more than that gap and the kernel's
//!   widest tolerance, holding what the arithmetic leaves at the value taken
//!   — `a_chamfer_or_a_fillet_on_the_rim_of_a_bore_a_hair_from_or_touching_the_block_s_side_is_declined_or_holds_what_the_arithmetic_leaves`.
//!   The rule the boolean lets such a touch through by is held on both its
//!   sides in `src/brep/combine/clear/tests/touching.rs`. Found by mutation
//!   testing: the room is read off each feature the face holds at the point
//!   of that feature nearest the rim, and down a cone to where it ends. In a
//!   top 30 by 30 bored with a hole of 3 at its middle, a neighbour of 3
//!   standing 1 away toward y, asked 5, and the round end of a slot facing
//!   the rim 1 away, asked 1.5, give the gap —
//!   `a_chamfer_or_a_fillet_on_the_rim_of_a_bore_whose_neighbour_1_away_stands_toward_y_takes_the_gap_and_reports_both_values`
//!   and
//!   `a_chamfer_or_a_fillet_on_the_rim_of_a_bore_whose_top_holds_a_slot_whose_round_end_faces_it_1_away_takes_the_gap_and_reports_both_values`;
//!   a half-round pocket whose round turns away, its whole circle 2.49 from
//!   the rim but its corners 3.71, and a pocket whose side's line passes 1
//!   from the rim but whose nearest corner stands 4.21 off, give the value
//!   asked between, 2.8 and 2 —
//!   `a_chamfer_or_a_fillet_on_the_rim_of_a_bore_beside_a_half_round_pocket_whose_round_turns_away_from_it_takes_the_value_asked_whole`
//!   and
//!   `a_chamfer_or_a_fillet_on_the_rim_of_a_bore_beside_a_pocket_whose_side_runs_on_toward_the_rim_takes_the_value_asked_whole`;
//!   and a cone gives its slant: 2 of the countersink's 2√2 down to its bore,
//!   2.5 of a conical pit's 3√2 down to its point —
//!   `a_chamfer_or_a_fillet_of_2_on_the_rim_of_a_countersink_whose_cone_gives_2_8_takes_2_whole`
//!   and
//!   `a_chamfer_or_a_fillet_on_the_rim_of_a_conical_pit_takes_the_value_asked_whole_short_of_its_point`
//! - The step replays by name. A part whose history chamfers or rounds a
//!   circular edge reopens, replays and gives the same body; the existing
//!   decline pins
//!   `a_chamfer_or_a_fillet_the_kernel_declines_records_nothing_and_says_why`
//!   (`crates/part/tests/an_edge_is_chamfered_or_rounded.rs`) and
//!   `a_chamfer_on_the_round_rim_of_a_disc_is_declined_as_unsupported`
//!   (`crates/solid/tests/a_chamfer_cuts_one_straight_edge.rs`) are rewritten
//!   on an edge that is still declined, since a disc's rim now builds — no
//!   test: not in this file, the step of a history is `larissa_part`'s; held
//!   in `crates/part/tests/an_edge_is_chamfered_or_rounded.rs` by
//!   `a_part_whose_history_chamfers_or_rounds_the_rim_of_a_bore_reopens_and_replays_to_the_same_body`
//!   and by its decline pin, kept under its name and laid on an oval's
//!   elliptic rim; the disc's pin rewritten in
//!   `crates/solid/tests/a_chamfer_cuts_one_straight_edge.rs` as
//!   `a_chamfer_on_the_elliptic_rim_of_an_oval_disc_is_declined_as_unsupported`
//! - What stays declined, is. A circular edge between two curved faces that
//!   are not a plane and a coaxial cylinder or cone, an elliptic edge, and a
//!   straight edge tangent to its neighbour still return `Unsupported` with
//!   their reason, never a wrong body —
//!   `a_chamfer_or_a_fillet_on_the_circle_where_a_ball_meets_a_coaxial_shaft_is_declined_as_unsupported`,
//!   `a_chamfer_or_a_fillet_on_the_elliptic_rim_of_an_oval_boss_is_declined_as_unsupported`
//!   and
//!   `a_chamfer_or_a_fillet_on_a_straight_edge_running_on_tangentially_into_a_round_is_still_declined_as_unsupported`.
//!   Read as: a ball of 5 bored along its axis by a hole of 3, on the circle
//!   where the sphere meets the bore, 4 above the centre; the top rim and the
//!   foot of an oval boss 4 by 2.5 raised 5 on 1's block; the front of a
//!   slot whose round end leaves it tangentially. Beside the issue's list,
//!   two circles in neither the list it builds nor the one it declines — the
//!   rim of a dome, a plane against a sphere, and a circle a plane cuts from
//!   a ring, a plane against a torus — pinned declined as the kernel declines
//!   them today —
//!   `a_chamfer_or_a_fillet_on_the_rim_of_a_dome_or_on_a_circle_a_plane_cuts_from_a_ring_is_declined_as_unsupported`.
//!   Found in review, two more the step does not build: an arc short of a
//!   whole circle, the round top edge of a D —
//!   `a_chamfer_or_a_fillet_on_the_round_top_edge_of_a_d_an_arc_short_of_a_whole_circle_is_declined_as_unsupported`
//!   — and two circles named together in one step, the top and the bottom
//!   rims of 1's bore —
//!   `a_chamfer_or_a_fillet_on_the_two_rims_of_a_bore_named_together_in_one_step_is_declined_as_unsupported`.
//!   Found by mutation testing, a blend whose cone or round would cut into
//!   a feature neither of its edge's faces holds, a tunnel 0.2 wide running
//!   under the top 3.1 from the bore's axis —
//!   `a_chamfer_or_a_fillet_on_the_rim_of_a_bore_whose_cut_would_bite_into_a_tunnel_under_the_top_beside_it_is_declined_as_unsupported`.
//!   Each chamfered and rounded, each `Unsupported`

mod step_reader;

use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_4, PI, SQRT_2, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::brep::Scale;
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::soundness::{closed, enclosed, uncrossed};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Declined, EdgeName, Loop, step};

/// How near the arithmetic an exact volume comes, as a fraction of it: the
/// kernel's billionth.
const EXACT: f64 = 1e-9;

/// How far a value a step reports may stand from the one it was given, and a
/// point the body draws along an edge from the curve it is on: what is left
/// is rounding.
const PLACE: f64 = 1e-9;

/// The drawing's tolerance, as a share of the reach of a body's own box,
/// over the area of its curved faces: `body/drawn.rs`'s, which no public
/// constant gives. #956's.
const DRAWN: f64 = 2e-4;

/// The number the top of a part raised from the ground answers to.
const TOP: usize = 1;

/// The block a bore goes through: 20 long, 20 broad and 10 high, standing on
/// the ground's origin.
const BLOCK: [f64; 3] = [20.0, 20.0, 10.0];

/// Where a bore goes through the block, and where a shaft and a boss stand:
/// its middle.
const MIDDLE: DVec2 = DVec2::new(10.0, 10.0);

/// The radius of every bore, shaft and boss here.
const RADIUS: f64 = 3.0;

/// The value every chamfer and fillet here is asked where its faces give it.
const SIZE: f64 = 0.8;

/// How many steps Simpson's rule sums each piece of an outline over: every
/// piece here is a line or an arc, and the sum at half as many steps stands
/// within rounding of it.
const STEPS: usize = 1 << 10;

/// The ground's plane raised to `height`.
fn lifted(height: f64) -> Frame {
    Frame {
        origin: DVec3::Z * height,
        u: DVec3::X,
        v: DVec3::Y,
    }
}

/// An outline with its runs, as the drawing hands it to the exact kernel.
fn profile(outline: Contour) -> Profile<'static> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

/// A circle of `radius` about `centre`, drawn as one whole turn: one edge,
/// and no vertex on it.
fn circle(centre: DVec2, radius: f64) -> Contour {
    Contour {
        corners: vec![centre + DVec2::X * radius],
        runs: vec![Run::Round {
            center: centre,
            turn: TAU,
        }],
    }
}

/// `outline`, drawn on the ground raised to `from`, raised up by `height`: a
/// tool of `part`, its faces numbered past the part's.
fn tool(part: &Body, outline: Contour, from: f64, height: f64) -> Body {
    part.tool_raised(&profile(outline), lifted(from), DVec3::Z * height)
        .expect("the tool raises")
}

/// A block of a length, a breadth and a height standing on the ground's
/// origin, as `larissa_part` builds a first step: its floor numbered nought,
/// its top one, and its sides from two on.
fn block_of([length, breadth, height]: [f64; 3]) -> Body {
    let part = Body::default();
    let raised = tool(
        &part,
        Contour::rectangle(DVec2::ZERO, DVec2::new(length, breadth)),
        0.0,
        height,
    );
    part.union(&raised).expect("the block is built")
}

/// The block of [`BLOCK`].
fn block() -> Body {
    block_of(BLOCK)
}

/// `part` bored through at [`MIDDLE`] by a round hole of `radius`, the tool
/// standing 1 past its floor and past `height`.
fn bored_through(part: &Body, radius: f64, height: f64) -> Body {
    bored_at(part, MIDDLE, radius, height)
}

/// `part` bored through at `centre` by a round hole of `radius`, the tool
/// standing 1 past its floor and past `height`.
fn bored_at(part: &Body, centre: DVec2, radius: f64, height: f64) -> Body {
    let bore = tool(part, circle(centre, radius), -1.0, height + 2.0);
    part.difference(&bore).expect("the bore is cut")
}

/// The block bored through at its middle by a round hole of `radius`.
fn bored(radius: f64) -> Body {
    bored_through(&block(), radius, BLOCK[2])
}

/// A shaft of [`RADIUS`] about [`MIDDLE`], raised `height` from the ground.
fn shaft(height: f64) -> Body {
    let part = Body::default();
    let raised = tool(&part, circle(MIDDLE, RADIUS), 0.0, height);
    part.union(&raised).expect("the shaft is built")
}

/// The block with a boss of [`RADIUS`] about its middle, raised `height` from
/// its top.
fn bossed(height: f64) -> Body {
    bossed_at(MIDDLE, height)
}

/// The block with a boss of [`RADIUS`] about `centre`, raised `height` from
/// its top.
fn bossed_at(centre: DVec2, height: f64) -> Body {
    let block = block();
    let boss = tool(&block, circle(centre, RADIUS), BLOCK[2], height);
    block.union(&boss).expect("the boss is joined")
}

/// The block bored with a hole of [`RADIUS`] and countersunk at 90°: a cone
/// about the bore's axis running from the bore's wall 2 under the top out to
/// a radius of 5 in it, turned whole from the section between the axis and
/// the line ρ = z − 5, from 7 to 11 high.
fn countersunk() -> Body {
    cut_turned(
        &bored(RADIUS),
        [
            DVec2::new(0.0, 7.0),
            DVec2::new(2.0, 7.0),
            DVec2::new(6.0, 11.0),
            DVec2::new(0.0, 11.0),
        ],
    )
}

/// The block with a conical pit at its middle: a cone of 90° from a radius
/// of 3 in the top down to its point on the axis 3 under it, turned whole
/// from the section between the axis and the line ρ = z − 7.
fn pitted() -> Body {
    cut_turned(
        &block(),
        [
            DVec2::new(0.0, 7.0),
            DVec2::new(4.0, 11.0),
            DVec2::new(0.0, 11.0),
        ],
    )
}

/// `part` less the section `(ρ, z)` turned whole about the vertical through
/// [`MIDDLE`].
fn cut_turned<const CORNERS: usize>(part: &Body, section: [DVec2; CORNERS]) -> Body {
    let profile = Profile {
        exact: Some((Contour::straight(section.to_vec()), Vec::new())),
        sampled: Loop::straight(Box::leak(Box::new(section))),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let frame = Frame {
        origin: MIDDLE.extend(0.0),
        u: DVec3::X,
        v: DVec3::Z,
    };
    let along_v = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    let turned = part
        .tool_turned(&profile, frame, &Turn::of(along_v, TAU, 0.0, &profile))
        .expect("the section turns");
    part.difference(&turned).expect("the turned section is cut")
}

/// A ball of `radius` about `centre`, turned whole about the vertical through
/// it, a tool of `part`. #938's.
fn ball_of(part: &Body, centre: DVec3, radius: f64) -> Body {
    let sampled: &'static [DVec2] = Box::leak(
        (0..=32)
            .map(|step| DVec2::from_angle(-PI / 2.0 + PI * f64::from(step) / 32.0) * radius)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    let half = Contour {
        corners: vec![DVec2::new(0.0, -radius), DVec2::new(0.0, radius)],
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
        sampled: Loop::straight(sampled),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let frame = Frame {
        origin: centre,
        u: DVec3::X,
        v: DVec3::Z,
    };
    let along_v = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    part.tool_turned(&profile, frame, &Turn::of(along_v, TAU, 0.0, &profile))
        .expect("the exact kernel turns the ball")
}

/// A ring about the vertical through the origin: a circle of 1.5 centred 5
/// from it, turned whole. #624's.
fn ring() -> Body {
    let (centre, minor) = (DVec2::new(5.0, 0.0), 1.5);
    let sampled: &'static [DVec2] = Box::leak(
        (0..32)
            .map(|step| centre + DVec2::from_angle(TAU * f64::from(step) / 32.0) * minor)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    let profile = Profile {
        exact: Some((circle(centre, minor), Vec::new())),
        sampled: Loop::straight(sampled),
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
        .tool_turned(&profile, frame, &Turn::of(along_v, TAU, 0.0, &profile))
        .expect("the exact kernel turns the ring")
}

/// A slab 40 by 40 about the vertical through the origin, from `from` up by
/// `height`, a tool of `part`.
fn slab(part: &Body, from: f64, height: f64) -> Body {
    tool(
        part,
        Contour::rectangle(DVec2::splat(-20.0), DVec2::splat(20.0)),
        from,
        height,
    )
}

/// Every number some face of the body answers to: a step's, below where the
/// steps' numbers end, and a piece's, past them.
fn numbers(body: &Body) -> BTreeSet<usize> {
    (0..body.faces_end())
        .chain(body.pieces())
        .filter(|&number| body.has_face(number))
        .collect()
}

/// The one number `part` has a face answering to that `before` had not: the
/// wall a step made.
fn the_face_made(before: &Body, part: &Body) -> usize {
    let made: Vec<usize> = numbers(part)
        .difference(&numbers(before))
        .copied()
        .collect();
    let [made] = made[..] else {
        panic!("one face made, where {made:?} were");
    };
    made
}

/// The name of the one edge between the faces numbered `first` and `second`,
/// as the body hands it to whoever points at that edge.
fn edge_between(body: &Body, first: usize, second: usize) -> EdgeName {
    let sides = [vec![first as u32], vec![second as u32]];
    let named: Vec<EdgeName> = body
        .edge_names()
        .into_iter()
        .filter(|name| name.between == sides)
        .collect();
    assert_eq!(
        named.len(),
        1,
        "one edge between {first} and {second}: {named:?}"
    );
    named[0].clone()
}

/// The name of the one edge the body draws wholly through points `along`
/// holds of, as the body hands it to whoever points at that edge.
fn the_edge_drawn(body: &Body, along: impl Fn(DVec3) -> bool, what: &str) -> EdgeName {
    let named: Vec<EdgeName> = body
        .drawn_edges()
        .into_iter()
        .filter(|edge| edge.points.iter().all(|&point| along(point)))
        .map(|edge| edge.name)
        .collect();
    let [name] = &named[..] else {
        panic!("one edge drawn along {what}, where {named:?} are");
    };
    name.clone()
}

/// The name of the one edge the body draws along the circle of `radius` about
/// the vertical through `centre`, at its height.
fn the_circle(body: &Body, centre: DVec3, radius: f64) -> EdgeName {
    the_edge_drawn(
        body,
        |point| {
            (point.z - centre.z).abs() < PLACE
                && (point.truncate().distance(centre.truncate()) - radius).abs() < PLACE
        },
        &format!("the circle of {radius} about {centre}"),
    )
}

/// A chamfer or a fillet, as a value laid on an edge.
#[derive(Clone, Copy, Debug)]
enum Blend {
    Chamfer,
    Fillet,
}

impl Blend {
    /// The edge `edge` of `part` chamfered or rounded at `value`: the body,
    /// the value asked and the value taken.
    fn on(self, part: &Body, edge: &EdgeName, value: f64) -> Result<(Body, f64, f64), Declined> {
        self.on_all(part, std::slice::from_ref(edge), value)
    }

    /// The edges `edges` of `part` chamfered or rounded at `value` in one
    /// step: the body, the value asked and the value taken.
    fn on_all(
        self,
        part: &Body,
        edges: &[EdgeName],
        value: f64,
    ) -> Result<(Body, f64, f64), Declined> {
        match self {
            Blend::Chamfer => part
                .chamfer_edges(edges, value)
                .map(|laid| (laid.body, laid.asked, laid.taken)),
            Blend::Fillet => part
                .fillet_edges(edges, value)
                .map(|laid| (laid.body, laid.asked, laid.taken)),
        }
    }

    /// The outline, in the half-plane through the axis, of what the blend of
    /// `value` takes off, or fills in, at the corner `corner` of a section
    /// whose two faces run from it along `first` and `second`: from the
    /// corner along the first face to where the blend leaves it, across to
    /// where it meets the second — a line for a chamfer set back `value`
    /// along each, an arc of radius `value` tangent to both for a fillet,
    /// set back `value` over the tangent of half the angle between them —
    /// and back along the second.
    fn section(self, corner: DVec2, first: DVec2, second: DVec2, value: f64) -> [Piece; 3] {
        let half = first.angle_to(second).abs() / 2.0;
        let back = match self {
            Blend::Chamfer => value,
            Blend::Fillet => value / half.tan(),
        };
        let (leaves, meets) = (corner + first * back, corner + second * back);
        let across = match self {
            Blend::Chamfer => line(leaves, meets),
            Blend::Fillet => {
                let centre = corner + (first + second).normalize() * value / half.sin();
                let from = (leaves - centre).to_angle();
                let sweep = ((meets - centre).to_angle() - from + PI).rem_euclid(TAU) - PI;
                arc(centre, value, from, from + sweep)
            }
        };
        [line(corner, leaves), across, line(meets, corner)]
    }
}

/// A piece of an outline in the half-plane through an axis, `(ρ, z)` — the
/// distance from the axis and the height along it — at `t` from 0 to 1, and
/// its velocity there.
type Piece = Box<dyn Fn(f64) -> (DVec2, DVec2)>;

fn line(from: DVec2, to: DVec2) -> Piece {
    Box::new(move |t| (from + (to - from) * t, to - from))
}

/// The arc of `radius` about `centre` from the angle `from` to the angle `to`.
fn arc(centre: DVec2, radius: f64, from: f64, to: f64) -> Piece {
    Box::new(move |t| {
        let angle = from + (to - from) * t;
        (
            centre + DVec2::from_angle(angle) * radius,
            DVec2::new(-angle.sin(), angle.cos()) * radius * (to - from),
        )
    })
}

/// `f` summed over [0, 1] by Simpson's rule in `steps`.
fn simpson(f: impl Fn(f64) -> f64, steps: usize) -> f64 {
    let step = 1.0 / steps as f64;
    let inner: f64 = (1..steps)
        .map(|index| f(step * index as f64) * if index % 2 == 1 { 4.0 } else { 2.0 })
        .sum();
    (f(0.0) + inner + f(1.0)) * step / 3.0
}

/// The matter a closed outline sweeps turned whole about its axis, by Green's
/// theorem π∮ρ²dz, whichever way the outline runs, summed by Simpson's rule;
/// and the quadrature's own error, the gap to the same sum at half its steps.
fn swept(outline: &[Piece]) -> (f64, f64) {
    let at = |steps: usize| {
        let around: f64 = outline
            .iter()
            .map(|piece| {
                simpson(
                    |t| {
                        let (point, velocity) = piece(t);
                        point.x * point.x * velocity.y
                    },
                    steps,
                )
            })
            .sum();
        PI * around.abs()
    };
    let (fine, coarse) = (at(STEPS), at(STEPS / 2));
    (fine, (fine - coarse).abs())
}

/// The area a piece sweeps turned whole about its axis, 2π∫ρ ds.
fn swept_area(piece: &Piece) -> f64 {
    2.0 * PI
        * simpson(
            |t| {
                let (point, velocity) = piece(t);
                point.x * velocity.length()
            },
            STEPS,
        )
}

/// Holds that a step's value was asked and taken whole, to rounding.
fn taken_whole(asked: f64, taken: f64, value: f64, what: &str) {
    assert!(
        (asked - value).abs() < PLACE && (taken - value).abs() < PLACE,
        "{what}: asked {asked} and took {taken}, where {value} fits"
    );
}

/// Holds that a step reports the value it was asked, and the smaller one the
/// edge's faces gave it.
fn reduced(asked: f64, taken: f64, (wanted, given): (f64, f64), what: &str) {
    assert!(
        (asked - wanted).abs() < PLACE,
        "{what}: reports {asked} asked, where {wanted} was"
    );
    assert!(
        (taken - given).abs() < PLACE,
        "{what}: took {taken}, where the faces give {given}"
    );
}

/// Holds that a body with curved faces is exact and keeps the rules every
/// solid must: its surface closed, no face through another, the matter it
/// holds what arithmetic promised to the kernel's billionth widened by
/// `error`, the error of the arithmetic, and the matter its triangles enclose
/// within the drawing's tolerance, at the body's reach, over the `curved`
/// area of its faces that are not flat.
fn sound(body: &Body, promised: f64, error: f64, curved: f64, what: &str) {
    assert!(
        body.is_exact(),
        "{what}: the exact kernel computed the body"
    );
    assert!(
        (body.volume() - promised).abs() <= EXACT * promised + error,
        "{what}: the body holds {}, where arithmetic promised {promised}, {:e} of it apart",
        body.volume(),
        (body.volume() - promised).abs() / promised
    );
    let triangles = body.triangles();
    assert_eq!(closed(&triangles), Ok(()), "{what}");
    assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
    let (low, high) = body.bounds().expect("a body has a box");
    let reach = Scale::of(low.abs().max(high.abs()).max_element()).reach();
    let drawn = DRAWN * reach * curved;
    let enclosed = enclosed(&triangles);
    assert!(
        (enclosed - promised).abs() <= drawn + error,
        "{what}: its triangles enclose {enclosed}, where arithmetic promised {promised}, more \
         than the {drawn} the drawing's tolerance gives"
    );
}

/// The kernel's widest tolerance at the body's reach, in millimetres, the
/// body drawn in millimetres: what the kernel lets a surface move by, and so
/// what a file of it may declare. #581's.
fn kernel_tolerance(body: &Body) -> f64 {
    let (low, high) = body.bounds().expect("the body holds matter");
    let reach = low.abs().max(high.abs()).max_element();
    Scale::HAIR * Scale::of(reach).eps()
}

/// The body written to STEP in millimetres and read back as one closed solid
/// whose loops lie on their faces within the tolerance the file declares,
/// that tolerance no wider than the kernel's, and the matter its entities
/// enclose the kernel's, within the tolerance times the area, which is all
/// a surface moved by the tolerance can change; with its text, and what it
/// reads as. #581's.
fn written_exactly(body: &Body, what: &str) -> (String, step_reader::Solid) {
    let text = step::of(body, 1.0)
        .unwrap_or_else(|unwritten| panic!("{what}: not written, {unwritten:?}"));
    let solid = step_reader::read(&text)
        .unwrap_or_else(|fault| panic!("{what}: the file does not read back, {fault}"));
    let tolerance = kernel_tolerance(body);
    assert!(
        solid.uncertainty <= tolerance * (1.0 + 1e-12),
        "{what}: the file declares points one under {} mm, the kernel only under {tolerance} mm",
        solid.uncertainty
    );
    assert!(
        solid.worst <= solid.uncertainty,
        "{what}: a loop stands {} off its face or its edge, the file's tolerance is {}",
        solid.worst,
        solid.uncertainty
    );
    assert_eq!(
        solid.metres_per_unit, 1e-3,
        "{what}: the file is not in millimetres"
    );
    let kernel = body.volume();
    assert!(
        (solid.volume - kernel).abs() <= tolerance * solid.area * (1.0 + 1e-12),
        "{what}: the file encloses {} mm³, the kernel {kernel} mm³",
        solid.volume
    );
    (text, solid)
}

/// Holds that the file has an edge written as the circle of `radius` about
/// `centre`, square to the vertical, within the file's tolerance.
fn has_circle(solid: &step_reader::Solid, centre: DVec3, radius: f64, what: &str) {
    assert!(
        solid.circles.iter().any(|&(at, axis, written)| {
            at.distance(centre) <= solid.uncertainty
                && axis.cross(DVec3::Z).length() <= solid.uncertainty
                && (written - radius).abs() <= solid.uncertainty
        }),
        "{what}: no edge of the file is the circle of {radius} about {centre}: {:?}",
        solid.circles
    );
}

/// A circular edge about the vertical through `axis`, as its section reads
/// it: the corner where it stands, `(ρ, z)`, and the ways its two faces run
/// from it.
struct Edge {
    axis: DVec2,
    corner: DVec2,
    first: DVec2,
    second: DVec2,
}

/// Holds what a blend of [`SIZE`] laid whole on `edge` of `part` leaves: the
/// value asked taken; the body sound, holding `promised`, with its error, the
/// curved faces it had beside the one the blend laid; written to STEP
/// exactly, that face on `surface`, bounded by the circles where it leaves
/// each face.
fn laid_whole(
    part: &Body,
    (blend, edge): (Blend, &Edge),
    (promised, error): (f64, f64),
    curved: f64,
    surface: &str,
    what: &str,
) {
    let name = the_circle(part, edge.axis.extend(edge.corner.y), edge.corner.x);

    let (body, asked, taken) = blend
        .on(part, &name, SIZE)
        .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));

    taken_whole(asked, taken, SIZE, what);
    let section = blend.section(edge.corner, edge.first, edge.second, SIZE);
    sound(
        &body,
        promised,
        error,
        curved + swept_area(&section[1]),
        what,
    );
    let (text, solid) = written_exactly(&body, what);
    assert!(
        text.contains(surface),
        "{what}: the {blend:?} is written on a {surface}"
    );
    for (end, face) in [
        (section[0](1.0).0, "the first"),
        (section[2](0.0).0, "the second"),
    ] {
        has_circle(
            &solid,
            edge.axis.extend(end.y),
            end.x,
            &format!("{what}: where it leaves {face} face"),
        );
    }
}

/// The rim of the bore of [`RADIUS`] in the top of the block: the top runs
/// out from it, the bore's wall down.
fn the_bore_s_rim() -> Edge {
    Edge {
        axis: MIDDLE,
        corner: DVec2::new(RADIUS, BLOCK[2]),
        first: DVec2::X,
        second: -DVec2::Y,
    }
}

/// The top rim of a shaft of [`RADIUS`] raised `height`: the top runs in
/// from it to the axis, the wall down.
fn the_shaft_s_top(height: f64) -> Edge {
    Edge {
        axis: MIDDLE,
        corner: DVec2::new(RADIUS, height),
        first: -DVec2::X,
        second: -DVec2::Y,
    }
}

/// The foot of a boss of [`RADIUS`] on the block's top: the top runs out from
/// it, the boss's wall up.
fn the_boss_s_foot() -> Edge {
    Edge {
        axis: MIDDLE,
        corner: DVec2::new(RADIUS, BLOCK[2]),
        first: DVec2::X,
        second: DVec2::Y,
    }
}

/// The rim of the countersink, 5 from the axis in the block's top: the top
/// runs out from it, the cone down and in at 45°.
fn the_countersink_s_rim() -> Edge {
    Edge {
        axis: MIDDLE,
        corner: DVec2::new(5.0, BLOCK[2]),
        first: DVec2::X,
        second: DVec2::new(-1.0, -1.0).normalize(),
    }
}

/// The matter of the block bored with a hole of [`RADIUS`].
fn bored_block() -> f64 {
    let [length, breadth, height] = BLOCK;
    length * breadth * height - PI * RADIUS * RADIUS * height
}

/// The matter of the countersink past the bore: the cone's ring from the
/// bore's wall, π∫((z − 5)² − 9)dz from 8 to 10, which is 44π/3.
const COUNTERSINK: f64 = 44.0 * PI / 3.0;

/// The curved faces of the block bored and countersunk: the bore's wall, 8
/// high, and the cone, 2√2 along its slant from a radius of 3 to one of 5.
fn countersunk_curved() -> f64 {
    2.0 * PI * RADIUS * 8.0 + PI * (RADIUS + 5.0) * 2.0 * SQRT_2
}

#[test]
fn a_chamfer_on_the_rim_of_a_bore_takes_off_the_ring_pappus_gives_and_leaves_a_sound_body_written_to_step_exactly()
 {
    let (a, d) = (3.0, 0.8);
    let [length, breadth, height] = BLOCK;
    let bored = bored(a);
    let block_bored = length * breadth * height - PI * a * a * height;
    assert!(
        (bored.volume() - block_bored).abs() <= EXACT * block_bored,
        "the bored block holds {}, where 4000 − 90π is {block_bored}",
        bored.volume()
    );
    let rim = edge_between(&bored, TOP, the_face_made(&block(), &bored));
    let what = "the rim of the bore";

    let chamfered = bored
        .chamfer(&rim, d)
        .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));

    taken_whole(chamfered.asked, chamfered.taken, d, what);
    let body = &chamfered.body;
    let promised = block_bored - PI * d * d * (a + d / 3.0);
    let curved = 2.0 * PI * a * (height - d) + 2.0 * PI * (a + d / 2.0) * d * SQRT_2;
    sound(body, promised, 0.0, curved, what);
    let (text, solid) = written_exactly(body, what);
    assert!(
        text.contains("CONICAL_SURFACE"),
        "{what}: the chamfer is written on its cone"
    );
    has_circle(
        &solid,
        MIDDLE.extend(height),
        a + d,
        "the chamfer's edge in the top",
    );
    has_circle(
        &solid,
        MIDDLE.extend(height - d),
        a,
        "the chamfer's edge on the bore's wall",
    );
}

#[test]
fn a_chamfer_on_the_top_of_a_shaft_takes_off_the_ring_pappus_gives_and_leaves_a_sound_body_written_to_step_exactly()
 {
    let (a, d, height) = (RADIUS, SIZE, 10.0);
    let part = shaft(height);
    let whole = PI * a * a * height;
    assert!(
        (part.volume() - whole).abs() <= EXACT * whole,
        "the shaft holds {}, where 90π is {whole}",
        part.volume()
    );

    laid_whole(
        &part,
        (Blend::Chamfer, &the_shaft_s_top(height)),
        (whole - PI * d * d * (a - d / 3.0), 0.0),
        2.0 * PI * a * height,
        "CONICAL_SURFACE",
        "the chamfer on the shaft's top",
    );
}

#[test]
fn a_chamfer_at_the_foot_of_a_boss_fills_in_the_ring_pappus_gives_and_leaves_a_sound_body_written_to_step_exactly()
 {
    let (a, d, height) = (RADIUS, SIZE, 5.0);
    let part = bossed(height);
    let whole = BLOCK.iter().product::<f64>() + PI * a * a * height;
    assert!(
        (part.volume() - whole).abs() <= EXACT * whole,
        "the block and its boss hold {}, where 4000 + 45π is {whole}",
        part.volume()
    );

    laid_whole(
        &part,
        (Blend::Chamfer, &the_boss_s_foot()),
        (whole + PI * d * d * (a + d / 3.0), 0.0),
        2.0 * PI * a * height,
        "CONICAL_SURFACE",
        "the chamfer at the boss's foot",
    );
}

#[test]
fn a_fillet_on_the_rim_of_a_bore_takes_off_the_ring_a_quadrature_measures_and_leaves_a_sound_body_written_to_step_exactly()
 {
    let edge = the_bore_s_rim();
    let (rounded_off, error) =
        swept(&Blend::Fillet.section(edge.corner, edge.first, edge.second, SIZE));

    laid_whole(
        &bored(RADIUS),
        (Blend::Fillet, &edge),
        (bored_block() - rounded_off, error),
        2.0 * PI * RADIUS * BLOCK[2],
        "TOROIDAL_SURFACE",
        "the fillet on the bore's rim",
    );
}

#[test]
fn a_fillet_on_the_top_of_a_shaft_takes_off_the_ring_a_quadrature_measures_and_leaves_a_sound_body_written_to_step_exactly()
 {
    let height = 10.0;
    let edge = the_shaft_s_top(height);
    let (rounded_off, error) =
        swept(&Blend::Fillet.section(edge.corner, edge.first, edge.second, SIZE));

    laid_whole(
        &shaft(height),
        (Blend::Fillet, &edge),
        (PI * RADIUS * RADIUS * height - rounded_off, error),
        2.0 * PI * RADIUS * height,
        "TOROIDAL_SURFACE",
        "the fillet on the shaft's top",
    );
}

#[test]
fn a_fillet_at_the_foot_of_a_boss_fills_in_the_ring_a_quadrature_measures_and_leaves_a_sound_body_written_to_step_exactly()
 {
    let height = 5.0;
    let edge = the_boss_s_foot();
    let (filled_in, error) =
        swept(&Blend::Fillet.section(edge.corner, edge.first, edge.second, SIZE));

    laid_whole(
        &bossed(height),
        (Blend::Fillet, &edge),
        (
            BLOCK.iter().product::<f64>() + PI * RADIUS * RADIUS * height + filled_in,
            error,
        ),
        2.0 * PI * RADIUS * height,
        "TOROIDAL_SURFACE",
        "the fillet at the boss's foot",
    );
}

#[test]
fn a_chamfer_on_the_rim_of_a_countersink_takes_off_the_ring_pappus_gives_and_leaves_a_sound_body_written_to_step_exactly()
 {
    let part = countersunk();
    let before = bored_block() - COUNTERSINK;
    assert!(
        (part.volume() - before).abs() <= EXACT * before,
        "the block bored and countersunk holds {}, where 4000 − 90π − 44π/3 is {before}",
        part.volume()
    );
    let (d, half_angle, rim) = (SIZE, FRAC_PI_4, 5.0);
    let taken_off = PI * d * d * half_angle.cos() * (rim + d * (1.0 - half_angle.sin()) / 3.0);

    laid_whole(
        &part,
        (Blend::Chamfer, &the_countersink_s_rim()),
        (before - taken_off, 0.0),
        countersunk_curved(),
        "CONICAL_SURFACE",
        "the chamfer on the countersink's rim",
    );
}

#[test]
fn a_fillet_on_the_rim_of_a_countersink_takes_off_the_ring_a_quadrature_measures_and_leaves_a_sound_body_written_to_step_exactly()
 {
    let edge = the_countersink_s_rim();
    let (rounded_off, error) =
        swept(&Blend::Fillet.section(edge.corner, edge.first, edge.second, SIZE));

    laid_whole(
        &countersunk(),
        (Blend::Fillet, &edge),
        (bored_block() - COUNTERSINK - rounded_off, error),
        countersunk_curved(),
        "TOROIDAL_SURFACE",
        "the fillet on the countersink's rim",
    );
}

/// Holds that a blend asked `asked` on `edge` of `part`, whose faces give
/// only `given`, takes `given` and reports both, and leaves `part`, which
/// holds `whole` and has `curved` of curved faces, sound, less — or, where
/// its faces meet inwards, more — what that blend's section sweeps.
fn reduced_to_what_fits(
    part: &Body,
    edge: &Edge,
    (asked, given): (f64, f64),
    (whole, curved, inwards): (f64, f64, bool),
    what: &str,
) {
    let name = the_circle(part, edge.axis.extend(edge.corner.y), edge.corner.x);

    let laid = [Blend::Chamfer, Blend::Fillet].map(|blend| (blend, blend.on(part, &name, asked)));

    let declined: Vec<String> = laid
        .iter()
        .filter_map(|(blend, laid)| {
            laid.as_ref()
                .err()
                .map(|declined| format!("the {blend:?} declined, {declined:?}"))
        })
        .collect();
    assert!(declined.is_empty(), "{what}: {}", declined.join("; "));
    for (blend, laid) in laid {
        let what = format!("{blend:?} on {what}");
        let (body, reported, taken) = laid.expect("built");
        reduced(reported, taken, (asked, given), &what);
        let section = blend.section(edge.corner, edge.first, edge.second, given);
        let (laid, error) = swept(&section);
        let promised = if inwards { whole + laid } else { whole - laid };
        sound(
            &body,
            promised,
            error,
            curved + swept_area(&section[1]),
            &what,
        );
    }
}

#[test]
fn a_chamfer_or_a_fillet_on_the_rim_of_a_bore_asked_more_than_its_faces_give_takes_what_fits_and_reports_both_values()
 {
    let thick = 2.0;
    let plate = bored_through(&block_of([20.0, 20.0, thick]), RADIUS, thick);
    let edge = Edge {
        corner: DVec2::new(RADIUS, thick),
        ..the_bore_s_rim()
    };

    reduced_to_what_fits(
        &plate,
        &edge,
        (5.0, thick),
        (
            800.0 - PI * RADIUS * RADIUS * thick,
            2.0 * PI * RADIUS * thick,
            false,
        ),
        "the rim of a bore through a plate 2 thick, asked 5, the wall giving 2 and the top 7",
    );
}

#[test]
fn a_chamfer_or_a_fillet_on_the_top_of_a_shaft_asked_more_than_its_faces_give_takes_what_fits_and_reports_both_values()
 {
    let height = 10.0;

    reduced_to_what_fits(
        &shaft(height),
        &the_shaft_s_top(height),
        (5.0, RADIUS),
        (
            PI * RADIUS * RADIUS * height,
            2.0 * PI * RADIUS * height,
            false,
        ),
        "the top of a shaft of 3, 10 high, asked 5, the top giving its whole radius",
    );
}

#[test]
fn a_chamfer_or_a_fillet_at_the_foot_of_a_boss_asked_more_than_its_faces_give_takes_what_fits_and_reports_both_values()
 {
    let height = 2.0;

    reduced_to_what_fits(
        &bossed(height),
        &the_boss_s_foot(),
        (5.0, height),
        (
            BLOCK.iter().product::<f64>() + PI * RADIUS * RADIUS * height,
            2.0 * PI * RADIUS * height,
            true,
        ),
        "the foot of a boss of 3, 2 high, asked 5, the boss's wall giving 2 and the top 7",
    );
}

/// The gap the top leaves between a rim and the feature beside it, in the
/// pins below: a millimetre.
const GAP: f64 = 1.0;

#[test]
fn a_chamfer_or_a_fillet_on_the_rim_of_one_of_two_bores_1_apart_asked_more_than_the_top_between_them_gives_takes_the_gap_and_reports_both_values()
 {
    let apart = 2.0 * RADIUS + GAP;
    let (first, second) = (
        MIDDLE - DVec2::X * apart / 2.0,
        MIDDLE + DVec2::X * apart / 2.0,
    );
    let height = BLOCK[2];
    let part = bored_at(
        &bored_at(&block(), first, RADIUS, height),
        second,
        RADIUS,
        height,
    );
    let edge = Edge {
        axis: first,
        ..the_bore_s_rim()
    };

    reduced_to_what_fits(
        &part,
        &edge,
        (5.0, GAP),
        (
            BLOCK.iter().product::<f64>() - 2.0 * PI * RADIUS * RADIUS * height,
            2.0 * 2.0 * PI * RADIUS * height,
            false,
        ),
        "the rim of one of two bores of 3 whose rims stand 1 apart, asked 5, the top between \
         them giving 1, the wall 10",
    );
}

#[test]
fn a_chamfer_or_a_fillet_on_the_rim_of_a_bore_1_from_the_block_s_side_asked_more_than_the_top_gives_takes_the_gap_and_reports_both_values()
 {
    let centre = DVec2::new(RADIUS + GAP, MIDDLE.y);
    let height = BLOCK[2];
    let part = bored_at(&block(), centre, RADIUS, height);
    let edge = Edge {
        axis: centre,
        ..the_bore_s_rim()
    };

    reduced_to_what_fits(
        &part,
        &edge,
        (5.0, GAP),
        (
            BLOCK.iter().product::<f64>() - PI * RADIUS * RADIUS * height,
            2.0 * PI * RADIUS * height,
            false,
        ),
        "the rim of a bore of 3 whose rim stands 1 from the block's side, asked 5, the top \
         giving 1, the wall 10",
    );
}

#[test]
fn a_chamfer_or_a_fillet_at_the_foot_of_a_boss_1_from_the_block_s_side_asked_more_than_the_top_gives_takes_the_gap_and_reports_both_values()
 {
    let (centre, height) = (DVec2::new(RADIUS + GAP, MIDDLE.y), 5.0);
    let edge = Edge {
        axis: centre,
        ..the_boss_s_foot()
    };

    reduced_to_what_fits(
        &bossed_at(centre, height),
        &edge,
        (5.0, GAP),
        (
            BLOCK.iter().product::<f64>() + PI * RADIUS * RADIUS * height,
            2.0 * PI * RADIUS * height,
            true,
        ),
        "the foot of a boss of 3 whose foot stands 1 from the block's side, asked 5, the top \
         giving 1, the boss's wall 5",
    );
}

#[test]
fn a_chamfer_or_a_fillet_at_the_foot_of_one_of_two_bosses_1_apart_asked_more_than_the_top_between_them_gives_takes_the_gap_and_reports_both_values()
 {
    let height = 5.0;
    let apart = 2.0 * RADIUS + GAP;
    let (first, second) = (
        MIDDLE - DVec2::X * apart / 2.0,
        MIDDLE + DVec2::X * apart / 2.0,
    );
    let part = [first, second].iter().fold(block(), |part, &centre| {
        let boss = tool(&part, circle(centre, RADIUS), BLOCK[2], height);
        part.union(&boss).expect("the boss is joined")
    });
    let edge = Edge {
        axis: first,
        ..the_boss_s_foot()
    };

    reduced_to_what_fits(
        &part,
        &edge,
        (5.0, GAP),
        (
            BLOCK.iter().product::<f64>() + 2.0 * PI * RADIUS * RADIUS * height,
            2.0 * 2.0 * PI * RADIUS * height,
            true,
        ),
        "the foot of one of two bosses of 3 whose feet stand 1 apart, asked 5, the top between \
         them giving 1, the boss's wall 5",
    );
}

/// Holds that `laid`, a blend asked 5 on a rim whose face gives only `gap`
/// before another feature, is declined, or is built exact, took no more than
/// `gap` and the kernel's widest tolerance at the part's reach, and holds
/// `whole` less what that blend's section at the value taken sweeps — never
/// a wrong body.
fn declined_or_of_the_arithmetic(
    laid: Result<(Body, f64, f64), Declined>,
    (blend, edge): (Blend, &Edge),
    (whole, gap): (f64, f64),
    what: &str,
) -> Option<String> {
    let (body, asked, taken) = laid.ok()?;
    let widest = Scale::HAIR * Scale::of(BLOCK[0]).eps();
    if taken > gap + widest {
        return Some(format!(
            "{what}: built, taking {taken} of the {asked} asked, more than the {gap} the top \
             gives, holding {}",
            body.volume()
        ));
    }
    let (laid, error) = swept(&blend.section(edge.corner, edge.first, edge.second, taken));
    let promised = whole - laid;
    let off = (body.volume() - promised).abs();
    (!body.is_exact() || off > EXACT * promised + error).then(|| {
        format!(
            "{what}: built, exact {}, taking {taken}, holding {}, where the arithmetic leaves \
             {promised}",
            body.is_exact(),
            body.volume()
        )
    })
}

#[test]
fn a_chamfer_or_a_fillet_on_the_rim_of_a_bore_a_hair_from_or_touching_the_block_s_side_is_declined_or_holds_what_the_arithmetic_leaves()
 {
    let height = BLOCK[2];
    let whole = BLOCK.iter().product::<f64>() - PI * RADIUS * RADIUS * height;
    let mut wrong = Vec::new();
    for (gap, what) in [
        (1e-7, "a bore whose rim stands 1e-7 from the block's side"),
        (0.0, "a bore whose rim touches the block's side"),
    ] {
        let centre = DVec2::new(RADIUS + gap, MIDDLE.y);
        let block = block();
        let bored = block.difference(&tool(&block, circle(centre, RADIUS), -1.0, height + 2.0));
        let part = match bored {
            Err(_) => continue,
            Ok(part) => part,
        };
        if !part.is_exact() || (part.volume() - whole).abs() > EXACT * whole {
            wrong.push(format!(
                "{what}: the bore leaves {}, where the arithmetic leaves {whole}",
                part.volume()
            ));
            continue;
        }
        let edge = Edge {
            axis: centre,
            ..the_bore_s_rim()
        };
        let rim = part
            .drawn_edges()
            .into_iter()
            .find(|drawn| {
                drawn.points.iter().all(|point| {
                    (point.z - height).abs() < PLACE
                        && (point.truncate().distance(centre) - RADIUS).abs() < PLACE
                })
            })
            .map(|drawn| drawn.name);
        let Some(rim) = rim else {
            continue;
        };
        for blend in [Blend::Chamfer, Blend::Fillet] {
            wrong.extend(declined_or_of_the_arithmetic(
                blend.on(&part, &rim, 5.0),
                (blend, &edge),
                (whole, gap),
                &format!("{blend:?} asked 5 on the rim of {what}"),
            ));
        }
    }

    assert!(wrong.is_empty(), "a wrong body:\n  {}", wrong.join("\n  "));
}

/// The block 30 by 30 and 10 high a bore of [`RADIUS`] goes through at its
/// middle, with room about the bore for the features beside it below.
const WIDE: [f64; 3] = [30.0, 30.0, 10.0];

/// Where the bore goes through [`WIDE`]: its middle.
const WIDE_MIDDLE: DVec2 = DVec2::new(15.0, 15.0);

/// The block [`WIDE`] bored at its middle, and the rim of that bore.
fn wide_bored() -> (Body, Edge) {
    (
        bored_at(&block_of(WIDE), WIDE_MIDDLE, RADIUS, WIDE[2]),
        Edge {
            axis: WIDE_MIDDLE,
            ..the_bore_s_rim()
        },
    )
}

/// `part` with a pocket of `outline` sunk 2 into its top, 10 high.
fn pocketed(part: &Body, outline: Contour) -> Body {
    part.difference(&tool(part, outline, WIDE[2] - 2.0, 3.0))
        .expect("the pocket is cut")
}

/// The matter of [`WIDE`] less its bore of [`RADIUS`], and the area of that
/// bore's wall.
fn wide_bored_block() -> (f64, f64) {
    let [length, breadth, height] = WIDE;
    (
        length * breadth * height - PI * RADIUS * RADIUS * height,
        2.0 * PI * RADIUS * height,
    )
}

#[test]
fn a_chamfer_or_a_fillet_on_the_rim_of_a_bore_whose_neighbour_1_away_stands_toward_y_takes_the_gap_and_reports_both_values()
 {
    let (part, edge) = wide_bored();
    let neighbour = WIDE_MIDDLE + DVec2::Y * (2.0 * RADIUS + GAP);
    let part = bored_at(&part, neighbour, RADIUS, WIDE[2]);
    let (whole, curved) = wide_bored_block();

    reduced_to_what_fits(
        &part,
        &edge,
        (5.0, GAP),
        (whole - PI * RADIUS * RADIUS * WIDE[2], 2.0 * curved, false),
        "the rim of a bore of 3 whose neighbour of 3 stands 1 away toward y, asked 5",
    );
}

#[test]
fn a_chamfer_or_a_fillet_on_the_rim_of_a_bore_whose_top_holds_a_slot_whose_round_end_faces_it_1_away_takes_the_gap_and_reports_both_values()
 {
    let (part, edge) = wide_bored();
    let (near, far) = (
        WIDE_MIDDLE + DVec2::X * (RADIUS + GAP + 1.0),
        WIDE_MIDDLE + DVec2::X * (RADIUS + GAP + 6.0),
    );
    let part = pocketed(
        &part,
        Contour {
            corners: vec![
                near - DVec2::Y,
                far - DVec2::Y,
                far + DVec2::Y,
                near + DVec2::Y,
            ],
            runs: vec![
                Run::Straight,
                Run::Round {
                    center: far,
                    turn: PI,
                },
                Run::Straight,
                Run::Round {
                    center: near,
                    turn: PI,
                },
            ],
        },
    );
    let (whole, curved) = wide_bored_block();

    reduced_to_what_fits(
        &part,
        &edge,
        (1.5, GAP),
        (
            whole - (5.0 * 2.0 + PI) * 2.0,
            curved + 2.0 * PI * 2.0,
            false,
        ),
        "the rim of a bore of 3 whose top holds a slot 2 wide and 2 deep, its round end 1 away, \
         asked 1.5",
    );
}

#[test]
fn a_chamfer_or_a_fillet_on_the_rim_of_a_bore_beside_a_half_round_pocket_whose_round_turns_away_from_it_takes_the_value_asked_whole()
 {
    let (part, edge) = wide_bored();
    let centre = WIDE_MIDDLE + DVec2::splat(6.0);
    let part = pocketed(
        &part,
        Contour {
            corners: vec![centre + DVec2::Y * 3.0, centre - DVec2::Y * 3.0],
            runs: vec![
                Run::Straight,
                Run::Round {
                    center: centre,
                    turn: PI,
                },
            ],
        },
    );
    let (whole, curved) = wide_bored_block();

    reduced_to_what_fits(
        &part,
        &edge,
        (2.8, 2.8),
        (whole - 4.5 * PI * 2.0, curved + PI * 3.0 * 2.0, false),
        "the rim of a bore of 3 beside a half disc of 3 sunk 2, its flat 6 across and its round \
         turned away, its whole circle 2.49 off and its corners 3.71, asked 2.8",
    );
}

#[test]
fn a_chamfer_or_a_fillet_on_the_rim_of_a_bore_beside_a_pocket_whose_side_runs_on_toward_the_rim_takes_the_value_asked_whole()
 {
    let (part, edge) = wide_bored();
    let corner = WIDE_MIDDLE + DVec2::new(RADIUS + GAP, 6.0);
    let part = pocketed(
        &part,
        Contour::rectangle(corner, corner + DVec2::splat(3.0)),
    );
    let (whole, curved) = wide_bored_block();

    reduced_to_what_fits(
        &part,
        &edge,
        (2.0, 2.0),
        (whole - 3.0 * 3.0 * 2.0, curved, false),
        "the rim of a bore of 3 beside a pocket whose side's line passes 1 from it, its nearest \
         corner 4.21 off, asked 2",
    );
}

#[test]
fn a_chamfer_or_a_fillet_of_2_on_the_rim_of_a_countersink_whose_cone_gives_2_8_takes_2_whole() {
    reduced_to_what_fits(
        &countersunk(),
        &the_countersink_s_rim(),
        (2.0, 2.0),
        (bored_block() - COUNTERSINK, countersunk_curved(), false),
        "the rim of a countersink whose cone runs 2√2 down to the bore, asked 2",
    );
}

#[test]
fn a_chamfer_or_a_fillet_on_the_rim_of_a_conical_pit_takes_the_value_asked_whole_short_of_its_point()
 {
    let edge = Edge {
        corner: DVec2::new(RADIUS, BLOCK[2]),
        ..the_countersink_s_rim()
    };

    reduced_to_what_fits(
        &pitted(),
        &edge,
        (2.5, 2.5),
        (
            BLOCK.iter().product::<f64>() - PI * RADIUS * RADIUS * RADIUS / 3.0,
            PI * RADIUS * RADIUS * SQRT_2,
            false,
        ),
        "the rim of a conical pit of 3 whose cone runs 3√2 down to its point, asked 2.5",
    );
}

/// Holds that a chamfer and a fillet on `edge` of `part` are both declined
/// `Unsupported`, never a body.
fn declined_both_ways(part: &Body, edge: &EdgeName, what: &str) {
    for blend in [Blend::Chamfer, Blend::Fillet] {
        let laid = blend.on(part, edge, 0.5);

        assert!(
            matches!(laid, Err(Declined::Unsupported)),
            "{blend:?} on {what}: {}",
            match laid {
                Ok((body, ..)) => format!("built, holding {}", body.volume()),
                Err(declined) => format!("declined {declined:?}"),
            }
        );
    }
}

#[test]
fn a_chamfer_or_a_fillet_on_the_circle_where_a_ball_meets_a_coaxial_shaft_is_declined_as_unsupported()
 {
    let ball = ball_of(&Body::default(), DVec3::ZERO, 5.0);
    let bored = ball
        .difference(&tool(&ball, circle(DVec2::ZERO, RADIUS), -10.0, 20.0))
        .expect("the ball is bored");
    let rim = the_circle(&bored, DVec3::Z * 4.0, RADIUS);

    declined_both_ways(
        &bored,
        &rim,
        "the circle of 3 where a ball of 5 meets the bore along its axis",
    );
}

#[test]
fn a_chamfer_or_a_fillet_on_the_elliptic_rim_of_an_oval_boss_is_declined_as_unsupported() {
    let (along, across, height) = (4.0, 2.5, 5.0);
    let block = block();
    let oval = Contour {
        corners: vec![MIDDLE + DVec2::X * along],
        runs: vec![Run::Oval {
            center: MIDDLE,
            first: DVec2::X * along,
            second: across,
            turn: TAU,
        }],
    };
    let part = block
        .union(&tool(&block, oval, BLOCK[2], height))
        .expect("the oval boss is joined");
    let on_the_oval = |point: DVec3| {
        let from = point.truncate() - MIDDLE;
        ((from.x / along).powi(2) + (from.y / across).powi(2) - 1.0).abs() < PLACE
    };

    for (level, what) in [
        (BLOCK[2] + height, "the top rim of an oval boss"),
        (BLOCK[2], "the foot of an oval boss"),
    ] {
        let rim = the_edge_drawn(
            &part,
            |point| (point.z - level).abs() < PLACE && on_the_oval(point),
            what,
        );

        declined_both_ways(&part, &rim, what);
    }
}

#[test]
fn a_chamfer_or_a_fillet_on_a_straight_edge_running_on_tangentially_into_a_round_is_still_declined_as_unsupported()
 {
    let (end, centre) = (DVec2::new(28.0, 0.0), DVec2::new(28.0, 2.0));
    let part = Body::default();
    let slot = part
        .union(&tool(
            &part,
            Contour {
                corners: vec![DVec2::ZERO, end, 2.0 * centre - end, DVec2::new(0.0, 4.0)],
                runs: vec![
                    Run::Straight,
                    Run::Round {
                        center: centre,
                        turn: PI,
                    },
                    Run::Straight,
                    Run::Straight,
                ],
            },
            0.0,
            20.0,
        ))
        .expect("the slot is built");
    let front = edge_between(&slot, TOP, 2);

    declined_both_ways(
        &slot,
        &front,
        "the front of a slot whose round end leaves it tangentially",
    );
}

#[test]
fn a_chamfer_or_a_fillet_on_the_rim_of_a_dome_or_on_a_circle_a_plane_cuts_from_a_ring_is_declined_as_unsupported()
 {
    let ball = ball_of(&Body::default(), DVec3::ZERO, 5.0);
    let dome = ball
        .difference(&slab(&ball, -10.0, 10.0))
        .expect("the ball is cut to a dome");
    let ring = ring();
    let cut = ring
        .difference(&slab(&ring, 0.5, 10.0))
        .expect("the ring is cut by a plane through its tube");

    for (part, rim, what) in [
        (
            &dome,
            the_circle(&dome, DVec3::ZERO, 5.0),
            "the rim of a dome, a plane against a sphere",
        ),
        (
            &cut,
            the_circle(&cut, DVec3::Z * 0.5, 5.0 + SQRT_2),
            "the outer circle a plane cuts from a ring, a plane against a torus",
        ),
    ] {
        declined_both_ways(part, &rim, what);
    }
}

#[test]
fn a_chamfer_or_a_fillet_on_the_round_top_edge_of_a_d_an_arc_short_of_a_whole_circle_is_declined_as_unsupported()
 {
    let part = Body::default();
    let d = part
        .union(&tool(
            &part,
            Contour {
                corners: vec![MIDDLE - DVec2::X * 5.0, MIDDLE + DVec2::X * 5.0],
                runs: vec![
                    Run::Straight,
                    Run::Round {
                        center: MIDDLE,
                        turn: PI,
                    },
                ],
            },
            0.0,
            4.0,
        ))
        .expect("the D is built");
    let arc = edge_between(&d, TOP, 3);

    declined_both_ways(
        &d,
        &arc,
        "the round top edge of a D, half a circle between its top and its round wall",
    );
}

#[test]
fn a_chamfer_or_a_fillet_on_the_two_rims_of_a_bore_named_together_in_one_step_is_declined_as_unsupported()
 {
    let part = bored(RADIUS);
    let rims = [BLOCK[2], 0.0].map(|level| the_circle(&part, MIDDLE.extend(level), RADIUS));

    for blend in [Blend::Chamfer, Blend::Fillet] {
        let laid = blend.on_all(&part, &rims, 0.5);

        assert!(
            matches!(laid, Err(Declined::Unsupported)),
            "{blend:?} on the top and the bottom rims of a bore named together: {}",
            match laid {
                Ok((body, ..)) => format!("built, holding {}", body.volume()),
                Err(declined) => format!("declined {declined:?}"),
            }
        );
    }
}

#[test]
fn a_chamfer_or_a_fillet_on_the_rim_of_a_bore_whose_cut_would_bite_into_a_tunnel_under_the_top_beside_it_is_declined_as_unsupported()
 {
    let part = bored(RADIUS);
    let part = part
        .difference(&tool(
            &part,
            Contour::rectangle(DVec2::new(-1.0, 13.1), DVec2::new(21.0, 13.3)),
            9.47,
            0.36,
        ))
        .expect("the tunnel is cut");
    let rim = the_circle(&part, MIDDLE.extend(BLOCK[2]), RADIUS);

    for blend in [Blend::Chamfer, Blend::Fillet] {
        let laid = blend.on(&part, &rim, SIZE);

        assert!(
            matches!(laid, Err(Declined::Unsupported)),
            "{blend:?} of 0.8 on the rim of a bore of 3 whose cone or round would cut into a \
             tunnel 0.2 wide running 3.1 from its axis, from 0.17 to 0.53 under the top: {}",
            match laid {
                Ok((body, ..)) => format!("built, holding {}", body.volume()),
                Err(declined) => format!("declined {declined:?}"),
            }
        );
    }
}
