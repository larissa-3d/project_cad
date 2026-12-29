//! What a rule asked for on a drawing is recorded as, by hand or by command.

use larissa_sketch::{Rule, RuleIntent, RulePick, Sketch, rule_intent};

use crate::history::Operation;

/// Why a rule asked for lays nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoRule {
    /// The rule does not speak of these things.
    NotOfThese,
    /// The drawing already carries it: recording the step again would fill the
    /// history with entries that change nothing.
    AlreadyThere,
}

/// The step that lays `rule` on what was picked, in the order it was picked.
pub fn rule_asked(
    sketch: &Sketch,
    index: usize,
    rule: Rule,
    picks: &[RulePick],
) -> Result<Operation, NoRule> {
    match rule_intent(rule, picks, sketch).ok_or(NoRule::NotOfThese)? {
        RuleIntent::Constrain(constraint) if sketch.carries(constraint) => {
            Err(NoRule::AlreadyThere)
        }
        RuleIntent::Constrain(constraint) => Ok(Operation::Constrain {
            sketch: index,
            constraint,
        }),
        RuleIntent::Merge { kept, dropped } => Ok(Operation::MergePoints {
            sketch: index,
            kept,
            dropped,
        }),
    }
}
