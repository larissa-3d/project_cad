# The exact kernel: free-form surfaces and curves

Read this page when the work touches a B-spline surface or curve: how it is held and refused, how its points, normals and nearest places are found and proven, how an edge is read on a face, how far a face reaches, how a line meets it, how it is drawn, and why no step is taken on a body holding one.

Back to the [`larissa_solid` index](README.md).

## What there is, and what is not there yet

A face may lie on a `Surface::Spline`, an edge run along a `Curve::Spline`
(#1406, the second step of #1266). No step makes either. A face on a patch is
read from a STEP file (#1457) and written to one (#1469); an edge along a
free-form curve is neither (`Unwritten::FreeForm`). A face on one is bounded, and its body
boxed and weighed (#1415); a line meets it, and it is drawn (#1432). What is not
there yet:

- A cylinder, a cone or an elliptic wall a free-form curve bounds is left undrawn
  (`Outline::cut_of`): the curve is not sampled on the grid of the wall, and a
  triangle could reach over more than a step of it. A plane and a patch are drawn
  along the curve.
- An edge standing off its faces by a distance of its own: a STEP file with an
  edge off its patch by more than the tolerance is declined.

## How it is held

- **As it was written.** `WrittenSurface` and `WrittenCurve` are the degrees,
  the poles, the weights and the knots of the file, each knot once with how
  many times it counts. They alone are serialized and compared; everything else
  is made from them when they are read. A clone shares the one copy.
- **In pieces** (`brep/knots.rs`). The spline is cut at its knots into
  polynomials in Bernstein's form, weighted, and told from its first pole
  rather than from the origin. The derivatives are differenced on the poles as
  written and cut afterwards: on a piece a hundred millionth wide, the
  differences of its own poles keep half their figures. A curve is a surface
  that does not run its second way, so that the two share one evaluation and
  one search.
- **Its weights over a power of two**, the one under the largest, so that their
  cubes stay numbers whatever they are all times. What was written is kept as
  it was, and the division changes no bit.
- **Each piece from the poles that weigh on it**, so that a pole of a long
  strip costs what one of a short one does. A degree past 25 is refused before
  anything is cut.
- **Sound, or refused by its name** (`Broken`), in this order: the writing
  does not hold together (`Malformed`), it has no extent (`Empty`), a side is
  a point (`Pointed`), the two ways run along each other somewhere (`Folded`),
  the normal turns by a millionth of a radian or more at a knot line
  (`Creased`), two opposite sides are one (`Closed`). A knot's multiplicity
  tells nothing of a crease: files hold knots of full multiplicity where the
  surface is smooth.

## Read from a STEP file

`step/read/patch.rs` (#1457) reads a `B_SPLINE_SURFACE_WITH_KNOTS`, or a complex
instance of it, with its weights where it has any, for the face that lies on it.

- **What it costs is told first** (`cost`), from its degrees and its count of
  pieces, before a pole is cut: past `MOST` it is `PatchFlaw::Costly`. The bound
  is on the whole of what opening the part takes, not on the holding alone, which
  is the lesser share up to degree five: the volume is summed on each piece
  several times over. Some thousands of cubic pieces are read, or half a dozen of
  degree 25, in ten seconds or so. A strip is held to about a thousand, its long
  edges being cut at each of its knots.
- **One not held** is `Unread::UnheldPatch`, by its face and its `PatchFlaw`. One
  of no area is `Unread::UnheldSurface` by its keyword, and one whose counts do
  not agree `Unread::Malformed`.
- **An edge is held to its patch all along** (`ListedEdge::stands_on`), by the
  same shadow the body reads, at the solid's own tolerance: past it the file is
  declined by that edge, `Unread::EdgeOffItsFaces`. It is not given the thousand
  uncertainties an edge between two analytic surfaces is, which the kernel cuts
  itself. A corner off it is held to what one off a plane is. An edge written as
  anything but a line or a circle is `Unread::Unheld`: no curve of a patch and
  another surface is cut.

## Proven, not sampled

A polynomial in Bernstein's form is an average of its poles. A bound on every
pole is a bound on all of it, and halving it brings the poles to it by the
square of the size. Each rule below rests on that, and what no bound settles is
refused.

- **A fold.** `Su x Sv` times the cube of the weight is a polynomial. It is
  nought nowhere on a part of the patch where all its poles stand on one side
  of a plane; a part where they do not is halved, twelve times each way at
  most, and refused after that. "On one side" is by more than rounding: each
  pole of the normal carries a bound on what it may be off by, and a normal
  that is nought where the patch was meant to stand is never told from one that
  is not. The bound starts from the coordinates as written, each good to a bit
  of its own size however near the first pole it stands (`Pieces::rounding`),
  is divided by the knots as the poles are (`Slack`), and adds the bits lost in
  cutting, multiplying and halving.
- **A crease.** The cross product and the dot product of the two normals along
  a knot line are polynomials of one degree. Where each pole of the first is
  no longer than a millionth of the second's, the turn is under a millionth all
  along; an end of a part where it is not is a place that turns by more. The
  bound each normal carries is counted against it, so a knot line beside a
  piece whose poles are too close to tell a turn that small may be refused
  where it is smooth: a piece a hundred millionth wide, a rational strip
  thinner than about a hundred thousandth of its length, or a feature of a
  tenth of a millimetre hundreds of metres out.
- **The nearest place** (`brep/knots/nearest.rs`). The square of the distance
  less that of the one to beat is a polynomial over a positive one. A box is
  dropped where its poles are above nought, or where its value at the foot
  found, its slope there and its least bend hold it so; otherwise it is halved.
  Newton's method only proposes feet: nothing rests on its finding one. The
  answer is proven to a billionth of a millimetre, and `Declined::Unproven`
  past a count of boxes, the lower the more poles a box has once a piece is past
  degree seven each way (`Pieces::boxes`). Rounding is not counted there: it adds under a
  billionth more for a patch and a point within a metre of each other, and
  grows with the distance. `Surface::distance` and `Surface::parameters` cannot
  decline, and answer with the nearest foot found.
- **A closed patch.** One place of a side away from the opposite side proves
  that the two are not one; without one, the patch is refused. "Away", like the
  length of a side and the width of a patch, is by more than a billionth of a
  millimetre, or than rounding where the patch stands far from the origin
  (`Pieces::hair`): a patch does not know the part it is of. The STEP reader asks
  again at the tolerance of the solid, once its corners tell it
  (`SplineSurface::open_within`).

## An edge on a face: the shadow

A line, an arc or a free-form edge on a free form, and a free-form edge on a
plane, a cylinder, a cone or an elliptic wall, is a
`Trace::Cast` (`brep/trace/cast.rs`): polynomials of the parameters, one after
the other along the edge, each held beside the piece of the edge it is the
shadow of. It is found once (`brep/domain/traced/cast.rs`), and nothing is
searched for when it is read.

- **How it is found.** The edge is cut at its own knots, a line and an arc being
  written as splines are. The foot of its first point is the proven nearest
  place; each next one is stepped to from the last. Where a foot passes a knot
  of the patch the piece is cut there, then each shadow is the polynomial
  through eight feet, and starts to the bit where the last one ended.
- **What it proves on a patch** (`cast/under.rs`). The place of the patch under
  a polynomial shadow is a polynomial too, so the edge less that place is one
  over a positive one, and nowhere longer than its longest pole. A piece is kept
  where that bound is no more than its feet stand off, plus a sliver of the
  tolerance; otherwise it is halved. An edge that leaves the patch between two
  feet is therefore never read as lying on it: a foot further than the tolerance
  is `Unsupported`, and a piece never settled `Unproven`. So is one that takes
  too long: what a cast may take is counted in poles read (`WORK`), not in
  pieces, a piece taking some twenty times longer at degree 25 than at degree 5;
  the boxes of a foot searched for all over the patch count too, as where an
  edge jumps from one sheet of a hairpin to the other.
- **What it does not do.** A conic, or the curve two walls meet along, on a free
  form is `Unsupported`: `cast/strands.rs` writes neither as a polynomial.
- **On a plane or a wall** no polynomial writes the place under the shadow of an
  angle. The edge is measured there at more places than the equation of the
  surface has zeros along it, so that one off the surface is seen off it; how
  far it slides along the surface from its shadow is read at those places alone.
  A sphere or a torus under a free-form edge is `Unsupported`.
- **Distances in the parameters** mean nothing on a patch, so that of a place to
  the border is taken as the point runs with each parameter there
  (`Unrolling::Patch`): exact at the border, to first order beside it.

## How far a face or an edge reaches

`knots/furthest.rs` looks for the furthest place each way, past what the border
of the face reaches. A box of the patch is dropped where its poles go no
further, where it bends too little to climb, or where it stands whole outside
the face; otherwise it is halved. One that climbs one way all over is furthest
on the side it climbs to: within a polynomial piece that is no summit, but at a
knot line the next piece may fall away, a ridge too blunt to be a crease or an
edge turning a corner. That side is then looked at alone, and its end where it
climbs along it, so that a corner of four pieces is looked at too. The answer
is short by no more than a billionth of a millimetre. Past a count of boxes it
is the furthest pole, which is too far and never short.

A listed body has no scale until its reach is known, and what a trimmed patch
reaches is read inside its edges, traced within the scale. So a listing with a
patch is given the scale of its corners and edges first, then that of what it
is found to reach with it (`Body::bare`); a trace at a billionth of a millimetre
hundreds of metres out would be one of roundings.

## A line that meets one

`brep/ray/hits/spline.rs` looks at the patch along the line, where a piece is a
polynomial in the plane, over its weight, and the line one point. The poles bound
the piece. It is dropped where a line of that plane parts them from the point;
its crossing is the only one where every difference of two poles one way turns to
one side of every one the other way, which holds two places apart; otherwise it
is halved. One seen no larger than the tolerance that neither settles is a doubt,
`Hits::Along`, and so is a line whose count of pieces runs out: never a line that
misses. A crossing on a knot line is found from both sides and told once. Each
carries its parameters, so that no place is searched for again, by a search that
could not say it failed. `Rays::clear_from` takes a doubt for a face met where
the line enters its box, so it is never told clearer than it is.

## Its triangles

The face is laid out in the parameters of its patch and refined there as a ring
with holes in its tube is (`outline/spline.rs`), with two changes. The parameters
are read in cells, and the side cut is the longest in cells rather than across
space: a round thirty millimetres long would be cut along its length for ever.
And its longer way lies along the chart, or the sweep cuts a long strip in one
fan.

- **A cell** (`tessellation/bends.rs`) is the box of parameters of greatest area
  the bend allows, `Muu du² + 2 Muv du dv + Mvv dv²` within eight tolerances. The
  bend is bounded by the poles of each part of a piece, as many parts as it has
  poles: read at places, a wave level at all of them would pass for flat. The cell
  is found across space, and no longer one way than it takes to come near that
  area: on a twisted strip every box of one area does as well, down to a thread.
  A cell says where to sample and proves nothing.
- **What a triangle is held to is proven**, however it leans and however unevenly
  the parameters run, from the places of the patch under its corners. Along its
  own normal, the patch less its plane is a polynomial over a positive one, nought
  at the three corners: no more than an eighth of that sum, each `M` bounded by the
  poles of what its box holds of each piece, all over the lightest of them. Each
  knot the patch runs through at two speeds adds its kink. That holds each place of
  the triangle the patch is seen at along the normal. A place it is not seen at is
  left out by the image of a side, bowed past it: the same bound square to that
  side says by how much, and the place is within the hypotenuse of the two. The
  header of `bends.rs` has the argument. Rounding is not counted.
- **A place slid along the patch has not left it** (`bends/cover.rs`). Where the
  pieces run at unlike speeds or the poles weigh unlike, the image of a side bows
  far without leaving the plane, and the bound above would cut for nothing. The
  second one takes a box of parameters a little wider than the triangle, proves by
  its poles that its four sides are seen all round the triangle, and so that the
  box has a place over each of it, then reads how far its poles stand from the
  plane. A triangle neither bound holds is parted in four, twice at most, before
  it is cut. A chord on the boundary may be held so too, within four fifths of the
  tolerance: the triangles along it need the rest.
- **The work is capped**, save for how the pieces bend, found before any cap and
  long at a high degree (#1454). A patch that asks for more than some tens of thousands
  of cells is not drawn, asks nothing of its edges, and leaves the faces beside it
  drawn; one refined into more points than half as many again is given up. An edge
  looked at in more than some tens of thousands of stretches has no sample at all,
  and no face along it is drawn. How each piece bends (`knots/bent.rs`) is found
  once for all the drawings of a patch.
- **What a corner stands off the patch is not charged to the triangle**, or no
  cut would end. A drawing is within the tolerance of the surface, and what the
  body's own corner stands off it more.
- **Its edges** are halved until their chords hold, measured at places of each
  stretch, and each stretch is no longer than a cell and proven near the patch, a
  line too (`sampling/spline.rs`): the triangles inside would
  otherwise all reach its two ends. This comes after the corners standing on a
  line are placed, so that all of them are in order, and it adds to the samples a
  circle has on its grid.
- **A sample on a side of the patch is put on it to the bit**, or three of one
  side are a triangle facing anywhere.

## No step is taken on one

`Body::analytic` (`brep/analytic.rs`) gives an `Analytic` for a body no surface
and no curve of which is a free form, and `Declined::FreeForm` for any other.
The boolean takes two `Analytic`s, so it cannot be asked of another body; a
chamfer and a fillet ask for one before they read anything, since some of their
ways never reach the boolean. A section is the clipped drawing, filled
([`the_body.md`](the_body.md#a-free-form-behind-a-plane)). A union with an empty
body hands the body back as it is. The relation of a free form with any surface
but itself, and its crossings with any curve, are `Unsupported` by their first
arm: the STEP reader and the drawing ask them without the witness.
