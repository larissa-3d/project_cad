//! A change of an earlier step, which lays another number of things from then
//! on: every name counted among them is kept on its own thing.
//!
//! How many things each operation laid is noted once on the part as it stood
//! ([`Stood`]). The part is rebuilt with every name read through that, which
//! costs no more than a rebuild. What it lays then is held against it, and only
//! what is named by a rank that is another thing's now is said (`layouts.rs`).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use larissa_sketch::{Sketch, WorkPlane};
use larissa_solid::FIRST_PIECE;

use super::disturbing::Disturbers;
use super::layouts::{Count, Counts, Layout, Under};
use super::{History, NamesIn, Operation, Out, StepKind};
use crate::state::PartState;

/// How many things each operation laid just before the last change, for the
/// rebuild that follows it. Nothing once that is done.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Stood {
    pub(crate) laid: Arc<Counts>,
    /// What was out of effect then.
    pub(crate) out: BTreeSet<u32>,
    /// What nothing done since moves any more: it reads as it was recorded, even
    /// where the part, saved before layouts said so, had it read otherwise.
    pub(crate) undisturbed: BTreeSet<u32>,
}

/// The nth thing an operation laid, by its number, or how far past them all.
pub(crate) type Thing = Result<(u32, usize), usize>;

/// Which thing of that kind a rank is, `laid` being in the order of the part.
pub(crate) fn thing_at(
    laid: impl Iterator<Item = (u32, Count)>,
    kind: usize,
    rank: usize,
) -> Thing {
    let mut left = rank;
    for (number, count) in laid {
        match left.checked_sub(count[kind]) {
            Some(past) => left = past,
            None => return Ok((number, left)),
        }
    }
    Err(left)
}

/// The kind a face is counted under, and its rank there.
pub(crate) fn face_ranked(face: usize) -> (usize, usize) {
    match face.checked_sub(FIRST_PIECE) {
        Some(piece) => (1, piece),
        None => (0, face),
    }
}

impl History {
    pub(crate) fn stood(&self) -> Option<&Stood> {
        self.stood.as_ref()
    }

    /// Notes how the part stood before the operation just recorded, for it to be
    /// rebuilt with it. One opened on its geometry is replayed first, if a name
    /// may have moved.
    pub(crate) fn notes_how_it_stood(&mut self, part: &PartState) {
        let done = self.numbers.last().copied().unwrap_or_default();
        let changed = BTreeSet::from([done]);
        let laid = part.counted(&self.numbers).or_else(|| {
            self.may_move_a_name(&changed).then(|| {
                let mut then = self.clone();
                then.out.insert(done, Out::ForGood);
                PartState::rebuild(&then).counted(&then.numbers)
            })?
        });
        self.stood = laid.map(|laid| Stood {
            laid: Arc::new(laid),
            out: self.numbers_out().collect(),
            undisturbed: BTreeSet::new(),
        });
    }

    /// The same of what `before` came to, some operations having gone out or come
    /// back since.
    pub(super) fn as_it_stood_before(&self, before: &History, part: &PartState) -> Option<Stood> {
        let numbers = self.numbers.iter().copied();
        let crossed = numbers
            .filter(|number| self.out.contains_key(number) != before.out.contains_key(number));
        let crossed: BTreeSet<u32> = crossed.collect();
        let laid = part.counted(&before.numbers).or_else(|| {
            let part = self
                .may_move_a_name(&crossed)
                .then(|| PartState::rebuild(before))?;
            part.counted(&before.numbers)
        });
        Some(Stood {
            laid: Arc::new(laid?),
            out: before.numbers_out().collect(),
            undisturbed: self.undisturbed(),
        })
    }

    pub(super) fn undisturbed(&self) -> BTreeSet<u32> {
        let disturbers = self.disturbers();
        let named = self.numbered_in_effect().filter_map(|(number, operation)| {
            let names = operation.names_in()?;
            let is_moved = self.may_count_otherwise(&disturbers, number, names);
            (!is_moved).then_some(number)
        });
        named.collect()
    }

