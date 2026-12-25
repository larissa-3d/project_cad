//! What undoing the folds takes off what may still be looked at, and what is
//! handed back once none is left (#1335), on faces laid by hand: a quad with a
//! thin triangle lying on it across a side, which its other diagonal undoes; the
//! same with a spike through the quad, which crosses it whichever diagonal it is
//! cut along, so that the fold stays.

use glam::DVec3;

use super::super::{Folds, unfolded};
use super::{ByHand, at, laid};
use crate::brep::topology::FaceId;
use crate::soundness::Triangle;

/// How far the faces laid reach, and how close two places are one there.
const REACH: f64 = 40.0;
const EPS: f64 = 1e-9 * REACH;

const PLENTY: usize = 1_000;

struct Folded {
    quad: [DVec3; 4],
    cut: [Triangle; 2],
    thin: Triangle,
    spike: Option<Triangle>,
}

impl Folded {
    /// The corner of the quad its first cut leaves out stands a hair low: the
    /// thin triangle lies flat on that cut, and well above the other.
    fn that_comes_out(place: DVec3) -> Folded {
        let quad = [
            at(0.0, 0.0, 0.0),
            at(12.0, 0.0, 0.0),
            at(12.0, 8.0, 0.0),
            at(0.0, 8.0, -0.02),
        ]
        .map(|corner| place + corner);
        let [v, c, u, d] = quad;
        Folded {
            quad,
            cut: [[u, v, c], [u, d, v]],
            thin: [v, c, place + at(6.0, 0.01, EPS / 2.0)],
            spike: None,
        }
    }

    fn that_stays(place: DVec3) -> Folded {
        let spike = [at(6.0, 5.0, -1.0), at(6.0, 5.0, 1.0), at(6.5, 5.5, 0.0)];
        Folded {
            spike: Some(spike.map(|corner| place + corner)),
            ..Folded::that_comes_out(place)
        }
    }

    fn faces(&self) -> Vec<ByHand<'_>> {
        let alone = [&self.thin].into_iter().chain(&self.spike);
        let alone = alone.map(|face| (face.as_slice(), std::slice::from_ref(face)));
        std::iter::once((self.quad.as_slice(), self.cut.as_slice()))
            .chain(alone)
            .collect()
    }
}

/// The face the folds of `faces` are given up on, and what is left of `left`.
fn undone(faces: &[ByHand], mut left: usize) -> (Option<FaceId>, usize) {
    let (mut drawn, samples, eps, tolerance) = laid(faces, REACH);
    let given_up = unfolded(&mut drawn, &samples, eps, tolerance, &mut left);
    (given_up, left)
}

#[test]
fn a_fold_that_comes_out_leaves_the_count_as_it_was() {
    let folded = Folded::that_comes_out(DVec3::ZERO);
    let (mut drawn, samples, eps, tolerance) = laid(&folded.faces(), REACH);
    let (met, _) = Folds::of(&mut drawn, &samples, eps, tolerance).pass();
    assert!(met > 0, "the thin triangle lies on the quad");

    let (mut drawn, samples, eps, tolerance) = laid(&folded.faces(), REACH);
    let mut left = PLENTY;
    let given_up = unfolded(&mut drawn, &samples, eps, tolerance, &mut left);
    assert_eq!(given_up, None);
    assert_eq!(
        Folds::of(&mut drawn, &samples, eps, tolerance).pass(),
        (0, false),
        "a fold is left",
    );
    assert_eq!(left, PLENTY);
}

#[test]
fn a_fold_that_stays_takes_from_the_count_and_is_given_up_on_its_face_once_that_leaves_none() {
    let folded = Folded::that_stays(DVec3::ZERO);
    let (given_up, left) = undone(&folded.faces(), PLENTY);
    assert_eq!(given_up, None);
    let spent = PLENTY - left;
    assert!(spent > 0, "a fold that stays costs nothing");

    assert_eq!(undone(&folded.faces(), spent + 1), (None, 1));
    let (given_up, left) = undone(&folded.faces(), spent);
    assert_eq!(left, 0);
    assert!(given_up.is_some(), "nothing is left, and no fold given up");
}

#[test]
fn a_fold_that_comes_out_gives_back_nothing_of_what_one_that_stays_in_the_same_pass_cost() {
    let stays = Folded::that_stays(at(20.0, 20.0, 0.0));
    let (_, left) = undone(&stays.faces(), PLENTY);
    let alone = PLENTY - left;

    let comes_out = Folded::that_comes_out(DVec3::ZERO);
    for faces in [
        [comes_out.faces(), stays.faces()].concat(),
        [stays.faces(), comes_out.faces()].concat(),
    ] {
        let (given_up, left) = undone(&faces, PLENTY);
        assert_eq!(given_up, None);
        assert_eq!(
            PLENTY - left,
            2 * alone,
            "the fold that comes out calls for a second pass, and the one that stays, which \
             costs {alone}, is tried in both",
        );
    }
}

#[test]
fn with_nothing_left_the_face_of_the_first_fold_met_is_given_up_and_no_triangle_is_cut_the_other_way()
 {
    let clear = [
        at(30.0, 30.0, 0.0),
        at(35.0, 30.0, 0.0),
        at(30.0, 35.0, 0.0),
    ];
    let folded = Folded::that_comes_out(DVec3::ZERO);
    let mut faces: Vec<ByHand> = vec![(&clear, std::slice::from_ref(&clear))];
    faces.extend(folded.faces());
    let (mut drawn, samples, eps, tolerance) = laid(&faces, REACH);
    let was: Vec<Vec<[usize; 3]>> = drawn.iter().map(|each| each.triangles.clone()).collect();

    let mut left = 0;
    let given_up = unfolded(&mut drawn, &samples, eps, tolerance, &mut left);

    assert_eq!(given_up, Some(drawn[1].face), "the quad's face");
    assert_eq!(left, 0);
    let now: Vec<Vec<[usize; 3]>> = drawn.iter().map(|each| each.triangles.clone()).collect();
    assert_eq!(now, was);
}

#[test]
fn with_nothing_left_faces_that_meet_without_folding_are_not_given_up() {
    let [p, q] = [at(0.0, 0.0, 0.0), at(12.0, 0.0, 0.0)];
    let flat = [p, q, at(6.0, 6.0, 0.0)];
    let wall = [q, p, at(6.0, 0.0, -6.0)];
    let faces: [ByHand; 2] = [(&flat, &[flat]), (&wall, &[wall])];
    assert_eq!(undone(&faces, 0), (None, 0));
}
