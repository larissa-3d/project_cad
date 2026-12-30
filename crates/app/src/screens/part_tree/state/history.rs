//! The history at the bottom of the Part panel: one flat line per action,
//! numbered as the list reads. A section is a way of looking at the part, not
//! an action on it, and takes no line; nor does a change to a circular
//! pattern, which belongs to the line of the step before it.
//!
//! A sketch and a volume go by the names their rows above give them — a
//! sketch by the number the part gave it, a volume ranked over every step,
//! undone ones included; any other action keeps the name the history has
//! always given it.

use std::collections::HashMap;

use larissa_part::history::{BlendShape, Line, Listed, Operation, PointRef, StepKind};
use larissa_part::{Formula, KeptOff, PartDocument, Variables};

use super::volumes::{mode_key, volume_name};
use super::{experimental, held, mark, numbered};
use crate::lang::Catalogue;
use crate::wording::{self, dimension, formula};

mod blocks;
mod ticks;
pub use blocks::{Block, BlockLine, Blocks, Selected, moved_by};

/// One action of the history.
#[derive(Clone, Debug, PartialEq)]
pub struct HistoryLine {
    pub number: usize,
    pub name: String,
    pub detail: String,
    /// Taken back by an undo or a rewind.
    pub undone: bool,
    /// Undone for good: no click brings it back.
    pub gone: bool,
    /// The part stands just after this action, the sections kept right after
    /// it included.
    pub current: bool,
    /// Where the part is put back to stand just after this action, the sections
    /// kept right after it still in effect: what `PartDocument::stand_after`
    /// takes.
    pub back_to: usize,
    /// The sketch this action started, which a sketch's line offers to reopen;
    /// none once undone, when there is no sketch left to reopen.
    pub sketch: Option<usize>,
    /// The place in the history and the kind of the blend step this action
    /// opened, which its line offers to reopen; none once undone.
    pub blend: Option<(usize, BlendShape)>,
    /// What a pattern laying a full turn short of its count says of itself.
    pub capped: Option<String>,
    /// The quiet words on the line: that a model made the action, that one
    /// holds it, and that it opens a step in a part made from an import. Nothing
    /// when none holds.
    pub mark: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct History {
    /// How many actions the list holds, undone ones included.
    pub actions: String,
    /// In the order they were done.
    pub lines: Vec<HistoryLine>,
    /// The list as it is shown.
    pub entries: Vec<Entry>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    /// By its place in `lines`.
    Line(usize),
    Block(Block),
}

impl History {
    pub fn of(document: &PartDocument, lang: &Catalogue) -> Self {
        let variables = document.variables();
        let experimental = experimental(document, lang);
        let kept = document.kept_off();
        let ranks = ranks(document);
        let mut lines = Vec::new();
        let (listed, entries) = listed(document, &kept, lang);
        for line in listed {
            let step = line.position;
            let operation = &document.history.operations()[step];
            // What is drawn is told as it stands, under the ranks things have.
            let number = document.history.number_at(step);
            let read = number.and_then(|number| document.read_as(number));
            let operation = match read.filter(|read| read.edits().is_some()) {
                Some(read) => read,
                None => operation,
            };
            let rank = ranks.get(&step).copied().unwrap_or_default();
            let started = matches!(
                operation,
                Operation::CreateSketch { .. } | Operation::CreateSketchOnSection { .. }
            );
            let mut blend = None;
            let (name, detail) = match operation {
                Operation::CreateSketch { plane, on } => {
                    let laid = wording::history::laid_on(lang, plane, on);
                    (wording::sketch::name(lang, document, rank), laid)
                }
                Operation::CreateSketchOnSection { section, .. } => {
                    let cut = numbered(lang, "part_tree.section", section + 1);
                    (wording::sketch::name(lang, document, rank), cut)
                }
                Operation::Extrude { .. } | Operation::Revolve { .. } => {
                    let name = volume_name(lang, operation, rank + 1).unwrap_or_default();
                    (name, matter(lang, variables, operation))
                }
                Operation::Blend { size, .. } => {
                    let number = document.history.number_at(step);
                    let (laid, size) = match number.and_then(|at| document.raised_as(at)) {
                        Some(changed @ Operation::Blend { size, shape, .. }) => {
                            blend = Some((step, *shape));
                            (changed, size)
                        }
                        _ => (operation, size),
                    };
                    let name = wording::history::label(lang, variables, laid);
                    (name, blended(lang, document, step, size))
                }
                Operation::EraseMany {
                    sketch,
                    elements,
                    dimensions,
                    constraints,
                } => {
                    let twins = document
                        .history
                        .number_at(step)
                        .map_or(&[][..], |number| document.twins_erased_at(number));
                    let erased = Operation::EraseMany {
                        sketch: *sketch,
                        elements: elements.iter().chain(twins).copied().collect(),
                        dimensions: dimensions.clone(),
                        constraints: constraints.clone(),
                    };
                    drawn(lang, document, &erased)
                }
                Operation::CircularPattern { .. } => {
                    let standing = document
                        .history
                        .number_at(step)
                        .and_then(|number| document.pattern_as_it_stands(number))
                        .map(Operation::PatternChange);
                    drawn(lang, document, standing.as_ref().unwrap_or(operation))
                }
                _ => drawn(lang, document, operation),
            };
            lines.push(HistoryLine {
                number: line.number,
                name,
                detail,
                undone: line.undone,
                gone: document.history.is_undone_for_good(step),
                current: line.current,
                back_to: line.back_to,
                sketch: (started && !line.undone).then_some(rank),
                blend,
                capped: document
                    .history
                    .number_at(step)
                    .and_then(|number| document.capped_at(number))
                    .map(|capped| wording::pattern::step_capped(lang, capped)),
                mark: mark([
                    document
                        .history
                        .is_by_a_model(step)
                        .then(|| lang.t("part_tree.history.by_a_model")),
                    held(lang, document, &kept, step),
                    StepKind::opened_by(operation).and_then(|_| experimental.clone()),
                ]),
            });
        }
        let actions = counted(lang, lines.len());
        Self {
            actions,
            lines,
            entries,
        }
    }

