//! Which corners are one where two planes a hair apart in angle cross (#707):
//! the line they share is fixed only to rounding over the sine of their
//! angle, and a corner of one of them stands a hundred-thousandth of the
//! tolerance off the other, tens of tolerances from that line. Seed
//! 533308976 of the turned campaign: a quarter turn cut by a tube about an
//! axis leaning 1e-5°.

use super::*;

const LEANING: f64 = 1e-5;
const OFF_THE_PLANE: f64 = 1e-5;

#[test]
fn two_corners_a_hundred_thousandth_of_the_tolerance_off_one_of_two_planes_a_hair_apart_are_one_far_from_their_line()
 {
    let scale = Scale::of(13.0);
    let eps = scale.eps();
    let sine = LEANING.to_radians().sin();
    let off = OFF_THE_PLANE * eps;
    let normal = DVec3::new(-sine, 0.0, (1.0 - sine * sine).sqrt());
    let on_the_top = DVec3::new(10.5, 1.0, 7.0);
    let line_at = on_the_top.x - off / sine;
    let floor = Plane::through(DVec3::new(line_at, 0.0, 7.0), normal).0;
    let on_the_floor = on_the_top + DVec3::Z * (off / normal.z);
    let surfaces = vec![
        plane_at(7.0, DVec3::Z),
        Surface::Plane(floor),
        plane_at(1.0, DVec3::Y),
    ];
    let [top, floor_id, side] = [0, 1, 2].map(SurfaceId);
    let mut registry = Registry::new(
        scale,
        Apart::of(&surfaces, |_| scale),
        Planes::of(&surfaces),
    );
    let Relation::Line(crossing) = relation(&surfaces[0], &surfaces[1], scale) else {
        panic!("the top and the floor cross along a line");
    };
    registry.register(Curve::Line(crossing), &[top, floor_id]);

    let from_the_line = super::curves::distance(&Curve::Line(crossing), on_the_top);
    assert!(
        from_the_line > 10.0 * eps,
        "{} tolerances from the line",
        from_the_line / eps
    );
    let from_the_floor = floor.distance(on_the_top).abs();
    assert!(
        (1e-6 * eps..1e-4 * eps).contains(&from_the_floor),
        "{} of the tolerance off the floor",
        from_the_floor / eps
    );
    assert!(on_the_top.distance(on_the_floor) <= eps);

    for corners in [
        [(on_the_top, [top, side]), (on_the_floor, [floor_id, side])],
        [(on_the_floor, [floor_id, side]), (on_the_top, [top, side])],
    ] {
        let mut pool = Pool::new(eps);
        let ranks = corners.map(|(point, on)| pool.add(point, on, [], &registry));
        assert_eq!(ranks, [0, 0], "the corners {corners:?} are two");
    }
}
