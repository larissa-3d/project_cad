//! Where the names go on a picture of the part: each beside the thing it is
//! of, only where that thing is seen, covering no other name.

use egui::{Pos2, Rect, Vec2, pos2};
use larissa_mcp::Named;
use larissa_part::PartDocument;

pub use super::eye::Eye;
use super::room::Room;
use super::things::{Shows, Things};

/// A name, `rect` being where it is written and `tip` the pixel its line goes
/// to.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub name: String,
    pub rect: Rect,
    pub tip: Pos2,
}

/// What became of the names asked, each once and in the order asked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Placed {
    pub labels: Vec<Label>,
    pub hidden: Vec<String>,
    pub left_off: Vec<String>,
    /// Of what the part has nothing to draw for, or that lies off the picture.
    pub not_drawn: Vec<String>,
}

/// `measured` is the room a name takes, in pixels, its margins included.
pub fn place(
    part: &PartDocument,
    eye: &Eye,
    names: &[Named],
    measured: &dyn Fn(&str) -> Vec2,
) -> Placed {
    place_on(&Things::of(part, eye), names, measured)
}

/// The same, of a part whose things were looked for already.
pub(super) fn place_on(
    things: &Things<'_>,
    names: &[Named],
    measured: &dyn Fn(&str) -> Vec2,
) -> Placed {
    let shown: Vec<Shows> = names
        .iter()
        .map(|named| things.shows(&named.thing))
        .collect();
    let tips = shown.iter().filter_map(Shows::tip).collect();
    let mut room = Room::of(&things.sight, things.eye, tips);

    // A name that fits on its own face, or where a value is written, is read
    // at once: those have their place before any that needs a line.
    let mut laid: Vec<Option<(Rect, Pos2)>> = vec![None; names.len()];
    for (rank, shows) in shown.iter().enumerate() {
        let size = measured(&names[rank].name);
        laid[rank] = match shows {
            Shows::Over(spot) => room.on_the_face(*spot, size),
            Shows::Written(at, _) => room.right_there(*at, size),
            _ => None,
        };
    }
    for (rank, shows) in shown.iter().enumerate() {
        let tips: &[Pos2] = match shows {
            _ if laid[rank].is_some() => continue,
            Shows::Hidden | Shows::NotDrawn => continue,
            Shows::Over(tip) => std::slice::from_ref(tip),
            Shows::At(tips) | Shows::Written(_, tips) => tips,
        };
        laid[rank] = room.beside(tips, measured(&names[rank].name));
    }

    let mut placed = Placed::default();
    for ((named, shows), laid) in names.iter().zip(&shown).zip(laid) {
        let name = named.name.clone();
        match (shows, laid) {
            (Shows::Hidden, _) => placed.hidden.push(name),
            (Shows::NotDrawn, _) => placed.not_drawn.push(name),
            (_, Some((rect, tip))) => placed.labels.push(Label { name, rect, tip }),
            (_, None) => placed.left_off.push(name),
        }
    }
    placed
}

/// The pixel of a rectangle nearest a place: where its line starts.
pub(super) fn nearest_of(rect: Rect, to: Pos2) -> Pos2 {
    pos2(
        to.x.clamp(rect.min.x, rect.max.x),
        to.y.clamp(rect.min.y, rect.max.y),
    )
}

/// The place of a line nearest another.
pub(super) fn nearest_on([from, to]: [Pos2; 2], place: Pos2) -> Pos2 {
    let along = to - from;
    let share = (place - from).dot(along) / along.length_sq().max(f32::EPSILON);
    from + along * share.clamp(0.0, 1.0)
}
