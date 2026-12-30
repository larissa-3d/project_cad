//! Bodies holding a free form cut into triangles, listed by hand in
//! `topology/tests/free_form/bodies.rs`, and what a triangle is held to read
//! off closed forms: the height of a bulge and of a rational dome, the
//! distance to the axis of a round.
//!
//! Closes #1432 — the criteria about the drawing; those about lines are
//! answered in `brep/ray/tests/free_form.rs`, and what it must not break in
//! the two `unmoved.rs`.
//! - The three bodies are drawn whole and closed, every sampled place of a
//!   triangle within the tolerance —
//!   `the_three_bodies_are_drawn_whole_closed_and_within_the_tolerance_at_the_first_cut`
//! - the volume drawn nearing the exact one as fast as the tolerance shrinks,
//!   since what the triangles leave out of a round is their area times how far
//!   they stand under it —
//!   `the_volume_drawn_nears_the_exact_one_as_fast_as_the_tolerance_shrinks`
//! - The number of triangles stays within one and a half times what the
//!   surface's bend asks for —
//!   `a_free_form_takes_no_more_triangles_than_one_and_a_half_times_what_its_bend_asks_for`,
//!   `a_round_on_a_patch_takes_no_triangle_for_its_length`
//! - and the drawing is right at the first cut —
//!   `the_three_bodies_are_drawn_whole_closed_and_within_the_tolerance_at_the_first_cut`
//! - A corner standing off its surface by less than the tolerance does not keep
//!   the refinement from ending, at the view's tolerance and five times finer —
//!   `a_corner_a_little_off_its_patch_does_not_keep_the_refinement_from_ending`
//! - A corner on a straight edge that has inner points is placed in order —
//!   `corners_standing_on_a_straight_edge_are_placed_in_order_among_its_inner_points`
//! - A face bounded by a free-form curve is drawn along that curve, or told
//!   undrawn —
//!   `a_body_a_free_form_curve_bounds_is_drawn_along_it_or_told_undrawn`.

use std::f64::consts::PI;

use glam::{DVec2, DVec3};

use super::super::sampling::Samples;
use crate::brep::VIEWED;
use crate::brep::curve::Curve;
use crate::brep::listing::Listing;
use crate::brep::surface::{SplineSurface, Surface};
use crate::brep::tessellation::{Cut, Cutting};
use crate::brep::topology::tests::free_form::bodies::told::dome;
use crate::brep::topology::tests::free_form::bodies::{
    Chart, Cover, FLOOR, Part, TOP, domed, face_of, laid, rise, rounded, slab,
};
use crate::brep::topology::{Body, Vertex};
use crate::soundness::{closed, enclosed, uncrossed};

/// A body to draw: its listing, how far a place stands off the surface of its
/// face of that rank, none for a flat one, its volume, and the area of its
/// free forms.
struct Drawing {
    what: &'static str,
    listing: fn(&Chart, DVec3) -> Listing,
    off: fn(usize, DVec3) -> Option<f64>,
    volume: f64,
    curved: f64,
}

/// How far `at` stands off the graph of `height`, to first order: short of a
/// hundredth at the coarsest drawing here.
fn off_the_graph(height: impl Fn(DVec2) -> f64, at: DVec3) -> f64 {
    let over = at.truncate();
    let step = 1e-4;
    let slope = [DVec2::X, DVec2::Y]
        .map(|way| (height(over + way * step) - height(over - way * step)) / (2.0 * step));
    (at.z - height(over)).abs() / (1.0 + slope[0] * slope[0] + slope[1] * slope[1]).sqrt()
}

