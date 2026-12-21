# Architecture, contexts and gaps

The architecture is five pages: [`architecture_graph.md`](architecture_graph.md),
[`architecture_folders.md`](architecture_folders.md),
[`architecture_contexts.md`](architecture_contexts.md),
[`architecture_ports.md`](architecture_ports.md) and
[`architecture_solid.md`](architecture_solid.md).

## Bounded contexts

The crate graph says what may depend on what. [`docs/contexts.md`](../../contexts.md)
says where the seams are and why, and it is the target the refactor works
towards. [`docs/glossary.md`](../../glossary.md) holds the words.

Read both before deciding where something lives. The short version:

- **`larissa_sketch` — the drawing**, and **`larissa_solid` — the matter**, are the two
  real domains. Pure mathematics. A geometry rule belongs in one of them.
- **`larissa_render` — the picture**, **`larissa_app` — the shell**.
- **`larissa_part` — the part**, and **`larissa_prefs` — the preferences**, are two
  contexts and two crates. They shared a manifest and nothing else until #26
  separated them; `docs/contexts.md` holds the reading that led to it.
  `history`, `state` and `document` are the part; `settings`, `theme`,
  `shortcuts`, `toolbar`, `recents`, `config` and `command` are the preferences.

The folders of [`architecture_folders.md`](architecture_folders.md) belong to the **context**, not to the crate that happens to
hold it. Three consequences:

- **A folder appears only where the role exists.** `larissa_part` earned a `ports/`
  and an `adapters/` with #42, `larissa_prefs` with #43, and `larissa_app` a `ports/`
  with #746, for the platform's file dialogs, beside the `adapters/` it held for
  the disk, the clock and the window's place. No other crate holds either. A
  context moving is a flat `git mv` per file, and earns its folders when a port
  gives it a role to name.
- **A folder never straddles two contexts.** A `model/` holding both a `Theme`
  and an `Operation` is not a folder that needs subheadings — it is two crates
  that have not been separated yet, and it is the signal to separate them.
- **A context never reaches into another one's `model/`.** It goes through a
  port, or the translation is named and lives at the seam. The three that exist
  are `PointRef::{Existing, New}`, the `f64` → `f32` narrowing, and a named case
  becoming a sentence.

## Three patterns already here, never named

Naming them matters because an agent that does not see them breaks them.

**Event sourcing.** `History` is a log of `Operation`; `PartState::rebuild` is
the projection. Undo, redo and stepping back are the same operation because
they are all replay. The consequence is hard: **an `Operation` is immutable once
written and its meaning is frozen** — changing how one replays changes what
every existing `.lpart` draws. A new behaviour is a new variant, never a new
reading of an old one.

**Aggregate root.** `Sketch` is one. Points, segments, circles, dimensions and
constraints are not valid independently — the solver resolves them together. Its
fields are private and stay private: every change goes through the root, or the
invariant is lost.

**Anti-corruption layer.** `PointRef::{Existing, New}` translates between what
the user did and what the drawing records: snapping depends on the zoom at the
time, so the interface resolves it at the click and the part stores the answer.
The `f64` → `f32` narrowing towards `larissa_render` is the other one.

## The known gaps — debt, not models

One place contradicts the above. It is written down here so it is never copied
as an example. A second one — a crate called `cao_core` whose documentation
claimed "domain types" — was closed by #28, which renamed it after what it
holds.

### I/O is hardwired below the boundary — settled

`crates/prefs/src/` called `std::fs`, `directories::ProjectDirs` and
`chrono::Local::now()` from `recents.rs`, `settings.rs` and `storage.rs`;
`crates/part/src/document.rs` was a fourth. #41 handed the hour over, #42 and
#43 gave the `Files` port, and #44 turned the directories into a `Locations`
value the shell reads. `FILES_ALLOWED_TO_REACH_OUTSIDE` is empty, and the
architecture test now fails on the first file added back to it.

It used to show in the tests: they wrote into `std::env::temp_dir()`, created
real directories and deleted them with `remove_dir_all` — slow, dependent on
the environment, and two of them landing on the same directory trod on each
other. What is left of that is the crash log, which is a real file by nature
and lives in the shell.
