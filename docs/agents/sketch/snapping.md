# Snapping

Read this page when the cursor or a dragged point lands somewhere surprising: snapping, two superimposed vertices made one, a circle and an arc drawn to their size by their curve, a point that lands on a trait, and a rectangle arriving dimensioned.

What is left to other pages: what shows before a shape is placed, in [`previews_and_drags.md`](previews_and_drags.md).

Back to the [sketch index](README.md).

## Snapping

The cursor is pulled, in this order:

| What pulls | Why it comes first |
| --- | --- |
| **An existing point** | It is what one aims at most often, and missing by a hair leaves geometry that only looks joined from afar |
| **A crossing** | Where two curves run through the same place without the drawing naming it, that place is what one was aiming at |
| **The middle of a trait** | One aims at it on purpose, and nothing on screen says one is exactly halfway: a **little triangle** announces it |
| **The body of a curve** | Drawing on a trait, a circle, an arc or one of the plane's two axes already there is far more common than drawing beside it |
| **The grid** | The safety net, with the shortest reach |

While a tool that lays a point is in hand, whatever pulled the cursor is
**ringed in the colour of the tool in progress** — amber by default — and
**named beside its ring**, up and to the left, clear of the fields the cursor
carries: « Coïncidence » for a point, « Intersection » for a crossing,
« Milieu » for a middle, « Centre » for the centre of a fillet, « Sur la
courbe » for a place on a curve. The grid is not named. A tool that only picks
what is drawn — a dimension, a measure, a cut, a rule — rings nothing: the ring
says where a point is about to be laid. Ring and name go with the cursor when
it leaves the canvas.

A curve already drawn therefore pulls **harder than the grid**: its reach is
configurable separately ([configuration.md](../../configuration.md)).

An arc pulls only across its own sweep. Past either end it gives that end, and
never the far side of the circle it is a piece of — that part is not drawn. The
centre of a circle or of an arc needs no magnet of its own: it is a point of the
drawing, and the first line of the table already holds it.

**The plane's two axes pull like a trait**, and so do the places a curve
crosses one of them. Without that, landing on an axis would be a matter of the
grid happening to have a node there — and a half-shape closed against an axis,
which is what a mirror needs, has to be able to land on it whether the grid is
on or off.

The reach of a **click** (what is grabbed, what is dimensioned) is 18 physical
pixels, that is 9 points on a high-density screen. At ten, a point had to be
aimed at within four points: far finer than anyone aims.

### Two superimposed vertices make one

Dropping a point on another **merges** them: everything that pointed at the one
that goes now points at the one that stays, dimensions included. Two ends laid
on one another are one corner, not two — without which the outline looks closed
without being so, and nothing extrudes. « Coïncidence » between two points and
« Concentrique » between two circles merge the same way, through the same code,
so what the drawing holds afterwards never depends on which gesture made it.

