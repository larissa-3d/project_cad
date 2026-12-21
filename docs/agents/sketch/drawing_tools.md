# Drawing: the flow and the tools

Read this page for how a sketch is drawn from opening to dimensioning: what one draws on, the tools and their gestures, taking several things at once, stepping back with `Échap`, drawing to a typed value, and right angles placing themselves.

What is left to other pages: circles and ellipses in [`circles_and_ellipses.md`](circles_and_ellipses.md), the rules a drawing holds in [`constraints.md`](constraints.md), snapping in [`snapping.md`](snapping.md), dimensions in [`dimensioning.md`](dimensioning.md).

Back to the [sketch index](README.md).

## How it goes

1. **Esquisse → Nouvelle esquisse**. The available planes appear as translucent
   squares in the view.
2. **Click a plane.** The camera swings round to face it and frames the working
   area, the grid comes up. Any plane works, a slanted one included: the view
   faces its normal whatever it is.
3. **Draw** with the tools below. The shape to come is drawn continuously up to
   the cursor and follows the snapping, so where it will land is visible before
   the click.
4. **Dimension.** Click what is to be measured, then type the value.
5. **Recadrer** (`F`), first in the view bar at the bottom right of the view,
   puts the view exactly back facing the plane and frames the drawing. That is
   the button to use after orbiting to look behind. Outside a sketch it frames
   the whole part instead, keeping the angle it is seen from — see
   [viewport.md](../../viewport.md).

### What one draws on

The three origin planes, and — as soon as there is matter — **any flat face of
the part**. Faces come in front of the three planes where they are, those
staying available everywhere else. See [extrusion.md](../../extrusion.md).

## The tools

| Tool | Gesture |
| --- | --- |
| **Selection** | Click to take, click-drag a point to move it, drag from empty space to box in. |
| **Line** | Successive clicks, each trait carrying on from the last. |
| **Rectangle** | Two clicks: two opposite corners. |
| **Circle** | Five ways to lay it down, see [`circles_and_ellipses.md`](circles_and_ellipses.md). |
| **Ellipse** | Two ways to lay it down — from its centre, or half a curve from its two ends. See [`circles_and_ellipses.md`](circles_and_ellipses.md). |
| **Point** | One click lays a lone point. |
| **Dimension** | Two clicks: what is measured, then where the annotation sits. |
| **Division** | One click on a crossing: a point is laid there and every curve running through it is cut in two. |
| **Chamfer** | The corner, by its point or by its two traits. What is taken off each is typed, then `Entrée`. |
| **Fillet** | The same corner, then a radius: a curve tangent to both sides replaces the corner, and neither side is trimmed. |
| **Mirror** | A panel opens with the tool: take what is to be copied, click the trait or axis to mirror it across, then `Valider` or `Entrée`. |
| **Circular pattern** | The same panel, holding the point to turn about, a step and a count. |
| **Rectangular pattern** | The same panel, holding the trait or axis to run along, two steps and two counts. |

### Taking several things at once

Dragging **from empty space** pulls a box, as on a desktop, and takes
everything it holds **entirely**: a trait counts when both its ends are in.
Half a trait cannot be deleted, so letting the box take it would promise
something the drawing cannot do. The box runs between where the hand pressed
and where it is now: the magnets do not pull its corners.

A circle and an arc answer to the same rule, read off the curve rather than off
the points it stands on: a curve that swings out of the box between its two ends
is not held entirely, and a curve whose centre lies outside the box still is.

A box also takes a rule **whose mark is inside it**, as it takes a dimension
whose value is.

Who answers the drag is decided **when the gesture starts** and stays so to the
end: a point under the cursor at press time moves; otherwise an annotation, a
side or a curve under it; otherwise it is a box. A press **on a rule's mark**
pulls a box too, unless that rule is already held, in which case it carries the
selection like anything held. Without that the gesture would
change nature halfway, the moment the cursor passed over a point. A drag that
moves the view — a pan, an orbit — takes hold of nothing.

`Cmd`/`Ctrl` (or `Shift`) while clicking **adds or removes** one element at a
time, and works with the box too. That is what lets three traits be named that
no single frame can enclose on its own.

`Suppr` erases everything held **in a single history step**: a deleted
selection is one gesture, and one undo brings it back.

### `Échap` steps back one notch

One press gives up what is under way: the chain of traits, the first corner of
a shape, the dimension looking for its place. A second press — when there is
nothing left to give up — **returns to the Selection tool**.

