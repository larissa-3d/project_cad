# Code map

The other pages of `docs/` tell what the software does. This one says where it
is written. It serves whoever arrives on the project and looks for a way in —
human or agent.

It answers "where is this already written". For "where does a new file go" —
which folder, what it may import, what size it does not exceed — that is
[`code-layout.md`](code-layout.md), and the architecture test checks it.

For what the interface is to look like — the redesign of November 2026, its
specs by screen, its screenshots, its design tokens and its icons — that is
[`redesign/`](redesign/README.md). The decisions that overrule it are in the
body of #722.

## The six crates

```
larissa_app  ──►  larissa_part  ──►  larissa_sketch
   │                 └────────────►  larissa_solid
   ├──────────────►  larissa_prefs
   └──────────────►  larissa_render
```

| Crate | Role | Depends on |
| --- | --- | --- |
| `larissa_sketch` | sketch model, constraints, solver | `glam`, `serde` |
| `larissa_solid` | the matter as a `Body`: extrusion, booleans, and the exact kernel it is made of | `glam`, `serde` |
| `larissa_render` | GPU rendering of the viewport | `wgpu`, `glam`, `bytemuck` |
| `larissa_part` | document, history, persistence of a part | both domains |
| `larissa_prefs` | theme, shortcuts, toolbar, profiles, recents | `serde`, `chrono` |
| `larissa_migrate` | the chain that brings an older file to the current version | `serde_json` |
| `larissa_app` | desktop shell, routing between modes | everything |

An arrow to the left is forbidden: `larissa_sketch` will never know `larissa_part`,
`larissa_render` will never know `larissa_app`.

No length is written down here: a figure in prose is exact at the commit that
writes it and false at the next. The only lengths that carry a rule — the files
over the budget of 400 lines — are held by `crates/app/tests/architecture.rs`,
which fails when they move.

**The real domains are `larissa_sketch` and `larissa_solid`** — they are the two that
depend on nothing. `larissa_part` depends on both and orchestrates sketch, solid,
history and persistence: it is the **application** layer. A geometry rule goes
in one of the two domains, never there.

## The pages by crate

Each crate has a page in the tree [`agents/`](agents/README.md), and the rows of its map are cut there by
subject. Pick the page the work touches; do not read a crate whole.

- [`agents/sketch/README.md`](agents/sketch/README.md): the crate page of `larissa_sketch`, with its subjects.
  - [`agents/sketch/code_map.md`](agents/sketch/code_map.md): read it when the work touches a point, a rule, the solver, the work plane, a dimension or what a tool remembers between two clicks.
  - [`agents/sketch/code_map_curves_and_cuts.md`](agents/sketch/code_map_curves_and_cuts.md): read it when the work touches a circle, an arc or an ellipse, a trim or a cut, or where two curves cross.
- [`agents/solid/README.md`](agents/solid/README.md): the crate page of `larissa_solid`, with its subjects.
  - [`agents/solid/code_map.md`](agents/solid/code_map.md): read it when the work touches `Body`, the exact kernel, a section, a revolution, a join or a cut, or the numbers of faces and edges.
  - [`agents/solid/code_map_blends.md`](agents/solid/code_map_blends.md): read it when the work touches a chamfer or a fillet on a single edge.
  - [`agents/solid/code_map_blends_several_edges.md`](agents/solid/code_map_blends_several_edges.md): read it when the work touches a chamfer or a fillet on several edges in one step: begin here, then go on to the second half.
  - [`agents/solid/code_map_blends_several_edges_continued.md`](agents/solid/code_map_blends_several_edges_continued.md): read it when the work touches a chamfer or a fillet on several edges in one step: this page goes on from the first half.
  - [`agents/solid/code_map_spheres_and_tori.md`](agents/solid/code_map_spheres_and_tori.md): read it when the work touches a sphere, a torus, a round face or its triangles, or a distance between two elements of an exact body.
  - [`agents/solid/code_map_surface_meets.md`](agents/solid/code_map_surface_meets.md): read it when the work touches two walls at an angle, a cone pair, a conic or a plane a hair from an edge.
  - [`agents/solid/code_map_files.md`](agents/solid/code_map_files.md): read it when the work touches an STL or a STEP file, written or read.
- [`agents/part/README.md`](agents/part/README.md): the crate page of `larissa_part`, with its subjects.
  - [`agents/part/code_map.md`](agents/part/code_map.md): read it when the work touches the history, an operation on a part, or the way a part is replayed.
  - [`agents/part/code_map_document_and_library.md`](agents/part/code_map_document_and_library.md): read it when the work touches the document, a variable or a formula, a kept section, the library or a file port.
- [`agents/prefs/README.md`](agents/prefs/README.md): the crate page of `larissa_prefs`, with its subjects.
  - [`agents/prefs/code_map.md`](agents/prefs/code_map.md): read it when the work touches the recent parts, the settings, a profile, the shortcuts or the toolbar tree.
