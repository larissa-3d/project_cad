//! What a part does when a selection is erased from a drawing: a mirrored
//! twin goes with its original, and the erase notes the twins it took along.

use larissa_sketch::{Constraint, DimensionTarget, Element, Selection};

use crate::history::{CutChange, Operation};
use crate::outcome::Outcome;
use crate::state::PartState;

/// The one step that erases a selection, or nothing when it holds nothing. A
/// fillet or a chamfer in it is taken off, its corner sharp again.
pub fn erasure_of(sketch: usize, selection: &[Selection]) -> Option<Operation> {
    let mut elements = Vec::new();
    let mut dimensions = Vec::new();
    let mut constraints = Vec::new();
    let mut cuts = Vec::new();
    for held in selection {
        match held {
            Selection::Element(element) => elements.push(*element),
            Selection::Dimension(target) => dimensions.push(*target),
            Selection::Rule(constraint) => constraints.push(*constraint),
            Selection::Cut(cut) => cuts.push(*cut),
        }
    }
    // The cuts first: erasing a side would take its cut away with it, and the
    // step would then break on a cut no longer there to take off.
    let mut done = Vec::new();
    if !cuts.is_empty() {
        done.push(Operation::CutChange(CutChange::TakeOff { sketch, cuts }));
    }
    if !elements.is_empty() || !dimensions.is_empty() || !constraints.is_empty() {
        done.push(Operation::EraseMany {
            sketch,
            elements,
            dimensions,
            constraints,
        });
    }
    match done.len() {
        0 | 1 => done.pop(),
        _ => Some(Operation::Gesture(done)),
    }
}

impl PartState {
    pub(crate) fn erase_many(
        &mut self,
        sketch: usize,
        elements: &[Element],
        dimensions: &[DimensionTarget],
        constraints: &[Constraint],
    ) -> Option<Outcome> {
        let scale = self.scale();
        let sketch = self.sketches.get_mut(sketch)?;
        let mut twins: Vec<Element> = Vec::new();
        for twin in elements.iter().flat_map(|e| sketch.twins_of(*e)) {
            if !elements.contains(&twin) && !twins.contains(&twin) {
                twins.push(twin);
            }
        }
        for rule in constraints {
            sketch.erase_constraint(*rule);
        }
        for target in dimensions {
            sketch.erase_dimension(*target);
        }
        for element in elements.iter().chain(&twins) {
            sketch.erase(*element);
        }
        // What is left may have room to move again, so it settles into
        // whatever the remaining values still ask of it.
        sketch.resolve(scale);
        if !twins.is_empty() {
            self.twins_erased.insert(self.replaying, twins);
        }
        None
    }
}
