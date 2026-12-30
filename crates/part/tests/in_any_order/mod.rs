//! Two at work on one part in an order drawn from a seed, and what has to hold
//! after each step of it.

#![allow(dead_code)]

pub mod acting;
pub mod again;
pub mod campaign;
mod keeping;
pub mod naming;
pub mod remade;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Display, Formatter};
use std::panic::{AssertUnwindSafe, catch_unwind};

use larissa_part::history::PatternChange;
use larissa_part::{ExtrusionMode, NotMoved, Operation, PartDocument, PointRef};
use larissa_sketch::{DimensionTarget, SegmentId};
use larissa_solid::soundness::Random;

use crate::a_change_beneath::put_away_and_opened;
use crate::two_at_work::{
    THE_MODEL, a_sketch, an_empty_part, as_the_model, in_effect, is_there, reopened, standing,
};
use acting::{Acting, ODDS, What, drawn};
use naming::{ELEMENTS, Kind, Said, renamed};
use remade::{Recorded, Remade, Thing};

/// How many of theirs one takes out before the other undoes and redoes.
const UNDER_THE_OTHER: usize = 4;

/// Who asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    U,
    M,
}

use Who::{M, U};

/// One step of an order: who, what, and the number what it is done to is drawn
/// from.
pub type Asked = (Who, What, u16);

/// Two blocks of the user's, each from a drawing of its own, for the faces and
/// the edges of one to be numbered after those of the other.
const TWO_BLOCKS: [What; 5] = [
    What::Rectangle,
    What::Raise,
    What::Sketch,
    What::Rectangle,
    What::Raise,
];

/// What the user did first: two blocks; a drawing that can be undone under what
/// the model draws in it; or nothing.
fn begun(seed: u64) -> &'static [What] {
    match seed % 4 {
        0 | 2 => &TWO_BLOCKS,
        1 => &[What::Sketch],
        _ => &[],
    }
}

pub fn order(seed: u64) -> Vec<Asked> {
    let mut random = Random::seeded(seed);
    let steps = 6 + random.below(20);
    let all: usize = ODDS.iter().map(|(_, odds)| odds).sum();
    let begun = begun(seed).iter();
    let begun = begun.map(|what| (U, *what, random.below(1000) as u16));
    let mut drawn: Vec<Asked> = begun.collect();
    let start = drawn.len();
    while drawn.len() < start + steps {
        let mut left = random.below(all);
        let what = ODDS.iter().find(|(_, odds)| match left.checked_sub(*odds) {
            Some(less) => {
                left = less;
                false
            }
            None => true,
        });
        let (what, _) = *what.expect("the odds add up");
        // A task is taken back by the user alone, and so is a click.
        let by_the_user = matches!(
            what,
            What::Click
                | What::TakeTaskBack
                | What::PutTaskBack
                | What::KeepSome
                | What::TakeBackAllTheSame
        );
        let who = match by_the_user || random.chance(0.5) {
            true => U,
            false => M,
        };
        // Whoever goes back or forward often does it several times over.
        let times = match what {
            What::Undo | What::Redo => 1 + random.below(4),
            _ => 1,
        };
        let from = random.below(1000) as u16;
        drawn.extend(std::iter::repeat_n((who, what, from), times));
    }
    drawn.truncate(start + steps);
    drawn
}

/// An order as the Rust that plays it again.
pub struct Replayable<'a>(pub &'a [Asked]);

impl Display for Replayable<'_> {
    fn fmt(&self, to: &mut Formatter<'_>) -> fmt::Result {
        writeln!(to, "keeps_every_thing(&[")?;
        for (who, what, from) in self.0 {
            writeln!(to, "    ({who:?}, {what:?}, {from}),")?;
        }
        write!(to, "])")
    }
}

/// What was asked and how it was judged.
#[derive(Debug, Default)]
pub struct Tally {
    pub steps: usize,
    /// The steps after which the part was found to be what it is made anew as.
    pub same: usize,
    /// The operations said broken where something of what they name is there: see
    /// `made_anew`.
    pub may_wait_and_do: usize,
    pub waiting: usize,
    pub out_of_order: usize,
    /// What the user took out done again, and what was never done: `again.rs`.
    pub sent_again: usize,
    pub never_done: usize,
    pub did: BTreeMap<What, usize>,
}

