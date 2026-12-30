//! What is the user's while a model's work is out from under it: it is taken for
//! nothing else, and is whole again once that work is back.
//!
//! #1436; its Done when is transcribed in `each_undoes_their_own.rs`, and what
//! every kind of operation of a model leaves once out, in
//! `what_a_model_did_is_taken_out_of_the_middle.rs`. Each is read live, and of
//! the part opened again from its file.
//!
//! - the eyes of the other sections stay their own while a model's section is
//!   out, one more being saved meanwhile, and its own comes back with it —
//!   `each_section_keeps_its_own_eye_while_one_of_the_model_s_is_out`
//! - what the user laid on a block taken back stays lost when a like block is
//!   drawn again in its place, and « Remettre » restores it whole —
//!   `what_stood_on_a_block_out_goes_on_no_like_one_and_comes_back_whole`

mod blocks;
mod two_at_work;

use std::collections::BTreeSet;

use blocks::{a_plate, a_rectangle, a_section, raised};
use glam::{DVec2, DVec3};
use larissa_part::history::{BlendShape, FaceAnchor, SectionAsked, SideDrawing};
use larissa_part::{ExtrusionMode, Operation, PartDocument, RevolutionAxis};
use larissa_sketch::{DimensionTarget, SketchAxis, WorkPlane};
use two_at_work::{
    a_line_at, a_sketch, an_empty_part, by_a_model, by_hand, reopened, segment_at, standing,
    the_model_redoes, the_model_undoes,
};

/// Each section that stands, by its offset, and what the hand chose for its eye.
fn eyes(part: &PartDocument) -> Vec<(f64, Option<bool>)> {
    let kept = part.sections().into_iter();
    kept.map(|one| (one.offset, part.section_choice(one.id)))
        .collect()
}

#[test]
fn each_section_keeps_its_own_eye_while_one_of_the_model_s_is_out() {
    let mut part = an_empty_part();
    by_a_model(&mut part, a_section(-5.0));
    for offset in [-10.0, -15.0] {
        by_hand(&mut part, a_section(offset));
    }
    for (section, shown) in [(0, false), (1, true), (2, false)] {
        part.set_section_choice(section, Some(shown));
    }
    let model_s = (-5.0, Some(false));
    let user_s = [(-10.0, Some(true)), (-15.0, Some(false))];

    assert!(the_model_undoes(&mut part));

    for (read, part) in [("live", part.clone()), ("opened again", reopened(&part))] {
        assert_eq!(eyes(&part), user_s, "{read}: the model's out");
        let mut back = part.clone();
        assert!(the_model_redoes(&mut back), "{read}");
        let all = [model_s, user_s[0], user_s[1]];
        assert_eq!(eyes(&back), all, "{read}: the model's back");
        assert_eq!(eyes(&reopened(&back)), all, "{read}: back, then saved");

        // One saved gives back to the rule those opened, and shuts none.
        let mut more = part;
        by_hand(&mut more, a_section(-20.0));
        let user_s = [(-10.0, None), (-15.0, Some(false)), (-20.0, None)];
        assert_eq!(eyes(&more), user_s, "{read}: one more saved");
        let mut more = reopened(&more);
        assert_eq!(eyes(&more), user_s, "{read}: one more, then saved");
        assert!(the_model_redoes(&mut more), "{read}");
        let all = [model_s, user_s[0], user_s[1], user_s[2]];
        assert_eq!(eyes(&more), all, "{read}: back with one more");
    }
}

const PLATE: f64 = 40.0 * 30.0 * 10.0;
const BLOCK: f64 = 20.0 * 10.0 * 20.0;

/// A sketch and a block beside the plate, raised from (60, 0) to (80, 10) and 20
/// high.
fn a_block(part: &mut PartDocument, records: fn(&mut PartDocument, Operation) -> u32) {
    let sketch = part.sketches().len();
    records(part, a_sketch());
    records(part, a_rectangle(sketch, (60.0, 0.0), (80.0, 10.0)));
    let block = raised(part, sketch, (61.0, 1.0), 20.0);
    records(part, block);
}

fn face_met(part: &PartDocument, from: DVec3, going: DVec3) -> usize {
    let hit = part.body().ray_hit(from, going);
    hit.expect("a face there").face
}

const OVER_THE_BLOCK: DVec3 = DVec3::new(70.0, 5.0, 1000.0);

/// The plane of the top of the block, and what holds a thing on it.
fn on_the_block(part: &PartDocument) -> (WorkPlane, Option<FaceAnchor>) {
    let face = face_met(part, OVER_THE_BLOCK, DVec3::NEG_Z);
    let top = part.body().plane_of(face).expect("the top is flat");
    let plane = WorkPlane::from_face(&top.corners, top.normal, DVec3::Y);
    (plane, Some(FaceAnchor { face, up: DVec3::Y }))
}

fn an_extrusion(part: &PartDocument) -> Operation {
    raised(part, 1, (61.0, 1.0), 30.0)
}

/// Under the block, which it would otherwise be lost in.
fn a_revolution(part: &PartDocument) -> Operation {
    Operation::Revolve {
        sketch: 1,
        areas: part.areas_at(1, &[DVec2::new(61.0, 1.0)]),
        axis: RevolutionAxis::Sketch(SketchAxis::U),
        angle: (-90.0).into(),
        mode: ExtrusionMode::Add,
    }
}

