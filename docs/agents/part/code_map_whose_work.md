# larissa_part — whose work is whose, and what is out of effect

Where undo and redo tell the user's work from a model's, where a model's task is kept, and how a name is read once something before it is out, or lays another number of things.
Back to the [crate page](README.md). The reasons are in [`history.md`](../../history.md).

| What one is after | File | Way in |
| --- | --- | --- |
| Which operations a command of a model made: signed once recorded, kept through undo and a fold | `part/src/history/authorship.rs` | `History::sign_as_a_model`, `is_by_a_model`, `is_gone_on_with_by_the_user` |
| What is out of effect and by whom, whose undo and redo it is, going back to a place, what recording drops | `part/src/history/marks.rs`, `part/src/history/dropping.rs` | `Author`, `Out`, `WorkedBy`, `History::in_effect`, `left_to_undo`, `next_to_redo`, `rewind_to`, `drop_what_was_undone`; `part/tests/each_undoes_their_own.rs` |
| What a model does again of what the user undid of its work, and what the user allows | `part/src/history/done_again.rs`, `part/src/document/doing_again.rs` | `History::taken_out_alike`, `is_taken_out_by_the_user`, over `PartState::laid_there`; `PartDocument::does_again`, `allow_again`; `mcp/tests/what_the_user_undid_is_not_done_again.rs` |
| What a model did in one go: under a hold, or in a row without one | `part/src/history/tasks.rs` | `Task`, `UnderAHold`, `History::tasks`, `task`, `can_take_back`, `can_put_back`, `is_out_with_its_task`, `file_under_its_task`, `group_into_tasks` |
| The list as it is shown, a task one block after the step held, and what stands with a click on a line | `part/src/history/listed.rs` | `History::listed` → `Listed`, `Block`; `positions_shown`, `kept_standing_after`, `stands_after`; `part/tests/a_model_s_task_is_one_block.rs` |
| A task taken out and put back, or why not; taken out whatever rests on it | `part/src/document/taking_back.rs` | `PartDocument::take_back`, `take_back_all_the_same`, `put_back` → `NotMoved`; `part/tests/a_model_s_task_is_taken_back.rs` |
| What rests on some operations, and what some cannot hold without | `part/src/document/standing_on.rs` | `PartDocument::resting_on`, `needed_by`; `part/tests/a_part_of_a_model_s_task_is_kept.rs` |
| What goes of a task when some of its lines are kept, or all that is rested on, and what each line needs | `part/src/document/keeping.rs` | `PartDocument::rest_of`, `rest_nothing_stands_on`, `staying_for`, over `History::lines_of_task` |
| Which operations laid what one names | `part/src/replay/laid_by.rs` | `PartState::laid_what_is_named` |
| A size, a rule or a move left on something erased | `part/src/broken.rs` | `PartState::is_left_on_nothing`, over `Sketch::is_erased` |
| What operations were recorded under, said where the history no longer gives it of itself, and how the file holds it | `part/src/history/layouts.rs`, `part/src/history/layouts/written.rs` | `Layout`, `History::recorded`, `settle_layouts`, `is_read_as_recorded`, `written_layouts`; `part/tests/a_change_beneath_is_little_in_the_file.rs` |
| Every name kept on its thing when an earlier step comes to lay another number of them: how the part stood, noted before the rebuild, and what is said after it | `part/src/history/settling.rs` | `Stood`, `History::notes_how_it_stood`, `rebuilt`; `part/tests/a_name_stays_on_its_thing_when_an_earlier_step_changes.rs`, `part/tests/an_earlier_step_changed_in_any_way_moves_no_name.rs` |
| Which operations may have earlier ones lay another number of things | `part/src/history/disturbing.rs` | `History::disturbers` → `Disturbers::reach` |
| How many things the operations before one had laid as it was recorded, read on the part at hand or replayed | `part/src/history/counting.rs` | `Counting`, `History::grouped`; `part/tests/one_rebuild_for_each_undo.rs` |
| Every element an operation names, said another way, and what is done to the rest when some are gone | `part/src/history/names.rs` | `Operation::renamed`, `names_in`, `is_done_to_the_rest` |
| Reading an operation as the part now numbers its things, or leaving it out, waiting | `part/src/replay/reading.rs` | `PartState::read_now`, `face_read_as`; `part/tests/a_name_stays_on_its_thing_whoever_undoes.rs`, `part/tests/two_at_work_in_any_order.rs` |
