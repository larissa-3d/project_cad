use larissa_part::Holder;
use larissa_prefs::Command;

/// What was asked and waits for the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interruption {
    /// The model that holds what stands in the way. Another may hold more of
    /// it, and is asked about in turn.
    pub by: Holder,
    pub before: GoingBack,
}

/// What goes back over the steps already made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoingBack {
    /// Undoing, redoing or compacting.
    By(Command),
    /// A click on a line of the history, by how many operations it leaves.
    RewindTo(usize),
}
