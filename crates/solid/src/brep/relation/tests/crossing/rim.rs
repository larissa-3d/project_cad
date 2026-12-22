//! The rim of a cap beside an elliptic wall whose major half-axis is the rim's
//! radius, its axis a hair off the rim's across that half-axis (#871): the rim
//! crosses the wall twice, unless a surface it lies on was decided to touch it
//! there, as one of a parallel cylinder does (`circle.rs`). With `k` the minor
//! half-axis over the major one, the two cross at `hair / (1 + k)` and
//! `hair / (1 − k)` across, at either end of the major axis, and pass closest
//! where the wall's normal goes through the rim's centre, at
//! `hair / (1 − k²)`.

use super::*;
use crate::brep::surface::EllipticCylinder;

/// The radius of the rim, and the major half-axis of the wall beside it.
const RIM: f64 = 2.0;

/// The two ends of the wall's major axis.
const ENDS: [f64; 2] = [1.0, -1.0];

/// The rim of a cap about `axis`, and an elliptic wall about a parallel one
/// `hair` off across its major half-axis, which runs along `along`.
#[derive(Debug)]
struct Rimmed {
    centre: DVec3,
    axis: DVec3,
    along: DVec3,
    minor: f64,
    hair: f64,
}

impl Rimmed {
    fn everywhere(hair: impl Fn(f64) -> f64) -> Vec<Rimmed> {
        let mut all = Vec::new();
        for axis in [DVec3::Y, DVec3::new(2.0, -1.0, 2.0) / 3.0] {
            for minor in [1.5, 0.6] {
                all.push(Rimmed {
                    centre: DVec3::new(6.0, -3.0, 4.0),
                    axis,
                    along: axis.cross(DVec3::Z).normalize(),
                    minor,
                    hair: hair(minor / RIM),
                });
            }
        }
        all
    }

    fn across(&self) -> DVec3 {
        self.axis.cross(self.along)
    }

    /// The wall, its major half-axis `clear` short of the rim's radius.
    fn wall(&self, clear: f64) -> Surface {
        Surface::Elliptic(EllipticCylinder::about(
            self.centre + self.across() * self.hair + self.axis * 7.0,
            self.axis,
            self.along * (RIM - clear),
            self.minor,
        ))
    }

    /// How far across the rim and the wall cross, at either end.
    fn roots(&self) -> [f64; 2] {
        let flat = self.minor / RIM;
        [self.hair / (1.0 + flat), self.hair / (1.0 - flat)]
    }

    /// Where the rim and the wall pass closest at `end`.
    fn place(&self, end: f64) -> DVec3 {
        let across = self.hair / (1.0 - (self.minor / RIM).powi(2));
        let along = (RIM * RIM - across * across).sqrt();
        self.centre + self.along * (end * along) + self.across() * across
    }

    fn crossed(&self, surface: &Surface, scale: Scale, touching: &Touches) -> Vec<Crossing> {
        let rim = Curve::Circle(Circle::about(self.centre, self.axis, RIM));
        let Crossings::At(found) = crossings_given(&rim, surface, scale, touching) else {
            panic!("points expected on {surface:?}");
        };
        found
    }

    fn at_the_end(&self, end: f64, crossed: &[Crossing]) -> Vec<Crossing> {
        crossed
            .iter()
            .filter(|crossing| (crossing.point - self.centre).dot(self.along) * end > 0.0)
            .copied()
            .collect()
    }

    fn assert_crossed_twice_at(&self, end: f64, crossed: &[Crossing]) {
        let here = self.at_the_end(end, crossed);
        assert_eq!(
            tangents(&here),
            [false, false],
            "end {end}, {self:?}: {crossed:?}"
        );
        let mut reached: Vec<f64> = here
            .iter()
            .map(|crossing| (crossing.point - self.centre).dot(self.across()))
            .collect();
        reached.sort_by(f64::total_cmp);
        let roots = self.roots();
        for (reached, root) in reached.iter().zip(roots) {
            assert!(
                (reached - root).abs() < 1e-3 * (roots[1] - roots[0]),
                "{reached} for {root}, {self:?}"
            );
        }
        let wall = self.wall(0.0);
        for crossing in here {
            assert!(wall.distance(crossing.point).abs() < 1e-12 * REACH);
        }
    }

