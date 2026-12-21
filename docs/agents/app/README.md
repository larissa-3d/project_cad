# larissa_app

The desktop shell: the window, the screens, the routing between modes, the
egui interface, and the autosave, the crash report and the export. It holds no business logic. It lives in `crates/app/`.

Back to the [index](../README.md).

## Subjects

- [`code_map.md`](code_map.md): read it when the work touches the frame loop, the routing between modes, a presenter, a panel or an export.
- [`code_map_canvas.md`](code_map_canvas.md): read it when the work touches a gesture on the canvas, what the canvas draws, or the values typed beside the cursor.
- [`code_map_canvas_tools.md`](code_map_canvas_tools.md): read it when the work touches what a tool shows or does at a click on the canvas.
- [`code_map_panels_and_primitives.md`](code_map_panels_and_primitives.md): read it when the work touches a panel, a chip, a number field, a row of the tree or any primitive of `ui/`.
- [`code_map_part_tree_and_blends.md`](code_map_part_tree_and_blends.md): read it when the work touches the edge panel, a blend step reopened, the tree of a part or its history.
- [`code_map_home_and_toolbar.md`](code_map_home_and_toolbar.md): read it when the work touches the toolbar, the view bar, the recent parts on the home screen or the alerts of a part.
- [`code_map_wording.md`](code_map_wording.md): read it when the work touches a sentence of the interface, a key of the language file or a glyph.
- [`the_driver.md`](the_driver.md): read it before writing a test that drives
  the application with no window, or reading what such a test says; the tree
  of the interface, the width of the screen, the coordinates.
- [`real_window.md`](real_window.md): read it before driving the real window on
  a Mac, to capture it or to try a change in it; the traps of the robot, the
  session and the window that does not come.

Read [`interface.md`](../../interface.md) for the toolbar and the panels, and
[`navigation.md`](../../navigation.md) for the moves of the view.
These pages are large: grep for a heading, then read that section only, never the page whole.

## What must not break

Read [`code-map.md`, The invariants](../../code-map.md#the-invariants), and the rules of
`architecture.rs` as [`AGENTS.md`](../../../AGENTS.md) states them.

## Where the nets are missing

Where the nets are missing: [`code-map.md`, What has no net](../../code-map.md#what-has-no-net) lists the canvas and the screens without a test of their own.
