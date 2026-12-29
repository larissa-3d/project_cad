use larissa_part::Formula;
use larissa_sketch::{Element, PointId, Sketch, ToolState};

use super::{CopyPanel, CopySlot, CopyTarget, Rotation};
use crate::screens::sketch::{SketchEditor, Tool};

impl Rotation {
    /// The direction and the angle a step written down was typed as: what
    /// [`Rotation::step_written`] does, undone — a clockwise step is the
    /// negative of what the field holds.
    pub(crate) fn read_back(written: Formula) -> (Self, Formula) {
        match written {
            Formula::Negative(inside) => (Self::Clockwise, *inside),
            Formula::Number(number) if number < 0.0 => (Self::Clockwise, Formula::Number(-number)),
            other => (Self::CounterClockwise, other),
        }
    }
}

impl SketchEditor {
    /// Opens the panel of the circular pattern on a pattern laid already:
    /// the originals, the centre and the direction named, the values left to
    /// the caller to put in the fields.
    pub(crate) fn open_pattern_panel(
        &mut self,
        number: u32,
        elements: Vec<Element>,
        centre: PointId,
        rotation: Rotation,
        sketch: &Sketch,
    ) {
        self.tool = Tool::CircularPattern;
        self.reset_pending();
        self.tool_state = ToolState::Copying;
        let brought_in = elements
            .iter()
            .flat_map(|held| sketch.ends_brought_by(*held))
            .filter(|end| elements.contains(&Element::Point(*end)))
            .collect();
        let mut panel = CopyPanel::opened(Tool::CircularPattern, elements);
        panel.brought_in = brought_in;
        panel.target = Some(CopyTarget::Centre(centre));
        panel.rotation = rotation;
        panel.reopens = Some(number);
        if !panel.elements.is_empty() {
            panel.active = CopySlot::Value(0);
        }
        self.copy_panel = Some(panel);
    }
}
