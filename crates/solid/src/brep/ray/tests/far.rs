//! Closes #1328.
//! - The same is asked of a cylinder, a cone and a ball as far out: each either
//!   finds its roots or gets its own line here: the cylinder, whose crossings
//!   weigh no rounding at all, finds them —
//!   `a_line_meets_a_cylinder_where_it_does_near_the_origin_however_far_both_are_carried`,
//!   `a_line_a_hair_inside_a_cylinder_meets_it_twice_and_one_a_hair_outside_never_however_far_both_are_carried`.
//!   The ball and the cone are asked beside the torus, under `brep/surface/`

use glam::DVec2;

use super::{EPS, Hits, hits};
use crate::brep::scale::Scale;
use crate::brep::surface::{Cylinder, Surface};
use crate::brep::topology::tests::far::{Asked, Turned};
use crate::soundness::Random;

/// The rays through `seeds` cylinders of many sizes, each asked near the
/// origin and as far from it as a part placed in an assembly stands.
fn asked_of_cylinders(seeds: u64, ask: impl Fn(&Turned, &mut Random, f64) -> Asked) -> Asked {
    (0..seeds).fold(Asked::default(), |asked, seed| {
        let mut random = Random::seeded(seed);
        let radius = random.between(1.0, 15.0);
        let cylinder = Turned {
            off: &|at| at.y - radius,
            roots: &|[point, axis], [start, along]| {
                let surface = Surface::Cylinder(Cylinder::about(point, axis, radius));
                match hits(&surface, start, along, EPS, Scale::of(point.length())) {
                    Hits::At(met) => met.into_iter().flatten().map(|(at, _)| at).collect(),
                    Hits::Along => panic!("{along} runs along the cylinder about {axis}"),
                }
            },
        };
        asked.and(ask(&cylinder, &mut random, radius))
    })
}

#[test]
fn a_line_meets_a_cylinder_where_it_does_near_the_origin_however_far_both_are_carried() {
    let asked = asked_of_cylinders(1000, |cylinder, random, radius| {
        cylinder.asked(random, 10, 2.0 * radius)
    });
    let [crossing, clear] = [asked.crossing, asked.clear];
    assert!(crossing >= 2000 && clear >= 1000, "{crossing}, {clear}");
    asked.holds();
}

#[test]
fn a_line_a_hair_inside_a_cylinder_meets_it_twice_and_one_a_hair_outside_never_however_far_both_are_carried()
 {
    let asked = asked_of_cylinders(2000, |cylinder, random, radius| {
        cylinder.touched(random, DVec2::Y * radius, DVec2::Y)
    });
    asked.holds();
}
