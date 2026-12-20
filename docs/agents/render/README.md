# larissa_render

The GPU rendering of the viewport with `wgpu`: the grid, the axes, the
orientation cube. It depends on no interface library and receives a description
of the frame. It lives in `crates/render/`.

Back to the [index](../README.md).

## Subjects

The list is still empty: the pages that follow (#1231 for the code map, #1233
for `solid`, #1234 for `sketch`) will fill it.

Until then, read [`render.md`](../../render.md) when you need how the frame is
drawn, [`viewport.md`](../../viewport.md) for what the user sees in it, and
[`code-map.md`](../../code-map.md) to find where a pass lives. These pages are
large: grep for a heading, then read that section only, never the page whole.
