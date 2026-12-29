# larissa_mcp

The commands a model gives to build a part, and the server that hears them:
`larissa-3d --mcp` speaks the Model Context Protocol over stdin and stdout and
opens no window. It lives in `crates/mcp/`.

Back to the [index](../README.md).

To connect Claude Code:

```sh
claude mcp add larissa -- <path>/larissa-3d --mcp
```

## How the crate is cut

| What one is after | File | Way in |
| --- | --- | --- |
| The one table of the commands: name, arguments, what carries each out | `mcp/src/command.rs` | `commands!`, `Command::tools`, `Command::read` |
| The commands themselves, by subject | `mcp/src/command/` | one struct of arguments and its `Carried` each; the shapes (`points`, `rectangle`, `circles`, `arcs`, `ellipses`) lay what `larissa_part::shapes` lays for the tools; `dimensions`, `rules` and `erasing` ask `PartDocument::typed_value`, `rule_asked` and `erasure_of`; `corners` and `corner_cuts` ask `cut_fits` and `Sketch::whole_group_at`; `cutting` asks `trim_at` and `Sketch::crossing_at` |
| The commands that copy, and those that move, turn or resize | `mcp/src/command/` | `mirroring`, `patterns` and `changing_pattern` ask `mcp/src/copies.rs`; `moving`, `moving_shapes` and `resizing` ask `larissa_part::dragging` |
| Areas raised or turned, edges rounded or chamfered, a sketch started on a face | `mcp/src/command/` | `extruding`, `blending_edges`, `sketch` |
| A step of matter tried: refused when it cannot be built or changes nothing, answered with its step and the volume | `mcp/src/matter.rs` | `raised`, `laid`, over `larissa_part::same_matter` |
| The closed areas a place names, and a place inside each | `mcp/src/areas.rs` | `asked`, `inside` |
| What faces and edges are called: `face 3`, `edge 7` | `mcp/src/body_names.rs` | `face`, `edges`, `of_face`, `of_edge` |
| Why the kernel did not build a step, a sentence for each `Declined` | `mcp/src/not_built.rs` | `NotBuilt` |
| The body and the part read back | `mcp/src/describing/` | `body.rs`, `part.rs`, the kinds of steps in `kinds.rs`, planes and directions in `space.rs` |
| Which cut the values given are of, and their names both ways | `mcp/src/cut_values.rs` | `CutValues::read`, `named`, `CutKind` |
| What the mirror and the patterns share: the things copied with their ends, a whole count, the angle between copies or in total, the cap at a full turn, the names laid | `mcp/src/copies.rs` | `originals`, `Count`, `Angle`, `within_a_turn`, `laid` |
| What left a sketch besides what was asked | `mcp/src/gone.rs` | `besides` |
| The open part, a command tried on a copy then kept and saved, or dropped | `mcp/src/session.rs` | `Session::carry_out`, `Session::change` |
| The copy a command works on, its operations folded into one step | `mcp/src/attempt.rs` | `Attempt::apply`, `drawn_in`, `go_to` |
| What a command did besides: a scale defined, a later step broken or not built, a blend reduced, a corner cut with no room left | `mcp/src/consequences.rs` | `between` |
| The variables: made, written again, renamed, deleted, and read back with what uses each | `mcp/src/command/variables.rs`, `describing/variables.rs` | `SetVariable`, `RenameVariable`, `DeleteVariable`, `DescribeVariables`; `Attempt::change_variable` asks `PartDocument::change_variable` |
| What a use of a variable or a size it would break is called, and why a name does not do | `mcp/src/variable_words.rs` | `used_by`, `broken`, `NameWhy` |
| The file beside the open part, and whether something else changed it | `mcp/src/on_disk.rs` | `OnDisk::as_last_seen` |
| A sketch read back: points, lines, curves, corner cuts, patterns, mirrors, areas, rules, dimensions, freedom | `mcp/src/describing.rs` | `describing::sketch`, `describing/rules.rs`, `describing/cuts.rs`, `describing/copies.rs` |
| What things are called: `sketch 2`, `line 3`, `origin`, `x axis`, `cut 1`, `cut 1 centre` | `mcp/src/names.rs` | `sketch`, `element`, `point`, `curve`, `corner_cut`, `cut_point`, `made_between` |
| A place, and what a point laid there joins or is held on; a point laid on one a corner cut offers | `mcp/src/place.rs` | `Place::landing`, over `larissa_part::landing`; `hung_on_a_cut` |
| Millimetres to units, a size given as a number or a formula | `mcp/src/measures.rs` | `to_units`, `Size::read` |
| What a command answers: names and named cases | `mcp/src/report.rs` | `Report`, `Note` |
| Why it was refused, as a sentence | `mcp/src/refusal.rs` | `Refusal` |
| The protocol, by the official SDK `rmcp` | `mcp/src/server.rs` | `serve` |

## Adding a command

1. In the file of its subject under `command/`, write the struct of its
   arguments: `Deserialize`, `JsonSchema` and `deny_unknown_fields`. Its `///`
   is the description the model reads, and each field's `///` is the field's.
2. Implement `Carried` for it. A command that changes the part does it inside
   `session.change(|attempt| …)`: check every name through `names` first, since
   the part does not check an id and may panic on one; then `attempt.apply`,
   read the outcome, and answer with a `Report` or a `Refusal`.
3. Add its line to `commands!`, in `command.rs`. It is then listed and handled.

## What must not break

- A refused command leaves the part, what can be redone and the file as they
  were. What the part records without doing anything is refused too.
- Nothing but the protocol goes to stdout.
- A drawing rule is the application's own, moved below both when it sat in
  `larissa_app`, and never written a second time here.
- Where a value is written is said without a view: `Sketch::written_at` gives
  the place, and the same place handed back means the same dimension.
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
- `face 3` and `edge 7` are ranks in the part as it stands: a change may give
  the name to another. A step records the face or the edge itself, never its
  rank.
- An extrusion or a revolution that leaves the volume as it was is refused,
  where the panel records it and says so.
- A step number is the line of the history panel, always read off
  `names::step`.
- `describe_part` replays a part opened on its cached geometry, once a call: the
  cache does not hold which steps are broken.
- A sentence is written in a `///` or an `#[error(…)]` and nowhere else.

Read [`code-map.md`, The invariants](../../code-map.md#the-invariants), and the
rules of `architecture.rs` as [`AGENTS.md`](../../../AGENTS.md) states them.
