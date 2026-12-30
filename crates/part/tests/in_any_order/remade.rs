//! The part made anew with what is in effect and nothing else, each operation
//! naming the very things it was recorded on: what the part two work on is held
//! to.
//!
//! A thing is said by the operation that laid it and the how-manieth it laid. It
//! is never read off the part under test: the ranks come from counting what each
//! operation lays as the part is made anew.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use larissa_part::{Operation, PartDocument, VariableChange, VariableId};

use super::naming::{ELEMENTS, Kind, Said, is_done_to_the_rest, renamed};
use crate::two_at_work::{an_empty_part, reopened};

/// The `nth` of that kind the operation numbered `by` laid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Thing {
    pub kind: Kind,
    pub by: u32,
    pub nth: usize,
}

/// An operation as it was recorded, and what each of its names was of.
#[derive(Clone, Debug)]
pub struct Recorded {
    pub number: u32,
    pub operation: Operation,
    pub names: Vec<Thing>,
    /// How many of each kind it laid when it was recorded.
    pub laid: BTreeMap<Kind, usize>,
}

impl Recorded {
    fn adds_a_variable(&self) -> bool {
        use VariableChange::Added;
        matches!(self.operation, Operation::Variable(Added { .. }))
    }

    /// The step it is replayed in, by the number that opened it; the variables
    /// before any.
    fn step(&self) -> u32 {
        match &self.operation {
            Operation::Variable(_) => 0,
            Operation::CreateSketch { .. }
            | Operation::CreateSketchOnSection { .. }
            | Operation::SaveSection(_)
            | Operation::Extrude { .. }
            | Operation::Blend { .. } => self.number,
            Operation::Gesture(_) => {
                let sketch = self.names.iter().find(|name| name.kind == Kind::Sketch);
                sketch.expect("a gesture in a drawing").by
            }
            _ => self.names[0].by,
        }
    }
}

#[derive(Clone, Default)]
struct Layout {
    /// What each rank is, by the sketch for an element, by nought for the rest.
    things: HashMap<(usize, Kind), Vec<Thing>>,
}

impl Layout {
    fn lay(&mut self, at: (usize, Kind), by: u32, up_to: usize) -> usize {
        let laid = self.things.entry(at).or_default();
        let before = laid.iter().filter(|thing| thing.by == by).count();
        let missing = up_to.saturating_sub(laid.len());
        let kind = at.1;
        laid.extend((before..before + missing).map(|nth| Thing { kind, by, nth }));
        missing
    }

    fn rank_of(&self, sketch: usize, thing: Thing) -> Option<usize> {
        let of = match thing.kind.is_an_element() {
            true => sketch,
            false => 0,
        };
        let laid = self.things.get(&(of, thing.kind))?;
        laid.iter().position(|one| *one == thing)
    }
}

pub struct Remade {
    pub part: PartDocument,
    layout: Layout,
    /// The number each operation has there.
    numbers: BTreeMap<u32, u32>,
    pub laid: BTreeMap<u32, BTreeMap<Kind, usize>>,
    /// What names something that is not there, and has to be said broken.
    pub waiting: BTreeSet<u32>,
    /// What there may be nothing to say of: it lays nothing, or its drawing is
    /// gone with it.
    pub nothing_to_say: BTreeSet<u32>,
    /// The blends of an edge some of whose faces, or of those at its ends, are
    /// not there: the edge may be found, or not.
    pub partly: BTreeSet<u32>,
    /// The drawings whose face or section is not there.
    adrift: BTreeSet<usize>,
}

impl Remade {
    fn empty() -> Self {
        Self {
            part: an_empty_part(),
            layout: Layout::default(),
            numbers: BTreeMap::new(),
            laid: BTreeMap::new(),
            waiting: BTreeSet::new(),
            nothing_to_say: BTreeSet::new(),
            partly: BTreeSet::new(),
            adrift: BTreeSet::new(),
        }
    }

