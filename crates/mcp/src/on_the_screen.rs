//! A command done on the part an application shows, which is lent: the new part
//! is handed back, and nothing here saves it nor reaches a file.

use chrono::DateTime;
use larissa_part::{Holder, PartDocument};
use serde_json::json;

use crate::attempt::Attempt;
use crate::changed_since::{self, Changed};
use crate::command::Command;
use crate::held::{self, Held};
use crate::not_exported::NotExported;
use crate::on_disk;
use crate::part_read::PartRead;
use crate::pictures::Pictures;
use crate::refusal::Refusal;
use crate::report::{Note, Report, Where};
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
    /// What the model holds from now on, for the application to lay on the part
    /// it shows; nothing gives back what it held.
    pub held: Option<Held>,
}

/// What the application knows beside the part it lends.
#[derive(Clone, Copy, Debug)]
pub struct Beside<'a> {
    /// What the user has selected on the part.
    pub selected: &'a Selected,
    /// Which model this one is on the part, whose hold is read there.
    pub by: Holder,
    /// The part as the model was last told of it: at the last command answered,
    /// or refused by a sentence that says what changed. Nothing before the first.
    pub seen: Option<&'a PartDocument>,
    /// What the user took back from the model, for as long as its session says
    /// that it holds it: any command tells it.
    pub taken_back: Option<&'a Held>,
}

/// Does what is asked on a copy of `part`, or says why not. One called off
/// meanwhile is refused.
pub fn carry_out_on_the_screen(
    part: &PartDocument,
    beside: &Beside<'_>,
    command: Command,
    pictures: &mut dyn Pictures,
    called_off: impl Fn() -> bool + Send + 'static,
) -> Result<Done, Refusal> {
    if called_off() {
        return Err(Refusal::CalledOff);
    }
    let held = Held::of(part, beside.by);
    let news = news(part, beside, &command, held.as_ref())?;
    let command = match command.takes_what_is_selected() {
        true => {
            let read = PartRead::of(part, held.as_ref());
            let named = command.naming(beside.selected, &read);
            named.map_err(|refusal| held::said_with(refusal, part, held.as_ref()))?
        }
        false => command,
    };
    let mut screen = OnTheScreen {
        lent: part,
        held,
        beside,
        pictures,
        made: None,
        file: None,
    };
    let report = command.carried_out(&mut screen)?;
    if called_off() {
        return Err(Refusal::CalledOff);
    }
    let OnTheScreen {
        made, held, file, ..
    } = screen;
    let mut report = report.of(made.as_ref().unwrap_or(part), held.as_ref());
    report.done = Some(Where::OnTheScreen);
    report.notes.extend(news);
    Ok(Done {
        report,
        part: made,
        file,
        held,
    })
}

/// What the user did that the model is to be told of: a change by names that may
/// be old is refused instead, once for all of it. A release tells what changed
/// to the server alone, which refuses the next change for it.
fn news(
    part: &PartDocument,
    beside: &Beside<'_>,
    command: &Command,
    held: Option<&Held>,
) -> Result<Vec<Note>, Refusal> {
    let changes = command.changes_the_part();
    if let Some(taken) = beside.taken_back
        && (changes || command.releases())
    {
        let refusal = taken.taken_back(part);
        return Err(with_what_changed(refusal, beside.seen, part));
    }
    let taken = beside.taken_back.map(|taken| Note::TakenBack {
        held: taken.called(part),
    });
    let mut news = Vec::from_iter(taken);
    let held = held.filter(|_| !command.takes_a_hold());
    let since = beside.seen.map_or(Changed::Nothing, |seen| {
        changed_since::since(seen, part, held)
    });
    match since {
        Changed::Nothing => {}
        Changed::InTheWay(changed) if changes => {
            return Err(Refusal::ChangedSince {
                version: part.version(),
                changed: changed.join("; "),
            });
        }
        Changed::InTheWay(changed) if !command.releases() => {
            news.push(Note::ChangedSince { changed });
        }
        Changed::FurtherOn(changed) | Changed::InTheWay(changed) => {
            news.push(Note::ChangedFurtherOn { changed });
        }
    }
    Ok(news)
}

/// Why the model holds nothing any more, with what changed on the part since it
/// was `seen`: the model has then seen it as it is.
pub fn with_what_changed(
    unheld: Refusal,
    seen: Option<&PartDocument>,
    part: &PartDocument,
) -> Refusal {
    let since = seen.map(|seen| changed_since::since(seen, part, None));
    match since {
        None | Some(Changed::Nothing) => unheld,
        Some(Changed::FurtherOn(changed) | Changed::InTheWay(changed)) => {
            Refusal::UnheldAndChanged {
                unheld: Box::new(unheld),
                version: part.version(),
                changed: changed.join("; "),
            }
        }
    }
}

struct OnTheScreen<'a> {
    lent: &'a PartDocument,
    held: Option<Held>,
    beside: &'a Beside<'a>,
    pictures: &'a mut dyn Pictures,
    made: Option<PartDocument>,
    file: Option<Vec<u8>>,
}

impl Workplace for OnTheScreen<'_> {
    /// The application saves what it is handed: a part that would not read back
    /// is refused here, as it is before a file is written. So is a step that
    /// would join what is held and rests on what another model holds: nothing
    /// done loses a hold.
    fn change(
        &mut self,
        work: impl FnOnce(&mut Attempt<'_>) -> Result<Report, Refusal>,
    ) -> Result<Report, Refusal> {
        changeable(self.lent)?;
        let who = (self.beside.by, self.held.as_ref());
        let mut tried = tried(self.lent, who, work)?;
        on_disk::bytes_that_read_back(&tried.document, DateTime::UNIX_EPOCH)?;
        tried.document.take_holds_of(self.lent);
        if let Some(held) = &tried.held {
            held.may_be_held(&tried.document, self.beside.by)?;
        }
        self.made = Some(tried.document);
        self.held = tried.held;
        Ok(tried.report)
    }

    fn hold(
        &mut self,
        asked: impl FnOnce(&PartDocument) -> Result<Held, Refusal>,
    ) -> Result<Report, Refusal> {
        changeable(self.lent)?;
        let held = asked(self.lent)?;
        held.may_be_held(self.lent, self.beside.by)?;
        let told = held.told(self.lent);
        self.held = Some(held);
        Ok(Report::answering(told))
    }

    fn release(&mut self) -> Result<Report, Refusal> {
        held::released(&mut self.held, self.lent)
    }

    fn may_compact(&self) -> Result<(), Refusal> {
        Err(Refusal::CompactedByTheUser)
    }

    fn look_with(
        &mut self,
        work: impl FnOnce(&PartRead<'_>, &mut dyn Pictures) -> Result<Report, Refusal>,
    ) -> Result<Report, Refusal> {
        PartRead::of(self.lent, self.held.as_ref()).answers(work, self.pictures)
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
        let read = PartRead::of(self.lent, self.held.as_ref());
        let told = selection::told(self.beside.selected, &read)?;
        Ok(Report::answering(told))
    }
}
