# larissa_part — the history, the operations and the tests held on them

Where the list of operations, undo and redo, the replay of the history, the operations on a part and the tests held on them live.
Back to the [crate page](README.md).

| What one is after | File | Way in |
| --- | --- | --- |
| List of operations, undo, redo | `part/src/history.rs` | `History`, `Operation` |
| The number each operation is given, the next one to be given, and the one at a place in the list | `part/src/history/numbering.rs` | `History::next_number`, `number_at` |
| Which operations a command of a model made: signed once recorded, kept through undo, a fold and a compaction | `part/src/history/authorship.rs` | `History::sign_as_a_model`, `is_by_a_model`, `signed_as` |
| Several operations folded into one gesture, which one undo takes back | `part/src/history/gesture.rs` | `History::mark`, `fold_into_one_gesture` |
| What a point laid at a place refers to: one already there, or a new one held on what it lands on; what a dragged one is held by once dropped | `part/src/landing.rs` | `joined_or_born`, `born_at`, `landed_on`, `held_at_drop` |
| What a drag writes, by hand or by command: whether a point can be taken, what its drop joins or is held by, the step of a selection moved, a side pulled, a shape turned, a curve resized; nothing for a point or a selection the drawing did not take | `part/src/dragging.rs` | `can_take`, `pull_of`, `PointDrag::settled`, `PointDrag::dropped`, `group_operation`, `reshaped`, `side_operation`, `turn_operation`, `curve_turn_operation`, `resize_operation` |
| What a drawn shape is laid as, by hand or by command: a rectangle with its three right angles, a circle with its rim and tangencies, an arc, an ellipse's operands | `part/src/shapes.rs` | `rectangle`, `circle`, `arc`, `ellipse` |
| The major steps a design is grouped into | `part/src/history/step.rs` | `Step`, `StepKind` |
| Which sketch an operation edits, and so which step it is filed under | `part/src/history/edits.rs` | `Operation::edits` |
| Which step an operation that opens none is filed under: the sketch it edits, or the section it changes | `part/src/history/step.rs` | `StepKind::owner`, `StepKind::opened_by` |
| The history as it is read, one numbered line per action, undone or not, and how far going back to a line rewinds: for the panel and for a command | `part/src/history/lines.rs` | `History::lines` → `Line`, `line_after` |
| Where a step begins and ends in the list, which no screen reads since the history became a flat list | `part/src/feature.rs` | `Feature::all` |
| A step put in among the others, a blend included: after the key step read through and the blends standing on it, undone first all the same; a blend declined there records nothing | `part/src/history/insertion.rs`, `part/src/document/insertion.rs` | `PartDocument::insert_after`, `History::place_after`; `part/tests/inserting_a_step.rs`, `a_blend_is_put_in_among_the_steps.rs` |
| Replaying the history for the geometry | `part/src/replay.rs`, `part/src/state.rs` | `PartState::rebuild`, `PartState::apply` → `Outcome` |
| What a replay notes: what each operation laid, what was raised, which values left the drawing | `part/src/replay.rs` | `Replay`, `Laid`, `SetBy`, `next_value_set` |
| The part shown with each volume's state: the history replayed apart, an invisible step left out, a see-through addition left out and a see-through cut applied, the raw tool of each see-through step kept as a ghost numbered as the part numbers it | `part/src/showing.rs` | `PartDocument::shown` → `Shown`, `Ghost`, `VolumeState`, `PartState::rebuild_showing` |
| The volume of the part without one of its steps of matter, which a change of that step is judged against | `part/src/showing.rs` | `PartDocument::volume_without` |
| The part read through one of its key steps, as the step reader reads it: the design replayed up to the next key step, each step whole as it now stands, the blends standing on that one with it; through the last, the part shown | `part/src/showing.rs`, `part/src/replay.rs` | `PartDocument::shown_through`, `where_reading_stops`, `PartState::stops_at` |
| The part as it stands at one of its key steps, whole, to read its names and its measures there; which step an operation is of, or would change | `part/src/document/reading.rs` | `PartDocument::read_through`, `comes_later`, `operations_through`, `key_step_under`, `step_of`, `step_changed_by` |

- The ways a curve of a drawing is replaced by other curves — trimmed as a trait, an arc, a circle
  or an ellipse, divided, chamfered or rounded — and the fillets and chamfers laid as cuts on
  corners, one group per gesture, their values in millimetres
  File: `part/src/cutting.rs`
  Way in: `PartState::trim`, `trim_arc`, `trim_circle`, `trim_ellipse`, `split`, `chamfer`,
  `fillet`, `lay_cuts`, `sides_now`, `PartState::area_rank`

