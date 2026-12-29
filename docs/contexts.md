# Bounded contexts

Where the seams are, why they fall there, and what has to be translated when
something crosses one. [`ARCHITECTURE.md`](ARCHITECTURE.md) says which crate may
depend on which; this says why the lines fall where they do, and what the
refactor has left to move. The words used here are in
[`glossary.md`](glossary.md).

A context is a stretch of code where one word means one thing. Two contexts may
use the same word for different things, and that is fine as long as something
translates at the boundary. What is not fine is a boundary nobody drew.

## Today

```
larissa_app  ──►  larissa_part   ──►  larissa_sketch
   │                 └─────────────►  larissa_solid
   ├──────────►  larissa_mcp    ──►  larissa_part, larissa_sketch, larissa_solid
   ├──────────►  larissa_prefs
   └──────────►  larissa_render

larissa_migrate   (nothing points at it yet, and it points at nothing)
```

Eight crates, one context each. `larissa_app` also reaches `larissa_sketch` and
`larissa_solid` directly, which the arrows leave out: the route through `larissa_part`
is the one that carries a part, not an exclusive one.

- **`larissa_sketch` — the drawing.** Points, segments, circles, dimensions,
  constraints, the solver, closed regions. Pure mathematics: no disk, no clock,
  no GPU. Rich, precise language of its own.
