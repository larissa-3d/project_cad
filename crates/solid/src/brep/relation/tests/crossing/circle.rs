//! A circle about an axis parallel to a cylinder's or a cone's, within the
//! tolerance of touching it: a hair through it, the circle crosses it twice,
//! unless a surface the circle lies on was decided to touch it there
//! (decision 4, #853). A cone is read as the cylinder of its section in the
//! circle's plane.

use glam::DVec2;

use super::*;
use crate::brep::surface::Cone;

/// The radius of the cylinder, and of the cone where the circle's plane cuts
/// it.
const SECTION: f64 = 3.0;

/// How far beyond the place each circle's centre stands, away from the axis
/// of the surfaces: beside them, inside them, and around them.
const CENTRES: [f64; 3] = [2.0, -2.0, -8.0];

/// Where round the axis the circles pass the surfaces closest.
const TURNS: [f64; 4] = [0.0, 0.9, 2.5, 4.4];

/// A place where a circle and a surface of parallel `axis` nearly touch,
/// `out` pointing there from the axis of the surface.
#[derive(Debug)]
struct Passed {
    place: DVec3,
    axis: DVec3,
    out: DVec3,
    centre: f64,
}

impl Passed {
    fn everywhere() -> Vec<Passed> {
        let mut all = Vec::new();
        for axis in [DVec3::Z, DVec3::new(2.0, -1.0, 2.0) / 3.0] {
            let aside = axis.cross(DVec3::Y).normalize();
            for turn in TURNS {
                let out = aside * turn.cos() + axis.cross(aside) * turn.sin();
                all.extend(CENTRES.map(|centre| Passed {
                    place: DVec3::new(6.0, -3.0, 4.0),
                    axis,
                    out,
                    centre,
                }));
            }
        }
        all
    }

    fn circle(&self) -> Curve {
        Curve::Circle(Circle::about(
            self.place + self.out * self.centre,
            self.axis,
            self.centre.abs(),
        ))
    }

    /// Where the axis of a surface the circle passes `clear` outside passes
    /// the circle's plane, or `-clear` through it.
    fn middle(&self, clear: f64) -> DVec3 {
        let inside = -SECTION < self.centre && self.centre < 0.0;
        let short = if inside { -clear } else { clear };
        self.place - self.out * (SECTION + short)
    }

    fn wall(&self, clear: f64) -> Surface {
        cylinder(self.middle(clear), self.axis, SECTION)
    }

    fn cone(&self, clear: f64) -> Surface {
        Surface::Cone(Cone::through(
            self.middle(clear),
            self.axis,
            [
                DVec2::new(-4.0, SECTION + 2.0),
                DVec2::new(6.0, SECTION - 3.0),
            ],
        ))
    }

    /// How far through a surface the circle passes for the two to cross
    /// `half` either side of the place, within the tolerance.
    fn through(&self, half: f64, scale: Scale) -> f64 {
        let sag = |radius: f64| half * half / (radius + (radius * radius - half * half).sqrt());
        let through = (sag(SECTION) + sag(self.centre.abs()) * self.centre.signum()).abs();
        assert!(0.0 < through && through <= scale.eps(), "{through}");
        through
    }

    fn crossed(&self, surface: &Surface, scale: Scale, touching: &Touches) -> Vec<Crossing> {
        let Crossings::At(found) = crossings_given(&self.circle(), surface, scale, touching) else {
            panic!("points expected on {surface:?}");
        };
        found
    }
}

fn assert_crossed_twice(surface: impl Fn(&Passed, f64) -> Surface) {
    for passed in Passed::everywhere() {
        let elsewhere = Touches {
            along: false,
            at: vec![passed.place + passed.axis, passed.place - passed.out],
        };
        let side = passed.axis.cross(passed.out);
        for (scale, half) in [
            (scale(), 3e-4),
            (scale(), 1e-4),
            (wide(), 4.0 * wide().eps()),
        ] {
            let surface = surface(&passed, -passed.through(half, scale));
            for touching in [&Touches::default(), &elsewhere] {
                let crossed = passed.crossed(&surface, scale, touching);
                assert_eq!(
                    tangents(&crossed),
                    [false, false],
                    "{half} either side, {passed:?}: {crossed:?}"
                );
                let mut reached: Vec<f64> = crossed
                    .iter()
                    .map(|crossing| (crossing.point - passed.place).dot(side))
                    .collect();
                reached.sort_by(f64::total_cmp);
                for (reached, root) in reached.iter().zip([-half, half]) {
                    assert!(
                        (reached - root).abs() < 1e-3 * half,
                        "{reached} for {root}, {passed:?}"
                    );
                }
                for crossing in crossed {
                    assert!(surface.distance(crossing.point).abs() < 1e-12 * REACH);
                }
            }
        }
    }
}

