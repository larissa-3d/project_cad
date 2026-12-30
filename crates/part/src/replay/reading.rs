//! Reading an operation as the part now numbers its things, where it was
//! recorded under others than what is in effect (`history/layouts.rs`), and
//! leaving out what is out of effect.
//!
//! A rank is taken to the nth thing of the operation that laid it, then to the
//! rank that thing has in the replay under way. A thing not there names nothing:
//! what lays nothing is done to the rest, what lays something waits whole and is
//! said broken, and never is another thing taken instead.
//!
//! What is out lays nothing. A sketch and a section keep their ranks all the
//! same, which count what was made rather than what is laid, with nothing there.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use larissa_sketch::{Sketch, WorkPlane};

use super::Laid;
use crate::broken::Broken;
use crate::history::{Count, Counts, History, NamesIn, Operation, StepKind, thing_at};
use crate::state::PartState;

/// What a history has the replay read, besides its operations.
pub(super) struct Reading<'a> {
    out: BTreeSet<u32>,
    sketches_out: BTreeSet<usize>,
    sections_out: BTreeSet<usize>,
    /// The changes in effect of each step of matter, by its number, each by its
    /// own, the last first.
    changes: BTreeMap<u32, Vec<(u32, &'a Operation)>>,
}

/// What each operation had laid, in the order of the part.
type Laying = Vec<(u32, Count)>;

/// What the operations read otherwise than the history gives were recorded
/// under.
#[derive(Clone, Debug, Default)]
pub(crate) struct ReadUnder {
    layouts: Vec<Laying>,
    of: BTreeMap<u32, usize>,
    /// How the part stood before what it is replayed with, which all the others
    /// are read under.
    stood: Option<AsItStood>,
}

#[derive(Clone, Debug)]
struct AsItStood {
    laid: BTreeMap<NamesIn, Laying>,
    counted: BTreeMap<u32, (NamesIn, Count)>,
    /// What is not read so: out of effect then, or as it was recorded.
    but_for: BTreeSet<u32>,
    /// Where something was laid already in another number: until then, every rank
    /// is as it was.
    moved: BTreeSet<NamesIn>,
}

impl ReadUnder {
    fn of(history: &History) -> Self {
        let mut under = Self {
            stood: AsItStood::of(history),
            ..Self::default()
        };
        let steps = history.steps().iter();
        let in_the_part: Vec<u32> = steps.flat_map(|step| step.operations()).copied().collect();
        for layout in history.layouts() {
            let Some(laid) = &layout.laid else { continue };
            let in_order = in_the_part.iter();
            let in_order = in_order.filter_map(|number| Some((*number, *laid.get(number)?)));
            let at = under.layouts.len();
            under.layouts.push(in_order.collect());
            let recorded = layout.recorded.iter();
            under.of.extend(recorded.map(|number| (*number, at)));
        }
        under
    }

    /// What the one of number `recorded` counts what it names there among;
    /// nothing when that is what is in effect.
    fn counting(&self, recorded: u32, names: NamesIn) -> Option<&Laying> {
        if let Some(layout) = self.of.get(&recorded) {
            return Some(&self.layouts[*layout]);
        }
        let stood = self.stood.as_ref()?;
        let is_moved = stood.moved.contains(&names) && !stood.but_for.contains(&recorded);
        is_moved.then(|| stood.laid.get(&names)).flatten()
    }

    /// Which thing of which operation the one of number `recorded` names so,
    /// `rank` being counted from the first thing any laid: nothing when it was
    /// recorded under what is in effect, and as `Err` how far past all of them.
    pub(super) fn named_by(
        &self,
        recorded: u32,
        names: NamesIn,
        kind: usize,
        rank: usize,
    ) -> Option<Result<(u32, usize), usize>> {
        let laid = self.counting(recorded, names)?.iter().copied();
        let before = laid.filter(|(number, _)| *number < recorded);
        Some(thing_at(before, kind, rank))
    }
}

impl AsItStood {
    fn of(history: &History) -> Option<Self> {
        let stood = history.stood()?;
        let laid = history.in_the_order_of_the_part(&stood.laid);
        let counted = laid.iter().flat_map(|(names, laid)| {
            let laid = laid.iter();
            laid.map(|(number, count)| (*number, (*names, *count)))
        });
        Some(Self {
            counted: counted.collect(),
            laid,
            but_for: stood.out.union(&stood.undisturbed).copied().collect(),
            moved: BTreeSet::new(),
        })
    }

    /// Notes what an operation just laid, against what it had.
    fn compare(&mut self, number: u32, now: Option<(NamesIn, Count)>) {
        let nothing = Count::default();
        let was = self.counted.get(&number).copied();
        let count = |laid: Option<(NamesIn, Count)>| laid.map_or(nothing, |(_, count)| count);
        if count(was) != count(now)
            && let Some((names, _)) = now.or(was)
        {
            self.moved.insert(names);
        }
    }
}

