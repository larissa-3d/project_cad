//! What the mirror and the patterns have in common: what is copied, how many
//! times and how far round, and the names of what was laid.

use larissa_part::Capped;
use larissa_part::formula::Operator;
use larissa_part::{Formula, PartDocument};
use larissa_sketch::{CornerCutId, Element, Sketch, largest_count_around};

use crate::attempt::Attempt;
use crate::ceilings::few_enough;
use crate::measures::Size;
use crate::names;
use crate::refusal::Refusal;

const A_FULL_TURN: f64 = 360.0;

/// Under this a number is another one, or a whole one.
const ROUNDING: f64 = 1e-6;

/// The things named, a line with its two ends, as a click takes them.
pub(crate) fn originals(drawing: &Sketch, named: &[String]) -> Result<Vec<Element>, Refusal> {
    let mut taken = Vec::new();
    for name in named {
        let more = drawing.taken_with(names::element(drawing, name)?, &taken);
        taken.extend(more);
    }
    match taken.is_empty() {
        true => Err(Refusal::NothingNamed),
        false => Ok(taken),
    }
}

/// How many stand there in the end: a whole number, `least` or more.
#[derive(Clone, Debug)]
pub(crate) struct Count {
    pub written: Formula,
    pub number: usize,
}

impl Count {
    pub fn read(size: &Size, document: &PartDocument, least: usize) -> Result<Self, Refusal> {
        let (written, value) = size.read(document)?;
        Self::of(written, value, least)
    }

    pub fn of(written: Formula, value: f64, least: usize) -> Result<Self, Refusal> {
        // Asked this way round, a value that is no number is not whole.
        let whole = (value - value.round()).abs() < ROUNDING;
        if !whole {
            return Err(Refusal::CountNotWhole(value));
        }
        if value.round() < least as f64 {
            return Err(Refusal::TooFewCopies { least, got: value });
        }
        Ok(Self {
            written,
            number: value.round() as usize,
        })
    }
}

/// The two ways a model says how far round the copies go, one of them given.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Angle<'a> {
    Between(&'a Size),
    Total(&'a Size),
}

impl<'a> Angle<'a> {
    pub fn given(
        between: Option<&'a Size>,
        total: Option<&'a Size>,
    ) -> Result<Option<Self>, Refusal> {
        match (between, total) {
            (Some(_), Some(_)) => Err(Refusal::OneAngle),
            (Some(between), None) => Ok(Some(Self::Between(between))),
            (None, Some(total)) => Ok(Some(Self::Total(total))),
            (None, None) => Ok(None),
        }
    }

    /// The angle from one copy to the next, as it is recorded and as it comes
    /// to. A total is shared from the original to the last copy, but for a full
    /// turn, whose last copy would land on the original.
    pub fn step(self, document: &PartDocument, count: &Count) -> Result<(Formula, f64), Refusal> {
        let (total, degrees) = match self {
            Self::Between(size) => return size.read(document),
            Self::Total(size) => size.read(document)?,
        };
        let full = (degrees.abs() - A_FULL_TURN).abs() < ROUNDING;
        let gaps = match full {
            true => count.number,
            false => count.number - 1,
        } as f64;
        let step = degrees / gaps;
        if total.as_number().is_some() && count.written.as_number().is_some() {
            return Ok((Formula::Number(step), step));
        }
        let shared_by = match full {
            true => count.written.clone(),
            false => combined(
                Operator::Subtract,
                count.written.clone(),
                Formula::Number(1.0),
            ),
        };
        Ok((combined(Operator::Divide, total, shared_by), step))
    }
}

fn combined(operator: Operator, left: Formula, right: Formula) -> Formula {
    Formula::Combined(operator, Box::new(left), Box::new(right))
}

/// A count of copies laid round a point, as a full turn leaves it.
pub(crate) struct Turned {
    pub count: Formula,
    pub number: usize,
    /// What it fell short of, when the turn brought it down.
    pub capped: Option<Capped>,
}

/// The count as a full turn of that step leaves it, once that many can stand.
pub(crate) fn within_a_turn(count: Count, degrees: f64) -> Result<Turned, Refusal> {
    if degrees.to_radians().abs() <= 1e-9 || largest_count_around(degrees) == Some(1) {
        return Err(Refusal::NoAngleBetweenCopies(degrees));
    }
    Ok(match Capped::of(degrees, count.number) {
        Some(capped) => Turned {
            count: Formula::Number(capped.laid as f64),
            number: few_enough(capped.laid)?,
            capped: Some(capped),
        },
        None => Turned {
            count: count.written,
            number: few_enough(count.number)?,
            capped: None,
        },
    })
}

/// The names of the copies just laid, the corner cuts copied with them
/// included.
pub(crate) fn laid(
    attempt: &Attempt<'_>,
    sketch: usize,
    cuts_before: usize,
) -> Result<Vec<String>, Refusal> {
    let mut made = attempt.drawn_in(sketch)?;
    let after = attempt.document().sketches()[sketch].corner_cuts().len();
    made.extend((cuts_before..after).map(|rank| names::of_cut(CornerCutId(rank))));
    Ok(made)
}
