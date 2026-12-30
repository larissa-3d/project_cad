//! What the drawing of a free form costs, counted in points and in triangles:
//! in proportion to what the patch asks for, whatever it is written like. The
//! criteria of #1432 are transcribed in `free_form.rs`.

use glam::{DVec2, DVec3};

use super::super::sampling::Samples;
use super::free_form::{border, cells, first_cut, on, viewed};
use crate::brep::topology::Body;
use crate::brep::topology::tests::free_form::bodies::block::{Height, nought_at, product, under};
use crate::brep::topology::tests::free_form::bodies::{Chart, face_of, laid};

/// Waves 5 high about 30, nought at `count` even steps one way of the block and
/// at the thirds the other, or at its own steps there too.
fn waves(count: usize, both: bool) -> (Height, [usize; 2]) {
    let evenly = |count: usize| {
        (0..=count)
            .map(|step| step as f64 / count as f64)
            .collect::<Vec<_>>()
    };
    let [along, across] = [evenly(count), evenly(if both { count } else { 3 })];
    let highest = |roots: &[f64]| {
        (0..=1000)
            .map(|step| {
                let at = f64::from(step) / 1000.0;
                roots.iter().map(|root| at - root).product::<f64>().abs()
            })
            .fold(0.0, f64::max)
    };
    let factor = 5.0 / (highest(&along) * highest(&across));
    let mut height = product(factor, &nought_at(&along), &nought_at(&across));
    height.push((30.0, 0, 0));
    (height, [along.len(), across.len()])
}

/// The place of the graph over `at`, from nought to one across the block.
fn graph(height: &Height, at: DVec2) -> DVec3 {
    let z = (height.iter())
        .map(|&(factor, i, j)| factor * at.x.powi(i as i32) * at.y.powi(j as i32))
        .sum();
    (at * 60.0).extend(z)
}

/// How far a place stands off the graph, along its normal, to a tenth where it
/// is as near as a drawing is.
fn off_the_graph(height: &Height, at: DVec3) -> f64 {
    let under = at.truncate() / 60.0;
    let place = graph(height, under);
    let step = 1e-6;
    let slope = [DVec2::X, DVec2::Y]
        .map(|way| (graph(height, under + way * step).z - place.z) / (60.0 * step));
    (at.z - place.z).abs() / DVec2::from(slope).extend(1.0).length()
}

fn block(height: &Height, degrees: [usize; 2]) -> Body {
    let listing = under(height.clone(), degrees, &Chart::plain(), DVec3::ZERO);
    laid("the block", &listing)
}

/// Whichever even shares of a piece a drawing reads its bend at, one of these
/// is level at all of them, one way.
#[test]
fn waves_level_at_even_steps_take_as_many_points_and_triangles_as_their_bend_asks_for() {
    for count in [4, 3, 5, 6, 8] {
        // Eight waves both ways lean more than the kernel holds a patch to.
        for both in [false, true]
            .into_iter()
            .take(if count == 8 { 1 } else { 2 })
        {
            let (height, degrees) = waves(count, both);
            let body = block(&height, degrees);
            for share in [25.0, 5.0] {
                let what = format!("{count} waves, both ways {both}, {share} times the view's");
                let tolerance = share * viewed(&body);
                let [mean, most] = cells(|at| graph(&height, at), tolerance);
                // The points come first: they are what may run away.
                let points = Samples::of(&body, tolerance).count() as f64;
                assert!(
                    points <= 16.0 * most.sqrt() + 32.0,
                    "{what}: {points} points on the edges, for {most} cells at most"
                );
                let cut = first_cut(&body, tolerance, &what);
                let triangles = on(&body, &cut, 0);
                let round = border(&body, &cut, 0);
                assert!(
                    triangles.len() as f64 <= 3.0 * (4.0 * mean + 2.0 * round as f64),
                    "{what}: {} triangles for {mean} cells and {round} points round them",
                    triangles.len()
                );
                let off = (triangles.iter())
                    .flat_map(|[a, b, c]| [(*a + *b + *c) / 3.0, (*a + *b) / 2.0])
                    .map(|at| off_the_graph(&height, at))
                    .fold(0.0, f64::max);
                assert!(off <= 1.1 * tolerance, "{what}: {off} off the waves");
            }
        }
    }
}

/// A hundred thousand times finer than the view, the waves ask for billions of
/// triangles, and for some half a million points on the edges round them.
#[test]
fn a_patch_that_asks_for_too_much_is_left_open_after_bounded_work() {
    let (height, degrees) = waves(4, true);
    let body = block(&height, degrees);
    let tolerance = 1e-5 * viewed(&body);
    let points = Samples::of(&body, tolerance).count();
    assert!(points <= 100_000, "{points} points on twelve edges");
    let cut = body.cut_at(tolerance);
    assert_eq!(cut.uncut, [face_of(&body, 0)], "the waves are left open");
}

#[test]
fn a_twisted_strip_costs_the_same_at_degree_one_as_at_degree_three() {
    let height = vec![(30.0, 0, 0), (20.0, 1, 1)];
    let [ruled, raised] = [1, 3].map(|degree| block(&height, [degree; 2]));
    for share in [25.0, 1.0, 0.2] {
        let tolerance = share * viewed(&ruled);
        let costs = [&ruled, &raised].map(|body| {
            let points = Samples::of(body, tolerance).count();
            let cut = first_cut(body, tolerance, "the twisted block");
            [points, on(body, &cut, 0).len()]
        });
        for (one, other) in costs[0].into_iter().zip(costs[1]) {
            assert!(
                one.max(other) <= 3 * one.min(other),
                "{share} times the view's: {costs:?} points and triangles"
            );
        }
    }
}
