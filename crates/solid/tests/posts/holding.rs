//! A pair of posts joined and cut, held to the quadrature and to every rule a
//! body keeps.

use larissa_solid::Lean;
use larissa_solid::brep::Body;
use larissa_solid::soundness::{closed, listed, uncrossed};

use super::quadrature::{Meeting, shared};
use super::{DRAWN_AT, EXACT, Post};

/// Two walls joined and cut, each the first operand in turn: every body
/// exact, listed, whole and uncrossed as it is drawn, and the lean noted.
pub fn joined_and_cut(
    wall: &Post<impl Fn(f64, f64) -> f64>,
    leaning: &Post<impl Fn(f64, f64) -> f64>,
    meeting: Meeting,
    degrees: f64,
) {
    let shared = shared(wall, leaning, meeting);
    let both = wall.volume + leaning.volume;
    for (what, answered, reasoned) in [
        (
            "the wall joined to the leaning one",
            wall.body.joined(&leaning.body),
            both - shared,
        ),
        (
            "the leaning wall joined to the wall",
            leaning.body.joined(&wall.body),
            both - shared,
        ),
        (
            "the wall cut by the leaning one",
            wall.body.cut_by(&leaning.body),
            wall.volume - shared,
        ),
        (
            "the leaning wall cut by the wall",
            leaning.body.cut_by(&wall.body),
            leaning.volume - shared,
        ),
    ] {
        let what = format!("{what}, leaning {degrees} degrees");
        let body = answered.unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));
        let volume = body.volume();
        assert!(
            (volume - reasoned).abs() <= EXACT * both,
            "{what}: the exact volume is {volume}, the quadrature {reasoned}"
        );
        let reach = body.scale().reach();
        assert_eq!(listed(&body.listing(), reach), Ok(()), "{what}");
        for share in DRAWN_AT {
            let triangles = body.triangles(share * reach);
            assert_eq!(closed(&triangles), Ok(()), "{what}, drawn at {share}");
            assert_eq!(uncrossed(&triangles), Ok(()), "{what}, drawn at {share}");
        }
        noted(&body, degrees, &what);
    }
}

/// The step noted as leaning `degrees`: the walls lean abreast, and each
/// one's ends off square to the other's axis by as much, so either is the
/// step's least lean.
fn noted(body: &Body, degrees: f64, what: &str) {
    let unstable = body
        .unstable()
        .unwrap_or_else(|| panic!("{what}: the step is noted unstable"));
    assert!(
        matches!(unstable.lean, Lean::Abreast | Lean::Square),
        "{what}: noted {:?}",
        unstable.lean
    );
    assert!(
        ((unstable.degrees - degrees) / degrees).abs() <= 1e-6,
        "{what}: noted {} degrees off",
        unstable.degrees
    );
}