    /// Step by step, in the order they are replayed: every name is of a thing as
    /// it stands when it is met, and none moves afterwards.
    pub fn step_by_step(
        recorded: &[Recorded],
        in_effect: &[u32],
        left_out: &BTreeSet<u32>,
    ) -> Self {
        let mut kept: Vec<&Recorded> = recorded
            .iter()
            .filter(|one| !left_out.contains(&one.number))
            .filter(|one| in_effect.contains(&one.number) || one.adds_a_variable())
            .collect();
        kept.sort_by_key(|one| (one.step(), one.number));
        let mut remade = Self::empty();
        for one in kept {
            let layout = remade.layout.clone();
            remade.records(one, &layout, in_effect);
        }
        remade
    }

    /// In the order they were done, by one hand that never undid anything: what
    /// a rank moved by a later change of an earlier step, today and with no model
    /// at work, does to the names after it. Each name is said by the rank its
    /// thing had as it was named.
    pub fn in_the_order_done(recorded: &[Recorded], in_effect: &[u32]) -> Self {
        let mut remade = Self::empty();
        for (place, one) in recorded.iter().enumerate() {
            if !in_effect.contains(&one.number) && !one.adds_a_variable() {
                continue;
            }
            let then = Self::step_by_step(&recorded[..place], in_effect, &BTreeSet::new());
            remade.records(one, &then.layout, in_effect);
        }
        remade
    }

    fn records(&mut self, one: &Recorded, layout: &Layout, in_effect: &[u32]) {
        let (said, found) = self.said_here(one, layout);
        let is_a_blend = matches!(one.operation, Operation::Blend { .. });
        if is_a_blend && found < one.names.len() {
            self.partly.insert(one.number);
        }
        let operation = match said {
            Some(operation) => operation,
            None => match self.where_it_was(one) {
                Some(adrift) => {
                    self.adrift.insert(self.part.sketches().len());
                    adrift
                }
                None => return self.leaves_out(one, layout),
            },
        };
        let (sketch, faces) = (self.edited(&operation), self.part.body().faces_end());
        let number = self.part.history.next_number();
        self.part.apply(operation);
        if self.part.history.next_number() == number {
            // Refused here, it does nothing there either.
            self.nothing_to_say.insert(one.number);
            return;
        }
        self.numbers.insert(one.number, number);
        self.counts(one, sketch, faces);
        if one.adds_a_variable() && !in_effect.contains(&one.number) {
            // What was written from it keeps the value it had, as from one
            // erased.
            let there = self.layout.things[&(0, Kind::Variable)].len();
            let variable = VariableId(there - 1);
            let erased = VariableChange::Erased { variable };
            self.part.apply(Operation::Variable(erased));
        }
    }

    /// The operation with the ranks its things have here, and how many of them
    /// have one.
    fn said_here(&self, one: &Recorded, layout: &Layout) -> (Option<Operation>, usize) {
        let mut names = one.names.iter();
        let (mut sketch, mut found) = (0, 0);
        let mut said = |_: Kind, _: usize| {
            let thing = names.next().expect("as many names as it was recorded with");
            if thing.kind == Kind::Operation {
                let here = *self.numbers.get(&thing.by)?;
                found += 1;
                return Some(here as usize);
            }
            let rank = layout.rank_of(sketch, *thing)?;
            found += 1;
            if thing.kind == Kind::Sketch {
                sketch = rank;
            }
            Some(rank)
        };
        let said = renamed(&one.operation, &mut Said(&mut said));
        (said, found)
    }

    /// A drawing whose face or section is gone stays where it was laid.
    fn where_it_was(&self, one: &Recorded) -> Option<Operation> {
        match &one.operation {
            Operation::CreateSketch { plane, .. }
            | Operation::CreateSketchOnSection { plane, .. } => Some(Operation::CreateSketch {
                plane: *plane,
                on: None,
            }),
            _ => None,
        }
    }

