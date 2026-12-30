//! A hole added in the first sketch gives the first step more faces, and what
//! was laid on a later step stays on the very face or edge it was laid on.
//!
//! Closes #1435.
//! - On a part like that one, a circle added to the first sketch leaves the four
//!   chamfers built, on the same edges —
//!   `all_that_is_laid_on_a_large_plate_stays_on_its_thing`
//! - A hole that does cut one of the edges is still told —
//!   `an_edge_cut_by_the_hole_is_told_and_is_found_again_once_it_goes`
//! - On a part like that one, a sketch on the top face keeps its face when a
//!   circle that does not reach it is added to the first sketch —
//!   `all_that_is_laid_on_a_large_plate_stays_on_its_thing`
//! - A sketch on a side of that block, and a chamfer on one of its upright edges,
//!   stay where they are when a circle, a square or a triangle is added to the
//!   first sketch, or a hole erased from it —
//!   `each_stays_on_its_thing_whatever_hole_comes_or_goes`,
//!   `each_stays_on_its_thing_as_holes_come_and_go_one_after_the_other`
//! - Whatever is added to an earlier sketch, a name of a later step lands on its
//!   own thing or is said lost, never on another in silence —
//!   `what_is_gone_is_said_lost_and_is_found_again_once_it_comes_back`, and the
//!   random orders of `two_at_work_in_any_order.rs`
//!
//! Beyond the issue: `what_is_laid_between_two_changes_stays_on_its_thing`, each
//! name then counted among other faces than the next;
//! `a_hole_of_the_model_s_that_comes_and_goes_moves_nothing`. The other ways an
//! earlier step changes are in `an_earlier_step_changed_in_any_way_moves_no_name.rs`,
//! what the file holds of it in `a_change_beneath_is_little_in_the_file.rs`, and what it
//! costs in `one_rebuild_for_each_undo.rs`. A part whose names had moved before, and is
//! changed again, is in `a_part_whose_names_had_moved_has_them_again.rs`, and random
//! orders on it in `two_at_work_on_a_damaged_part.rs`. A drawing taken out from under
//! what the other named in it is in
//! `what_a_drawing_holds_stands_once_the_sketch_comes_back.rs`.
//!
//! - found in review: a part written before this, whose names a change of an
//!   earlier step had moved or lost, has them again on their own things once that
//!   change is undone, and keeps them when it is redone or another is made —
//!   `a_part_whose_names_had_moved_has_them_again_once_the_change_is_undone`
//!
//! Out of this: the ranks that move inside the step whose own outline changes
//! (#1443), and a part whose names had already moved, which is not healed for as
//! long as the change that moved them is there.

mod a_change_beneath;
mod a_damaged_part;
mod blocks;
mod two_at_work;

use a_change_beneath::{
    Block, Laid, Side, a_blend, a_block, a_box_drawn, a_circle_goes, a_sketch_at, a_sketch_below,
    edge_between, edge_met, moved, moved_in_any_way, none_moved, raises,
};
use a_damaged_part::{
    A_HOLE, Changes, Damaged, Hand, a_block_on_a_plate, a_damaged_part, a_plate, the_block,
    the_plate,
};
use blocks::{a_circle, a_rectangle, holds, raised};
use glam::DVec3;
use larissa_part::history::BlendShape;
use larissa_part::{ExtrusionMode, Operation, PartDocument};
use two_at_work::{
    THE_MODEL, a_sketch, an_empty_part, by_a_model, by_hand, reopened, the_model_redoes,
    the_model_undoes,
};

/// What the change took from the matter of a part.
fn taken(part: &PartDocument, changes: Changes) -> f64 {
    let mut changed = part.clone();
    changes(&mut changed);
    part.body().volume() - changed.body().volume()
}

#[test]
fn each_stays_on_its_thing_whatever_hole_comes_or_goes() {
    let (whole, laid) = a_block_on_a_plate();
    let mut wrong = Vec::new();
    for (what, changes) in A_HOLE {
        let mut part = whole.clone();
        changes(&mut part);
        wrong.extend(moved_in_any_way(&laid, &whole, &part, what));
        let (here, alone) = (taken(&whole, changes), taken(&a_plate(), changes));
        if (here - alone).abs() > 1e-3 {
            wrong.push(format!(
                "{what}: {here:.3} taken from the matter, not {alone:.3}"
            ));
        }
    }
    none_moved(wrong);
}

