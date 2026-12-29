//! What each pixel of a picture shows of the part, worked out with no GPU: the
//! face there and how far it stands. It tells what is in sight from what the
//! matter hides, and where a name would cover nothing.

use std::collections::HashMap;

use egui::{Pos2, Rect, pos2};
use glam::{DVec2, DVec3};
use larissa_part::PartDocument;

use super::eye::Eye;

/// How far a place may stand from what its pixel shows and be what is seen
/// there, in pixels' worth: an edge between two faces is a hair off both.
const AS_GOOD_AS_THERE: f64 = 3.0;

/// How many times that a thing stands nearer to be in front, and no slope of
/// the faces that meet there.
const IN_FRONT: f64 = 4.0;

/// The least a face reaches from its border on the picture to be seen, in
/// pixels: a thinner one is a line, as a wall seen end on is.
const LEAST_REACH: u16 = 2;

type Face = (usize, Option<usize>);

pub(super) struct Sight<'a> {
    eye: &'a Eye,
    /// The face at each pixel, by its rank in `spots`; `NOTHING` off the part.
    faces: Vec<u32>,
    depths: Vec<f32>,
    ranks: HashMap<Face, u32>,
    /// For each face the pixel furthest from its borders, and how far.
    spots: Vec<(Pos2, u16)>,
    /// How many pixels of matter, and of borders between faces, lie above and
    /// to the left of each pixel.
    matter: Vec<u32>,
    borders: Vec<u32>,
}

const NOTHING: u32 = u32::MAX;

impl<'a> Sight<'a> {
    pub fn of(part: &PartDocument, eye: &'a Eye) -> Self {
        let pixels = eye.width as usize * eye.height as usize;
        let mut sight = Self {
            eye,
            faces: vec![NOTHING; pixels],
            depths: vec![f32::INFINITY; pixels],
            ranks: HashMap::new(),
            spots: Vec::new(),
            matter: Vec::new(),
            borders: Vec::new(),
        };
        let shows = eye.shows();
        for (body, matter) in part.bodies().iter().enumerate() {
            for (face, triangle) in matter.triangles_by_face() {
                let next = sight.ranks.len() as u32;
                let rank = *sight.ranks.entry((body, face)).or_insert(next);
                sight.fill(rank, triangle.map(&shows));
            }
        }
        let reaches = sight.reaches();
        sight.spots = sight.spots_of(&reaches);
        sight.matter = sight.counted(|pixel| sight.faces[pixel] != NOTHING);
        sight.borders = sight.counted(|pixel| reaches[pixel] == 1);
        sight
    }

    /// Lays a triangle over what stands behind it, a row of pixels at a time:
    /// how near it is runs evenly across the picture, which a depth does not.
    fn fill(&mut self, rank: u32, corners: [(Pos2, f64); 3]) {
        let [a, b, c] = corners.map(|(at, _)| DVec2::new(f64::from(at.x), f64::from(at.y)));
        let [near_a, near_b, near_c] = corners.map(|(_, depth)| 1.0 / depth);
        let whole = (b - a).perp_dot(c - a);
        if whole.abs() < 1e-12 {
            return;
        }
        let slope =
            ((c - a).perp() * (near_a - near_b) + (b - a).perp() * (near_c - near_a)) / whole;
        let (width, height) = (self.eye.width as usize, self.eye.height as usize);
        // The pixels whose middle lies between the two.
        let between = |least: f64, most: f64, end: usize| {
            let after = (most - 0.5).floor() + 1.0;
            ((least - 0.5).ceil().max(0.0) as usize)..(after.max(0.0) as usize).min(end)
        };
        for y in between(a.y.min(b.y).min(c.y), a.y.max(b.y).max(c.y), height) {
            let row = y as f64 + 0.5;
            let (mut left, mut right) = (f64::INFINITY, f64::NEG_INFINITY);
            for (from, to) in [(a, b), (b, c), (c, a)] {
                if (from.y <= row) != (to.y <= row) {
                    let x = from.x + (to.x - from.x) * (row - from.y) / (to.y - from.y);
                    left = left.min(x);
                    right = right.max(x);
                }
            }
            for x in between(left, right, width) {
                let near = near_a + slope.dot(DVec2::new(x as f64 + 0.5, row) - a);
                let depth = (1.0 / near) as f32;
                let pixel = y * width + x;
                if depth < self.depths[pixel] {
                    self.depths[pixel] = depth;
                    self.faces[pixel] = rank;
                }
            }
        }
    }

