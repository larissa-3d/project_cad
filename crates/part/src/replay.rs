//! Replaying a history into a part, and what the replay notes on the way: how
//! many elements each operation laid, which steps were raised from each
//! sketch, and when a value written from the variables left the drawing.
//!
//! A value that leaves the drawing — its dimension erased, the trait it
//! measured erased, dropped by a cut, typed again and taken — stops following
//! the variables from that moment: replayed against the table as it stands
//! now, the shape it once set would go on moving with a variable nothing on
//! the drawing shows. Which values went, and when, is only known once the part
//! has been replayed; the history is then replayed again with each of them
//! worked out against the table as it stood when it went — when that comes to
//! another number than the table as it stands.
//!
//! A value the table as it stands cannot give is refused where it is set, and
//! so is never seen leaving. Before anything is decided, it is tried against
//! the table it was written with: that shows whether it leaves, and where.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Range;

use larissa_sketch::Sketch;

use crate::formula::Formula;
use crate::history::{History, Operation, StepKind};
use crate::outcome::Outcome;
use crate::showing::Showing;
use crate::state::PartState;

use reading::{ReadUnder, Reading};

mod laid_by;
mod reading;

/// Which value a replay set: the number of the operation, and the rank of the
/// value among those the operation set — a gesture sets several.
pub(crate) type SetBy = (u32, u32);

/// What a replay notes on the way.
#[derive(Clone, Debug, Default)]
pub(crate) struct Replay {
    /// How many values the operation being replayed has set so far.
    setting: u32,
    /// Every operation that edits a sketch, in the order they replayed.
    pub(crate) laid: Vec<Laid>,
    /// The same for those done since the replay, on the part as it stood.
    drawn: Vec<Laid>,
    /// Every step of matter, by number, with the sketch it was raised from.
    pub(crate) raised: Vec<(u32, usize)>,
    /// Every value set from a calculation, with the calculation.
    written: HashMap<SetBy, Formula>,
    /// Those of them the drawing refused.
    refused: HashSet<SetBy>,
    /// The values written from the variables that left the drawing, with the
    /// number of the operation they went at.
    gone: HashMap<SetBy, u32>,
    /// What the variables came to, for each value that went, as it went.
    pub(crate) superseded: HashMap<SetBy, Vec<f64>>,
    /// The numbers of the operations that opened the sketches, in the order
    /// they were made.
    sketches_made: Vec<u32>,
    /// The same for the sections.
    sections_made: Vec<u32>,
    /// How many edges each blend step was first laid with, by number.
    pub(crate) blends_first_laid: BTreeMap<u32, usize>,
    /// The number of the change in effect of each step changed, by the number
    /// of the step.
    pub(crate) changes_named_by: BTreeMap<u32, u32>,
    /// What some operations were recorded under.
    under: ReadUnder,
    /// What those are read as, where it is not as they were recorded.
    pub(crate) read: BTreeMap<u32, Operation>,
    /// The operations in effect left undone, for something they name is not there.
    pub(crate) waiting: BTreeSet<u32>,
    /// The numbers of the pieces each step of matter parted from faces.
    pub(crate) pieces: Vec<(u32, Range<usize>)>,
}

/// How many of each element, as `Sketch::places` counts them, a sketch held
/// before and after one operation that edits it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Laid {
    pub(crate) number: u32,
    pub(crate) sketch: usize,
    /// The number its own faults are noted under: a circular pattern's, for a
    /// change to it.
    pub(crate) faults_under: u32,
    before: [usize; 6],
    after: [usize; 6],
}

impl Laid {
    /// How many of each element the operation laid, the cuts left out.
    pub(crate) fn count(&self) -> [usize; 5] {
        let [points, segments, circles, arcs, ellipses, _] = self.places();
        [points, segments, circles, arcs, ellipses]
    }

    /// How many of each it laid.
    fn places(&self) -> [usize; 6] {
        std::array::from_fn(|kind| self.after[kind].saturating_sub(self.before[kind]))
    }
}

