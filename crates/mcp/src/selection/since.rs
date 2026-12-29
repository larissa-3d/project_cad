//! What was selected when a command arrived, found again in the part the
//! command is carried out on, which the user may have changed meanwhile.
//!
//! A face, an edge or a thing drawn is known by numbers that the part counts
//! again after an undo: another drawn or raised in its place would have them.
//! What was selected still goes by them when all that gave them is still there,
//! with nothing slipped in between.

use larissa_part::{Operation, PartDocument};

use super::Selected;
use crate::pictures::Thing;

/// What gives its numbers to a thing selected.
enum Numbered {
    /// The drawing of that sketch.
    Drawing(usize),
    /// The matter, raised from these sketches.
    Matter(Vec<usize>),
}

impl Selected {
    /// The same things in `now`, selected in `then`, or [`Selected::Gone`].
    pub fn as_of(self, then: &PartDocument, now: &PartDocument) -> Self {
        let stands = match &self {
            Self::Nothing | Self::Gone => true,
            Self::InASketch { sketch, .. } => Numbered::Drawing(*sketch).stands(then, now),
            Self::OfThePart(things) => things.iter().all(|thing| {
                let numbered = match thing {
                    Thing::Dimension { sketch, .. } => Numbered::Drawing(*sketch),
                    Thing::Face { .. } | Thing::Edge { .. } | Thing::Corner { .. } => {
                        Numbered::matter_of(then)
                    }
                };
                numbered.stands(then, now)
            }),
        };
        match stands {
            true => self,
            false => Self::Gone,
        }
    }
}

impl Numbered {
    fn matter_of(part: &PartDocument) -> Self {
        let raised = part.history.replay_order().into_iter();
        Self::Matter(raised.filter_map(|(_, done)| raised_from(done)).collect())
    }

    fn stands(&self, then: &PartDocument, now: &PartDocument) -> bool {
        let is_the_same_sketch = match self {
            Self::Drawing(sketch) => then.sketch_number(*sketch) == now.sketch_number(*sketch),
            Self::Matter(_) => true,
        };
        is_the_same_sketch && self.given_by(now).starts_with(&self.given_by(then))
    }

    /// The operations that give the numbers, in the order they do.
    fn given_by<'a>(&self, part: &'a PartDocument) -> Vec<(u32, &'a Operation)> {
        let mut given = part.history.replay_order();
        given.retain(|(_, done)| match self {
            Self::Drawing(sketch) => done.edits() == Some(*sketch),
            Self::Matter(sketches) => match done.edits() {
                Some(sketch) => sketches.contains(&sketch),
                None => {
                    raised_from(done).is_some()
                        || matches!(done, Operation::Blend { .. } | Operation::Import(_))
                }
            },
        });
        given
    }
}

fn raised_from(done: &Operation) -> Option<usize> {
    match done {
        Operation::Extrude { sketch, .. } | Operation::Revolve { sketch, .. } => Some(*sketch),
        _ => None,
    }
}
