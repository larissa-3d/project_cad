# Dimensions: what they draw, their values and the scale

Read this page when a dimension's value changes or its drawing looks wrong: what dimensions draw, moving one, its value field, dimensions that follow from the others, the scale, angles, and how the geometry moves when a value is typed.

What is left to other pages: placing a dimension and measuring, in [`dimensioning.md`](dimensioning.md); which rule gives way when values clash, in [`what_gives_way_first.md`](what_gives_way_first.md).

Back to the [sketch index](README.md).

## What dimensions draw

A dimension is not just a number laid beside the drawing: it is **traced**,
with its extension lines, its dimension line and its arrows for a length, an
arrowed arc for an angle, an arrowed radius for a circle. The value is written
on the tracing, in a small rounded cartouche, in the dimension colour of the
profile; a read-only value is written between brackets in its own quieter
colour. The value of a fillet or a chamfer is written the same way.

This is vector drawing produced by the code, not images: a few segments per
dimension, which follow the geometry when it moves and stay crisp at any zoom.
An image would have to be redone for every value and every angle.

An angle read against a sketch axis traces one thing more: a short line out of
the trait's middle, the way the axis runs, as far as the arc. The axis itself is
drawn through the origin, which can be nowhere near that middle — without the
line the arc would open from nothing. A trait whose middle already lies on the
axis gets no such line: the axis runs right through it, and a second line on
top of it says nothing.

A read-only dimension is traced more discreetly, in grey: it reports, it does
not decide.

### Moving a dimension

With the Selection tool, grabbing a dimension shifts it, and the offset is
recorded with it. It is **the whole annotation** that moves — the line, its
arrows and its value together.

The annotation follows the cursor throughout the gesture, while nothing is
recorded before release: without that it would stand still and jump at the end,
and the move would look as though it had done nothing.

Grabbing a dimension means knowing where it is drawn: it stands a fixed number
of **pixels** from what it measures, so looking for it at another scale than
the screen's puts it where it is not — and it becomes impossible to grab.

A length dimension only moves away **perpendicularly** to what it measures: the
part of the move along the trait is discarded. The dimension line therefore
stays parallel to what it measures, with its two extension lines perpendicular
and of equal length. Otherwise it is a pair of arrows askew, which no longer
reads as a measurement. Only the value can still slide along the line, which
lets two dimensions in the same direction stop overlapping.

An angle stays hooked to the corner it measures: pulling it opens its arc
instead of tearing it off. A radius turns around its circle.

## The value field is on the dimension

Once placed, the dimension carries its input field **right beside it**, in the
viewport. It used to be in the title bar, an arm's length from the drawing: the
eye had to leave the measured shape to find the number belonging to it.

The field **takes the keyboard** as soon as the dimension is placed, value
selected: one types the new one and that is all — reaching it with Tab would
mean crossing the whole toolbar first, and without the selection "40" typed
over "60.88" would read 60.8840.

`Entrée` validates, and **that keystroke is consumed on the spot**: the field
has just handed back the keyboard, so without that the same press would also
fire the shortcut bound to it — and finish the sketch.

## Dimensions too many

Placing a dimension whose value already follows from the others adds nothing.
The application detects it and places it **read-only** rather than refusing it:
it shows the measured value, in brackets and in grey, and its field cannot be
edited. A message says so at the moment of placing it.

It is useful: reading a length stays interesting even when fixing it makes no
sense. And since it always shows what the geometry measures, it stays right
when the drawing moves afterwards.