    /// How far each pixel is from the nearest that shows something else, the
    /// frame of the picture included, counted as a king walks.
    fn reaches(&self) -> Vec<u16> {
        let (width, height) = (self.eye.width as usize, self.eye.height as usize);
        let mut reaches = vec![1_u16; width * height];
        let inner = |x: usize, y: usize| x > 0 && y > 0 && x + 1 < width && y + 1 < height;
        let step = |reaches: &mut [u16], pixel: usize, round: [usize; 4], most: u16| {
            let face = self.faces[pixel];
            let nearest = round
                .iter()
                .map(|beside| match self.faces[*beside] == face {
                    true => reaches[*beside],
                    false => 0,
                })
                .min();
            reaches[pixel] = most.min(nearest.unwrap_or(0) + 1);
        };
        for y in 0..height {
            for x in (0..width).filter(|x| inner(*x, y)) {
                let pixel = y * width + x;
                let round = [
                    pixel - 1,
                    pixel - width - 1,
                    pixel - width,
                    pixel - width + 1,
                ];
                step(&mut reaches, pixel, round, u16::MAX);
            }
        }
        for y in (0..height).rev() {
            for x in (0..width).rev().filter(|x| inner(*x, y)) {
                let pixel = y * width + x;
                let round = [
                    pixel + 1,
                    pixel + width + 1,
                    pixel + width,
                    pixel + width - 1,
                ];
                let most = reaches[pixel];
                step(&mut reaches, pixel, round, most);
            }
        }
        reaches
    }

    /// Of the pixels of a face furthest from its borders, the one nearest its
    /// middle.
    fn spots_of(&self, reaches: &[u16]) -> Vec<(Pos2, u16)> {
        let mut middles = vec![(0.0_f64, 0.0_f64, 0.0_f64); self.ranks.len()];
        let mut most = vec![0_u16; self.ranks.len()];
        for (pixel, rank) in self.shown() {
            let at = self.at(pixel);
            let middle = &mut middles[rank];
            middle.0 += f64::from(at.x);
            middle.1 += f64::from(at.y);
            middle.2 += 1.0;
            most[rank] = most[rank].max(reaches[pixel]);
        }
        let mut spots: Vec<(Pos2, u16)> = most.iter().map(|reach| (Pos2::ZERO, *reach)).collect();
        let mut nearest = vec![f32::INFINITY; self.ranks.len()];
        for (pixel, rank) in self
            .shown()
            .filter(|(pixel, rank)| reaches[*pixel] == most[*rank])
        {
            let (x, y, count) = middles[rank];
            let middle = pos2((x / count) as f32, (y / count) as f32);
            let off = self.at(pixel).distance(middle);
            if off < nearest[rank] {
                nearest[rank] = off;
                spots[rank].0 = self.at(pixel);
            }
        }
        spots
    }

    /// The pixels that show the part, each with the rank of its face.
    fn shown(&self) -> impl Iterator<Item = (usize, usize)> {
        let faces = self.faces.iter().enumerate();
        faces
            .filter(|(_, rank)| **rank != NOTHING)
            .map(|(pixel, rank)| (pixel, *rank as usize))
    }

    fn at(&self, pixel: usize) -> Pos2 {
        let width = self.eye.width as usize;
        pos2((pixel % width) as f32 + 0.5, (pixel / width) as f32 + 0.5)
    }

