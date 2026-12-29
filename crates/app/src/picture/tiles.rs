//! Things of a picture kept by where they are, so that a place is held only
//! against those around it: a crowded picture has hundreds of names, each tried
//! in hundreds of places.

use egui::{Rect, Vec2};

pub(super) struct Tiles<T> {
    side: f32,
    across: usize,
    kept: Vec<Vec<T>>,
}

impl<T: Copy> Tiles<T> {
    /// `side` is how wide a tile is, in pixels: about one of the things kept.
    pub fn over(size: Vec2, side: f32) -> Self {
        let [across, down] = [size.x, size.y].map(|whole| (whole / side) as usize + 1);
        Self {
            side,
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
        let side = self.side;
        let tile = |at: f32, end: usize| ((at / side).max(0.0) as usize).min(end - 1);
        let columns = tile(rect.min.x, across)..=tile(rect.max.x, across);
        let rows = tile(rect.min.y, down)..=tile(rect.max.y, down);
        rows.flat_map(move |row| columns.clone().map(move |column| row * across + column))
    }
}