- [`agents/render/README.md`](agents/render/README.md): the crate page of `larissa_render`, with its subjects.
  - [`agents/render/code_map.md`](agents/render/code_map.md): read it when the work touches a render pass, the orientation cube, the grid or the axes.
- [`agents/app/README.md`](agents/app/README.md): the crate page of `larissa_app`, with its subjects.
  - [`agents/app/code_map.md`](agents/app/code_map.md): read it when the work touches the frame loop, the routing between modes, a presenter, a panel or an export.
  - [`agents/app/code_map_canvas.md`](agents/app/code_map_canvas.md): read it when the work touches a gesture on the canvas, what the canvas draws, or the values typed beside the cursor.
  - [`agents/app/code_map_canvas_tools.md`](agents/app/code_map_canvas_tools.md): read it when the work touches what a tool shows or does at a click on the canvas.
  - [`agents/app/code_map_panels_and_primitives.md`](agents/app/code_map_panels_and_primitives.md): read it when the work touches a panel, a chip, a number field, a row of the tree or any primitive of `ui/`.
  - [`agents/app/code_map_part_tree_and_blends.md`](agents/app/code_map_part_tree_and_blends.md): read it when the work touches the edge panel, a blend step reopened, the tree of a part or its history.
  - [`agents/app/code_map_home_and_toolbar.md`](agents/app/code_map_home_and_toolbar.md): read it when the work touches the toolbar, the view bar, the recent parts on the home screen or the alerts of a part.
  - [`agents/app/code_map_wording.md`](agents/app/code_map_wording.md): read it when the work touches a sentence of the interface, a key of the language file or a glyph.
- `larissa_migrate` has no map page: read [`agents/migrate/README.md`](agents/migrate/README.md).

## The invariants

**The numbers.** The core computes in `f64`, the camera and the rendering in
`f32`, and the conversion happens at each crossing of the boundary. The
reasoning is in [`ARCHITECTURE.md`](ARCHITECTURE.md), in one copy.

**The geometry is never the truth in the file.** A `.lpart` holds its
metadata and its history of operations; the geometry beside them is a cache
that names the design it was rebuilt from, and is dropped for a replay as soon
as it stops answering to it. The geometry is rebuilt by `PartState::rebuild`,
which replays the operations — that is what makes undo, redo and going back to
a step one and the same operation. There is **one single** place where geometry
is produced: `PartState::apply`. A copy that could be read without saying what
it came from would end up diverging.

**One mode = one variant of `Screen`.** A new mode adds a variant to
`enum Screen` and its own module in `screens/`, never a branch grafted onto an
existing module.

**`larissa_part` depends on no UI crate.** That is the condition for a future
tablet or web front-end to reuse it as it is.

**`larissa_app` is to stay a thin shell.** That is an aim, not an observation: it is
the largest crate in the repository, and `viewport.rs` alone holds the camera,
the hit test, the keyboard, the gestures and the drawing of the annotations. As
soon as a mode carries non-trivial business logic, it becomes its own crate.

## What has no net

These places carry no test of their own. **Carrying none is not the same as
being unreachable**: since #377 the application is driven with no window at all
— `crates/app/tests/driver/` opens `CaoApp` through `egui_kittest`, clicks a
tool by the label the user reads, draws in the canvas by coordinate, and reads
the answer back out of the accessibility tree, with no GPU and in a fifth of a
second. `crates/app/tests/drawing.rs` is what it looks like. A file leaves the
list below by earning a test of its own, not by being walked through from above
— but nothing here is out of reach any more.

**That last sentence was put as a question, and answered in #387.** Counting a
driver run as a net was weighed and refused: no text proves which files a run
touched, so the link would be asserted by hand, and a ratchet asserted by hand
drifts. Splitting the list in two — no net at all against reached only from
above — was refused at the same price: a second list to keep, a second constant
in `crates/app/tests/architecture.rs`, and a rule with two tiers is one people
misremember. The list is not a coverage report and was never meant to be one:
it says a change here is caught by nothing **local**, and that stays true of
`start_menu.rs` with the driver merged. A driver test notices that the part
list lost a name; it does not notice that the recents came back in the wrong
order.

The way off the list is open, and it is the only one. A test beside the module
it covers, in its own file as #362 asks, reaches the dev-dependencies like any
other test in the crate — so a screen that wants a net can have one where it
lives.

- `crates/sketch/src/solver.rs` — the algorithmic heart, most of whose history
  is made of successive fixes (`git log -- crates/sketch/src/solver.rs`);
