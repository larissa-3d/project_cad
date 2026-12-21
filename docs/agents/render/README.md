# larissa_render

The GPU rendering of the viewport with `wgpu`: the matter of the part as a
shaded solid, the grid, the axes, the orientation cube. It depends on no interface library and receives a description
of the frame. It lives in `crates/render/`.

Back to the [index](../README.md).

## Subjects

- [`code_map.md`](code_map.md): read it when the work touches a render pass, the orientation cube, the grid or the axes.

Read [`render.md`](../../render.md) when you need how the frame is drawn, and
[`viewport.md`](../../viewport.md) for what the user sees in it. The
pipelines, the depth buffer and the order the see-through matter is drawn in are
in the documentation of the crate: `cargo doc -p larissa_render --open`, or the
first lines of `crates/render/src/lib.rs`.
These pages are large: grep for a heading, then read that section only, never the page whole.

## What must not break

Read [`code-map.md`, The invariants](../../code-map.md#the-invariants), and the rules of
`architecture.rs` as [`AGENTS.md`](../../../AGENTS.md) states them.

## Where the nets are missing

Where the nets are missing: [`code-map.md`, What has no net](../../code-map.md#what-has-no-net); none of the files of this crate is listed there.