impl Tally {
    pub fn add(&mut self, other: Self) {
        self.steps += other.steps;
        self.same += other.same;
        self.may_wait_and_do += other.may_wait_and_do;
        self.waiting += other.waiting;
        self.out_of_order += other.out_of_order;
        self.sent_again += other.sent_again;
        self.never_done += other.never_done;
        for (what, times) in other.did {
            *self.did.entry(what).or_default() += times;
        }
    }
}

struct Played {
    part: PartDocument,
    recorded: Vec<Recorded>,
    /// What the part was last found to be.
    as_made: Remade,
    /// Below it stand the drawing and the scale every order starts from, which
    /// nobody undoes.
    floor: usize,
    tally: Tally,
}

/// Plays an order, and says the first thing that does not hold.
pub fn plays(order: &[Asked]) -> Result<Tally, String> {
    plays_and(order, |_, _| Ok(()))
}

/// The same, the part `looked` at after each step, which has a rank.
fn plays_and(
    order: &[Asked],
    looked: impl Fn(&mut Played, usize) -> Result<(), String>,
) -> Result<Tally, String> {
    let mut played = Played::new()?;
    for (rank, (who, what, from)) in order.iter().enumerate() {
        let step = || format!("after step {} ({who:?} {what:?})", rank + 1);
        let goes = catch_unwind(AssertUnwindSafe(|| {
            played.goes(rank + 1, *who, *what, *from)?;
            looked(&mut played, rank + 1)
        }));
        match goes {
            Err(why) => return Err(format!("{}: it panics: {}", step(), said_by(&*why))),
            Ok(Err(wrong)) => return Err(format!("{}: {wrong}", step())),
            Ok(Ok(())) => {}
        }
    }
    Ok(played.tally)
}

pub fn said_by(panic: &(dyn std::any::Any + Send)) -> String {
    let text = panic.downcast_ref::<String>().cloned();
    let text = text.or_else(|| panic.downcast_ref::<&str>().map(|one| one.to_string()));
    text.unwrap_or_default()
}

/// The fewest steps of an order that still go wrong, and how.
pub fn smallest(
    order: &[Asked],
    plays: impl Fn(&[Asked]) -> Result<Tally, String>,
) -> (Vec<Asked>, String) {
    let mut left = order.to_vec();
    let mut wrong = plays(&left).expect_err("it goes wrong");
    let mut size = left.len().div_ceil(2);
    loop {
        let mut shrunk = false;
        let mut at = 0;
        while at < left.len() {
            let mut fewer = left.clone();
            fewer.drain(at..(at + size).min(left.len()));
            match plays(&fewer) {
                Err(now) => {
                    (left, wrong, shrunk) = (fewer, now, true);
                }
                Ok(_) => at += size,
            }
        }
        match (shrunk, size) {
            (false, 1) => return (left, wrong),
            (true, _) => {}
            (false, _) => size = size.div_ceil(2),
        }
    }
}

impl Played {
    fn new() -> Result<Self, String> {
        let mut played = Self {
            part: an_empty_part(),
            recorded: Vec::new(),
            as_made: Remade::step_by_step(&[], &[], &BTreeSet::new()),
            floor: 0,
            tally: Tally::default(),
        };
        // Drawn first, a line and its size say what a millimetre is once and
        // for all: a scale that came and went would move everything.
        let line = Operation::AddSegment {
            sketch: 0,
            start: PointRef::New((5.0, -80.0).into()),
            end: PointRef::New((35.0, -80.0).into()),
            construction: false,
        };
        let size = Operation::SetDimension {
            sketch: 0,
            target: DimensionTarget::Length(SegmentId(0)),
            value: 30.0.into(),
            placement: None,
        };
        for operation in [a_sketch(), line, size] {
            played.records(U, operation);
            played.judged()?;
        }
        played.floor = played.part.history.operations().len();
        Ok(played)
    }