fn a_blend(part: &PartDocument) -> Operation {
    let in_front = DVec3::new(70.0, -1000.0, 15.0);
    let sides = [
        face_met(part, OVER_THE_BLOCK, DVec3::NEG_Z) as u32,
        face_met(part, in_front, DVec3::Y) as u32,
    ];
    let mut names = part.body().edge_names().into_iter();
    let between = names.find(|name| {
        let lies_on = |face| name.between.iter().any(|side| side.contains(face));
        sides.iter().all(lies_on)
    });
    Operation::Blend {
        edges: vec![between.expect("an edge between the two")],
        shape: BlendShape::Chamfer,
        size: 1.0.into(),
    }
}

fn a_drawing(part: &PartDocument) -> Operation {
    let (plane, on) = on_the_block(part);
    Operation::CreateSketch { plane, on }
}

fn a_section_of_it(part: &PartDocument) -> Operation {
    let (plane, on) = on_the_block(part);
    Operation::SaveSection(SectionAsked {
        plane,
        on,
        offset: -3.0,
        behind: SideDrawing::SeeThrough,
        in_front: SideDrawing::Opaque,
        tilt_about_u_degrees: 0.0,
        tilt_about_v_degrees: 0.0,
        pivot: DVec3::ZERO,
    })
}

fn a_size(part: &PartDocument) -> Operation {
    Operation::SetDimension {
        sketch: 1,
        target: DimensionTarget::Length(segment_at(part, 1, 70.0, 0.0)),
        value: 25.0.into(),
        placement: None,
    }
}

/// What the part says is lost, and how many sizes it has.
#[derive(Debug, PartialEq)]
struct Said {
    broken: Vec<u32>,
    adrift: Vec<usize>,
    sections_broken: usize,
    sizes: usize,
}

fn said(part: &PartDocument) -> Said {
    let sketches = 0..part.sketches().len();
    let sizes = part.sketches().iter().map(|one| one.dimensions().len());
    Said {
        broken: part.broken_steps().into_iter().collect(),
        adrift: sketches.filter(|one| part.is_adrift(*one)).collect(),
        sections_broken: part.sections().iter().filter(|one| one.broken).count(),
        sizes: sizes.sum(),
    }
}

/// What is wrong with the user's own laid on the model's block, that block taken
/// back, a like one drawn, then the model's put back.
fn wrong_with(lays: fn(&PartDocument) -> Operation, lost: &Said, opens: bool) -> Vec<String> {
    let read = |part: PartDocument| if opens { reopened(&part) } else { part };
    let mut wrong = Vec::new();
    let mut holds = |when: &str, holds: bool, got: String| {
        if !holds {
            wrong.push(format!("opened again: {opens}, {when}: {got}"));
        }
    };
    let mut part = a_plate();
    a_block(&mut part, by_a_model);
    let laid = lays(&part);
    by_hand(&mut part, laid);
    by_hand(&mut part, a_line_at(0, 50.0));
    let (whole, nothing_lost) = (standing(&part), said(&part));
    let task: BTreeSet<u32> = [4, 5, 6].into();

    assert_eq!(part.take_back_all_the_same(&task), Ok(()), "the fixture");
    let mut part = read(part);
    let now = said(&part);
    holds("taken back", now == *lost, format!("{now:?}"));

    a_block(&mut part, by_hand);
    let mut part = read(part);
    let now = said(&part);
    holds("a like block drawn", now == *lost, format!("{now:?}"));
    let volume = part.body().volume();
    let is_theirs_alone = (volume - PLATE - BLOCK).abs() < 1e-3;
    holds("the matter", is_theirs_alone, format!("{volume}"));

    assert_eq!(part.put_back(&task), Ok(()));
    let mut part = read(part);
    let now = said(&part);
    holds("put back", now == nothing_lost, format!("{now:?}"));
    for _ in 0..3 {
        assert!(part.undo(), "the like block");
    }
    let now = standing(&part);
    holds("the like block undone", now == whole, format!("{now:?}"));
    wrong
}

#[test]
fn what_stood_on_a_block_out_goes_on_no_like_one_and_comes_back_whole() {
    type Lays = fn(&PartDocument) -> Operation;
    let lost = |broken: &[u32], adrift: &[usize], sections_broken| Said {
        broken: broken.to_vec(),
        adrift: adrift.to_vec(),
        sections_broken,
        sizes: 0,
    };
    let cases: [(&str, Lays, Said); 6] = [
        ("an extrusion", an_extrusion, lost(&[7], &[], 0)),
        ("a revolution", a_revolution, lost(&[7], &[], 0)),
        ("a blend", a_blend, lost(&[7], &[], 0)),
        ("a drawing", a_drawing, lost(&[], &[2], 0)),
        ("a section", a_section_of_it, lost(&[], &[], 1)),
        ("a size", a_size, lost(&[7], &[], 0)),
    ];
    let mut wrong = Vec::new();
    for (what, lays, lost) in cases {
        for opens in [false, true] {
            let found = wrong_with(lays, &lost, opens).into_iter();
            wrong.extend(found.map(|one| format!("{what}, {one}")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
