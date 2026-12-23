//! The one tolerance of the kernel, and what it is taken against.

use serde::{Deserialize, Serialize};

/// How far a body reaches from the origin, never less than one, and the
/// distance under which two places are one.
///
/// A billionth of the reach: ten times `crossing::NEAR`, so what the kernel
/// keeps apart the rules see apart, and a thousand times below the tolerance
/// of a line of measure, so a merge never shows as matter gained or lost. The
/// result of an operation carries the larger reach of its operands, so a
/// later operation never decides with a finer tolerance than an earlier one
/// — with one exception (#1023). A solid a chamfer or a fillet lays on its
/// part is read at the part's scale, at its own reach where it is joined and
/// reaches further, rather than at the reach of the boxes it was built from,
/// which stand past the part, and its own pairs, decided at that coarser
/// reach, are decided again finer. That is sound only because every
/// coincidence inside such a solid is exact up to rounding and every near
/// miss a gap it was built with far above either tolerance, as
/// `Body::read_at` says.
///
/// A body read from a file carries a slack too (#1290): how far its corners
/// stand off the edges that end there and the faces round them, where another
/// program wrote them further off than that billionth. Two places closer than
/// it are one on that body, and on whatever is made of it: a corner told from
/// the end of its own edge leaves the edge no end, and every step on the body
/// is refused. It is measured once, as the body is laid (`listed.rs`), and
/// nought for every body of our own, whose corners lie where their edges end:
/// such a scale is written without it, and reads as it always did.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scale {
    reach: f64,
    #[serde(default, skip_serializing_if = "nought")]
    slack: f64,
}

fn nought(slack: &f64) -> bool {
    *slack == 0.0
}

impl Scale {
    pub const RELATIVE: f64 = 1e-9;

    /// How far apart, in billionths of the reach, the axes of two parallel
    /// cylinders of one radius may stand and still be one surface (decision
    /// 8): the kernel's one tolerance wider than [`Scale::eps`], and the
    /// furthest it moves an operand, the second taken onto the first's wall
    /// with everything it built on it, and the furthest decision 11 turns
    /// one. [`Scale::hair`] is that distance.
    pub const HAIR: f64 = 20.0;

    /// A body's scale by its reach alone, its corners taken to lie where its
    /// edges end.
    pub fn of(reach: f64) -> Scale {
        Scale {
            reach: reach.abs().max(1.0),
            slack: 0.0,
        }
    }

    /// The same reach, two places closer than `slack` being one.
    pub fn slackened(self, slack: f64) -> Scale {
        Scale { slack, ..self }
    }

    /// The scale a hair wide: two places closer than [`Scale::hair`] are one.
    pub fn widened(self) -> Scale {
        Scale {
            reach: self.reach * Self::HAIR,
            ..self
        }
    }

    pub fn reach(self) -> f64 {
        self.reach
    }

    pub fn slack(self) -> f64 {
        self.slack
    }

    /// Two places closer than this are one.
    pub fn eps(self) -> f64 {
        (Self::RELATIVE * self.reach).max(self.slack)
    }

    /// How far matter is moved to lay one operand on the other:
    /// [`Scale::HAIR`] billionths of the reach, and never less than the
    /// slack, under which nothing is told apart. It does not follow the slack
    /// twenty times over: what a file is off by is covered once, and a hair
    /// of twenty slacks would move matter by the depth of a step the part was
    /// drawn with, and leave no chamfer or fillet shorter than eighty of them.
    pub fn hair(self) -> f64 {
        (Self::HAIR * (Self::RELATIVE * self.reach)).max(self.slack)
    }

    pub fn joined(self, other: Scale) -> Scale {
        Scale {
            reach: self.reach.max(other.reach),
            slack: self.slack.max(other.slack),
        }
    }
}

#[cfg(test)]
mod tests;
