# The colours: where the drawing stands

Read this page when the colour of a drawing, or whether it counts as settled, is in question: the colours, the origin point, what it takes to get to settled, only the origin attaching, orientation, how it is computed, and a frozen point.

What is left to other pages: the rules themselves, in [`constraints.md`](constraints.md).

Back to the [sketch index](README.md).

## The colours: where the drawing stands

| Colour | What it means |
| --- | --- |
| **Orange-yellow** | Freedom is left: this element can still move. |
| **Off-white** | Entirely constrained, settled: this point can no longer move at all. |
| **Grey, dashed** | Construction geometry, settled or not. |
| **Amber** | The tool in progress, and only it: the trait the next click lays — drawn as solid and as wide as a laid one — the ring and the name of a snap, the arc of a line's angle and the border of the fields the cursor carries. |
| **Faint grey** | A sketch other than the one being edited. |

The colour is **per element, not per sketch**: one outline can be entirely
frozen while its neighbour still floats, and that is precisely what shows what
is left to do. A trait is settled only if both its ends are. Strokes are 2 px
wide, and a closed area is tinted a light blue. Each of these colours is a
colour of the profile, set in « Préférences » › « Apparence ».

A line being drawn shows **its angle on an arc** at its start, in amber: from
the trait it is drawn on from — the one the chain laid just before, or else the
only trait ending where it starts — or else from the horizontal, round to the
line the short way, the angle written beside it to a tenth of a degree, on
whichever side of the start keeps it off the fields the cursor carries. The
angle field itself keeps what is typed in it.

### The origin point

Every sketch has, from its creation, **a point at its origin**. One does not
place it: it is there. It is told apart by a diamond, never moves, and serves
as the reference for everything else.

It is what keeps a drawing from sliding, in two ways:

- by **snapping** a vertex onto it — a click nearby joins it rather than laying
  a second point at the same spot;
- by **measuring from it** — a point-to-point dimension between the origin and
  a vertex positions it without its having to touch it.

*(Later, in 3D, a vertex of an existing part will be able to play the same
role.)*

### What it takes to get to settled

Three things:

1. **The shape values needed** — lengths and angles. "Needed" and not "all": in
   a triangle with two sides and the angle between them given, the third side
   **follows** and can no longer be imposed.
2. **An attachment to the origin**, by snapping or by dimension.
3. **Enough to say which way round the shape is laid** — see below.

**Example, a rectangle** with one corner on the origin: two sides and **three**
right angles (the fourth follows) are enough. With a single right angle the
quadrilateral can still deform into a parallelogram.

### Only the origin attaches

A drawing that holds on to nothing can be anywhere on the plane, and declaring
it finished would be saying it is done while it is attached to nothing. The
only point that attaches is therefore **the origin** — and, later in 3D, a
vertex or a face of the part.

**Fixed** does not attach. It holds an element still while the drawing
settles — that is what it is for — but it does not say *where*: the figure it
alone holds back could be elsewhere, so it does not settle it.

### Orientation, when the shape says it by itself

Turning a whole drawing around the origin changes no length and no angle: **no
dimension can see that rotation**. One therefore used to have to place a 0°
angle dimension on an axis, purely to say "and it stays that way round".

That is no longer needed **when the shape says so by itself**: a trait laid
along an axis says which way round the figure lies. Square to the frame is one
way round like any other, and the most common. The figure then keeps the way
round it was drawn in, without anything having to be written.

A **slanted** shape says nothing. As soon as none of its traits is at 0, 90,
180 or 270°, it has to be said: an angle dimension against an axis, and it
is settled. Without that it would be declared finished while it can still be
swung round.

The rule holds **per group of connected geometry**: two shapes drawn apart can
turn relative to one another, so each answers for its own way round. A single
shared rule would leave both free to swing against each other, and neither
would ever be frozen.

**The origin joins no group.** It attaches each shape drawn from it, and that
is all: two shapes meeting only there still turn about it independently, so
each keeps its own way round. A rectangle settled from the origin stays settled
when a chain is joined to it there, and a value retyped in one of them turns
neither of them (#1039). A chain or an L whose vertex is the origin is two
groups, each leg answering for its own way round: two legs along the axes are
settled by their two lengths alone. Shapes also joined anywhere else than the
origin stay one group.

Each group keeps its way round **about the one point of it that stays for
good** — the origin, a **Fixed**, later a corner of the part — and not about the
origin alone: a shape nailed by one corner elsewhere swings about that corner,
and a swing nobody looks for is a swing nobody undoes. Never about a point the
hand holds for the length of a drag: a drawing turning under the cursor is the
hand turning it, which is the hand's to do (#456). A group two points hold
cannot turn at all, and it is the equations that say so.

A group nothing holds keeps the origin for that, since it may still be measured
from it. Such a group is free to travel as well as to turn, and turning it back
about the origin carries it along — the further out it was drawn, the further
it goes. A value typed holds the point of it nearest the origin while it
lands, and the group turns about that one instead (#455).

What is held back this way is only a turn **no equation sees** — the drawing is
read as the settle starts, never saved — so it can never stand against a value
or a rule, and the way round a shape has just been turned to is the one kept.

Placing an angle with an axis on a shape already square takes nothing away: as
soon as a dimension says which way round a shape is laid, the implicit rule
steps aside for that group — without which the same freedom would be removed
twice and a drawing still free to slide would pass for frozen.

### How it is computed

By the **rank** of the system of equations, not by counting dimensions. Each
dimension gives an equation; one looks at how many of them say something new.
That is the only way to see that the third side of a triangle follows from the
others — a count would never see it.

To know whether a given point is frozen, the **moves still possible** are
computed (the kernel of the system): if none of them displaces that point, it
can no longer move.

What is counted opposite are the **unknowns**: two per point, one per circle.
Only the origin is not among them — it is the one point known in advance not to
move.

The reading is taken **once per state of the drawing**, not once per image
drawn. Painting the sketch asks which points are held on every frame, and the
answer costs a pass over the whole drawing, cubic at worst: too much for a
frame. It is kept until the
drawing it was read from changes, and the drawing is recognised by a print
taken of everything the reading answers to. Positions are part of that print:
a trait lying square to the sketch is what lets its group keep the direction it
was drawn in without being told, so moving one point can settle another.

Both answers come out of the same Gram–Schmidt pass: each direction is stripped
of what the equations already hold, and whatever survives is a move still
possible. A direction found that way is itself something the next one must be
stripped of, so it joins the basis instead of being kept beside it — the two
were once held apart and reconciled by copying the basis on every column, which
cost as many copies as the drawing has unknowns squared. Each row of the basis
keeps the list of its columns that are not nought, and only those are read when
it is taken away from another: shapes drawn apart cost the square of the
drawing. The rows of one long connected outline fill up, and there the pass is
still cubic.

### A frozen point no longer moves with the mouse

A settled vertex does not answer the Selection tool. Pulling it would silently
undo a value that was typed; to move it, one changes what holds it.
