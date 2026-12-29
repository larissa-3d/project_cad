//! What the user had selected when a command came, which it means for as long as
//! it waits or is done again, whatever is selected since.

use larissa_mcp::Selected;
use larissa_part::PartDocument;

use crate::screens::OpenPart;

pub(super) struct SelectedAsItCame {
    selected: Selected,
    /// The part it was selected in; none is kept for nothing.
    of: Option<Box<PartDocument>>,
}

impl SelectedAsItCame {
    pub fn on(part: &OpenPart) -> Self {
        let selected = part.selected.last().clone();
        Self {
            of: (selected != Selected::Nothing).then(|| Box::new(part.doc.clone())),
            selected,
        }
    }

    pub fn in_the_part_as_it_is(&self, now: &PartDocument) -> Selected {
        match &self.of {
            Some(then) => self.selected.clone().as_of(then, now),
            None => Selected::Nothing,
        }
    }
}
