//! A patch whose pieces are run at unlike speeds, or whose poles weigh unlike,
//! draws what it would draw run evenly: it is drawn too, within the tolerance,
//! for triangles in proportion. The criteria of #1432 are transcribed in
//! `free_form.rs`.

use glam::{DVec2, DVec3};

use super::free_form::{border, cells, first_cut, on, viewed};
use super::free_form_cells::off_the_graph;
use crate::brep::surface::Surface;
use crate::brep::topology::tests::free_form::bodies::block::{
    Height, evenly, nought_at, paced, product, under, weighed,
};
use crate::brep::topology::tests::free_form::bodies::{Chart, face_of, laid};

/// A dome that high in the middle, over the flat ring of the block.
fn dome(high: f64) -> Height {
    let mut height = product(16.0 * high, &[0.0, 1.0, -1.0], &[0.0, 1.0, -1.0]);
    height.push((30.0, 0, 0));
    height
}

fn twist() -> Height {
    vec![(30.0, 0, 0), (10.0, 1, 1)]
}

/// Four waves along the block, dying out at its sides.
fn waves() -> Height {
    let along = nought_at(&[0.0, 0.25, 0.5, 0.75, 1.0]);
    let mut height = product(1500.0, &along, &[0.0, 1.0, -1.0]);
    height.push((30.0, 0, 0));
    height
}

/// How many triangles the graph of `height` takes, written in so many pieces
/// each way, every other one run at `pace` times the speed of its neighbours.
fn taken(
    (name, height): (&str, &Height),
    degree: usize,
    pieces: [usize; 2],
    pace: f64,
    share: f64,
) -> usize {
    let what = format!("{name} in {pieces:?} pieces at {pace}, {share} times the view's");
    let chart = Chart {
        inner: pieces.map(|pieces| evenly(pieces, degree)),
        ..Chart::plain()
    };
    let even = under(height.clone(), [degree; 2], &chart, DVec3::ZERO);
    let paces = [1.0, pace];
    let body = laid(&what, &paced(even, [&paces, &paces]));
    let tolerance = share * viewed(&body);
    let cut = first_cut(&body, tolerance, &what);
    let triangles = on(&body, &cut, 0);
    let off = (triangles.iter())
        .flat_map(|[a, b, c]| [(*a + *b + *c) / 3.0, (*a + *b) / 2.0])
        .map(|at| off_the_graph(height, at))
        .fold(0.0, f64::max);
    assert!(off <= 1.1 * tolerance, "{what}: {off} off the graph");
    triangles.len()
}

fn takes_as_many(
    drawing: (&str, &Height),
    degree: usize,
    pieces: [usize; 2],
    pace: f64,
    share: f64,
) {
    let [even, paced] = [1.0, pace].map(|pace| taken(drawing, degree, pieces, pace, share));
    assert!(
        paced <= 2 * even + 32,
        "{} in {pieces:?} pieces at {pace}, {share} times the view's: {paced} triangles, for {even} run evenly",
        drawing.0
    );
}

#[test]
fn a_dome_whose_pieces_run_at_unlike_speeds_is_drawn_as_one_run_evenly_is() {
    for high in [10.0, 1.0] {
        for pieces in [[4, 1], [1, 4], [4, 4]] {
            for share in [5.0, 1.0] {
                takes_as_many(("the dome", &dome(high)), 3, pieces, 3.0, share);
            }
        }
    }
}

#[test]
fn a_twist_whose_pieces_run_at_unlike_speeds_is_drawn_as_one_run_evenly_is() {
    for (pieces, pace) in [([2, 1], 10.0), ([2, 2], 10.0), ([4, 1], 1.5), ([4, 4], 1.5)] {
        for share in [5.0, 1.0] {
            takes_as_many(("the twist", &twist()), 3, pieces, pace, share);
        }
    }
}

#[test]
fn waves_whose_pieces_run_at_unlike_speeds_take_no_more_than_twice_the_triangles() {
    for share in [5.0, 1.0] {
        takes_as_many(("the waves", &waves()), 5, [5, 1], 3.0, share);
    }
}

/// The poles inside weigh from a third to three over five pieces each way: the
/// surface has no knot it creases or bends sharper at.
#[test]
fn a_dome_of_unlike_weights_takes_triangles_in_proportion_to_its_bend() {
    let inner = [evenly(5, 1), evenly(5, 1)];
    let chart = Chart {
        inner,
        ..Chart::plain()
    };
    for degree in [2, 3] {
        for (high, seed) in [(2.0, 0), (2.0, 1), (5.0, 0), (5.0, 1)] {
            let even = under(dome(high), [degree; 2], &chart, DVec3::ZERO);
            let what = format!("degree {degree}, {high} high, seed {seed}");
            let body = laid(&what, &weighed(even, 3.0, seed));
            let Surface::Spline(patch) = body.surface(body.face(face_of(&body, 0)).surface) else {
                panic!("{what}: the first face is the patch");
            };
            for share in [25.0, 5.0] {
                let what = format!("{what}, {share} times the view's");
                let tolerance = share * viewed(&body);
                let cut = first_cut(&body, tolerance, &what);
                let [mean, _] = cells(|at: DVec2| patch.point(at), tolerance);
                let round = border(&body, &cut, 0);
                let triangles = on(&body, &cut, 0).len();
                assert!(
                    triangles as f64 <= 3.0 * (4.0 * mean + 2.0 * round as f64),
                    "{what}: {triangles} triangles for {mean} cells and {round} points round them"
                );
            }
        }
    }
}

/// Two triangles do, however its places run under the poles' weights.
#[test]
fn a_flat_patch_of_unlike_weights_is_drawn_for_next_to_nothing() {
    let inner = [evenly(5, 1), evenly(5, 1)];
    let chart = Chart {
        inner,
        ..Chart::plain()
    };
    for degree in [2, 3] {
        for most in [3.0, 10.0] {
            let what = format!("degree {degree}, weights up to {most}");
            let even = under(dome(0.0), [degree; 2], &chart, DVec3::ZERO);
            let body = laid(&what, &weighed(even, most, 0));
            let cut = first_cut(&body, 25.0 * viewed(&body), &what);
            let triangles = on(&body, &cut, 0).len();
            assert!(triangles <= 100, "{what}: {triangles} triangles");
        }
    }
}
