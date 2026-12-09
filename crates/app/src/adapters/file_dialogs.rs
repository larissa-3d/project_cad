//! The platform's own file dialogs, through `rfd`.

use std::path::PathBuf;

use crate::adapters::save_dialog::with_extension_among;
use crate::ports::file_dialogs::FileDialogs;

/// The dialogs of the system the application runs on: each one waits for the
/// user's answer.
pub struct NativeFileDialogs;

impl FileDialogs for NativeFileDialogs {
    fn save_to(&self, suggested: &str, extension: &str) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .add_filter(extension, &[extension])
            .set_file_name(format!("{suggested}.{extension}"))
            .save_file()
            .map(|path| with_extension_among(path, &[extension]))
    }

    fn open_from(&self, extensions: &[&str]) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .add_filter(extensions.join(", "), extensions)
            .pick_file()
    }
}
