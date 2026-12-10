//! The numbers a turn of a profile names, counted on the points it was
//! sampled into, as they were counted before the exact kernel turned
//! anything: a part saved then keeps the numbers of its faces, and a step
//! the exact kernel declines is counted past (#632).

use std::f64::consts::TAU;

use glam::{DQuat, DVec2, DVec3};

use crate::profile::{Frame, Loop, Profile};
use crate::turning::{self, ON_THE_AXIS, SHORTEST, THINNEST, Turn};

/// How thin, against the largest coordinate it stands at, an end of a
/// partial turn can be before its corners are taken for a line:
/// `brep::crossing::NEAR`, six orders above what rounding leaves of a line.
const IN_A_LINE: f64 = 1e-10;

/// How many numbers a whole turn of the profile names, counted as `main`
/// counted them: up to the last run whose sweep, as drawn, was thick enough
/// to keep, though a run within the band of the axis is laid on it since.
/// The steps after the turn keep the faces a part saved there gave them.
/// `None` for a partial turn, or a profile whose points as drawn stand
/// across the axis, which `main` never turned.
pub(super) fn numbers_turned_whole(profile: &Profile, frame: Frame, turn: &Turn) -> Option<u32> {
    if !turn.is_whole() {
        return None;
    }
    swept(profile.sampled, &profile.sampled_holes, &[], frame, turn)
}

/// How many numbers a turn of the profile names, every point the drawing can
/// only have meant on the axis laid on it first (#487, #488): what a turn the
/// exact kernel cannot lay against its axis is counted past. Nought when the
/// turn makes nothing of the profile.
pub(super) fn numbers_turned(profile: &Profile, frame: Frame, turn: &Turn) -> u32 {
    let laid = |points: &[DVec2]| -> Vec<DVec2> {
        points.iter().map(|&point| turn.on_axis(point)).collect()
    };
    let outline = laid(profile.sampled.points);
    let holes: Vec<Vec<DVec2>> = profile
        .sampled_holes
        .iter()
        .map(|hole| laid(hole.points))
        .collect();
    let holes: Vec<Loop<'_>> = holes
        .iter()
        .zip(&profile.sampled_holes)
        .map(|(points, hole)| Loop {
            points,
            curves: hole.curves,
        })
        .collect();
    let triangles: Vec<[DVec2; 3]> = profile
        .triangles
        .iter()
        .map(|triangle| triangle.map(|point| turn.on_axis(point)))
        .collect();
    let outline = Loop {
        points: &outline,
        curves: profile.sampled.curves,
    };
    swept(outline, &holes, &triangles, frame, turn).unwrap_or(0)
}

