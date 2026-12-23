# The exact kernel: the curve two walls meet along

Read this page when the work touches the curve two cylinders meet along, square to each other or at any angle (#577), or an elliptic wall.

It holds the sections "The curve two perpendicular walls meet" and "Two walls at any angle (#577)".

What is left to other pages: A cone against another wall is on [`a_cone_against_another_wall.md`](a_cone_against_another_wall.md); the conic a plane cuts is on [`the_conic_a_plane_cuts.md`](the_conic_a_plane_cuts.md).

Back to the [`larissa_solid` index](README.md).

## The curve two perpendicular walls meet

In a frame whose third axis is the first cylinder's and whose first axis is the
second's, the first is `x² + y² = a²` and the second `(y − d)² + (z − e)² = b²`.
For `y` in `[max(−a, d − b), min(a, d + b)]` the curve is four arcs,

    x = σ₁ √(a² − y²),   z = e + σ₂ √(b² − (y − d)²),

exact to rounding and monotone in `y` — a graph over the angle of either
cylinder. Each end of the interval is where one root vanishes and two arcs
join, or, within `EPS`, both: a singular point where four arcs meet. That gives
the configurations: two loops, one loop, a figure of eight through a node
(internal tangency), two ellipses crossing at two nodes (equal radii, axes
meeting), a single point of contact. Nodes are vertices. The parameter is
`y = m − ℓ cos t`, and each root is factored through `cos(t/2)` and
`sin(t/2)`, which keeps it free of cancellation at the ends.

Either wall may be elliptic (#571). Its section cuts each chord at the
height `y` about a middle moving along the diameter conjugate to the
chords, `x = κy ± α√((w − y)(w + y))`: `w` is how far the wall reaches
along the height — its support — and `κ`, `α` come off its quadratic form
in the pair's frame (`meet/pair.rs`). So everything that hangs on the span
— its ends, the gaps, the configurations, the nodes, the contact, the
parameter and the factored roots — is a circular pair's with `a` and `b`
the two half-widths, and only the point and its derivatives gain the shear
and the scale. Two cylinders keep their own expressions, bit for bit. On
an elliptic wall the curve is seen in the eccentric angle, which turns as
the angle of the circle of its half-width does, from where the wall
reaches furthest along the height. Decision 2's snap moves the second wall
across the first's axis by the gap, as for a cylinder; at a node of both
ends an elliptic wall takes its partner's half-width by its half-axis
nearer the height alone, the hair a drawing of one half-width leaves.
Turned, that half-axis grows by more than the hair, moving the wall
further than the tolerance where it ends, and the rims its operand drew on
it are laid on the grown wall from as far as its half-axes changed: left on
the wall as it was, an ellipse turned 45° reaching a bar's sides at its
axis had rims the grown wall saw as no curve it carries (5585800487). The
curve is then built on the two walls as decision 2 left them, as two
cylinders' is but for a contact, not on a copy of one moved onto the
touch: where no move could
be made — an elliptic bar a hair from a node with both walls of a ring,
held at one by the other — the copy stood a hair off the wall the
corners around the curve are found on, and a rim crossing the bar at a
slant put them further than the tolerance from the curve (5571519047).
Equal half-widths with the axes meeting still give two planar components,
`(x − κ₁y)/α₁ = ±(z − e − κ₂(y − d))/α₂`. A circle on one wall crosses an
elliptic wall square to it where the lines its plane cuts that wall along
cross it; the curve itself crosses a third surface as two cylinders' does.
At any other angle than parallel or square, the same structure holds
with a shear and a scale (#577, the next section).

Still open on square walls with an elliptic one among them, under one
case in a thousand of the crossed draw on fresh seeds: a third surface
through a node, or a hair from one — a bore's end cap through the node
of a figure of eight, a contact on a third wall's extreme ruling — left
unverified or a tie; a very flat elliptic wall at a node of a round one,
the two within a chord's sag of each other far along it, and a round bar
touching an elliptic hole at a point, drawn crossing; a crescent between
two parallel walls a hair apart, each at a node of an elliptic wall,
read backwards by the listing.

## Two walls at any angle (#577)

The curve two walls meet along at any angle is the square pair's, read in
a frame that is no longer square. The height `y` runs along the line
square to both axes, as before; the first wall is still `x² + y² = a²`
across its own axis; the second's section is read across its own axis,
its coordinate across the chords `ζ = z sin φ − x cos φ`, `φ` the angle
between the axes. Each ruling of the first wall, a line of fixed `x` and
`y`, meets the second where that section does, so the span, its ends, the
gaps, the configurations, the nodes, the contact, the parameter and the
factored roots are the square pair's, an elliptic wall's shear and scale
included, and only the map to the world changes:

    z = (ζ + x cos φ) / sin φ.

`ζ` is no length along an axis square to `x` and `y`, so a point off the
curve is read back onto it (`Meet::parameter`) by distances and Newton's
steps taken through that map, in space. Taken in the pair's frame, the
place found stood off the nearest by up to the point's own hair times the
cotangent of `φ`, an arc could end past the tolerance from the corner it
was cut at, and at 15° the step was refused (352000000005562, #707).

Each point is closed form on both walls to rounding. A pair square to
within rounding — the cosine under half `RELATIVE` — keeps the square
pair's own expressions, bit for bit. Nearly parallel, the direction
square to both axes is a difference of nearly equal vectors: plainly
subtracted, axes 1e-5 apart lost five digits of it, which the height
then magnified again, and the meet stood microns off both walls. It is
taken from a cross product whose two products each keep their rounding
by a fused multiply-add (`meet/pair.rs`). Soundness reads an elliptic
pair by its own formula at any angle, with its own compensated product.

The relation reads two cylinders, or a cylinder and an elliptic wall, or
two elliptic walls, at any angle but parallel this way. A pair with an
elliptic wall is read as it stands, never moved onto a touch or a node:
only two cylinders keep the snapped meeting of decision 2, and only when
it reads `Apart` or `Contact` (`relation/cylinders.rs`).
A circle against a wall at a skew angle to its own cylinder crosses it
where the curve its own cylinder meets that wall along crosses its own
plane: the triple read from its most degenerate pair, as the curve
itself reaches that corner.

Three pairs are declined as unsupported, where their faces may meet and
do not stand clear, each giving back a decline `main` gave rather than a
wrong answer. The boolean is then asked again with the pair let through —
two cylinders (#706), or one with an elliptic wall or a cone in it (#720) —
and stays declined only where the body it makes is not drawn whole, closed
and uncrossed (step 11 of [`the_boolean.md`](the_boolean.md)):

- **A sliver past decision 11.** Two walls leaning off parallel by a sine
  under `2·RELATIVE / STRETCH`, 2e-7, whose sections meet in the box
  where their faces may — touching or crossing. Crossing at 1e-5°, the
  corners where caps cut them left a body the kernel could not close
  (134820673287757).
- **Along a stretch.** Two walls in #552's band, their sections one, or
  touching inside or outside, within the tolerance along a hundredth of
  the reach or more where their faces may meet. Square to the first
  wall's axis the second's stands at an offset affine in the height; the
  stretch is solved from that quadratic. It is `2·EPS/s` where the walls
  part fastest — one size, axes crossing — and much longer where the
  second's axis drifts across the line they touch along, the gap growing
  as the square of the height: a bore touching a post inside, leaning
  1e-3°, stays within the tolerance of it over the whole post.
- **Closer than a chord's sag** (`closer_than_a_sag`). Two walls in the
  band such that, at some height across the box where their faces may
  meet, two consecutive steps of one wall's grid both stand within that
  grid's sag of the other wall. Each wall is sampled on its own grid, a
  hair turned from the other's; the sweep orders the near-duplicate
  samples of the two faces differently, and their triangles cross. Built
  by luck at some leans and not at others, they are declined. The grid
  checked is the one `tessellation::divisions_in` gives at a thousandth of
  the reach the boolean reads (`COARSEST_DRAWN`), the coarsest a consumer
  is expected to draw at: the tests' campaigns draw there, the view five
  times finer of the body's own reach. No density makes it exact — a
  coarser grid always has a larger sag: an STL exported at a fixed gap
  coarser than that, a part under a hundred units exported coarse, or a
  part a later step makes wider, samples coarser, and a pair built just
  outside the sag checked may still cross there. It is a stopgap, moved
  by any change to `LEAST` or `MOST` in `sampling/steps.rs`. Two cylinders
  let through, the tessellation lays them on one shared order
  (#706): each wall's heights read along its own axis, their rays shared,
  the line they cross along sampled at its ends with nothing in the wedge
  beside it, the faces either side cut alike, and a third wall meeting
  both on the same rays (`tessellation/contact/leaning.rs`,
  `sampling/crossing.rs`, `sampling/wedge.rs`, `folds/lines.rs`,
  `sampling/meet/twin.rs`). A pair with a cone or an elliptic wall is not
  laid so: let through (#720), each wall keeps its own grid, and the look at
  the drawing alone tells the bodies that hold.
