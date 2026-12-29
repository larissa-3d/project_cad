//! Outlines and voids drawn at random, and what a blend of such a part may be:
//! right, or declined for the matter it lacks.

use std::f64::consts::TAU;

use glam::DVec2;
use larissa_solid::profile::Contour;
use larissa_solid::soundness::{Random, closed, uncrossed};
use larissa_solid::{Declined, EdgeName};

use super::in_the_way::Cut;
use super::{Blend, EXACT, Part, off_the_outline, rounded, square};

/// A rounded outline drawn at random: a rectangle, a bracket or a polygon of
/// unequal sides, each corner its own radius or all alike. None is under
/// twice its widest corner across.
pub fn drawn(random: &mut Random) -> Contour {
    let (sharp, widest) = match random.below(3) {
        0 => {
            let [long, wide] = [0; 2].map(|_| random.between(12.0, 40.0));
            let sharp = Contour::rectangle(DVec2::ZERO, DVec2::new(long, wide));
            (sharp.corners, 4.0)
        }
        1 => {
            let [long, wide, arm] = [24.0, 20.0, 10.0].map(|side| side * random.between(1.0, 1.5));
            let corners = [
                [0.0, 0.0],
                [long, 0.0],
                [long, arm],
                [arm, arm],
                [arm, wide],
                [0.0, wide],
            ];
            (corners.map(DVec2::from).to_vec(), 3.0)
        }
        _ => {
            let (count, reach) = (5 + random.below(4), random.between(12.0, 25.0));
            let corner = |rank: usize| {
                let turned = (rank as f64 + random.between(-0.15, 0.15)) * TAU / count as f64;
                DVec2::from_angle(turned) * reach
            };
            ((0..count).map(corner).collect(), 3.0)
        }
    };
    let alike = random.chance(0.5).then(|| random.between(0.5, widest));
    let radii: Vec<f64> = (sharp.iter())
        .map(|_| alike.unwrap_or_else(|| random.between(0.5, widest)))
        .collect();
    rounded(&sharp, &radii)
}

/// A square void behind a corner of the outline, its middle no further back
/// from it than twice `value`, and wholly in the matter of a part `high`; none
/// where the draw is not.
pub fn void(random: &mut Random, part: &Part, value: f64) -> Option<Cut> {
    let arcs: Vec<_> = (0..part.runs()).filter_map(|run| part.arc(run)).collect();
    let run = random.below(part.runs());
    let (centre, radius, turn) = part.arc(run).unwrap_or(arcs[0]);
    let from = part.outline.corners[run] - centre;
    let out = match part.arc(run) {
        Some(_) => DVec2::from_angle(turn / 2.0).rotate(from).normalize(),
        None => DVec2::from_angle(random.between(0.0, TAU)),
    };
    let back = random.between(0.1, 2.0) * value;
    let middle = centre + out * (radius - back * turn.signum());
    let half = random.between(0.03, 0.3) * value;
    let top = part.rim - random.between(0.05, 1.5) * value;
    let span = [(top - 2.0 * half).max(0.2), top];
    let outline = square(middle, half);
    let shut_in = span[0] < span[1]
        && (outline.corners.iter()).all(|&corner| {
            let (off, inside) = off_the_outline(&part.outline, corner);
            inside && off > 0.02 * value
        });
    shut_in.then_some(Cut { outline, span })
}

/// Whether a blend of the run, named by one of its edges, is built, and holds
/// it right then: made at the most the part gives, its volume the closed form's
/// but for what is `gone` of the matter it takes off, closed and uncrossed.
/// Declined, `gone` has to be some.
pub fn built_right(
    part: &Part,
    named: &EdgeName,
    (blend, asked): (Blend, f64),
    gone: f64,
    what: &str,
) -> bool {
    let laid = match blend.on(&part.body, std::slice::from_ref(named), asked) {
        Err(declined) => {
            assert_eq!(declined, Declined::Unsupported, "{what}");
            assert!(gone > 0.0, "{what}: declined, with nothing in the way");
            return false;
        }
        Ok(laid) => laid,
    };
    assert!(
        laid.asked == asked && part.may_take(asked, laid.taken),
        "{what}: asked {}, taken at {}",
        laid.asked,
        laid.taken
    );
    let left = part.volume - part.taken_off(blend, laid.taken) + gone;
    let volume = laid.body.volume();
    assert!(
        (volume - left).abs() <= 0.05 * gone + EXACT * left,
        "{what}: it holds {volume}, where the arithmetic leaves {left}, {gone} of the void in \
         the matter taken off"
    );
    let triangles = laid.body.triangles();
    assert_eq!(closed(&triangles), Ok(()), "{what}");
    assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
    true
}
