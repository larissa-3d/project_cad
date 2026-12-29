# Where an agent reads

This is the tree an agent walks, in three levels: this index, a page per crate,
a page per subject. Each page is short enough to read at once. Start here, pick
the crate the work touches, read its page, then the subject page it names; do
not open a large page of `docs/` whole when a subject page exists.

## The crates

- [`app`](app/README.md): read it when the work touches the desktop shell, a
  screen, the routing between modes, the egui interface, the autosave, the
  crash report or the export.
- [`mcp`](mcp/README.md): read it when the work touches what a model asks of a
  part over the Model Context Protocol, or `larissa-3d --mcp`.
- [`migrate`](migrate/README.md): read it when the work touches the chain that
  brings an older file to the current version.
- [`part`](part/README.md): read it when the work touches the document, its
  history or the persistence of a part, or an operation on a part: extrusion,
  blending, cutting, revolution, sections, dimensioning, variables and
  formulas, the library; this is the application layer.
- [`prefs`](prefs/README.md): read it when the work touches the theme, the
  shortcuts, the toolbar, the profiles, the recent files, the settings, the
  place of the window or `Command`.
- [`render`](render/README.md): read it when the work touches the GPU rendering
  of the viewport: the matter of the part, the grid, the axes, the orientation
  cube.
- [`sketch`](sketch/README.md): read it when the work touches the sketch model,
  its constraints, the solver or the drawing tools and their snapping; a domain that takes only `glam` and `serde`.
- [`solid`](solid/README.md): read it when the work touches the matter as a
  `Body`: extrusion, revolution, fillets, sections, booleans, the exact kernel,
  the STEP and STL files; a domain too.

## How to work

- [`procedures/README.md`](procedures/README.md): read it when taking an issue,
  opening a task, writing a test before the code, moving code, reviewing a diff
  or opening a pull request; it indexes the procedures an agent follows, one
  page each, the three levels of model they ask for and how a tool with no
  subagents follows them.

## What applies to every crate

- [`ARCHITECTURE.md`](../ARCHITECTURE.md): before any structural change.
- [`code-layout.md`](../code-layout.md): before creating a file, to know where
  it goes and what it may import.
- [`contexts.md`](../contexts.md): to see where the seams are and where they
  are going.
- [`glossary.md`](../glossary.md): when a word of the project is unclear.
- [`long_commands_and_worktrees.md`](long_commands_and_worktrees.md): before a
  command that takes long to run, when the gate is slow, and before a second
  worktree.
- [`build.md`](../build.md): before building, shipping or releasing.
- [`merging.md`](../merging.md): before merging a pull request or a stack.

## The archive

`docs/archive/` holds histories: what was tried and what failed, day by day
and family by family. Each page opens on a line saying so. It is not part of
this tree and is not read unless a human asks, or to learn why a thing was
tried; a `grep` over `docs/` should skip it.

- [`exact-kernel-journal.md`](../archive/exact-kernel-journal.md): the days of
  the exact kernel's first weeks, what was reached on each.
- [`exact-kernel-failures.md`](../archive/exact-kernel-failures.md): every
  failure the campaigns found in the exact kernel, named, with its cause.

## Adding a page

A subject page goes in `docs/agents/<crate>/<subject>.md`, and is linked from
the index page of its crate, so that the walk from here reaches it. The
size bound of a page, the 500 characters a line may hold, the dead links and
the pages no link leads to are held by
`crates/app/tests/the_agents_docs_tree.rs`.