    fn counted(&self, is: impl Fn(usize) -> bool) -> Vec<u32> {
        let (width, height) = (self.eye.width as usize, self.eye.height as usize);
        let mut counts = vec![0; (width + 1) * (height + 1)];
        for y in 0..height {
            let mut row = 0;
            for x in 0..width {
                row += u32::from(is(y * width + x));
                counts[(y + 1) * (width + 1) + x + 1] = counts[y * (width + 1) + x + 1] + row;
            }
        }
        counts
    }

    fn count_in(&self, counts: &[u32], rect: Rect) -> u32 {
        let row = self.eye.width as usize + 1;
        let column = |x: f32| x.clamp(0.0, self.eye.width as f32) as usize;
        let line = |y: f32| y.clamp(0.0, self.eye.height as f32) as usize;
        let (left, right) = (column(rect.min.x), column(rect.max.x.ceil()));
        let (top, bottom) = (line(rect.min.y), line(rect.max.y.ceil()));
        (counts[bottom * row + right] + counts[top * row + left])
            - (counts[top * row + right] + counts[bottom * row + left])
    }

    /// How many pixels of the part a rectangle covers, a share of them all.
    pub fn matter_under(&self, rect: Rect) -> f32 {
        self.count_in(&self.matter, rect) as f32 / rect.area().max(1.0)
    }

    /// How many pixels of the borders of its faces a rectangle covers.
    pub fn borders_under(&self, rect: Rect) -> u32 {
        self.count_in(&self.borders, rect)
    }

    /// The pixel well inside what is seen of a face, or nothing when it is
    /// hidden or seen end on.
    pub fn spot_on(&self, body: usize, face: usize) -> Option<Pos2> {
        let rank = *self.ranks.get(&(body, Some(face)))?;
        let (at, reach) = self.spots[rank as usize];
        (reach >= LEAST_REACH).then_some(at)
    }

    /// Whether what is seen where a place shows is that place, and not the
    /// ground beside matter further on. Something well in front within a pixel
    /// or two hides it as well: two edges one behind the other would be drawn
    /// as one line, and named as two.
    pub fn sees(&self, (at, depth): (Pos2, f64)) -> bool {
        let off = AS_GOOD_AS_THERE * self.eye.a_pixel_at(depth);
        self.round(at, 1).any(|found| (found - depth).abs() <= off)
            && !self
                .round(at, 2)
                .any(|found| found < depth - IN_FRONT * off)
    }

    /// How far what shows in each pixel round a place stands.
    fn round(&self, at: Pos2, reach: i64) -> impl Iterator<Item = f64> {
        let (width, height) = (i64::from(self.eye.width), i64::from(self.eye.height));
        let (x, y) = (at.x.floor() as i64, at.y.floor() as i64);
        (y - reach..=y + reach)
            .flat_map(move |y| (x - reach..=x + reach).map(move |x| (x, y)))
            .filter(move |(x, y)| (0..width).contains(x) && (0..height).contains(y))
            .map(move |(x, y)| f64::from(self.depths[(y * width + x) as usize]))
    }

    /// Where the places of a line show, one every few pixels.
    pub fn along(&self, points: &[DVec3]) -> Vec<(Pos2, f64)> {
        const APART: f32 = 2.0;
        let shows = self.eye.shows();
        let mut places = Vec::new();
        for pair in points.windows(2) {
            let ends = [shows(pair[0]).0, shows(pair[1]).0];
            let steps = (ends[0].distance(ends[1]) / APART).ceil().max(1.0) as usize;
            let steps = steps.min(self.eye.width as usize);
            places.extend(
                (0..steps).map(|step| shows(pair[0].lerp(pair[1], step as f64 / steps as f64))),
            );
        }
        places.extend(points.last().map(|end| shows(*end)));
        places
    }
}
