use std::path::PathBuf;

/// Where the platform keeps what the installation remembers.
///
/// A value, not a behaviour: the shell asks the machine once, at startup, and
/// everything below is told rather than going to look. That is what lets a
/// test say `/config` and mean it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locations {
    pub config: PathBuf,
    pub data: PathBuf,
    /// The platform's own documents folder, when it has one.
    pub documents: Option<PathBuf>,
}

/// Where new parts land by default: `<Documents>/Larissa 3D` when the platform
/// offers a documents folder, otherwise beside the application's own data.
pub fn default_projects_dir(at: &Locations) -> PathBuf {
    match &at.documents {
        Some(documents) => documents.join("Larissa 3D"),
        None => at.data.join("projects"),
    }
}

/// The parts folder versions before Larissa 3D made in the documents, to be
/// renamed into [`default_projects_dir`] once when it stands alone.
pub fn earlier_projects_dir(at: &Locations) -> Option<PathBuf> {
    at.documents.as_ref().map(|documents| documents.join("CAO"))
}

#[cfg(test)]
mod tests;
