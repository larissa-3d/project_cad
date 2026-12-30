//! What the user took out of the model's work, done again by the model as the part
//! stands after a step of an order: it is known, and nothing else is taken for it.
//! What is the same is said by the things noted as each operation was recorded,
//! which the part under test never says.

use std::collections::BTreeSet;

use larissa_part::{Operation, PartDocument};
use larissa_sketch::WorkPlane;
use larissa_solid::soundness::Random;

use super::acting::{Acting, ODDS};
use super::naming::{Kind, Said, renamed};
use super::remade::Thing;
use super::{Asked, Played, Tally, plays_and, recorded_on};
use crate::a_change_beneath::put_away_and_opened;
use crate::two_at_work::{THE_MODEL, as_the_model, reopened};

/// How many of the last things taken out are sent again after a step, and how many
/// drawn at random.
const SENT_AGAIN: usize = 3;
const DRAWN: usize = 4;

/// Past the rank of any step of an order: nothing drawn so far from the rest was
/// ever drawn.
const FAR_FROM_ALL: usize = 60;

/// What an operation does, told apart from any other: itself with no name said,
/// the drawing it is in by where that is laid, and the things it names.
type Does = (Operation, Vec<String>);

/// The same order, all of it looked at after each step.
pub fn plays_again(order: &[Asked]) -> Result<Tally, String> {
    plays_and(order, Played::knows_what_was_taken_out)
}

impl Played {
    fn knows_what_was_taken_out(&mut self, rank: usize) -> Result<(), String> {
        let is_out = |number: &u32| self.part.is_taken_out_by_the_user(*number);
        let out = self.recorded.iter().filter(|one| {
            let opens = matches!(
                one.operation,
                Operation::CreateSketch { .. } | Operation::CreateSketchOnSection { .. }
            );
            is_out(&one.number) && !opens
        });
        let out: Vec<(u32, Does)> = out
            .map(|one| (one.number, self.says(&one.operation, &one.names)))
            .collect();
        if out.is_empty() {
            return Ok(());
        }
        let opened = [
            ("live", self.part.clone()),
            ("saved and opened", reopened(&self.part)),
            ("put away and opened", put_away_and_opened(&self.part)),
        ];
        let (mut sent_again, mut others) = (0, 0);
        for (way, part) in opened {
            let on = recorded_on(part.copy_to_work_on_as(THE_MODEL));
            let last = out.iter().rev().take(SENT_AGAIN);
            let last = last.filter_map(|(number, _)| {
                let one = self.recorded.iter().find(|one| one.number == *number)?;
                self.named_now(&on, one)
            });
            let mut random = Random::seeded(rank as u64);
            let drawn = (0..DRAWN).filter_map(|nth| {
                let (what, _) = *random.pick(&ODDS);
                let mut acting = Acting {
                    part: &on,
                    random: Random::seeded((rank * DRAWN + nth) as u64),
                    rank: FAR_FROM_ALL + nth,
                };
                acting.operation(what)
            });
            for operation in last.chain(drawn) {
                let Some(names) = self.things_named(&on, &operation) else {
                    continue;
                };
                let does = self.says(&operation, &names);
                let same = out.iter().filter(|(_, out)| *out == does);
                let same: BTreeSet<u32> = same.map(|(number, _)| *number).collect();
                let Some(found) = found_again(&part, operation.clone()) else {
                    continue;
                };
                match same.is_empty() {
                    true => others += 1,
                    false => sent_again += 1,
                }
                let is_right = found.map_or(same.is_empty(), |found| same.contains(&found));
                if !is_right {
                    return Err(format!(
                        "{way}, {operation:?} is taken for {found:?}, being {same:?} again"
                    ));
                }
            }
        }
        self.tally.sent_again += sent_again;
        self.tally.never_done += others;
        Ok(())
    }

    fn says(&self, operation: &Operation, names: &[Thing]) -> Does {
        let mut nameless = |_: Kind, _: usize| Some(0);
        let bare = renamed(operation, &mut Said(&mut nameless));
        let mut bare = bare.expect("each name has one");
        if let Operation::CreateSketch { plane, on: Some(_) }
        | Operation::CreateSketchOnSection { plane, .. } = &mut bare
        {
            // It is where the face or the section was then.
            *plane = WorkPlane::XY;
        }
        let mut drawing = None;
        let said = names.iter().map(|name| match name.kind {
            Kind::Sketch => {
                drawing = Some(name.by);
                let mut opened = self.recorded.iter();
                let opened = opened.find(|one| one.number == name.by);
                let opened = opened.expect("the drawing was opened");
                format!("in {:?}", self.says(&opened.operation, &opened.names))
            }
            Kind::Point if drawing == Some(name.by) => "the origin".to_string(),
            _ => format!("{name:?}"),
        });
        let said = said.collect();
        (bare, said)
    }
}

/// What the user took out that the model would do again by that; nothing at all
/// when the part does not take it.
fn found_again(part: &PartDocument, operation: Operation) -> Option<Option<u32>> {
    let mut tried = part.clone();
    let since = tried.history.mark();
    as_the_model(&mut tried, |copy| match operation {
        Operation::Variable(change) => drop(copy.change_variable(change)),
        other => drop(copy.apply(other)),
    });
    (tried.history.mark() > since).then(|| tried.does_again(since))
}
