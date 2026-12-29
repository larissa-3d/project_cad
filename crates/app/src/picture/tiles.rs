//! Things of a picture kept by where they are, so that a place is held only
//! against those around it: a crowded picture has hundreds of names, each tried
//! in hundreds of places.

use egui::{Rect, Vec2};

/// How wide a tile is, in pixels: about a name.
const SIDE: f32 = 64.0;

pub(super) struct Tiles<T> {
    across: usize,
    kept: Vec<Vec<T>>,
}

impl<T: Copy> Tiles<T> {
    pub fn over(size: Vec2) -> Self {
        let [across, down] = [size.x, size.y].map(|side| (side / SIDE) as usize + 1);
        Self {
            across,
            kept: vec![Vec::new(); across * down],
        }
    }

    /// Keeps a thing in each tile the rectangle round it touches.
    pub fn keep(&mut self, thing: T, round: Rect) {
        for tile in self.touched(round) {
            self.kept[tile].push(thing);
        }
    }

    /// The things that may be in a rectangle, one wider than a tile maybe twice.
    pub fn around(&self, rect: Rect) -> impl Iterator<Item = T> + '_ {
        self.touched(rect)
            .flat_map(|tile| self.kept[tile].iter().copied())
    }

    fn touched(&self, rect: Rect) -> impl Iterator<Item = usize> + use<T> {
        let (across, down) = (self.across, self.kept.len() / self.across);
        let tile = |at: f32, end: usize| ((at / SIDE).max(0.0) as usize).min(end - 1);
        let columns = tile(rect.min.x, across)..=tile(rect.max.x, across);
        let rows = tile(rect.min.y, down)..=tile(rect.max.y, down);
        rows.flat_map(move |row| columns.clone().map(move |column| row * across + column))
    }
}
