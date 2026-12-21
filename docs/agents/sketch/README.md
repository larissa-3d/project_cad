# larissa_sketch

The sketch model, its constraints and the solver, and the rules of drawing:
the tools, snapping, dimensioning, trimming, mirroring and patterning. A domain: it takes nothing but
`glam` and `serde`, and stays flat. It lives in `crates/sketch/`.

Back to the [index](../README.md).

## Subjects

- [`code_map.md`](code_map.md): read it when the work touches a point, a rule, the solver, the work plane, a dimension or what a tool remembers between two clicks.
- [`code_map_curves_and_cuts.md`](code_map_curves_and_cuts.md): read it when the work touches a circle, an arc or an ellipse, a trim or a cut, or where two curves cross.

Read [`sketch.md`](../../sketch.md) when you need how a sketch behaves.
These pages are large: grep for a heading, then read that section only, never the page whole.

## What must not break

Read [`code-map.md`, The invariants](../../code-map.md#the-invariants), and the rules of
`architecture.rs` as [`AGENTS.md`](../../../AGENTS.md) states them.

## Where the nets are missing

Where the nets are missing: [`code-map.md`, What has no net](../../code-map.md#what-has-no-net) lists `crates/sketch/src/solver.rs`.