    /// Does a step, when there is something to do it to.
    fn goes(&mut self, rank: usize, who: Who, what: What, from: u16) -> Result<(), String> {
        let mut random = Random::seeded(u64::from(from) + 1);
        let did = match what {
            What::Undo => self.may_undo(who) && self.as_asked_by(who, PartDocument::undo),
            What::Redo => self.as_asked_by(who, PartDocument::redo),
            What::Click => {
                let above = self.part.history.operations().len() - self.floor;
                let place = self.floor + random.below(above + 1);
                self.part.rewind_to(place);
                true
            }
            What::SaveAndOpen => {
                self.part = reopened(&self.part);
                true
            }
            What::PutAwayAndOpen => {
                self.part = put_away_and_opened(&self.part);
                true
            }
            What::TakeTaskBack | What::PutTaskBack | What::KeepSome | What::TakeBackAllTheSame => {
                let tasks = self.part.history.tasks();
                if tasks.is_empty() {
                    return Ok(());
                }
                let task = &tasks[random.below(tasks.len())];
                let task: BTreeSet<u32> = task.operations.iter().copied().collect();
                match what {
                    What::TakeTaskBack => self.takes_back(&task)?,
                    What::KeepSome => self.keeps_some(&task, &mut random)?,
                    What::TakeBackAllTheSame => self.takes_back_all_the_same(&task)?,
                    _ => self.part.put_back(&task).is_ok(),
                }
            }
            _ => {
                let recorded_on = self.recorded_on_by(who);
                let mut acting = Acting {
                    part: &recorded_on,
                    random,
                    rank,
                };
                let operation = match what {
                    What::RaiseAgain | What::AroundAgain => {
                        self.again(&recorded_on, what, rank, &mut acting.random)
                    }
                    _ => acting.operation(what),
                };
                operation.is_some_and(|operation| match what {
                    What::PutIn => {
                        let among = acting.among(&operation);
                        among.is_some_and(|after| self.puts_in(who, operation, after))
                    }
                    _ => self.records(who, operation),
                })
            }
        };
        if !did {
            return Ok(());
        }
        self.tally.steps += 1;
        *self.tally.did.entry(what).or_default() += 1;
        self.tally.out_of_order += usize::from(is_out_of_order(&self.part));
        self.judged()?;
        self.opened_again()?;
        self.there_and_back()?;
        match what {
            What::PutAwayAndOpen => self.there_and_back_around_the_other(),
            _ => Ok(()),
        }
    }

