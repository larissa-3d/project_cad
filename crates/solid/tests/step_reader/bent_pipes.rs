//! A round pipe laid as a chain of straight stretches, bends and reducers, bored
//! along its middle or not, each of its ends flat or half a ball: turned and
//! moved as a whole, and written to ten decimals.

use std::f64::consts::{PI, TAU};
use std::iter::once;

use glam::{DAffine3, DQuat, DVec3};
use larissa_solid::soundness::Random;

use super::hand_written::{Arc, Draft, ten_decimals};

/// What a pipe runs along, from where the stretch before leaves it.
#[derive(Clone, Copy, Debug)]
pub enum Stretch {
    Straight(f64),
    /// Round a circle of `radius`, `through` degrees of it. Its plane is turned
    /// `turned` degrees about the pipe from that of the bend before, which it
    /// goes on round at 0 and turns back from at 180.
    Bend {
        radius: f64,
        through: f64,
        turned: f64,
    },
    /// Straight on for `length`, along a cone that narrows to the radius `to`.
    Reducer {
        length: f64,
        to: f64,
    },
}

impl Stretch {
    fn length(self) -> f64 {
        match self {
            Stretch::Straight(length) | Stretch::Reducer { length, .. } => length,
            Stretch::Bend {
                radius, through, ..
            } => radius * through.to_radians(),
        }
    }