#[test]
fn each_stays_on_its_thing_as_holes_come_and_go_one_after_the_other() {
    let (whole, laid) = a_block_on_a_plate();
    let (mut part, mut wrong) = (whole.clone(), Vec::new());
    for (what, changes) in A_HOLE {
        changes(&mut part);
        let what = format!("then {what}");
        wrong.extend(moved_in_any_way(&laid, &whole, &part, &what));
    }
    none_moved(wrong);
}

#[test]
fn what_is_laid_between_two_changes_stays_on_its_thing() {
    let (mut part, mut laid) = a_block_on_a_plate();
    let edges = [
        (the_block(), [Side::Right, Side::Front]),
        (the_block(), [Side::Left, Side::Back]),
        (the_block(), [Side::Left, Side::Front]),
        (the_plate(), [Side::Top, Side::Back]),
    ];
    let mut wrong = Vec::new();
    for ((what, changes), (block, edge)) in A_HOLE.into_iter().zip(edges) {
        let before = part.clone();
        changes(&mut part);
        wrong.extend(moved_in_any_way(&laid, &before, &part, what));
        none_moved(std::mem::take(&mut wrong));
        let after = format!("the chamfer between {edge:?}, laid after {what}");
        laid.chamfer(&mut part, &after, &block, edge);
    }
    let before = part.clone();
    by_hand(&mut part, a_circle(0, (50.0, 70.0), 3.0));
    wrong.extend(moved_in_any_way(&laid, &before, &part, "one more circle"));
    none_moved(wrong);
}

#[test]
fn a_hole_of_the_model_s_that_comes_and_goes_moves_nothing() {
    let (mut part, mut laid) = a_block_on_a_plate();
    let meant = laid.places(&part);
    let mut wrong = Vec::new();
    holds(&mut part, 1);
    by_a_model(&mut part, a_rectangle(0, (60.0, 60.0), (70.0, 70.0)));
    wrong.extend(moved(&meant, &laid.places(&part), "the model's hole"));

    let edge = [Side::Left, Side::Back];
    laid.chamfer(&mut part, "the user's chamfer after it", &the_block(), edge);
    let meant = laid.places(&part);
    assert!(the_model_undoes(&mut part));
    wrong.extend(moved(
        &meant,
        &laid.places(&part),
        "the model's hole undone",
    ));
    part.release(THE_MODEL);
    by_hand(&mut part, a_circle(0, (70.0, 20.0), 5.0));
    wrong.extend(moved(&meant, &laid.places(&part), "and one of the user's"));
    assert!(the_model_redoes(&mut part));
    let both = part.clone();
    for (when, read) in a_change_beneath::in_every_way(&both) {
        let when = format!("both holes there, {when}");
        wrong.extend(moved(&meant, &laid.places(&read), &when));
    }
    none_moved(wrong);
}

#[test]
fn a_part_whose_names_had_moved_has_them_again_once_the_change_is_undone() {
    let Damaged { part, whole, laid } = a_damaged_part(Hand::User);
    let ways = [
        ("as written", part.clone()),
        ("saved again", reopened(&part)),
    ];
    let mut wrong = Vec::new();
    for (way, mut part) in ways {
        assert!(part.undo(), "{way}, undone");
        let meant = laid.places(&whole);
        for (when, read) in a_change_beneath::in_every_way(&part) {
            let when = format!("{way}, undone, {when}");
            wrong.extend(moved(&meant, &laid.places(&read), &when));
        }
        let mut redone = part.clone();
        assert!(redone.redo(), "{way}, redone");
        let what = format!("{way}, redone,");
        wrong.extend(moved_in_any_way(&laid, &whole, &redone, &what));
        for (what, changes) in A_HOLE {
            let mut part = part.clone();
            changes(&mut part);
            let what = format!("{way}, undone, then {what}");
            wrong.extend(moved_in_any_way(&laid, &whole, &part, &what));
        }
    }
    none_moved(wrong);
}

