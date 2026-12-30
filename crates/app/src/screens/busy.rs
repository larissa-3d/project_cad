//! What the user is in the middle of, which a model's command waits for the end
//! of: it would be lost, or land on a part that is no longer the one it was
//! begun on.
//!
//! Measuring, a row lit and a sketch open with nothing begun are none of it.

use larissa_mcp::Busy;
use larissa_sketch::{DimensionPicks, ToolState};

use super::OpenPart;
use super::sketch::SketchEditor;

/// The widest of what is under way: a value typed in a panel is « in a panel ».
/// `is_typing` is whether a field of the window has the keyboard.
pub fn busy(part: &OpenPart, is_typing: bool) -> Option<Busy> {
    let OpenPart {
        viewport, editor, ..
    } = part;
    let ways = [
        (reopens_a_step(part), Busy::ReopeningAStep),
        (is_in_a_panel(part), Busy::InAPanel),
        (
            viewport.a_handle_is_held() || drags_in_the_sketch(editor),
            Busy::Dragging,
        ),
        (is_half_drawn(&editor.tool_state), Busy::Drawing),
        (is_typing || editor.editing.is_some(), Busy::TypingAValue),
        (!viewport.is_read_whole(), Busy::AtAnEarlierStep),
    ];
    ways.into_iter()
        .find_map(|(is_so, busy)| is_so.then_some(busy))
}

fn reopens_a_step(part: &OpenPart) -> bool {
    let copying = part.editor.copy_panel();
    part.extrusion.reopened.is_some()
        || part.blend.reopened.is_some()
        || copying.is_some_and(|panel| panel.reopens().is_some())
}

/// The view of a section is no panel to wait for until it changes one kept; a
/// question asked before something is deleted, or a model interrupted or what it
/// did taken back, is.
fn is_in_a_panel(part: &OpenPart) -> bool {
    let section = part.viewport.section();
    part.extrusion.is_active()
        || part.blend.is_active()
        || part.editor.copy_panel().is_some()
        || section.is_some_and(|section| section.editing.is_some())
        || part.ribbon.section_delete_confirm.is_some()
        || part.ribbon.interruption.is_some()
        || part.ribbon.rested_on.is_some()
}

fn drags_in_the_sketch(editor: &SketchEditor) -> bool {
    match &editor.tool_state {
        ToolState::Select(state) => !state.grabbed_nothing() || state.band.is_some(),
        _ => false,
    }
}

/// Whether the tool in hand was given something it has not laid yet.
fn is_half_drawn(tool: &ToolState) -> bool {
    match tool {
        ToolState::None | ToolState::Select(_) | ToolState::Measure { .. } | ToolState::Copying => {
            false
        }
        ToolState::Line { .. } | ToolState::SymmetricLine { .. } | ToolState::Rectangle { .. } => {
            true
        }
        ToolState::Circle { points, segments } => !points.is_empty() || !segments.is_empty(),
        ToolState::Arc { places, .. } | ToolState::Ellipse { places, .. } => !places.is_empty(),
        ToolState::Dimension { placing, picks } => {
            placing.is_some() || *picks != DimensionPicks::default()
        }
        ToolState::Corner { taken, half } => !taken.is_empty() || half.is_some(),
        ToolState::Constrain { picks } => !picks.is_empty(),
    }
}
