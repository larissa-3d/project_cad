# GPU rendering (`larissa_render`)

The `larissa_render` crate draws the contents of the viewport with `wgpu`. It
depends on no interface library: it receives a description of the frame and
draws it. That is what will allow reusing it as it is behind a future tablet or
web front-end.

See also: [viewport](viewport.md) · [navigation](navigation.md)

## How the files are split

| File | Role |
| --- | --- |
| `camera.rs` | Orbital camera, cube faces, planes, view animation |
| `geometry.rs` | Building the vertices: axes, adaptive grid, colours |
| `cube.rs` | Geometry of the orientation cube and detection of the clicked face |
| `offscreen.rs` | Opening a device with no window, and drawing a frame into an image |
| `renderer.rs` | wgpu pipelines, buffers, uniforms, draw calls |
| `shaders/scene.wgsl` | The shaders: thick lines, solid faces, background in screen coordinates |

## The contract: `SceneFrame`

The UI layer builds a `SceneFrame` every frame (matrices, vertices, cube
rectangle in physical pixels) and hands it to the renderer. The renderer keeps
no camera or mouse state — a `SceneFrame` is nothing but drawing data; the
camera's own state, `OrbitCamera` in `camera.rs`, is moved by the UI layer.

## The pipelines and the depth buffer

The depth buffer, the table of what each pipeline does with it, the three
slices of the see-through matter and the cube's culling are written where the
code is, in the documentation of the crate (`cargo doc -p larissa_render
--open`, the section *The pipelines and the depth buffer*), which is the first
page of `crates/render/src/lib.rs`.

Solids are lit corner by corner, from the normal beside each corner
(`push_smooth_solid` in `geometry.rs`): a curved face is lit smooth across its
facets, a flat face in one shade. The shade is computed once and baked into
the vertex colour, which saves carrying a normal in the vertex format. The
light follows the camera, so turning the part never leaves it facing an unlit
side.

## The painting order

The scene goes **first**. Everything egui paints over the viewport — the values
of the dimensions, the input fields that go with them, the scale bar, the cube
labels — is added to the same layer, in order, and the scene now fills the
whole area with its background: painted last, it erased them all.

## Thick lines

`wgpu` cannot draw a wide line: the `LineList` topology always gives 1 pixel,
illegible on a high-density screen. Each segment is therefore sent as **one
instance** and unfolded in the vertex shader into a quad of the wanted width,
in screen space.

A trick of the format: the buffer stays a plain run of vertex pairs; it is the
`VertexBufferLayout` that reads it back with a stride of two vertices per
instance. The geometry builders have nothing special to do.

Each segment is clipped in the shader against five planes — the near plane and
the four sides of a box twice as wide as the screen — **in homogeneous
coordinates, before any division by `w`**. That is the delicate point:

- dividing by a negative `w` would send the point to the other side of the
  screen;
- cutting at the near plane "as close as possible" (a minuscule `w`) gives
  screen coordinates of the order of 10⁵, and adding half a line width to them
  then changes nothing at all in `f32`: the line thins out and vanishes in full
  screen. That is exactly the bug we had on the axes, which cross the whole
  scene and therefore pass behind the camera.

Once clipped, the quad is emitted directly in screen coordinates (`w = 1`),
which keeps the thickness exact whatever the length of the line. The depth is
carried by hand: each end of the quad takes that of the end it belongs to, so a
line sinking behind the part disappears gradually rather than going out at
once.

## Colours

Colours are handled **linearly** in the shaders. `geometry::srgb` converts an
sRGB colour (the one a colour picker shows) to linear. If the destination
surface is not sRGB, the fragment shader does the reverse conversion itself —
hence the flag passed in the uniforms.

## Drawing without a window

`offscreen::open` gives a device tied to no window, or nothing where there is no
graphics processor; `draw` runs a `SceneFrame` through the real pipelines into an
image and reads it back. `draw_under` does the same and lets the caller record
more over the scene before it is read: the names on the pictures a model looks
at are painted there by egui, which this crate does not know.

Those pictures are taken from so far, through so narrow an angle, that the part
is seen as good as flat. The usual near and far planes would then leave no
precision between them: `OrbitCamera::view_projection_between` spends it on the
depths the part stands at.

## Checking the rendering without a window

```sh
cargo run -p larissa_render --example offscreen -- /tmp
```

Writes three PNGs (free view, XY plane, cube hover) by running the real GPU
pipeline. Useful for checking a rendering or comparing before and after a
change, without having to open the application.

### Cropping a capture

A capture, whether this example's or one of the real window, is cropped to the
part it is about before anyone looks at it: see `open-a-task`. Neither the
example nor the application driver (`crates/app/tests/driver/`, which takes no
picture at all) has an option for it, so the crop is made on the file. On macOS:

```sh
sips -c <height> <width> --cropOffset <y> <x> in.png --out out.png
```

All in pixels, the offset being where the top-left corner of the part lies from
the top-left corner of the image — `y` first, then `x`. A capture of a Retina
screen has twice as many pixels as the screen has points. Elsewhere, any tool
that cuts a rectangle out of a PNG does the same.

The unit tests (`cargo test -p larissa_render`) cover what an image does not check:
the grid step, the camera angles of each face and the ray cast of the cube.
