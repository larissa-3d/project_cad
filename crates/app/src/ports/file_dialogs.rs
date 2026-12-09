//! What the shell asks of the platform's file dialogs: a place the user picks
//! to write a file to, or a file the user picks to read, and nothing when they
//! cancel.

use std::path::PathBuf;

pub trait FileDialogs {
    /// Where the user wants a file of `extension` written, `suggested` offered
    /// as its name.
    fn save_to(&self, suggested: &str, extension: &str) -> Option<PathBuf>;

    /// Which file, of any of `extensions`, the user wants read.
    fn open_from(&self, extensions: &[&str]) -> Option<PathBuf>;
}