fn drawings() -> [Drawing; 3] {
    [
        Drawing {
            what: "the bulging box",
            listing: |chart, origin| slab(Cover::Bulging, Part::Whole, chart, origin),
            off: |rank, at| match rank {
                TOP => Some(off_the_graph(|over| 10.0 + rise(over), at)),
                FLOOR => Some(off_the_graph(|over| -rise(over), at)),
                _ => None,
            },
            volume: 6000.0 + 2.0 * 5.0 * 600.0 / 9.0,
            curved: 2.0 * 604.785_279_921_8,
        },
        Drawing {
            what: "the domed cube",
            listing: domed,
            off: |rank, at| (rank == 0).then(|| off_the_graph(dome, at)),
            volume: 66_686.108_472_885,
            curved: 1_640.520_470_744_7,
        },
        Drawing {
            what: "the rounded box",
            listing: |chart, origin| rounded(Some(chart), false, origin),
            off: |rank, at| {
                let away = DVec2::new(at.y - 16.0, at.z - 6.0).length();
                (rank == 0).then_some((away - 4.0).abs())
            },
            volume: 30.0 * (184.0 + 4.0 * PI),
            curved: 60.0 * PI,
        },
    ]
}

/// The tolerance the view draws a body at.
pub(super) fn viewed(body: &Body) -> f64 {
    VIEWED * body.reach_of_its_own()
}

/// The triangles of a body as it is first cut, held to what any drawing is:
/// no face left open, closed, uncrossed.
pub(super) fn first_cut(body: &Body, tolerance: f64, what: &str) -> Cut {
    let cut = body.cut_at(tolerance);
    assert!(cut.uncut.is_empty(), "{what}: left open {:?}", cut.uncut);
    closed(&cut.triangles).unwrap_or_else(|flaw| panic!("{what}: not closed, {flaw:?}"));
    uncrossed(&cut.triangles).unwrap_or_else(|flaw| panic!("{what}: crossed, {flaw:?}"));
    cut
}

/// The triangles cut from the face of that rank.
pub(super) fn on(body: &Body, cut: &Cut, rank: usize) -> Vec<[DVec3; 3]> {
    let face = face_of(body, rank);
    (cut.triangles.iter().zip(&cut.faces))
        .filter(|(_, owner)| **owner == face)
        .map(|(corners, _)| *corners)
        .collect()
}

/// The furthest any place spread over the triangles stands off what `off`
/// measures from.
fn furthest(triangles: &[[DVec3; 3]], off: impl Fn(DVec3) -> f64) -> f64 {
    let mut furthest = 0.0f64;
    for [a, b, c] in triangles {
        for one in 0..=6 {
            for other in 0..=6 - one {
                let [s, t] = [one, other].map(|share| f64::from(share) / 6.0);
                furthest = furthest.max(off(*a * (1.0 - s - t) + *b * s + *c * t));
            }
        }
    }
    furthest
}

#[test]
fn the_three_bodies_are_drawn_whole_closed_and_within_the_tolerance_at_the_first_cut() {
    for drawing in drawings() {
        for (rank, chart) in Chart::every().iter().enumerate() {
            for origin in [DVec3::ZERO, DVec3::new(1700.0, -900.0, 3000.0)] {
                // Far from the origin as the plainest way and the oddest write it.
                if origin != DVec3::ZERO && (1..4).contains(&rank) {
                    continue;
                }
                let what = format!("{}, {chart:?}, at {origin}", drawing.what);
                let body = laid(&what, &(drawing.listing)(chart, origin));
                let plainest = rank == 0 && origin == DVec3::ZERO;
                let shares: &[f64] = if plainest { &[25.0, 5.0, 1.0] } else { &[1.0] };
                for share in shares {
                    let tolerance = share * viewed(&body);
                    let what = format!("{what}, within {tolerance}");
                    let cut = first_cut(&body, tolerance, &what);
                    for face in 0..body.face_ids().count() {
                        let triangles = on(&body, &cut, face);
                        assert!(!triangles.is_empty(), "{what}: face {face} is not drawn");
                        let off = furthest(&triangles, |at| {
                            (drawing.off)(face, at - origin).unwrap_or_else(|| {
                                let id = face_of(&body, face);
                                body.surface(body.face(id).surface).distance(at).abs()
                            })
                        });
                        assert!(
                            off <= tolerance * 1.02,
                            "{what}: face {face} is drawn {off} off its surface"
                        );
                    }
                    let gap = enclosed(&cut.triangles) - drawing.volume;
                    assert!(
                        gap.abs() <= tolerance * drawing.curved,
                        "{what}: the triangles enclose {gap} more than the body"
                    );
                    let shown = body.triangles_by_face(tolerance);
                    assert_eq!(shown.cutting, Cutting::from(tolerance), "{what}: cut again");
                }
            }
        }
    }
}

