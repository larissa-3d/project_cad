# Previews and drags

Read this page when what shows before a shape is placed, or what happens while a point or a figure is moved, is in question: previews, the tools that change the drawing, moving a point, stretching and turning, pulling a side, sliding a curve and moving a whole figure.

What is left to other pages: which rule gives way when a drag meets a constraint, in [`what_gives_way_first.md`](what_gives_way_first.md) and [`what_gives_way_cases.md`](what_gives_way_cases.md).

Back to the [sketch index](README.md).

## Everything shows before it is placed

Every tool shows what a click would do, before doing it: the trait follows the
cursor, the rectangle and the circle draw themselves lightly, the point has its
marker, and **the smart dimension traces the annotation it would place** — in
the right spot, with its arrows and extension lines.

The preview of the dimension is computed by **the same reading of the cursor**
as the placing itself. Two separate readings would end up diverging, and a
preview that lies is worse than no preview at all.

### The tools that change the drawing rather than add to it

A chamfer, a fillet, a mirror or a pattern cannot be traced with a couple of
lines following the cursor: what they would leave is a drawing, not a shape. So
the drawing is what is shown. `Sketch::preview` runs the very call the click
commits against a copy of the sketch, and the canvas paints that copy in place
of the one on record — the corner cut, the copies already laid — with
whatever is new in it drawn faintly, as a promise rather than as drawing
already there.

That is the same rule as the dimension's, taken to its end: there is no second
reading to diverge from the first, because there is no second reading. It also
means nothing is shown for a click the tool would refuse — two traits sharing no
end, an axis naming no direction.

The values are read as they are typed, so the curve of a fillet grows under the
radius being keyed in, and the grid of a pattern fills out as its count does. A
value too big is shown too, as a cut that does not fit, in the refusal colour
where it would be, until `Entrée` holds it back and offers the largest that
fits.

### While a point is being moved

The point held under the cursor **does not give way** wherever the drawing lets
it go: the drawing settles *around* it. The solver pins it for the length of the
gesture, exactly like the origin point. Without that the constraints pull it
partly back, the shape comes out from under the cursor — which is what made a
tangent circle so tiresome to move. Where the drawing does not let it go all the
way, it goes as far as its shape can follow: see "The shape stretches before it
turns".

The drawing is shown **as it will settle** if released there: the solver runs
every frame, and the values already given pull the rest of the shape along with
the point. Before, only the point followed the cursor while the rest stood
still; the shape looked torn, and nothing showed where it was going to land.

The dimensions follow: their lines, their arrows **and their values** are read
off that same settling drawing, without which the numbers would lag behind
while the lines they belong to moved away.

Nothing is recorded for all that: the history receives one single operation, on
release.

### The shape stretches before it turns

A shape pulled by one of its points would rather turn than give: turning it
breaks none of its rules, and the solver's corrections for an angle turn traits
rather than stretch them. So a drag is read once, when the press lands
(`Sketch::pull`), and asks three things of the drawing:

- **What stays where it is.** The point holding the shape when there is one —
  the origin, a fixed point. Otherwise the centre of the curve the dragged point
  lies on. Otherwise the point of the shape farthest from the hand, counted
  first along the traits a rule of direction ties together, which is what makes
  it a rectangle's opposite corner whatever free tail hangs off it — and along
  what is drawn, so that a trait standing on a point held on the shape, drawn
  square off a side, only hangs from it.
- **What keeps its direction.** Every trait a rule of direction ties — square,
  parallel, on one line, an angle, an ellipse's two axes — and the ray from an
  arc's centre to each end not being pulled. These are linear rows swept before
  every other, so a rectangle lands on its answer in one sweep: its corner goes
  under the cursor, the two sides meeting there change length, and the opposite
  corner does not move. A trait held by a length alone keeps nothing: two bars
  of typed length hinged together still bend.
- **Where the point is free to go** without its shape turning, read off the
  drawing's own equations. Anywhere, and the shape stretches to follow. Along
  one line only — a rectangle whose width is typed — and the point follows the
  hand that way and no further. Nowhere — every size typed — and the shape
  pivots about what stays, the point stopping at the distance its sizes allow;
  a pivot a rule forbids, a trait held level for one, leaves the shape where it
  is. While a shape pivots, its end is turned onto a grid point within reach,
  which is what brings a shape drawn on the grid back square in one gesture.

A curve's centre still carries its curve, a point held halfway along a trait
still carries the trait, and a point held on a curve still slides round it: an
arc's end opens or closes the arc about its centre, and an ellipse's axis end
lengthens that axis along itself — and turns the ellipse only when taken twice
as far off the axis as along it.

### A point held keeps its place along what holds it

