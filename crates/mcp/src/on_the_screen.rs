//! A command done on the part an application shows, which is lent: the new part
//! is handed back, and nothing here saves it nor reaches a file.

use chrono::DateTime;
use larissa_part::PartDocument;
use serde_json::json;

use crate::attempt::Attempt;
use crate::command::Command;
use crate::not_exported::NotExported;
use crate::on_disk;
use crate::pictures::Pictures;
use crate::refusal::Refusal;
use crate::report::{Report, Where};
use crate::selection::{self, Selected};
use crate::workplace::{Export, Workplace, changeable, tried};

/// What a command made of the part it was lent.
#[derive(Debug)]
pub struct Done {
    pub report: Report,
    /// The part to show from now on; nothing when the command only looked.
    pub part: Option<PartDocument>,
    /// What an export makes, for the server to write.
    pub file: Option<Vec<u8>>,
}

/// Does what is asked on a copy of `part`, or says why not. `selected` is what
/// the user has selected on it. One called off meanwhile is refused.
pub fn carry_out_on_the_screen(
    part: &PartDocument,
    selected: &Selected,
    command: Command,
    pictures: &mut dyn Pictures,
    called_off: impl Fn() -> bool + Send + 'static,
) -> Result<Done, Refusal> {
    if called_off() {
        return Err(Refusal::CalledOff);
    }
    let mut screen = OnTheScreen {
        lent: part,
        selected,
        pictures,
        made: None,
        file: None,
    };
    let mut report = command.naming(selected, part)?.carried_out(&mut screen)?;
    if called_off() {
        return Err(Refusal::CalledOff);
    }
    report.done = Some(Where::OnTheScreen);
    Ok(Done {
        report,
        part: screen.made,
        file: screen.file,
    })
}

struct OnTheScreen<'a> {
    lent: &'a PartDocument,
    selected: &'a Selected,
    pictures: &'a mut dyn Pictures,
    made: Option<PartDocument>,
    file: Option<Vec<u8>>,
}

impl Workplace for OnTheScreen<'_> {
    /// The application saves what it is handed: a part that would not read back
    /// is refused here, as it is before a file is written.
    fn change(
        &mut self,
        work: impl FnOnce(&mut Attempt<'_>) -> Result<Report, Refusal>,
    ) -> Result<Report, Refusal> {
        changeable(self.lent)?;
        let (made, report) = tried(self.lent, work)?;
        on_disk::bytes_that_read_back(&made, DateTime::UNIX_EPOCH)?;
        self.made = Some(made);
        Ok(report)
    }

    fn may_compact(&self) -> Result<(), Refusal> {
        Err(Refusal::CompactedByTheUser)
    }

    fn look_with(
        &mut self,
        work: impl FnOnce(&PartDocument, &mut dyn Pictures) -> Result<Report, Refusal>,
    ) -> Result<Report, Refusal> {
        work(self.lent, self.pictures)
    }

    fn export(
        &mut self,
        to: Export<'_>,
        work: impl FnOnce(&PartDocument) -> Result<Vec<u8>, NotExported>,
    ) -> Result<Report, Refusal> {
        self.file = Some(work(self.lent)?);
        Ok(Report::answering(json!({ "path": to.path })))
    }

    fn selection(&mut self) -> Result<Report, Refusal> {
        let told = selection::told(self.selected, self.lent)?;
        Ok(Report::answering(told))
    }
}