#[test]
fn the_volume_drawn_nears_the_exact_one_as_fast_as_the_tolerance_shrinks() {
    for drawing in drawings() {
        let body = laid(
            drawing.what,
            &(drawing.listing)(&Chart::plain(), DVec3::ZERO),
        );
        let gap = |share: f64| {
            let cut = first_cut(&body, share * viewed(&body), drawing.what);
            (enclosed(&cut.triangles) - drawing.volume).abs()
        };
        // Halving a side leaves a triangle anywhere between the tolerance and a
        // quarter of it: a gap may be four times as near its bound as another.
        let [coarse, viewed, fine] = [32.0, 1.0, 1.0 / 4.0].map(gap);
        assert!(
            viewed <= coarse / 8.0 && fine <= coarse / 32.0,
            "{}: {coarse}, {viewed}, then {fine} off its volume",
            drawing.what
        );
    }
}

/// How many cells of the parameters the bend of a graph asks for within
/// `tolerance`, read at places spread over the patch `at` draws over the unit
/// square: the cell `du` by `dv` of greatest area the bend
/// `(Muu du² + 2 Muv du dv + Mvv dv²) / 8` holds within it has the area
/// `4 tolerance / (√(Muu Mvv) + Muv)`, each `M` along the normal. Then how many,
/// were all of it bent as where it bends most.
pub(super) fn cells(at: impl Fn(DVec2) -> DVec3, tolerance: f64) -> [f64; 2] {
    const SPREAD: usize = 40;
    let h = 1e-3;
    let share = |rank: usize| (rank as f64 + 0.5) / SPREAD as f64;
    let (mut asked, mut most) = (0.0, 0.0f64);
    for one in 0..SPREAD {
        for other in 0..SPREAD {
            let middle = DVec2::new(share(one), share(other));
            let near = |du: f64, dv: f64| at(middle + DVec2::new(du, dv) * h);
            let [along, across] = [
                near(1.0, 0.0) - near(-1.0, 0.0),
                near(0.0, 1.0) - near(0.0, -1.0),
            ];
            let normal = along.cross(across).normalize();
            let twice = near(0.0, 0.0) * 2.0;
            let uu = near(1.0, 0.0) + near(-1.0, 0.0) - twice;
            let vv = near(0.0, 1.0) + near(0.0, -1.0) - twice;
            let uv = (near(1.0, 1.0) + near(-1.0, -1.0) - near(1.0, -1.0) - near(-1.0, 1.0)) / 4.0;
            let [uu, uv, vv] = [uu, uv, vv].map(|bend| bend.dot(normal).abs() / (h * h));
            let cells = ((uu * vv).sqrt() + uv) / (4.0 * tolerance);
            asked += cells;
            most = most.max(cells);
        }
    }
    [asked / (SPREAD * SPREAD) as f64, most]
}

/// How many points stand round the face of that rank.
pub(super) fn border(body: &Body, cut: &Cut, rank: usize) -> usize {
    let lines = body.edge_lines(cut.cutting);
    (body.face(face_of(body, rank)).loops.iter().flatten())
        .map(|coedge| lines[coedge.edge.0 as usize].len() - 1)
        .sum()
}

