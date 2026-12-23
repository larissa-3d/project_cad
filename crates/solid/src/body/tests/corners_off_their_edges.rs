//! The parts of `tests/a_step_part_whose_corners_stand_off_its_edges.rs`, cut
//! and joined by the exact kernel alone (#1290): the solid behind the body a
//! STEP file opens as, which nothing outside the crate reaches, drawn as
//! coarsely as the campaigns draw it.

use super::*;
use crate::brep;
use crate::soundness::{closed, uncrossed};
use crate::step;

#[allow(dead_code)]
#[path = "../../../tests/step_reader/hand_written.rs"]
mod hand_written;
#[allow(dead_code)]
#[path = "../../../tests/step_reader/off_its_edges.rs"]
mod off_its_edges;

use off_its_edges::{Part, Step, Tool};

/// How far the triangles are asked to stand from the surfaces, as a fraction
/// of how far the body reaches.
const TESSELLATION: f64 = 1e-3;

fn raised_alone(tool: &Tool) -> brep::Body {
    let (outline, low, high) = match *tool {
        Tool::Post {
            at,
            radius,
            low,
            high,
        } => (Contour::circle(DVec2::from(at), radius), low, high),
        Tool::Block {
            low: [left, front, low],
            high: [right, back, high],
        } => (
            Contour::rectangle(DVec2::new(left, front), DVec2::new(right, back)),
            low,
            high,
        ),
    };
    let frame = Frame {
        origin: DVec3::Z * low,
        ..FLAT
    };
    brep::Body::raised(&outline, &[], frame, DVec3::Z * (high - low))
        .expect("the exact kernel raises the tool")
}

/// Cuts each part by each of its tools and joins it to each, and holds what
/// comes of it closed, uncrossed and enclosing what the shapes say.
fn cut_and_joined_alone(parts: Vec<(Part, Vec<Step>)>) {
    for (part, steps) in &parts {
        let read = step::read(&part.text, 1.0)
            .unwrap_or_else(|unread| panic!("{} does not open: {unread:?}", part.what));
        let body = read[0].brep().expect("a STEP file opens as an exact body");
        for step in steps {
            let tool = raised_alone(&step.tool);
            let made = [
                ("cut by", body.cut_by(&tool)),
                ("joined to", body.joined(&tool)),
            ]
            .map(|(how, made)| {
                let made = made.unwrap_or_else(|declined| {
                    panic!("{} is not {how} {}: {declined:?}", part.what, step.what)
                });
                let triangles = made.triangles(TESSELLATION * made.scale().reach());
                for (rule, held) in [
                    ("closed", closed(&triangles)),
                    ("uncrossed", uncrossed(&triangles)),
                ] {
                    assert_eq!(
                        held,
                        Ok(()),
                        "{} {how} {} is not drawn {rule}",
                        part.what,
                        step.what
                    );
                }
                made.volume()
            });
            part.encloses(step, [body.volume(), made[0], made[1]]);
        }
    }
}

#[test]
fn the_exact_kernel_alone_cuts_and_joins_a_box_whose_corner_stands_a_hair_off_its_edges() {
    cut_and_joined_alone(off_its_edges::boxes_bored());
    cut_and_joined_alone(off_its_edges::boxes_notched_along_an_edge());
}

#[test]
fn the_exact_kernel_alone_cuts_off_a_corner_that_stands_a_hair_off_its_edges() {
    cut_and_joined_alone(off_its_edges::boxes_with_the_corner_cut_off());
}

#[test]
fn the_exact_kernel_alone_cuts_and_joins_a_plate_whose_two_rounds_are_centred_a_hair_apart() {
    cut_and_joined_alone(off_its_edges::plates_bored());
    cut_and_joined_alone(off_its_edges::plates_cut_at_an_edge_and_at_a_corner());
}

#[test]
fn the_exact_kernel_alone_cuts_and_joins_a_bar_whose_round_is_written_in_single_precision() {
    cut_and_joined_alone(off_its_edges::bars_cut());
}
