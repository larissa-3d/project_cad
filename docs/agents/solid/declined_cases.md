# The exact kernel: what it declines, and what it tells apart first

Read this page when a step is a broken step: the reasons the kernel declines (`Declined`), how a panic is caught at `Body`, faces at a slant that never touch, and the revolution of a profile with an ellipse; or when a STEP file is declined for a form it writes: the forms that stay declined, each with its reason.

It holds three items of "What the kernel can do, and what is left": decline with a reason, tell faces at a slant from faces that cross, and refuse a revolution with an ellipse; then the forms of a STEP file the reader declines on purpose.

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
  (`Declined::Undrawn`), as is one that no way draws right and one cut of which
  still folds once the count of triangles looked at for the folds that stay runs
  out, as between two walls a hair apart whose grids are not lined up (#1335,
  [`triangles.md`](triangles.md)), and so is one read from a STEP file whose
  volume, or what one of its faces counts for in it, is not the one it is drawn
  at (`Declined::Unverified`, #1209). The face counter and the pieces' counter only
  go up, so a number is never given twice.
- **decline a step on a body with a free form**, a B-spline face or edge
  (`Declined::FreeForm`, #1406), before anything is read of it:
  [`free_forms.md`](free_forms.md). A nearest place on one, or an edge lying on
  one, that the search cannot prove is `Declined::Unproven` (#1415), which is
  not a word on the shape but on the search.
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

## What a STEP file is declined for on purpose

Each form is declined by the shell, the face, the edge or the curve that writes
it, and held in `solid/tests/a_step_face_parted_on_its_plane_and_a_curve_trimmed_twice_read_exact.rs`
or, on the surfaces a curve sweeps, in
`solid/tests/a_step_surface_swept_from_a_trimmed_curve_reads_exact_or_is_declined_by_its_face.rs`
(#1210), in `solid/tests/a_part_other_cad_programs_wrote_reads_from_step.rs`
where #1198 decided it, or in
`solid/tests/a_step_solid_with_no_face_is_refused_read_or_written.rs` (#1329).

- **A solid one of whose closed shells lists no face** (`Unread::EmptyShell`),
  its outer one or a void's: declined by the shell, before any face of the solid
  is read, and the whole file with it. Larissa writes none: a part one body of
  which is empty is not written (`Unwritten::Empty`).
- **A curve that is no line or circle, drawn in one plane between two of its
  faces**, is read where the two faces are one once the shell is tidied:
  whatever it does between its ends, no edge of the solid runs along it. It is
  laid along the line between its two ends, which must then be gone. Declined
  by the curve: one closed on a single vertex, which leaves no line, one
  between two faces facing opposite ways, which bound no solid along one edge,
  and one whose edge is still there after the tidying, since that line is not
  the file's curve.
- **An offset of an elliptic wall**: the surface at one distance from an
  ellipse raised is no ellipse raised, and the kernel holds no such surface.
- **A trimmed curve nested deeper than a program nests one**, or trimming
  itself round in a loop, and one trimming a curve on surfaces, which may carry
  a trimmed curve in turn.
- **A surface swept from a trimmed curve of a trimmed curve, an outer trim of
  which is a parameter alone**, at either end: one reading of ISO 10303-42
  counts that parameter from the first trim of the curve trimmed, another along
  the curve underneath, and the two may keep two stretches and draw two solids.
  Nothing on a swept surface says which was meant. It is read where the
  outermost trims carry points: alone, whatever the trims further in say; or
  beside parameters that land on them counted from the first trims, each first
  trim they are counted from landing on its own point where it carries both.
- **An edge along a trimmed curve whose two trims do not land on its vertices
  counted one same way**, both from the first trims or both along the curve
  underneath. Where they do, by either counting, it is read: the trims are only
  checked there, and the curve underneath is one whichever was meant.
- **A polyline that is bent or turns back on itself**: it is several edges'
  curves, and no one curve. One whose points stand in line, in order, is a
  straight edge. They are held to it within the uncertainty the file declares,
  or the kernel's own tolerance where that is the larger, and not within the
  many times that a fitted curve is allowed: they are the file's own points.
- **A whole line turned about an axis square to it, or a stretch of one whose
  middle falls on the axis**: it covers its plane twice, once facing each way,
  and ISO 10303-42 asks for a surface of revolution that does not cross itself.
- **A cone turned from a line, whose face's corners all stand at its apex**:
  nothing in the face says which of the two nappes it lies on, unless it is
  turned from a stretch whose middle is clear of the axis. A corner stands at
  the apex where it rises from it, along the axis, by no more than the
  uncertainty the file declares, or than the kernel's own tolerance where that
  is the larger: a cone that rises by no more than that in all has no corner
  clear of its apex, however wide it is. Being placed on a nappe, by a corner or
  by that middle, is not being read: a face bounded by its apex alone is closed
  by nothing, and its solid is then declined as left open
  (`Declined::Unverified`).
- **A trimmed circle reaching across the axis it is turned about, its middle on
  that axis and no corner of its face off it**: only that middle would say which
  of the two lobes the face lies on, and there its side is a rounding. A corner
  clear of the axis settles the lobe, whatever the middle does, and with none a
  middle clear of it does. A corner here, and a middle on these three surfaces,
  is on the axis where it stands off it by no more than the uncertainty the file
  declares, or than the kernel's own tolerance where that is the larger.
- **Trims that disagree**, a point and a parameter apart from each other: the
  file says two things, and OpenCascade's way, to follow the one it calls
  master, is kept for the day a real file needs it. A surface is declined by the
  trimmed curve that says them, where that is either trim of the outermost or
  the first trim of one further in that the outermost parameters are counted
  from. An edge is declined by its own number, where an outermost point does not
  land on its vertex, or the outermost parameters do not by either counting. A
  disagreement is not looked at where nothing rests on it: at a first trim
  further in that no parameter is counted from; at any first trim further in
  under an edge whose parameters land on its vertices counted along the curve
  underneath; at the second trim of a curve further in, which nothing is ever
  counted from; and under an edge along any curve but a line, a circle or an
  ellipse, on which no parameter is placed.
- **A first trim that is none**, on a trimmed curve further in: one naming an
  instance the file does not hold, or one that is no point, one left empty, or a
  parameter with no value. It is declined for that, by the instance at fault,
  though nothing is counted from it. The second trim of such a curve is not
  read at all, broken or not.
- **A ball, a cylinder or a cone off its circles that a cut crosses along no
  circle**: a cross hole, a slant plane, a bore beside the axis. Off its circles
  alone it is laid back onto them (#1330), but the edge of the cut is the
  kernel's own, computed on the surfaces as the file writes them, and would lie
  on the one laid back no more. The wall stays as written: some such parts open
  all the same, the others are declined as undrawn or unsupported (#1355).
- **A face written facing into its solid** (`Unread::FaceInsideOut`), which is
  not turned round: no real file was found that needs it either. A flat, a wall
  or a cone is told by its own loops, any other face by the matter missing
  behind most of the places of it that can be trusted, at most five of them;
  evenly divided, they leave it untold. A part of a ball or of a ring turned
  over is the other part of that ball or ring. Where another face of the part is
  on the same one, the two lie on top of each other and the file is refused, by
  either of them. Two balls or rings the file writes further apart than
  rounding, their centres computed apart by about 1e-11 mm or more on a small
  part, are taken for two: the file may then open crossing itself, the price of
  telling the two sides of a thin sheet apart. Where no other face is on it, as
  on the nose of a hole or a bead, and the faces round it agree, the file
  describes another solid, which opens. Nor is a face of a sheet thinner than
  twenty times the kernel's tolerance, which is a billionth of how far the part
  reaches, or one narrower than that tolerance, wherever its loops do not tell
  it: it is not told whichever way it faces. The loops themselves do not tell a
  face whose area is no more than rounding takes off it so far from the origin,
  nor an elliptic wall whose area is no more than that times the ratio of its
  two half axes. None is refused for being untold, but a body enclosing no
  matter is, by its first face, whatever its faces were told (#1346, #1350).

Two forms are read by a rule of this project's rather than declined. A whole
circle crossing its axis, which ISO 10303-42 forbids, is read on the lobe its
face faces out of. A vertex on two different conics is left where the file puts
it, the kernel having no cheap crossing of two conics to lay it back onto: the
slack of the body holds it (#1290).
