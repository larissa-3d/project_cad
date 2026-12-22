//! Three seeds the rounded campaigns declined `Refused` on both kernels until
//! a point on the cut of a torus's chart was read within its window (#705).

// The drawing, the promise and the checks are the campaigns'; this file
// only builds cases and holds them.
#[allow(dead_code, unused_imports)]
mod random_solids;

use random_solids::{Axis, Case, Leaf, Outline, Plane, Section, Step};

/// Seed 956003139, shrunk.
#[test]
fn a_ring_cut_by_a_coaxial_shaft_as_wide_as_it_keeps_every_rule() {
    held(&Case::new(
        Leaf::turned(
            Plane::xy(240.0),
            Axis::first(-90.0).backwards(),
            Section::bands(-30.0, &[[300.0, 165.0, 165.0]])
                .bowed(&[[[120.0, 165.0, -150.0], [120.0, 165.0, 150.0]]]),
            360.0,
        ),
        vec![Step::cut(Leaf::prism(
            Plane::yz(-270.0),
            Outline::circle([-90.0, 240.0], 315.0),
            195.0,
        ))],
    ));
}

/// Seed 956005198, shrunk.
#[test]
fn a_ring_cut_by_a_coaxial_ring_turned_three_quarters_keeps_every_rule() {
    held(&Case::new(
        Leaf::turned(
            Plane::xy(-30.0),
            Axis::second(45.0),
            Section::bands(-150.0, &[[240.0, -135.0, -135.0]])
                .bowed(&[[[-30.0, -135.0, -120.0], [-30.0, -135.0, 120.0]]]),
            360.0,
        ),
        vec![Step::cut(Leaf::turned(
            Plane::yz(45.0),
            Axis::first(-30.0).backwards(),
            Section::bands(-90.0, &[[240.0, 135.0, 135.0]])
                .bowed(&[[[30.0, 135.0, -120.0], [30.0, 135.0, 120.0]]]),
            270.0,
        ))],
    ));
}

/// Seed 956006163, shrunk.
#[test]
fn a_ring_joined_to_a_coaxial_disc_keeps_every_rule() {
    held(&Case::new(
        Leaf::turned(
            Plane::xz(4.0),
            Axis::first(0.0).backwards(),
            Section::bands(-0.5, &[[5.0, 3.0, 3.0]]).bowed(&[[[2.0, 3.0, -2.5], [2.0, 3.0, 2.5]]]),
            360.0,
        ),
        vec![Step::add(Leaf::turned(
            Plane::xy(0.0),
            Axis::first(4.0),
            Section::bands(-5.0, &[[1.0, 0.0, 6.0]]),
            360.0,
        ))],
    ));
}

fn held(case: &Case) {
    random_solids::holds_exactly(case);
    random_solids::holds_through_the_application(case);
}
