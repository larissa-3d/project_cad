//! What the ranks an operation names were counted among, where that is not what
//! the history gives of itself.
//!
//! An operation names what another laid by its rank, and keeps the rank it was
//! recorded with. That rank counts what the operations then in effect had laid.
//! Mostly they are those in effect before it now, laying as many things, and
//! nothing is said. Two things make it otherwise: someone undid or redid out of
//! order, or an earlier step was changed and lays another number of things
//! (`settling.rs`). It is then said here how many things each of the others had
//! laid: the replay reads a name through that, as the nth thing of an operation,
//! and finds the rank that thing has now.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::counting::Counting;
use super::settling::Stood;
use super::{History, NamesIn, Operation};

mod written;

pub(crate) use written::Written;
pub(super) use written::is_told;

/// How many things of each kind an operation laid: elements of its drawing as
/// `Sketch::places` counts them, or faces, then pieces parted from faces.
pub(crate) type Count = [usize; 6];

/// By the number of each operation that laid any.
pub(crate) type Counts = BTreeMap<u32, Count>;

/// What some operations were recorded under, each as far as itself.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Layout {
    pub(crate) recorded: BTreeSet<u32>,
    /// What was out of effect then.
    pub(super) out: BTreeSet<u32>,
    /// What the others had laid; nothing while the operations recorded are out
    /// of effect themselves, for nothing reads their names.
    pub(crate) laid: Option<Arc<Counts>>,
}

/// What some operations had been recorded under, by their numbers, that is not
/// said now: it stays true for as long as the operation is in the list. No part
/// of what the history is.
#[derive(Clone, Debug, Default)]
pub(super) struct Remembered(pub(super) BTreeMap<u32, Counted>);

/// What the others had laid as an operation was recorded.
#[derive(Clone, Debug)]
pub(super) struct Counted {
    /// What was out of effect then, of what bears on what it names.
    pub(super) out: BTreeSet<u32>,
    pub(super) laid: Arc<Counts>,
}

impl PartialEq for Remembered {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// What one operation names, and what was out of effect as it was recorded, of
/// what bears on that.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Under {
    pub(super) names: NamesIn,
    pub(super) out: BTreeSet<u32>,
}

/// What every operation of a history was recorded under.
pub(super) struct Recorded {
    /// Nothing while nothing is out of order.
    under: Option<BTreeMap<u32, Under>>,
    /// The number the next one recorded is given.
    next: u32,
}

impl Operation {
    /// Whether what is named there could be another thing without it.
    pub(super) fn bears_on(&self, names: NamesIn) -> bool {
        match names {
            NamesIn::Matter => !self.is_about_a_section(),
            NamesIn::Drawing(sketch) => {
                self.edits() == Some(sketch)
                    || matches!(self, Self::Variable(_))
                    || self.first_value().is_some()
                    || matches!(self, Self::Revolve { .. } | Self::Import(_))
            }
        }
    }
}

impl History {
    pub(crate) fn layouts(&self) -> &[Layout] {
        &self.layouts
    }

    /// What is out with something in effect after it.
    pub(super) fn out_in_between(&self) -> BTreeSet<u32> {
        let last = self.last_in_effect().next();
        let last = last.map_or(0, |(position, _)| self.numbers[position]);
        self.out.range(..last).map(|(number, _)| *number).collect()
    }

    /// Whether every name is read as it was recorded, and nothing is laid blank.
    pub(crate) fn is_read_as_recorded(&self) -> bool {
        self.layouts.is_empty() && (self.out.is_empty() || self.out_in_between().is_empty())
    }

    /// What each operation would be read under with nothing said of it.
    pub(super) fn under_by_default(&self) -> BTreeMap<u32, Under> {
        let out = self.out_in_between();
        let out: Vec<(u32, &Operation)> = out
            .into_iter()
            .filter_map(|number| Some((number, self.at(number)?)))
            .collect();
        let numbered = self.numbers.iter().zip(&self.operations);
        numbered
            .filter_map(|(number, operation)| {
                let names = operation.names_in()?;
                let before = out.iter().take_while(|(out, _)| out < number);
                let bearing = before.filter(|(_, out)| out.bears_on(names));
                let out = bearing.map(|(out, _)| *out).collect();
                Some((*number, Under { names, out }))
            })
            .collect()
    }