"Already follows" is read from the origin, the values and the rules alone. A
**Fixed** point does not count: it keeps a point where it is while something
else changes, and decides nothing. A width that only a fixed corner holds is
typed like any other, and the corner gives, as
[What gives way first](what_gives_way_first.md#what-gives-way-first) says (#468).

## Dimensions, and the scale

A dimension behaves differently depending on whether it is the first value
the document is given:

- **The first value defines the scale.** Nothing moves: saying that a trait is
  100 mm simply teaches the document how many millimetres a world unit is
  worth. That is what allows drawing by eye and then giving the drawing its
  size afterwards, without deforming it. The grid and the ruler follow, and
  every value read anywhere with them.

  It counts however it is given. Typed while a shape is drawn, it is worth
  what the shape measured on screen when it was typed, and the shape keeps
  that size — see [Drawing to a value](drawing_tools.md#drawing-to-a-value). Typed into the
  first dimension placed with the dimension tool, it is the value that
  dimension is placed with — see
  [One clicks what is measured](dimensioning.md#one-clicks-what-is-measured-then-where-the-dimension-sits).
- **The following ones are constraints.** The geometry moves to respect the
  length asked for. The scale is set once, and then stands.

### Angles

An angle dimension is placed on two traits that touch, and turns the second
around the shared point to the angle asked for, carrying along whatever is
attached to it — the same spirit as a length. With the Angle tool, the second
click can also land on **an axis of the sketch**: the angle is then measured
against that fixed direction. That is no longer required to freeze a drawing —
the orientation is implicit — but it is what serves to lay a shape at a wanted
angle.

The way the corner opens is kept: asking for 30° on a corner turning one way
does not flip it. An angle can never define the scale of the document: degrees
say nothing about a size.

### How the geometry moves

Every dimension is **re-solved together** at each change. That is what makes a
value stay true after another has been modified: the whole system is taken up
again, instead of applying each dimension once and then forgetting it.

The method is projection: each equation is corrected a little, in turn, until
nothing moves any more. Points laid on the origin never move. The process is
deterministic — same drawing, same order, same number of iterations — which is
what allows rebuilding a part identically by replaying its history.

If the values contradict one another, the solver stops at the end of its
iteration quota and says so, instead of stopping silently on one of them.

#### It starts again as long as it gains

One pass is not always enough. What is held rigid and what is allowed to give
is read **on the shape as it is**; once the drawing has moved, that reading is
out of date, and starting again takes a fresh one. The solver therefore goes
back to the beginning as long as each round removes at least a tenth of the
remaining error, and stops as soon as it gains no more.

That used to happen by accident: a drawing left halfway straightened itself as
soon as the next change gave it a new quota. One then saw a tangent circle stay
visibly out of shape until something else was touched. It now settles on
release.

#### What the change need not deform

A typed value, a moved point: a few equations are no longer true, and **they
alone say where the drawing is allowed to give**. An angle opens between its
two traits; a length stretches its own trait. All the rest is welded.

The solver therefore cuts the drawing into **blocks** — bundles of traits
welded together — and leaves them nothing but a move as a whole: carried,
turned, never bent. A block sharing a point with a block already in place
**turns around that point**: that is what makes a figure swing around its
corner instead of stretching. A block holding a point that cannot move — the
origin — does not move at all.

Concretely, on a chain laid on the origin with an angle dimensioned in the
middle: changing that angle leaves the anchored side exactly where it is and
swings the other, shapes preserved, instead of deforming the whole drawing a
little everywhere.

This shaping is applied **at every step** of correction, and not as a touch-up
at the end: a correction spread over the points and then straightened
afterwards is a correction thrown away three-quarters over, and the drawing
then takes dozens of rounds to converge.

Keeping the shapes is not always possible — the value asked for may want
exactly what was being held, like the height of a rectangle. The drawing is
then solved the old way, bending where it must.

#### Angles are judged in angles

The error of an equation is compared to the size of the drawing, which makes
sense for a length and not for an angle. A drawing of 150 units could thus be
declared solved with a corner a tenth of a degree out. An angle is now judged
on itself, in radians.

#### The drawing does not drift

A group that nothing holds straight can be turned without breaking a single
dimension, so **the solver is free to turn it** — and it did: each correction
is a step of finite size, and what each leaves behind adds up. A rectangle
whose height was changed came out several degrees askew, still declaring itself
entirely constrained — and it was: it had simply turned.

The way round of each group free to turn is therefore **read before solving**
(the direction of its first trait) and **restored afterwards**. Turning as a
block a group that nothing orients leaves all its dimensions exactly as they
were — that is the very definition of "free to turn" — so the drawing is set
straight without anything it measures changing.

A block also used to **grow** from being turned, more quietly. The turn is read
off as a torque over a spread, which is the *tangent* of the angle and not the
angle: laid along the perpendicular of each arm, it leaves that arm
`sqrt(1 + turn²)` longer. The error is one-sided — never shorter — so a figure
turned four hundred times came out measurably larger than it went in. The arm
is now turned rather than nudged sideways, and the block keeps its size however
often it is swung.

### An outline held tangent is set square last

An arc held tangent to a trait it shares an end with is held by the distance
from its centre to the trait. There, the least gap the solver stops at leaves an
angle thousands of times coarser: nothing the eye sees, but enough for the
matter to decline to round the edge raised from it. So once an operation has
settled, a last pass sets each such end square under the centre of its arc
(#1407).

- It runs once an operation is applied, live or replayed, and never in the
  frames of a drag: a drop may land a hair from its last frame.
- A drawing whose shared ends are tangent already is not touched, to the bit;
  nor is a figure nothing ties to an end that is off.
- A figure is left as it settled when setting it square would break a rule or a
  value, or move a point by more than about a twenty-thousandth of the drawing,
  which is all the solver can have left. A fixed point does not move.
- Only an arc and a trait that **share an end** are concerned: a circle, an
  ellipse or an arc touching a trait along its way is left to the solver.

### What it is not

The solver is of the projection kind, not Newton: it converges well on drawings
of this size, but there is neither conflict detection beforehand nor a
diagnosis explaining *which* dimensions contradict each other — only the
observation that it did not get there.
