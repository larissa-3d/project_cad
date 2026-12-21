# The exact kernel: the conic a plane cuts a wall along

Read this page when the work touches the one curve that holds every conic a plane cuts a cylinder or a cone along (#552, `brep/conic.rs`), or what #552 ends with.

It holds the section "The conic a plane cuts a wall along" and its subsection "What #552 ends with".

What is left to other pages: The curve two walls meet along is on [`the_curve_two_walls_meet.md`](the_curve_two_walls_meet.md).

Back to the [`larissa_solid` index](README.md).

## The conic a plane cuts a wall along

#552, `brep/conic.rs` and `conic/`. One curve holds every conic a plane cuts
a cylinder or a cone along, anchored at a point `A` of it:

    p(τ) = A + T·τ·s(kτ²) + N·τ²·c(kτ²)

`s` and `c` the Stumpff functions, `T` the unit tangent at `A` and `N` the
second derivative there. The curve solves `p''' = −k·p'`: the sign of `k`
tells the ellipse from the hyperbola and the formula runs through the
parabola with no case of its own. A point stands to rounding times its
distance from the anchor along the curve, wherever the centre is: a plane a
hair off parallel to a bore's axis cuts an ellipse whose centre stands a
billion reaches away.

It is built from the wall's ruled form, `P(θ) = F(θ) + l(θ)·d(θ)`, `F` the
foot of the ruling at the wall's angle, `d` its direction, `l` how far along
it the plane stands; a cylinder is the cone whose rulings run along its axis.
Which nappe, which kind and where the vertices stand are read off that form,
and `T`, `N` and `k` at the anchor are closed forms of the section's
quadratic part and the wall's normal there — never of its constant term,
which squares the reach a hair from an apex. The anchor is the own vertex
nearest the origin when it stands within ten thousand reaches of it: one
parameter then holds the whole stretch in the box to rounding. Past that,
the cut is split at its far vertices into arms, each anchored where it
crosses the wall's foot circle; an arm crossing it nowhere never meets the
box and is not built.

On its plane a conic is read through the plane's parameters, on its wall in
`(θ, h)` or `(θ, l)`, a graph over the wall's angle — on a cylinder the
wall's angle grows as `√k·τ`. Its point at a grid angle of the wall is the
point of the cut on the ruling at that angle, which is where its triangles
take their samples. It is listed by its fields, and soundness evaluates it
by a formula of its own, apart from the kernel's.

A plane at 45° through where the axes of two walls of one radius meet
square holds one of the two ellipses they meet along, and cuts each wall
along it: the conic is that component of the meet. It is read so where it
is asked — one curve within the other when the conic is cut whole on one
of the meet's walls and the component lies in its plane all round, and,
crossing the conic with the other wall, a curve of that wall and its own
lying on the conic's plane is the conic, along the surface (9501873,
5550232928). It was declined as unsupported before round 6 of #552.

### What #552 ends with

- **Built.** Every section of a cylinder or a cone by a plane at any
  angle: an ellipse, a parabola, a branch of a hyperbola, two rulings
  through a cone's apex, the ruling a plane touches a wall along, the apex
  alone — beside the circles and the rulings the kernel held before. A
  conic whose far vertices stand past ten thousand reaches is built as
  arms, each on its own anchor.
- **Rounded.** A plane of one operand leaning off square to, or along, a
  wall's axis of the other by a lean whose move across the second operand,
  `s·L`, stands under `G`, twenty tolerances, is laid exactly square or
  along, and the kernel builds the circle or the lines it already holds
  (decision 11, `canonical/placed.rs`). It is decided once, for the
  boolean, before decision 1 reads the pair, on a plane against
  a wall's axis only. Tom's decision of 2026-10-10 asked for less than one
  tolerance across the part; `G` was measured and is one constant to move.
- **Warned of.** Past that, up to a sine of a thousandth, some 0.057°, the
  step is built as drawn, the body carries the least lean (`Unstable`,
  `combine/unstable.rs`, step 10 of the boolean), and the application
  says it: the tree marks the step « cas instable », and the step's panel
  names the plane nearly square, or nearly parallel, to the wall's axis,
  with the angle (`extrusion.unstable_square`, `extrusion.unstable_along`).
  It is never refused for it; a decline in the band is a broken step with
  its own reason.
- **Still declined.** Curves that are no conic, before #577 built them —
  two cylinders at a skew angle, a cone against a cylinder or a cone of
  another axis — where their faces may cross; a face bounded by the curve two perpendicular cylinders
  meet along against a face at a slant; a face inside a cylinder's hollow
  against a cylinder at a skew angle to it (see [`what_is_left.md`](what_is_left.md)). Beside those, what the kernel cannot verify it declines as
  unverified or as a tie: about two tilted random parts in a thousand,
  hairs nearly all of them, named in `archive/exact-kernel-failures.md`, "#552:
  conics".
- **Merged short of the bar.** Tom had it merged on 2026-10-12 knowing
  it is not perfect: the tilted draws above one in a thousand, one seed
  broken, a frustum's line of touch read as two arcs, a slower gate. The
  list is in `archive/exact-kernel-failures.md`, "Merged as it stands".