| What one is after | File | Way in |
| --- | --- | --- |
| Laying every cut still standing again after compaction, one operation per group so the corners keep changing together | `part/src/compaction/cuts.rs` | `add_cuts` |
| A cut changed in place after it was laid, as one step: the operation, and its replay | `part/src/history/cut_change.rs`, `part/src/recutting.rs` | `CutChange`, `CutAsked`, `PartState::change_cut`, `PartDocument::cut_written` |
| A circle, an arc or an ellipse laid down again as the history replays it | `part/src/curves.rs` | `PartState::add_circle`, `add_arc`, `add_ellipse` |
| A selection dragged, a side moved across or a shape turned, replayed | `part/src/pulled.rs` | `PartState::move_many`, `move_segment`, `turn_shape` |
| A point, a trait, a symmetric trait or a rectangle laid down again as the history replays it | `part/src/straight.rs` | `PartState::add_point`, `add_segment`, `add_symmetric_segment`, `add_rectangle` |
| What a drawing's curves became, so a name written before a cut can be read after it | `part/src/descent.rs` | `Descent::record`, `Descent::follow` |
| What a part does when a tool lays copies down | `part/src/copying.rs` | `PartState::mirror`, `PartState::pattern_around`, `PartState::pattern_along`, `Capped::of` |
| A circular pattern changed after it was laid, as one step: the operation, its replay, and what the patterns of a drawing hold | `part/src/history/pattern_change.rs`, `part/src/copying.rs`, `part/src/document/patterns.rs` | `PatternChange`, `PartState::change_pattern`, `PartDocument::patterns_of`, `pattern_as_it_stands`, `pattern_that_laid`, `copies_of` |
| What an operation has to say for itself | `part/src/outcome.rs` | `Outcome` |
| What a typed value does to a part, and what it measures back | `part/src/dimensioning.rs` | `DimensionOutcome`, `PartState::measured`, `apply_written_dimension` |
| What a dimension reads: its value, or what the drawing measures of a readout | `part/src/document/typed_value.rs` | `PartDocument::shown_value` |
| Which sketches the matter is made from, a step broken or doing nothing left out | `part/src/document/matter.rs` | `PartDocument::sketches_in_matter` |
| How a value typed for a dimension is taken before anything is recorded: a rule in its place, refused, unchanged, or set — for the field and for a command | `part/src/document/typed_value.rs`, `part/src/document/rule_in_place.rs` | `PartDocument::typed_value`, `TypedValue`, `same_value`, `lay_in_place_of` |
| What a rule asked for on picked things is recorded as, or why it lays nothing | `part/src/ruling.rs` | `rule_asked`, `NoRule` |
| Whether a fillet or a chamfer fits the corners asked, the largest that does, and the step that lays it — for the tool and for a command | `part/src/corners.rs` | `cut_fits`, `NoFit`, `cut_laid` |
| Which stretch a place on a curve asks a trim to take, as the step that takes it | `part/src/trimming.rs` | `trim_at` |
| The one step that erases a selection, its cuts taken off first, and what that does | `part/src/erasing.rs` | `erasure_of`, `PartState::erase_many` |
| A size as the user wrote it: read, worked out, written back | `part/src/formula.rs`, `formula/reading.rs`, `formula/writing.rs` | `Formula::read`, `value`, `whole`, `written`, `stored` |
| The part's table of variables: names, loops, what a typed size comes to | `part/src/variables.rs` | `Variables`, `VariableChange`, `check_name`, `loop_through`, `size_of` |
| Where the changes to the variables sit in the history | `part/src/history/table.rs` | `History::variable_changes`, `table_operations` |
| The sizes a chamfer or a pattern was asked for, as written | `part/src/history/sizes.rs` | `ChamferAsked`, `RepeatsAsked`, `Operation::sizes` |
| A size that does not hold once the part is rebuilt | `part/src/broken.rs` | `Broken`, `PartState::size`, `broken_since`, `PartDocument::broken_steps` |
| When a size raises nothing, and when a step left the matter as it was: one answer for the panel, a model's command and the replay | `part/src/nothing_raised.rs` | `raises`, `turns`, `same_matter` |
| Which faces of the part a step of matter made, the pieces a later cut parted from them among them | `part/src/extrusion.rs`, `part/src/document/matter.rs` | `PartState::raising`, `PartState::faces_made`, `Body::pieces`, `PartDocument::faces_made_by` |
| An area handed to the kernel as runs and as steps, an ellipse as its arcs | `part/src/profile.rs` | `profile` |
| A step of matter the exact kernel declined: broken under its own number, its faces counted all the same, its reason kept, carried by the cache | `part/src/extrusion.rs`, `part/src/document/matter.rs` | `declined_with`, `PartState::declined`, `PartDocument::is_declined`, `declined_because` |

