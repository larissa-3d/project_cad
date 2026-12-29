//! What a model is told of the variables: what uses one, what a change would
//! break, and why a name does not do, in the words the commands share.

use larissa_part::{Broken, NameProblem, PartDocument, Use, VariableId};

use crate::names;
use crate::steps;

/// Why a variable may not go by a name, as a model reads it.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
pub enum NameWhy {
    #[error("it is empty")]
    Empty,
    #[error("it opens on a digit: a name opens on a letter or _")]
    OpensOnADigit,
    #[error("'{0}' is no letter, digit or _: a name is made of those")]
    NotAllowed(char),
    #[error("another variable has it, it is taken: pick another name")]
    Taken,
}

impl From<NameProblem> for NameWhy {
    fn from(problem: NameProblem) -> Self {
        match problem {
            NameProblem::Empty => Self::Empty,
            NameProblem::OpensOnADigit => Self::OpensOnADigit,
            NameProblem::NotAllowed(character) => Self::NotAllowed(character),
            NameProblem::Taken => Self::Taken,
        }
    }
}

/// The name a variable goes by now.
pub(crate) fn name_of(document: &PartDocument, variable: VariableId) -> String {
    document
        .variables()
        .get(variable)
        .map(|found| found.name().to_string())
        .unwrap_or_default()
}

pub(crate) const DIMENSION: &str = "dimension";

fn sketch_words(document: &PartDocument, sketch: usize) -> String {
    format!("sketch {}", names::sketch_number(document, sketch))
}

fn dimension_of(document: &PartDocument, sketch: usize, rank: Option<usize>) -> String {
    let sketch = sketch_words(document, sketch);
    match rank {
        Some(rank) => format!("{} of {sketch}", names::of_dimension(rank)),
        None => format!("{DIMENSION} of {sketch}"),
    }
}

fn step_words(document: &PartDocument, number: u32) -> String {
    format!("step {}", steps::of(document, number))
}

fn rank_of(
    document: &PartDocument,
    sketch: usize,
    target: larissa_sketch::DimensionTarget,
) -> Option<usize> {
    document
        .sketches()
        .get(sketch)?
        .dimensions()
        .iter()
        .position(|dimension| dimension.target == target)
}

/// Everything written from a variable, each once: a pattern changed since it
/// was laid is written from it twice, in one step.
pub(crate) fn all_used_by(document: &PartDocument, uses: Vec<Use>) -> Vec<String> {
    let mut said: Vec<String> = Vec::with_capacity(uses.len());
    for used in uses {
        let words = used_by(document, used);
        if !said.contains(&words) {
            said.push(words);
        }
    }
    said
}

fn used_by(document: &PartDocument, used: Use) -> String {
    match used {
        Use::Variable(variable) => format!("variable {}", name_of(document, variable)),
        Use::Dimension { sketch, target } => {
            dimension_of(document, sketch, rank_of(document, sketch, target))
        }
        Use::Operation(number) => step_words(document, number),
    }
}

/// A size that would no longer hold.
pub(crate) fn broken(document: &PartDocument, size: Broken) -> String {
    match size {
        Broken::Dimension { sketch, target } => {
            dimension_of(document, sketch, rank_of(document, sketch, target))
        }
        Broken::Operation(number) => step_words(document, number),
        Broken::Variable(variable) => format!("variable {}", name_of(document, variable)),
        Broken::Renumbered {
            changed,
            followed_by,
        } => format!(
            "{} and {}",
            step_words(document, changed),
            step_words(document, followed_by)
        ),
        Broken::Adrift(sketch) => sketch_words(document, sketch),
    }
}
