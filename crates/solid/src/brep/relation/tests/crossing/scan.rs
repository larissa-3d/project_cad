//! The curve two walls meet along, within the tolerance of a third surface
//! where it passes closest, neither wall making a line with that surface, so
//! that `scan.rs` solves it: a hair through the surface, the curve crosses it
//! twice, unless a surface it lies on was decided to touch it there
//! (decision 4, #853).

use super::*;

/// Parameters of the loop where a surface is passed. The loop starts at the
/// first, so the two crossings either side of it stand at the two ends of the
/// period; it runs along a wall's axis there, so the plane alone, of the
/// surfaces passed there, is solved through the lines it cuts that wall along.
const PLACES: [f64; 4] = [0.0, 0.9, 2.5, 4.4];

/// A place on the loop, the way the loop runs there, and a direction square
/// to it, leaning on both walls, the loop bends away from: a length `s` along
/// the loop, it has gone `leaving · s²` back from the plane square to `out`.
struct Passed {
    point: DVec3,
    along: DVec3,
    out: DVec3,
    leaving: f64,
}

impl Passed {
    fn at(parameter: f64) -> Passed {
        let (Curve::Meet(meet), stock, across) = one_loop() else {
            unreachable!()
        };
        let point = meet.point(parameter);
        let along = meet.derivative(parameter).normalize();
        let (mut out, mut leaving) = (DVec3::ZERO, 0.0);
        for (wall, share) in [(stock, 0.6), (across, 0.8)] {
            let Surface::Cylinder(wall) = wall else {
                unreachable!()
            };
            out += wall.radial(wall.parameters(point).x) * share;
            leaving += share * (1.0 - along.dot(wall.axis).powi(2)) / (2.0 * wall.radius);
        }
        let length = out.length();
        Passed {
            point,
            along,
            out: out / length,
            leaving: leaving / length,
        }
    }

    /// A plane, a bore beside the loop and one the loop runs inside, their
    /// axes at 45° to it, each passed closest at this place. `clear` is how
    /// far outside the surface the loop passes, negative through it, given
    /// how fast the loop leaves that surface.
    fn surfaces(&self, clear: impl Fn(f64) -> f64) -> [Surface; 3] {
        let axis = (self.along + self.out.cross(self.along)).normalize();
        let [beside, around] = [2.0, 50.0];
        let bent = |radius: f64| 0.25 / radius;
        let by = |leaving: f64, radius: f64| self.point + self.out * (radius + clear(leaving));
        [
            plane(by(self.leaving, 0.0), self.out),
            cylinder(by(self.leaving + bent(beside), beside), axis, beside),
            cylinder(by(self.leaving - bent(around), -around), axis, around),
        ]
    }

    /// The same three, the loop passing through each `half` either side of
    /// the place and within the tolerance of it between.
    fn passed_through(&self, half: f64, scale: Scale) -> [Surface; 3] {
        self.surfaces(|leaving| {
            let through = leaving * half * half;
            assert!(leaving > 0.0 && through <= scale.eps(), "{through}");
            -through
        })
    }

    /// The crossings of the loop and `surface` around this place.
    fn crossed(&self, surface: &Surface, scale: Scale, touching: &Touches) -> Vec<Crossing> {
        let Crossings::At(found) = crossings_given(&one_loop().0, surface, scale, touching) else {
            panic!("points expected on {surface:?}");
        };
        found
            .into_iter()
            .filter(|crossing| crossing.point.distance(self.point) < 1e-2)
            .collect()
    }
}

fn assert_touched_once(place: &Passed, surface: &Surface, scale: Scale, touching: &Touches) {
    let touched = place.crossed(surface, scale, touching);
    assert_eq!(tangents(&touched), [true], "{surface:?}: {touched:?}");
    assert!(
        touched[0].point.distance(place.point) < 1e-12 * REACH,
        "{surface:?}: {touched:?} for {}",
        place.point
    );
}

#[test]
fn a_meet_passing_a_hair_through_a_surface_crosses_it_twice_where_nothing_was_decided_to_touch() {
    let elsewhere = Touches {
        along: false,
        at: vec![Passed::at(1.7).point],
    };
    for (scale, half) in [
        (scale(), 3e-4),
        (scale(), 1e-4),
        (wide(), 4.0 * wide().eps()),
    ] {
        for place in PLACES.map(Passed::at) {
            for surface in place.passed_through(half, scale) {
                for touching in [&Touches::default(), &elsewhere] {
                    let crossed = place.crossed(&surface, scale, touching);
                    assert_eq!(
                        tangents(&crossed),
                        [false, false],
                        "{half} from {}, {surface:?}: {crossed:?}",
                        place.point
                    );
                    let mut reached: Vec<f64> = crossed
                        .iter()
                        .map(|crossing| (crossing.point - place.point).dot(place.along))
                        .collect();
                    reached.sort_by(f64::total_cmp);
                    for (reached, root) in reached.iter().zip([-half, half]) {
                        assert!(
                            (reached - root).abs() < 1e-3 * half,
                            "{reached} for {root}, {surface:?}"
                        );
                    }
                    for crossing in crossed {
                        assert!(surface.distance(crossing.point).abs() < 1e-12 * REACH);
                    }
                }
            }
        }
    }
}

#[test]
fn a_meet_passing_a_hair_through_a_surface_only_touches_it_where_the_two_were_decided_to_touch() {
    for place in PLACES.map(Passed::at) {
        let decided = [
            Touches {
                along: true,
                at: Vec::new(),
            },
            Touches {
                along: false,
                at: vec![place.point],
            },
        ];
        for surface in place.passed_through(3e-4, scale()) {
            for touching in &decided {
                assert_touched_once(&place, &surface, scale(), touching);
            }
        }
    }
}

#[test]
fn a_meet_passing_a_hair_outside_a_surface_touches_it_once_and_further_out_misses_it() {
    let eps = scale().eps();
    let none = Touches::default();
    for place in PLACES.map(Passed::at) {
        for surface in place.surfaces(|_| eps / 2.0) {
            assert_touched_once(&place, &surface, scale(), &none);
        }
        for surface in place.surfaces(|_| 2.0 * eps) {
            assert_eq!(place.crossed(&surface, scale(), &none), []);
        }
    }
}

#[test]
fn a_meet_whose_two_crossings_stand_within_the_tolerance_of_each_other_touches_the_surface_once() {
    for place in PLACES.map(Passed::at) {
        for surface in place.passed_through(0.4 * wide().eps(), wide()) {
            assert_touched_once(&place, &surface, wide(), &Touches::default());
        }
    }
}

#[test]
fn a_meet_whose_two_crossings_stand_within_twice_the_tolerance_of_each_other_touches_the_surface_once_and_beyond_it_crosses_it_twice()
 {
    let eps = wide().eps();
    for place in PLACES.map(Passed::at) {
        for (half, expected) in [
            (0.6, vec![true]),
            (0.9, vec![true]),
            (1.1, vec![false, false]),
            (1.5, vec![false, false]),
        ] {
            for surface in place.passed_through(half * eps, wide()) {
                let crossed = place.crossed(&surface, wide(), &Touches::default());
                assert_eq!(
                    tangents(&crossed),
                    expected,
                    "{half} from {}, {surface:?}: {crossed:?}",
                    place.point
                );
            }
        }
    }
}