/// What a sketch holds at one moment of a replay: how many of each element,
/// and which values written from the variables stand on it.
struct Held {
    elements: [usize; 6],
    set: HashSet<SetBy>,
}

impl PartState {
    /// The part a history comes to: replayed once, and again when a value
    /// written from the variables left the drawing under other ones.
    pub fn rebuild(history: &History) -> Self {
        Self::rebuild_showing(history, Showing::default())
    }

    /// The same, the steps of matter applied as `showing` says: for the
    /// part shown rather than the part.
    pub(crate) fn rebuild_showing(history: &History, showing: Showing) -> Self {
        let replayed = |superseded| Self::replayed(history, superseded, showing.clone());
        let once = replayed(HashMap::new());
        let tried = (!once.replay.refused.is_empty()).then(|| {
            let mut tried = once.frozen(history);
            for set in &once.replay.refused {
                tried
                    .entry(*set)
                    .or_insert_with(|| table_before(history, set.0));
            }
            replayed(tried)
        });
        let frozen = tried.as_ref().unwrap_or(&once).frozen(history);
        if frozen.is_empty() {
            return once;
        }
        replayed(frozen)
    }

    /// Every value that left the drawing, with the table as it stood when it
    /// went — kept only where that table gives it another number than the
    /// table as it stands. The same calculation over the same numbers gives
    /// the very same number, so any difference at all is a drawing that would
    /// move.
    fn frozen(&self, history: &History) -> HashMap<SetBy, Vec<f64>> {
        self.replay
            .gone
            .iter()
            .filter_map(|(set, at)| {
                let then = table_before(history, *at);
                let moves = self
                    .replay
                    .written
                    .get(set)
                    .is_none_or(|formula| formula.value(&then) != formula.value(&self.values));
                moves.then_some((*set, then))
            })
            .collect()
    }

    fn replayed(history: &History, superseded: HashMap<SetBy, Vec<f64>>, showing: Showing) -> Self {
        let mut state = Self::default();
        state.replay.superseded = superseded;
        state.replay.sketches_made = history.made(StepKind::Sketch);
        state.replay.sections_made = history.made(StepKind::Section);
        state.replay.blends_first_laid = history.blends_first_laid();
        state.replay.changes_named_by = history.changes_named_by();
        state.read_under(history);
        let reading = Reading::of(history);
        state.showing = showing;
        state.read_variables(history);
        if history.first_size_is_off_the_drawing() {
            state.fix_a_unit_at_a_millimetre();
        }
        // Step by step, each step whole — not in the order things were typed.
        // A corner of a sketch dragged long after an extrusion was raised from
        // it is played with that sketch, so the extrusion is raised again.
        for (number, operation, in_effect) in history.laying_order() {
            if state.stops_at(number) {
                break;
            }
            state.replaying = number;
            state.replay.setting = 0;
            let read = match &reading {
                Some(reading) => state.read_now(history, reading, (operation, in_effect)),
                None => Some(Cow::Borrowed(operation)),
            };
            if let Some(operation) = read {
                let before = operation
                    .edits()
                    .and_then(|sketch| Some((sketch, state.held_by(sketch)?)));
                state.replay_one(&operation);
                state.note(number, &operation, before);
            }
            state.notes_what_moved(number);
        }
        // What is applied from here on is applied live, not replayed.
        state.replaying = 0;
        state.note_broken_variables();
        state
    }

    /// Does an operation, or of a step of matter only what the drawings after it
    /// feel, when they are all that is looked at.
    fn replay_one(&mut self, operation: &Operation) {
        let is_matter = StepKind::opened_by(operation).is_some_and(StepKind::is_matter);
        if !(is_matter && self.showing.drawings_only) {
            self.apply(operation);
        } else if !matches!(operation, Operation::Blend { .. }) {
            self.fix_a_unit_at_a_millimetre();
        }
    }

