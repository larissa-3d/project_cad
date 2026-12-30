//! What the user selected last with the gestures there are: things measured,
//! edges chosen for a blend, elements taken in a sketch, a row lit in the panel.
//! It is what a model means by `selected`, and outlives the tool it was selected
//! with, until something else is selected or the part changes.
//!
//! An area is lit as a row is, and no command takes one by a name: nothing is
//! selected then.

use larissa_mcp::{Selected, Thing};
use larissa_part::PartDocument;
use larissa_sketch::ToolState;

use super::OpenPart;
use super::part_tree::state::{Points, selection_of};

#[derive(Default)]
pub struct SelectedByHand {
    last: Selected,
    /// Which of the ways to select it was selected by.
    by: usize,
    /// What each way held when it was last looked at.
    held: [Held; 4],
    part: Stamp,
}

/// What one way to select holds: nothing at all once its tool is put down,
/// which is not a tool in hand with nothing taken.
type Held = Option<Selected>;

/// What moves whenever something is done to the part: the number of its next
/// operation, how many there are, and its version, which an undo raises.
type Stamp = (u32, usize, u64);

impl SelectedByHand {
    pub fn last(&self) -> &Selected {
        &self.last
    }

    /// Follows what the hand did since this was last called.
    pub fn follow(part: &mut OpenPart) {
        let (now, stamp) = (held(part), stamp(&part.doc));
        let selected = &mut part.selected;
        if stamp != selected.part {
            selected.part = stamp;
            selected.last = now[selected.by].clone().unwrap_or_default();
        }
        for (way, now) in now.iter().enumerate() {
            if *now == selected.held[way] {
                continue;
            }
            match now {
                Some(Selected::Nothing) if way == selected.by => selected.last = Selected::Nothing,
                Some(Selected::Nothing) | None => {}
                Some(taken) => (selected.last, selected.by) = (taken.clone(), way),
            }
        }
        selected.held = now;
    }
}

fn stamp(part: &PartDocument) -> Stamp {
    let history = &part.history;
    (
        history.next_number(),
        history.operations().len(),
        part.version(),
    )
}

fn held(part: &OpenPart) -> [Held; 4] {
    [
        measured(part),
        chosen_for_a_blend(part),
        taken_in_the_sketch(part),
        lit_in_the_panel(part),
    ]
}

fn measured(part: &OpenPart) -> Held {
    let picked = &part.viewport.part_measure.picked;
    (!picked.is_empty()).then(|| Selected::OfThePart(picked.clone()))
}

fn chosen_for_a_blend(part: &OpenPart) -> Held {
    let edges = part.blend.edges.iter().cloned();
    part.blend.is_active().then(|| {
        let things: Vec<Thing> = edges.map(|edge| Thing::Edge { body: 0, edge }).collect();
        match things.is_empty() {
            true => Selected::Nothing,
            false => Selected::OfThePart(things),
        }
    })
}

fn taken_in_the_sketch(part: &OpenPart) -> Held {
    let sketch = part.editor.active_sketch()?;
    let ToolState::Select(state) = &part.editor.tool_state else {
        return None;
    };
    Some(match state.held.is_empty() {
        true => Selected::Nothing,
        false => Selected::InASketch {
            sketch,
            of: state.held.clone(),
        },
    })
}

/// An area lit takes the place of what was selected before it, though it has no
/// name to give.
fn lit_in_the_panel(part: &OpenPart) -> Held {
    let of = |row: Points| Selected::InASketch {
        sketch: row.sketch(),
        of: selection_of(&part.doc, row).into_iter().collect(),
    };
    Some(part.viewport.lit().map_or(Selected::Nothing, of))
}