/// One number for each run, the runs of one curve sharing the curve's, then
/// one for each end of a partial turn: counted up to the last of them whose
/// sweep, in steps of a sixty-fourth of a whole turn, holds a piece thick
/// enough to keep. `None` when the axis has no direction, the turn is too
/// short, or the profile stands across the axis.
fn swept(
    outline: Loop<'_>,
    holes: &[Loop<'_>],
    triangles: &[[DVec2; 3]],
    frame: Frame,
    turn: &Turn,
) -> Option<u32> {
    let (axis_origin, angle) = (turn.axis.origin, turn.angle);
    let along = turn.axis.direction.normalize_or_zero();
    if along == DVec2::ZERO || angle.abs() < SHORTEST {
        return None;
    }
    let loops = || std::iter::once(&outline).chain(holes);
    let sides: Vec<f64> = loops()
        .flat_map(|each| each.points)
        .map(|point| along.perp_dot(*point - axis_origin))
        .collect();
    let furthest = sides.iter().fold(0.0f64, |far, each| far.max(each.abs()));
    if furthest < THINNEST {
        return None;
    }
    let sign = sides
        .iter()
        .find(|distance| distance.abs() > furthest * ON_THE_AXIS)
        .map(|distance| distance.signum())?;
    if sides
        .iter()
        .any(|distance| distance * sign < -furthest * ON_THE_AXIS)
    {
        return None;
    }

    let origin = frame.at(axis_origin);
    let axis = (frame.at(axis_origin + along) - origin).normalize_or(DVec3::Z);
    let whole = turning::is_whole(angle);
    let angle = if whole { TAU.copysign(angle) } else { angle };
    let steps = ((angle.abs() / TAU) * 64.0).ceil().max(3.0) as usize;
    let at = |point: DVec2, step: usize| {
        let turned = angle * step as f64 / steps as f64;
        origin + DQuat::from_axis_angle(axis, turned) * (frame.at(point) - origin)
    };

    let mut numbers = Numbers::default();
    let forwards = sign * angle > 0.0;
    for (rank, each) in loops().enumerate() {
        let flip = ((signed_area(each.points) > 0.0) == forwards) != (rank > 0);
        numbers.next_loop();
        let points = each.points;
        for index in 0..points.len() {
            let (a, b) = (points[index], points[(index + 1) % points.len()]);
            let number = numbers.of(each.curve(index));
            let kept = (0..steps).any(|step| {
                let (a0, b0) = (at(a, step), at(b, step));
                let (a1, b1) = (at(a, step + 1), at(b, step + 1));
                let pieces = if flip {
                    [[a0, b0, b1], [a0, b1, a1]]
                } else {
                    [[a0, b1, b0], [a0, a1, b1]]
                };
                pieces.iter().any(thick)
            });
            if kept {
                numbers.keep(number);
            }
        }
    }

    if !whole {
        let ends = [(0, numbers.fresh()), (steps, numbers.fresh())];
        for triangle in triangles {
            for (step, end) in ends {
                if drawn_thick(triangle.map(|point| at(point, step))) {
                    numbers.keep(end);
                }
            }
        }
    }
    Some(numbers.end)
}

/// Hands out a number per stretch of surface, remembers which one a curve
/// already has so that every run sampled from it lands on the same, and
/// where the numbers kept end.
#[derive(Default)]
struct Numbers {
    next: u32,
    of_curve: Vec<(usize, u32)>,
    end: u32,
}

impl Numbers {
    fn fresh(&mut self) -> u32 {
        self.next += 1;
        self.next - 1
    }

    /// The number of a run: its own when it was drawn straight, the one its
    /// curve already holds otherwise.
    fn of(&mut self, curve: Option<usize>) -> u32 {
        let Some(curve) = curve else {
            return self.fresh();
        };
        if let Some((_, number)) = self.of_curve.iter().find(|(known, _)| *known == curve) {
            return *number;
        }
        let number = self.fresh();
        self.of_curve.push((curve, number));
        number
    }

    /// Curves are numbered within one loop, so the next loop starts clean.
    fn next_loop(&mut self) {
        self.of_curve.clear();
    }

    fn keep(&mut self, number: u32) {
        self.end = self.end.max(number + 1);
    }
}

/// Whether a piece of a swept run is kept: no splinter, its area weighed
/// against its perimeter squared, and read about the origin.
fn thick(corners: &[DVec3; 3]) -> bool {
    let edges = || (0..3).map(|index| (corners[index], corners[(index + 1) % 3]));
    let perimeter: f64 = edges().map(|(from, to)| from.distance(to)).sum();
    let mut doubled = DVec3::ZERO;
    for (from, to) in edges() {
        doubled += from.cross(to);
    }
    perimeter > 1e-9 && (doubled * 0.5).length() / (perimeter * perimeter) > 1e-7
}

/// Whether a piece of an end is kept: the drawing's own, kept however thin,
/// unless its corners stand in a line to rounding.
fn drawn_thick(corners: [DVec3; 3]) -> bool {
    let reach = corners.iter().fold(1.0f64, |reach, corner| {
        reach.max(corner.abs().max_element())
    });
    let longest = (0..3)
        .map(|index| corners[index].distance(corners[(index + 1) % 3]))
        .fold(0.0, f64::max);
    let first = corners[0];
    let doubled = (corners[1] - first).cross(corners[2] - first);
    doubled.length() / longest > IN_A_LINE * reach
}

fn signed_area(points: &[DVec2]) -> f64 {
    let mut total = 0.0;
    for index in 0..points.len() {
        total += points[index].perp_dot(points[(index + 1) % points.len()]);
    }
    total * 0.5
}

#[cfg(test)]
mod tests;
