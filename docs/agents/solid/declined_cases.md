# The exact kernel: what it declines, and what it tells apart first

Read this page when a step is a broken step: the reasons the kernel declines (`Declined`), how a panic is caught at `Body`, faces at a slant that never touch, and the revolution of a profile with an ellipse.

It holds three items of "What the kernel can do, and what is left": decline with a reason, tell faces at a slant from faces that cross, and refuse a revolution with an ellipse.

What is left to other pages: What is not yet done is on [`what_is_left.md`](what_is_left.md); the turn itself is on [`turning.md`](turning.md).

Back to the [`larissa_solid` index](README.md).

## What it can do

- **decline**, with a reason (`Declined`), and never hand back a solid it could
  not verify. A declined step is a broken step: the part stands as before it,
  the screen says so and the tree marks it, and the step still moves the face
  counter by what its profile would have numbered, so later drawings keep
  their faces. A panic inside the kernel is caught at `Body` and is a decline
  too (`Declined::Panicked`), not a lost part, and is kept from the
  application's crash log, since it is no crash. A body is drawn as it is
  built: one with a face the triangles cannot cover is declined too
  (`Declined::Undrawn`), and so is one read from a STEP file whose volume, or
  what one of its faces counts for in it, is not the one it is drawn at
  (`Declined::Unverified`, #1209). The face counter and the pieces' counter only
  go up, so a number is never given twice.
- **tell faces at a slant that never touch from faces that cross**: two
  walls the kernel declines at a skew angle (#577), a cylinder or a cone off
  a cone's axis, are decided apart on the faces themselves before the kernel
  declines (`combine/clear.rs`); a plane
  at a slant to a wall is asked the same first, so that the conic it cuts
  is registered only where two faces may meet along it.
- refuse a revolution of a profile with an **ellipse** (`Declined::Profile`):
  it has no surface an ellipse turns into. An ellipse raised is the exact
  kernel's since #571, an arc turned since #576 — a sphere or a torus — and
  what it declines there is a broken step too. So is a profile of straight
  runs or arcs the reading cannot lay against its axis: pinched at a corner
  on the axis, an arc crossing a run or a level, a corner of the profile
  within the tolerance of a slant or an arc it does not end, or a half
  round between two walls laid square whose two ends the lean leaves on two
  levels, so that no circle is tangent to both walls (5577103202's pulley
  groove drawn square to its sketch, about an axis leaning between some
  3e-6° and 1.5e-5°; #633 laid it at every other lean, and #636 left that
  window, which no lean a hand draws reaches). Until #632 the
  flats, removed since by #579, turned these, and every step after them was the flats' boolean,
  which took minutes past a few steps on the window's thread (5577103202:
  two minutes for the fifth step, twenty-two for the sixth). Refused at once,
  the step says what the exact kernel still lacks.