    /// Takes a task back, unless something rests on it: what is left holds as it
    /// did, and put back it is the part before, whatever may be redone.
    fn takes_back(&mut self, task: &BTreeSet<u32>) -> Result<bool, String> {
        let before = self.part.clone();
        let some_was_out = before.clone().put_back(task) != Err(NotMoved::Nothing);
        let resting = self.resting_on(task)?;
        match self.part.take_back(task) {
            Ok(()) => {}
            Err(NotMoved::RestedOn(on_it)) => {
                let said = !on_it.is_empty() && on_it == resting;
                let wrong = format!("{on_it:?} and {resting:?} said to rest on {task:?}");
                return said.then_some(false).ok_or(wrong);
            }
            Err(_) => return Ok(false),
        }
        let (was, left) = (before.broken_steps(), self.part.broken_steps());
        let broken: Vec<&u32> = left.difference(&was).collect();
        if !broken.is_empty() {
            return Err(format!("{broken:?} broken, and nothing said to rest on it"));
        }
        if some_was_out {
            // Taken back in two times, it is put back in one.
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

    fn may_undo(&self, who: Who) -> bool {
        let next = match who {
            U => self.part.history.left_to_undo().next(),
            M => {
                let copy = self.part.copy_to_work_on_as(THE_MODEL);
                copy.history.left_to_undo().next()
            }
        };
        next.is_some_and(|place| place >= self.floor)
    }

    /// The part as whoever records next finds it: what they undid may leave the
    /// list first, and its places with it.
    fn recorded_on_by(&self, who: Who) -> PartDocument {
        recorded_on(match who {
            U => self.part.clone(),
            M => self.part.copy_to_work_on_as(THE_MODEL),
        })
    }

    fn as_asked_by(&mut self, who: Who, asks: impl FnOnce(&mut PartDocument) -> bool) -> bool {
        as_done_by(&mut self.part, who, asks)
    }

    /// Records it, unless the part refuses it, and notes what it names: read in
    /// the part as it was last found to be.
    fn records(&mut self, who: Who, operation: Operation) -> bool {
        self.records_so(who, operation, |part, asked| match asked {
            Operation::Variable(change) => part.change_variable(change).is_ok(),
            other => part.apply(other).is_some(),
        })
    }

    /// The same, a step put in after that key step.
    fn puts_in(&mut self, who: Who, operation: Operation, after: usize) -> bool {
        self.records_so(who, operation, |part, asked| {
            part.insert_after(after, asked).is_some()
        })
    }

    fn records_so(
        &mut self,
        who: Who,
        operation: Operation,
        does: impl FnOnce(&mut PartDocument, Operation) -> bool,
    ) -> bool {
        let on = self.recorded_on_by(who);
        let Some(names) = self.things_named(&on, &operation) else {
            return false;
        };
        let number = self.part.history.next_number();
        let asked = operation.clone();
        as_done_by(&mut self.part, who, |part| does(part, asked));
        if self.part.history.next_number() == number {
            return false;
        }
        self.recorded.push(Recorded {
            number,
            operation,
            names,
            laid: BTreeMap::new(),
            before: opened_after(&self.part, number),
        });
        true
    }

    /// What each rank the operation names on that part is of. Two parts that are
    /// the same draw the same things in the same order, whatever ranks they give
    /// them.
    fn things_named(&self, on: &PartDocument, operation: &Operation) -> Option<Vec<Thing>> {
        let made = &self.as_made;
        let (mut names, mut there, mut here) = (Vec::new(), 0, 0);
        let mut said = |kind: Kind, rank: usize| {
            let thing = match kind {
                Kind::Operation => Some(Thing {
                    kind,
                    by: rank as u32,
                    nth: 0,
                }),
                _ => {
                    let nth = ranks(on, there, kind).iter().position(|one| *one == rank);
                    let same = nth.and_then(|nth| ranks(&made.part, here, kind).get(nth).copied());
                    if let Some(same) = same.filter(|_| kind == Kind::Sketch) {
                        (there, here) = (rank, same);
                    }
                    same.and_then(|same| made.thing_at(here, kind, same))
                }
            };
            names.push(thing);
            thing.map(|_| rank)
        };
        renamed(operation, &mut Said(&mut said))?;
        names.into_iter().collect()
    }

    /// A step of matter or a pattern asked for again with another size, named as
    /// the part names its things now.
    fn again(
        &self,
        on: &PartDocument,
        what: What,
        rank: usize,
        random: &mut Random,
    ) -> Option<Operation> {
        let there = in_effect(&self.part);
        let is_one = |one: &&Recorded| {
            there.contains(&one.number)
                && match one.operation {
                    Operation::Extrude { .. } => what == What::RaiseAgain,
                    Operation::CircularPattern { .. } => what == What::AroundAgain,
                    _ => false,
                }
        };
        let all: Vec<&Recorded> = self.recorded.iter().filter(is_one).collect();
        let one = all.get(random.below(all.len()))?;
        let size = 7.0 + 0.5 * rank as f64;
        match self.named_now(on, one)? {
            Operation::Extrude { sketch, areas, .. } => Some(Operation::EditMatter {
                raised_by: one.number,
                to: Box::new(Operation::Extrude {
                    sketch,
                    areas,
                    distance: size.into(),
                    mode: ExtrusionMode::Add,
                }),
            }),
            Operation::CircularPattern {
                sketch,
                elements,
                centre,
                count,
                ..
            } => Some(Operation::PatternChange(PatternChange {
                laid_by: one.number,
                sketch,
                elements,
                centre,
                degrees: (20.0 + size).into(),
                count,
            })),
            other => panic!("not one of the two: {other:?}"),
        }
    }

    fn named_now(&self, on: &PartDocument, one: &Recorded) -> Option<Operation> {
        let made = &self.as_made;
        let (mut names, mut there, mut here) = (one.names.iter(), 0, 0);
        let mut said = |kind: Kind, _: usize| {
            let thing = names.next().expect("as many names as it was recorded with");
            let same = made.rank_of(here, *thing)?;
            let all = ranks(&made.part, here, kind);
            let nth = all.iter().position(|one| *one == same)?;
            let rank = *ranks(on, there, kind).get(nth)?;
            if kind == Kind::Sketch {
                (there, here) = (rank, same);
            }
            Some(rank)
        };
        renamed(&one.operation, &mut Said(&mut said))
    }

    /// Whether every operation in effect acts on the very things it was recorded
    /// on, or is said broken.
    fn judged(&mut self) -> Result<(), String> {
        let made = self.made_anew()?;
        for one in &mut self.recorded {
            if let Some(laid) = made.laid.get(&one.number).filter(|_| one.laid.is_empty()) {
                one.laid = laid.clone();
            }
        }
        self.tally.same += 1;
        self.tally.waiting += made.waiting.len();
        self.as_made = made;
        Ok(())
    }

    /// The part made anew, which the one under test has to be.
    fn made_anew(&mut self) -> Result<Remade, String> {
        let effect = in_effect(&self.part);
        let said = self.part.broken_steps();
        let whole = Remade::step_by_step(&self.recorded, &effect, &BTreeSet::new());
        // Those of something that lays another number than when they named it:
        // the how-manieth no longer says which, and they may wait. So may a blend
        // some of whose faces are gone.
        let may_wait: BTreeSet<u32> = self
            .recorded
            .iter()
            .filter_map(|one| {
                let counts_another = |thing: &Thing| {
                    let was = self.recorded.iter().find(|by| by.number == thing.by);
                    let now = whole.laid.get(&thing.by);
                    let count = |laid: &BTreeMap<Kind, usize>| laid.get(&thing.kind).copied();
                    was.zip(now).is_some_and(|(was, now)| {
                        !was.laid.is_empty() && count(&was.laid) != count(now)
                    })
                };
                let named_since = one.names.iter().any(counts_another);
                let may_wait = named_since || whole.partly.contains(&one.number);
                (may_wait && said.contains(&one.number)).then_some(one.number)
            })
            .collect();
        let left_out: BTreeSet<u32> = may_wait.difference(&whole.broken()).copied().collect();
        self.tally.may_wait_and_do += left_out.len();
        let made = match left_out.is_empty() {
            true => whole,
            false => Remade::step_by_step(&self.recorded, &effect, &left_out),
        };
        match self.differs(&made, &left_out) {
            None => Ok(made),
            Some(wrong) => Err(wrong),
        }
    }

    /// How the part is not what it is made anew as.
    fn differs(&self, made: &Remade, left_out: &BTreeSet<u32>) -> Option<String> {
        let said = self.part.broken_steps();
        let broken = made.broken();
        let known: BTreeSet<u32> = broken
            .iter()
            .chain(&made.waiting)
            .chain(&made.nothing_to_say)
            .chain(left_out)
            .copied()
            .collect();
        let told = |numbers: Vec<u32>| {
            let all = numbers.into_iter().map(|number| {
                let one = self.recorded.iter().find(|one| one.number == number);
                format!("{number} {:?}", one.map(|one| &one.operation))
            });
            all.collect::<Vec<_>>().join("\n    ")
        };
        let mut wrong = differences(&seen(&self.part), &seen(&made.at_rest()), "made anew");
        let for_nothing: Vec<u32> = said.difference(&known).copied().collect();
        if !for_nothing.is_empty() {
            let all = told(for_nothing);
            wrong.push(format!("said broken, all it names being there:\n    {all}"));
        }
        let wait = broken.union(&made.waiting);
        let silent: Vec<u32> = wait.copied().filter(|one| !said.contains(one)).collect();
        if !silent.is_empty() {
            let all = told(silent);
            wrong.push(format!(
                "not said broken, what it names not being there:\n    {all}"
            ));
        }
        let adrift = lost(&self.part);
        let meant: Vec<usize> = made.adrift().into_iter().collect();
        if adrift != meant {
            wrong.push(format!("adrift: {adrift:?}, made anew {meant:?}"));
        }
        (!wrong.is_empty()).then(|| wrong.join("\n  "))
    }

    /// The part opened again is the live one.
    fn opened_again(&self) -> Result<(), String> {
        let wrong = apart(&self.part, &reopened(&self.part), "opened again");
        match wrong.is_empty() {
            true => Ok(()),
            false => Err(wrong.join("\n  ")),
        }
    }

    /// Takes the last of theirs out, and says its number; nothing when there is
    /// none, or when it is not what they would redo next.
    fn takes_out(&self, part: &mut PartDocument, who: Who) -> Option<u32> {
        let place = as_done_by(part, who, |part| part.history.left_to_undo().next())?;
        let gone = part.history.number_at(place)?;
        (place >= self.floor && as_done_by(part, who, PartDocument::undo)).then_some(())?;
        let next = as_done_by(part, who, |part| {
            let next = part.history.next_to_redo();
            next.and_then(|place| part.history.number_at(place))
        });
        (next == Some(gone)).then_some(gone)
    }

    /// One undoes up to so many, the other undoes then redoes, and the first redoes
    /// them all: it is the same part, just opened from what it showed.
    fn there_and_back_around_the_other(&self) -> Result<(), String> {
        for (first, other) in [(U, M), (M, U)] {
            let mut part = self.part.clone();
            let out = (0..UNDER_THE_OTHER).map_while(|_| self.takes_out(&mut part, first));
            let out = out.count();
            if out == 0 || self.takes_out(&mut part, other).is_none() {
                continue;
            }
            let back = std::iter::once(other).chain(std::iter::repeat_n(first, out));
            for who in back {
                if !as_done_by(&mut part, who, PartDocument::redo) {
                    return Err(format!("{who:?} cannot redo, {first:?} undone first"));
                }
            }
            let wrong = apart(&part, &self.part, "before");
            if !wrong.is_empty() {
                let all = wrong.join("\n  ");
                return Err(format!(
                    "{other:?} there and back while {first:?} is:\n  {all}"
                ));
            }
        }
        Ok(())
    }

    /// An undo then a redo of either gives the same part back.
    fn there_and_back(&self) -> Result<(), String> {
        for who in [U, M] {
            let mut part = self.part.clone();
            if !self.may_undo(who) || !as_done_by(&mut part, who, PartDocument::undo) {
                continue;
            }
            // The first of what they undid comes back, in the order of the list:
            // one of theirs left out before this one does instead of it.
            let gone = in_effect(&self.part);
            let left = in_effect(&part);
            let gone = gone.into_iter().find(|one| !left.contains(one));
            let next = as_done_by(&mut part, who, |part| {
                let next = part.history.next_to_redo();
                next.and_then(|place| part.history.number_at(place))
            });
            if next.is_some() && next != gone {
                continue;
            }
            if !as_done_by(&mut part, who, PartDocument::redo) {
                return Err(format!("{who:?} undoes, and cannot redo"));
            }
            let wrong = apart(&part, &self.part, "before");
            if !wrong.is_empty() {
                let all = wrong.join("\n  ");
                return Err(format!("{who:?} undoes, then redoes:\n  {all}"));
            }
        }
        Ok(())
    }
}

fn recorded_on(theirs: PartDocument) -> PartDocument {
    theirs.as_recorded_on().unwrap_or(theirs)
}

pub fn as_done_by<T>(
    part: &mut PartDocument,
    who: Who,
    does: impl FnOnce(&mut PartDocument) -> T,
) -> T {
    match who {
        U => does(part),
        M => as_the_model(part, does),
    }
}

/// What opened the step after the one that number opened, in the part.
fn opened_after(part: &PartDocument, number: u32) -> Option<u32> {
    let steps = part.history.steps().iter();
    let mut opened = steps.filter_map(|step| step.operations().first().copied());
    opened.find(|one| *one == number)?;
    opened.next()
}

/// The ranks of what is there of that kind, in the order it was laid.
fn ranks(part: &PartDocument, sketch: usize, kind: Kind) -> Vec<usize> {
    let body = part.body();
    match kind {
        Kind::Sketch => sketches_there(part),
        Kind::Section => part.sections().iter().map(|one| one.id).collect(),
        Kind::Variable => part.variables().live().map(|(one, _)| one.0).collect(),
        Kind::Face => (0..body.faces_end())
            .filter(|face| body.has_face(*face))
            .collect(),
        Kind::Operation => panic!("an operation is named by its number"),
        _ => drawn(part, sketch, kind),
    }
}

fn sketches_there(part: &PartDocument) -> Vec<usize> {
    let all = 0..part.sketches().len();
    all.filter(|sketch| is_there(part, *sketch)).collect()
}

/// The how-manieth drawings of those there are adrift.
fn lost(part: &PartDocument) -> Vec<usize> {
    let there = sketches_there(part).into_iter().enumerate();
    let lost = there.filter(|(_, sketch)| part.is_adrift(*sketch));
    lost.map(|(nth, _)| nth).collect()
}

/// A part as it stands, with no rank said: what two parts that number their
/// things apart have in common.
fn seen(part: &PartDocument) -> Vec<String> {
    let stands = standing(part);
    let there = sketches_there(part);
    let mut seen = Vec::new();
    for (nth, (sketch, lines)) in there.iter().zip(&stands.drawings).enumerate() {
        let drawing = &part.sketches()[*sketch];
        let plane = drawing.plane;
        let on =
            [plane.origin, plane.u, plane.v].map(|one| (one * 1e4).round() + glam::DVec3::ZERO);
        seen.push(format!("drawing {nth} on {on:?}"));
        seen.extend(lines.iter().map(|line| format!("drawing {nth}: {line}")));
        // Which line a size is on, two of one length being told apart by it.
        let sizes = drawing.dimensions().iter();
        let sizes = sizes.map(|size| format!("size {:?} {:.4}", size.target, size.value));
        let rules = drawing.constraints().iter();
        let rules = rules.map(|rule| format!("rule {rule:?}"));
        for line in sizes.chain(rules) {
            seen.push(format!("drawing {nth}: {}", ordered(part, *sketch, &line)));
        }
    }
    seen.push(format!("volume {}", stands.volume));
    seen.push(format!("{} edges", stands.edges));
    seen.extend(stands.faces.iter().map(|face| format!("face {face}")));
    seen.extend(stands.sections.iter().map(|one| format!("section {one}")));
    seen.extend(stands.variables.iter().map(|one| format!("variable {one}")));
    seen
}

/// The words of a debug text, each `SegmentId(7)` said by its place among those
/// drawn.
fn ordered(part: &PartDocument, sketch: usize, text: &str) -> String {
    const WORDS: [&str; 6] = [
        "PointId(",
        "SegmentId(",
        "CircleId(",
        "ArcId(",
        "EllipseId(",
        "CornerCutId(",
    ];
    let mut text = text.to_string();
    for (word, kind) in WORDS.into_iter().zip(ELEMENTS) {
        let there = drawn(part, sketch, kind);
        let mut pieces = text.split(word);
        let mut said = pieces.next().unwrap_or_default().to_string();
        for piece in pieces {
            let (rank, rest) = piece.split_once(')').expect("a rank ends");
            let rank: usize = rank.parse().expect("a rank is a number");
            let nth = there.iter().position(|one| *one == rank);
            said.push_str(&format!("{} {nth:?}{rest}", word.trim_end_matches("Id(")));
        }
        text = said;
    }
    text
}

fn differences(one: &[String], other: &[String], called: &str) -> Vec<String> {
    if one == other {
        return Vec::new();
    }
    let only_in = |one: &[String], other: &[String]| -> Vec<String> {
        let mut left = other.to_vec();
        let only = one.iter().filter(|line| {
            let same = left.iter().position(|one| one == *line);
            same.map(|at| left.swap_remove(at)).is_none()
        });
        let short = |line: &String| line.chars().take(200).collect();
        only.take(6).map(short).collect()
    };
    vec![format!(
        "the part has {:#?}\n  {called} it has {:#?}",
        only_in(one, other),
        only_in(other, one),
    )]
}

/// What tells two states of the same part apart.
pub fn apart(part: &PartDocument, other: &PartDocument, called: &str) -> Vec<String> {
    let mut wrong = differences(&seen(part), &seen(other), called);
    if part.history != other.history {
        wrong.push(format!("{called}, another history"));
    }
    let broken = [part, other].map(PartDocument::broken_steps);
    if broken[0] != broken[1] {
        let [now, then] = broken;
        wrong.push(format!("said broken: {now:?}, {called} {then:?}"));
    }
    let adrift = [part, other].map(lost);
    if adrift[0] != adrift[1] {
        let [now, then] = adrift;
        wrong.push(format!("adrift: {now:?}, {called} {then:?}"));
    }
    wrong
}

/// Whether something is out with something in effect after it.
pub fn is_out_of_order(part: &PartDocument) -> bool {
    let last = part.history.last_in_effect().next();
    last.is_some_and(|(last, _)| (0..last).any(|place| part.history.is_undone(place)))
}
