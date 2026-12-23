//! What brep/scale.rs is held to.
//!
//! Closes #1290 — the whole transcription is in
//! `crates/solid/tests/a_step_part_whose_corners_stand_off_its_edges.rs`; this
//! is the scale by itself, with a slack and without.
//! - Every fixture that opens today opens as the same body — a scale of no
//!   slack tells two places apart as it always did, to the bit —
//!   `a_scale_of_no_slack_tells_two_places_apart_by_its_reach_alone_to_the_bit`;
//!   and one written before there was a slack is read as one of none —
//!   `a_scale_written_without_a_slack_is_read_as_one_of_none`
//! - A file whose corners are off opens and is bored: a slack wider than a
//!   billionth of the reach is what two places are told apart by, and is
//!   covered once, not twenty times over —
//!   `two_places_closer_than_the_slack_are_one_and_a_hair_covers_it_once`; and
//!   no operation decides finer than either operand —
//!   `a_scale_joined_to_another_keeps_the_larger_reach_and_the_larger_slack`

use serde::de::value::{Error, MapDeserializer};

use super::*;

/// A body smaller than one, one of a few centimetres whose reach no short
/// decimal writes, and one of tens of metres.
const REACHES: [f64; 4] = [0.0, 1.0, 100.0 / 3.0, 54_321.123_456_789];

#[test]
fn a_scale_of_no_slack_tells_two_places_apart_by_its_reach_alone_to_the_bit() {
    for reach in REACHES {
        let scale = Scale::of(reach);
        let from_reach = 1e-9 * reach.max(1.0);

        assert_eq!(scale.slack(), 0.0, "reach {reach}");
        assert_eq!(
            scale.eps().to_bits(),
            from_reach.to_bits(),
            "reach {reach}: eps {}",
            scale.eps()
        );
        assert_eq!(
            scale.hair().to_bits(),
            (Scale::HAIR * scale.eps()).to_bits(),
            "reach {reach}: hair {}",
            scale.hair()
        );
        assert_eq!(scale.slackened(0.0), scale, "reach {reach}");
    }
}

#[test]
fn two_places_closer_than_the_slack_are_one_and_a_hair_covers_it_once() {
    let plain = Scale::of(100.0);
    let (eps, hair) = (plain.eps(), plain.hair());

    for (slack, slackened_eps, slackened_hair, why) in [
        (eps / 2.0, eps, hair, "finer than a billionth of the reach"),
        (
            eps * 3.0,
            eps * 3.0,
            hair,
            "between that billionth and a hair",
        ),
        (hair * 3.0, hair * 3.0, hair * 3.0, "wider than a hair"),
    ] {
        let scale = plain.slackened(slack);

        assert_eq!(scale.slack(), slack, "a slack {why}");
        assert_eq!(scale.reach(), plain.reach(), "a slack {why}");
        assert_eq!(scale.eps(), slackened_eps, "a slack {why}");
        assert_eq!(scale.hair(), slackened_hair, "a slack {why}");
    }
}

#[test]
fn a_scale_a_hair_wide_keeps_its_slack() {
    let scale = Scale::of(100.0).slackened(1e-3).widened();

    assert_eq!(scale.reach(), Scale::HAIR * 100.0);
    assert_eq!(scale.slack(), 1e-3);
}

#[test]
fn a_scale_joined_to_another_keeps_the_larger_reach_and_the_larger_slack() {
    let far = Scale::of(400.0);
    let loose = Scale::of(30.0).slackened(2e-3);
    let looser_and_nearer = Scale::of(20.0).slackened(4e-3);

    for (one, other, reach, slack) in [
        (far, loose, 400.0, 2e-3),
        (loose, looser_and_nearer, 30.0, 4e-3),
        (far, looser_and_nearer, 400.0, 4e-3),
    ] {
        for joined in [one.joined(other), other.joined(one)] {
            assert_eq!(
                (joined.reach(), joined.slack()),
                (reach, slack),
                "{one:?} joined to {other:?}, whichever comes first"
            );
        }
    }
}

#[test]
fn a_scale_written_without_a_slack_is_read_as_one_of_none() {
    let read = |fields: &[(&'static str, f64)]| {
        let fields = MapDeserializer::<_, Error>::new(fields.iter().copied());
        Scale::deserialize(fields)
    };

    assert_eq!(read(&[("reach", 62.5)]), Ok(Scale::of(62.5)));
    assert_eq!(
        read(&[("reach", 62.5), ("slack", 1e-3)]),
        Ok(Scale::of(62.5).slackened(1e-3))
    );
}
