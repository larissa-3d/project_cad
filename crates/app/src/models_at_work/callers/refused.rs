//! What each server was refused in a row by this window, which blocks it until
//! the user lets it go on.

use larissa_mcp::{Command, NotAgain, Refusal, RefusedInARow};
use larissa_part::Holder;

use super::{Callers, Known, Server};
use crate::models_at_work::refusing::Why;

impl Server {
    pub(super) fn is_at_work(&self) -> bool {
        !self.is_stopped && !self.refused.is_blocked()
    }

    /// The count starts again; a stop of the user's is left as it is.
    pub(super) fn is_let_go_on(&mut self) {
        self.refused = RefusedInARow::default();
    }
}

impl Known {
    /// Whether that server may change something, or why not.
    pub(super) fn lets_change(&self, server: u64) -> Result<(), Refusal> {
        match self.servers.get(&server) {
            Some(server) if server.is_stopped => Err(Refusal::Stopped),
            Some(server) if server.refused.is_blocked() => Err(NotAgain::Blocked.into()),
            _ => Ok(()),
        }
    }
}

impl Callers {
    /// That server did it, which starts the count again.
    pub fn did(&self, Holder(server): Holder, command: &Command) {
        if let Some(server) = self.known().servers.get_mut(&server) {
            server.refused.starts_again_after(command);
        }
    }

    /// Counts a refusal, `why` being what the window would say of it, and hands
    /// it back as the server is to read it. One too many refuses what else that
    /// server asked.
    pub fn counts(
        &self,
        Holder(asking): Holder,
        command: &Command,
        refusal: Refusal,
        why: Why,
    ) -> Refusal {
        let mut known = self.known();
        let Some(server) = known.servers.get_mut(&asking) else {
            return refusal;
        };
        let refusal = server.refused.counts(command, refusal);
        server.why = why;
        let is_blocked = server.refused.is_blocked();
        drop(known);
        if is_blocked {
            self.refuse(
                |given| given.server == asking && !given.only_looks,
                || NotAgain::Blocked.into(),
            );
        }
        refusal
    }

    /// Those blocked, but for one the user stopped, which the window says.
    pub fn blocked(&self) -> Vec<(Holder, Why)> {
        let known = self.known();
        let blocked = known
            .servers
            .iter()
            .filter(|(_, server)| server.refused.is_blocked() && !server.is_stopped);
        blocked
            .map(|(server, known)| (Holder(*server), known.why))
            .collect()
    }

    pub fn let_one_go_on(&self, Holder(server): Holder) {
        if let Some(server) = self.known().servers.get_mut(&server) {
            server.is_let_go_on();
        }
    }

    /// Those blocked for having done again the operation of that number.
    pub fn let_go_on_after(&self, allowed: u32) {
        let mut known = self.known();
        let blocked = known.servers.values_mut();
        let blocked = blocked.filter(|server| server.refused.is_blocked());
        for server in blocked.filter(|server| server.why == Why::Undone(allowed)) {
            server.is_let_go_on();
        }
    }

    /// What was refused is of a part that is shown no more: to allow the operation
    /// of that number in another lets nobody go on.
    pub fn leave_the_part(&self) {
        for server in self.known().servers.values_mut() {
            server.why = Why::Other;
        }
    }
}

#[cfg(test)]
mod tests;