- the canvas and the modes drawn on it — gesture dispatch, pixel ↔ world
  conversion, and pushing the result to egui and the GPU. The drawing rules
  they call into — hit test, magnetism, dimensioning — moved to `larissa_sketch`,
  where each is tested without opening a window; what is left is glue. The
  toolbar came out of this list when it was split into a presenter and a view,
  which is the move each of these is waiting for. Since #386 the canvas has
  made it: `state.rs` holds what it knows between frames and `view.rs` the
  frame loop, and the rule saying who a gesture is for — the cube, picking an
  area, or the tool in hand — is read by four tests with no window. What is
  left in `view.rs` is the loop itself.
  `crates/app/src/screens/viewport/cube_labels.rs` came out of it already:
  fitting a face's label to its own projected shape is pure geometry, once the
  projecting and the measuring are done, and that part is tested without a
  window.
  What a painter under `render/` pushes is a `Vec<larissa_render::Vertex>`, two
  vertices to a straight step, and those steps read back onto the sketch's
  plane say what was drawn with no window and no GPU. `arc.rs` was the first to
  earn a test that way; since #385 so have `grid.rs`, `marks.rs`, `preview.rs`,
  `planes.rs`, `extrusion.rs`, `drawing.rs` and `overlays.rs` — the last of
  which draws with `egui` rather than pushing vertices, and is read by asking
  `egui` for one pass with no window and looking at the shapes it hands back.
  `circle.rs`, `copy_panel.rs`, `curves.rs`, `dimensions.rs`, `live_fields.rs` and
  `symmetric_line.rs` still carry none and go the same way whenever someone
  writes them. `render.rs`, which now does nothing but gather the frame, left
  this list the same way: three tests read a built `SceneFrame` back, and one
  of them is the rule that no grid is drawn while the view is still swinging
  onto a plane. `sketch.rs` left it for the same reason: `Tool` now answers
  whether pointing it at something lights the whole of it, and that answer is
  asserted.
  - `crates/app/src/screens/viewport/view.rs`;
  - `crates/app/src/screens/viewport/navigation.rs`, which came out of it and
    carries the same glue: a gesture read off `egui` and handed to the camera;
  - `crates/app/src/screens/viewport/input/mod.rs`;
  - `crates/app/src/screens/viewport/input/resizing.rs`;
  - `crates/app/src/screens/viewport/input/symmetric_line.rs`;
  - `crates/app/src/screens/settings/appearance.rs`;
  - `crates/app/src/screens/settings/header.rs`;
  - `crates/app/src/screens/settings/mod.rs`;
  - `crates/app/src/screens/settings/navigation.rs`;
  - `crates/app/src/screens/settings/profiles.rs`;
  - `crates/app/src/screens/settings/shortcuts.rs`;
  - `crates/app/src/screens/settings/sketching.rs`;
  - `crates/app/src/screens/settings/toolbar/mod.rs`;
  - `crates/app/src/screens/settings/toolbar/view.rs`;
  - `crates/app/src/screens/settings/viewport.rs`;
  - `crates/app/src/screens/extrusion/view.rs`;
  - `crates/app/src/screens/annotations.rs`;
  - `crates/app/src/screens/start_menu.rs`;
  - `crates/app/src/screens/mod.rs`.

**This list is the only copy.** The skills that warn about these places name
this section rather than restating it, and `crates/app/tests/architecture.rs`
holds it against the code: the day one of them grows a `#[test]`, the test
fails and the line comes out. Keeping the same sentence in four places is how
the previous version of it went on claiming the whole of `crates/app/` was
uncovered, for a day after it had stopped being true.

The rest of `crates/app/src/` is covered: the French the interface says is
held word by word in `wording/`, and `adapters/`, `autosave.rs` and `crash.rs`
carry their own tests — `adapters/clock.rs` apart, which asks the machine which
zone it is set to and could assert nothing but the machine's own answer handed
back to it. What that zone then does to an hour is held in `lang/`, against a
zone the test names itself. The files in `crates/app/tests/` are about the
repository rather than the interface — `architecture.rs` its shape,
`gate.rs` the agreement between `scripts/verify.sh` and
`.github/workflows/ci.yml`, `language.rs` that nothing a developer reads is
written in French, `language_keys.rs` that a key and an entry name each other,
and `glyphs.rs` that every mark shown is one the fonts can draw.

Working in them means first writing a test that characterises what is there —
the `rust-tdd` skill says how. The linear algebra the solver rests on is the
exception: `independence.rs` is covered, so a claim about how much of a drawing
is held down can be checked without opening a window.

Elsewhere the repository is tested, and each test lives in the file it covers.
`cargo test --workspace` gives the count of the day.

## Checking

```sh
scripts/verify.sh            # fmt --check, clippy -D warnings — what a push runs
cargo test --workspace       # the whole suite, minutes — what the CI runs
cargo test -p larissa_sketch # one crate alone, while iterating
cargo run -p larissa_app     # launch the application
```
