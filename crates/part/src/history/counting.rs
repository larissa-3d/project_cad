//! How many things the operations before one had laid as it was recorded: read
//! on a part already replayed when one has just those in effect, or by
//! replaying the history as far as that one.

use std::collections::{BTreeMap, BTreeSet};

use larissa_solid::FIRST_PIECE;

use super::layouts::{Count, Counts, Layout, Under};
use super::{History, NamesIn, Operation, Out, StepKind};
use crate::showing::Showing;
use crate::state::PartState;
use crate::variables::VariableChange;

/// A history, and the part it comes to.
pub(crate) type Replayed<'a> = (&'a History, &'a PartState);

/// A part whose things were counted.
struct Known {
    /// What was out of effect in it.
    out: BTreeSet<u32>,
    /// It was replayed from the operations below that number.
    below: u32,
    /// Which counts are of its drawings, or of the one it was replayed for, and
    /// which of its matter.
    drawings: Option<usize>,
    replayed_for: Option<NamesIn>,
    matter: Option<usize>,
    /// Whether the pieces parted from faces were counted too.
    pieces: bool,
}

pub(super) struct Counting<'a> {
    history: History,
    under: &'a BTreeMap<u32, Under>,
    counts: Vec<Counts>,
    /// Which counts each operation was recorded under, for those looked at.
    of: BTreeMap<u32, usize>,
    known: Vec<Known>,
}

