//! The most a model may give a part, so that a slip of a few zeros is refused
//! rather than saved as a number no file holds, or left to fill the memory.
//!
//! The application asks for neither: what a user made by hand past them goes on
//! opening here, and stays as it is until a command makes it larger.

use larissa_part::history::{ChamferAsked, CutAsked, CutChange, PatternChange};
use larissa_part::{Broken, Formula, Operation, PartDocument, VariableChange};

use crate::refusal::Refusal;
use crate::variable_words::broken;

/// How far a coordinate goes from the origin, and how long a length is, in
/// millimetres, either way.
const MOST_MILLIMETERS: f64 = 1_000_000.0;

/// How many stand in one pattern, the original among them.
const MOST_COPIES: usize = 2000;

pub(crate) fn within_reach(millimeters: f64) -> Result<f64, Refusal> {
    match millimeters.abs() <= MOST_MILLIMETERS {
        true => Ok(millimeters),
        false => Err(Refusal::TooFar {
            asked: millimeters,
            most: MOST_MILLIMETERS,
        }),
    }
}

pub(crate) fn few_enough(copies: usize) -> Result<usize, Refusal> {
    match copies <= MOST_COPIES {
        true => Ok(copies),
        false => Err(Refusal::TooManyCopies {
            asked: copies,
            most: MOST_COPIES,
        }),
    }
}

/// Refuses a change of the variables that takes a length or a pattern past the
/// most there may be. Asked before the part is built again, which is what a
/// count too large would never come back from.
pub(crate) fn once_changed(
    document: &PartDocument,
    change: &VariableChange,
) -> Result<(), Refusal> {
    let now = document.variables().values();
    let mut variables = document.variables().clone();
    variables.change(change);
    let then = variables.values();

    for (number, operation) in document.history.replay_order() {
        for written in written_in(operation) {
            let copies = written.copies(&then);
            if copies > MOST_COPIES && copies != written.copies(&now) {
                let step = broken(document, Broken::Operation(number));
                return Err(Refusal::PatternPastTheMost {
                    step,
                    most: MOST_COPIES,
                });
            }
            for length in &written.lengths {
                still_within_reach(length, &now, &then)?;
            }
        }
    }
    let dimensions = document.sketches().iter().flat_map(|it| it.dimensions());
    for dimension in dimensions.filter(|dimension| !dimension.is_angle()) {
        if let Some(length) = dimension.written.as_deref().and_then(Formula::from_stored) {
            still_within_reach(&length, &now, &then)?;
        }
    }
    Ok(())
}

fn still_within_reach(length: &Formula, now: &[f64], then: &[f64]) -> Result<(), Refusal> {
    let value = length.value(then);
    match value {
        Some(millimeters) if value != length.value(now) => within_reach(millimeters).map(drop),
        _ => Ok(()),
    }
}

/// What an operation is written from that has a ceiling.
#[derive(Default)]
struct Written<'a> {
    lengths: Vec<&'a Formula>,
    /// Multiplied, how many stand there in the end.
    counts: Vec<&'a Formula>,
    /// The angle between copies laid round a point: a full turn brings their
    /// count down.
    turning: Option<&'a Formula>,
}

impl<'a> Written<'a> {
    fn of_lengths(lengths: Vec<&'a Formula>) -> Vec<Self> {
        vec![Self {
            lengths,
            ..Self::default()
        }]
    }

    fn copies(&self, values: &[f64]) -> usize {
        let asked = self
            .counts
            .iter()
            .filter_map(|count| count.whole(values))
            .fold(1, usize::saturating_mul);
        self.turning
            .and_then(|degrees| larissa_part::Capped::of(degrees.value(values)?, asked))
            .map_or(asked, |capped| capped.laid)
    }
}

fn written_in(operation: &Operation) -> Vec<Written<'_>> {
    match operation {
        Operation::Gesture(done) => done.iter().flat_map(written_in).collect(),
        Operation::Extrude { distance, .. } => Written::of_lengths(vec![distance]),
        Operation::Blend { size, .. } => Written::of_lengths(vec![size]),
        Operation::Fillet { radius, .. } => Written::of_lengths(vec![radius]),
        Operation::Chamfer { mode, .. } => Written::of_lengths(reaches(mode)),
        Operation::CutChange(CutChange::Reshape { value, .. }) => match value {
            CutAsked::Fillet(radius) => Written::of_lengths(vec![radius]),
            CutAsked::Chamfer(mode) => Written::of_lengths(reaches(mode)),
        },
        Operation::CircularPattern { degrees, count, .. }
        | Operation::PatternChange(PatternChange { degrees, count, .. }) => vec![Written {
            counts: vec![count],
            turning: Some(degrees),
            ..Written::default()
        }],
        Operation::RectangularPattern { along, across, .. } => vec![Written {
            lengths: vec![&along.step, &across.step],
            counts: vec![&along.count, &across.count],
            turning: None,
        }],
        _ => Vec::new(),
    }
}

/// The lengths of a chamfer, without its angle.
fn reaches(mode: &ChamferAsked) -> Vec<&Formula> {
    match mode {
        ChamferAsked::Equal(reach) | ChamferAsked::Angled { along: reach, .. } => vec![reach],
        ChamferAsked::Sided { first, second } => vec![first, second],
    }
}
