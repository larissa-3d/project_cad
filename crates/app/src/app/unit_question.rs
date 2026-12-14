//! The unit an STL file's numbers are written in, which the file does not
//! say: asked once the file is chosen, before it is read.

use std::path::PathBuf;

use super::CaoApp;
use crate::ui::question::{Question, ask_choosing};

/// What one of an STL file's numbers may stand for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Millimetres,
    Centimetres,
    Metres,
    Inches,
}

impl Unit {
    /// In the order they are offered, millimetres first and chosen first.
    const ALL: [Unit; 4] = [
        Unit::Millimetres,
        Unit::Centimetres,
        Unit::Metres,
        Unit::Inches,
    ];

    fn millimetres(self) -> f64 {
        match self {
            Unit::Millimetres => 1.0,
            Unit::Centimetres => 10.0,
            Unit::Metres => 1000.0,
            Unit::Inches => 25.4,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Unit::Millimetres => "import.unit.millimetres",
            Unit::Centimetres => "import.unit.centimetres",
            Unit::Metres => "import.unit.metres",
            Unit::Inches => "import.unit.inches",
        }
    }
}

/// An STL file chosen and not read yet, and the rank in [`Unit::ALL`] of
/// the unit chosen for it so far.
pub(super) struct UnitAsked {
    path: PathBuf,
    chosen: usize,
}

impl UnitAsked {
    pub(super) fn of(path: PathBuf) -> Self {
        Self { path, chosen: 0 }
    }
}

impl CaoApp {
    /// The question, over whatever is drawn, while an STL file waits for its
    /// unit: answered, the file is read in the unit chosen; cancelled,
    /// nothing else moves.
    pub(super) fn ask_the_unit(&mut self, ui: &egui::Ui) {
        let Some(asked) = &mut self.unit_asked else {
            return;
        };
        let lang = self.remembered.lang();
        let question = Question {
            title: lang.t("import.unit.title"),
            body: lang.t("import.unit.body"),
            yes: lang.t("import.open"),
            no: lang.t("import.cancel"),
        };
        let names = Unit::ALL.map(|unit| lang.t(unit.key()));
        let choices = names.each_ref().map(String::as_str);
        let answer = ask_choosing(ui, "stl_unit", &question, &choices, &mut asked.chosen);
        match answer {
            Some(true) => {
                if let Some(UnitAsked { path, chosen }) = self.unit_asked.take() {
                    self.import_stl(path, Unit::ALL[chosen].millimetres());
                }
            }
            Some(false) => self.unit_asked = None,
            None => {}
        }
    }
}