    /// Whether something named may be counted otherwise once those operations
    /// went out or came.
    fn may_move_a_name(&self, crossed: &BTreeSet<u32>) -> bool {
        let disturbers = self.disturbers();
        let sketches = self.made(StepKind::Sketch).into_iter().enumerate();
        let sketches = sketches.filter(|(_, opened)| crossed.contains(opened));
        let drawings: BTreeSet<usize> = sketches.map(|(sketch, _)| sketch).collect();
        let read = self.numbers.iter().zip(&self.operations);
        let read = read.filter(|(number, _)| {
            !self.out.contains_key(number) || self.is_taken_out_by_the_user(**number)
        });
        let mut named = read.filter_map(|(number, operation)| {
            let names = operation.names_in()?;
            Some((*number, names))
        });
        named.any(|(number, names)| {
            let mut before = crossed.range(..number);
            matches!(names, NamesIn::Drawing(sketch) if drawings.contains(&sketch))
                || before.any(|one| self.at(*one).is_some_and(|one| one.bears_on(names)))
                || crossed.contains(&number)
                    && disturbers.reach(number, names, |done| !self.out.contains_key(&done))
                || disturbers.reach(number, names, |done| crossed.contains(&done))
        })
    }

    /// What came back in effect, and names what something done since may have
    /// changed the count of, or what is in a drawing still out, which lays nothing.
    pub(super) fn back_among_what_was_changed(&self, stood: Option<&Stood>) -> BTreeSet<u32> {
        let Some(Stood { out, .. }) = stood else {
            return BTreeSet::new();
        };
        let back = out.iter().filter(|number| self.is_in_effect(**number));
        let back: Vec<u32> = back.copied().collect();
        if back.is_empty() {
            return BTreeSet::new();
        }
        let disturbers = self.disturbers();
        let back = back.into_iter().filter(|number| {
            let names = self.at(*number).and_then(Operation::names_in);
            names.is_some_and(|names| self.may_count_otherwise(&disturbers, *number, names))
        });
        back.collect()
    }

    /// Whether what that operation names may be counted otherwise than when it was
    /// recorded, what was out before it then being what is out now.
    pub(super) fn may_count_otherwise(
        &self,
        disturbers: &Disturbers,
        number: u32,
        names: NamesIn,
    ) -> bool {
        let is_blank = match names {
            NamesIn::Drawing(sketch) => self.is_out(StepKind::Sketch, sketch),
            NamesIn::Matter => false,
        };
        is_blank || disturbers.reach(number, names, |done| !self.out.contains_key(&done))
    }

    /// Rebuilds the part, every name on the thing it was recorded on, and says
    /// what is needed for it to stay there.
    pub(crate) fn rebuilt(&mut self) -> PartState {
        let mut part = PartState::rebuild(self);
        if self.stood.is_some() || !self.layouts.is_empty() {
            self.settle_on(&part);
            part.read_under(self);
        }
        part
    }

    fn settle_on(&mut self, part: &PartState) {
        let stood = self.stood.take();
        let Some(now) = part.counted(&self.numbers) else {
            return;
        };
        let moved = stood
            .as_ref()
            .map(|stood| self.moved_from(&stood.laid, &now));
        let moved = moved.unwrap_or_default();
        if moved.is_empty() && self.layouts.is_empty() {
            return;
        }
        let order = self.order_counted_in();
        let said = std::mem::take(&mut self.layouts);
        let said_of = said.iter().flat_map(|layout| {
            let recorded = layout.recorded.iter();
            recorded.map(move |number| (*number, layout))
        });
        let said_of: BTreeMap<u32, &Layout> = said_of.collect();
        let mut to_say = Vec::new();
        for (number, by_default) in self.under_by_default() {
            let names = by_default.names;
            let layout = said_of.get(&number);
            let was_so = |stood: &Stood| {
                let out = || self.bearing_on(number, names, stood.out.iter().copied());
                layout.is_none_or(|said| said.laid.is_none() && said.out.range(..number).eq(&out()))
            };
            if let Some(stood) = stood.as_ref().filter(|stood| was_so(stood))
                && self.is_taken_out_by_the_user(number)
                && moved.get(&names).is_some_and(|from| *from < number)
            {
                self.remembers(number, &stood.out, &stood.laid);
            }
            let laid = match (layout, &stood) {
                (Some(layout), _) => layout.laid.clone(),
                (None, Some(stood))
                    if self.is_in_effect(number)
                        && !stood.out.contains(&number)
                        && !stood.undisturbed.contains(&number)
                        && moved.get(&names).is_some_and(|from| *from < number) =>
                {
                    let known = self.remembered.0.get(&number);
                    let known = known.map(|counted| &counted.laid);
                    Some(known.unwrap_or(&stood.laid).clone())
                }
                _ => continue,
            };
            let out = match layout {
                Some(layout) => layout.out.range(..number).copied().collect(),
                None => by_default.out.clone(),
            };
            let in_order = order.get(&names).map_or(&[][..], Vec::as_slice);
            if let Some(laid) = laid.as_ref().filter(|_| out == by_default.out)
                && self.reads_the_same(number, in_order, laid, &now)
            {
                self.remembers(number, &out, laid);
                continue;
            }
            to_say.push((number, Under { names, out }, laid));
        }
        self.layouts = self.grouped(to_say);
    }

