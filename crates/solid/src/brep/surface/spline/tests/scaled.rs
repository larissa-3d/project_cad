//! Weights all times one factor write the same surface: it is held or refused
//! the same, and answers the same.
//!
//! Closes #1406 — found in review of its second and third criteria only; the
//! weights written to JSON are held in `larissa_part`'s
//! `a_free_form_comes_back_from_json.rs`.
//! - each rule is answered alike whatever the factor, from 1e-60 to 1e60 —
//!   `a_patch_is_held_or_refused_alike_whatever_all_its_weights_are_times`
//! - points, normals, tangents and distances are too, and the weights stay as
//!   they were written —
//!   `a_patch_is_the_same_surface_whatever_all_its_weights_are_times`

use std::f64::consts::FRAC_PI_4;

use glam::{DVec2, DVec3};

use super::refused::{bent, bulge, dart, narrowing, nearly_round};
use super::{CLOSE, UPRIGHT, cylinder, held, sphere, torus};
use crate::brep::knots::Broken;
use crate::brep::surface::spline::{SplineSurface, WrittenSurface};

const FACTORS: [f64; 10] = [
    1e-6, 1e6, 1e-30, 1e30, 1e-50, 1e50, 1e-55, 1e55, 1e-60, 1e60,
];

fn times(factor: f64, written: &WrittenSurface) -> WrittenSurface {
    let weights = (written.weights.clone()).unwrap_or(vec![1.0; written.poles.len()]);
    WrittenSurface {
        weights: Some(weights.iter().map(|weight| weight * factor).collect()),
        ..written.clone()
    }
}

#[test]
fn a_patch_is_held_or_refused_alike_whatever_all_its_weights_are_times() {
    let mut empty = dart(5.01);
    empty.poles = vec![DVec3::ONE; 4];
    let mut wrong = Vec::new();
    for (what, written, expected) in [
        ("a roof", bent(FRAC_PI_4), Err(Broken::Creased)),
        ("a roof all but flat", bent(1e-5), Err(Broken::Creased)),
        ("two strips in one plane", bent(0.0), Ok(())),
        ("a bulge", bulge(), Ok(())),
        ("a dart folded", dart(4.99), Err(Broken::Folded)),
        ("a dart short of folding", dart(5.01), Ok(())),
        ("a point", empty, Err(Broken::Empty)),
        ("a side gone", narrowing(0.0), Err(Broken::Pointed)),
        ("a wall all round", nearly_round(0.0), Err(Broken::Closed)),
        ("a wall short of it", nearly_round(1e-2), Ok(())),
    ] {
        for factor in FACTORS {
            let answer = SplineSurface::try_from(times(factor, &written)).map(|_| ());
            if answer != expected {
                wrong.push(format!(
                    "{what}, its weights times {factor:e}: {answer:?}, not {expected:?}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_patch_is_the_same_surface_whatever_all_its_weights_are_times() {
    for shape in [cylinder(), sphere(), torus()] {
        let written = shape.written(&UPRIGHT);
        let plain = held(written.clone());
        for factor in FACTORS {
            let what = format!("{}, its weights times {factor:e}", shape.what);
            let scaled = times(factor, &written);
            let patch = SplineSurface::try_from(scaled.clone())
                .unwrap_or_else(|broken| panic!("{what}: {broken:?}"));
            assert_eq!(*patch.written(), scaled, "{what}");
            for at in shape.places() {
                let off = patch.point(at).distance(shape.point(at, &UPRIGHT));
                let turned = (patch.normal(at) - shape.normal(at, &UPRIGHT)).length();
                assert!(
                    off < CLOSE && turned < CLOSE,
                    "{what}, at {at}: {off} off, its normal {turned}"
                );
                let pairs = patch.tangents(at).into_iter().zip(plain.tangents(at));
                for (tangent, expected) in pairs {
                    let off = tangent.distance(expected);
                    assert!(off < 10.0 * CLOSE, "{what}: a tangent {off} off at {at}");
                }
            }
            let at = DVec2::new(1.1, 0.35);
            let lifted = shape.point(at, &UPRIGHT) + shape.normal(at, &UPRIGHT) * 0.25;
            let distance = patch.distance(lifted);
            assert!((distance - 0.25).abs() < 1e-9, "{what}: {distance} away");
        }
    }
}
