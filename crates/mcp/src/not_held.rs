//! Why nothing is held, or why what is held keeps a command from being carried
//! out, as a model reads it.

/// What is held and has no name of its own.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Called {
    #[error("whole part")]
    WholePart,
    #[error("a step that is gone")]
    AStepGone,
}

#[derive(Debug, thiserror::Error)]
pub enum Unheld {
    #[error("say what to hold by either step, as \"sketch 2\" or \"step 14\", or whole_part true")]
    StepOrWholePart,
    #[error("{0} is not held by itself: say a sketch, a section or a step, as \"sketch 2\"")]
    NotAStep(String),
    #[error("step {0} changes a variable, which is of no sketch and no matter: hold another step")]
    OfNoStep(usize),
    #[error("step {0} is undone, and there is nothing of it to hold: redo it first")]
    Undone(usize),
    #[error("nothing is held: hold takes a step first")]
    Nothing,
    #[error("another model holds {0}, or what it rests on: leave it, and work on something else")]
    ByAnother(String),
    #[error("{0} comes after the step you hold: release it first")]
    ComesLater(String),
    #[error("{asked} is left alone while you hold {held}: release first, or hold {asked}")]
    LeftAlone { asked: String, held: String },
    #[error("the history is compacted whole, and you hold {0}: release it first")]
    Compacting(String),
    #[error("the user did this elsewhere, leave it: {line}; {possible} can be undone before it")]
    DoneByTheUser { line: String, possible: usize },
    #[error("the user undid this elsewhere, which you leave so: {0}; release first to redo it")]
    UndoneByTheUser(String),
}
