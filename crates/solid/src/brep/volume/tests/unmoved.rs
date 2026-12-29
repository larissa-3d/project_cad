//! What a body without a free form weighs is read as it was before there was
//! one, to the bit.
//!
//! Closes #1415 — what it must not break only; its criteria are answered in
//! `free_form.rs` beside this file.
//! - No figure of a body without a free form moves: its quadratures are cut
//!   where they were —
//!   `the_panels_of_every_curve_there_was_are_the_equal_ones_they_were`
//! - and a body whose figures any machine reads alike keeps every bit of them —
//!   `the_figures_of_a_leaning_flat_body_keep_every_bit`

use std::f64::consts::PI;

use glam::{DVec2, DVec3};

use super::super::panels_on;
use super::leaning;
use crate::brep::curve::{Circle, Curve, Line};
use crate::brep::surface::{Cone, Cylinder, Plane, Surface, Torus};
use crate::brep::tessellation::tests::fixtures::stock_cut_at_a_slant;
use crate::brep::topology::Body;
use crate::profile::{Contour, Run};

#[test]
fn the_panels_of_every_curve_there_was_are_the_equal_ones_they_were() {
    let cut = stock_cut_at_a_slant(0.25);
    let conic = (cut.edge_ids())
        .map(|edge| cut.curve(cut.edge(edge).curve).clone())
        .find(|curve| matches!(curve, Curve::Conic(_)))
        .expect("the stock is cut along an ellipse");
    let curves = [
        Curve::Line(Line::through(DVec3::ONE, DVec3::new(1.0, 2.0, 3.0))),
        Curve::Circle(Circle::about(DVec3::ONE, DVec3::Z, 5.0)),
        conic,
    ];
    let surfaces = [
        Surface::Plane(Plane::through(DVec3::ONE, DVec3::Z).0),
        Surface::Cylinder(Cylinder::about(DVec3::ONE, DVec3::Z, 5.0)),
        Surface::Cone(Cone::through(
            DVec3::ZERO,
            DVec3::Z,
            [DVec2::new(0.0, 5.0), DVec2::new(8.0, 0.0)],
        )),
        Surface::Torus(Torus::through(
            DVec3::ZERO,
            DVec3::Z,
            DVec2::new(0.0, 20.0),
            5.0,
            DVec2::new(0.0, 25.0),
        )),
    ];
    for (from, to) in [(0.1, 2.0 * PI), (3.0, -0.7)] {
        let width = (to - from) / 64.0;
        let equal: Vec<[f64; 2]> = (0..64)
            .map(|panel| [panel, panel + 1].map(|end| from + width * f64::from(end)))
            .collect();
        for curve in &curves {
            for surface in &surfaces {
                assert_eq!(
                    panels_on(curve, from, to, surface),
                    equal,
                    "{curve:?} on {surface:?}"
                );
            }
        }
    }
}

/// Flat faces and straight edges ask for sums, products and square roots alone,
/// which every machine rounds alike.
#[test]
fn the_figures_of_a_leaning_flat_body_keep_every_bit() {
    let outline = Contour {
        corners: [
            [-7.3, -5.1],
            [9.7, -4.9],
            [12.1, 3.3],
            [2.9, 8.7],
            [-6.1, 4.3],
        ]
        .map(DVec2::from)
        .to_vec(),
        runs: vec![Run::Straight; 5],
    };
    let frame = leaning();
    let body =
        Body::raised(&outline, &[], frame, frame.u.cross(frame.v) * 6.7).expect("the post raises");
    let (low, high) = body.bounds().expect("the post has a box");
    let figures: Vec<u64> = [body.volume(), body.reach()]
        .into_iter()
        .chain(body.face_ids().map(|face| body.area(face)))
        .chain(low.to_array())
        .chain(high.to_array())
        .map(f64::to_bits)
        .collect();
    assert_eq!(
        figures,
        [
            4_653_612_323_138_858_647,
            4_625_134_580_056_671_016,
            4_641_245_816_794_099_221,
            4_641_245_816_794_099_222,
            4_637_715_971_550_792_000,
            4_633_253_310_214_516_575,
            4_634_729_927_611_982_787,
            4_634_423_601_643_214_934,
            4_634_132_397_717_772_073,
            13_838_353_229_613_762_560,
            13_846_914_839_367_152_456,
            4_608_955_735_544_558_664,
            4_625_004_815_221_334_695,
            4_620_809_180_898_408_557,
            4_625_134_580_056_671_016,
        ],
        "volume, reach, the area of each face and the box, as bits"
    );
}