    fn assert_touched_once_at(&self, end: f64, crossed: &[Crossing], scale: Scale) {
        let here = self.at_the_end(end, crossed);
        assert_eq!(tangents(&here), [true], "end {end}, {self:?}: {crossed:?}");
        assert!(
            here[0].point.distance(self.place(end)) <= scale.eps(),
            "end {end}, {self:?}: {crossed:?}"
        );
    }
}

#[test]
fn a_rim_beside_an_elliptic_wall_of_its_radius_a_hair_off_across_crosses_it_twice_at_either_end_where_nothing_was_decided_to_touch()
 {
    for (scale, hair) in [
        (scale(), 3e-5),
        (scale(), 1e-4),
        (scale(), 3e-4),
        (scale(), 1e-3),
        (wide(), 4e-3),
    ] {
        for rimmed in Rimmed::everywhere(|_| hair) {
            let wall = rimmed.wall(0.0);
            let elsewhere = Touches {
                along: false,
                at: ENDS
                    .map(|end| rimmed.place(end) + rimmed.axis)
                    .into_iter()
                    .chain([rimmed.centre])
                    .collect(),
            };
            for touching in [&Touches::default(), &elsewhere] {
                let crossed = rimmed.crossed(&wall, scale, touching);
                for end in ENDS {
                    rimmed.assert_crossed_twice_at(end, &crossed);
                }
            }
        }
    }
}

#[test]
fn a_rim_beside_an_elliptic_wall_of_its_radius_a_hair_off_across_only_touches_it_at_the_ends_where_the_two_were_decided_to_touch()
 {
    let scale = scale();
    for rimmed in Rimmed::everywhere(|_| 1e-4) {
        let wall = rimmed.wall(0.0);
        let both = ENDS.map(|end| rimmed.place(end)).to_vec();
        for (along, at) in [(true, Vec::new()), (false, both)] {
            let touched = rimmed.crossed(&wall, scale, &Touches { along, at });
            for end in ENDS {
                rimmed.assert_touched_once_at(end, &touched, scale);
            }
        }
        for end in ENDS {
            let one = Touches {
                along: false,
                at: vec![rimmed.place(end)],
            };
            let crossed = rimmed.crossed(&wall, scale, &one);
            rimmed.assert_touched_once_at(end, &crossed, scale);
            rimmed.assert_crossed_twice_at(-end, &crossed);
        }
    }
}

#[test]
fn a_rim_whose_crossings_stand_within_twice_the_tolerance_of_each_other_touches_an_elliptic_wall_once_at_either_end()
 {
    let scale = wide();
    for apart in [0.8, 1.6] {
        let hair = |flat: f64| apart / 2.0 * scale.eps() * (1.0 - flat * flat) / flat;
        for rimmed in Rimmed::everywhere(hair) {
            let touched = rimmed.crossed(&rimmed.wall(0.0), scale, &Touches::default());
            for end in ENDS {
                rimmed.assert_touched_once_at(end, &touched, scale);
            }
        }
    }
}

#[test]
fn a_rim_a_hair_clear_of_an_elliptic_wall_touches_it_once_at_either_end_and_further_out_misses_it()
{
    let (scale, none) = (scale(), Touches::default());
    for rimmed in Rimmed::everywhere(|_| 0.0) {
        let touched = rimmed.crossed(&rimmed.wall(scale.eps() / 2.0), scale, &none);
        for end in ENDS {
            rimmed.assert_touched_once_at(end, &touched, scale);
        }
        let missed = rimmed.crossed(&rimmed.wall(2.0 * scale.eps()), scale, &none);
        assert_eq!(missed, [], "{rimmed:?}");
    }
}
