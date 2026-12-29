//! Why the matter of a step cannot be built, as a model reads it.

use larissa_solid::{Declined, Lost};

/// What stands between a step of matter and its shape, one for each reason the
/// kernel gives.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
pub enum NotBuilt {
    #[error("its outline has corners too close together, or an ellipse, which does not turn")]
    Outline,
    #[error("the distance or the angle is too small, or the turn all but whole")]
    TooShort,
    #[error("surfaces would meet in a way not handled: try another size, or fewer edges at once")]
    NotHandled,
    #[error("two curves touch too closely to tell which comes first: move one a little")]
    TooClose,
    #[error("the shape did not pass its check: a slightly different size or place may do")]
    FailedItsCheck,
    #[error("that kind of shape is not handled yet")]
    NotYet,
    #[error("the body has a free form in it, and cannot be cut, joined or blended yet")]
    FreeForm,
    #[error("a free form in it could not be measured for certain: try another size or place")]
    Unproven,
    #[error("a face of it cannot be drawn whole: a slightly different size or place may do")]
    NotDrawn,
    #[error("the work on it stopped on a bug: try it another way")]
    Stopped,
    #[error("an edge it was laid on is no longer there")]
    EdgeMissing,
    #[error("an edge it was laid on is now in pieces, {0} edges lying there")]
    EdgeInPieces(u32),
    #[error("the size is too small for that edge: try a larger one")]
    SizeTooSmall,
}

impl From<Declined> for NotBuilt {
    fn from(reason: Declined) -> Self {
        match reason {
            Declined::Profile => Self::Outline,
            Declined::Travel => Self::TooShort,
            Declined::Unsupported => Self::NotHandled,
            Declined::Tie => Self::TooClose,
            Declined::Unverified => Self::FailedItsCheck,
            Declined::Unfinished => Self::NotYet,
            Declined::FreeForm => Self::FreeForm,
            Declined::Unproven => Self::Unproven,
            Declined::Undrawn => Self::NotDrawn,
            Declined::Panicked => Self::Stopped,
            Declined::Lost(Lost::Gone) => Self::EdgeMissing,
            Declined::Lost(Lost::Split { now }) => Self::EdgeInPieces(now),
            Declined::Distance => Self::SizeTooSmall,
        }
    }
}