A tool still in hand once its work is done is a tool that draws a stray trait
on the next click.

Line, rectangle and circle **reuse the points already there** when the cursor
is over one: shapes hold on to each other instead of piling points at the same
spot. Nothing ever requires laying those points first — the Point tool is
there for when one wants them explicitly.

The Selection tool also moves the **dimensions themselves**: grabbing an
annotation shifts it, which is how it is taken out of the way. The offset is
saved with the dimension.

Moving a point with the Selection tool does not break the dimensions already
placed: the drawing settles around it. The move is recorded only on
**release** — during the drag the point simply follows the cursor, which keeps
the history from filling with thousands of entries saying the same thing.

## Drawing to a value

While a shape is being drawn, two fields follow the cursor: the **length** and
the **angle with the horizontal** for a trait, the **width** and the **height**
for a rectangle, the **diameter** for a circle.

They are pinned to the pointer, bottom right: laid on the drawing they ended up
under the cursor, and a cursor on the fields is no longer a cursor on the
canvas — the shape stopped following it.

The first field **takes the keyboard as soon as it appears**, whole value
selected: one types, without a single Tab. Tab moves to the second. A field
left alone stays empty and shows the measurement as a ghost — keeping the
measurement *in* the field meant the first keystroke landed behind it, and "40"
typed over "0.000" read as 0.00040.

Until something is typed, though, **a letter is still a shortcut**: a digit, a
sign, a decimal separator or `=` is what starts the field, which then keeps
every key until `Entrée` or `Échap`. `=` opens a formula over the part's
variables, and the dimension the shape leaves keeps it — see
[variables.md](../../variables.md). A field holding something that does not read
refuses the click and says why.

Left alone, they are plain readouts. **Typed into, they are decisions**: the
trait can take no other value, and the matching dimension is placed by itself
when the trait is validated. A trait drawn to a value does not have to be
measured afterwards.

Fixing one of the two leaves the other free, which is the whole point:

| What is typed | What stays free |
| --- | --- |
| An angle | The length: the trait grows and shrinks along that direction |
| A length | The direction: the trait turns at that distance |
| Both | Nothing; the click only validates |

A rectangle works the same way, side by side: a typed width fixes the width and
lets the height follow the cursor. Both sizes then arrive as dimensions on the
shape, along with its right angles. A circle takes its diameter the same way —
drawn from its centre too, where it turns with the cursor at the size typed —
and a size too small to reach the points clicked is held at the smallest that
does reach them: typing 150 goes through 1 and 15 on the way, and a circle that
vanishes at the first keystroke takes with it the field being typed into.

On a part that has **not been given a value yet**, a length typed does not
redraw the shape at that size. It says what the shape measures on screen at
the moment it is typed: the shape keeps that size, and only turns with the
cursor, as a typed length always lets it. The dimension laid at the click is
the part's first value, and gives it its scale — nothing moves. A second size
typed on the same shape, the height of a rectangle or the second axis of an
ellipse, is drawn at once at the scale the first one gives. See
[Dimensions, and the scale](dimension_values_and_scale.md#dimensions-and-the-scale).

Emptying a field takes the decision back. `Entrée` validates the shape without
having to find the canvas again with the mouse.

An angle typed is the angle drawn: -90 goes straight down even with the cursor
above, and 30 leaves up and to the right wherever the cursor is. The cursor
still gives the length, as far as it reaches along that line on either side.

A trait **drawn on from another** reads its angle at the corner the two make,
the way the dimension laid there reads it: 90 is a square corner, 180 carries
straight on, 30 is a sharp point turning back. The trait before is the one just
drawn in the chain, or the only trait ending where the new one starts; where
several end, the angle goes back to the horizontal. There the cursor chooses
the side: the field reads **+** with the new trait on the left of the one
before, **−** on its right, and a number typed takes the sign of the side the
cursor is on. Validated, the trait gets the angle at the corner, and no arm.
And as long as a value is fixed, a neighbouring point is no longer snapped to —
that would quietly give the trait another length.

## Right angles place themselves

Drawing on from a trait, coming within 4° of the perpendicular **sets the trait
at exactly 90°**, shows the little square of technical drawing in the corner,
and lays « Perpendiculaire » between the two on validation — as the rectangle
lays its corners. With the option in [`constraints.md`](constraints.md) off, it is an angle of 90° instead.

The square is shown **before** validating: a constraint that appears without
warning is a nasty surprise. The band is wide enough to be easy to aim at,
narrow enough not to steal an angle genuinely meant to be 80°.
