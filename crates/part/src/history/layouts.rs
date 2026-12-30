//! What the ranks an operation names were counted among, where that is not what
//! the history gives of itself.
//!
//! An operation names what another laid by its rank, and keeps the rank it was
//! recorded with. That rank counts what was laid by the operations then in
//! effect. Those out of effect when it was recorded are mostly those out before
//! it now, and nothing is said. Where they are not, someone having undone or
//! redone out of order, they are said here, with how many things each of the
//! others had laid: the replay reads a name through that, as the nth thing of an
//! operation, and finds the rank that thing has now.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::counting::{Counting, Replayed};
use super::{History, NamesIn, Operation};

/// How many things of each kind an operation laid: elements of its drawing as
/// `Sketch::places` counts them, or faces, then pieces parted from faces.
pub(crate) type Count = [usize; 6];

/// By the number of each operation that laid any.
pub(crate) type Counts = BTreeMap<u32, Count>;

/// What some operations were recorded under, each as far as itself.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Layout {
    pub(crate) recorded: BTreeSet<u32>,
    /// What was out of effect then.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub(super) out: BTreeSet<u32>,
    /// What the others had laid; nothing while the operations recorded are out
    /// of effect themselves, for nothing reads their names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) laid: Option<Counts>,
}

/// The layouts said before and not now: what one of them counts stays true for
/// as long as the operation is in the list. No part of what the history is.
#[derive(Clone, Debug, Default)]
pub(super) struct Remembered(Vec<Layout>);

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
    /// gives it of itself, and no more where it does. `standing` is the history
    /// before what was just done to it, and the part it came to, when there is
    /// one: it is not replayed to be counted.
    pub(super) fn settle_layouts(&mut self, recorded: Recorded, standing: Option<Replayed>) {
        if recorded.under.is_none() && self.is_read_as_recorded() {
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
        let mut counting = Counting::new(self, &under, said.iter().chain(&self.remembered.0));
        if let Some(standing) = standing {
            counting.knows(standing);
        }
        let layouts = counting.layouts_of(self, |_| true);
        self.layouts = layouts;
        self.remember(said);
    }

    fn remember(&mut self, said: Vec<Layout>) {
        for mut layout in said {
            let known = self.remembered.0.iter();
            let known: BTreeSet<u32> = known.flat_map(|one| &one.recorded).copied().collect();
            layout.recorded.retain(|number| !known.contains(number));
            if layout.laid.is_some() && !layout.recorded.is_empty() {
                self.remembered.0.push(layout);
            }
        }
    }

    pub(super) fn keep_layouts_of_what_is_listed(&mut self, listed: &BTreeSet<u32>) {
        for layouts in [&mut self.layouts, &mut self.remembered.0] {
            layouts.retain_mut(|layout| {
                layout.recorded.retain(|number| listed.contains(number));
                !layout.recorded.is_empty()
            });
        }
    }
}