    /// Applies an operation as it is made, under the number the history is
    /// about to give it: what it breaks or the kernel declines is then named
    /// as a replay would name it, and not by nought.
    pub(crate) fn applied_live(&mut self, number: u32, operation: &Operation) -> Option<Outcome> {
        self.replaying = number;
        self.replay.setting = 0;
        let edited = operation.edits();
        let places = |state: &Self| Some(state.sketches.get(edited?)?.places());
        let before = places(self);
        let outcome = self.apply(operation);
        // One refused gave its number back.
        self.replay.drawn.retain(|laid| laid.number != number);
        if let (Some(sketch), Some(before), Some(after)) = (edited, before, places(self)) {
            self.replay.drawn.push(Laid {
                number,
                sketch,
                faults_under: number,
                before,
                after,
            });
        }
        self.replaying = 0;
        outcome
    }

    /// The numbers of what opened the sketches or the sections, for the ranks of
    /// what is about to be made: `made` as the history finds them.
    pub(crate) fn about_to_make(&mut self, kind: StepKind, made: Vec<u32>) {
        match kind {
            StepKind::Sketch => self.replay.sketches_made = made,
            StepKind::Section => self.replay.sections_made = made,
            _ => {}
        }
    }

    /// The rank the sketch about to be made is named by: its place in the
    /// order the sketches were made, which a step put in among the others
    /// makes another order than the one they replay in. One made live comes
    /// after every other, those undone and kept in the list included.
    pub(crate) fn sketch_being_made(&self) -> usize {
        self.replay
            .sketches_made
            .binary_search(&self.replaying)
            .unwrap_or(self.sketches.len())
    }

    /// The rank the section about to be kept is named by, as a sketch's is.
    pub(crate) fn section_being_made(&self) -> usize {
        self.replay
            .sections_made
            .binary_search(&self.replaying)
            .unwrap_or(self.sections.len())
    }

    /// Lays a sketch just made at its rank. One replayed before sketches made
    /// earlier leaves their places blank until they come.
    pub(crate) fn lay_sketch(&mut self, sketch: Sketch) {
        let at = self.sketch_being_made();
        if self.sketches.len() <= at {
            self.sketches.resize(at + 1, Sketch::new(sketch.plane));
        }
        self.sketches[at] = sketch;
    }

    /// Which value the replay sets next, and what the variables come to for
    /// it: as they stood when it went, or as they stand.
    pub(crate) fn next_value_set(&mut self) -> (SetBy, &[f64]) {
        let set = (self.replaying, self.replay.setting);
        self.replay.setting += 1;
        let values = self.replay.superseded.get(&set).unwrap_or(&self.values);
        (set, values)
    }

    /// Notes a value the replay set from a calculation, and whether the
    /// drawing took it.
    pub(crate) fn note_value_set(&mut self, set: SetBy, written: &Formula, held: bool) {
        if self.replaying == 0 || written.as_number().is_some() {
            return;
        }
        self.replay.written.insert(set, written.clone());
        if !held {
            self.replay.refused.insert(set);
        }
    }

    fn held_by(&self, sketch: usize) -> Option<Held> {
        let drawing = self.sketches.get(sketch)?;
        Some(Held {
            elements: drawing.places(),
            set: drawing
                .dimensions()
                .iter()
                .filter_map(|value| value.set_by)
                .collect(),
        })
    }

    fn note(&mut self, number: u32, operation: &Operation, before: Option<(usize, Held)>) {
        if let Operation::Extrude { sketch, .. } | Operation::Revolve { sketch, .. } = operation {
            self.replay.raised.push((number, *sketch));
        }
        let Some((sketch, before)) = before else {
            return;
        };
        let Some(after) = self.held_by(sketch) else {
            return;
        };
        self.replay.laid.push(Laid {
            number,
            sketch,
            faults_under: match operation {
                Operation::PatternChange(change) => change.laid_by,
                _ => number,
            },
            before: before.elements,
            after: after.elements,
        });
        for went in before.set.difference(&after.set) {
            self.replay.gone.entry(*went).or_insert(number);
        }
    }
}

/// The variables as the changes made before the operation of that number
/// leave them.
fn table_before(history: &History, number: u32) -> Vec<f64> {
    history.table_before(number).values()
}
