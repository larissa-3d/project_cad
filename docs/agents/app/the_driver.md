# The application driver, and what it does not say

`crates/app/tests/driver/mod.rs` drives `CaoApp` with no window and no GPU,
through `egui_kittest`: the gestures of the user written as functions, and what
the interface says read back from the accessibility tree. Its own `//!` says
what it is; this page says what to know before writing a test against it. It
was written from the tests of #175 (2026-09-24) and the sessions that followed.

For the real window, which stays necessary for layout and feel, see
[`real_window.md`](real_window.md).

## What the tree holds, and what it does not

- **A displayed message is not in `on_screen`.** `on_screen` reads the *label*
  of the nodes. A text drawn by `ui.label` or `colored_label` is carried by a
  node of role `Label` whose text is its **value**. Read it with
  `query_all_by_role(Role::Label)` and `.value()`, which `driver::says` does.
- **`get_all_by_role` panics when nothing matches.** To count zero fields, use
  `query_all_by_role`.
- **A word carried by several nodes** (the "Variables" button of the ribbon, a
  heading of the Part panel, the title of a panel): `click_the_button` filters
  on `Role::Button`.
- **A panel that is closed is not on screen**, which reads exactly like a
  behaviour that did not happen. An open side panel, in turn, covers the place
  where the tests click to draw: close it before drawing.

## The width of the screen moves the coordinates

- **At 1280 px wide, the end of the sketch ribbon is off screen**: a click on
  "Réseau circulaire" does nothing, with no error. `driver::open_on(test,
  (1920.0, 800.0))` brings it on screen, but **the canvas widens by as much and
  its centre moves by half of it**: every coordinate measured for 1280 px (the
  constants of `driver/mod.rs`, such as `ON_THE_YZ_PLANE`) takes **+320 px in
  x**.
- Reaches in the application are counted in **physical pixels**
  (`PICK_PIXELS` is 18 in `screens/viewport/state.rs`), so the distances of a
  **To try it** written in pixels are halved on a Retina screen: 18 is 9
  points.
- The canvas's height is the drawing's scale, since the view frames by height:
  when the chrome grows, a fixture a few pixels from what it takes takes
  something else. The driver holds the canvas, not the window; a change that
  makes the chrome grow brings down the test of a minimal canvas, and says so
  to the human (decided on #725, 2026-11-07).
- The floating pill of a sketch (`ui/pill.rs`, `floating_pill`) swallows the
  clicks under it, so fixtures aiming at the top of the drawing had to move
  down (#727, 2026-11-08).
- Tests click in the **coordinates of the drawing** through the camera, not in
  pixels of the window (#752, 2026-11-08).

## Where the driver stops

The driver takes no picture of the frame (#258). A capture taken some other
way is cropped, as [`docs/render.md`](../../render.md) says. A feature it
cannot see, such as an interaction list living in `crates/app/`, is found by
the real window: on 2026-09-13 the modal length and angle of the "symmetrical
line" tool never showed, because the tool state was not in the list that
triggers `paint_live_input`. A list living in `crates/app/`, which had no net
then, was out of reach of the 177 tests of the day.
