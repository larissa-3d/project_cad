# larissa_mcp

The commands a model gives to build a part, and the server that hears them:
`larissa-3d --mcp` speaks the Model Context Protocol over stdin and stdout and
opens no window. It lives in `crates/mcp/`.

Back to the [index](../README.md).

- [`connecting_claude_code.md`](connecting_claude_code.md): read it to connect
  Claude Code to the application, and to know what a model can do and what is
  left out.
- [`beside_the_application.md`](beside_the_application.md): read it for a part
  open on the screen of the application, what the two processes say, and what
  the user selected.
- [`holding_a_step.md`](holding_a_step.md): read it for `hold` and `release`,
  the version of the part, and a change refused because the user made one.

## How the crate is cut

| What one is after | File | Way in |
| --- | --- | --- |
| The one table of the commands: name, arguments, what carries each out | `mcp/src/command.rs` | `commands!`, `Command::tools`, `Command::read` |
| The commands themselves, by subject | `mcp/src/command/` | one struct of arguments and its `Carried` each; the shapes (`points`, `rectangle`, `circles`, `arcs`, `ellipses`) lay what `larissa_part::shapes` lays for the tools; `dimensions`, `rules` and `erasing` ask `PartDocument::typed_value`, `rule_asked` and `erasure_of`; `corners` and `corner_cuts` ask `cut_fits` and `Sketch::whole_group_at`; `cutting` asks `trim_at` and `Sketch::crossing_at` |
| Which of the four angles two lines make a value is put on | `mcp/src/command/dimensions/which_angle.rs` | `the_one_meant`, over `Sketch::angle_drawn_at` and `oriented` |
| The commands that copy, and those that move, turn or resize | `mcp/src/command/` | `mirroring`, `patterns` and `changing_pattern` ask `mcp/src/copies.rs`; `moving`, `moving_shapes` and `resizing` ask `larissa_part::dragging` |
| Areas raised or turned, edges rounded or chamfered, a sketch started on a plane, a face or a section | `mcp/src/command/` | `extruding`, `blending_edges`, `sketch` |
| Such a step changed in place: an extrusion, a revolution, a blend of edges | `mcp/src/command/` | `changing_matter`; `ChangeEdgeBlend`, over `PartDocument::edges_before`, `step_reopened` and `blend_stands_as` |
| A step of matter tried, new or changed: refused when it cannot be built or changes nothing, answered with its step and the volume | `mcp/src/matter.rs` | `raised`, `laid`, `raised_again`, `laid_again`, over `larissa_part::same_matter` and `PartDocument::volume_without` |
| The part made, opened, made from an import, and those there are to open | `mcp/src/command/part.rs`, `mcp/src/session.rs` | `CreatePart`, `OpenPart`, `MakeImportEditable`, `ListParts`, over `PartDocument::imported`, `imported_stl`, `made_editable_in` and `larissa_part::library::read` |
| The part written out as a STEP or an STL file | `mcp/src/command/exporting.rs` | `ExportStep`, `ExportStl`, `Workplace::export`, over `larissa_part::Fineness` |
| Why a file is not opened, an import not made editable, a part not exported, a sentence for each case | `mcp/src/file_words.rs`, `mcp/src/not_made_editable.rs`, `mcp/src/not_exported.rs` | `FileWhy`, `StepWhy`, `StlWhy`, `NotMadeEditable`, `NotExported` |
| The sections kept, changed and deleted, and what they are called | `mcp/src/command/sections.rs`, `mcp/src/section_names.rs` | `SaveSection`, `ChangeSection`, `DeleteSection`, over `larissa_part::middle_of`, `to_the_middle` and `pivot_of` |
| Undo, redo, going back to a step | `mcp/src/command/history.rs` | `Undo`, `Redo`, `GoBackToStep` |
| What a step number names, both ways, and what a step is called | `mcp/src/steps.rs` | `of`, `in_effect`, `line`, `operation`, `name`, `named`, over `History::lines` |
| What is measured of a drawing or of the matter | `mcp/src/command/measuring.rs`, `measuring/of_the_body.rs` | `Measure`, over `Sketch::read`, `gap_between_parallels` and `Body::nearest_points_between` |
| The closed areas a place names, and a place inside each | `mcp/src/areas.rs` | `asked`, `inside` |
| What faces, edges and corners are called: `face 3`, `edge 7`, `corner 2` | `mcp/src/body_names.rs` | `face`, `edges`, `corners`, `named`, `of_face`, `of_edge`, `of_corner` |
| Why the kernel did not build a step, a sentence for each `Declined` | `mcp/src/not_built.rs` | `NotBuilt` |
| The body, as it stands or before a step, the part and its sections read back | `mcp/src/describing/` | `body.rs`, `part.rs`, `sections.rs`, the kinds of steps in `kinds.rs`, planes and directions in `space.rs` |
| Which cut the values given are of, and their names both ways | `mcp/src/cut_values.rs` | `CutValues::read`, `named`, `CutKind` |
| What the mirror and the patterns share: the things copied with their ends, a whole count, the angle between copies or in total, the cap at a full turn, the names laid | `mcp/src/copies.rs` | `originals`, `Count`, `Angle`, `within_a_turn`, `laid` |
| What left a sketch besides what was asked | `mcp/src/gone.rs` | `besides` |
| Where a command is done, on the screen or in the file, from one side to the other when the user opens or closes the part meanwhile | `mcp/src/session.rs` | `Session::carry_out`, `Session::with_application`, `Open` |
| What a command asks of the part it works on, whichever of the two it is; a copy tried, then kept or dropped | `mcp/src/workplace.rs` | `Workplace::change`, `look`, `export`, `selection`; `tried` |
| The part in its file: read, tried on, saved; and what is about files, which the application is never given | `mcp/src/session/in_the_file.rs` | `Workplace` for `Session` |
| A command called off while it runs, or that the application no longer lets write: nothing more of it is written | `mcp/src/called_off.rs` | `Session::carry_out_unless`, `OnceLet` |
| The most a model may give: a length, the copies of a pattern, and a variable either is written from | `mcp/src/ceilings.rs` | `within_reach`, `few_enough`, `once_changed` |
| The copy a command works on, its operations folded into one step signed as a model's; the report of a shape, with the rules it laid and the points it joined | `mcp/src/attempt.rs` | `Attempt::apply`, `drawn_in`, `shape_drawn_in`, `go_to`, `kept` |
| What a command did besides: a scale defined, a later step broken or not built, a section that lost its face, a blend reduced, a pattern brought to a full turn, a corner cut with no room left, areas a step of matter lost, left out or took for others; and the volume, once what the matter stands on changed | `mcp/src/consequences.rs` | `between` |
| The variables: made, written again, renamed, deleted, and read back with what uses each | `mcp/src/command/variables.rs`, `describing/variables.rs` | `SetVariable`, `RenameVariable`, `DeleteVariable`, `DescribeVariables`; `Attempt::change_variable` asks `PartDocument::change_variable` |
| What a use of a variable or a size it would break is called, and why a name does not do | `mcp/src/variable_words.rs` | `used_by`, `broken`, `NameWhy` |
| The file beside the open part, whether something else changed it, and whether what is to be written reads back | `mcp/src/on_disk.rs` | `OnDisk::brought_up_to_date`, `save` |
| A sketch read back: points, lines, curves, corner cuts, patterns, mirrors, areas, rules, dimensions, freedom | `mcp/src/describing.rs` | `describing::sketch`, `describing/rules.rs`, `describing/cuts.rs`, `describing/copies.rs` |
| The whole part in one text, a line for each thing | `mcp/src/command/looking.rs`, `mcp/src/describing/told.rs` | `ReadPart`, `describing::told` |
| The part looked at in pictures: which views, which names, which sketches, what is lit | `mcp/src/command/looking.rs` | `LookAtPart`, `Workplace::look_with` |
| What a view is told to show, its long lists cut and counted | `mcp/src/command/looking/listed.rs` | `told` |
| What draws those pictures and the thumbnail, asked and never known: the port, held by `larissa_app::picture::Photographer` | `mcp/src/pictures.rs` | `Pictures`, `Asked`, `Taken`, `Thing`, `View` |
| Why nothing is shown, a sentence for each case | `mcp/src/not_shown.rs` | `NotShown` |
| What things are called: `sketch 2`, `line 3`, `origin`, `x axis`, `cut 1`, `cut 1 centre` | `mcp/src/names.rs` | `sketch`, `element`, `point`, `curve`, `corner_cut`, `cut_point`, `made_between` |
| A place, and what a point laid there joins or is held on; a point laid on one a corner cut offers | `mcp/src/place.rs` | `Place::landing`, over `larissa_part::landing`; `hung_on_a_cut` |
| Millimetres to units, a size given as a number or a formula | `mcp/src/measures.rs` | `to_units`, `asked_in_units`, `Size::read`, `Size::read_length` |
| What a command answers: names and named cases | `mcp/src/report.rs` | `Report`, `Note` |
| A report as the blocks the protocol carries: the text, then each picture after the line that says its view | `mcp/src/content.rs` | `content::of` |
| What a client is told when it connects: each field of a report and each note, by its `///` | `mcp/src/instructions.rs` | `instructions` |
| Why it was refused, said | `mcp/src/refusal.rs`, `mcp/src/bad_formula.rs`, `mcp/src/not_again.rs` | `Refusal`, `BadFormula`, `NotAgain` |
| The protocol, by the official SDK `rmcp`, and the thread the commands are carried out on | `mcp/src/server.rs` | `serve`, `carry_out_in_turn` |

