//! GPU rendering of the 3D viewport: world axes, adaptive grid and the
//! orientation cube. Depends on `wgpu` and `glam` only — no UI framework — so
//! the same renderer can back a future tablet/web front-end.
//!
//! # The pipelines and the depth buffer
//!
//! Since extrusion there is a **depth buffer**, asked of the window by
//! `eframe` (`depth_buffer`) and whose format is decided in `larissa_render`,
//! where the pipelines are built (`SceneRenderer::DEPTH_FORMAT`). The pipelines
//! share the same shader and differ mostly in what they do with that buffer:
//!
//! | Pipeline | Depth |
//! | --- | --- |
//! | `solid` | tests and **writes** |
//! | `world_line` — axes and grid | tests without writing, pulled a hair towards the camera |
//! | `veiled_matter` — the part's see-through faces and its ghosts | tests without writing, pulled a hair towards the camera |
//! | `lit_line` — the edges lit for the user | tests without writing, with no nudge |
//! | `line`, `triangle`, `surface`, `background` | always pass, without writing |
//!
//! A solid is the only geometry with a volume, and therefore the only one whose
//! near faces must hide its far ones: it is the only one that writes. The axes
//! and the grid are **hidden by the part** when it is in front, without which a
//! red trait crossing a block would read as an edge of that block; the nudge
//! they get is explained in `docs/viewport.md`. The pipelines the table lists as
//! always passing go over the top deliberately: a sketch or a dimension buried
//! in a block would be unusable, and the orientation cube must never be hidden
//! by the part.
//!
//! The see-through matter — the ghost of a volume set « transparente », its raw
//! block as `larissa_part`'s `PartDocument::shown` hands it, and the matter in
//! front of a sketch or a section drawn see-through — is matter all the same,
//! and an opaque face in front of it must hide it. It travels in
//! `scene_surfaces` — that is where a frame's translucent triangles are read —
//! and `SceneFrame::scene_veiled_matter` says which range of that list they
//! hold. The renderer draws `scene_surfaces` in three slices, in order: before
//! the range with `surface`, the range with `veiled_matter`, after it with
//! `surface` again. So the areas chosen for an extrusion and the sketch fills,
//! pushed before, and the section's square, pushed after, keep going over
//! everything. The pass takes the grid's nudge towards the camera, so that a
//! ghost's face lying exactly on an opaque face — the block a see-through cut
//! removes, on the walls it leaves — is drawn over that face rather than
//! flickering through it. The range is taken around `push_matter` in
//! `frame_of`: **nothing else may be pushed into `scene_surfaces` between its
//! two ends**, or it would be hidden by the part like the matter.
//!
//! The cube is still drawn last, and it is plain back-face culling that shows
//! only its near faces. Its edges are emitted only for the visible faces,
//! otherwise the ones behind would pierce the solid.

pub mod camera;
pub mod cube;
pub mod geometry;
pub mod grid;
mod matter;
pub mod offscreen;
mod renderer;

pub use camera::{CubeFace, CubeZone, OrbitCamera, ViewTransition};
pub use geometry::{
    AxisStyle, BackgroundShape, Vertex, push_axes, push_background, push_plane_axes,
    push_plane_outline, push_plane_quad, push_smooth_solid, srgb,
};
pub use grid::{GridPlane, GridStyle, adaptive_step, push_grid};
pub use matter::MatterInFront;
pub use offscreen::{Size, draw, draw_under, open};
pub use renderer::{SceneFrame, SceneRenderer, ViewportRect};
