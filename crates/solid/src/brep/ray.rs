//! How many times a body wraps a point, and where a line passes through it:
//! an exact ray cast through its faces, for the boolean's winding (step 6 of
//! `docs/exact-kernel.md`) and for the campaign's spans.
//!
//! A ray is cast along the first of a fixed list of directions none of the
//! planes of the origin can hold; one that grazes a face, lands near an edge
//! or starts on a face is cast again along the next.

mod boxes;
mod hits;

use glam::{DVec2, DVec3};

use super::Declined;
use super::domain::Location;
use super::topology::{Body, FaceId};
use boxes::Boxes;
use hits::{Hits, hits};

/// Directions with no simple ratio between their components, so that no
/// plane of the origin, nor one at a simple slant to it, holds any of them.
const DIRECTIONS: [[f64; 3]; 8] = [
    [0.414_213_562_37, 0.732_050_807_57, 0.236_067_977_5],
    [-0.141_592_653_59, 0.718_281_828_46, -0.645_751_311_06],
    [0.316_624_790_36, -0.605_551_275_46, 0.123_105_625_62],
    [-0.605_551_275_46, -0.316_624_790_36, 0.414_213_562_37],
    [0.236_067_977_5, 0.141_592_653_59, -0.732_050_807_57],
    [0.718_281_828_46, -0.414_213_562_37, -0.316_624_790_36],
    [-0.123_105_625_62, -0.236_067_977_5, -0.718_281_828_46],
    [0.645_751_311_06, 0.605_551_275_46, 0.141_592_653_59],
];

/// A crossing whose direction stands closer than this to the face's plane,
/// as a cosine, is a graze: the next direction is tried.
const GRAZING: f64 = 1e-3;

/// What one face makes of a ray: a crossing with the way it goes through,
/// nothing, or a doubt that only another direction settles.
enum Met {
    Through { at: f64, step: i32 },
    Missed,
    Doubtful,
}

/// The rays cast through one body at one tolerance, its faces boxed once for
/// all of them.
pub(crate) struct Rays<'a> {
    body: &'a Body,
    boxes: Boxes<'a>,
    eps: f64,
}

impl Rays<'_> {
    /// As [`Body::winding`] tells it.
    pub fn winding(&self, point: DVec3) -> Result<i32, Declined> {
        for direction in DIRECTIONS.map(|direction| DVec3::from(direction).normalize()) {
            let cast = (self.body).cast(point, direction, self.eps, &self.boxes)?;
            if let Some(winding) = cast {
                return Ok(winding);
            }
        }
        Err(Declined::Tie)
    }

    /// How far the line from `origin`, a point of `face`, runs along the unit
    /// `direction` before the first place it may meet a face at, infinite where
    /// it meets none; nothing where another face, an edge of this one or another
    /// place of it may stand within `room` of `origin` along the line, on either
    /// side. A place the kernel cannot tell of — no further from an edge than the
    /// body's corners may stand off theirs, at a graze, or in the box of a face
    /// the line runs along — is one it may meet a face at, and leaves what is
    /// nearer as it is.
    pub fn clear_from(
        &self,
        face: FaceId,
        origin: DVec3,
        direction: DVec3,
        room: f64,
    ) -> Option<f64> {
        let near = self.eps.max(self.body.scale.eps());
        let mut nearest = f64::INFINITY;
        let mut itself = false;
        for other in self.body.face_ids() {
            let Some([enters, leaves]) = self.boxes.span(other, origin, direction) else {
                continue;
            };
            if leaves < -room || enters >= nearest {
                continue;
            }
            let lying = self.body.face(other);
            let surface = self.body.surface(lying.surface);
            let found = hits(surface, origin, direction, self.eps, self.body.scale);
            let Some(found) = Hits::each(found) else {
                if enters <= room {
                    return None;
                }
                nearest = enters;
                continue;
            };
            for (at, normal, read) in found {
                if at < -room || at >= nearest {
                    continue;
                }
                let place = origin + direction * at;
                if self.boxes.misses(other, place) {
                    continue;
                }
                let read = read.unwrap_or_else(|| surface.parameters(place));
                let told = match self.body.locate(other, read, near) {
                    Ok(Location::Outside) => continue,
                    Ok(Location::Inside) => normal.dot(direction).abs() >= GRAZING,
                    Ok(Location::Boundary) | Err(_) => false,
                };
                if at > room {
                    nearest = at;
                } else if told && other == face && at.abs() <= self.eps && !itself {
                    itself = true;
                } else {
                    return None;
                }
            }
        }
        Some(nearest)
    }
}

