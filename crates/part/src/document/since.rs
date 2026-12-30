//! What the last thing done to a part did further on: what no longer holds, and
//! what became of the areas the steps of matter stand on.
//!
//! A step holds its areas by the curves around them. A drawing changed under it
//! may enclose others that no step takes, lose some, or give the step the area
//! across a curve instead of its own; the step says none of it.

use std::borrow::Cow;
use std::collections::BTreeSet;

use larissa_sketch::{Area, Region};

use super::{PartDocument, Use};
use crate::broken::Broken;
use crate::history::Operation;
use crate::nothing_raised::same_matter;
use crate::state::PartState;
use crate::variables::{VariableChange, VariableId};

/// What was done last did besides, against the part before it.
#[derive(Clone, Debug, PartialEq)]
pub struct Since {
    /// What no longer holds that held: later steps left with a size or areas
    /// they cannot use, a face or elements gone from under them. A step that
    /// goes on with some of its areas is not among them.
    pub broken: Vec<Broken>,
    /// The steps of matter whose areas are not what they were.
    pub areas: Vec<AreasSince>,
    /// Whether it changed what the matter stands on: a drawing some of it is
    /// raised from, a variable under it, or the matter itself.
    pub under_matter: bool,
}

/// What became of the areas one step of matter stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AreasSince {
    /// The number of its operation.
    pub step: u32,
    /// How many areas of its drawing it does not take, when it took them all.
    pub left_out: usize,
    /// How many of its areas the drawing no longer encloses.
    pub lost: usize,
    /// How many of its areas are now others, which the same curves bound.
    pub swapped: usize,
    /// How many it still stands on.
    pub standing: usize,
}

/// A step that raises or turns areas, as it stands.
struct Raised<'a> {
    step: u32,
    sketch: usize,
    areas: &'a [Area],
}

impl PartDocument {
    /// Whether nothing was done to the part since `before`: nothing recorded
    /// nor undone, no section shown or hidden by hand. What it carries for the
    /// library, its picture, is not asked.
    pub fn is_unchanged_since(&self, before: &Self) -> bool {
        self.history == before.history && self.section_choices == before.section_choices
    }

    /// What the last thing done to this part did besides, `before` being the
    /// same part before it.
    pub fn since(&self, before: &Self) -> Since {
        let last = self.history.last_in_effect().next();
        let last = last.map(|(_, operation)| operation);
        let raised = self.steps_raising();
        let edited = last.and_then(Operation::edits);
        let variable = match last {
            Some(Operation::Variable(VariableChange::Edited { variable, .. })) => Some(*variable),
            _ => None,
        };
        let under: Vec<&Raised> = raised
            .iter()
            .filter(|raised| variable.is_some() || edited == Some(raised.sketch))
            .collect();
        // Work landing in an earlier step had the whole part replayed, and a
        // part opened on its cached geometry has noted nothing to compare, nor
        // what its curves became.
        let unread = before.state.broken_unread && !under.is_empty();
        let was = match self.history.last_is_at_the_end() && !unread {
            true => Cow::Borrowed(&before.state),
            false => Cow::Owned(PartState::rebuild(&before.history)),
        };
        let mut broken = self.state.broken_since(&was);
        let areas = self.areas_since(before, &was, &under);
        for found in areas.iter().filter(|found| found.lost > 0) {
            let step = Broken::Operation(found.step);
            match found.standing {
                0 if broken.contains(&step) => {}
                0 => broken.push(step),
                _ => broken.retain(|noted| *noted != step),
            }
        }
        let revalued = variable.is_some_and(|variable| {
            let value = |state: &PartState| state.values.get(variable.0).copied();
            value(&self.state) != value(&was) && self.is_under_matter(variable, &raised)
        });
        let drawn_under = edited.is_some() && !under.is_empty();
        let changed = || !same_matter(was.body.volume(), self.state.body.volume());
        Since {
            broken,
            areas,
            under_matter: drawn_under || revalued || changed(),
        }
    }

