//! The curve a cone meets a wall along, read along the cone's rulings, where
//! the rulings that miss the wall are fewer than the step between two the
//! curve is sampled at (#577).
//!
//! A cone and a post of parallel axes, the cone's apex a hair outside the
//! post. Seen along the axes, the rulings are the rays from the apex, and the
//! rays that miss the post stand within a hair of square to the line from the
//! apex to the post's axis, on either side of it. The curve is one loop all
//! the same: it goes from the ruling that touches the post on one side to the
//! one that touches it on the other, and no ruling on the far side reaches it.
//!
//! The other half of the rule: a post whose radius is under four thousandths
//! of its distance from the cone's axis is met by the rulings within a few
//! thousandths of a radian of the one through its axis, a stretch that falls
//! between two samples where the discriminant is below nought at both, and the
//! rulings either side of it miss.
//!
//! At a radius `r` of the cone, a circle of radius `r` about the apex crosses
//! the post's circle at two points, written here in closed form.

use glam::{DVec2, DVec3};

use super::super::*;
use super::scale;
use crate::brep::curve::Wall;
use crate::brep::surface::{Cone, Cylinder};

const POST: f64 = 1.0;
const RADII: [f64; 5] = [0.01, 0.5, 1.0, 1.5, 1.99];
const DEGREES: [f64; 6] = [0.25, 45.1, 89.75, 90.0, 180.4, 269.75];
const ACROSS_THE_WRAP: f64 = 359.75;
const DISTANCE: f64 = 1.0;
const THINNESS: [f64; 3] = [1e-4, 1e-3, 3e-3];
const LEVELS: [f64; 5] = [-0.9, -0.5, 0.0, 0.5, 0.9];

fn widening() -> Cone {
    Cone::through(
        DVec3::new(0.0, 1.0, 0.5),
        DVec3::X,
        [DVec2::new(-1.0, 1.0), DVec2::new(9.0, 3.0)],
    )
}

fn along_x_through(y: f64, z: f64, radius: f64) -> Cylinder {
    Cylinder::about(DVec3::new(0.0, y, z), DVec3::X, radius)
}

fn beside_the_axis_at(cone: &Cone, degrees: f64, away: f64, radius: f64) -> Cylinder {
    let towards = cone.radial(f64::to_radians(degrees)) * away;
    along_x_through(cone.origin.y + towards.y, cone.origin.z + towards.z, radius)
}

fn corners(cone: &Cone, post: &Cylinder, r: f64) -> [DVec3; 2] {
    let level = cone.foot + cone.ruling * ((r - cone.foot.y) / cone.ruling.y);
    let from = post.origin - cone.origin;
    let apart = from.length();
    let towards = from / apart;
    let along = (r * r + apart * apart - post.radius * post.radius) / (2.0 * apart);
    let aside = cone.axis.cross(towards) * (r * r - along * along).sqrt();
    let middle = cone.origin + cone.axis * level.x + towards * along;
    [middle + aside, middle - aside]
}

fn assert_one_loop(cone: &Cone, post: &Cylinder, radii: &[f64], named: &str) {
    let meeting = Meeting::of(&Wall::Cone(*cone), &Wall::Cylinder(*post), scale());
    assert_eq!(meeting.configuration, Configuration::OneLoop, "{named}");
    let [meet] = meeting.components.as_slice() else {
        panic!("one loop expected {named}, got {:?}", meeting.components);
    };
    for &r in radii {
        for corner in corners(cone, post, r) {
            let off = meet.point(meet.parameter(corner)).distance(corner);
            assert!(
                off <= scale().eps(),
                "the loop passes {off:.1e} from {corner}, at a radius of {r}, {named}"
            );
        }
    }
}

#[test]
fn a_cone_whose_apex_stands_a_hair_outside_a_post_along_its_axis_meets_it_along_one_loop() {
    let post = along_x_through(0.0, 0.5006544984761436, POST);
    assert_one_loop(&widening(), &post, &RADII, "at seed 354000000003214");
}

#[test]
fn the_rulings_missing_a_post_make_one_loop_wherever_they_fall_between_two_samples() {
    let cone = widening();
    for degrees in DEGREES {
        let post = beside_the_axis_at(&cone, degrees, POST + 2e-7, POST);
        assert_one_loop(&cone, &post, &RADII, &format!("the post at {degrees}°"));
    }
}

#[test]
fn the_rulings_meeting_a_thin_post_make_one_loop_wherever_they_fall_between_two_samples() {
    let cone = widening();
    for degrees in DEGREES.into_iter().chain([ACROSS_THE_WRAP]) {
        for thinness in THINNESS {
            let post = beside_the_axis_at(&cone, degrees, DISTANCE, DISTANCE * thinness);
            let radii = LEVELS.map(|at| DISTANCE + post.radius * at);
            let named = format!("the post of radius {:e} at {degrees}°", post.radius);
            assert_one_loop(&cone, &post, &radii, &named);
        }
    }
}
