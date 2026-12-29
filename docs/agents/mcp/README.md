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
| The commands themselves, by subject | `mcp/src/command/` | one struct of arguments and its `Carried` each; the shapes (`points`, `rectangle`, `circles`, `arcs`, `ellipses`) lay what `larissa_part::shapes` lays for the tools; `dimensions`, `rules` and `erasing` ask `PartDocument::typed_value`, `rule_asked` and `erasure_of` |
| What left a sketch besides what was asked | `mcp/src/gone.rs` | `besides` |
| The open part, a command tried on a copy then kept and saved, or dropped | `mcp/src/session.rs` | `Session::carry_out`, `Session::change` |
| The copy a command works on, its operations folded into one step | `mcp/src/attempt.rs` | `Attempt::apply`, `drawn_in`, `go_to` |
| What a command did besides: a scale defined, a later step broken | `mcp/src/consequences.rs` | `between` |
| The file beside the open part, and whether something else changed it | `mcp/src/on_disk.rs` | `OnDisk::as_last_seen` |
| A sketch read back: points, lines, curves, areas, rules, dimensions, freedom | `mcp/src/describing.rs` | `describing::sketch`, `describing/rules.rs` |
| What things are called: `sketch 2`, `line 3`, `origin`, `x axis` | `mcp/src/names.rs` | `sketch`, `element`, `point`, `curve`, `made_between` |
| A place, and what a point laid there joins or is held on | `mcp/src/place.rs` | `Place::landing`, over `larissa_part::landing` |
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
- A sentence is written in a `///` or an `#[error(…)]` and nowhere else.

Read [`code-map.md`, The invariants](../../code-map.md#the-invariants), and the
rules of `architecture.rs` as [`AGENTS.md`](../../../AGENTS.md) states them.