    /// From which number on what is named may have moved, by where it is counted.
    fn moved_from(&self, was: &Counts, now: &Counts) -> BTreeMap<NamesIn, u32> {
        let counted = self.counted_in();
        let mut moved = BTreeMap::new();
        for number in was.keys().chain(now.keys()) {
            let (was, now) = (was.get(number), now.get(number));
            let Some(names) = counted.get(number).filter(|_| was != now) else {
                continue;
            };
            // A piece is numbered after those of every step before it in the
            // part, one put in since among them.
            let pieces = |count: Option<&Count>| count.map_or(0, |count| count[1]);
            let from = match *names == NamesIn::Matter && pieces(was) != pieces(now) {
                true => 0,
                false => *number,
            };
            let known = moved.entry(*names).or_insert(from);
            *known = from.min(*known);
        }
        moved
    }

    /// Whether each name of that operation is the same thing counted among what
    /// was `laid` as among what is there now, as it is read with nothing said.
    fn reads_the_same(&self, number: u32, order: &[u32], laid: &Counts, now: &Counts) -> bool {
        let Some(operation) = self.at(number) else {
            return true;
        };
        let counted = |counts: &Counts, one: u32| {
            let count = counts.get(&one).copied();
            (one, count.unwrap_or_default())
        };
        let before = order.iter().copied().filter(|one| *one < number);
        let was: Vec<(u32, Count)> = before.map(|one| counted(laid, one)).collect();
        let names_a_face = operation.names_in() == Some(NamesIn::Matter);
        let is_a_gesture = matches!(operation, Operation::Gesture(_));
        let mut same = true;
        operation.each_rank_named(&mut |kind, rank| {
            let was = thing_at(was.iter().copied(), kind, rank);
            let is_a_piece = names_a_face && kind == 1;
            let there = order.iter().filter(|one| is_a_piece || **one < number);
            let now = thing_at(there.map(|one| counted(now, *one)), kind, rank);
            same &= was == now && (is_a_gesture || was.is_ok());
        });
        same
    }

    /// Where the things each operation lays are counted.
    pub(super) fn counted_in(&self) -> BTreeMap<u32, NamesIn> {
        let counted = self.steps_counted().flat_map(|(names, operations)| {
            let operations = operations.iter();
            operations.map(move |number| (*number, names))
        });
        counted.collect()
    }

    /// Those counts apart, by where they are counted, in the order of the part.
    pub(crate) fn in_the_order_of_the_part(
        &self,
        counts: &Counts,
    ) -> BTreeMap<NamesIn, Vec<(u32, Count)>> {
        let order = self.order_counted_in().into_iter();
        let counted = order.map(|(names, numbers)| {
            let numbers = numbers.into_iter();
            let laid = numbers.filter_map(|number| Some((number, *counts.get(&number)?)));
            (names, laid.collect())
        });
        counted.collect()
    }

    fn order_counted_in(&self) -> BTreeMap<NamesIn, Vec<u32>> {
        let mut order: BTreeMap<NamesIn, Vec<u32>> = BTreeMap::new();
        for (names, operations) in self.steps_counted() {
            order.entry(names).or_default().extend(operations);
        }
        order
    }

    fn steps_counted(&self) -> impl Iterator<Item = (NamesIn, &[u32])> {
        let sketches = self.made(StepKind::Sketch);
        self.steps.iter().filter_map(move |step| {
            let names = match step.kind() {
                kind if kind.is_matter() => NamesIn::Matter,
                StepKind::Sketch => {
                    let opened = step.operations().first()?;
                    NamesIn::Drawing(sketches.binary_search(opened).ok()?)
                }
                _ => return None,
            };
            Some((names, step.operations()))
        })
    }
}

impl Operation {
    /// Every rank it names among what is laid, with the kind it is counted
    /// under: what a drawing holds before anything is laid is left out.
    fn each_rank_named(&self, told: &mut dyn FnMut(usize, usize)) {
        let named = self.as_it_changes();
        for face in named.every_face_named() {
            let (kind, rank) = face_ranked(face);
            told(kind, rank);
        }
        if named.drawing().is_some() {
            let of_itself = Sketch::new(WorkPlane::XY).places();
            named.clone().renamed(&mut |kind, rank| {
                if let Some(past) = rank.checked_sub(of_itself[kind as usize]) {
                    told(kind as usize, past);
                }
                Some(rank)
            });
        }
    }
}