#[test]
fn a_free_form_takes_no_more_triangles_than_one_and_a_half_times_what_its_bend_asks_for() {
    let bulge = |at: DVec2| {
        let over = at * DVec2::new(30.0, 20.0);
        over.extend(10.0 + rise(over))
    };
    let domed_at = |at: DVec2| {
        let b = at.x * (1.0 - at.x) * at.y * (1.0 - at.y);
        DVec3::new(
            40.0 * at.x + 80.0 * b,
            40.0 * at.y + 80.0 * b,
            40.0 + 240.0 * b,
        ) / (1.0 + 4.0 * b)
    };
    let [bulging, domed, _] = drawings();
    for chart in Chart::every() {
        for share in [25.0, 5.0, 1.0] {
            let bodies = [
                (&bulging, &bulge as &dyn Fn(DVec2) -> DVec3),
                (&domed, &domed_at),
            ];
            for (drawing, at) in bodies {
                let what = format!("{}, {chart:?}, {share} times the view's", drawing.what);
                let body = laid(&what, &(drawing.listing)(&chart, DVec3::ZERO));
                let tolerance = share * viewed(&body);
                let cut = first_cut(&body, tolerance, &what);
                let [cells, _] = cells(at, tolerance);
                let border = border(&body, &cut, 0);
                let triangles = on(&body, &cut, 0).len();
                assert!(
                    triangles as f64 <= 1.5 * (4.0 * cells + 2.0 * border as f64),
                    "{what}: {triangles} triangles for {cells} cells and {border} on the border"
                );
                // The border itself takes no more than the sides of the cells
                // round it, were those halved once too often, and the knots.
                let round = 4.0 * cells.sqrt();
                assert!(
                    border as f64 <= 3.0 * round + 32.0,
                    "{what}: {border} points on the border, for {cells} cells"
                );
            }
        }
    }
}

#[test]
fn a_round_on_a_patch_takes_no_triangle_for_its_length() {
    let [_, _, rounded] = drawings();
    for chart in Chart::every() {
        let what = format!("{chart:?}");
        let body = laid(&what, &(rounded.listing)(&chart, DVec3::ZERO));
        for share in [1.0, 0.2, 0.04] {
            let tolerance = share * viewed(&body);
            let cut = first_cut(&body, tolerance, &what);
            // A chord of the arc stands `4 (1 − cos (step / 2))` under it.
            let step = 2.0 * (1.0 - tolerance / 4.0).acos();
            let cells = (PI / 2.0 / step).ceil();
            let border = border(&body, &cut, 0) as f64;
            let triangles = on(&body, &cut, 0).len() as f64;
            assert!(
                triangles <= 1.5 * (4.0 * cells + 2.0 * border),
                "{what}: {triangles} triangles for {cells} cells and {border} on the border"
            );
            assert!(
                border <= 6.0 * cells + 32.0,
                "{what}: {border} points on the border, for {cells} cells round it"
            );
        }
    }
}

/// The domed cube, the corner of its dome over `(40, 40)` moved by `off`: the
/// vertex stays, and stands as far off its surface.
fn with_a_corner_off(off: f64) -> Body {
    let mut body = laid("the domed cube", &domed(&Chart::plain(), DVec3::ZERO));
    let patch = body.face(face_of(&body, 0)).surface;
    let Surface::Spline(dome) = body.surface(patch) else {
        panic!("the dome is a free form");
    };
    let mut written = dome.written().clone();
    let corner = DVec3::splat(40.0);
    let pole = (written.poles.iter_mut())
        .find(|pole| pole.distance(corner) < 1e-9)
        .expect("the dome has a pole at its corner");
    *pole += DVec3::Z * off;
    body.surfaces[patch.0 as usize] =
        Surface::Spline(SplineSurface::try_from(written).expect("the patch is held"));
    body
}

