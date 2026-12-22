//! Two walls a hair off parallel are let through where their drawing holds
//! (#706), and every later step on the body is checked, since one reaching
//! further draws the same pair coarser and may cross it. What says so is held
//! by the body itself: a part opened on its cache replays nothing, so a body
//! read back without it would take the step the part put away refuses.
//!
//! The part is the shaft, the post and the bore of
//! `crates/solid/src/brep/combine/tests/doubt.rs`, whose drawing holds within
//! a body reaching a block 200 away and crosses within one reaching a block
//! 50000 away.

use glam::DVec3;

use super::*;

/// A step raising, or cutting, a cylinder of `radius` about an axis through
/// the origin leaning `degrees` from Z towards Y, running `half` to either
/// side; the number it is given.
fn round_step(
    document: &mut PartDocument,
    degrees: f64,
    radius: f64,
    half: f64,
    mode: ExtrusionMode,
) -> u32 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let axis = DVec3::Z * cos + DVec3::Y * sin;
    let u = -DVec3::X;
    document.apply(Operation::CreateSketch {
        plane: WorkPlane {
            origin: axis * -half,
            u,
            v: axis.cross(u),
        },
        on: None,
    });
    let sketch = document.sketches().len() - 1;
    document.apply(Operation::AddCircle {
        sketch,
        center: PointRef::New(DVec2::ZERO),
        radius,
        rim: Vec::new(),
        construction: false,
    });
    let step = document.history.next_number();
    document.apply(Operation::Extrude {
        sketch,
        areas: document.areas_at(sketch, &[DVec2::ZERO]),
        distance: (2.0 * half).into(),
        mode,
    });
    step
}

/// A step joining a block of ten a side, `away` from the origin along X; the
/// number it is given.
fn block_step(document: &mut PartDocument, away: f64) -> u32 {
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    let sketch = document.sketches().len() - 1;
    document.apply(Operation::AddRectangle {
        sketch,
        corner: PointRef::New(DVec2::new(away, 0.0)),
        opposite: PointRef::New(DVec2::new(away + 10.0, 10.0)),
        construction: false,
    });
    let step = document.history.next_number();
    document.apply(Operation::Extrude {
        sketch,
        areas: document.areas_at(sketch, &[DVec2::new(away + 5.0, 5.0)]),
        distance: 10.0.into(),
        mode: ExtrusionMode::Add,
    });
    step
}

#[test]
fn a_part_opened_on_its_cache_still_refuses_the_step_its_two_walls_a_hair_apart_would_cross_on() {
    let mut part = PartDocument::new("Doubt", at("2026-12-22T09:00:00Z"));
    round_step(&mut part, 0.0, 5.0, 5.0, ExtrusionMode::Add);
    round_step(&mut part, 60.0, 3.0, 20.0, ExtrusionMode::Add);
    let bore = round_step(&mut part, 1e-3, 5.0, 20.0, ExtrusionMode::Cut);
    assert_eq!(part.declined_because(bore), None, "the bore is let through");
    let files = InMemoryFiles::default();
    let path = Path::new("/parts/piece.lpart");
    part.put_away(&files, path, at("2026-12-22T10:00:00Z"))
        .expect("the part is put away");
    let mut marked = part.state.clone();
    marked
        .declined
        .insert(99, larissa_solid::Declined::Unsupported);
    let design = design_of(&files, path);
    let cache = encoded(&marked, &borrowed(&design)).expect("a cache");
    replacing(&files, path, GEOMETRY_ENTRY, Some(&cache));

    let mut reopened = PartDocument::load(&files, path).expect("reads");

    assert!(
        reopened.is_declined(99),
        "the part opened on its cache, which alone knows the mark",
    );
    let mut nearer = reopened.clone();
    let near = block_step(&mut nearer, 200.0);
    assert_eq!(
        nearer.declined_because(near),
        None,
        "a block 200 away leaves the walls drawn uncrossed",
    );
    let far = block_step(&mut reopened, 50_000.0);
    assert_eq!(
        reopened.declined_because(far),
        Some(larissa_solid::Declined::Unsupported),
        "a block 50000 away has the walls drawn crossed",
    );
}