## Adding a command

1. In the file of its subject under `command/`, write the struct of its
   arguments: `Deserialize`, `JsonSchema` and `deny_unknown_fields`. Its `///`
   is the description the model reads, and each field's `///` is the field's.
2. Implement `Carried` for it. A command that changes the part does it inside
   `workplace.change(|attempt| …)`: check every name through `names` first, since
   the part does not check an id and may panic on one; then `attempt.apply`,
   read the outcome, and answer with a `Report` or a `Refusal`.
   One that changes nothing says `ONLY_LOOKS`, one about the files there are
   `IS_ABOUT_FILES`; one that says neither is taken for a change.
3. Add its line to `commands!`, in `command.rs`. It is then listed and handled.
4. An argument that takes the name of a face, an edge, a corner or a thing drawn
   goes by a word of `OF_A_THING`, in `selection.rs`: without it, `selected` is
   not read there.

## What must not break

- A refused command leaves the part, what can be redone and the file as they
  were. What the part records without doing anything is refused too.
- Nothing but the protocol goes to stdout.
- Commands are carried out one at a time, in the order given, on a thread of
  their own. The conversation never waits for one: a ping is answered and a
  cancellation read meanwhile. One called off before it is saved leaves the part
  and its file alone.
- A file changed outside is never written over: it is compared before a command
  works and again just before it writes, whole. A change is refused once when a step
  differs ([how](holding_a_step.md)), else done on what is there. What only looks, an export included,
  reads the part again first and notes `read_again`. A file that is gone refuses both.
