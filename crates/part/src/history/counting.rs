//! How many things the operations before one had laid as it was recorded: read
//! on a part already replayed when one has just those in effect, or by
//! replaying the history as far as that one.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::disturbing::Disturbers;
use super::layouts::{Count, Counts, Layout, Under, is_told};
use super::settling::Stood;
use super::{History, NamesIn, Out, StepKind};
use crate::showing::Showing;
use crate::state::PartState;

/// A part whose things were counted.
struct Known {
    /// What was out of effect in it.
    out: BTreeSet<u32>,
    /// It was replayed from the operations below that number.
    below: u32,
    /// The drawing it was replayed for, when it was for one alone.
    replayed_for: Option<NamesIn>,
    laid: Arc<Counts>,
}

pub(super) struct Counting<'a> {
    history: History,
    under: &'a BTreeMap<u32, Under>,
    disturbers: Disturbers,
    /// What each operation was recorded under, for those it is known of.
    of: BTreeMap<u32, Arc<Counts>>,
    known: Vec<Known>,
}

impl<'a> Counting<'a> {
    /// `said` is what was said in that history until then, and `stood` how the
    /// part stood.
    pub(super) fn new(
        history: &History,
        under: &'a BTreeMap<u32, Under>,
        said: &[Layout],
        stood: Option<&Stood>,
    ) -> Self {
        let known = history.remembered.0.iter();
        let known = known.map(|(number, counted)| (*number, counted.laid.clone()));
        let mut of: BTreeMap<u32, Arc<Counts>> = known.collect();
        let below = history.next_number();
        if let Some(Stood { laid, out, .. }) = stood {
            // What was in effect was read right among what was there.
            let read = under.keys().filter(|number| !out.contains(number));
            for number in read {
                of.entry(*number).or_insert_with(|| laid.clone());
            }
        }
        for layout in said {
            if let Some(laid) = &layout.laid {
                let recorded = layout.recorded.iter();
                of.extend(recorded.map(|number| (*number, laid.clone())));
            }
        }
        let known = stood.into_iter().map(|stood| Known {
            out: stood.out.clone(),
            below,
            replayed_for: None,
            laid: stood.laid.clone(),
        });
        Self {
            history: history.clone(),
            under,
            disturbers: history.disturbers(),
            of,
            known: known.collect(),
        }
    }

    /// The layouts to say in that history for what is `asked`: what is not
    /// recorded under what is out of effect there, and what is `to_be_said`.
    pub(super) fn layouts_of(
        &mut self,
        history: &History,
        asked: impl Fn(NamesIn) -> bool,
        to_be_said: &BTreeSet<u32>,
    ) -> Vec<Layout> {
        let last = history.numbers.last().copied().unwrap_or_default();
        let there = |done| done <= last && !history.out.contains_key(&done);
        let by_default = history.under_by_default();
        let otherwise = by_default.into_iter().filter(|(number, by_default)| {
            let Under { names, out } = by_default;
            asked(*names)
                && (self.under[number].out != *out || there(*number) && to_be_said.contains(number))
        });
        let numbers: Vec<u32> = otherwise.map(|(number, _)| number).collect();
        // The last first: a part replayed for one counts for those before it.
        for number in numbers.iter().rev() {
            if there(*number) {
                self.count(*number);
            }
        }
        let to_say = numbers.into_iter().map(|number| {
            let laid = there(number).then(|| self.of[&number].clone());
            (number, self.under[&number].clone(), laid)
        });
        history.grouped(to_say.collect())
    }

    fn count(&mut self, number: u32) {
        if self.of.contains_key(&number) {
            return;
        }
        let known = self.known.iter().rev();
        let mut known = known.filter(|known| self.tells(known, number));
        let laid = known.next().map(|known| known.laid.clone());
        let laid = laid.unwrap_or_else(|| self.replay_before(number));
        self.of.insert(number, laid);
    }

    /// Whether the operations before that one laid in that part what they had
    /// laid when it was recorded.
    fn tells(&self, known: &Known, number: u32) -> bool {
        let Under { names, out } = &self.under[&number];
        let bearing = known.out.range(..number).filter(|out| {
            let operation = self.history.at(**out);
            operation.is_some_and(|operation| operation.bears_on(*names))
        });
        let there = |done| done < known.below && !known.out.contains(&done);
        number <= known.below
            && self.has_its_drawing(known, *names)
            && known.replayed_for.is_none_or(|drawing| drawing == *names)
            && bearing.eq(out)
            && !self.disturbers.reach(number, *names, there)
    }