/// Something an operation cannot do without is not there.
struct Waits;

/// An operation as it reads; nothing when none is left of what it was done to.
type Read<'a> = Result<Option<Cow<'a, Operation>>, Waits>;

impl<'a> Reading<'a> {
    /// Nothing for a history whose every name is read as it stands.
    pub(super) fn of(history: &'a History) -> Option<Self> {
        if history.is_read_as_recorded() && history.stood().is_none() {
            return None;
        }
        let out = |kind: StepKind| {
            let made = history.made(kind).into_iter().enumerate();
            let out = made.filter(|(_, number)| !history.is_in_effect(*number));
            out.map(|(rank, _)| rank).collect()
        };
        let numbers = history.numbers().iter().copied();
        Some(Self {
            out: numbers
                .filter(|number| !history.is_in_effect(*number))
                .collect(),
            sketches_out: out(StepKind::Sketch),
            sections_out: out(StepKind::Section),
            changes: history.every_change_in_effect(),
        })
    }
}

impl PartState {
    pub(crate) fn read_under(&mut self, history: &History) {
        self.replay.under = ReadUnder::of(history);
    }

    /// Holds what the operation of that number just laid against what it had laid
    /// when the part stood as it did.
    pub(super) fn notes_what_moved(&mut self, number: u32) {
        let Some(stood) = &mut self.replay.under.stood else {
            return;
        };
        let last = |laid: Option<&(u32, Range<usize>)>| {
            let laid = laid.filter(|(by, _)| *by == number);
            laid.map(|(_, laid)| laid.len())
        };
        let faces = last(self.made.last());
        let drawn = self.replay.laid.last().filter(|laid| laid.number == number);
        let now = match (faces, drawn) {
            (Some(faces), _) => {
                let pieces = last(self.replay.pieces.last()).unwrap_or_default();
                Some((NamesIn::Matter, [faces, pieces, 0, 0, 0, 0]))
            }
            (None, Some(laid)) => Some((NamesIn::Drawing(laid.sketch), laid.places())),
            (None, None) => None,
        };
        stood.compare(number, now);
    }

