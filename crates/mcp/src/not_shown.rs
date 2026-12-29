//! Why the part is not shown in pictures, as a model reads it.

use crate::pictures::NoPicture;

#[derive(Debug, thiserror::Error)]
pub enum NotShown {
    #[error("there is nothing to see: the part holds no matter, line nor curve yet")]
    NothingToSee,
    #[error("no graphics processor is there to draw with: read_part still tells the part in words")]
    NoGpu,
    #[error("the graphics processor failed to draw: read_part still tells the part in words")]
    Failed,
    #[error("views is empty: name at least one, or leave it out for all four")]
    NoView,
    #[error("only is empty: name at least one thing, or leave it out")]
    NothingPicked,
    #[error("give either only or names, one of the two: only writes just the things it names")]
    OnlyOrNames,
    #[error("dimensions are those of one sketch: say which in sketch")]
    NoSketchSaid,
    #[error("sketch goes with dimensions: name some, or leave sketch out")]
    SketchForNothing,
    #[error("\"{0}\" is not written on a picture: say face 3, edge 7, corner 2 or dimension 1")]
    NotWritten(String),
}

impl From<NoPicture> for NotShown {
    fn from(why: NoPicture) -> Self {
        match why {
            NoPicture::NoGpu => Self::NoGpu,
            NoPicture::Failed => Self::Failed,
        }
    }
}