    /// What the folded header reads, « N actions », worked out without
    /// naming a single line; nothing while nothing was done to the part.
    pub fn actions_of(document: &PartDocument, lang: &Catalogue) -> Option<String> {
        let count = document.history.lines().count();
        (count > 0).then(|| counted(lang, count))
    }
}

/// The lines in the order they were done, and how the list shows them.
fn listed(document: &PartDocument, kept: &KeptOff, lang: &Catalogue) -> (Vec<Line>, Vec<Entry>) {
    let done = &document.history;
    if done.tasks().is_empty() {
        let lines: Vec<Line> = done.lines().collect();
        let entries = (0..lines.len()).map(Entry::Line).collect();
        return (lines, entries);
    }
    let mut lines = Vec::new();
    let entries = done.listed().into_iter().map(|one| match one {
        Listed::Line(line) => {
            let entry = Entry::Line(line.number - 1);
            lines.push(line);
            entry
        }
        Listed::Block(block) => {
            let entry = Entry::Block(Block::of(document, &block, kept, lang));
            lines.extend(block.lines);
            entry
        }
    });
    let entries = entries.collect();
    lines.sort_by_key(|line| line.number);
    (lines, entries)
}

/// The rank of each sketch among the sketches and of each volume among the
/// volumes, by its place in the list, undone ones and those with no line
/// included.
pub(super) fn ranks(document: &PartDocument) -> HashMap<usize, usize> {
    let (mut sketches, mut volumes) = (0.., 0..);
    let operations = document.history.operations().iter().enumerate();
    let ranked = operations.filter_map(|(step, operation)| {
        let rank = match StepKind::opened_by(operation)? {
            StepKind::Sketch => sketches.next(),
            StepKind::Extrusion | StepKind::Revolution => volumes.next(),
            _ => None,
        };
        Some((step, rank?))
    });
    ranked.collect()
}

fn counted(lang: &Catalogue, count: usize) -> String {
    let key = match count {
        1 => "part_tree.history.actions_one",
        _ => "part_tree.history.actions_many",
    };
    lang.t_with(key, &[("count", &count.to_string())])
}

/// « ajout de matière · 10 mm »: what a step of matter does, then how far.
fn matter(lang: &Catalogue, variables: &Variables, operation: &Operation) -> String {
    let (key, reach, mode) = match operation {
        Operation::Extrude { distance, mode, .. } => ("part_tree.history.raised", distance, mode),
        Operation::Revolve { angle, mode, .. } => ("part_tree.history.swept", angle, mode),
        _ => return String::new(),
    };
    let reach = formula::sized(lang, variables, reach, |at| at.to_string());
    lang.t_with(
        key,
        &[("mode", &lang.t(mode_key(*mode))), ("reach", &reach)],
    )
}

/// « 2 mm » for an edge chamfered or rounded as asked; both values when the
/// faces along it gave less.
fn blended(lang: &Catalogue, document: &PartDocument, step: usize, size: &Formula) -> String {
    let reduced = document
        .history
        .number_at(step)
        .and_then(|number| document.reduced_at(number));
    match reduced {
        Some(reduced) => wording::blend::reduced(lang, reduced),
        None => lang.t_with(
            "part_tree.history.blend_size",
            &[(
                "size",
                &formula::sized(lang, document.variables(), size, dimension::short),
            )],
        ),
    }
}

/// The name and the detail of an action inside a sketch: its size, for a
/// rectangle or a circle, and what the history has always said otherwise.
fn drawn(lang: &Catalogue, document: &PartDocument, operation: &Operation) -> (String, String) {
    let name = wording::history::label(lang, document.variables(), operation);
    let size = match operation {
        Operation::AddRectangle {
            corner: PointRef::New(corner),
            opposite: PointRef::New(opposite),
            ..
        } => {
            let span = (*opposite - *corner).abs();
            Some(lang.t_with(
                "part_tree.history.rectangle",
                &[
                    ("width", &dimension::short(span.x)),
                    ("height", &dimension::short(span.y)),
                ],
            ))
        }
        Operation::AddCircle { radius, .. } => Some(lang.t_with(
            "part_tree.history.circle",
            &[("diameter", &dimension::short(radius * 2.0))],
        )),
        _ => None,
    };
    let detail = size.unwrap_or_else(|| wording::history::detail_in(lang, document, operation));
    (name, detail)
}
