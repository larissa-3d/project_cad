//! The elements of the tree wearing a badge, and what each badge is pinned on.

use larissa_part::PartDocument;
use larissa_part::history::StepKind;

use super::PartTree;
use crate::wording::part_tree::Problem;

/// What a badge of the tree is pinned on: a sketch by its place among the
/// part's drawings, a volume by its step in the design, a kept section by its
/// id. A chamfer or a fillet, which has no row, by its step too; and the
/// body of a part read from a mesh file, which has no row either.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum About {
    Sketch(usize),
    Volume { step: usize },
    Section(usize),
    Blend { step: usize },
    Body,
}

impl About {
    /// The step opened by the operation of that number; nothing for one that
    /// stands neither in the tree nor on an edge.
    pub fn step(document: &PartDocument, number: u32) -> Option<Self> {
        let step = document.history.position_of(number)?;
        let kind = StepKind::opened_by(document.history.operations().get(step)?)?;
        let ranked = |step_of: fn(&PartDocument, usize) -> Option<u32>| {
            let mut numbers = (0..).map_while(|rank| step_of(document, rank));
            numbers.position(|found| found == number)
        };
        match kind {
            StepKind::Sketch => ranked(PartDocument::step_of_sketch).map(Self::Sketch),
            StepKind::Section => ranked(PartDocument::step_of_section).map(Self::Section),
            StepKind::Blend => Some(Self::Blend { step }),
            StepKind::Extrusion | StepKind::Revolution => Some(Self::Volume { step }),
            StepKind::Import => None,
        }
    }
}

/// An element wearing a badge: what it is, named as the tree names it, and
/// the gravest of its problems.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flagged<'a> {
    pub about: About,
    pub name: &'a str,
    pub problem: Problem,
    /// What the user is told of a step built unstably, when it was.
    pub unstable: Option<&'a str>,
}

impl PartTree {
    /// Every element that wears a badge, in the order the panel shows them.
    pub fn problems(&self) -> impl Iterator<Item = Flagged<'_>> {
        let sketches = self.sketches.iter().filter_map(|drawn| {
            Some(Flagged {
                about: About::Sketch(drawn.sketch),
                name: &drawn.name,
                problem: drawn.badge?,
                unstable: None,
            })
        });
        let bodies = self.bodies.iter().filter_map(|body| {
            Some(Flagged {
                about: About::Volume { step: body.step },
                name: &body.name,
                problem: body.badge?,
                unstable: body.unstable.as_deref(),
            })
        });
        let sections = self.sections.iter().filter_map(|kept| {
            Some(Flagged {
                about: About::Section(kept.id),
                name: &kept.name,
                problem: kept.badge?,
                unstable: None,
            })
        });
        sketches.chain(bodies).chain(sections)
    }
}