impl Body {
    /// The rays cast through the body at `eps`.
    pub(crate) fn rays(&self, eps: f64) -> Rays<'_> {
        Rays {
            body: self,
            boxes: Boxes::of(self, eps),
            eps,
        }
    }

    /// The number of times the body wraps `point`: one inside its matter,
    /// nought outside. A point on a face has no answer; one within `eps` of
    /// a face is taken on whichever side it stands.
    pub fn winding(&self, point: DVec3, eps: f64) -> Result<i32, Declined> {
        self.rays(eps).winding(point)
    }

    /// Every place the line through `origin` along `direction` passes through
    /// a face, by its parameter, with one for going into the matter and minus
    /// one for coming out of it, sorted along the line. Declined where the line
    /// grazes a face or passes through an edge.
    pub fn crossings_along(
        &self,
        origin: DVec3,
        direction: DVec3,
        eps: f64,
    ) -> Result<Vec<(f64, i32)>, Declined> {
        self.crossings_through(origin, direction, eps, Some(&Boxes::of(self, eps)))
    }

    /// The crossings along a line, the faces whose box a place of the line
    /// misses left untraced when `boxes` are given.
    fn crossings_through(
        &self,
        origin: DVec3,
        direction: DVec3,
        eps: f64,
        boxes: Option<&Boxes>,
    ) -> Result<Vec<(f64, i32)>, Declined> {
        let unit = direction.length();
        let mut found = Vec::new();
        for face in self.face_ids() {
            let met = self.met(
                face,
                origin,
                direction / unit,
                f64::NEG_INFINITY,
                eps,
                boxes,
            )?;
            for met in met {
                match met {
                    Met::Through { at, step } => found.push((at / unit, -step)),
                    Met::Missed => {}
                    Met::Doubtful => return Err(Declined::Tie),
                }
            }
        }
        found.sort_by(|one, other| one.0.total_cmp(&other.0));
        Ok(found)
    }

    /// The winding along one ray, or none when the ray is doubtful.
    fn cast(
        &self,
        origin: DVec3,
        direction: DVec3,
        eps: f64,
        boxes: &Boxes,
    ) -> Result<Option<i32>, Declined> {
        let mut winding = 0;
        for face in self.face_ids() {
            let met = self.met(face, origin, direction, -eps, eps, Some(boxes))?;
            for met in met {
                match met {
                    Met::Through { at, .. } if at <= eps => return Ok(None),
                    Met::Through { step, .. } => winding += step,
                    Met::Missed => {}
                    Met::Doubtful => return Ok(None),
                }
            }
        }
        Ok(Some(winding))
    }

    /// Where the line through `origin` along the unit `direction` meets a
    /// face from the parameter `from` on, each crossing with one for coming
    /// out of the matter there: four times at most, on a torus, or any number,
    /// on a free form.
    fn met(
        &self,
        face: FaceId,
        origin: DVec3,
        direction: DVec3,
        from: f64,
        eps: f64,
        boxes: Option<&Boxes>,
    ) -> Result<impl Iterator<Item = Met>, Declined> {
        let lying = self.face(face);
        let surface = self.surface(lying.surface);
        let through = |(at, normal, read): (f64, DVec3, Option<DVec2>)| {
            let point = origin + direction * at;
            if boxes.is_some_and(|boxes| boxes.misses(face, point)) {
                return Ok(Met::Missed);
            }
            let read = read.unwrap_or_else(|| surface.parameters(point));
            let located = self.locate(face, read, eps)?;
            let outward = if lying.flipped { -normal } else { normal };
            let across = outward.dot(direction);
            Ok(match located {
                Location::Outside => Met::Missed,
                Location::Boundary => Met::Doubtful,
                Location::Inside if across.abs() < GRAZING => Met::Doubtful,
                Location::Inside => Met::Through {
                    at,
                    step: if across > 0.0 { 1 } else { -1 },
                },
            })
        };
        let mut few = [None, None, None, None];
        let mut many = Vec::new();
        match Hits::each(hits(surface, origin, direction, eps, self.scale)) {
            None => few[0] = Some(Met::Doubtful),
            Some(found) => {
                for (rank, hit) in found.filter(|hit| hit.0 >= from).enumerate() {
                    match few.get_mut(rank) {
                        Some(slot) => *slot = Some(through(hit)?),
                        None => many.push(through(hit)?),
                    }
                }
            }
        }
        Ok(few.into_iter().flatten().chain(many))
    }
}

#[cfg(test)]
mod tests;
