//! What `Lines` notes of two faces, read off its notes themselves: which of
//! them `abut` makes, which `weigh` leaves out, and that they are the notes
//! `share_edges` makes of the same two faces.
//!
//! Beside `brep/crossing/tests.rs` rather than in it, a note's fields being
//! private to this module.

use super::*;

type Note = (usize, usize, [f64; 2], Option<(DVec3, bool)>);

fn at(x: f64, y: f64, z: f64) -> DVec3 {
    DVec3::new(x, y, z)
}

fn noted(lines: &Lines) -> Vec<Note> {
    let mut notes: Vec<Note> = lines
        .0
        .iter()
        .map(|each| (each.anchor, each.face, each.span, each.ends))
        .collect();
    notes.sort_by_key(|note| (note.0, note.1));
    notes
}

fn the_same(found: &[Note], wanted: &[Note]) {
    assert_eq!(found.len(), wanted.len(), "{found:?} against {wanted:?}");
    for (got, want) in found.iter().zip(wanted) {
        let spans = got.2.iter().zip(want.2);
        assert!(
            got.0 == want.0
                && got.1 == want.1
                && got.3 == want.3
                && spans
                    .into_iter()
                    .all(|(near, far)| (near - far).abs() < 1e-12),
            "{got:?} against {want:?}",
        );
    }
}

/// The corners of a face from the `by`th on, which turns neither its edges nor
/// its normal.
fn turned(corners: Triangle, by: usize) -> Triangle {
    [0, 1, 2].map(|at| corners[(at + by) % 3])
}

const START: DVec3 = DVec3::ZERO;

fn end() -> DVec3 {
    at(3.0, 4.0, 0.0)
}

/// A face standing on the edge from the origin to `end`, in z = 0, its normal
/// up.
fn on_the_floor() -> Triangle {
    [START, end(), at(0.0, 4.0, 0.0)]
}

const ONE: usize = 5;
const OTHER: usize = 2;

/// What `abut` answers of the two faces, and what it notes.
fn abutting(one: Triangle, other: Triangle) -> (bool, Vec<Note>) {
    let (one, other) = (Facet::of(&one), Facet::of(&other));
    let mut lines = Lines::default();
    let answer = lines.abut((ONE, &one), (OTHER, &other));
    (answer, noted(&lines))
}

#[test]
fn two_faces_sharing_an_edge_opposite_ways_their_normals_agreeing_abut_and_are_noted_as_share_edges_notes_them()
 {
    let upward = [end(), START, at(6.0, 0.0, 2.0)];
    for (first, second) in (0..9).map(|pair| (pair / 3, pair % 3)) {
        let (one, other) = (turned(on_the_floor(), first), turned(upward, second));
        let (answer, notes) = abutting(one, other);
        assert!(answer, "turned by {first} and {second}");
        let mut sharing = Lines::default();
        sharing.share_edges((ONE, &Facet::of(&one)), (OTHER, &Facet::of(&other)), 1e-9);
        let wanted = noted(&sharing);
        assert_eq!(wanted.len(), 2, "one note on either face's edge");
        the_same(&notes, &wanted);
    }
}

#[test]
fn two_faces_folded_sharply_back_along_their_shared_edge_do_not_abut() {
    let back = [end(), START, at(0.0, 4.0, 1.0)];
    assert_eq!(abutting(on_the_floor(), back), (false, Vec::new()));
}

#[test]
fn two_faces_meeting_square_along_their_shared_edge_do_not_abut() {
    let square = [end(), START, at(3.0, 4.0, 5.0)];
    assert_eq!(abutting(on_the_floor(), square), (false, Vec::new()));
}

#[test]
fn two_faces_running_their_shared_edge_the_same_way_do_not_abut() {
    let same_way = [START, end(), at(0.0, 4.0, 1.0)];
    assert_eq!(abutting(on_the_floor(), same_way), (false, Vec::new()));
}

#[test]
fn two_faces_touching_only_at_a_corner_do_not_abut_whichever_corner_it_is() {
    let at_the_start = [START, at(-4.0, 0.0, 0.0), at(-4.0, -3.0, 0.0)];
    let at_the_end = [end(), end() + at(4.0, 0.0, 0.0), end() + at(4.0, 3.0, 0.0)];
    for touching in [at_the_start, at_the_end] {
        for by in 0..3 {
            let answer = abutting(on_the_floor(), turned(touching, by));
            assert_eq!(answer, (false, Vec::new()), "turned by {by}");
        }
    }
}

const ROOM: f64 = 0.25;

/// Two faces running along the edge from the origin to `end` opposite ways,
/// as `Lines::weigh` is handed them, and what it notes of them when told
/// each's corners stand `over` the other's plane, beside what `share_edges`
/// notes of them with no heights to read.
fn weighed(over: [[f64; 3]; 2]) -> (Vec<Note>, Vec<Note>) {
    let (one, other) = (
        Facet::of(&on_the_floor()),
        Facet::of(&[end(), START, at(6.0, 0.0, 2.0)]),
    );
    let mut weighing = Lines::default();
    weighing.weigh((ONE, &one), (OTHER, &other), over, ROOM);
    let mut sharing = Lines::default();
    sharing.share_edges((ONE, &one), (OTHER, &other), ROOM);
    (noted(&weighing), noted(&sharing))
}

const FAR: [f64; 3] = [4.0, 4.0, -4.0];

#[test]
fn faces_running_along_an_edge_with_two_corners_resting_a_room_and_a_half_off_the_other_s_plane_are_noted()
 {
    let resting = [1.5 * ROOM, 1.5 * ROOM, 4.0];
    for over in [[resting, FAR], [FAR, resting]] {
        let (found, wanted) = weighed(over);
        assert_eq!(wanted.len(), 2, "one note on either face's edge");
        the_same(&found, &wanted);
    }
}

#[test]
fn faces_running_along_an_edge_with_two_corners_resting_exactly_twice_the_room_off_the_other_s_plane_are_noted()
 {
    let resting = [2.0 * ROOM, -2.0 * ROOM, 4.0];
    for over in [[resting, FAR], [FAR, resting]] {
        let (found, wanted) = weighed(over);
        assert_eq!(wanted.len(), 2, "one note on either face's edge");
        the_same(&found, &wanted);
    }
}

#[test]
fn faces_running_along_an_edge_with_one_corner_resting_on_the_other_s_plane_are_not_noted() {
    let one_corner = [0.0, 4.0, 4.0];
    for over in [
        [one_corner, FAR],
        [FAR, one_corner],
        [one_corner, [4.0, 0.0, 4.0]],
    ] {
        let (found, wanted) = weighed(over);
        assert_eq!(wanted.len(), 2, "share_edges would note the edge");
        assert!(found.is_empty(), "{found:?}");
    }
}

#[test]
fn faces_running_along_an_edge_with_two_corners_resting_more_than_twice_the_room_off_the_other_s_plane_are_not_noted()
 {
    let off = [2.5 * ROOM, 2.5 * ROOM, 4.0];
    for over in [[off, FAR], [FAR, off], [off, off]] {
        let (found, wanted) = weighed(over);
        assert_eq!(wanted.len(), 2, "share_edges would note the edge");
        assert!(found.is_empty(), "{found:?}");
    }
}