#[test]
fn a_corner_a_little_off_its_patch_does_not_keep_the_refinement_from_ending() {
    let sound = with_a_corner_off(0.0);
    let viewed = viewed(&sound);
    for tolerance in [viewed, viewed / 5.0] {
        let sound = on(&sound, &first_cut(&sound, tolerance, "no corner off"), 0).len();
        for off in [0.3 * viewed, -0.3 * viewed, 0.9 * viewed] {
            let body = with_a_corner_off(off);
            let what = format!("a corner {off} off, within {tolerance}");
            let cut = first_cut(&body, tolerance, &what);
            let dome = on(&body, &cut, 0);
            let patch = body.surface(body.face(face_of(&body, 0)).surface);
            let furthest = (dome.iter())
                .map(|corners| patch.distance(corners.iter().sum::<DVec3>() / 3.0).abs())
                .fold(0.0, f64::max);
            assert!(
                furthest <= (tolerance + off.abs()) * 1.001,
                "{what}: drawn {furthest} off its surface"
            );
            assert!(
                dome.len() as f64 <= 1.2 * sound as f64,
                "{what}: {} triangles, {sound} with the corner on",
                dome.len()
            );
        }
    }
}

#[test]
fn corners_standing_on_a_straight_edge_are_placed_in_order_among_its_inner_points() {
    let mut body = laid(
        "the bulging box",
        &slab(Cover::Bulging, Part::Whole, &Chart::plain(), DVec3::ZERO),
    );
    // Corners of no edge of this one, as another lump touching it leaves.
    let standing = [28.9, 1.3, 13.7].map(|x| DVec3::new(x, 0.0, 10.0));
    for point in standing {
        body.vertices.push(Vertex {
            point,
            on: Vec::new(),
        });
    }
    let edge = (body.edge_ids())
        .find(|&edge| {
            let edge = body.edge(edge);
            let along = [edge.from, edge.to].map(|at| body.curve(edge.curve).point(at));
            matches!(body.curve(edge.curve), Curve::Line(_))
                && along.iter().all(|end| end.y == 0.0 && end.z == 10.0)
        })
        .expect("the bulge has a straight side at the front");
    for share in [5.0, 1.0, 0.2] {
        let tolerance = share * viewed(&body);
        let samples = Samples::of(&body, tolerance);
        let mut run: Vec<f64> = (samples.edge(edge).iter())
            .map(|&sample| samples.point(sample).x)
            .collect();
        assert!(
            run.len() > 2 + standing.len() + 4,
            "a straight side of a bulge has points of its own: {run:?}"
        );
        if run[0] > run[1] {
            run.reverse();
        }
        assert!(
            run.is_sorted_by(|one, other| one < other),
            "out of order: {run:?}"
        );
        assert!(
            standing.iter().all(|corner| run.contains(&corner.x)),
            "a corner is left out of {run:?}"
        );
        first_cut(&body, tolerance, "the bulging box with corners on a side");
    }
}

#[test]
fn a_body_a_free_form_curve_bounds_is_drawn_along_it_or_told_undrawn() {
    let plain = Chart::plain();
    let rounded_volume = 30.0 * (184.0 + 4.0 * PI);
    let whole = 6000.0 + 2.0 * 5.0 * 600.0 / 9.0;
    let halves = [Part::Short, Part::Past].map(|part| {
        laid(
            "half a slab",
            &slab(Cover::Bulging, part, &plain, DVec3::ZERO),
        )
    });
    let both: f64 = halves.iter().map(Body::volume).sum();
    assert!((both - whole).abs() < 1e-6, "the halves hold {both}");
    let round = |chart| laid("the rounded box", &rounded(chart, true, DVec3::ZERO));
    let [short, past] = halves;
    let volumes = [short.volume(), past.volume()];
    let bodies = [
        (short, volumes[0]),
        (past, volumes[1]),
        (round(Some(&plain)), rounded_volume),
        (round(None), rounded_volume),
    ];
    for (body, volume) in bodies {
        let tolerance = viewed(&body);
        let cut = body.triangles_by_face(tolerance);
        if !cut.uncut.is_empty() {
            continue;
        }
        let area: f64 = body.face_ids().map(|face| body.area(face)).sum();
        let gap = (enclosed(&cut.triangles) - volume).abs();
        assert!(
            closed(&cut.triangles).is_ok() && gap <= tolerance * area,
            "drawn whole, {gap} off a volume of {volume} within {tolerance}"
        );
    }
}