- An edge of the part chamfered or rounded as a step of its own, the edge chamfer or fillet of the
  part rather than a sketch's corner: the edge named as the body before it named it and found again
  through the faces' numbers as a drawing's face is, a step put in before it included; the value
  asked and the value taken kept when the faces gave less; the face it lays noted as a step of
  matter's, and one the kernel declines on a replay broken and counted past the one number per edge
  it would have given — applied by hand, recorded not at all; written in the part file and kept by a
  compaction (#920)
  File: `part/src/blending.rs`, `part/src/history/blend.rs`, `part/src/document.rs`,
  `part/src/document/design/opening.rs`, `part/src/compaction.rs`; the count in
  `solid/src/body/chamfer.rs`
  Way in: `Operation::Blend`, `BlendShape`, `StepKind::Blend`, `PartState::blend`, `Reduced`,
  `PartDocument::reduced_at`, `Outcome::BlendDeclined`, `Body::count_past_cut`
- A blend step changed in place, in size, kind or edges: one `EditMatter` standing for it, replayed
  in its step; its edges named against the change's own number, the part as it stood when the change
  was made, and offered again as the part before the step still holds them; the block of face
  numbers it was first laid with kept when the change needs no more; a change the kernel declines
  recorded not at all; compaction writing it with its new values, or as first laid then changed when
  edges were taken out or a step was put in before it since (#988)
  File: `part/src/history/matter_change.rs`, `part/src/blending.rs`, `part/src/replay.rs`,
  `part/src/showing.rs`, `part/src/document/matter.rs`, `part/src/compaction/matter.rs`
  Way in: `History::stands_for`, `changes_named_by`, `blends_first_laid`,
  `PartState::named_against`, `PartDocument::edges_before`, `blend_stands_as`, `shown_before`, `change_matter`,
  `blend_written`, `put_in_before`
- A blend step reopened, laid alone as it changes: the part before it replayed once, every volume
  opaque, and kept; the changed blend laid on a copy of it under the step's number, in the block of
  face numbers it was first laid with, its edges named against the number the change would be
  recorded under, as the replay of that change lays it; the body and what the kernel made of it,
  declined or reduced; the one smallest size a blend takes, shared with the panel (#989)
  File: `part/src/blending.rs`
  Way in: `StepReopened`, `PartDocument::step_reopened`, `StepReopened::laid`, `Tried`,
  `is_a_blend_size`; `part/tests/changing_a_blend_step.rs`

| What one is after | File | Way in |
| --- | --- | --- |
| A blend step changed and held against the part laid that way: a new size, kind or set of edges, one undo, a decline, an edge taken out leaving later faces their numbers, an edge of a step put in before it, a compaction, a change made twice | `part/tests/changing_a_blend_step.rs` | |
| A revolution: the axis in the sketch, an area across it cut into its sides, each turned and joined | `part/src/revolution.rs` | `PartState::revolve`, `axis_in_sketch`, `sides_of` |
| The volume a step of matter would raise or take away, alone, for its panel to show before it is applied | `part/src/extrusion.rs`, `part/src/revolution.rs`, `part/src/document/matter.rs` | `PartDocument::tool_of`, `PartState::tool_of`, `turned_tool` |
| A part raised, joined and cut by the exact kernel, held to the arithmetic, and kept exact after a revolution of an ellipse, a broken step since #632 | `part/tests/the_exact_kernel_computes_the_part.rs`, `part/tests/an_exact_body_comes_back_from_json.rs` | |
| A part whose profile holds an arc, turned by the exact kernel into a sphere or a torus, held to Pappus's volume and to the coaxial pairs it meets, and the pairs it declines named (#576) | `part/tests/the_exact_kernel_turns_an_arc.rs` | |
| A part turned from straight runs by the exact kernel, chamfers, points and countersinks included, held to the arithmetic; an area across its axis, hairs off it, a turn declined, a cone met off its axis | `part/tests/the_exact_kernel_turns_the_part.rs` | |
| A revolution the exact kernel cannot make — an ellipse, a profile the reading cannot lay — refused as a broken step, never another kernel's answer (#632) | `part/tests/a_revolution_the_exact_kernel_cannot_make_is_refused.rs` | |

- A STEP file opened as a reference part: named after the file with a body for each solid it holds
  and the faces each answers to, a decline carried back as a part file error naming its case,
  nothing done to it changing its history, its variables or its bodies, and neither a save nor a
  put-away writing it (#1185, #1216)
  File: `part/tests/a_step_file_opens_as_a_reference_part.rs`
  Way in: `PartDocument::imported`, `is_reference`, `bodies`

| What one is after | File | Way in |
| --- | --- | --- |
| A part cut at a slant by the exact kernel, held to the arithmetic: a hole drilled through a slanted face, a shaft cut at a slant, a flat on a chamfer, a point cut through its tip or parallel to its slope; a skew bore still declined | `part/tests/the_exact_kernel_cuts_at_a_slant.rs` | |
