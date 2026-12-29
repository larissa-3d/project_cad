//! The room there is for names: each is laid where it covers no other, runs no
//! line across another's, and hides as little of the part as it can.

use egui::{Pos2, Rect, Vec2, vec2};

use super::eye::Eye;
use super::labels::{nearest_of, nearest_on};
use super::sight::Sight;
use super::tiles::Tiles;

/// About how wide a name is, in pixels.
const A_NAME: f32 = 64.0;

/// The room left between two names, and between a name and the frame.
const BETWEEN: f32 = 3.0;

/// How far from what it is of a name may be written, in pixels: further, the
/// line is no longer followed.
const DISTANCES: [f32; 12] = [
    12.0, 22.0, 36.0, 54.0, 76.0, 102.0, 132.0, 166.0, 204.0, 246.0, 292.0, 342.0,
];

/// How many ways round it is tried.
const WAYS: usize = 24;

/// What a name costs besides its distance, in pixels further it is worth going
/// to do without: standing over the part, over each pixel of a border of its
/// faces, over the tip of another's line, and running a line by one.
const OVER_MATTER: f32 = 45.0;
const OVER_A_BORDER: f32 = 1.2;
const OVER_A_TIP: f32 = 60.0;
const BY_A_TIP: f32 = 30.0;

pub(super) struct Room<'a> {
    sight: &'a Sight,
    whole: Rect,
    tips: Tiles<Pos2>,
    taken: Tiles<Rect>,
    lines: Tiles<[Pos2; 2]>,
}

impl<'a> Room<'a> {
    /// `tips` are the places lines may go to, which names leave clear.
    pub fn of(sight: &'a Sight, eye: &Eye, tips: Vec<Pos2>) -> Self {
        let whole = Rect::from_min_size(Pos2::ZERO, vec2(eye.width as f32, eye.height as f32));
        let mut room = Self {
            sight,
            whole: whole.shrink(BETWEEN),
            tips: Tiles::over(whole.size(), A_NAME),
            taken: Tiles::over(whole.size(), A_NAME),
            lines: Tiles::over(whole.size(), A_NAME),
        };
        for tip in tips {
            room.tips.keep(tip, Rect::from_pos(tip));
        }
        room
    }

    /// On the face itself, when it is plain and wide enough there.
    pub fn on_the_face(&mut self, spot: Pos2, size: Vec2) -> Option<(Rect, Pos2)> {
        let rect = Rect::from_center_size(spot, size);
        let is_plain = self.sight.borders_under(rect.expand(BETWEEN)) == 0;
        (is_plain && self.is_free(rect)).then(|| self.take(rect, spot))
    }

    /// Centred on where a value is written.
    pub fn right_there(&mut self, at: Pos2, size: Vec2) -> Option<(Rect, Pos2)> {
        let rect = Rect::from_center_size(at, size);
        self.is_free(rect).then(|| self.take(rect, at))
    }

    /// Beside one of the places a line may go to, the cheapest there is.
    pub fn beside(&mut self, tips: &[Pos2], size: Vec2) -> Option<(Rect, Pos2)> {
        let mut best: Option<(f32, Rect, Pos2)> = None;
        for distance in DISTANCES {
            if best.is_some_and(|(cost, ..)| cost <= distance) {
                break;
            }
            for tip in tips {
                for way in 0..WAYS {
                    let way = Vec2::angled(way as f32 / WAYS as f32 * std::f32::consts::TAU);
                    let out = (way.abs() * size * 0.5).length() + distance;
                    let rect = Rect::from_center_size(*tip + way * out, size);
                    if !self.is_free(rect) {
                        continue;
                    }
                    let line = [*tip, nearest_of(rect, *tip)];
                    let least = best.map_or(f32::INFINITY, |(least, ..)| least);
                    let cost = line[0].distance(line[1]) + self.hides(rect);
                    if cost >= least || !self.is_clear(line) {
                        continue;
                    }
                    let cost = cost + self.muddles(rect, line);
                    if cost < least {
                        best = Some((cost, rect, *tip));
                    }
                }
            }
        }
        best.map(|(_, rect, tip)| self.take(rect, tip))
    }

    fn take(&mut self, rect: Rect, tip: Pos2) -> (Rect, Pos2) {
        self.taken.keep(rect, rect);
        if !rect.contains(tip) {
            let end = nearest_of(rect, tip);
            self.lines.keep([tip, end], Rect::from_two_pos(tip, end));
        }
        (rect, tip)
    }

    /// Whether a name may stand there: on the picture, off every other name and
    /// off their lines.
    fn is_free(&self, rect: Rect) -> bool {
        let wide = rect.expand(BETWEEN);
        self.whole.contains_rect(rect)
            && !(self.taken.around(wide)).any(|taken| taken.intersects(wide))
            && !(self.lines.around(wide)).any(|line| runs_through(line, wide))
    }

    /// Whether a line may run there, across no other and under no name.
    fn is_clear(&self, line: [Pos2; 2]) -> bool {
        let round = Rect::from_two_pos(line[0], line[1]);
        !(self.lines.around(round)).any(|other| cross(other, line))
            && !(self.taken.around(round)).any(|taken| runs_through(line, taken))
    }

    /// What a name costs by what it hides of the part.
    fn hides(&self, rect: Rect) -> f32 {
        OVER_MATTER * self.sight.matter_under(rect)
            + OVER_A_BORDER * self.sight.borders_under(rect) as f32
    }

    /// What it costs by the other tips it, or its line, comes near.
    fn muddles(&self, rect: Rect, line: [Pos2; 2]) -> f32 {
        const NEAR: f32 = 5.0;
        let wide = rect.expand(NEAR);
        let round = wide.union(Rect::from_two_pos(line[0], line[1]).expand(NEAR));
        let others = self.tips.around(round).filter(|tip| *tip != line[0]);
        others
            .map(|tip| match wide.contains(tip) {
                true => OVER_A_TIP,
                false if nearest_on(line, tip).distance(tip) < NEAR => BY_A_TIP,
                false => 0.0,
            })
            .sum()
    }
}

fn cross([a, b]: [Pos2; 2], [c, d]: [Pos2; 2]) -> bool {
    let side = |from: Pos2, to: Pos2, of: Pos2| {
        let (along, out) = (to - from, of - from);
        along.x * out.y - along.y * out.x
    };
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

fn runs_through(line: [Pos2; 2], rect: Rect) -> bool {
    let [left, right] = [rect.left_top(), rect.right_top()];
    let [under_left, under_right] = [rect.left_bottom(), rect.right_bottom()];
    line.iter().any(|end| rect.contains(*end))
        || cross(line, [left, under_right])
        || cross(line, [right, under_left])
}
