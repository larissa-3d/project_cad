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
            .add_filter(extensions.join(", "), &extensions_offered(extensions))
            .pick_file()
    }
}

/// The extensions a dialog filters on, each in lower and upper case: the
/// portal of a Linux desktop matches them as written, and would hide a
/// `BRACKET.STEP` behind a filter on `step`.
pub fn extensions_offered(extensions: &[&str]) -> Vec<String> {
    extensions
        .iter()
        .flat_map(|extension| [extension.to_lowercase(), extension.to_uppercase()])
        .collect()
}
