# larissa_render — GPU rendering

Where the `wgpu` pipelines, the orientation cube, the geometry of the axes and the grid and the visual check without a window live.
Back to the [crate page](README.md).

| What one is after | File | Way in |
| --- | --- | --- |
| wgpu pipelines, render pass | `render/src/renderer.rs` | `SceneRenderer::prepare`, `paint` |
| Orbit camera, transitions, the ray under a pixel laid along the camera's own axes | `render/src/camera.rs` | `OrbitCamera`, `ViewTransition`, `OrbitCamera::ray` |
| Orientation cube | `render/src/cube.rs` | `push_faces`, `zone_at`, `is_visible` |
| The cube face closest to a direction, the first of a fixed order on a tie | `render/src/camera.rs` | `CubeFace::closest_to` |
| Axes, grid, background, solids lit from a normal at each corner | `render/src/geometry.rs` | `push_axes`, `push_grid`, `push_background`, `push_smooth_solid` |
| Drawing into an image, with no window | `render/src/offscreen.rs` | `open`, `draw`, `draw_under`, `Size` |
| Visual check without a window | `render/examples/offscreen.rs` | `cargo run -p larissa_render --example offscreen -- /tmp` |

What it does: [`render.md`](../../render.md), [`viewport.md`](../../viewport.md).