- A length or a coordinate a model gives goes through `within_reach`, by
  `Size::read_length` or `asked_in_units`; how many a pattern lays, through
  `few_enough`. Neither ceiling is the application's: a part made past them by
  hand still opens here.
- A note says what it means in its `///`, for the model.
- A drawing rule is the application's own, moved below both when it sat in
  `larissa_app`, and never written a second time here.
- Where a value is written is said without a view: `Sketch::written_at` gives
  the place, and the same place handed back means the same dimension.
- A value an angle of the drawing already measures is put on that angle wherever
  it is written, and moves nothing: a hand reads the angle before it types, a
  model does not. Any other value is of the quarter the place is in, as by hand.
- What a command did to the matter is read off the parts before and after, by
  `PartDocument::since`, which replays the part before once at most for all of
  it: a note or a volume more is not one replay more.
- `set_dimension` lays a dimension whatever the angle. The option by which 0, 90
  or 180 degrees typed lays a rule is the user's; a model has `add_rule`.
- Corners that are already one group of the same kind of cut are not cut again:
  `fillet_corners` and `chamfer_corners` refuse and point to
  `change_corner_cut`, which changes them in place as the tool does by hand.
- A move the drawing did not take is refused, as a drag of it writes nothing;
  one it took part of the way is kept, with a note `landed_elsewhere`.