/// A pocket in the plate, and a chamfer on its rim: an edge between a wall the
/// pocket made and the top the plate did.
#[test]
fn an_edge_cut_by_the_hole_is_told_and_is_found_again_once_it_goes() {
    let (mut part, mut laid) = (a_plate(), Laid::default());
    let sketch = a_sketch_at(&mut part, DVec3::new(30.0, 60.0, 10.0), Side::Top);
    let [low, high] = [DVec3::new(20.0, 20.0, 10.0), DVec3::new(50.0, 40.0, 10.0)];
    a_box_drawn(&mut part, sketch, low, high);
    let inside = low.midpoint(high);
    raises(&mut part, sketch, &[inside], -5.0, ExtrusionMode::Cut);
    let on_the_plate = (DVec3::new(30.0, 60.0, 11.0), DVec3::NEG_Z);
    let from_inside = (DVec3::new(35.0, 30.0, 7.0), DVec3::NEG_Y);
    let rim = edge_met(part.body(), [on_the_plate, from_inside]);
    let chamfer = "the chamfer of the rim";
    laid.step(
        &mut part,
        chamfer,
        a_blend(vec![rim], BlendShape::Chamfer, 1.0),
    );
    let whole = part.clone();

    by_hand(&mut part, a_circle(0, (70.0, 60.0), 4.0));
    none_moved(moved_in_any_way(&laid, &whole, &part, "a hole elsewhere"));
    by_hand(&mut part, a_circle(0, (35.0, 20.0), 3.0));

    for (when, read) in a_change_beneath::in_every_way(&part) {
        assert_eq!(laid.lost(&read), [chamfer], "{when}: the edge is cut");
    }
    a_circle_goes(&mut part, 0, (35.0, 20.0));
    none_moved(moved_in_any_way(
        &laid,
        &whole,
        &part,
        "the hole through it gone",
    ));
}

/// A tower through the plate, and a second one away from it: the plate raised
/// over the first, all that is on it is gone; what is on the other is not.
#[test]
fn what_is_gone_is_said_lost_and_is_found_again_once_it_comes_back() {
    let (mut part, mut swallowed, mut clear) = (a_plate(), Laid::default(), Laid::default());
    let plate = part.history.next_number() - 1;
    let towers = [
        (
            &mut swallowed,
            Block::new((20.0, 20.0, 0.0), (20.0, 20.0, 20.0)),
        ),
        (
            &mut clear,
            Block::new((200.0, 20.0, 0.0), (20.0, 20.0, 20.0)),
        ),
    ];
    for (laid, tower) in towers {
        let sketch = a_sketch_below(&mut part);
        a_block(&mut part, sketch, &tower);
        laid.on_the_block(&mut part, &tower);
    }
    let whole = part.clone();
    let thick = |part: &PartDocument, thickness: f64| {
        let raised_by = plate;
        let to = Box::new(raised(part, 0, (1.0, 1.0), thickness));
        Operation::EditMatter { raised_by, to }
    };

    by_hand(&mut part, a_rectangle(0, (60.0, 60.0), (70.0, 70.0)));
    let over = thick(&part, 40.0);
    by_hand(&mut part, over);

    let all: Vec<String> = swallowed
        .places(&whole)
        .into_iter()
        .map(|(what, _)| what)
        .collect();
    for (when, read) in a_change_beneath::in_every_way(&part) {
        let lost: Vec<String> = swallowed.lost(&read);
        // The stud stands on its drawing, which is where it was.
        let named = all.iter().filter(|what| !what.contains("stud"));
        let silent: Vec<&String> = named.filter(|what| !lost.contains(what)).collect();
        assert!(silent.is_empty(), "{when}, not said lost: {silent:?}");
    }
    none_moved(moved_in_any_way(&clear, &whole, &part, "beside it"));
    let thin = thick(&part, 10.0);
    by_hand(&mut part, thin);
    for laid in [&swallowed, &clear] {
        none_moved(moved_in_any_way(laid, &whole, &part, "the plate as it was"));
    }
}

