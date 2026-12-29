//! What the matter hides of the part, asked of the matter itself: a place is in
//! sight when a line from the eye to it meets no face but those the thing there
//! borders, however thin what it meets.

use egui::{Rect, vec2};
use glam::DVec3;
use larissa_part::PartDocument;

use super::eye::Eye;
use super::tiles::Tiles;

/// How wide the tiles are the triangles are found by, in pixels.
const A_TRIANGLE: f32 = 16.0;

/// What a place may lie off a flat of a face it is on, as a share of the size
/// of the body: a round is drawn in flats, and its edges run off them by twice
/// what those stand inside it.
const OFF_ITS_FACE: f64 = 5e-4;

/// How near the eye a face is met to be before the place and not at it, as a
/// share of the size of the body.
const BEFORE: f64 = 1e-6;

/// Under this a face is seen end on: the sine of its angle to the line of
/// sight, over what the perspective gives a wall seen from its end.
const END_ON: f64 = 0.01;

/// How far into a face it borders one looks beside a place, in pixels.
const A_STEP: f64 = 2.0;

/// How an edge or a corner stands to the eye at one of its places.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stands {
    Hidden,
    /// Nothing is before it, but no face it borders is seen beside it: each looks
    /// away, is seen end on, or goes at once behind something. It shows on the
    /// very pixels of something nearer.
    EndOn,
    InSight,
}

pub(super) struct Hiding {
    eye: Eye,
    from: DVec3,
    triangles: Vec<Triangle>,
    /// By where they show on the picture.
    found: Tiles<u32>,
    /// The size of each body.
    sizes: Vec<f64>,
}

struct Triangle {
    body: usize,
    face: Option<usize>,
    corners: [DVec3; 3],
}

impl Hiding {
    pub fn of(part: &PartDocument, eye: &Eye) -> Self {
        let whole = vec2(eye.width as f32, eye.height as f32);
        let mut hiding = Self {
            eye: *eye,
            from: eye.camera.eye().as_dvec3(),
            triangles: Vec::new(),
            found: Tiles::over(whole, A_TRIANGLE),
            sizes: Vec::new(),
        };
        let shows = eye.shows();
        for (body, matter) in part.bodies().iter().enumerate() {
            let (mut low, mut high) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
            for (face, corners) in matter.triangles_by_face() {
                let mut round = Rect::NOTHING;
                for corner in corners {
                    (low, high) = (low.min(corner), high.max(corner));
                    round.extend_with(shows(corner).0);
                }
                let rank = hiding.triangles.len() as u32;
                hiding.found.keep(rank, round.expand(1.0));
                hiding.triangles.push(Triangle {
                    body,
                    face,
                    corners,
                });
            }
            hiding.sizes.push((high - low).length());
        }
        hiding
    }

    /// `borders` are the faces of that body that meet at the place.
    pub fn stands(&self, place: DVec3, body: usize, borders: &[usize]) -> Stands {
        let (at, depth) = self.eye.shows()(place);
        let around: Vec<&Triangle> = (self.found.around(Rect::from_pos(at)))
            .map(|rank| &self.triangles[rank as usize])
            .collect();
        let size = self.sizes[body];
        let is_its_own = |triangle: &Triangle, place: DVec3| {
            triangle.body == body
                && (triangle.face).is_some_and(|face| borders.contains(&face))
                && triangle.stands_off(place) <= OFF_ITS_FACE * size
        };
        let is_hidden = |place: DVec3| {
            let sight = place - self.from;
            let before = 1.0 - BEFORE * size / sight.length();
            around.iter().any(|triangle| {
                (triangle.met_by(self.from, sight, 1e-9)).is_some_and(|met| met < before)
                    && !is_its_own(triangle, place)
            })
        };
        if is_hidden(place) {
            return Stands::Hidden;
        }
        let sight = place - self.from;
        let a_step = A_STEP * self.eye.a_pixel_at(depth);
        let shows_a_face = around.iter().any(|triangle| {
            triangle.is_turned_to(sight)
                && is_its_own(triangle, place)
                && triangle.met_by(self.from, sight, 1e-3).is_some()
                && !is_hidden(triangle.within(place, a_step))
        });
        match borders.is_empty() || shows_a_face {
            true => Stands::InSight,
            false => Stands::EndOn,
        }
    }
}

impl Triangle {
    /// The place a step further into it, no further than its middle.
    fn within(&self, place: DVec3, step: f64) -> DVec3 {
        let [a, b, c] = self.corners;
        let way = (a + b + c) / 3.0 - place;
        place + way.clamp_length_max(step)
    }

    /// Out of the matter.
    fn normal(&self) -> DVec3 {
        let [a, b, c] = self.corners;
        (b - a).cross(c - a).normalize_or_zero()
    }

    fn stands_off(&self, place: DVec3) -> f64 {
        (place - self.corners[0]).dot(self.normal()).abs()
    }

    fn is_turned_to(&self, sight: DVec3) -> bool {
        -self.normal().dot(sight) > END_ON * sight.length()
    }

    /// Where along the sight from the eye it is met, one being the place looked
    /// at; `beyond` is how far past its sides still counts, as a share of them.
    fn met_by(&self, eye: DVec3, sight: DVec3, beyond: f64) -> Option<f64> {
        let [a, b, c] = self.corners;
        let (one, other) = (b - a, c - a);
        let across = sight.cross(other);
        let slant = one.dot(across);
        if slant.abs() <= f64::EPSILON * sight.length() * one.length() * other.length() {
            return None;
        }
        let from = eye - a;
        let along_one = from.dot(across) / slant;
        let turned = from.cross(one);
        let along_other = sight.dot(turned) / slant;
        let is_within = along_one >= -beyond
            && along_other >= -beyond
            && along_one + along_other <= 1.0 + beyond;
        is_within.then(|| other.dot(turned) / slant)
    }
}
