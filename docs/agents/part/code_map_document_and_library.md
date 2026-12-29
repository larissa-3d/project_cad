# larissa_part — the document, the variables and the library

Where the document, its variables and formulas, the kept sections, the library and the ports of the part live.
Back to the [crate page](README.md).

| What one is after | File | Way in |
| --- | --- | --- |
| Changing the variables, and what is refused | `part/src/document/variables.rs` | `PartDocument::change_variable`, `Refused`, `Use`, `uses_of`, `formula_of` |
| What later steps lost to what was done last, what became of the areas they stand on, and whether it is under the matter | `part/src/document/since.rs` | `PartDocument::since`, `Since`, `AreasSince` |
| The variables through a compaction | `part/src/compaction/variables.rs` | `compact_variables`, `Renumbered` |
| Recording an operation, undo, redo, going back, compacting, and the part's version | `part/src/document/recording.rs` | `PartDocument::apply`, `undo`, `redo`, `rewind_to`, `compact_history`, `version` |
| What a step rests on: the steps and the variables whose change could change it | `part/src/document/resting.rs` | `PartDocument::rests_on` → `RestsOn`, `is_laid_on_matter` |
| What the models hold: one hold each, of the whole part or of a step and those that joined it, in memory alone, taken over by the part that lands | `part/src/document/holds.rs` | `PartDocument::hold`, `hold_with`, `may_hold`, `release`, `held_by`, `steps_held_by`, `holders`, `who_holds`, `take_held_off`, `was_held_off`, `copy_to_work_on`, `copy_to_work_on_as`, `take_holds_of` |
| All the models keep the hand off, read once for the lines and the rows that say it | `part/src/document/kept_off.rs` | `PartDocument::kept_off` → `KeptOff` |
| What a gesture would change, held against the holds before it is done; a new way to change a part has to ask it | `part/src/document/guard.rs` | `held_off_by`, `may_be_opened`, `Touched`, `touched_by`, `touched_putting_in`, `touched_crossing` |
| The `.lpart` file (zip) | `part/src/document.rs` | `PartDocument`, `SCHEMA_VERSION = 2` |

