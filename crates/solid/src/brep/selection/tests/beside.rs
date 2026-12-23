//! A region read at a point standing within the tolerance of a third
//! surface, where another of the points it may be read at stands clear of it
//! (#707).
//!
//! It is seed 354000000004266's kind: a block bored a hair off Z, and a post
//! through it a tenth as much off Y, whose wall dips into the bore's halfway up
//! it, far within the tolerance. The two touch at one point, where the bore's
//! wall is read first.

use glam::DQuat;

use super::*;
use crate::brep::overlay::Region;
use crate::brep::surface::Plane;

fn round(origin: DVec3, turn: DQuat, radius: f64, height: f64) -> Body {
    let frame = Frame {
        origin,
        u: turn * DVec3::X,
        v: turn * DVec3::Y,
    };
    let outline = Contour {
        corners: vec![DVec2::X * radius],
        runs: vec![Run::Round {
            center: DVec2::ZERO,
            turn: TAU,
        }],
    };
    Body::raised(&outline, &[], frame, frame.normal() * height).expect("a cylinder raises")
}

fn a_bore_a_post_touches_halfway_up(leaning: f64, deep: f64) -> [Body; 2] {
    let block = block([-15.0, -30.0, -10.0], [35.0, 20.0, 40.0]);
    let middle = DVec3::new(10.0, -19.0, 15.0);
    let turn = DQuat::from_rotation_y(leaning.to_radians());
    let bore = round(middle - turn * DVec3::Z * 100.0, turn, 5.0, 200.0);
    let bored = block.cut_by(&bore).expect("the block is bored");
    let turn = DQuat::from_rotation_x((90.0 - leaning / 10.0).to_radians());
    let across = middle + DVec3::X * (15.0 - deep);
    let post = round(across - turn * DVec3::Z * 100.0, turn, 10.0, 200.0);
    [bored, post]
}

#[test]
fn a_bore_s_wall_read_first_where_a_post_touches_it_is_kept_by_a_join() {
    let mut lost = Vec::new();
    for leaning in [0.0, 1e-3] {
        for deep in [-7e-10, 0.0, 7e-10] {
            let [bored, post] = a_bore_a_post_touches_halfway_up(leaning, deep);
            let operands = Operands::of(&bored, &post, bored.scale().joined(post.scale()));
            assert!(deep.abs() < operands.eps() / 10.0);
            let arena = laid(&operands).expect("the arena is laid");
            let on_the_bore = |surface: SurfaceId| {
                matches!(arena.body.surface(surface), Surface::Cylinder(wall)
                    if (wall.radius - 5.0).abs() < 1e-9)
            };
            let kept = selected(&operands, &arena, Operation::Or).map(|faces| {
                faces
                    .iter()
                    .filter(|face| on_the_bore(face.surface))
                    .count()
            });
            if kept != Ok(1) {
                lost.push(format!("{kept:?} at {leaning}°, {deep:e} deep"));
            }
        }
    }
    assert!(
        lost.is_empty(),
        "a join keeps the bore's wall whole, not {}",
        lost.join(", ")
    );
}

#[test]
fn a_region_is_read_at_its_own_point_then_a_quarter_and_three_quarters_along_its_chord_then_either_side_of_it()
 {
    let region = Region {
        cycles: Vec::new(),
        inside: DVec2::new(3.0, 5.0),
        chord: [4.0, 8.0],
        aside: [DVec2::new(2.0, 6.0), DVec2::new(4.0, 6.0)],
        unbounded: false,
    };
    let (ground, _) = Plane::through(DVec3::ZERO, DVec3::Z);
    let member = Member {
        surface: SurfaceId(0),
        geometry: &Surface::Plane(ground),
        region: &region,
        turned: false,
        corners: &[],
        beside: Vec::new(),
    };
    let read = [0, 1, 2, 3, 4].map(|read| ground.parameters(member.read_at(read)));
    let expected = [[3.0, 5.0], [3.0, 5.0], [3.0, 7.0], [2.0, 6.0], [4.0, 6.0]];
    assert_eq!(read, expected.map(DVec2::from));
}