    pub(super) fn recorded(&self) -> Recorded {
        let under = (!self.is_read_as_recorded()).then(|| {
            let mut under = self.under_by_default();
            for layout in &self.layouts {
                for number in &layout.recorded {
                    if let Some(under) = under.get_mut(number) {
                        under.out = layout.out.range(..number).copied().collect();
                    }
                }
            }
            under
        });
        Recorded {
            under,
            next: self.next_number(),
        }
    }

    /// Says what each operation was recorded under where the history no longer
    /// gives it of itself, and no more where it does. `stood` is how the part
    /// stood before what was just done to the history, when it is known: it is
    /// not replayed to be counted.
    pub(super) fn settle_layouts(&mut self, recorded: Recorded, stood: Option<Stood>) {
        let back = self.back_among_what_was_changed(stood.as_ref());
        if recorded.under.is_none() && self.is_read_as_recorded() && back.is_empty() {
            self.keeps_how_it_stood(stood);
            return;
        }
        let mut under = self.under_by_default();
        for (number, under) in under.range_mut(..recorded.next) {
            match recorded.under.as_ref() {
                Some(recorded) => under.clone_from(&recorded[number]),
                None => under.out.clear(),
            }
        }
        let said = std::mem::take(&mut self.layouts);
        let disturbers = self.disturbers();
        let may_be_needed = |number: &u32| {
            let names = under[number].names;
            self.may_count_otherwise(&disturbers, *number, names)
        };
        let recorded = said.iter().filter(|layout| layout.laid.is_some());
        let recorded = recorded.flat_map(|layout| layout.recorded.iter().copied());
        let mut to_be_said = back;
        to_be_said.extend(recorded.filter(may_be_needed));
        let mut counting = Counting::new(self, &under, &said, stood.as_ref());
        self.layouts = counting.layouts_of(self, |_| true, &to_be_said);
        self.remember(said);
        self.keeps_how_it_stood(stood);
    }

    /// Keeps how the part stood, and for what just went out how it was counted.
    fn keeps_how_it_stood(&mut self, stood: Option<Stood>) {
        self.forget_what_reads_as_recorded();
        if let Some(Stood { laid, out, .. }) = &stood {
            let gone = self.out.keys().filter(|number| !out.contains(number));
            let gone: Vec<u32> = gone.copied().collect();
            for number in gone {
                self.remembers(number, out, laid);
            }
        }
        self.stood = stood;
    }

    pub(super) fn remember(&mut self, said: Vec<Layout>) {
        for Layout {
            recorded,
            out,
            laid,
        } in said
        {
            if let Some(laid) = laid {
                for number in recorded {
                    self.remembers(number, &out, &laid);
                }
            }
        }
    }

    /// Forgets the counts of what nothing done since moves any more: it is counted
    /// again on the part as it stands. Those of a part saved with its names moved
    /// would have them moved for good.
    fn forget_what_reads_as_recorded(&mut self) {
        let said = self.layouts.iter().flat_map(|layout| &layout.recorded);
        let said: BTreeSet<u32> = said.copied().collect();
        for number in self.undisturbed().difference(&said) {
            self.remembered.0.remove(number);
        }
    }

    /// `out` is all that was out of effect as that was laid.
    pub(super) fn remembers(&mut self, number: u32, out: &BTreeSet<u32>, laid: &Arc<Counts>) {
        let names = self.at(number).and_then(Operation::names_in);
        let Some(names) = names.filter(|_| !self.remembered.0.contains_key(&number)) else {
            return;
        };
        let counted = Counted {
            out: self.bearing_on(number, names, out.iter().copied()),
            laid: laid.clone(),
        };
        self.remembered.0.insert(number, counted);
    }

    /// Those of them, in their order, that bear on what the operation of that
    /// number names.
    pub(super) fn bearing_on(
        &self,
        number: u32,
        names: NamesIn,
        them: impl Iterator<Item = u32>,
    ) -> BTreeSet<u32> {
        let before = them.take_while(|one| *one < number);
        let bears = |one: &u32| self.at(*one).is_some_and(|one| one.bears_on(names));
        before.filter(bears).collect()
    }

    pub(super) fn keep_layouts_of_what_is_listed(&mut self, listed: &BTreeSet<u32>) {
        self.layouts.retain_mut(|layout| {
            layout.recorded.retain(|number| listed.contains(number));
            !layout.recorded.is_empty()
        });
        let remembered = &mut self.remembered.0;
        remembered.retain(|number, _| listed.contains(number));
    }
}