- A part read from a STEP file: the bodies another program drew, one for each solid, named after the
  file and held as they were read, with no history to replay and never written back over the file nor
  beside it; nothing that would change it is recorded — a stroke, a blend, a rule, a variable — and
  every change refused (#1185, #1216)
  File: `part/src/document/reference.rs`, `part/src/document/recording.rs`,
  `part/src/document/insertion.rs`,
  `part/src/document/variables.rs`
  Way in: `PartDocument::imported`, `is_reference`, `digest_of_the_reference`, `bodies`,
  `Refused::Reference`
- That reference made a part of its own: a new part whose first step is the import of the STEP file,
  the bytes and the name of which the reference kept, or why it is not made one — an STL, several
  bodies, a file too long. The import is read once for every replay of an open part, never undone nor
  rewound past, laid first by a compaction, and fixes the unit at a millimetre; a part whose STEP
  file is missing or declined does not open. Written under version 2, every other part under version
  1 (#1196)
  File: `part/src/document/reference.rs`, `part/src/history/import.rs`,
  `part/src/document.rs`, `part/src/compaction.rs`
  Way in: `PartDocument::made_editable`, `why_not_editable`, `NotEditable`, `stands_on_an_import`,
  `Import`, `Import::digest`, `Operation::Import`, `StepKind::Import`, `History::import`, `History::floor`,
  `History::can_compact`;
  `part/tests/an_import_is_made_a_part_of_its_own.rs`
- That part written in the file asked for and named after it: refused at a path that is not a
  `.lpart` and where a file already is, and nothing written when the reference is not made editable
  (#1196)
  File: `part/src/document/reference.rs`
  Way in: `PartDocument::made_editable_in`, `NotMade`; `part/src/document/tests/made_editable_in.rs`

| What one is after | File | Way in |
| --- | --- | --- |
| The design folder: the index, one folder per step, and the line between them | `part/src/document/design.rs`, `part/src/document/design/opening.rs` | `laid_out`, `read`, `taken_apart`, `put_together` |
| The STEP file a part stands on, deflated once and copied as it is into each archive (#1196) | `part/src/document/design/source.rs` | `SOURCE_ENTRY`, `write`, `read` |

- A section kept in the part: what making or changing one asks, the step it is, the plane it is
  found on again at every replay and tilted by its two angles (#693), broken when its face is gone,
  and the drawings laid on it (#692)
  File: `part/src/history/section.rs`, `part/src/sections.rs`, `part/src/document/sections.rs`
  Way in: `SectionAsked`, `SideDrawing`, `SavedSection::cutting_plane`, `middle_of`,
  `to_the_middle`, `pivot_of`, `pivot_kept_on`,
  `PartState::apply_to_sections`, `PartDocument::sections`, `section_under`, `drawings_on_sections`,
  `is_stood_on`
- A kept section's eye opened or shut by hand: no step of the history, written in the index beside
  the steps; one opened at a time, a section saved giving every one opened back to the rule; read
  only while its section stands, kept through an undo redone or a rewind brought forward, forgotten
  once a new operation drops what was undone or a compaction does (#1108)
  File: `part/src/document/sections.rs`, `part/src/document/recording.rs`,
  `part/src/document/insertion.rs`,
  `part/src/document/design.rs`
  Way in: `PartDocument::section_choice`, `set_section_choice`, `open_section_by_hand`,
  `choices_on_recording`, `forget_choices_past`, `PartState::section_stands`

| What one is after | File | Way in |
| --- | --- | --- |
| The geometry a part is cached with, and the number bumped when a replay or the STEP reader comes to give another | `part/src/document/geometry_cache.rs` | `write`, `read`, `GEOMETRY_ENTRY`, `REBUILT_BY` |
| A part drawn to order, for a test or a measurement | `part/src/drawn_to_order.rs` | `Recipe`, `Recipe::drawn` |
| Writing one out, and timing what it costs | `part/examples/draw_a_part.rs` | `cargo run --release -p larissa_part --features test-support --example draw_a_part -- /tmp/big.lpart sketches=6 storeys=4` |
| The picture a part carries of itself | `part/src/picture.rs` | `Picture` |
| Pulling that picture out without replaying, no file but a part's being read for it | `part/src/document/glance.rs`, `part/src/document/picture_entries.rs` | `PartDocument::picture_in`, `picture_entries::read` |
| Counting a part's sketches and extrusions in effect from its index alone, no step's folder read (#745); that and its picture out of one read of the file | `part/src/document/step_counts.rs`, `part/src/document/glance.rs`, `part/src/document/design.rs` | `PartDocument::step_counts_in`, `StepCounts`, `PartDocument::glance_in`, `Glance`, `design::index_in` |
| What fails when opening a part, a STEP file the reader declines among them | `part/src/errors.rs` | `PartFileError`, `PartFileError::Unread` |
| What a part asks of a filesystem, whether two paths lead to one file among it (#1367) | `part/src/ports/files.rs` | `Files`, `Files::is_same_file`, `FileError` |
| How near its surfaces a part is written in triangles, and the level that covers it instead of one that does not, by hand or by command (#1367) | `part/src/fineness.rs` | `Fineness::gap`, `covering_instead` |
| What browsing a folder of parts asks of it | `part/src/ports/folders.rs` | `Folders`, `Entry` |
| Which files the library lists — a part, and a `.step` or a `.stp` in any case, not an `.stl` — and what tells one from the other (#1214) | `part/src/file_name.rs` | `is_listed`, `is_a_part`, `is_a_step`, `is_an_stl`, `part_file_in`, `PART_EXTENSION` |
| The tree of folders and parts under a root, a STEP file among the parts under its name with its extension (#1214) | `part/src/library/mod.rs` | `read`, `Folder`, `Part`, `name_to_retype`, `name_of` (written in `file_name.rs`) |
| Making a folder, renaming, moving, throwing away; a STEP renamed keeps its extension as it is written, its file moved and never written (#1214) | `part/src/library/tidying.rs` | `create_folder`, `rename_folder`, `rename_part`, `move_part`, `discard`, `file_name::asked_for` |
| A filesystem for tests | `part/src/adapters/in_memory_files.rs` | `InMemoryFiles`, behind `test-support` |
| The real filesystem, atomic writes | `app/src/adapters/files.rs` | `DiskFiles` |
