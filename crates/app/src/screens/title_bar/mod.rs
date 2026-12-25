//! The first row of the part screen: the way home, the part's name, where the
//! view stands, the way to make an import editable, the message, and the count
//! of the part's alerts, which opens their list.

mod state;
mod view;

use std::path::Path;

use larissa_part::PartDocument;

pub use state::{Held, TitleBar, settle};
pub use view::show;

use crate::lang::Catalogue;
use crate::screens::part_tree::TreeAction;
use crate::screens::sketch::SketchEditor;
use crate::screens::viewport::ViewportState;

/// What was asked on the title bar in one frame.
pub struct Asked {
    pub home: bool,
    pub make_editable: bool,
    /// By the button of an alert.
    pub of_the_tree: TreeAction,
}

/// Puts the title bar on screen from what the shell holds for it, and says what
/// was asked on it.
pub fn run(
    ui: &mut egui::Ui,
    document: &PartDocument,
    path: &Path,
    editor: &SketchEditor,
    viewport: &ViewportState,
    held: &mut Held,
    lang: &Catalogue,
) -> Asked {
    let alerts = held.alerts(document, lang);
    let error = held.covering.as_ref().map(|lying| lying.error.as_str());
    let bar = TitleBar::listing(alerts, (document, path), editor, viewport, error, lang);
    show(ui, &bar, &mut held.alerts_open, (&viewport.theme, lang))
}