fn assert_touched_once(passed: &Passed, surface: &Surface, scale: Scale, touching: &Touches) {
    let touched = passed.crossed(surface, scale, touching);
    assert_eq!(tangents(&touched), [true], "{passed:?}: {touched:?}");
    assert!(
        touched[0].point.distance(passed.place) <= scale.eps(),
        "{passed:?}: {touched:?}"
    );
}

#[test]
fn a_circle_passing_a_hair_through_a_cylinder_of_parallel_axis_crosses_it_twice_where_nothing_was_decided_to_touch()
 {
    assert_crossed_twice(Passed::wall);
}

#[test]
fn a_circle_passing_a_hair_through_a_cone_of_parallel_axis_crosses_it_twice_where_nothing_was_decided_to_touch()
 {
    assert_crossed_twice(Passed::cone);
}

#[test]
fn a_circle_passing_a_hair_through_a_surface_of_parallel_axis_only_touches_it_where_the_two_were_decided_to_touch()
 {
    for passed in Passed::everywhere() {
        let through = passed.through(3e-4, scale());
        for surface in [passed.wall(-through), passed.cone(-through)] {
            for (along, at) in [(true, Vec::new()), (false, vec![passed.place])] {
                assert_touched_once(&passed, &surface, scale(), &Touches { along, at });
            }
        }
    }
}

#[test]
fn a_circle_passing_a_hair_outside_a_surface_of_parallel_axis_touches_it_once_and_further_out_misses_it()
 {
    let eps = scale().eps();
    let none = Touches::default();
    for passed in Passed::everywhere() {
        for surface in [passed.wall(eps / 2.0), passed.cone(eps / 2.0)] {
            assert_touched_once(&passed, &surface, scale(), &none);
        }
        for surface in [passed.wall(2.0 * eps), passed.cone(2.0 * eps)] {
            assert_eq!(passed.crossed(&surface, scale(), &none), [], "{passed:?}");
        }
    }
}

#[test]
fn a_circle_whose_two_crossings_stand_within_the_tolerance_of_each_other_touches_a_surface_of_parallel_axis_once()
 {
    for passed in Passed::everywhere() {
        let through = passed.through(0.4 * wide().eps(), wide());
        for surface in [passed.wall(-through), passed.cone(-through)] {
            assert_touched_once(&passed, &surface, wide(), &Touches::default());
        }
    }
}

#[test]
fn a_circle_whose_axis_leans_a_hair_off_a_wall_s_touches_it_where_the_line_they_touch_along_passes_its_plane()
 {
    let scale = wide();
    let eps = scale.eps();
    let (radius, wall_radius, overlap) = (2.0, 3.0, 0.5 * eps);
    let far = 8000.0;
    let touch = far + overlap * wall_radius / (radius + wall_radius);
    let wall = cylinder(
        DVec3::new(far + wall_radius - overlap, 0.0, 0.0),
        DVec3::Z,
        wall_radius,
    );
    for lean in [4.5e-10, -4.5e-10] {
        let axis = DVec3::new(lean, 0.0, 1.0).normalize();
        assert!(axis.cross(DVec3::Z).length() * 2.0 * scale.reach() <= eps);
        let centre = DVec3::new(far - radius, 0.0, 5.0);
        let circle = Curve::Circle(Circle::about(centre, axis, radius));
        let place = DVec3::new(touch, 0.0, centre.z - lean * (touch - centre.x));
        for (off, expected) in [(0.8, vec![true]), (1.3, vec![false, false])] {
            let touching = Touches {
                along: false,
                at: vec![place - DVec3::Z * (lean.signum() * off * eps)],
            };
            let Crossings::At(found) = crossings_given(&circle, &wall, scale, &touching) else {
                panic!("points expected");
            };
            assert_eq!(tangents(&found), expected, "{lean} {off}: {found:?}");
            if let [touched] = found.as_slice() {
                assert!(touched.point.distance(place) <= eps, "{touched:?}");
            }
        }
    }
}