    fn leaves_out(&mut self, one: &Recorded, layout: &Layout) {
        let drawn_in = one.names.iter().find(|name| name.kind == Kind::Sketch);
        let its_drawing_is_gone =
            drawn_in.is_some_and(|sketch| layout.rank_of(0, *sketch).is_none());
        let changes_what_is_gone = matches!(
            one.operation,
            Operation::MovePoint { .. }
                | Operation::MoveSegment { .. }
                | Operation::ResizeCircle { .. }
                | Operation::ResizeArc { .. }
                | Operation::ResizeEllipse(_)
                | Operation::CutChange(_)
                | Operation::EditMatter { .. }
                | Operation::EditSection { .. }
                | Operation::DeleteSection { .. }
                | Operation::Variable(_)
        );
        let list = match changes_what_is_gone
            || is_done_to_the_rest(&one.operation)
            || (its_drawing_is_gone && !matches!(one.operation, Operation::Extrude { .. }))
        {
            true => &mut self.nothing_to_say,
            false => &mut self.waiting,
        };
        list.insert(one.number);
    }

    fn edited(&self, operation: &Operation) -> Option<usize> {
        let mut found = None;
        let mut said = |kind: Kind, rank: usize| {
            if kind == Kind::Sketch && found.is_none() {
                found = Some(rank);
            }
            Some(rank)
        };
        renamed(operation, &mut Said(&mut said));
        found
    }

    /// Notes what it laid: whatever is there that was not.
    fn counts(&mut self, one: &Recorded, edited: Option<usize>, faces: usize) {
        let by = one.number;
        let mut laid: BTreeMap<Kind, usize> = BTreeMap::new();
        let sketches = self.part.sketches().len();
        let made = self.layout.lay((0, Kind::Sketch), by, sketches);
        let drawn_in = match made {
            0 => edited,
            _ => Some(sketches - 1),
        };
        if let Some(sketch) = drawn_in {
            let places = self.part.sketches()[sketch].places();
            for (kind, places) in ELEMENTS.into_iter().zip(places) {
                laid.insert(kind, self.layout.lay((sketch, kind), by, places));
            }
        }
        let opened = [
            (
                Kind::Section,
                matches!(one.operation, Operation::SaveSection(_)),
            ),
            (Kind::Variable, one.adds_a_variable()),
        ];
        for (kind, opens) in opened {
            let there = self.layout.things.get(&(0, kind)).map_or(0, Vec::len);
            self.layout.lay((0, kind), by, there + usize::from(opens));
        }
        let end = self.part.body().faces_end();
        match one.operation {
            Operation::EditMatter { .. } => {
                // The faces are those of what it changes, which was the last.
                let raised = one.names[0].by;
                let all = self.layout.things.entry((0, Kind::Face)).or_default();
                all.retain(|thing| thing.by != raised);
                let faces = self.layout.lay((0, Kind::Face), raised, end);
                self.laid
                    .entry(raised)
                    .or_default()
                    .insert(Kind::Face, faces);
            }
            _ if end > faces => {
                laid.insert(Kind::Face, self.layout.lay((0, Kind::Face), by, end));
            }
            _ => {}
        }
        self.laid.insert(by, laid);
    }

    /// What each rank said on this part is of.
    pub fn thing_at(&self, sketch: usize, kind: Kind, rank: usize) -> Option<Thing> {
        if kind == Kind::Operation {
            let mut numbers = self.numbers.iter();
            let (by, _) = numbers.find(|(_, here)| **here as usize == rank)?;
            return Some(Thing {
                kind,
                by: *by,
                nth: 0,
            });
        }
        let of = match kind.is_an_element() {
            true => sketch,
            false => 0,
        };
        self.layout.things.get(&(of, kind))?.get(rank).copied()
    }

    pub fn rank_of(&self, sketch: usize, thing: Thing) -> Option<usize> {
        self.layout.rank_of(sketch, thing)
    }

    /// Opened again, so that nothing is left of how it was made.
    pub fn at_rest(&self) -> PartDocument {
        reopened(&self.part)
    }

    /// The numbers said broken, as the part under test has them.
    pub fn broken(&self) -> BTreeSet<u32> {
        let broken = self.part.broken_steps();
        let numbers = self.numbers.iter();
        let broken = numbers.filter(|(_, here)| broken.contains(here));
        broken.map(|(number, _)| *number).collect()
    }

    pub fn adrift(&self) -> BTreeSet<usize> {
        let sketches = 0..self.part.sketches().len();
        let lost = sketches.filter(|sketch| self.part.is_adrift(*sketch));
        lost.chain(self.adrift.iter().copied()).collect()
    }
}