/// As the owner's, smaller: a plate, a block on its middle, four feet cut out of
/// the block's corners, four holes through the plate, both rims of each chamfered,
/// and three more blocks, every edge that shows of them chamfered.
fn a_large_plate() -> (PartDocument, Laid) {
    let (mut part, mut laid) = (an_empty_part(), Laid::default());
    by_hand(&mut part, a_sketch());
    by_hand(&mut part, a_rectangle(0, (-150.0, -150.0), (150.0, 150.0)));
    let plate = raised(&part, 0, (1.0, 1.0), 20.0);
    by_hand(&mut part, plate);
    let middle = Block::new((-60.0, -60.0, 20.0), (120.0, 120.0, 30.0));
    let sketch = a_sketch_at(&mut part, DVec3::new(100.0, 0.0, 20.0), Side::Top);
    a_block(&mut part, sketch, &middle);
    let sketch = a_sketch_at(&mut part, DVec3::new(0.0, 0.0, 50.0), Side::Top);
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let mut feet = Vec::new();
    for (x, y) in corners {
        let from = DVec3::new(35.0 * x, 35.0 * y, 50.0);
        let to = DVec3::new(70.0 * x, 70.0 * y, 50.0);
        a_box_drawn(&mut part, sketch, from, to);
        feet.push(DVec3::new(45.0 * x, 45.0 * y, 50.0));
    }
    raises(&mut part, sketch, &feet, -10.0, ExtrusionMode::Cut);
    let sketch = a_sketch_below(&mut part);
    let mut holes = Vec::new();
    for (x, y) in corners {
        let at = (100.0 * x, 80.0 * y);
        by_hand(&mut part, a_circle(sketch, at, 5.0));
        holes.push(DVec3::new(at.0, at.1, 0.0));
    }
    raises(&mut part, sketch, &holes, 20.0, ExtrusionMode::Cut);

    let sketch = a_sketch_at(&mut part, DVec3::new(100.0, 0.0, 20.0), Side::Top);
    let blocks = [corners[0], corners[1], corners[2]].map(|(x, y)| {
        Block::new(
            (110.0 * x - 15.0, 120.0 * y - 15.0, 20.0),
            (30.0, 30.0, 15.0),
        )
    });
    for block in &blocks {
        a_box_drawn(&mut part, sketch, block.low, block.low + block.size);
    }
    let insides = blocks.map(|block| block.low + block.size / 2.0);
    raises(&mut part, sketch, &insides, 15.0, ExtrusionMode::Add);
    for (nth, at) in holes.iter().enumerate() {
        let from_inside = (*at + DVec3::Z * 10.0, DVec3::X);
        for (end, z, going) in [("top", 20.5, DVec3::NEG_Z), ("bottom", -0.5, DVec3::Z)] {
            let beside = (DVec3::new(at.x, at.y - 7.0, z), going);
            let rim = edge_met(part.body(), [beside, from_inside]);
            let what = format!("hole {nth}, its rim at the {end}");
            laid.step(
                &mut part,
                &what,
                a_blend(vec![rim], BlendShape::Chamfer, 1.0),
            );
        }
    }
    let sides = [Side::Front, Side::Right, Side::Back, Side::Left];
    for (nth, block) in blocks.iter().enumerate() {
        for (rank, side) in sides.into_iter().enumerate() {
            let upright = [side, sides[(rank + 1) % 4]];
            let what = format!("block {nth}, the upright edge {upright:?}");
            laid.chamfer(&mut part, &what, block, upright);
        }
        for sides in [[Side::Front, Side::Back], [Side::Left, Side::Right]] {
            let edges = sides.map(|side| edge_between(part.body(), block, [Side::Top, side]));
            let what = format!("block {nth}, two edges of its top, {sides:?}");
            laid.step(
                &mut part,
                &what,
                a_blend(edges.to_vec(), BlendShape::Chamfer, 1.0),
            );
        }
    }
    (part, laid)
}

/// Clear of what stands on the plate, right under it, and larger than the rest.
const UNDER_THE_LARGE_PLATE: [((f64, f64), f64); 3] = [
    ((100.0, 50.0), 5.0),
    ((0.0, 0.0), 5.0),
    ((100.0, 0.0), 25.0),
];

#[test]
fn all_that_is_laid_on_a_large_plate_stays_on_its_thing() {
    let (mut whole, mut laid) = a_large_plate();
    let on = [
        ("the top of the block", DVec3::new(0.0, 0.0, 50.0)),
        ("the floor of a foot", DVec3::new(50.0, 50.0, 40.0)),
        ("the top of the plate", DVec3::new(130.0, 0.0, 20.0)),
        ("the top of a small block", DVec3::new(110.0, 120.0, 35.0)),
    ];
    for (what, at) in on {
        laid.sketch(&mut whole, &format!("the sketch on {what}"), at, Side::Top);
    }
    let (meant, mut wrong) = (laid.places(&whole), Vec::new());
    assert!(meant.len() >= 30, "dozens of them");
    for (nth, (at, radius)) in UNDER_THE_LARGE_PLATE.into_iter().enumerate() {
        let mut part = whole.clone();
        by_hand(&mut part, a_circle(0, at, radius));
        let what = format!("a circle of {radius} at {at:?}");
        wrong.extend(moved(&meant, &laid.places(&part), &what));
        if nth == 0 {
            let opened = laid.places(&reopened(&part));
            wrong.extend(moved(&meant, &opened, &format!("{what}, opened again")));
        }
    }
    none_moved(wrong);
}
