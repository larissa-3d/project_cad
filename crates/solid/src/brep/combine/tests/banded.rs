//! The band of two surfaces that touch (decision 9): each of its lines is
//! parted at every place a third surface crosses it, however near each other
//! two of them stand (#707).
//!
//! The block is seed 106731298824406's: a round pocket in its top touches its
//! side along the line `x = 2, y = 8.25`, and a ruling of its bore, at 75° to
//! the pocket, runs in the plane `y = 8.25`, through that line. The bore
//! touches the line of touch at 7.0131, halfway between the two places it
//! crosses the line of the band through the corner it cuts on the pocket's
//! floor, at 7 and at 7.0263.

use glam::{DQuat, DVec2, DVec3};

use super::*;

const SIDE: f64 = 2.0;

fn pocketed() -> Body {
    block([SIDE, 5.0, 1.0], [8.0, 12.0, 8.0])
        .cut_by(&standing([4.75, 8.25], 2.75, 7.0, 8.5))
        .expect("the pocket is cut")
}

fn bore() -> Body {
    let turn = DQuat::from_rotation_y(75_f64.to_radians());
    let frame = Frame {
        origin: DVec3::new(0.0914323562073589, 8.25, 6.501740561960004),
        u: turn * DVec3::X,
        v: turn * DVec3::Y,
    };
    let center = DVec2::new(0.0, -1.0);
    let outline = Contour {
        corners: vec![center + DVec2::X],
        runs: vec![Run::Round { center, turn: TAU }],
    };
    Body::raised(&outline, &[], frame, frame.normal() * 10.0).expect("a bore raises")
}

fn cylinder_of_radius(body: &Body, radius: f64) -> SurfaceId {
    let rank = body
        .surfaces
        .iter()
        .position(
            |surface| matches!(surface, Surface::Cylinder(wall) if (wall.radius - radius).abs() < 1e-12),
        )
        .expect("the wall is there");
    SurfaceId(rank as u32)
}

#[test]
fn a_line_of_a_band_a_bore_crosses_twice_is_parted_at_both_crossings() {
    let laid = arena(&pocketed(), &bore());
    let body = &laid.body;
    let eps = body.scale().eps();
    let side = plane_at(body, DVec3::X, SIDE);
    let pocket = cylinder_of_radius(body, 2.75);
    let wall = cylinder_of_radius(body, 1.0);
    let mut corners: Vec<DVec3> = body
        .vertices
        .iter()
        .filter(|vertex| [side, pocket, wall].iter().all(|on| vertex.on.contains(on)))
        .map(|vertex| vertex.point)
        .collect();
    corners.sort_by(|one, other| one.z.total_cmp(&other.z));
    let [near, touch, far] = corners[..] else {
        panic!("the bore crosses the band's two lines at three corners, not at {corners:?}");
    };
    assert!((near.z - 7.0).abs() <= eps, "{near}");
    assert!((touch.y - 8.25).abs() <= eps, "{touch}");
    assert!((far.y - near.y).abs() <= eps, "{far} beside {near}");
    assert!(
        (far.z + near.z - 2.0 * touch.z).abs() <= 1e-6,
        "{near} and {far} about {touch}"
    );

    let banded: Vec<_> = body
        .edge_ids()
        .filter(|edge| {
            let support = &laid.supports[edge.0 as usize];
            support.contains(&side)
                && support.contains(&pocket)
                && matches!(body.curve(body.edge(*edge).curve), Curve::Line(line)
                    if line.direction.z.abs() > 0.5)
        })
        .collect();
    assert!(banded.len() >= 4, "{banded:?}");
    for arc in banded {
        let Edge { from, to, .. } = *body.edge(arc);
        let sides: Vec<bool> = (0..=1000)
            .map(|step| from + (to - from) * f64::from(step) / 1000.0)
            .map(|along| body.surface(wall).distance(body.point_on(arc, along)))
            .filter(|off| off.abs() > eps)
            .map(|off| off > 0.0)
            .collect();
        assert!(
            sides.windows(2).all(|pair| pair[0] == pair[1]),
            "{arc:?} runs through the bore's wall from {from} to {to}"
        );
    }
}
