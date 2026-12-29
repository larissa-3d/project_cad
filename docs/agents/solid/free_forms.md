# The exact kernel: free-form surfaces and curves

Read this page when the work touches a B-spline surface or curve: how it is held and refused, how its points, normals and nearest places are found and proven, and why no step is taken on a body holding one.

Back to the [`larissa_solid` index](README.md).

## What there is, and what is not there yet

A face may lie on a `Surface::Spline`, an edge run along a `Curve::Spline`
(#1406, the second step of #1266). Neither is made by any step nor read from any
file yet: the STEP reader still declines a B-spline face. What is not there yet
answers by a refusal rather than a figure: no edge is traced on a free form
(`Declined::Unsupported`), a ray never tells which side of one it stands on,
the volume and the area of a face on one are no number, its face is not drawn,
and a STEP file is not written with one (`Unwritten::Unfitted`).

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
- **Sound, or refused by its name** (`Broken`), in this order: the writing
  does not hold together (`Malformed`), it has no extent (`Empty`), a side is
  a point (`Pointed`), the two ways run along each other somewhere (`Folded`),
  the normal turns by a millionth of a radian or more at a knot line
  (`Creased`), two opposite sides are one (`Closed`). A knot's multiplicity
  tells nothing of a crease: files hold knots of full multiplicity where the
  surface is smooth.

## Proven, not sampled

A polynomial in Bernstein's form is an average of its poles. A bound on every
pole is a bound on all of it, and halving it brings the poles to it by the
square of the size. Each rule below rests on that, and what no bound settles is
refused.

- **A fold.** `Su x Sv` times the cube of the weight is a polynomial. It is
  nought nowhere on a part of the patch where all its poles stand on one side
  of a plane; a part where they do not is halved, twelve times each way at
  most, and refused after that.
- **A crease.** The cross product and the dot product of the two normals along
  a knot line are polynomials of one degree. Where each pole of the first is
  no longer than a millionth of the second's, the turn is under a millionth all
  along; an end of a part where it is not is a place that turns by more.
- **The nearest place** (`brep/knots/nearest.rs`). The square of the distance
  less that of the one to beat is a polynomial over a positive one. A box is
  dropped where its poles are above nought, or where its value at the foot
  found, its slope there and its least bend hold it so; otherwise it is halved.
  Newton's method only proposes feet: nothing rests on its finding one. The
  answer is proven to a billionth of a millimetre, and `Declined::FreeForm`
  past a count of boxes. `Surface::distance` and `Surface::parameters` cannot
  decline, and answer with the nearest foot found.
- **A closed patch.** One place of a side away from the opposite side proves
  that the two are not one; without one, the patch is refused.

## No step is taken on one

`Body::analytic` (`brep/analytic.rs`) gives an `Analytic` for a body no surface
and no curve of which is a free form, and `Declined::FreeForm` for any other.
The boolean takes two `Analytic`s, so it cannot be asked of another body; a
chamfer and a fillet ask for one before they read anything, since some of their
ways never reach the boolean. A section falls back to the clipped drawing. A
union with an empty body hands the body back as it is. The relation of a free
form with any surface but itself, and its crossings with any curve, are
`Unsupported` by their first arm: the STEP reader and the drawing ask them
without the witness.