    /// The radius it leaves a pipe of `radius` at.
    fn narrowed(self, radius: f64) -> f64 {
        match self {
            Stretch::Reducer { to, .. } => to,
            Stretch::Straight(_) | Stretch::Bend { .. } => radius,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum End {
    Flat,
    /// Half a ball of the radius the pipe has there, whose sphere is written
    /// about this axis.
    Ball(DVec3),
}

/// A pipe that starts at the origin along Y, its first bend towards -X where it
/// is turned by nothing.
#[derive(Clone, Debug)]
pub struct Pipe {
    /// The radius it starts at, and keeps up to its first reducer.
    pub radius: f64,
    /// The radius of the bore all along it, where it has one. Both its ends are
    /// then flat, and none of its stretches a reducer.
    pub bore: Option<f64>,
    pub stretches: Vec<Stretch>,
    pub ends: [End; 2],
}

/// How a pipe stands in its file.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub placed: DAffine3,
    /// How far round each rim its first corner stands from the outside of the
    /// bend, in radians. The others follow it as far apart as the rim has arcs
    /// to a turn.
    pub corners: f64,
}

impl Stand {
    /// As it is drawn: square to the axes, but for what its bends are turned by.
    pub const AS_DRAWN: Stand = Stand {
        placed: DAffine3::IDENTITY,
        corners: 0.0,
    };

    /// Turned any way there is, each as likely, and moved up to 200 along each
    /// axis.
    pub fn at_random(random: &mut Random) -> Stand {
        let (share, first, second) = (random.unit(), random.unit() * TAU, random.unit() * TAU);
        let (near, far) = ((1.0 - share).sqrt(), share.sqrt());
        let turned = DQuat::from_xyzw(
            near * first.sin(),
            near * first.cos(),
            far * second.sin(),
            far * second.cos(),
        );
        let moved = DVec3::from_array([0; 3].map(|_| random.between(-200.0, 200.0)));
        Stand {
            placed: DAffine3::from_rotation_translation(turned, moved),
            corners: random.unit() * TAU,
        }
    }
}

/// A place along the middle of a pipe: the way it runs on there, the way out of
/// the bend, square to it, and how wide the pipe is.
#[derive(Clone, Copy)]
struct Place {
    at: DVec3,
    onward: DVec3,
    out: DVec3,
    radius: f64,
}

/// The arcs of a rim, anticlockwise seen from ahead along the pipe.
type Rim = Vec<usize>;

impl Pipe {
    /// What it holds, by Pappus: its section carried along its middle, a frustum
    /// for each reducer, and half a ball at each end that has one.
    pub fn volume(&self) -> f64 {
        let bore = self.bore.unwrap_or(0.0);
        let along: f64 = (self.widths())
            .map(|(stretch, [from, to])| {
                let section = (from * from + from * to + to * to) / 3.0 - bore * bore;
                PI * section * stretch.length()
            })
            .sum();
        let balls: f64 = (self.balls())
            .map(|radius| TAU / 3.0 * radius.powi(3))
            .sum();
        along + balls
    }

    /// The area of its round faces, by Pappus too.
    pub fn round_area(&self) -> f64 {
        let bore = self.bore.unwrap_or(0.0);
        let along: f64 = (self.widths())
            .map(|(stretch, [from, to])| {
                let slant = stretch.length().hypot(from - to);
                PI * (from + to) * slant + TAU * bore * stretch.length()
            })
            .sum();
        let balls: f64 = self.balls().map(|radius| TAU * radius.powi(2)).sum();
        along + balls
    }

    /// The faces it is read as: a bend that goes on round the same circle as the
    /// one before it is one face of a torus with that one.
    pub fn faces(&self) -> usize {
        let run_on = (self.stretches.windows(2))
            .filter(|pair| match pair {
                [
                    Stretch::Bend { radius: before, .. },
                    Stretch::Bend {
                        radius,
                        turned: 0.0,
                        ..
                    },
                ] => radius == before,
                _ => false,
            })
            .count();
        self.walls(self.radius).count() * (self.stretches.len() - run_on) + self.ends.len()
    }

    /// Its file, each of its rims, counted from its start, cut in as many arcs
    /// as `rims` gives, at least two, each written as it says. A B-spline
    /// strays from its circle by more than the file declares, which is then
    /// to be declared again by `held::declaring`.
    pub fn written(&self, stand: Stand, rims: impl Fn(usize) -> Vec<Arc>) -> String {
        let one_width =
            !(self.stretches.iter()).any(|stretch| matches!(stretch, Stretch::Reducer { .. }));
        assert!(
            self.bore.is_none() || (one_width && self.balls().count() == 0),
            "a bored pipe ends flat and keeps its width"
        );
        let mut draft = Draft::new();
        draft.rounded = true;
        let mut place = Place {
            at: DVec3::ZERO,
            onward: DVec3::Y,
            out: DVec3::X,
            radius: self.radius,
        };
        let mut before = self.rims(&mut draft, place, stand, &rims(0));
        let mut faces = vec![self.end(&mut draft, stand, 0, place, &before)];
        for (index, stretch) in self.stretches.iter().enumerate() {
            let (seat, next) = place.past(*stretch);
            let after = self.rims(&mut draft, next, stand, &rims(index + 1));
            for (wall, (radius, outer)) in self.walls(place.radius).enumerate() {
                let seat = seat.seated(&mut draft, stand);
                let surface = draft.add(match stretch {
                    Stretch::Straight(_) => {
                        format!("CYLINDRICAL_SURFACE('',#{seat},{radius:?})")
                    }
                    Stretch::Bend { radius: bend, .. } => {
                        format!("TOROIDAL_SURFACE('',#{seat},{bend:?},{radius:?})")
                    }
                    Stretch::Reducer { length, to } => {
                        let half_angle = ten_decimals(((radius - to) / length).atan());
                        format!("CONICAL_SURFACE('',#{seat},{radius:?},{half_angle:?})")
                    }
                });
                let (into, out_of) = (round(&before[wall], outer), round(&after[wall], !outer));
                faces.push(draft.face(surface, outer, &[&into, &out_of]));
            }
            (place, before) = (next, after);
        }
        faces.push(self.end(&mut draft, stand, 1, place, &before));
        draft.file(&faces)
    }

    /// Its stretches, each with the radius it starts at and the one it ends at.
    fn widths(&self) -> impl Iterator<Item = (Stretch, [f64; 2])> {
        (self.stretches.iter()).scan(self.radius, |radius, stretch| {
            let from = *radius;
            *radius = stretch.narrowed(from);
            Some((*stretch, [from, *radius]))
        })
    }

    /// The radius of each ball it ends on.
    fn balls(&self) -> impl Iterator<Item = f64> {
        let last = (self.widths().last()).map_or(self.radius, |(_, [_, to])| to);
        (self.ends.iter().zip([self.radius, last]))
            .filter(|(end, _)| matches!(end, End::Ball(_)))
            .map(|(_, radius)| radius)
    }

    /// The radius of each of its walls where the pipe is `radius` wide, and
    /// whether it is the outer one.
    fn walls(&self, radius: f64) -> impl Iterator<Item = (f64, bool)> {
        once((radius, true)).chain(self.bore.map(|bore| (bore, false)))
    }

    /// The rim of each of its walls there.
    fn rims(&self, draft: &mut Draft, place: Place, stand: Stand, arcs: &[Arc]) -> Vec<Rim> {
        assert!(
            arcs.len() >= 2,
            "a rim of one arc has no corner to stand on"
        );
        let axis = stand.placed.transform_vector3(place.onward);
        self.walls(place.radius)
            .map(|(radius, _)| {
                let corners: Vec<(usize, DVec3)> = (0..arcs.len())
                    .map(|corner| {
                        let turned = stand.corners + corner as f64 * TAU / arcs.len() as f64;
                        let way = DQuat::from_axis_angle(place.onward, turned) * place.out;
                        let at = stand.placed.transform_point3(place.at + way * radius);
                        (draft.vertex(at), at)
                    })
                    .collect();
                let middle = stand.placed.transform_point3(place.at);
                (arcs.iter().enumerate())
                    .map(|(index, written)| {
                        let ends = [corners[index], corners[(index + 1) % arcs.len()]];
                        draft.arc_about(axis, middle, ends[0], ends[1], *written)
                    })
                    .collect()
            })
            .collect()
    }

    /// The face its first or its last end is closed by.
    fn end(
        &self,
        draft: &mut Draft,
        stand: Stand,
        end: usize,
        place: Place,
        rims: &[Rim],
    ) -> usize {
        let last = end == 1;
        let surface = match self.ends[end] {
            End::Flat => {
                let facing = if last { place.onward } else { -place.onward };
                let seat = Place {
                    onward: facing,
                    ..place
                };
                let seat = seat.seated(draft, stand);
                format!("PLANE('',#{seat})")
            }
            End::Ball(axis) => {
                let seat = Place {
                    onward: axis,
                    out: axis.any_orthonormal_vector(),
                    ..place
                };
                let seat = seat.seated(draft, stand);
                format!("SPHERICAL_SURFACE('',#{seat},{:?})", place.radius)
            }
        };
        let surface = draft.add(surface);
        let loops: Vec<Vec<(usize, bool)>> = (self.walls(place.radius).zip(rims))
            .map(|((_, outer), rim)| round(rim, outer == last))
            .collect();
        let loops: Vec<&[(usize, bool)]> = loops.iter().map(Vec::as_slice).collect();
        draft.face(surface, true, &loops)
    }
}

impl Place {
    /// Where the surface of `stretch` is centred and the way its axis runs, and
    /// the place the stretch leaves the pipe at.
    fn past(self, stretch: Stretch) -> (Place, Place) {
        match stretch {
            Stretch::Straight(length) => {
                let at = self.at + self.onward * length;
                (self, Place { at, ..self })
            }
            Stretch::Reducer { length, .. } => {
                let seat = Place {
                    onward: -self.onward,
                    ..self
                };
                let next = Place {
                    at: self.at + self.onward * length,
                    radius: stretch.narrowed(self.radius),
                    ..self
                };
                (seat, next)
            }
            Stretch::Bend {
                radius,
                through,
                turned,
            } => {
                let out = DQuat::from_axis_angle(self.onward, turned.to_radians()) * self.out;
                let centre = self.at - out * radius;
                let axis = out.cross(self.onward);
                let bent = DQuat::from_axis_angle(axis, through.to_radians());
                let seat = Place {
                    at: centre,
                    onward: axis,
                    out,
                    ..self
                };
                let next = Place {
                    at: centre + bent * out * radius,
                    onward: bent * self.onward,
                    out: bent * out,
                    ..self
                };
                (seat, next)
            }
        }
    }

    fn seated(self, draft: &mut Draft, stand: Stand) -> usize {
        let along = |way: DVec3| stand.placed.transform_vector3(way);
        draft.placement(
            stand.placed.transform_point3(self.at),
            along(self.onward),
            along(self.out),
        )
    }
}

/// The loop along a rim, anticlockwise seen from ahead along the pipe or the
/// other way.
fn round(rim: &[usize], anticlockwise: bool) -> Vec<(usize, bool)> {
    let arcs = rim.iter().map(|arc| (*arc, anticlockwise));
    match anticlockwise {
        true => arcs.collect(),
        false => arcs.rev().collect(),
    }
}
