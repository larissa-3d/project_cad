use glam::DVec2;
use larissa_solid::{Declined, stl};

use super::*;
use crate::handing_over::Tool;
use crate::history::{Operation, PointRef};

/// The matter a step is tried with, or why the kernel makes none.
struct Tried(Result<Body, Declined>);

impl Tool for Tried {
    fn lost(&self) -> bool {
        false
    }

    fn tool(&self, _: &Body) -> Result<Body, Declined> {
        self.0.clone()
    }

    fn count_past(&self, _: &mut Body) {}
}

/// A block ten high on a square of that side.
fn a_block(side: f64) -> Body {
    let mut part = PartDocument::new("Block", "2026-12-30T09:00:00Z".parse().expect("a date"));
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    part.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::splat(side)),
        construction: false,
    });
    part.apply(Operation::Extrude {
        sketch: 0,
        areas: part.areas_at(0, &[DVec2::splat(side / 2.0)]),
        distance: 10.0.into(),
        mode: ExtrusionMode::Add,
    });
    part.body().clone()
}

/// The same matter as a mesh, which no body can be cut by: refused where it
/// meets the part, and not before.
fn refused_when_joined(body: &Body) -> Body {
    let file = stl::of(body, 0.01, 1.0).expect("a whole body");
    stl::read(&file, 1.0).expect("a mesh")
}

const STEP: u32 = 7;

/// A cut shown see-through in a block, tried on one matter then on another.
fn a_see_through_cut_tried(first: Tried, then: Tried) -> PartState {
    let mut part = PartState {
        body: a_block(20.0),
        replaying: STEP,
        ..PartState::default()
    };
    (part.showing.states).insert(STEP, VolumeState::SeeThrough);
    part.make([first, then].into_iter(), ExtrusionMode::Cut);
    part
}

fn ghosts(part: &PartState) -> Vec<(u32, f64)> {
    (part.showing.ghosts.iter())
        .map(|ghost| (ghost.step, ghost.body.volume().round()))
        .collect()
}

/// A step is tried on a copy of its drawing, then on the drawing (#1407): what
/// it is shown to remove is what it did remove, once.
#[test]
fn a_see_through_step_tried_again_shows_the_one_block_it_removed() {
    let part = a_see_through_cut_tried(
        Tried(Ok(refused_when_joined(&a_block(5.0)))),
        Tried(Ok(a_block(6.0))),
    );

    assert!((part.body.volume() - (4000.0 - 360.0)).abs() < 1e-6);
    assert_eq!(ghosts(&part), [(STEP, 360.0)]);
}

/// Declined for the drawing, which the kernel makes no matter of: the step has
/// no block to show, and the copy's is not its own.
#[test]
fn a_step_whose_drawing_makes_no_matter_leaves_no_ghost_of_the_copy() {
    let part = a_see_through_cut_tried(
        Tried(Ok(refused_when_joined(&a_block(5.0)))),
        Tried(Err(Declined::Profile)),
    );

    assert_eq!(part.declined.get(&STEP), Some(&Declined::Profile));
    assert_eq!(ghosts(&part), []);
}