- **`larissa_solid` — the matter.** Prisms, revolutions, union and difference,
  computed by the exact kernel on planes, cylinders, elliptic walls, cones,
  spheres and tori (`brep`), the only kernel since #579.
  Also pure mathematics, and it knows nothing of `larissa_sketch`. What leaves it
  is a `Body`: the brep and its drawing stay inside, which is what
  let #526 put the exact kernel behind it without the rest of the workspace
  noticing (#499).
- **`larissa_render` — the picture.** Camera, orientation cube, vertex buffers,
  wgpu. Knows no interface framework.
- **`larissa_part` — the part.** `Operation`, `History`, `PartState`,
  `PartDocument`. Its language is operation, replay, step, part. Its invariant
  is that the geometry is never stored, only replayed, and that an operation's
  meaning is frozen the moment a file is written with it. It is versioned inside
  a `.lpart`.
- **`larissa_migrate` — the older files.** A chain of steps, each one turning a
  file of version n into a file of version n + 1, so that a part written by an
  older release opens in the current one. It reads a document as plain values
  and knows nothing of `larissa_part`'s types: it holds each past shape of the
  format as it was. The chain holds no step yet: a file of version 1 is read as
  it stands beside one of version 2 (#1196).
- **`larissa_prefs` — the preferences.** Themes, shortcuts, toolbar layout,
  profiles, recent files. Its language is profile, theme, chord, layout. It
  shares no invariant with the part, its lifetime is the installation rather
  than the document, and it lives under the user's config directory.
- **`larissa_mcp` — what a model asks.** A command, its report, its refusal.
  Its language is the one a model is spoken to in: millimetres and degrees, and
  things called by the name and number the application shows. It turns them into
  the operations of `larissa_part`, and turns what the part does in silence into
  an answer. It holds no rule of the drawing or of the part.
- **`larissa_app` — the shell.** Window, routing between modes, gestures, wording.

## The seam that was drawn

`larissa_part` and `larissa_prefs` shared one crate, `cao_core`, and shared nothing
else: no
invariant, no vocabulary, no lifetime. Nothing on the preferences side ever
reached for the part. They were already decoupled; the crate boundary simply had
not been drawn where the decoupling was. Move 1 (#26) drew it. Move 2 (#28)
renamed what was left after what it holds — it never was the domain, it depends
on both domains and orchestrates them, and the old name made that
misunderstanding on every reading.

Two decisions shaped the cut, and both outlive it.

### `command.rs` went with the preferences

It is the one file where membership was a choice rather than a reading. Its
vocabulary is the part's — `NewSketch`, `Undo`, `ExtrusionCut` — but `Command`
is the vocabulary of *intent*, not of what the part records: nothing replays a
`Command`, and no `.lpart` mentions one. Its only two consumers are
`toolbar.rs` and `shortcuts.rs`, which bind it to a gesture and to a chord, and
`toolbar.rs` serialises it into the profile. Leaving it behind would have
pointed `larissa_prefs` at `larissa_part`, the one edge the graph forbids.

### `storage.rs` was cut three ways rather than moved

It was imported from both sides: `document.rs` took `StorageError` from it,
`settings.rs` and `recents.rs` took `StorageError` **and** `project_dirs()`. It
also held three unrelated things:

| What | Went to | Why |
| --- | --- | --- |
| `StorageError` | split in two | `larissa_part` got `PartFileError`, with `Archive` and `MissingEntry`; `larissa_prefs` kept `StorageError`. `Io`, `Json` and `UnsupportedVersion` sit on both. |
| `project_dirs()` | `larissa_prefs`, then `larissa_app` | It stayed one move longer than planned because every caller was a preference. #44 turned what it answers into a `Locations` value, and the asking became `app/src/adapters/locations.rs`. |
| `default_projects_dir()` | `larissa_prefs` | A pure function of a `Locations` since #44, and testable for the first time. |
| `crash_log_path()`, `record_panics()` | `larissa_app` | Planned for the shell, held back by `project_dirs()`, and moved with it in #44: a panic hook is a process concern and its timestamp is presentation. |

The cut cost one variant and two `#[from]` duplicated. The three alternatives
all cost more: moving `storage.rs` whole would have made `larissa_part` depend on
`larissa_prefs`, leaving it behind would have made `larissa_prefs` depend on `larissa_part`,
and a third plumbing crate is a crate nobody asked for.

`ProjectDirs::from("dev", "cao", "cao")` was moved, never retyped. The smallest
difference in that triple relocates the user's configuration directory and loses
them their profiles, their shortcuts and their recent files.

## The folders appear where the role appears

Inside a crate, a file's role is carried by the folder that holds it —
`model/`, `ports/`, `adapters/`, `services/`, and in the shell `ui/` and
`screens/<mode>/`. [`code-layout.md`](code-layout.md) says what each one means
and what it may import.

**The first two appeared with #42.** `larissa_part` holds a `ports/` — `trait Files`,
the whole of what a part asks of a filesystem — and an `adapters/` where its
in-memory double sits; the real one, `DiskFiles`, is in the shell. [`code-layout.md`](code-layout.md)
carries the rule that settles where they appear: *a folder appears only where
the role exists.* The layout above is a destination, not a
scaffold to erect now and fill later.

So moves 1 and 2 were flat `git mv`s, one file each, and no folder appeared.
`larissa_prefs` earned the same two folders with #43, which put `settings.rs` and
`recents.rs` behind a trait, and #44 handed them the directories they write
into.

**Its `trait Files` is its own, not the part's, and the three methods are the
same three.** The graph forbids `larissa_prefs` from reaching into `larissa_part`, and a
third crate holding one trait is a crate nobody asked for — so the port is
written twice and `DiskFiles` implements both, translating one `FileError` into
the other. That is the price of the edge that is not there, paid in the shell
where it is visible. Two ports that describe the same three calls today are also
free to stop describing the same ones: what a part asks of a filesystem and what
a profile asks of one are not obliged to stay equal.

Two rules follow all the same, and they are the ones that keep a seam findable:

- **A folder never straddles two contexts.** A `model/` holding both a `Theme`
  and an `Operation` is not a folder in need of subheadings — it is the signal
  that the crate is two crates, which is what `cao_core` was until move 1 took
  the preferences out of it.
- **A context never reaches into another one's `model/`.** It goes through a
  port, or the translation is named and lives at the seam. The three that exist
  are described just below.

## What crosses, and what translates

Three boundaries carry a real translation. They are the places where a change
on one side must not be allowed to leak to the other.

**Intent → reference.** `PointRef::{Existing, New}` sits between what the user
did and what the drawing records. Snapping depends on the zoom at the time, so
the interface resolves it *at the moment of the click*; the part stores the
answer, never the question. Re-deriving it on replay would rebuild a different
drawing.

**Exactness → pixels.** `larissa_sketch` and `larissa_solid` compute in `f64`;
`larissa_render` and `egui` take `f32`. The narrowing happens at that boundary and
nowhere earlier — a conversion further in is a loss of precision taken for no
reason.

**Named case → wording.** A layer below `larissa_app` returns
`ExtrusionMode::Cut`, not "Enlèvement de matière". The interface decides how a
case is said, and later in which language. This one now holds for everything
the user reads, and `crates/app/tests/architecture.rs` no longer counts lines
per file: it refuses outright any string literal below `larissa_app` that reads as
something said to a reader — an accent, two words side by side, or a single
capitalised word. A sentence aimed at whoever reads the crash rather than at
whoever uses the software is exempt where it sits: `#[error(…)]`, `expect`,
`panic!`, an assertion. An accent fails even there.

The rule stops at `#[cfg(test)]`, and deliberately so: a sentence in a test
reaches no user. What a test says is read by a developer, and that is the other
rule's business — `crates/app/tests/language.rs` refuses any string literal
written in French below `larissa_app`, in a test as much as anywhere else, since
nothing down there ever speaks to a user. It reads a sentence as French by its
grammar: an accent, an article, a numeral, a negation. A lone French noun still
gets through, and review is what catches that one. Inside `larissa_app` the French
is the interface itself, so the rule stops at the crate boundary.

## What is deliberately not its own context

- **A mode** (sketching, assembly) is a variant of `Screen`, not a context of
  its own — until it carries real rules, at which point it earns a crate.
- **The solver** is a domain service inside the drawing, not a context. It has
  no vocabulary of its own that the sketch does not already have.
- **Undo and redo** are not a context. They are `rebuild` at another index.
  Giving them their own machinery is how they start disagreeing with a replay.

## Order of the moves

1. **`larissa_prefs` out of `cao_core`.** *Done, #26.* A move of whole files, no
   logic touched — `storage.rs` excepted, which was cut three ways first — and
   the architecture test gained an edge.
2. **`cao_core` renamed `cao_part`.** *Done, #28* — and `larissa_part` since
   #1147. Mechanical: seven files moved with `git mv`, no public type renamed,
   no ratchet figure changed.
3. **Wording up into `larissa_app`.** Each file moved lowers a figure in the
   architecture test. Unblocks i18n without building it.
4. **A port for the disk, and the clock read above it.** The filesystem is a
   behaviour and earns a trait; the hour is a reading and is passed down as a
   value — #41 settled that, and no `trait Clock` was built. Removes the last
   entries from the other ratchet, and lets the persistence tests stop writing
   to a temporary directory.
5. **The drawing rules out of `viewport.rs` into `larissa_sketch`.** The largest
   piece, and the reason for the four before it: it needs somewhere correct to
   land.
