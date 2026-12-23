//! The step reader, the card above the history in the Part panel: one box per
//! key step the part stands on — the import it is made from, a sketch, a
//! volume or a section kept. A section left unsaved is only a look, and no
//! step.
//!
//! A box is a key step, whatever the tree says of it: the canvas and the
//! history count the key steps, and a box left out would have every box after
//! it name one step and read the part to another.

use std::collections::HashMap;

use larissa_part::PartDocument;
use larissa_part::history::{ExtrusionMode, Operation, StepKind};

use super::PartTree;
use crate::lang::Catalogue;
use crate::screens::viewport::ViewportState;
use crate::ui::badge::Level;
use crate::wording;
use crate::wording::part_tree::{self as said, Problem};

/// One key step, named as its row in the tree is, or as its line in the
/// history where the tree gives it no name of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyStep {
    pub kind: StepKind,
    /// Whether a volume adds matter or takes it away, as its row in the tree
    /// says; nothing for any other step.
    pub mode: Option<ExtrusionMode>,
    pub name: String,
    /// Played: at or before the reading point.
    pub applied: bool,
    /// The box read to: the last played, the last of all while the part is
    /// read to its end.
    pub current: bool,
    /// The level of the gravest alert of its own step, as its row in the
    /// tree wears it, wherever the part is read to.
    pub alert: Option<Level>,
}

/// The line under the row: the step the part is read to, with its problem
/// when it has one and whether the steps after it are hidden, then how many
/// boxes are played out of all of them.
#[derive(Clone, Debug, PartialEq)]
pub struct ReadingLine {
    pub text: String,
    /// The level whose colour it is written in, the alert of that step.
    pub alert: Option<Level>,
    pub counter: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StepReader {
    pub boxes: Vec<KeyStep>,
    /// One between each two boxes, applied when the box it leads to is.
    pub arrows: Vec<bool>,
    /// Nothing while there is no box.
    pub line: Option<ReadingLine>,
    /// Each level a box can wear, with its word; empty while there is no box.
    pub legend: Vec<(Level, String)>,
}

impl StepReader {
    /// The part read to the point the canvas reads it to.
    pub fn seen(document: &PartDocument, viewport: &ViewportState, lang: &Catalogue) -> Self {
        Self::read(document, lang, |rank| viewport.reads_through(rank))
    }

    /// The part read to its end.
    #[cfg_attr(not(test), expect(dead_code))]
    pub fn of(document: &PartDocument, lang: &Catalogue) -> Self {
        Self::read(document, lang, |_| true)
    }

    fn read(document: &PartDocument, lang: &Catalogue, played: impl Fn(usize) -> bool) -> Self {
        let tree = PartTree::of(document, lang);
        let modes: HashMap<usize, ExtrusionMode> = tree
            .bodies
            .iter()
            .map(|body| (body.step, body.mode))
            .collect();
        let rows = rows(&tree);
        let variables = document.variables();
        let mut steps: Vec<(KeyStep, Option<Problem>)> = key_steps(document)
            .enumerate()
            .map(|(rank, (opened_at, operation, kind))| {
                let (name, problem) = match rows.get(&opened_at) {
                    Some((name, problem)) => (name.to_string(), *problem),
                    None => (wording::history::label(lang, variables, operation), None),
                };
                let step = KeyStep {
                    kind,
                    mode: modes.get(&opened_at).copied(),
                    name,
                    applied: played(rank),
                    current: false,
                    alert: problem.map(Problem::level),
                };
                (step, problem)
            })
            .collect();
        let played = steps.iter().filter(|(step, _)| step.applied).count();
        if let Some((step, _)) = played.checked_sub(1).and_then(|last| steps.get_mut(last)) {
            step.current = true;
        }
        let line = line(lang, &steps);
        let boxes: Vec<KeyStep> = steps.into_iter().map(|(step, _)| step).collect();
        let arrows = boxes.iter().skip(1).map(|step| step.applied).collect();
        let legend = match boxes.is_empty() {
            true => Vec::new(),
            false => legend(lang),
        };
        Self {
            boxes,
            arrows,
            line,
            legend,
        }
    }
}

/// The key steps in effect, in the part's order and as many as the history
/// counts — the import, each sketch, each volume and each section kept — with
/// the place of the operation that opens each among the operations applied.
pub fn key_steps(document: &PartDocument) -> impl Iterator<Item = (usize, &Operation, StepKind)> {
    let history = &document.history;
    history.key_steps().map(|(place, opened_at)| {
        let kind = history.steps()[place].kind();
        (opened_at, &history.operations()[opened_at], kind)
    })
}

/// The name and the problem of the badge of each row of the tree's sketches,
/// volumes and sections, by the step in the design the row stands for: what
/// its box is called and wears too.
fn rows(tree: &PartTree) -> HashMap<usize, (&str, Option<Problem>)> {
    let sketches = tree
        .sketches
        .iter()
        .map(|drawn| (drawn.step, (drawn.name.as_str(), drawn.badge)));
    let volumes = tree
        .bodies
        .iter()
        .map(|body| (body.step, (body.name.as_str(), body.badge)));
    let sections = tree
        .sections
        .iter()
        .map(|kept| (kept.step, (kept.name.as_str(), kept.badge)));
    sketches.chain(volumes).chain(sections).collect()
}

/// The line under the row, read off the box read to.
fn line(lang: &Catalogue, steps: &[(KeyStep, Option<Problem>)]) -> Option<ReadingLine> {
    let played = steps.iter().filter(|(step, _)| step.applied).count();
    let (step, problem) = steps.iter().find(|(step, _)| step.current)?;
    let named = match problem {
        Some(problem) => lang.t_with(
            "part_tree.reader.alerted",
            &[
                ("name", &step.name),
                ("problem", &said::badge(lang, *problem)),
            ],
        ),
        None => step.name.clone(),
    };
    let text = match played < steps.len() {
        true => lang.t_with("part_tree.reader.hidden", &[("line", &named)]),
        false => named,
    };
    let counter = lang.t_with(
        "part_tree.reader.counter",
        &[
            ("played", &played.to_string()),
            ("total", &steps.len().to_string()),
        ],
    );
    Some(ReadingLine {
        text,
        alert: step.alert,
        counter,
    })
}

fn legend(lang: &Catalogue) -> Vec<(Level, String)> {
    vec![
        (Level::Warning, lang.t("part_tree.reader.legend.warning")),
        (Level::Error, lang.t("part_tree.reader.legend.error")),
    ]
}
