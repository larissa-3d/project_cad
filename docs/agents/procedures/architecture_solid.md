# Architecture, SOLID, adding and errors

The architecture is five pages: [`architecture_graph.md`](architecture_graph.md),
[`architecture_folders.md`](architecture_folders.md),
[`architecture_contexts.md`](architecture_contexts.md),
[`architecture_ports.md`](architecture_ports.md) and
[`architecture_solid.md`](architecture_solid.md).

## SOLID, applied here

**Single responsibility.** The budget of lines per file is in
[`docs/code-layout.md`](../../code-layout.md), *The budget*, and the
test holds it. The repellent is `app/src/screens/viewport.rs`, the largest file
in the repository by a wide margin, where the camera, hit-testing, keyboard
input, gestures and annotation drawing all live together. The files over budget
are named in `FILES_OVER_THE_LINE_BUDGET`.

A file that grows is signalling one responsibility too many, not a need for
subheadings.

**Open/closed.** `PartState::apply` is a `match` on `Operation`: every new
operation reopens the function. That is accepted for now — the exhaustive
`match` is exactly what guarantees no operation is forgotten at replay, and the
compiler checks it. But if the `match` starts holding logic rather than short
calls, extract the body of each arm.

**Liskov substitution.** One implementation of a port must behave like the
others. If the test adapter accepts a path the real one refuses, the tests lie.

**Interface segregation.** One trait per need. A single `Storage` carrying
parts, settings, recents and the crash log would force every test to implement
all of it.

**Dependency inversion.** The business layer defines the trait, the
infrastructure implements it. The trait lives with the code that uses it, never
with the implementation.

## Adding something

**Subtract before you add.** Before a new type, branch or parameter, look for
what the change lets you take out: a special case the new shape makes general,
a field nobody reads any more, a second path to the same result. A requirement
bolted onto a design that did not plan for it is how a file reaches the line
budget.

**A crate** — only when a mode outgrows a single screen and carries business
logic of its own, or when a bounded context in `docs/contexts.md` is being split
out. It respects the graph, and the architecture test gains an edge in the same
commit.

**A mode** — a variant of `enum Screen` (`app/src/screens/mod.rs`) and its own
folder `screens/<mode>/`, holding at least `state.rs` and `view.rs`. Never a
branch grafted onto an existing module. `a_mode_keeps_what_it_knows_apart_from_what_it_draws`
refuses the folder that has neither, and `MODES_WITHOUT_A_PRESENTER` names the
modes that predate the rule — a list that only shrinks. Alongside it,
`PLACES_ALLOWED_TO_HAVE_NO_NET` closes the list `docs/code-map.md` keeps under
**What has no net**: a place leaves it by earning a test and joins it only in
front of a reviewer. Both constants are the authority; reading them beats reading
a copy of them here.

**A widget** — in `ui/`, if a second screen could ever want it.
`settings/viewport.rs` still holds 3 that need something a plain value can't
carry, a logarithmic scale or a custom clamp — the rest moved to `ui/`.

**A dependency** — in `[workspace.dependencies]` at the root, with the version,
then referenced with `.workspace = true`. Check first that it does not break the
table of [`architecture_graph.md`](architecture_graph.md); the architecture test will refuse it for the two geometry crates.

**A constant** — a `const` or an `as const` object. Never mutable global state.

## Errors

`thiserror`, with variants that **name** the case:

```rust
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("part file has no entry named {0}")]
    MissingEntry(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
```

Never a catch-all variant carrying a free `String`: the caller can then decide
nothing, it can only display. The message names the case; the wording the user
reads is chosen in `larissa_app`.

No `unwrap()`, `expect()` or `panic!()` in production code. An `expect()` in a
test is normal and wanted.
