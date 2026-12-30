//! Why the part is not written out for another program, as a model reads it.

use std::path::PathBuf;

use larissa_solid::step::Unwritten;

#[derive(Debug, thiserror::Error)]
pub enum NotExported {
    #[error("{0} is not named as a STEP file: give a path ending in .step")]
    NotAStepPath(PathBuf),
    #[error("{0} is not named as an STL file: give a path ending in .stl")]
    NotAnStlPath(PathBuf),
    #[error("{0} is already there: say overwrite true to write over it, or give another path")]
    AlreadyThere(PathBuf),
    #[error("{0} is the file of the part that is open, never written over: give another path")]
    OverTheOpenFile(PathBuf),
    #[error("the part holds no matter: there is nothing to write")]
    NoMatter,
    #[error("the part is a mesh, which a STEP file does not take: use export_stl")]
    OfTriangles,
    #[error("a curve of the part cannot be written closely enough in a STEP file: use export_stl")]
    CurveNotHeld,
    #[error("an edge of the part is a B-spline, not written in a STEP file yet: use export_stl")]
    OfFreeForm,
    #[error("the triangles do not cover the part at fineness {asked}: fineness {fits} does")]
    NotCovered {
        asked: &'static str,
        fits: &'static str,
    },
    #[error("the triangles do not cover the part, and no fineness makes them: try export_step")]
    NeverCovered,
}

impl From<Unwritten> for NotExported {
    fn from(refused: Unwritten) -> Self {
        match refused {
            Unwritten::Empty => Self::NoMatter,
            Unwritten::Faceted => Self::OfTriangles,
            Unwritten::Unfitted => Self::CurveNotHeld,
            Unwritten::FreeForm => Self::OfFreeForm,
        }
    }
}