- A fixed thing named by `move_point` or `move_elements` follows and is fixed
  there, as one grabbed by hand does
  ([what gives way first](../sketch/what_gives_way_first.md)); `move_line` and
  `turn_elements` refuse it, as the side pulled or slid by hand does.
- A variable is changed through `PartDocument::change_variable` and never
  `apply(Operation::Variable)`, which skips what it refuses. Setting a variable
  to what it is, or renaming it to its own name, is refused as `already`. A
  size left declined or without room comes back in the notes of the command.
- A pattern count capped to what already stands is refused, saying the most a
  full turn holds.
- `face 3`, `edge 7` and `corner 2` are ranks in the part as it stands: a change
  may give the name to another. The edges `change_edge_blend` takes are ranks in
  the part before the step, which `describe_body {before_step}` reads. A step
  records the face or the edge itself, never its rank.
- An extrusion or a revolution that leaves the volume as it was is refused,
  where the panel records it and says so. A change of one is judged against the
  part without that step.
- A step number is the line of the history panel, always read off `steps::of`,
  never off the count of operations: a section and a change of a circular
  pattern take no line and shift none. `undo` and `redo` go over its own
  operations ([more](holding_a_step.md)).
- A section is no step. Its number is its rank among the sections ever made,
  and one a sketch lies on is deleted only with `leave_sketches`.
- `measure` answers in millimetres, the scale of the part applied to the matter
  as to a drawing.
- `describe_part` replays a part opened on its cached geometry, once a call: the
  cache does not hold which steps are broken.
- A reference is refused every change by `workplace::changeable`, before anything else
  is looked at. It is read whole: `describe_body` and `measure` name the faces,
  the edges and the corners of all its bodies, running on from one to the next.
- An export is no step and changes neither the part nor its file. It is never
  written over the file the open part was read from, however its path is spelt:
  `Files::is_same_file` tells, since this crate does not reach the disk itself.
- No refusal shows a Rust case or its debug form: a reason that comes from below
  is an enum here, with a sentence for each case.
- A picture is never in the JSON of a report: it goes beside it, as an image.
- A name is written on a picture only where the thing is seen, and every name
  asked is told once for each view: written, hidden, left off for want of room,
  or not drawn. None is dropped in silence: past `MOST_WRITTEN` of a kind, in a
  view as in `read_part`, the rest is a count.
- A sketch the matter is made from is drawn only when it is given, and the answer
  names those not drawn. One whose steps are all broken, or do nothing, is drawn:
  `PartDocument::sketches_in_matter` tells, and no picture is blank for it.
- A thumbnail is taken when the session leaves a part it changed: another is
  opened or created, or the server ends (`Session::leave`). A change drops the
  one there was, so that a server killed leaves a part with none rather than
  with one of another shape. What something else wrote meanwhile is left alone,
  and a drawing that failed is not tried again in the session. Where there is no
  graphics processor the part is saved without one, and `read_part` and the
  `describe_` commands still answer.
- A sentence is written in a `///` or an `#[error(…)]` and nowhere else.

Read [`code-map.md`, The invariants](../../code-map.md#the-invariants), and the
rules of `architecture.rs` as [`AGENTS.md`](../../../AGENTS.md) states them.