    /// The operation of that number as it is to be done now; nothing when it is
    /// out or waits, which leaves what it would have been.
    pub(super) fn read_now<'a>(
        &mut self,
        history: &'a History,
        reading: &Reading<'a>,
        (operation, in_effect): (&'a Operation, bool),
    ) -> Option<Cow<'a, Operation>> {
        let number = self.replaying;
        if !in_effect {
            self.leave_blank(operation);
            return None;
        }
        let changes = reading.changes.get(&number);
        for (change, to) in changes.into_iter().flatten() {
            match self.read(reading, *change, to) {
                Ok(Some(read)) => {
                    self.replay.changes_named_by.insert(number, *change);
                    return Some(self.noted(read));
                }
                _ => self.broke(Broken::Operation(*change)),
            }
        }
        self.replay.changes_named_by.remove(&number);
        let raised = match changes {
            Some(_) => history.at(number)?,
            None => operation,
        };
        match self.read(reading, number, raised) {
            Ok(Some(read)) => {
                if changes.is_some() {
                    self.replay.read.insert(number, raised.clone());
                }
                return Some(self.noted(read));
            }
            Ok(None) => {
                self.replay.waiting.insert(number);
            }
            // The kernel says itself that the edges it is given are not there, and
            // numbers what follows as if they were.
            Err(Waits) if matches!(raised, Operation::Blend { .. }) => {
                return Some(Cow::Borrowed(raised));
            }
            Err(Waits) => {
                self.replay.waiting.insert(number);
                self.broke(Broken::Operation(number));
                if StepKind::opened_by(operation).is_some_and(StepKind::is_matter) {
                    self.raising(|_| {});
                }
            }
        }
        None
    }

    /// Keeps what was read another way than it was recorded, to be shown so.
    fn noted<'a>(&mut self, read: Cow<'a, Operation>) -> Cow<'a, Operation> {
        if let Cow::Owned(read) = &read {
            self.replay.read.insert(self.replaying, read.clone());
        }
        read
    }

    /// Lays nothing where a sketch or a section out of effect was made.
    fn leave_blank(&mut self, operation: &Operation) {
        match operation {
            Operation::CreateSketch { plane, .. }
            | Operation::CreateSketchOnSection { plane, .. } => {
                self.lay_sketch(Sketch::new(*plane))
            }
            Operation::SaveSection(asked) => self.lay_no_section(asked),
            _ => {}
        }
    }

    fn read<'a>(&self, reading: &Reading, recorded: u32, operation: &'a Operation) -> Read<'a> {
        let sketch = operation.drawing();
        let section = match operation {
            Operation::EditSection { section, .. } | Operation::DeleteSection { section } => {
                Some(section)
            }
            _ => None,
        };
        let changes_none = |operation: &Operation| match operation {
            Operation::PatternChange(change) => {
                let by = &change.laid_by;
                reading.out.contains(by) || self.replay.waiting.contains(by)
            }
            _ => false,
        };
        if sketch.is_some_and(|sketch| reading.sketches_out.contains(&sketch))
            || section.is_some_and(|section| reading.sections_out.contains(section))
            || changes_none(operation)
        {
            return match operation.is_done_to_the_rest() {
                true => Ok(None),
                false => Err(Waits),
            };
        }
        let names = sketch.map_or(NamesIn::Matter, NamesIn::Drawing);
        if self.replay.under.counting(recorded, names).is_none() {
            return Ok(Some(Cow::Borrowed(operation)));
        }
        if let Operation::Blend { edges, .. } = operation {
            let mut sides = edges.iter().flat_map(|edge| &edge.between);
            let is_there = |side: &Vec<u32>| {
                let mut faces = side.iter();
                faces.any(|face| self.face_named_by(*face as usize, recorded).is_some())
            };
            return match sides.all(is_there) {
                true => Ok(Some(Cow::Borrowed(operation))),
                false => Err(Waits),
            };
        }
        let Some(sketch) = sketch else {
            return Ok(Some(Cow::Borrowed(operation)));
        };
        let is_a_gesture = matches!(operation, Operation::Gesture(_));
        let read = operation.clone().renamed(&mut |kind, rank| {
            self.element_named_by((recorded, is_a_gesture), sketch, kind as usize, rank)
        });
        match read {
            Some(read) => Ok(Some(Cow::Owned(read))),
            None if operation.is_done_to_the_rest() => Ok(None),
            None => Err(Waits),
        }
    }

    /// The rank an element of that sketch has now. A gesture also names what it
    /// has just laid itself.
    fn element_named_by(
        &self,
        (recorded, is_a_gesture): (u32, bool),
        sketch: usize,
        kind: usize,
        rank: usize,
    ) -> Option<usize> {
        // What a drawing holds before anything is laid is always there.
        let Some(past) = rank.checked_sub(Sketch::new(WorkPlane::XY).places()[kind]) else {
            return Some(rank);
        };
        let names = NamesIn::Drawing(sketch);
        match self.replay.under.named_by(recorded, names, kind, past)? {
            Ok((number, nth)) => {
                let laid = self.replay.laid.iter();
                let mut laid = laid.filter(|laid| laid.number == number && laid.sketch == sketch);
                laid.next()?.rank_of(kind, nth)
            }
            Err(past) if is_a_gesture => Some(self.sketches.get(sketch)?.places()[kind] + past),
            Err(_) => None,
        }
    }

    /// The same for a face, `Some(None)` when it is gone; nothing when it was
    /// recorded under what is in effect. `kind` is nought for a face a step
    /// made, `rank` counted from the first; one for a piece parted from one.
    pub(crate) fn face_read_as(
        &self,
        recorded: u32,
        kind: usize,
        rank: usize,
    ) -> Option<Option<usize>> {
        let under = &self.replay.under;
        let named = under.named_by(recorded, NamesIn::Matter, kind, rank)?;
        let Ok((number, nth)) = named else {
            return Some(None);
        };
        let laid = match kind {
            0 => self.made.iter().find(|(by, _)| *by == number),
            _ => self.replay.pieces.iter().find(|(by, _)| *by == number),
        };
        let laid = laid.map(|(_, laid)| laid.clone());
        Some(laid.and_then(|mut laid| laid.nth(nth)))
    }

    /// How many things each operation listed laid: elements of its drawing, or
    /// the faces a step of matter made and the pieces it parted from them. What
    /// was folded into a gesture since is counted with it. Nothing for a part that
    /// was read rather than replayed, nor for one replayed in part.
    pub(crate) fn counted(&self, listed: &[u32]) -> Option<Counts> {
        if self.broken_unread || self.showing.stops_at.is_some() {
            return None;
        }
        let mut counts = Counts::new();
        for laid in self.replay.laid.iter().chain(&self.replay.drawn) {
            let folded_in = listed.partition_point(|number| *number <= laid.number);
            let Some(number) = folded_in.checked_sub(1).map(|at| listed[at]) else {
                continue;
            };
            let count = counts.entry(number).or_default();
            for (count, laid) in count.iter_mut().zip(laid.places()) {
                *count += laid;
            }
        }
        for (kind, laid) in [&self.made, &self.replay.pieces].into_iter().enumerate() {
            for (number, laid) in laid {
                counts.entry(*number).or_default()[kind] = laid.len();
            }
        }
        counts.retain(|_, count| *count != Count::default());
        Some(counts)
    }
}

impl Laid {
    /// The rank of the nth of that kind it laid, if it laid as many.
    fn rank_of(&self, kind: usize, nth: usize) -> Option<usize> {
        (self.before[kind]..self.after[kind]).nth(nth)
    }
}
