# Documentation

What is in `docs/`, and where to look for each kind of answer.

- **`docs/` itself**: what the software does and why a design was chosen, for
  people. [`ARCHITECTURE.md`](ARCHITECTURE.md) is the whole picture,
  [`contexts.md`](contexts.md) says where the seams are,
  [`glossary.md`](glossary.md) holds the words, and the pages by subject say
  what the user sees: [`extrusion.md`](extrusion.md),
  [`history.md`](history.md), [`variables.md`](variables.md),
  [`viewport.md`](viewport.md), [`navigation.md`](navigation.md),
  [`interface.md`](interface.md), [`configuration.md`](configuration.md). How
  to build, ship and release is in [`build.md`](build.md); the rules for
  where a file goes in [`code-layout.md`](code-layout.md); merging in
  [`merging.md`](merging.md). [`sketch.md`](sketch.md) is an index of the pages
  of the sketch under [`agents/sketch/`](agents/sketch/README.md);
  [`soundness.md`](soundness.md) and [`sketch-soundness.md`](sketch-soundness.md)
  are indexes of the rules every solid and every drawing keep, whose pages sit
  under [`agents/solid/`](agents/solid/README.md) and
  [`agents/sketch/`](agents/sketch/README.md); [`exact-kernel.md`](exact-kernel.md)
  is the design of the exact kernel. The designer's package of the interface is in
  [`redesign/`](redesign/README.md), and the design records and the plan of
  two early pieces of work, kept as they were taken, in `superpowers/`.
  [`code-map.md`](code-map.md) is the way in for whoever looks for the file
  that carries a behaviour.
- **[`agents/`](agents/README.md)**: where things are and what must not break,
  for an agent that works on the code. One page per crate, one page per
  subject under it, and the procedures an agent follows. Start at its
  [`README.md`](agents/README.md).
- **`archive/`**: histories, the days of the exact kernel
  ([`journal`](archive/exact-kernel-journal.md)) and every failure its
  campaigns found ([`failures`](archive/exact-kernel-failures.md)). Read only when a
  human asks, or to learn why a thing was tried.
- **rustdoc**: the API, from the `//!` comment at the head of each module and
  the `///` comments on each item. `cargo doc --no-deps --open` builds it; for
  one crate, `cargo doc --no-deps -p larissa_render --open`. A fact about how
  to call a function or what a type holds goes there, not in a page of `docs/`.

## Why each page sits where it does

A page sits where its reader is. These stay at the root of `docs/` because they
say what the software does or why a design was chosen, for people; an agent
reads them too, but it is not their only reader, and the tree an agent walks
sends it to them where it needs them.

| Page | Why it stays here |
| --- | --- |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | The vision, the choices of framework and crates and the file format: why, for people. |
| [`contexts.md`](contexts.md) | Why the seams fall where they do, and what the refactor has left to move. |
| [`glossary.md`](glossary.md) | The words, code and interface side by side; read by everyone. |
| [`history.md`](history.md) | Why a part is its list of operations, and the file format that follows. |
| [`extrusion.md`](extrusion.md) | How a drawn area becomes a volume, as the user does it, and why. |
| [`viewport.md`](viewport.md) | What the user sees in the canvas: the modes, the grid, the cube, the ruler. |
| [`render.md`](render.md) | Mixed: the files of the render crate, the thick lines and the colours, with how to check a rendering without a window. The pipelines and the depth buffer moved to rustdoc, in `crates/render/src/lib.rs`. |
| [`variables.md`](variables.md) | Variables and formulas, as the user types them. |
| [`configuration.md`](configuration.md) | The settings, the profiles, the shortcuts and the toolbar, as the user sets them. |
| [`interface.md`](interface.md) | The toolbar and the panels, as the user sees them. |
| [`navigation.md`](navigation.md) | The gestures that move the view, and how the camera behaves. |
| [`build.md`](build.md) | Mixed: building, the CI, the releases and the licences, for people. What is for an agent alone — waiting for a long command, the slow gate, worktrees — moved to [`agents/long_commands_and_worktrees.md`](agents/long_commands_and_worktrees.md). |
| [`redesign/`](redesign/README.md) | The designer's package, with its screenshots and icons: a reference for what the interface looks like. |
| `superpowers/` | Records of decisions and a plan, kept as they were taken. |