    /// Nothing is laid in a drawing that is out of effect itself.
    fn has_its_drawing(&self, known: &Known, names: NamesIn) -> bool {
        match names {
            NamesIn::Matter => true,
            NamesIn::Drawing(sketch) => {
                let made = self.history.made(StepKind::Sketch);
                made.get(sketch).is_some_and(|by| !known.out.contains(by))
            }
        }
    }

    /// Replays what was before that operation as it was recorded, and gives what
    /// that laid.
    fn replay_before(&mut self, number: u32) -> Arc<Counts> {
        let Under { names, out } = self.under[&number].clone();
        let mut then = self.history.before(number, &out);
        let asked = |other| names == NamesIn::Matter || other == names;
        let there = |done| done < number && !out.contains(&done);
        let named = self.under.range(..number);
        let reached = named.filter(|(one, under)| self.disturbers.reach(**one, under.names, there));
        let reached = reached.map(|(one, _)| *one).collect();
        then.layouts = self.layouts_of(&then, asked, &reached);
        let drawings_only = names != NamesIn::Matter;
        let part = PartState::rebuild_showing(&then, Showing::to_be_counted(drawings_only));
        let laid = Arc::new(part.counted(&then.numbers).unwrap_or_default());
        self.known.push(Known {
            out,
            below: number,
            replayed_for: drawings_only.then_some(names),
            laid: laid.clone(),
        });
        laid
    }
}

impl History {
    /// What was done before that number, with that alone out of effect.
    fn before(&self, number: u32, out: &BTreeSet<u32>) -> Self {
        let mut then = self.clone();
        let left = self.numbers.partition_point(|given| *given < number);
        then.operations.truncate(left);
        then.numbers.truncate(left);
        then.out = out.iter().map(|out| (*out, Out::ForGood)).collect();
        then.layouts.clear();
        then.stood = None;
        then.forget_what_left_the_list();
        then
    }

    /// The layouts that say it of each, by number, those that can share one
    /// sharing it.
    pub(super) fn grouped(&self, to_say: Vec<(u32, Under, Option<Arc<Counts>>)>) -> Vec<Layout> {
        let counted = self.counted_in();
        let mut said: Vec<(NamesIn, Layout)> = Vec::new();
        for (number, Under { names, out }, laid) in to_say {
            let last = said.iter_mut().rev().find(|(of, _)| *of == names);
            let same = last.filter(|(_, layout)| {
                let last = layout.recorded.last().copied().unwrap_or_default();
                let told = |laid| told_of(laid, &counted, names, &out, last);
                layout.out.iter().eq(out.range(..last))
                    && match (&layout.laid, &laid) {
                        (Some(one), Some(other)) => {
                            Arc::ptr_eq(one, other) || told(one).eq(told(other))
                        }
                        (one, other) => one.is_none() && other.is_none(),
                    }
            });
            match same {
                Some((_, layout)) => {
                    layout.recorded.insert(number);
                    (layout.out, layout.laid) = (out, laid);
                }
                None => {
                    let recorded = BTreeSet::from([number]);
                    said.push((
                        names,
                        Layout {
                            recorded,
                            out,
                            laid,
                        },
                    ));
                }
            }
        }
        let said = said.into_iter().map(|(names, mut layout)| {
            let last = layout.recorded.last().copied().unwrap_or_default();
            layout.laid = layout.laid.map(|laid| {
                let told = told_of(&laid, &counted, names, &layout.out, last);
                let told: Counts = told.map(|(number, count)| (*number, *count)).collect();
                match told.len() == laid.len() {
                    true => laid,
                    false => Arc::new(told),
                }
            });
            layout
        });
        said.collect()
    }
}

/// What was laid there by the operations before that number, but for those out.
fn told_of<'a>(
    laid: &'a Counts,
    counted: &'a BTreeMap<u32, NamesIn>,
    names: NamesIn,
    out: &'a BTreeSet<u32>,
    below: u32,
) -> impl Iterator<Item = (&'a u32, &'a Count)> {
    laid.range(..below).filter(move |(number, count)| {
        let laid_in = counted.get(number);
        **count != Count::default()
            && laid_in.is_some_and(|laid_in| is_told(**number, *laid_in, names, out))
    })
}
