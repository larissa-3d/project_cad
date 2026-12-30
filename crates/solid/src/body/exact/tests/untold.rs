//! What a body of planes, cylinders and cones answers where a figure of it is
//! not told (#1419): the reading of an edge along a cone's rulings gives no
//! number where it does not settle, and no known body comes to that. So one is
//! given an edge no place of which is a number, by hand.

use std::f64::consts::TAU;

use glam::{DVec2, DVec3};

use crate::Loop;
use crate::body::Body;
use crate::brep::Curve;
use crate::profile::{Contour, Frame, Profile, Run};
use crate::turning::{Axis, Turn};

fn profile(outline: Contour, sampled: &[DVec2]) -> Profile<'_> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(sampled),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

/// A cone of 6 on its foot and 8 high, bored upright beside its axis.
fn bored() -> Body {
    let corners = [[0.0, 0.0], [6.0, 0.0], [0.0, 8.0]].map(DVec2::from);
    let cone = profile(Contour::straight(corners.to_vec()), &corners);
    let about = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    let upright = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Z,
    };
    let cone = Body::default()
        .tool_turned(&cone, upright, &Turn::of(about, TAU, 0.0, &cone))
        .expect("the cone is turned");
    let ground = Frame {
        origin: DVec3::NEG_Z,
        u: DVec3::X,
        v: DVec3::Y,
    };
    let circle = Contour {
        corners: vec![DVec2::new(4.0, 0.0)],
        runs: vec![Run::Round {
            center: DVec2::new(3.0, 0.0),
            turn: TAU,
        }],
    };
    let drill = cone
        .tool_raised(&profile(circle, &[]), ground, DVec3::Z * 12.0)
        .expect("the drill is raised");
    cone.difference(&drill).expect("the cone is bored")
}

/// The edge between the flank and the bore laid on a component its two walls do
/// not have.
fn untold() -> Body {
    let mut exact = bored().exact().expect("an exact body").clone();
    let mut laid = 0;
    for curve in &mut exact.brep.curves {
        if let Curve::Meet(meet) = curve {
            meet.component = 7;
            laid += 1;
        }
    }
    assert_eq!(laid, 1, "the one edge along the cone's rulings");
    Body::of_exact(exact)
}

#[test]
fn a_body_of_a_face_of_no_told_area_is_untold_and_answers_no_area_for_that_face() {
    let (told, untold) = (bored(), untold());
    let brep = |body: &Body| body.brep().expect("an exact body").clone();
    let faces: Vec<usize> = (0..told.faces_end())
        .filter(|f| told.has_face(*f))
        .collect();
    let no_number: Vec<usize> = (faces.iter().copied())
        .filter(|&face| {
            let brep = brep(&untold);
            (brep.face_ids())
                .any(|id| brep.face(id).numbers == [face as u32] && brep.area(id).is_nan())
        })
        .collect();
    assert_eq!(no_number.len(), 2, "the flank and the bore: {no_number:?}");

    let mut wrong = Vec::new();
    if brep(&told).untold() {
        wrong.push("the body as built is untold".to_string());
    }
    if !brep(&untold).untold() {
        wrong.push("the body of two such faces is not untold".to_string());
    }
    for face in faces {
        let answered = untold.area_of(face);
        if answered.is_some() == no_number.contains(&face) {
            wrong.push(format!("face {face} answers an area of {answered:?}"));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
