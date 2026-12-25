//! The entry of a circular pattern in the tree of a sketch.

use super::{Asked, row};
use crate::lang::Catalogue;
use crate::screens::part_tree::state::{Drawn, Pattern, TreeAction};
use crate::ui::tree_row::{TreeRow, folding_row_from};

/// A circular pattern, once, with the copies it laid under it once unfolded; a
/// double-click reopens its panel.
pub(super) fn entry(
    ui: &mut egui::Ui,
    pattern: &Pattern,
    drawing: &Drawn,
    asked: &mut Asked<'_>,
    lang: &Catalogue,
) {
    let dimmed = drawing.dimmed;
    let name = lang.t("part_tree.pattern");
    let heading = TreeRow {
        name: &name,
        depth: 1,
        dimmed,
        ..TreeRow::default()
    };
    let id = egui::Id::new(("pattern", drawing.step, pattern.number));
    let (touched, unfolded) = folding_row_from(ui, id, (false, true), heading);
    asked.ended(ui);
    if touched.row.double_clicked() {
        asked.action = TreeAction::EditPattern {
            sketch: drawing.sketch,
            number: pattern.number,
        };
    }
    if unfolded {
        for copy in &pattern.copies {
            row(ui, copy, 2, dimmed, asked);
        }
    }
}
