# larissa_sketch

The sketch model, its constraints and the solver, and the rules of drawing:
the tools, snapping, dimensioning, trimming, mirroring and patterning. A domain: it takes nothing but
`glam` and `serde`, and stays flat. It lives in `crates/sketch/`.

Back to the [index](../README.md).

## Subjects

- [`code_map.md`](code_map.md): read it when the work touches a point, a rule, the solver, the work plane, a dimension or what a tool remembers between two clicks.
- [`code_map_curves_and_cuts.md`](code_map_curves_and_cuts.md): read it when the work touches a circle, an arc or an ellipse, a trim or a cut, or where two curves cross.
- [`design_rules.md`](design_rules.md): read it before writing a rule or a tool
  that names an arc, lays a point on the end of a curve, or pins a point to a
  computed place; the decisions that shape them.
- [`campaigns.md`](campaigns.md): read it to show that a change of the sketch
  breaks nothing: the comparison seed by seed, the campaign of drags, and a
  part replayed.

## Subject pages

One page per subject, each short enough to read at once:

- [`drawing_tools.md`](drawing_tools.md): read it to know how a sketch is drawn, the tools and their gestures, or drawing to a typed value.
- [`dimensioning.md`](dimensioning.md): read it when placing a dimension or measuring without writing a value.
- [`dimension_values_and_scale.md`](dimension_values_and_scale.md): read it when a dimension's value changes, what dimensions draw, or the scale.
- [`circles_and_ellipses.md`](circles_and_ellipses.md): read it when drawing or changing a circle or an ellipse.
- [`constraints.md`](constraints.md): read it when a rule between parts of a drawing, its marks, or the 0°, 90° and 180° rules are in question.
- [`snapping.md`](snapping.md): read it when a cursor or a dragged point lands somewhere surprising.
- [`previews_and_drags.md`](previews_and_drags.md): read it when what shows before a shape is placed, or what happens while a point or a figure is moved, is in question.
- [`what_gives_way_first.md`](what_gives_way_first.md): read it when the solver has to choose between rules that clash.
- [`what_gives_way_cases.md`](what_gives_way_cases.md): read it when a case of that order is in doubt and must be set against the code.
- [`drawing_state_colours.md`](drawing_state_colours.md): read it when the colour of a drawing or whether it counts as settled is in question.
- [`closed_surfaces.md`](closed_surfaces.md): read it when the tint of an area, the walk that finds outlines, a crossing or construction geometry is in question.
- [`mirror_and_patterns.md`](mirror_and_patterns.md): read it when copying a shape across an axis, round a point or in rows.
- [`corner_cuts.md`](corner_cuts.md): read it when a corner is chamfered or filleted.
- [`cuts_in_groups_and_changes.md`](cuts_in_groups_and_changes.md): read it when a chamfer or a fillet is grouped, changed in place or leaned on.
- [`deleting_saving_and_undoing.md`](deleting_saving_and_undoing.md): read it when deleting, reopening, saving, undoing in a sketch, or what is still missing.
- [`soundness_rules.md`](soundness_rules.md): read it to know the rules every area of a random drawing keeps.
- [`soundness_drawings.md`](soundness_drawings.md): read it to know which drawings, values and drags a campaign applies.
- [`soundness_campaigns.md`](soundness_campaigns.md): read it to run a campaign over random drawings, read a finding or see what the first ones found.

Read [`sketch.md`](../../sketch.md) when you need how a sketch behaves.
These pages are large: grep for a heading, then read that section only, never the page whole.

## What must not break

Read [`code-map.md`, The invariants](../../code-map.md#the-invariants), and the rules of
`architecture.rs` as [`AGENTS.md`](../../../AGENTS.md) states them.

## Where the nets are missing

Where the nets are missing: [`code-map.md`, What has no net](../../code-map.md#what-has-no-net) lists `crates/sketch/src/solver.rs`.