impl<'a> Counting<'a> {
    pub(super) fn new<'l>(
        history: &History,
        under: &'a BTreeMap<u32, Under>,
        said: impl Iterator<Item = &'l Layout>,
    ) -> Self {
        let mut counting = Self {
            history: history.clone(),
            under,
            counts: Vec::new(),
            of: BTreeMap::new(),
            known: Vec::new(),
        };
        for layout in said {
            if let Some(laid) = &layout.laid {
                let at = counting.keep(laid.clone());
                let recorded = layout.recorded.iter();
                counting.of.extend(recorded.map(|number| (*number, at)));
            }
        }
        counting
    }

    fn keep(&mut self, counts: Counts) -> usize {
        self.counts.push(counts);
        self.counts.len() - 1
    }

    pub(super) fn knows(&mut self, (history, part): Replayed) {
        if part.showing.stops_at.is_some() {
            return;
        }
        let drawings = part.laid_in_drawings(&history.numbers);
        let drawings = drawings.map(|laid| self.keep(laid));
        let matter = self.keep(part.laid_in_matter());
        let known = Known {
            out: history.numbers_out().collect(),
            below: history.next_number(),
            drawings,
            replayed_for: None,
            matter: Some(matter),
            pieces: !part.broken_unread,
        };
        self.known.push(known);
    }

    /// The layouts to say in that history, for what it reads otherwise than it
    /// was recorded and is `asked`.
    pub(super) fn layouts_of(
        &mut self,
        history: &History,
        asked: impl Fn(NamesIn) -> bool,
    ) -> Vec<Layout> {
        let by_default = history.under_by_default();
        let otherwise = by_default
            .into_iter()
            .filter(|(number, under)| asked(under.names) && self.under[number].out != under.out);
        let numbers: Vec<u32> = otherwise.map(|(number, _)| number).collect();
        // The last first: a part replayed for one counts for those before it.
        for number in numbers.iter().rev() {
            if history.is_in_effect(*number) {
                self.count(*number);
            }
        }
        let mut said: Vec<(NamesIn, Option<usize>, Layout)> = Vec::new();
        for number in numbers {
            let Under { names, out } = &self.under[&number];
            let counts = history.is_in_effect(number).then(|| self.of[&number]);
            let same = said.iter_mut().find(|(of, by, layout)| {
                let last = layout.recorded.last().copied().unwrap_or_default();
                *of == *names
                    && layout.out.iter().eq(out.range(..last))
                    && match (*by, counts) {
                        (Some(by), Some(counts)) => {
                            by == counts
                                || self.laid(by, *names, out, last)
                                    == self.laid(counts, *names, out, last)
                        }
                        (by, counts) => by == counts,
                    }
            });
            match same {
                Some((_, by, layout)) => {
                    layout.recorded.insert(number);
                    layout.out.clone_from(out);
                    *by = counts;
                }
                None => said.push((
                    *names,
                    counts,
                    Layout {
                        recorded: BTreeSet::from([number]),
                        out: out.clone(),
                        laid: None,
                    },
                )),
            }
        }
        let said = said.into_iter().map(|(names, counts, mut layout)| {
            let last = layout.recorded.last().copied().unwrap_or_default();
            layout.laid = counts.map(|counts| self.laid(counts, names, &layout.out, last));
            layout
        });
        said.collect()
    }

    /// What was laid there by the operations before that number, but for those
    /// out.
    fn laid(&self, counts: usize, names: NamesIn, out: &BTreeSet<u32>, below: u32) -> Counts {
        let laid = self.counts[counts].range(..below);
        let laid = laid.filter(|(number, count)| {
            let is_there = || match names {
                NamesIn::Matter => true,
                NamesIn::Drawing(sketch) => {
                    let laid_by = self.history.at(**number);
                    laid_by.and_then(Operation::edits) == Some(sketch)
                }
            };
            **count != Count::default() && !out.contains(number) && is_there()
        });
        laid.map(|(number, count)| (*number, *count)).collect()
    }

    fn count(&mut self, number: u32) {
        if self.of.contains_key(&number) {
            return;
        }
        let names = self.under[&number].names;
        let known = self.known.iter().rev();
        let mut known = known.filter(|known| self.tells(known, number));
        let counts = known.find_map(|known| match names {
            NamesIn::Drawing(_) => known.drawings,
            NamesIn::Matter => known.matter,
        });
        let counts = counts.unwrap_or_else(|| self.replay_before(number));
        self.of.insert(number, counts);
    }

    /// Whether the operations before that one laid in that part what they had
    /// laid when it was recorded.
    fn tells(&self, known: &Known, number: u32) -> bool {
        let Under { names, out } = &self.under[&number];
        let names_a_piece = self.names_a_piece(number);
        let bearing = known.out.range(..number).filter(|out| {
            let operation = self.history.at(**out);
            operation.is_some_and(|operation| operation.bears_on(*names))
        });
        let since = self.history.numbered().filter(|(since, _)| {
            (number + 1..known.below).contains(since) && !known.out.contains(since)
        });
        number <= known.below
            && self.has_its_drawing(known, *names)
            && known.replayed_for.is_none_or(|drawing| drawing == *names)
            && (known.pieces || !names_a_piece)
            && bearing.eq(out)
            && since.into_iter().all(|(_, operation)| match names {
                _ if changes_a_variable(operation) => false,
                NamesIn::Drawing(_) => true,
                NamesIn::Matter => {
                    let sketch = operation.edits();
                    !matches!(operation, Operation::EditMatter { .. })
                        && !sketch.is_some_and(|sketch| self.is_raised_before(sketch, number))
                        && !(names_a_piece && opens_a_step_of_matter(operation))
                }
            })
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

    fn is_raised_before(&self, sketch: usize, number: u32) -> bool {
        let before = self.history.numbered().take_while(|(at, _)| *at < number);
        before
            .into_iter()
            .any(|(_, operation)| operation.is_made_from(sketch))
    }

    fn names_a_piece(&self, number: u32) -> bool {
        let anchor = match self.history.at(number) {
            Some(Operation::CreateSketch { on, .. }) => *on,
            Some(Operation::SaveSection(asked) | Operation::EditSection { to: asked, .. }) => {
                asked.on
            }
            _ => None,
        };
        anchor.is_some_and(|anchor| anchor.face >= FIRST_PIECE)
    }

    /// Replays what was before that operation as it was recorded, and gives
    /// which counts those are.
    fn replay_before(&mut self, number: u32) -> usize {
        let Under { names, out } = self.under[&number].clone();
        let mut then = self.history.before(number, &out);
        then.layouts = self.layouts_of(&then, |other| names == NamesIn::Matter || other == names);
        let drawings_only = names != NamesIn::Matter;
        let part = PartState::rebuild_showing(&then, Showing::to_be_counted(drawings_only));
        let drawings = part.laid_in_drawings(&then.numbers).unwrap_or_default();
        let drawings = self.keep(drawings);
        let matter = (!drawings_only).then(|| self.keep(part.laid_in_matter()));
        self.known.push(Known {
            out,
            below: number,
            drawings: Some(drawings),
            replayed_for: drawings_only.then_some(names),
            matter,
            pieces: true,
        });
        matter.unwrap_or(drawings)
    }
}

fn opens_a_step_of_matter(operation: &Operation) -> bool {
    StepKind::opened_by(operation).is_some_and(StepKind::is_matter)
}

fn changes_a_variable(operation: &Operation) -> bool {
    use VariableChange::{Edited, Erased};
    matches!(
        operation,
        Operation::Variable(Edited { .. } | Erased { .. })
    )
}

impl History {
    fn numbered(&self) -> impl Iterator<Item = (u32, &Operation)> {
        self.numbers.iter().copied().zip(&self.operations)
    }

    /// What was done before that number, with that alone out of effect.
    fn before(&self, number: u32, out: &BTreeSet<u32>) -> Self {
        let mut then = self.clone();
        let left = self.numbers.partition_point(|given| *given < number);
        then.operations.truncate(left);
        then.numbers.truncate(left);
        then.out = out.iter().map(|out| (*out, Out::ForGood)).collect();
        then.layouts.clear();
        then.forget_what_left_the_list();
        then
    }
}
