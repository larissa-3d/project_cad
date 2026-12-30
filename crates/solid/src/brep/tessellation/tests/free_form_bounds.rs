//! What a patch is said to leave a triangle or a side by, held against how far
//! it is seen to, over boxes holding several knots it changes speed at. The
//! criteria of #1432 are transcribed in `free_form.rs`.

use glam::{DVec2, DVec3};

use super::super::bends::Bends;
use crate::brep::surface::{SplineSurface, Surface};
use crate::brep::topology::tests::free_form::bodies::Chart;
use crate::brep::topology::tests::free_form::bodies::block::{evenly, paced, under};
use crate::soundness::Random;

const PIECES: usize = 6;

/// A patch of cubic pieces, `PIECES` each way, bent at random by factors up to
/// `steep`, each piece run
/// `faster` times faster than the one before it.
fn hurried(random: &mut Random, steep: f64, faster: [f64; 2]) -> SplineSurface {
    let mut height = vec![(30.0, 0, 0)];
    for i in 0..=3 {
        for j in 0..=3 {
            height.push((random.between(-steep, steep), i, j));
        }
    }
    let chart = Chart {
        inner: [evenly(PIECES, 3), evenly(PIECES, 3)],
        ..Chart::plain()
    };
    let paces = faster.map(|faster| {
        (0..PIECES)
            .map(|at| faster.powi(at as i32))
            .collect::<Vec<_>>()
    });
    let listing = paced(
        under(height, [3, 3], &chart, DVec3::ZERO),
        [&paces[0], &paces[1]],
    );
    match &listing.faces[0].surface {
        Surface::Spline(patch) => patch.clone(),
        _ => panic!("the first face is the patch"),
    }
}

/// A box of the parameters, as likely thin as wide.
fn around(patch: &SplineSurface, random: &mut Random) -> [DVec2; 2] {
    let sides = patch.pieces().ends.each_ref().map(|ends| {
        let long = ends[ends.len() - 1] - ends[0];
        let wide = long * 10f64.powf(random.between(-2.5, 0.0));
        let low = ends[0] + random.between(0.0, long - wide);
        [low, low + wide]
    });
    [0, 1].map(|end| DVec2::new(sides[0][end], sides[1][end]))
}

#[test]
fn no_patch_leaves_a_triangle_or_a_side_by_more_than_it_is_said_to() {
    let mut random = Random::seeded(1432);
    let (mut worst, mut past, mut asked) = (0.0f64, 0, 0);
    let paces = [
        [1.0, 1.0],
        [1.1, 1.0],
        [1.0, 1.1],
        [1.2, 1.2],
        [1.5, 1.5],
        [3.0, 1.0],
        [2.0, 0.5],
    ];
    for (faster, steep) in
        (paces.into_iter()).flat_map(|faster| [0.0, 0.5, 8.0].map(|steep| (faster, steep)))
    {
        for _ in 0..5 {
            let patch = hurried(&mut random, steep, faster);
            let bends = Bends::of(&patch, 1.0).expect("the patch asks for few cells");
            for _ in 0..200 {
                let [low, high] = around(&patch, &mut random);
                let ends = [0; 3].map(|_| {
                    let share = DVec2::new(random.between(0.0, 1.0), random.between(0.0, 1.0));
                    low + share * (high - low)
                });
                let [a, b, c] = ends.map(|at| patch.point(at));
                let square = (b - a).cross(c - a);
                if square.length() <= 1e-3 * (b - a).length() * (c - a).length() {
                    continue;
                }
                let normal = square.normalize();
                let within = [
                    ends.into_iter().fold(DVec2::INFINITY, DVec2::min),
                    ends.into_iter().fold(DVec2::NEG_INFINITY, DVec2::max),
                ];
                let [said] = bends.off([normal], a, within);
                let (mut seen, mut beside) = (0.0f64, 0.0f64);
                let along = (b - a).normalize();
                for one in 0..=24 {
                    for other in 0..=24 - one {
                        let [s, t] = [one, other].map(|part| f64::from(part) / 24.0);
                        let at = ends[0] * (1.0 - s - t) + ends[1] * s + ends[2] * t;
                        let off = patch.point(at) - a;
                        seen = seen.max(off.dot(normal).abs());
                        if other == 0 {
                            beside = beside.max(off.reject_from(along).length());
                        }
                    }
                }
                let side = bends.beside([ends[0], ends[1]], normal, normal.cross(along));
                for (seen, said) in [(seen, said), (beside, side)] {
                    asked += 1;
                    if seen > said * (1.0 + 1e-9) + 1e-9 {
                        past += 1;
                        worst = worst.max(seen / said);
                    }
                }
            }
        }
    }
    assert!(
        past == 0,
        "{past} of {asked} stand past what is said, up to {worst} times it"
    );
}