A point held on a trait, a circle, an arc or an ellipse keeps its place along
it while a gesture, a value typed or a rule laid moves what holds it: its share
of the trait from the trait's start, its angle about the circle's centre, its
share of the arc's sweep from the arc's start, its share of what is drawn of an
ellipse — or its turn round a whole one. At 70 of a trait it stays at 70
however the trait stretches; at 40° on a circle it stays at 40° wherever the
circle goes; halfway round an arc it stays halfway round as the arc opens. On
half an ellipse, which holds it on the whole curve, it would otherwise slide
round to the half that is not drawn as soon as the curve moved (#531). The place is read as the gesture starts and put
back once the drawing has settled, so nothing is kept in the file for it.

A point a value places along what holds it — a distance typed from the trait's
start — is the value's, and so is one held on two things at once. A rule tying
it to something free to follow does not place it: a trait drawn square off a
side slides along the side with its foot. The point
itself dragged slides along what holds it, and keeps the place it is let go of
at. A shape turned whole carries what is held on it round with it.

### When the gesture is impossible

A place the shape cannot take all the way is approached as far as it can go:
the point is let go of there and the drawing pulls it back onto what it can
really reach, or the way to it is halved until the last place it still follows
to. And if nothing can be had — a trait would be crushed to nothing, a
tangency's contact would slide off its segment — the gesture is **refused**: the
point does not go there. A trait of zero length is not geometry, and its
equations can no longer even be written.

A corner pulled past the opposite one is not refused: it goes through, and the
shape comes out the other way round, its traits on the lines they had. Not
where that would turn a curve inside out — the ray from an arc's centre to its
end, or a slot's cap, does not reverse. A cut corner goes through as a sharp one
would: its cut stands in the angle under 180° between the two sides, so it moves
round to the other side of the corner rather than turning inside out.

A place that holds every rule is still refused when it throws a point far
beyond the drawing: farther from where the press found it than twice the sum of
the hand's way and the drawing's size at the press (#597). The dragged point is
held to it like any other. A shape stretched after a corner taken far carries
its points no farther than the hand went, and one turned about a point near the
hand swings its far side by up to twice the drawing's size; a point past both
is not following the hand. The drag stops short where nothing is thrown, or the
drawing stays as the press found it. Only a drag is held to it: a value typed,
a rule laid or a selection moved is not.

A point that stopped short of the hand is dropped on nothing: what the hand is
over is not where the point is.

### Pulling a side

A press on a trait that is not selected takes hold of it, when it lies nearer
than any curve. The gesture decides, at every instant, about the place the
shape would turn on:

- **Across** — the side travels sideways. Its line moves, not its two ends:
  each end slides along the trait joining it, so a triangle pulled by its
  hypotenuse grows. The point of the shape farthest off the side stays where it
  is; a shape that cannot stretch across leaves its side where it was, and a
  side pulled past the opposite one goes through.
- **Along** — the shape turns, rigidly, about the middle of the side standing
  opposite the one pulled, which stays where it is — about its far corner when
  none stands opposite, a triangle's, or about the point holding it. The side
  opposite is read off the ends of the traits a rule of direction ties,
  construction left out, so that a tail hanging off the shape does not count,
  on the side of the pulled one the shape stands on. The ends standing nearly
  as far off as the farthest — within a twentieth — are the far side, whole or
  in pieces, and the shape turns about the middle of the first and the last of
  them: a rectangle's top, a U's arms, a top cut at its corners, a hexagon's or
  an octagon's. One end alone that far is a corner,
  and the far side runs down from it along the one trait whose other end
  stands more than half as far off — a trapezoid's other leg, a slanted top;
  when no trait does, or two alike do, it is the corner itself — a
  triangle's, a roof's. The place grabbed goes round with the hand, and the
  end of the side nearest the hand is pulled onto the grid. A shape whose pivot lies on the side's own line has no
  along, nor has a shape a rule holds upright, or one two fixed points nail
  down.

A trait on its own — nothing joined to it but points held on it, nothing
holding it — has neither: it travels whole, wherever the hand takes it, and
what a rule ties it to follows. Where its own rules forbid the place — held on
an axis, kept at a distance from a point — it goes as near as they allow,
still whole: along the axis, round the point; and stays where it is when that
is the nearest. Only one no way of travelling whole is left to — a ladder
between the two axes — travels across as any side does, and changes.

A turn nobody meant costs more than a resize nobody meant, so a turn has to be
asked for plainly, one of two ways. The hand going along the side more than
twice as far as across it reads a slide, wherever the side was pressed. Or a
pull across would leave the place grabbed more than twice as far from the hand
— short by its slip along the side — as a turn would, short by how far the hand
went out from or in towards the place it turns on: a hand going round, however
far round. So a pull straight across always resizes, and a hand going round
stays a turn past a quarter. At the middle of a side, a pull drifting sideways
goes on resizing until the drift is twice the pull; nearer a corner, where a
turn about the far side sets off on a slant, a pull slanting that way turns
sooner — it is, there, how a turn begins. Both are read from the hand's own
places, before any magnet, which would put the press and the first pixels of
the pull back on the very side pressed on. A press gathering a selection, on an
ellipse's axis, or on a side that cannot move, still pulls a box.

### Sliding a curve

A circle, an arc or an ellipse pulled towards or away from its centre is drawn
to another size, as before. Slid round the centre — the hand gone round more
than twice as far as out — an arc or an ellipse turns about its centre, its
sweep or its shape kept, and is drawn to the size that keeps the place grabbed
under the hand; what is joined to it turns with it, and the grid pulls the end
nearest the hand onto a grid point near where it lands, at the size it takes. A size a rule holds —
a radius typed, an axis typed — is kept, and the curve only turns about its
centre. The turn and the size are one step in the history. A curve a rule
keeps from turning is drawn to another size instead. A circle looks
the same whichever way up it is, so it is always drawn to another size.

### Moving a whole figure in one block

A drag that starts **on something already selected** carries the whole
selection, as a desktop moves a group of icons — all but a lone corner picked
and then pressed on, which is dragged as the corner it is and stretches its
shape. Every named point advances by
the same step: the shape is carried, never stretched, and the rest of the
drawing settles around it. One single line in the history for the whole block.

A drag that starts elsewhere stays what it was: a point under the cursor, a
side, a curve, or a selection box.