    fn steps_raising(&self) -> Vec<Raised<'_>> {
        self.history
            .replay_order()
            .into_iter()
            .filter_map(
                |(step, operation)| match self.read_as(step).unwrap_or(operation) {
                    Operation::Extrude { sketch, areas, .. }
                    | Operation::Revolve { sketch, areas, .. } => Some(Raised {
                        step,
                        sketch: *sketch,
                        areas,
                    }),
                    _ => None,
                },
            )
            .collect()
    }

    /// Whether matter is made from what that variable is written in, directly
    /// or through other variables.
    fn is_under_matter(&self, variable: VariableId, raised: &[Raised]) -> bool {
        let is_raised = |sketch: usize| raised.iter().any(|step| step.sketch == sketch);
        self.uses_of(variable).into_iter().any(|used| match used {
            Use::Variable(other) => self.is_under_matter(other, raised),
            Use::Dimension { sketch, .. } => is_raised(sketch),
            Use::Operation(number) => match self.raised_as(number) {
                Some(
                    Operation::Extrude { .. } | Operation::Revolve { .. } | Operation::Blend { .. },
                ) => true,
                Some(operation) => operation.edits().is_some_and(is_raised),
                None => false,
            },
        })
    }

    fn areas_since(&self, before: &Self, was: &PartState, under: &[&Raised]) -> Vec<AreasSince> {
        let sketches: BTreeSet<usize> = under.iter().map(|raised| raised.sketch).collect();
        let regions_of = |state: &PartState, sketch: usize| {
            let drawing = state.sketches.get(sketch);
            drawing.map(|drawing| drawing.regions()).unwrap_or_default()
        };
        sketches
            .into_iter()
            .flat_map(|sketch| {
                let (then, now) = (regions_of(was, sketch), regions_of(&self.state, sketch));
                under
                    .iter()
                    .filter(|raised| raised.sketch == sketch)
                    // One the change itself put on other areas is not told.
                    .filter(|raised| before.raised_as(raised.step) == self.raised_as(raised.step))
                    .map(|raised| became(raised, (was, &then), (&self.state, &now)))
                    .collect::<Vec<_>>()
            })
            .filter(|found| found.left_out + found.lost + found.swapped > 0)
            .collect()
    }
}

/// A part and the areas one of its drawings encloses.
type Seen<'a> = (&'a PartState, &'a [Region]);

fn became(raised: &Raised, before: Seen, after: Seen) -> AreasSince {
    let ranks = |(state, regions): Seen| -> Vec<Option<usize>> {
        raised
            .areas
            .iter()
            .map(|area| state.area_rank(raised.sketch, area, regions))
            .collect()
    };
    let (stood, stand) = (ranks(before), ranks(after));
    let taken =
        |ranks: &[Option<usize>]| -> BTreeSet<usize> { ranks.iter().copied().flatten().collect() };
    let (took, takes) = (taken(&stood), taken(&stand));
    let took_all = !took.is_empty() && took.len() == before.1.len();
    let pairs = || stood.iter().zip(&stand);
    AreasSince {
        step: raised.step,
        left_out: match took_all && !takes.is_empty() {
            true => after.1.len() - takes.len(),
            false => 0,
        },
        lost: pairs()
            .filter(|(then, now)| then.is_some() && now.is_none())
            .count(),
        swapped: raised
            .areas
            .iter()
            .zip(pairs())
            .filter(|(area, (then, now))| {
                then.zip(**now).is_some_and(|(then, now)| {
                    is_another(raised.sketch, area, (before, then), (after, now), &takes)
                })
            })
            .count(),
        standing: takes.len(),
    }
}

/// Whether the area a name answers to now is another than the one it answered
/// to: on the other side of a curve bounding both, where the name is also that
/// of the one it was, or of the one it is. With no two areas to tell apart, it
/// is the drawing that turned over, and the area with it. One the step takes
/// under another of its names all the same is not lost to it.
fn is_another(
    sketch: usize,
    area: &Area,
    ((state, then), was): (Seen, usize),
    ((standing, regions), now): (Seen, usize),
    takes: &BTreeSet<usize>,
) -> bool {
    let (left, taken) = (&then[was], &regions[now]);
    if taken.lies_beside_as(left) {
        return false;
    }
    let answering = |state: &PartState, regions: &[Region]| {
        let name = state.standing(sketch, area);
        name.map(|name| name.answered_by(regions))
            .unwrap_or_default()
    };
    let same_as_before = answering(standing, regions)
        .into_iter()
        .find(|rank| regions[*rank].lies_beside_as(left));
    match same_as_before {
        Some(rank) => !takes.contains(&rank),
        None => answering(state, then)
            .into_iter()
            .any(|rank| then[rank].lies_beside_as(taken)),
    }
}
