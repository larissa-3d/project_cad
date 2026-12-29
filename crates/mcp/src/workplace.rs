//! Where a command works: on the part as its file holds it, or on the one an
//! application shows. The command is the same and does not know which.

use std::path::{Path, PathBuf};

use larissa_part::library::Folder;
use larissa_part::{Files, NotEditable, PartDocument};

use crate::attempt::Attempt;
use crate::not_exported::NotExported;
use crate::pictures::Pictures;
use crate::refusal::Refusal;
use crate::report::Report;

/// The file an export writes, and whether over one already there.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Export<'a> {
    pub path: &'a Path,
    pub overwrite: bool,
}

impl Export<'_> {
    /// Never over the file of the part, and over another only when asked.
    pub fn may_be_written(&self, files: &impl Files, of: &Path) -> Result<(), NotExported> {
        if files.is_same_file(of, self.path) {
            return Err(NotExported::OverTheOpenFile(self.path.to_path_buf()));
        }
        match files.exists(self.path) && !self.overwrite {
            true => Err(NotExported::AlreadyThere(self.path.to_path_buf())),
            false => Ok(()),
        }
    }
}

pub(crate) trait Workplace {
    /// Tries `work` on a copy of the part. What it did is one step of the
    /// history; a refusal drops the copy. A reference is refused before
    /// anything is looked at.
    fn change(
        &mut self,
        work: impl FnOnce(&mut Attempt<'_>) -> Result<Report, Refusal>,
    ) -> Result<Report, Refusal>;

    /// Compacting cannot be undone, and takes away steps the user may be
    /// looking at: they do it themselves on their screen.
    fn may_compact(&self) -> Result<(), Refusal> {
        Ok(())
    }

    /// Answers from the part as it stands, changing nothing: not the part,
    /// what can be redone, nor the file.
    fn look(
        &mut self,
        work: impl FnOnce(&PartDocument) -> Result<Report, Refusal>,
    ) -> Result<Report, Refusal> {
        self.look_with(|document, _| work(document))
    }

    /// The same, with what draws the part.
    fn look_with(
        &mut self,
        work: impl FnOnce(&PartDocument, &mut dyn Pictures) -> Result<Report, Refusal>,
    ) -> Result<Report, Refusal>;

    /// Has what `work` makes of the part written, for another program.
    fn export(
        &mut self,
        to: Export<'_>,
        work: impl FnOnce(&PartDocument) -> Result<Vec<u8>, NotExported>,
    ) -> Result<Report, Refusal>;

    /// The names of what the user selected.
    fn selection(&mut self) -> Result<Report, Refusal>;

    fn create(&mut self, _name: String, _folder: Option<PathBuf>) -> Result<Report, Refusal> {
        Err(Refusal::AboutFiles)
    }

    fn open(
        &mut self,
        _path: Option<PathBuf>,
        _mm_per_unit: Option<f64>,
    ) -> Result<Report, Refusal> {
        Err(Refusal::AboutFiles)
    }

    fn make_editable(&mut self, _path: Option<PathBuf>) -> Result<Report, Refusal> {
        Err(Refusal::AboutFiles)
    }

    /// The name and the path of the part on the screen, if there is one.
    fn part_on_the_screen(&self) -> Option<(String, PathBuf)> {
        None
    }

    fn is_on_the_screen(&self, _path: &Path) -> bool {
        false
    }

    fn library(&self, _folder: Option<PathBuf>) -> Result<Folder, Refusal> {
        Err(Refusal::AboutFiles)
    }
}

pub(crate) fn changeable(document: &PartDocument) -> Result<(), Refusal> {
    match (document.is_reference(), document.why_not_editable()) {
        (false, _) => Ok(()),
        (true, Some(NotEditable::Triangles)) => Err(Refusal::ReferenceMesh),
        (true, _) => Err(Refusal::ReferencePart),
    }
}

/// The part `work` makes of a copy of `before`, and its report, with what the
/// change did besides.
pub(crate) fn tried(
    before: &PartDocument,
    work: impl FnOnce(&mut Attempt<'_>) -> Result<Report, Refusal>,
) -> Result<(PartDocument, Report), Refusal> {
    let mut attempt = Attempt::on(before);
    let mut report = work(&mut attempt)?;
    let (document, besides) = attempt.kept();
    report.notes.extend(besides.notes);
    if let Some(volume) = besides.volume {
        report.answer_also("volume", volume);
    }
    Ok((document, report))
}
