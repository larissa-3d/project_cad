//! What a model did in one go, among the lines of the history: a title, and once
//! it is unfolded what can be asked of it, then its lines, each with a box to keep
//! it when the rest goes.

use larissa_part::PartDocument;

use super::line;
use crate::lang::Catalogue;
use crate::screens::part_tree::state::{
    Block, BlockLine, Blocks, Entry, History, HistoryLine, TreeAction,
};
use crate::ui::history_line;
use crate::ui::keep_box::{self, keep_box};
use crate::ui::secondary_button::secondary_button;
use crate::ui::theme::tokens::{SPACING_S, TEXT_QUIET};
use crate::ui::tree_row::{self, TreeRow, held_in_the_row, tree_row};

/// The buttons of an unfolded block, and what they keep clear of its lines.
const BUTTONS: f32 = tree_row::HEIGHT + SPACING_S;

/// How tall the list stands with those blocks unfolded.
pub(super) fn height(history: &History, blocks: &Blocks) -> f32 {
    let each = history.entries.iter().map(|entry| match entry {
        Entry::Line(_) => history_line::HEIGHT,
        Entry::Block(block) if blocks.is_unfolded(block.task) => {
            tree_row::HEIGHT + BUTTONS + block.lines.len() as f32 * history_line::HEIGHT
        }
        Entry::Block(block) => {
            tree_row::HEIGHT + block.mark.as_ref().map_or(0.0, |_| tree_row::MARK)
        }
    });
    each.sum()
}

/// Dimmed while nothing of it is in effect, selected or not. Folded, it says that
/// something of it is held, which its lines say themselves.
pub(super) fn block(
    ui: &mut egui::Ui,
    document: &PartDocument,
    (history, block): (&History, &Block),
    blocks: &Blocks,
    lang: &Catalogue,
) -> Option<TreeAction> {
    let unfolded = blocks.is_unfolded(block.task);
    let title = TreeRow {
        name: &block.title,
        unfolded: Some(unfolded),
        selected: blocks.selected(document) == Some(block.task),
        ink: (!block.can_be_taken_back).then_some(TEXT_QUIET),
        mark: block.mark.as_deref().filter(|_| !unfolded),
        ..TreeRow::default()
    };
    let clicked = tree_row(ui, title).row.clicked();
    let mut action = clicked.then_some(TreeAction::ClickBlock(block.task));
    if !unfolded {
        return action;
    }
    let id = egui::Id::new(("block", block.task));
    held_in_the_row(ui, id, BUTTONS, |ui| {
        let keeps_all = blocks.keeps_all(document, block.task);
        let keeps_some = !blocks.ticked(block.task).is_empty();
        action = offered(ui, block, (keeps_some, keeps_all), lang).or(action);
    });
    for one in &block.lines {
        let id = id.with(one.operation);
        held_in_the_row(ui, id, history_line::HEIGHT, |ui| {
            action = kept_or_not(ui, history, (block, *one), blocks, lang).or(action);
        });
    }
    action
}

fn offered(
    ui: &mut egui::Ui,
    block: &Block,
    (keeps_some, keeps_all): (bool, bool),
    lang: &Catalogue,
) -> Option<TreeAction> {
    // Both buttons fit side by side in the panel at its first width.
    ui.spacing_mut().item_spacing.x = SPACING_S;
    ui.spacing_mut().button_padding.x = SPACING_S;
    let mut asked = |offered: bool, enabled: bool, key: &str| {
        offered && secondary_button(ui, enabled, &lang.t(key)).clicked()
    };
    let key = match keeps_some {
        true => "part_tree.block.take_back_the_rest",
        false => "part_tree.block.take_back",
    };
    let taken_back = asked(block.can_be_taken_back, !keeps_all, key);
    let put_back = asked(block.can_be_put_back, true, "part_tree.block.put_back");
    match (taken_back, put_back) {
        (true, _) => Some(TreeAction::TakeBack(block.task)),
        (_, true) => Some(TreeAction::PutBack(block.task)),
        _ => None,
    }
}

/// A line of the block, its box before it while it is in effect.
fn kept_or_not(
    ui: &mut egui::Ui,
    history: &History,
    (block, one): (&Block, BlockLine),
    blocks: &Blocks,
    lang: &Catalogue,
) -> Option<TreeAction> {
    let shown = &history.lines[one.place];
    ui.spacing_mut().item_spacing.x = 0.0;
    if !one.in_effect {
        ui.add_space(keep_box::WIDTH);
        return line(ui, shown, lang);
    }
    let how = blocks.box_of(block.task, one.operation);
    let named = format!("{}. {}", shown.number, shown.name);
    let label = lang.t_with("part_tree.block.keep", &[("line", &named)]);
    let ticked = keep_box(ui, how.is_ticked, how.needed_by.is_none(), &label).clicked();
    ui.add_space(SPACING_S);
    let needing = how.needed_by.and_then(|by| {
        let mut lines = block.lines.iter();
        let by = lines.find(|line| line.operation == by)?;
        Some(history.lines[by.place].number.to_string())
    });
    let asked = match needing {
        Some(number) => {
            let detail = lang.t_with("part_tree.block.needed_by", &[("number", &number)]);
            let shown = HistoryLine {
                detail,
                ..shown.clone()
            };
            line(ui, &shown, lang)
        }
        None => line(ui, shown, lang),
    };
    let task = block.task;
    let line = one.operation;
    ticked.then_some(TreeAction::Keep { task, line }).or(asked)
}
