# Decisions that shape the sketch's rules

Four decisions taken on pull requests and issues, which the next rule written
for a tool or the solver is held to. Each says the date and the issue that
taught it. How a sketch behaves for the user is in
[`sketch.md`](../../sketch.md); where the code is, in the
[index of this crate](README.md).

## An arc is a circle that has been cut

Stated on 2026-09-14 on #291 (the Trim tool on an arc, issue #289): the curve
that remains is the circle minus the portion between two points, so **a tool
pointed at an arc answers as it would on the whole circle**. It settled two
questions at once:

- **The tangency of an arc and a line** (`Constraint::ArcTangent`) lays no
  contact point in the drawing, where `Constraint::Tangent` of a circle and a
  line lays one. An issue on that asymmetry was proposed and refused: the
  tangency is read on the carrying circle, the foot of the centre on the line
  is enough, and the tool already behaves right.
- **Cutting an arc in two.** The radius had been laid on each of the two pieces,
  and changing one left the other. It is now read on one piece and the other is
  held at the same distance from the centre (`EqualRadiusArc`), **laid even when
  no radius was typed**: two pieces of one circle stay one circle.

Before writing a rule that names an `ArcId`, ask what the same rule says of the
whole circle, and make the arc answer the same. What truly sets an arc apart from
a circle is what the cut took from it, its sweep: not its radius, not its
position.

## Neither superimposed nor merged

When a gesture would bring a point **exactly onto the end** of a curve — an arc
that lengthens up to the point, or a point laid on the end because the nearest
place lies beyond — the two obvious answers are refused: two superimposed
points (the outline looks closed and is not) and the merge of the two points (a
junction nobody asked for). The answer is to **offset a little**: the arc
lengthens a little beyond the point, the point is laid a little short of the end.
Decided on 2026-10-09 on #554, coded `CLEAR_OF_AN_END` = 5°
(`crates/sketch/src/sketch/settling/point_on_curve.rs`).

For a new tool that lays a point on or against an end (extend, trim,
constraints), propose the offset at once instead of the superposition or the
merge. The rule still holds the point on the whole circle, as above; only where
it lands changes.

## A rule that holds a point to a computed place is written in a local frame

Found on #620 (2026-11-03). A rule "this point is at that computed place",
written as one row per sketch coordinate (`x − F.x`, `y − F.y`), made a
rectangle held only by its right angles come out turned by one or two degrees
once the rule was left untrue (a radius changed with a dimension on the visible
part).

The reason: `solver/orientation.rs` keeps upright only a group whose every
equation is held by `turns_nothing` (`crates/sketch/src/independence.rs`) under
a rigid turn. A coordinate row **not satisfied** changes when the whole group
turns, since the residual vector rotates, so the group reads as not free to turn
and is never turned back. Scalar rows (distances, cross products) do not have
the problem.

So a new rule that pins a point to a place gets its two rows read **along and
across a direction of the shape itself** (there, the first side of the cut, by
the jet), never along the sketch axes. And a fixture built with
`Operation::AddRectangle` has **no rules**: the rectangle tool of the
application lays the right angles as separate steps, so add the four
`Perpendicular` or the test measures nothing.

## A heuristic is judged on all its cases

A choice with no single answer, such as the pivot of a dragged side (#422,
#530), is not corrected one reported case at a time: gather every case as a test
first, then write the rule. The practice, with the rounds it cost, is in
[`rust_tdd.md`](../procedures/rust_tdd.md), *A heuristic rule: gather the cases
first*; the way to compare candidates, in [`campaigns.md`](campaigns.md).