**An arc is a trait here** (#539). Its centre, its start and its end are handed
over as a trait's ends are: an arc end dropped on a corner becomes that corner,
and moving the corner takes the arc with it. The same goes for the centre of a
circle or an ellipse, and for the two ends of an arc of ellipse. **The rules held
on the point are handed over too** — on a trait, a circle, an arc, an ellipse or
an axis, at the middle of a trait, fixed, the contact point of a tangency — and
a rule is never lost with its point. One the merge makes always true, such as a
point held on a trait it now ends, is let go of; one that arrives twice is kept
once.

Of the two, **the one dropped on, or the first one clicked, stays where it is**
(#451), and the drawing settles around it. A corner made one with a point held on an arc keeps the rule,
and the arc moves to pass through the corner. The origin is never the one that
gives way, and a fixed point outranks the clicks: when the point that goes was
fixed, the one kept comes to its place and is fixed there.

**Curves that share a centre are locked together.** When the centre several
curves turn about is the point that goes, each of them is carried whole onto
the one that stays — its size, its opening and the way it is turned unchanged —
and the traits sharing their ends stretch to follow, as they do when the centre
is dragged. While the drawing settles, what was carried is held where it now
stands, as a drag of the centre holds it: a shape tied to the curve — a trait
whose middle is the arc's centre — travels with it rather than bending. A curve
standing on a fixed point is the exception: the fixed point stays, and the
curve reshapes about it. When it is the point kept that comes to
a fixed one, the curves turning about it come with it.

What the merge leaves with no length goes:

- a trait whose two ends become one point: it has neither length nor direction
  left;
- an arc whose two ends become one point, dragged round onto its own start for
  instance. A radius value it carried becomes a distance value with the same
  number, between its centre and the merged point; a value on its opening has
  nothing left to measure, and goes with it. Its centre and the merged point
  stay, as points;
- an arc whose end becomes its own centre, when no value holds its radius;
- an arc of ellipse whose two ends become one point, when no length is typed
  on either of its axes (#1063). An arc's typed radius is carried over as a
  distance (#539); an axis length has no single distance to become, so a typed
  one refuses the merge instead;
- half an ellipse whose end becomes its own centre, or an arc of ellipse whose
  end, held on the curve by a rule, does, when no length is typed on either of
  its axes (#1043). The merged point stays, and so does any other point of the
  curve a value or a rule still names, with that value or rule; nothing is
  dragged along as the curve goes.

A merge that leaves a rule or a value no way to hold — an arc end made one with
its own centre while its radius is typed, an end of half an ellipse or of an
arc of ellipse made one with its own centre while a length is typed on either
of its axes, or an arc of ellipse whose two ends are made one while such a
length is typed, so that no typed value vanishes, a point at the middle of a trait
made one with an end of it, the contact point of a tangency made one with the centre
of its curve — is **refused** like any other rule (#467): nothing is
recorded, and the message bar reads « Règle impossible : elle contredit le
dessin ». A drop the drawing cannot hold joins nothing, as a point that stopped
short of the hand already joins nothing.

The decision is taken on release and **recorded**, like the snapping: the
distance that counts depends on the zoom of the moment, so making it again on
replay could join another pair, or none.

The grid magnet bites on quarter squares: aiming roughly is enough to land on
the origin. No magnet bites beyond a few pixels, so a deliberately free
position stays possible.

Careful: **snapping is not constraining** — for a direction. A trait laid
nicely horizontal thanks to the grid stays free to turn as long as no angle
dimension holds it. A point that lands *on something*, on the other hand, is
held there: that is the section below.

### A circle and an arc are drawn to their size by their curve

Pressing on a circle's outline — away from any point of the drawing — and
pulling draws it to where the cursor is, about the centre it already has. An
arc is the same: its curve sets how far out it stands, its two ends how far
round it runs.

**Dragging an end of an arc slides it round the curve** and leaves the reach
alone: an end says how far round the arc runs, the curve says how far out it
stands. Holding the let-go key while dragging that end frees it from the curve
as it frees a point from what holds it. An end two arcs share follows neither
— it has two circles to choose from.

A **click** is still a click: it selects. Only a drag resizes — out or in; an
arc or an ellipse slid along its curve turns instead, see "Sliding a curve" in [`previews_and_drags.md`](previews_and_drags.md) —
and a drag that starts on something already selected still moves the whole
selection. The centre still carries the shape, which is how a circle travels.

The size is not a value: nothing is pinned, and no dimension is left behind.
Type a diameter and it is the diameter that answers from then on — the drag
then leaves the shape where it was, since the drawing settles back onto the
value it was given.

### A point that lands on a trait stays on it

A point laid on a trait, an arc, a circle or an axis of the plane is **held on
it** — never on a curve it is itself an end of, which would forbid that end
from ever turning its own trait again. Whatever the tool — the point tool, the end of a line, a corner of a
rectangle, the centre of a circle, either end of an arc. Move or resize what it
was laid on, and it follows; drag the point itself and it slides along, without
ever leaving.

Laid where **two of those cross**, it is held on both. It then has nowhere left
to go on its own — a drag does not move it — and it follows the crossing
wherever the two curves take it. If a value later drives them apart, the
drawing says what it says of any rule it cannot honour.

**Born at the middle of a trait**, it is held at the middle rather than merely
on the trait: the midpoint mark shows at once, and when the trait changes
length the point follows its middle — a line started from the middle of a side
stays at the middle. The rule replaces the hold on the trait, since the middle
is already on it. The middle is a birth's privilege: a point *dropped* there by
a drag is held on the trait and nothing more. At a crossing that is also the
middle of one of the two traits, the point is at the middle of that one and on
the other.

**Dropping a point on a trait holds it there too**, exactly as if it had been
born on it. Only a point nothing held yet: one already sliding along its own
trait would otherwise catch on the first crossing it went over. Dropping it on
an existing point is another matter — that is a merge, and the section above
has it.

**The key that pulls it off is `Cmd` (`Ctrl` on Windows and Linux)**, held
while dragging: the point comes off what held it, and dropping it with the key
still down holds it to nothing. The key is changed in the shortcut settings
like any other. It is not `Alt`, which with the left button already turns the
view in every navigation preset.

The rule shows as a mark on the point, like every other rule, and is deleted
from there.

What a point is held on is **decided at the click and recorded**, like the
snapping and the merging: the magnets depend on the zoom of the moment, so
working it out again on replay could hold a point to something nobody pointed
at.

What a point cannot yet be held on is an **edge of the part**: a sketch holds
no projection of those. That is #359's business.

A rectangle is **one single operation** in the history, not four traits: that
is what one wants to see when reading the construction back.

### A rectangle arrives dimensioned

Drawing it and then having to say four times that its corners are square is
drudgery: that is what a rectangle *is*. It therefore receives on its own
**three right angles** — the fourth follows — and **a length on two adjacent
sides**, which fixes it exactly.

A value that would add nothing is left out, as for the trait. And since the
shape is at once entirely constrained, a dimension placed on it afterwards is
read-only: to change a size, one retypes the dimension already there.
