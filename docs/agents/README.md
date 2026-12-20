# Where an agent reads

This is the tree an agent walks, in three levels: this index, a page per crate,
a page per subject. Each page is short enough to read at once. Start here, pick
the crate the work touches, read its page, then the subject page it names; do
not open a large page of `docs/` whole when a subject page exists.

## The crates

- [`app`](app/README.md): read it when the work touches the desktop shell, a
  screen, the routing between modes or the egui interface.
- [`migrate`](migrate/README.md): read it when the work touches the chain that
  brings an older file to the current version.
- [`part`](part/README.md): read it when the work touches the document, its
  history or the persistence of a part; this is the application layer.
- [`prefs`](prefs/README.md): read it when the work touches the theme, the
  shortcuts, the toolbar, the profiles, the recent files or `Command`.
- [`render`](render/README.md): read it when the work touches the GPU rendering
  of the viewport: the grid, the axes, the orientation cube.
- [`sketch`](sketch/README.md): read it when the work touches the sketch model,
  its constraints or the solver; a domain that takes only `glam` and `serde`.
- [`solid`](solid/README.md): read it when the work touches the matter as a
  `Body`: extrusion, booleans, the exact kernel; a domain too.

## What applies to every crate

- [`ARCHITECTURE.md`](../ARCHITECTURE.md): before any structural change.
- [`code-layout.md`](../code-layout.md): before creating a file, to know where
  it goes and what it may import.
- [`contexts.md`](../contexts.md): to see where the seams are and where they
  are going.
- [`glossary.md`](../glossary.md): when a word of the project is unclear.
- [`build.md`](../build.md): before a command that takes long to run.
- [`merging.md`](../merging.md): before merging a pull request or a stack.

## Adding a page

A subject page goes in `docs/agents/<crate>/<subject>.md`, and is linked from
the index page of its crate, so that the walk from here reaches it. A page
stays at about four thousand tokens at most; the bound is held by
`crates/app/tests/the_agents_docs_tree.rs`, which also fails on a dead link and
on a page no link leads to.
