//! Why a file is not opened, read or written, as a model reads it: a sentence
//! for each case the part, its STEP reader and its STL reader name.

use larissa_part::{FileError, PartFileError};
use larissa_solid::step::{self, PatchFlaw};
use larissa_solid::stl;

#[derive(Debug, thiserror::Error)]
pub enum FileWhy {
    #[error(transparent)]
    Disk(FileError),
    #[error("the file is damaged, or is no part file for all its name")]
    Damaged,
    #[error("the part was saved by another version of the application, which this one cannot read")]
    OtherVersion,
    #[error("{0} is not named as a part file: open_part takes .lpart, .step, .stp and .stl")]
    NotNamedAsAPart(std::path::PathBuf),
    #[error("a part cannot be named with blanks alone")]
    BlankName,
    #[error("{0} is already taken")]
    NameTaken(std::path::PathBuf),
    #[error("the STEP file is not read: {0}")]
    Step(StepWhy),
    #[error("the STL file is not read: {0}")]
    Stl(StlWhy),
}

impl From<PartFileError> for FileWhy {
    fn from(error: PartFileError) -> Self {
        match error {
            PartFileError::File(error) => Self::Disk(error),
            PartFileError::Json(_)
            | PartFileError::Archive(_)
            | PartFileError::MissingEntry(_)
            | PartFileError::BrokenDesign => Self::Damaged,
            PartFileError::UnsupportedVersion(_) => Self::OtherVersion,
            PartFileError::UnsupportedExtension(path) => Self::NotNamedAsAPart(path),
            PartFileError::BlankName => Self::BlankName,
            PartFileError::NameTaken(path) => Self::NameTaken(path),
            PartFileError::Unread(unread) => Self::Step(unread.into()),
            PartFileError::UnreadStl(unread) => Self::Stl(unread.into()),
        }
    }
}

/// An entity goes by the number the file gives it.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum StepWhy {
    #[error("it does not have the form of one")]
    NoStep,
    #[error("its entity #{0} is badly formed")]
    BadlyFormed(usize),
    #[error("it holds no solid")]
    NothingSolid,
    #[error("it places a solid in a way that is not handled yet")]
    PlacedOtherwise,
    #[error("the shell #{0} of its solid has no face")]
    ShellWithNoFace(usize),
    #[error("its face #{face} lies on a surface that is not handled, {keyword}")]
    OtherSurface { face: usize, keyword: String },
    #[error("its face #{face} lies on a B-spline surface that is not handled: {why}")]
    OtherPatch { face: usize, why: PatchWhy },
    #[error("its entity #{entity} is of a kind that is not handled, {keyword}")]
    OtherEntity { entity: usize, keyword: String },
    #[error("the unit its entity #{0} declares is not known")]
    OtherUnit(usize),
    #[error("its edge #{0} does not lie on the faces it bounds")]
    EdgeOff(usize),
    #[error("an end of its edge #{0} is not at the corner it should be")]
    EndOff(usize),
    #[error("the corner at the end of its edge #{0} is too far off: the solid does not close")]
    CornerOff(usize),
    #[error("its face #{0} looks into the solid")]
    FaceTurnedIn(usize),
    #[error("the solid it describes cannot be built")]
    CannotBeBuilt,
}

#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
pub enum PatchWhy {
    #[error("two opposite sides of it are one")]
    SidesInOne,
    #[error("a crease runs through it")]
    Crease,
    #[error("it folds back on itself")]
    Fold,
    #[error("a side of it is a single point")]
    SideAtAPoint,
    #[error("reading it would take too much work")]
    TooMuchWork,
}

impl From<PatchFlaw> for PatchWhy {
    fn from(flaw: PatchFlaw) -> Self {
        match flaw {
            PatchFlaw::Closed => Self::SidesInOne,
            PatchFlaw::Creased => Self::Crease,
            PatchFlaw::Folded => Self::Fold,
            PatchFlaw::Pointed => Self::SideAtAPoint,
            PatchFlaw::Costly => Self::TooMuchWork,
        }
    }
}

impl From<step::Unread> for StepWhy {
    fn from(unread: step::Unread) -> Self {
        use step::Unread;
        match unread {
            Unread::Malformed { entity: None } => Self::NoStep,
            Unread::Malformed {
                entity: Some(entity),
            } => Self::BadlyFormed(entity),
            Unread::NoSolid => Self::NothingSolid,
            Unread::PlacedSolids => Self::PlacedOtherwise,
            Unread::EmptyShell { shell } => Self::ShellWithNoFace(shell),
            Unread::UnheldSurface { face, keyword, .. } => Self::OtherSurface { face, keyword },
            Unread::UnheldPatch { face, why, .. } => Self::OtherPatch {
                face,
                why: why.into(),
            },
            Unread::Unheld { entity, keyword } => Self::OtherEntity { entity, keyword },
            Unread::UnheldUnit { entity } => Self::OtherUnit(entity),
            Unread::EdgeOffItsFaces { edge } => Self::EdgeOff(edge),
            Unread::TrimOffItsVertex { edge } => Self::EndOff(edge),
            Unread::CornerOffItsEdges { edge } => Self::CornerOff(edge),
            Unread::FaceInsideOut { face } => Self::FaceTurnedIn(face),
            Unread::Declined(_) => Self::CannotBeBuilt,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
pub enum StlWhy {
    #[error("it is empty")]
    Empty,
    #[error("it is only {0} bytes long, too few for one")]
    Short(usize),
    #[error("it says it holds {count} triangles, and its {length} bytes do not: it is damaged")]
    OtherLength { count: u32, length: usize },
    #[error("it stops before its end")]
    Cut,
    #[error("its line {0} is not one it can hold")]
    BadLine(usize),
    #[error("a corner of its triangle {0} is not a finite number")]
    BadCorner(usize),
}

impl From<stl::Unread> for StlWhy {
    fn from(unread: stl::Unread) -> Self {
        use stl::Unread;
        match unread {
            Unread::TooShort { length: 0 } => Self::Empty,
            Unread::TooShort { length } => Self::Short(length),
            Unread::CountOffItsLength { count, length } => Self::OtherLength { count, length },
            Unread::Unfinished => Self::Cut,
            Unread::UnreadLine { line } => Self::BadLine(line),
            Unread::NotFinite { facet } => Self::BadCorner(facet),
        }
    }
}
