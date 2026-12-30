//! A task of the model's taken back in part, or whatever rests on it, in an
//! order drawn from a seed: what rests on what is held against the things each
//! operation was recorded on, which the part under test never says.

use std::collections::BTreeSet;

use larissa_part::{NotMoved, Operation};
use larissa_solid::soundness::Random;

use super::naming::{Kind, is_done_to_the_rest};
use super::remade::Recorded;
use super::{Played, apart};
use crate::two_at_work::in_effect;

type Numbers = BTreeSet<u32>;

impl Played {
    /// Keeps some of what is left of a task, drawn at random, with what that
    /// needs, then what the rest of the part rests on: nothing is left resting on
    /// what goes.
    pub(super) fn keeps_some(
        &mut self,
        task: &Numbers,
        random: &mut Random,
    ) -> Result<bool, String> {
        let work = self.left_of(task);
        let kept: Numbers = work
            .iter()
            .copied()
            .filter(|_| random.chance(0.4))
            .collect();
        let mut stays = &kept | &self.needed_by(&kept, &work)?;
        let going = &work - &stays;
        let resting: Numbers = self.resting_on(&going)?.into_iter().collect();
        let on_it: Vec<&u32> = resting.intersection(&stays).collect();
        if !on_it.is_empty() {
            return Err(format!("{stays:?} kept, and {on_it:?} rest on {going:?}"));
        }
        stays.extend(self.needed_by(&resting, &going)?);
        let going = &work - &stays;
        if going.is_empty() {
            return Ok(false);
        }
        match self.takes_back(&going)? {
            true => Ok(true),
            false => Err(format!("{stays:?} kept, and {going:?} are not taken back")),
        }
    }

    /// Takes a task back whatever rests on it: nothing breaks that was not said
    /// to rest on it, and put back it is the part before.
    pub(super) fn takes_back_all_the_same(&mut self, task: &Numbers) -> Result<bool, String> {
        let before = self.part.clone();
        let some_was_out = before.clone().put_back(task) != Err(NotMoved::Nothing);
        let resting: Numbers = self.resting_on(task)?.into_iter().collect();
        match self.part.take_back_all_the_same(task) {
            Ok(()) => {}
            Err(NotMoved::Nothing) => return Ok(false),
            Err(why) => return Err(format!("not taken back all the same: {why:?}")),
        }
        let broken = &self.part.broken_steps() - &before.broken_steps();
        let unsaid = &broken - &resting;
        if !unsaid.is_empty() {
            return Err(format!("{unsaid:?} broken, and not said to rest on it"));
        }
        if some_was_out {
            return Ok(true);
        }
        let mut again = self.part.clone();
        if let Err(why) = again.put_back(task) {
            return Err(format!("taken back, not put back: {why:?}"));
        }
        let wrong = apart(&again, &before, "before it was taken back");
        match wrong.is_empty() {
            true => Ok(true),
            false => Err(format!("put back:\n  {}", wrong.join("\n  "))),
        }
    }

    /// What the part says rests on those, once every operation that names a thing
    /// of theirs is found in it.
    pub(super) fn resting_on(&self, going: &Numbers) -> Result<Vec<u32>, String> {
        let told = self.part.resting_on(going);
        let there = in_effect(&self.part);
        let is_beside = |one: &u32| there.contains(one) && !going.contains(one);
        if !told.iter().all(is_beside) || !told.is_sorted() {
            return Err(format!("{told:?} said to rest on {going:?}"));
        }
        let naming = self.recorded.iter().filter(|one| is_beside(&one.number));
        let naming = naming.filter(|one| !self.stands_on(one).is_disjoint(going));
        let silent = naming.filter(|one| !told.contains(&one.number));
        let silent: Vec<String> = silent
            .map(|one| format!("{} {:?}", one.number, one.operation))
            .collect();
        match silent.is_empty() {
            true => Ok(told),
            false => Err(format!(
                "not said to rest on {going:?}:\n    {}",
                silent.join("\n    ")
            )),
        }
    }

    /// The same of what is needed, all the way down.
    fn needed_by(&self, kept: &Numbers, of: &Numbers) -> Result<Numbers, String> {
        let told = self.part.needed_by(kept, of);
        if !told.is_subset(of) || !told.is_disjoint(kept) {
            return Err(format!("{told:?} of {of:?} said to be under {kept:?}"));
        }
        let (mut under, mut left) = (Numbers::new(), kept.clone());
        while let Some(number) = left.pop_first() {
            let found = self.recorded.iter().find(|one| one.number == number);
            let more = found.map(|one| self.stands_on(one)).unwrap_or_default();
            left.extend(&more - &under);
            under.extend(more);
        }
        let silent = &(&(&under & of) - kept) - &told;
        match silent.is_empty() {
            true => Ok(told),
            false => Err(format!("{silent:?} not said to be under {kept:?}")),
        }
    }

    fn left_of(&self, task: &Numbers) -> Numbers {
        let there = in_effect(&self.part).into_iter();
        there.filter(|one| task.contains(one)).collect()
    }

    /// Those that laid what it names, where that is still there. An edge is found
    /// by the faces it is between, told first; those at its ends only tell it from
    /// another. One done to the rest stands on nothing it names.
    fn stands_on(&self, one: &Recorded) -> Numbers {
        if is_done_to_the_rest(&one.operation) {
            return Numbers::new();
        }
        let there = in_effect(&self.part);
        let mut sketch = 0;
        let mut on = Numbers::new();
        let told_by = match &one.operation {
            Operation::Blend { edges, .. } => edges[0].between.iter().map(Vec::len).sum(),
            _ => one.names.len(),
        };
        for thing in &one.names[..told_by] {
            let rank = match thing.kind {
                Kind::Operation => Some(0),
                _ => self.as_made.rank_of(sketch, *thing),
            };
            if let Some(rank) = rank.filter(|_| there.contains(&thing.by)) {
                if thing.kind == Kind::Sketch {
                    sketch = rank;
                }
                on.insert(thing.by);
            }
        }
        on.remove(&one.number);
        on
    }
}
