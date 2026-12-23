use crate::history::NoBody;

/// What can go wrong reading or writing a `.lpart`.
///
/// A part archive fails for reasons a configuration file never meets — a
/// missing zip entry, a schema version — and the reverse holds too. One error
/// for both made each side carry cases it can never produce.
#[derive(Debug, thiserror::Error)]
pub enum PartFileError {
    #[error(transparent)]
    File(#[from] crate::ports::FileError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Archive(#[from] zip::result::ZipError),
    #[error("part file has no entry named {0}")]
    MissingEntry(String),
    #[error("the index of the design and the steps beside it do not answer to each other")]
    BrokenDesign,
    #[error("part written by an unsupported schema version (v{0})")]
    UnsupportedVersion(u32),
    #[error("{0} is not named as a part file")]
    UnsupportedExtension(std::path::PathBuf),
    #[error("a part file cannot be named with blanks alone")]
    BlankName,
    #[error("{0} is already taken")]
    NameTaken(std::path::PathBuf),
    #[error("the STEP file is not read as a solid: {0:?}")]
    Unread(larissa_solid::step::Unread),
    #[error("the STL file is not read as a mesh: {0:?}")]
    UnreadStl(larissa_solid::stl::Unread),
}

impl From<NoBody> for PartFileError {
    fn from(reason: NoBody) -> Self {
        match reason {
            NoBody::Unread(unread) => Self::Unread(unread),
            NoBody::Several => Self::BrokenDesign,
        }
    }
}
