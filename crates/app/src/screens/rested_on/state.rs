use std::collections::BTreeSet;

use larissa_part::PartDocument;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    KeepWhatItNeeds,
    TakeBackAnyway,
    DoNothing,
}

/// What was asked and waits for the answer.
#[derive(Clone, Debug, PartialEq)]
pub struct RestedOn {
    pub task: u32,
    /// The lines of it the user ticked, kept whatever is answered.
    ticked: BTreeSet<u32>,
    /// What rests on the others, never nothing.
    pub resting: Vec<u32>,
    /// What still goes with all that is rested on kept.
    left: BTreeSet<u32>,
    version: u64,
}

impl RestedOn {
    /// `resting` is why the part did not take it back.
    pub fn of(
        document: &PartDocument,
        task: u32,
        ticked: BTreeSet<u32>,
        resting: Vec<u32>,
    ) -> Self {
        Self {
            left: document.rest_nothing_stands_on(task, &ticked),
            version: document.version(),
            task,
            ticked,
            resting,
        }
    }

    /// The question as it is to be asked now: another once the part changed, for the
    /// task may hold more. Nothing once nothing rests on it.
    pub fn followed(self, document: &PartDocument) -> Option<Self> {
        if self.version == document.version() {
            return Some(self);
        }
        let resting = document.resting_on(&document.rest_of(self.task, &self.ticked));
        (!resting.is_empty()).then(|| Self::of(document, self.task, self.ticked, resting))
    }

    /// The answers there are, backing out the last. Keeping all of it is none.
    pub fn answers(&self) -> Vec<Answer> {
        let keeps_some = (!self.left.is_empty()).then_some(Answer::KeepWhatItNeeds);
        let others = [Answer::TakeBackAnyway, Answer::DoNothing];
        keeps_some.into_iter().chain(others).collect()
    }

    /// What of the task goes with that answer.
    pub fn going(&self, document: &PartDocument, answer: Answer) -> BTreeSet<u32> {
        match answer {
            Answer::KeepWhatItNeeds => self.left.clone(),
            Answer::TakeBackAnyway => document.rest_of(self.task, &self.ticked),
            Answer::DoNothing => BTreeSet::new(),
        }
    }
}
