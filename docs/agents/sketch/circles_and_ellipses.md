# Circles and ellipses

Read this page when drawing or changing a circle or an ellipse: the ways to lay each one down and how the places clicked become points.

What is left to other pages: the size of a circle as an unknown, in [`constraints.md`](constraints.md); how a circle and an arc are snapped to their size, in [`snapping.md`](snapping.md).

Back to the [sketch index](README.md).

## Circles

The **Cercles** menu, in the Dessin row, offers five ways:

| Way | What is clicked |
| --- | --- |
| **Centre and diameter** | The centre, then a point on the rim |
| **Two points on the rim** | Two opposite points; the centre is between them |
| **Two points then the centre** | Two points on the rim, then the centre |
| **Tangent to two lines** | Two traits, then the centre |
| **Tangent to three lines** | Three traits: nothing left to choose |

The two ways that end with the centre do not take it where one clicks: a centre
equidistant from two points can only be on their **perpendicular bisector**,
and a centre equidistant from two lines only on their **bisector**. The click
is brought onto it — the user says roughly where, the geometry says exactly
where.

A circle laid against traits **stays against them**: the tangency is recorded
as a constraint, since that is the whole point of having named them.

### The places clicked become points

A circle drawn through points keeps those points: they are points of the
drawing like any other, held on the rim. That is what gives a circle
**handles**, having none but its centre — they can be grabbed, measured from,
snapped to.

- **Pulling a rim handle grows the circle**: the radius is an unknown of the
  solver, and the point held on the rim moves it.
- **Pulling the centre moves the whole circle**, handles and all.

A tangency likewise carries its **contact point**. It is not free: it is on the
line, and square under the centre. Without that second half it would slide
along the line — sliding a point along a circle it touches changes nothing at
all to first order, so the solver would have nothing to correct.

That point is what one grabs to **slide a circle along the line it touches**,
without breaking the tangency.

**An ellipse brushing a line carries one too**, and it is not square under the
centre: how far an ellipse stands from its centre depends on which way one
looks, so the touch sits off to one side of that foot — by a third of the
width, on a curve half as high as it is wide. What holds it is the same pair
read the ellipse's way: on the line, and out from the centre the way the curve
reaches.

## Ellipses

Three clicks lay one: the **centre**, the **end of the first axis** — its
direction and how far it reaches — then how far the **second axis** reaches,
square to the first. Either axis may be the longer. The first axis's width and
angle, then the second's width, can be typed at the cursor on the way, and
become dimensions on the axes.

**Or from its two ends**, which is the other way the tool draws and is what a
rounded slot end wants: the two clicks give the whole first axis, and the third
the **rise** — how far the curve stands from the middle of them, square to them.
What that lays is **half a curve**, the half the rise fell on, and nothing else:
no straight side is drawn between the two ends, and closing the shape is a trait
drawn like any other. The two ends are the first axis's own ends, so the half is
the arc of ellipse a cut would leave, and every tool takes it as one.

Its **second axis stops at the rise**: it is laid out from the centre rather
than across the curve, since the other half of it would stand where nothing is
drawn. So what is typed is read the way it is drawn — the gap between the two
ends at the second click, the rise at the third — and the rise is what that
axis measures. A half obtained by **cutting** a whole ellipse keeps its axes
whole, as every other tool leaves them: the two look different, and that is the
price of not having the trim tool shorten an axis.

An ellipse is laid **with its two axes**, as construction traits running across
the whole curve through its centre, as on a drawing. They are what it is
measured by: a length on an axis is the ellipse's width that way, as a diameter
is a circle's. Clicking the curve itself with the dimension tool lays nothing.

- **Pulling an axis end** lengthens or shortens that axis along itself, about
  the centre, which stays put. Taken twice as far off the axis as along it,
  the end follows the hand: the ellipse turns about its centre and the axis
  stretches to it at once. When the axis's length is typed, pulling its end
  turns the ellipse about its centre instead.
- **Pulling the centre** moves the whole ellipse.
- **Pulling the curve** out or in scales it about its centre, both axes
  together; **sliding along the curve** turns it about its centre, and scales
  it so the place grabbed stays under the hand.
- The axes **go with the ellipse**: erasing it erases them, and erasing an axis
  erases the ellipse, which cannot stand without it. No tool cuts an axis back —
  trim leaves it whole, and a chamfer or a fillet cannot stand on one. Only the
  two-ends placement lays one short in the first place, and it lays it that way
  rather than cutting it.

A trait can be held **tangent to an ellipse**, as it can to a circle: the two
picks are the trait and the curve, and the trait ends up brushing it and keeps
brushing it when either is dragged. How far an ellipse stands from its centre
depends on which way one looks, so what the rule holds is the reach in the
direction square to the trait — which moves when the trait turns and again when
either axis is stretched. An arc of ellipse takes the same rule.

**Trimming an ellipse leaves an arc of ellipse**, as trimming a circle leaves
an arc: the stretch between the two points either side of the click goes, and
what is left is the same ellipse with that stretch taken away — it keeps its
axes, its rules and its values, and every tool reads it without being told.
Cutting again in the middle of what is left leaves two pieces of the one curve,
standing on the one pair of axes.

A closed ellipse **encloses an area**, which extrudes like any other, its
curved wall coming out as one face. A trait across it leaves the two areas it
should. Snapping finds where it crosses a trait, a circle, an arc or another
ellipse. The division tool refuses a crossing an ellipse runs through, as it
refuses one a circle runs through: neither curve has ends, so one point divides
neither of them.
