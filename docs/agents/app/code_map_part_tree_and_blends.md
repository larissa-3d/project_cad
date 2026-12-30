# larissa_app — the part tree and the blend panel

Where the edge panel, the reopened blend step, the tree of a part and the history and step reader of the Part panel live.
Back to the [crate page](README.md).

- The edge panel: « Chanfrein » and « Congé » outside a sketch open it rather than the corner tool,
  and it closes while the part is read to a step before any matter; read to a later one, the edges
  are picked on the part as read and the step goes in there (#1370); the size typed beside « Distance : » or
  « Rayon : », « Appliquer » its own command, which the extrusion's apply chord answers while the
  panel is open; the kernel's reason for a decline said in the panel, and nothing recorded (#920)
  File: `app/src/screens/blend.rs`, `app/src/screens/blend_row.rs`, `app/src/commands.rs`,
  `app/src/wording/outcome.rs`, `app/src/screens/viewport/reading.rs`,
  `app/src/screens/viewport/visibility/shown.rs`
  Way in: `BlendState`, `BlendState::answering`, `apply_blend_with`, `ViewportState::record_where_read`,
  `part_read`, `reads_matter`, `blend_row`, `Command::BlendApply`,
  `blend_declined`
- A blend step reopened from its history line's menu or its alert's « Modifier »: the panel filled
  with its kind, its size as written and the edges the part before it still holds; the view drawing
  the part as it stood before the step and naming, lighting and picking its edges there, every
  volume opaque; « Appliquer » recording one change, or nothing when nothing changed; « Annuler »,
  an undo or a rewind closing it (#988)
  File: `app/src/screens/blend.rs`, `app/src/panels.rs`, `app/src/app.rs`,
  `app/src/screens/viewport/visibility/shown.rs`, `app/src/screens/viewport/view.rs`
  Way in: `BlendState::reopened`, `history_moved`, `TreeAction::EditBlend`,
  `ViewportState::reopened`, `part_reopened`, `part_shown`; `app/tests/reopening_a_blend_step.rs`
- A blend step reopened, drawn rebuilt as its panel changes: the step laid on the part before it
  kept from the reopening, drawn opaque in place of the part and met by the pointer, laid again only
  when the kind, the size or the edges change, never at a frame where nothing did, the later steps
  waiting for « Appliquer »; the body kept with the verdict it was laid with, a size that does not
  read keeping both and saying what is wrong; the panel saying the size asked and taken in the
  history line's words, or why the kernel declines, « Appliquer » greyed while it does; a size not
  above zero or naming no variable said after the buttons (#989)
  File: `app/src/screens/viewport/visibility/preview.rs`,
  `app/src/screens/viewport/visibility/shown.rs`, `app/src/screens/viewport/view.rs`,
  `app/src/screens/blend.rs`, `app/src/screens/blend_row.rs`, `app/src/wording/blend.rs`
  Way in: `Previewed`, `ViewportState::keep_up_with_the_step_reopened`, `previewed`,
  `step_reopened`, `BlendState::laid`, `BlendState::tried`, `BlendState::wrong`, `WrongSize`,
  `reduced`, `not_above_zero`, `CaoApp::the_blend_previews_built`;
  `app/tests/a_reopened_blend_step_is_drawn_rebuilt.rs`

| What one is after | File | Way in |
| --- | --- | --- |
| The tree of a part: its bodies, its sketches and its kept sections, a step marked when an area is lost or the kernel declined it, a sketch or a section when its face is gone; of a part made from an import, the import heading its volumes with no eye, and « expérimental » under it and under each sketch and volume (#1196); « réservé » under a held step | `app/src/screens/part_tree/` | `state.rs` `PartTree::of`, `state/marks.rs` `mark`, `held`, `view.rs` `panel`, `view/read_only.rs` |

- The tree's rows clicked: in the open sketch they select, as a click on the canvas does; in another
  they light an element or an area on the canvas; the eye of a sketch; a volume's visibility button
  stepping it round its three states, and « Tout rendre opaque » setting every volume back to
  opaque; a kept section opened by hand by a click on it, opened or shut by hand by a click on its
  eye, which reads open while it is the section on, a click on the row of the section on changing
  nothing and writing nothing, reopened by a double-click, deleted from its menu after a question
  when a drawing stands on it; a circular pattern listed once, its copies under it, a double-click
  reopening its panel (entering its sketch first)
  File: `app/src/screens/part_tree/state/clicks.rs`, `app/src/screens/part_tree/view.rs`,
  `app/src/screens/part_tree/view/pattern.rs`, `app/src/screens/part_tree/view/section.rs` for a
  kept section's row and the question, `app/src/panels.rs`
  Way in: `TreeAction`, `clicked`, `clickable`, `marked`, `take`; `section`,
  `section_delete_confirm`
- The history folded at the bottom of the Part panel: one flat line per action, numbered with
  sections left out, a sketch and a volume named as their rows are, an edge chamfered or rounded
  reading its value, or the value asked and the value taken when the faces gave less, undone lines
  kept and dimmed; H or its header unfolds it, a click on a line rewinds to it, a sketch's line and
  a chamfer's or a fillet's reopen them from their menus, a blend step changed reading its new
  values and its change a line of its own, each line opening a step marked « expérimental » in a
  part made from an import and each line a model made « modèle », each one held « réservé »; with
  the reader's card it is a bottom panel that keeps the tree its title and three rows and itself two
  lines where they fit, both lists ending on whole rows (`THE_TREE_KEEPS`, the tree's row ends kept
  between frames in `part_tree/view.rs`)
  File: `app/src/screens/part_tree/state/history.rs`, `app/src/screens/part_tree/view/history.rs`,
  `app/src/panels.rs`
  Way in: `History::of`, over `larissa_part`'s `History::lines` and `listed`, `HistoryLine`, `Entry`; `history`;
  `TreeAction::ToggleHistory`, `RewindTo`, `EditBlend`
- What a model did in one task, one block of that list: its title unfolded and selected by a click,
  « Tout annuler » and « Remettre » under it, dimmed once nothing of it is in effect; selected, undo
  and redo are its own first, until the user records or undoes something of their own; « réservé »
  on it folded; a refusal said in the title bar (#1436)
  File: `app/src/screens/part_tree/state/history/blocks.rs`,
  `app/src/screens/part_tree/view/history/blocks.rs`, `app/src/commands/going_back.rs`,
  `app/src/screens/ribbon/answering.rs`, `app/src/wording/block.rs`
  Way in: `Block`, `Blocks` (`ViewportState::blocks`), `selected`, `out_of_sight`, `moved_by`;
  `go_back`, `move_a_task`; `Answering::is_enabled`; `TreeAction::ClickBlock`, `TakeBack`, `PutBack`;
  `app/tests/a_model_s_block_in_the_history.rs`
- The lines of a block ticked to be kept, with what they need; and the question asked when something
  rests on what would go, worked out again when the part changes under it (#1436)
  File: `app/src/screens/part_tree/state/history/ticks.rs`, `app/src/ui/keep_box.rs`,
  `app/src/screens/rested_on/`, `app/src/commands/going_back.rs`, `app/src/wording/block.rs`
  Way in: `Ticks`, `Blocks::tick`, `box_of`, `keeps_all`; `keep_box`; `RestedOn::of`, `followed`,
  `Answer`; `ask_what_rests_on_a_task`; `TreeAction::Keep`;
  `app/tests/keeping_a_part_of_a_model_s_task.rs`, `app/tests/what_the_ticks_of_a_block_cost.rs`
- The step reader of the Part panel: one box per key step of the history, those applied, in the
  part's order — the import a part is made from, each sketch, each volume, each section kept —, the
  rank of a box being the rank of its key step, named as their rows are, each wearing the level of
  its row's badge; the boxes and arrows after the reading point not applied, that point kept by the
  canvas and never by the history, ◀ ▶ moving it one box and stopping at either end, the line under
  the row naming the step read to with its problem, the rest hidden and the counter, the legend, the
  canvas drawing the part read through it (`part_shown`) and its sketches as that step left them,
  none past it (`eye_lit`, `reads_through_sketch` in `viewport/visibility.rs`), and a key step added
  bringing it back to the end (`keep_reading_up_with`, called by the canvas once its gestures are
  in)
  File: `app/src/screens/part_tree/state/reader.rs`, `app/src/screens/part_tree/view/reader.rs`,
  `app/src/screens/viewport/reading.rs`, `app/src/panels.rs`
  Way in: `StepReader::of`, `StepReader::seen`, `KeyStep`, `ReadingLine`; `key_steps`;
  `ViewportState::read_to`, `read_previous`, `read_next`, `reads_through`, `keep_reading_up_with`;
  `reader`, `TreeAction::ReadTo`, `ReadPrevious`, `ReadNext`
