//! The part's variables, made, changed, renamed and deleted as the panel does.

use larissa_part::{PartDocument, Refused, VariableChange, VariableId};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::Carried;
use crate::attempt::Attempt;
use crate::ceilings;
use crate::held;
use crate::measures::Size;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::variable_words::{all_used_by, broken, name_of};
use crate::workplace::Workplace;

/// Makes a variable, or writes an existing one again, in one step. A size written as a formula over it ("width / 2" in set_dimension, a radius, a count) follows it. A name the part does not have makes a variable and is made; one it has changes it and makes nothing. Answers the `variable` and its `value`. Refused when the new value would break a size, or make a loop.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetVariable {
    /// A letter or _, then letters, digits and _.
    name: String,
    /// A number, or a formula over the variables the part has ("width / 2").
    value: Size,
}

/// Renames a variable, in one step. What is written from it reads with the new name afterwards. Answers the `variable`, by its new name.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenameVariable {
    /// The variable, as describe_variables lists it.
    name: String,
    /// A letter or _, then letters, digits and _, that no other variable has.
    new_name: String,
}

/// Deletes a variable nothing is written from, in one step. Refused while something is, and the sentence names each use: change those first. Answers the `variable` gone.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeleteVariable {
    /// The variable, as describe_variables lists it.
    name: String,
}

impl Carried for SetVariable {
    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.change(|attempt| {
            let document = attempt.document();
            let (formula, value) = self.value.read(document)?;
            let (change, made) = match document.variables().named(&self.name) {
                Some(variable) => {
                    let found = document.variables().get(variable);
                    if found.is_some_and(|found| *found.formula() == formula) {
                        return Err(Refusal::VariableAlreadySo(self.name));
                    }
                    let name = self.name.clone();
                    let edited = VariableChange::Edited {
                        variable,
                        name,
                        formula,
                    };
                    (edited, Vec::new())
                }
                None => {
                    let name = self.name.clone();
                    (
                        VariableChange::Added { name, formula },
                        vec![self.name.clone()],
                    )
                }
            };
            changed(attempt, change, &self.name)?;
            Ok(Report {
                made,
                answer: Some(json!({"variable": self.name, "value": value})),
                ..Report::default()
            })
        })
    }
}

impl Carried for RenameVariable {
    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.change(|attempt| {
            let (variable, formula) = standing(attempt.document(), &self.name)?;
            if self.new_name == self.name {
                return Err(Refusal::VariableAlreadySo(self.name));
            }
            let change = VariableChange::Edited {
                variable,
                name: self.new_name.clone(),
                formula,
            };
            changed(attempt, change, &self.new_name)?;
            Ok(Report::answering(json!({"variable": self.new_name})))
        })
    }
}

impl Carried for DeleteVariable {
    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.change(|attempt| {
            let (variable, _) = standing(attempt.document(), &self.name)?;
            changed(attempt, VariableChange::Erased { variable }, &self.name)?;
            Ok(Report::answering(json!({"variable": self.name})))
        })
    }
}

/// The variable of that name and what it is written from.
fn standing(
    document: &PartDocument,
    name: &str,
) -> Result<(VariableId, larissa_part::Formula), Refusal> {
    let variables = document.variables();
    variables
        .named(name)
        .and_then(|variable| Some((variable, variables.get(variable)?.formula().clone())))
        .ok_or_else(|| Refusal::NoSuchVariable(name.to_string()))
}

/// Asks the part for the change; `name` is what a refusal calls the variable.
fn changed(attempt: &mut Attempt<'_>, change: VariableChange, name: &str) -> Result<(), Refusal> {
    let named = match &change {
        VariableChange::Added { name, .. } | VariableChange::Edited { name, .. } => name.clone(),
        VariableChange::Erased { .. } => name.to_string(),
    };
    if !matches!(change, VariableChange::Added { .. }) {
        attempt.leaves_alone(|| format!("variable {name}"))?;
    }
    ceilings::once_changed(attempt.document(), &change)?;
    attempt
        .change_variable(change)
        .map_err(|refused| refusal(attempt.document(), name, named, refused))
}

fn refusal(document: &PartDocument, name: &str, named: String, refused: Refused) -> Refusal {
    let list = |words: Vec<String>| words.join(", ");
    match refused {
        Refused::Name(why) => Refusal::BadName {
            name: named,
            why: why.into(),
        },
        Refused::Loop(round) => Refusal::VariableLoop(list(
            round
                .into_iter()
                .map(|variable| name_of(document, variable))
                .collect(),
        )),
        Refused::InUse(uses) => Refusal::VariableInUse {
            name: name.to_string(),
            uses: list(all_used_by(document, uses)),
        },
        Refused::Breaks(sizes) => Refusal::WouldBreak(list(
            sizes
                .into_iter()
                .map(|size| broken(document, size))
                .collect(),
        )),
        Refused::Gone => Refusal::NoSuchVariable(name.to_string()),
        Refused::Reference => Refusal::ReferencePart,
        Refused::Held(held_off) => held::by_another(document, held_off.by),
    }
}
