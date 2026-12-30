//! Whether something a model just did is what the user undid of a model's work.
//!
//! The two are the same when they read alike, each name said by the thing it
//! names: the nth thing of the operation that laid it, and not the rank, which
//! moves as soon as an earlier step lays another number of things. A drawing is
//! the same one when it is laid at the same place. Nothing is replayed for it.

use std::mem::discriminant;

use larissa_sketch::{Sketch, WorkPlane};

use super::layouts::{Counted, Layout, Under};
use super::settling::Thing;
use super::{
    Author, Count, FaceAnchor, History, NamesIn, Operation, Out, StepKind, face_ranked, thing_at,
};
use crate::state::PartState;

/// Where a sketch is laid: on a plane, a face or a section.
type Opening = (Option<WorkPlane>, Option<FaceAnchor>, Option<usize>);

/// Reads operations with the things they name said one way for them all.
struct ByItsThings<'a> {
    history: &'a History,
    part: &'a PartState,
    /// Each thing named so far, of its kind: its place here is what it is said by.
    named: Vec<(usize, Thing)>,
}

impl History {
    /// Whether that operation is a model's, and the user took it out of effect.
    pub(crate) fn is_taken_out_by_the_user(&self, number: u32) -> bool {
        let by_the_user = match self.out.get(&number) {
            Some(Out::ForGoodByTheUser | Out::TakenBack) => true,
            Some(out) => out.undone_by() == Some(Author::User),
            None => false,
        };
        by_the_user && self.by_a_model.contains(&number)
    }

    /// The last of a model's operations the user took out that the one of that
    /// number does again, `part` being the part with it. To open a sketch does
    /// nothing again: what is drawn there may.
    pub(crate) fn taken_out_alike(&self, done: u32, part: &PartState) -> Option<u32> {
        let operation = self.at(done)?;
        if self.out.is_empty() || StepKind::opened_by(operation) == Some(StepKind::Sketch) {
            return None;
        }
        let out = self.out.keys().rev().copied();
        let mut alike = out.filter(|number| {
            let same_kind = |out: &Operation| discriminant(out) == discriminant(operation);
            self.is_taken_out_by_the_user(*number) && self.at(*number).is_some_and(same_kind)
        });
        let last = alike.next()?;
        let mut reads = ByItsThings {
            history: self,
            part,
            named: Vec::new(),
        };
        let again = reads.read(done)?;
        let mut alike = std::iter::once(last).chain(alike);
        alike.find(|number| reads.is_alike(*number, &again))
    }

    /// What the file says of a model's work the user took out, for it to be known
    /// again: what it was recorded under, as soon as anything counted there may be
    /// otherwise once the part is opened. That is what was done since, and what
    /// was done before it and is in effect no more, or was not then.
    pub(super) fn what_was_taken_out_from(&self) -> Vec<Layout> {
        let mut out = self.out.keys().copied();
        if !out.any(|number| self.is_taken_out_by_the_user(number)) {
            return Vec::new();
        }
        let disturbers = self.disturbers();
        let known = self.remembered.0.iter();
        let known = known.filter(|(number, _)| self.is_taken_out_by_the_user(**number));
        let known = known.filter_map(|(number, Counted { out, laid })| {
            let names = self.at(*number)?.names_in()?;
            let out_now = self.out.keys().copied();
            let is_needed = self.bearing_on(*number, names, out_now) != *out
                || self.may_count_otherwise(&disturbers, *number, names);
            let out = out.clone();
            is_needed.then(|| (*number, Under { names, out }, Some(laid.clone())))
        });
        self.grouped(known.collect())
    }

    /// What the operations before that one had laid there as it was recorded, when
    /// that is known to be otherwise than as the part stands.
    fn laid_under(&self, number: u32, names: NamesIn) -> Option<Vec<(u32, Count)>> {
        let mut said = self.layouts.iter();
        let said = said.find(|layout| layout.recorded.contains(&number));
        let said = said.and_then(|layout| layout.laid.as_ref());
        let known = self.remembered.0.get(&number);
        let laid = said.or_else(|| known.map(|counted| &counted.laid))?;
        self.in_the_order_of_the_part(laid).remove(&names)
    }
}

impl ByItsThings<'_> {
    fn is_alike(&mut self, out: u32, again: &Operation) -> bool {
        let Some(read) = self.read(out) else {
            return false;
        };
        match (read.drawing_named(), again.drawing_named()) {
            (Some(one), Some(other)) => {
                (one == other || self.is_laid_alike(one, other))
                    && read == again.clone().in_the_sketch(one)
            }
            _ => read == *again,
        }
    }

    fn is_laid_alike(&mut self, one: usize, other: usize) -> bool {
        let opening = self.opening(one);
        opening.is_some() && opening == self.opening(other)
    }

    fn opening(&mut self, sketch: usize) -> Option<Opening> {
        let opened = self.history.made(StepKind::Sketch).get(sketch).copied()?;
        Some(match self.read(opened)? {
            // The plane is where the face was then.
            Operation::CreateSketch { on: Some(on), .. } => (None, Some(on), None),
            Operation::CreateSketch { plane, .. } => (Some(plane), None, None),
            Operation::CreateSketchOnSection { section, .. } => (None, None, Some(section)),
            _ => return None,
        })
    }

    fn read(&mut self, number: u32) -> Option<Operation> {
        let operation = self.history.at(number)?.clone();
        let Some(names) = operation.names_in() else {
            return Some(operation);
        };
        let laid = self.laid_before(number, names);
        let mut said = |kind: usize, rank: usize| {
            let thing = (
                kind,
                thing_at(laid[kind.min(1)].iter().copied(), kind, rank),
            );
            let known = self.named.iter().position(|named| *named == thing);
            known.unwrap_or_else(|| {
                self.named.push(thing);
                self.named.len() - 1
            })
        };
        match names {
            NamesIn::Matter => Some(operation.with_its_faces(&mut |face| {
                let (kind, rank) = face_ranked(face);
                said(kind, rank)
            })),
            NamesIn::Drawing(_) => {
                operation.renamed(&mut |kind, rank| Some(said(kind as usize, rank)))
            }
        }
    }

    /// What was laid there before that operation, as it counts what it names:
    /// the first kind apart, for a piece of a face is numbered after those of
    /// every step before it in the part, one put in since among them.
    fn laid_before(&self, number: u32, names: NamesIn) -> [Vec<(u32, Count)>; 2] {
        let now = self.part.laid_there(names, self.history.numbers());
        let of_itself = match names {
            NamesIn::Matter => Count::default(),
            NamesIn::Drawing(_) => Sketch::new(WorkPlane::XY).places(),
        };
        // A part opened on its cached geometry does not know what laid what: its
        // ranks are all there is to go by.
        let is_known = !now
            .iter()
            .any(|(by, count)| *by == 0 && *count != of_itself);
        let before = |laid: &[(u32, Count)]| {
            let laid = laid.iter().filter(|(by, _)| *by < number);
            laid.copied().collect::<Vec<_>>()
        };
        match self.history.laid_under(number, names).filter(|_| is_known) {
            Some(mut laid) => {
                laid.insert(0, (0, of_itself));
                let laid = before(&laid);
                [laid.clone(), laid]
            }
            None if names == NamesIn::Matter => [before(&now), now],
            None => {
                let laid = before(&now);
                [laid.clone(), laid]
            }
        }
    }
}
