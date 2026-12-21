# Dimensioning: the smart dimension and measuring

Read this page when placing a dimension or reading a measurement: the smart dimension, what it takes from a click, where it stands, and measuring without writing a value.

What is left to other pages: what a dimension draws, its value field, the scale and how the geometry moves when a value changes, in [`dimension_values_and_scale.md`](dimension_values_and_scale.md).

Back to the [sketch index](README.md).

## The smart dimension

One single tool, which measures what it is shown:

| What is clicked | What one gets |
| --- | --- |
| A trait | Its length, its width or its height, depending on where the dimension is placed |
| Two points | The distance between them, joined or not |
| Two traits that touch | The angle between them |
| A trait then a point | The distance from the point to the line, taken square |
| A point then a trait | The same, the other way round |
| A trait then a sketch axis | The angle with that direction |
| An axis then a trait | The same, the other way round |
| A circle | Its **diameter** |
| A circle then its centre | Its radius |

The first click takes an entity and **already shows what it measures on its
own** — the length of a trait. Clicking a second entity before placing the
dimension transforms it: another trait makes it an angle, a point makes it a
distance to the line. That is what one expects of a dimension called smart, and
it saves having to name the kind beforehand.

An angle between a trait and a sketch axis is read about the **middle of the
trait**: a line running the way the axis runs goes through it, and with the
trait it cuts the plane into four quarters, two acute and two obtuse. The
quarter the dimension is put down in is the angle measured, and the preview
follows the cursor until the click. Which way round the trait was drawn says
nothing. The quarter is chosen then and only then: dragging the dimension
afterwards moves its value, never what it measures. A trait and an axis carry
one **driving** angle between them. Put down again in the quarter it measures,
the tool opens it; put down in another quarter, it lays a **read-only** angle
there, drawn grey like any readout: it shows what that quarter measures and
never drives the drawing. The preview says which of the two the click does.

An angle between **two traits** follows the same rule everywhere. Their two
lines cut four quarters where they cross, and the dimension measures the one it
is put down in, cut by the lines themselves — right beside a trait included.
At a **corner**, the quarters lie between the two traits, between one trait and
the other's prolongation past the corner, or between the two prolongations. A
**T** opens four ways like an **X**, its stem prolonged past its foot. A
prolongation an angle opens from is drawn thin, out to the arc. A corner, like
a pair of traits, carries one driving angle, and any other quarter of it is
laid read-only, the same way.

A dimension from a point to a line reads as if a perpendicular segment came
down from the point to the line. It really is the **line** that is measured,
not the drawn stretch of trait: when the foot falls beyond the end, a thin
trait extends the segment out to it, as on a drawing.

A point beats a trait under the same cursor: it is the smallest target, so
aiming at it is a deliberate act.

### A circle gives its diameter

A plain click on a circle takes its **diameter**: that is the size a hole is
drilled to and the size a round bar is turned to. The radius is asked for on
purpose, by clicking the **centre** next — the only thing a centre can add to a
circle already taken.

### One clicks what is measured, then where the dimension sits

The first click takes the geometry; the annotation **then follows the cursor**,
value included, until the second click puts it there. A dimension dropped by
default over the shape it measures has to be moved out of the way by hand
anyway: better that it arrive where it belongs.

The dimension is placed with the value the geometry already measures, so
**placing a dimension never deforms anything**. It is by typing another value
that the drawing is moved.

The first dimension of a part is the exception, and only while its field is
still open: a value typed straight into it is the value it is placed with, so
it sets the part's scale rather than moving the drawing. Left as it reads, it
is the first value itself — a unit is a millimetre, which is what the ruler
already said — and a value typed into it afterwards moves the drawing like any
other.

### A slanted trait reads three ways

Its length, its width or its height. Which one is chosen simply depends on
**where the dimension is placed**, the two ends of the trait bounding a box:

| Where the cursor goes | What is dimensioned |
| --- | --- |
| Above or below the box | The **width** — horizontal gap |
| Left or right | The **height** — vertical gap |
| Inside the box, or past a corner | The **length**, diagonally |

The preview shows which one before the click. A width dimension is drawn
horizontally, its two extension lines each coming down from its own end: they
are therefore of unequal length, as on a drawing.

All three can live together on one trait — width and height together fix it
completely, and the solver holds them separately: a width leaves the trait free
to slide vertically.

Only a trait **square on an axis** — 0, 90, 180, 270° — is not offered the
choice: its width *is* its length, and two names for one measurement is one
name too many. Everything else, however slightly slanted, has it.

### One measurement, one dimension

Clicking again on what is already dimensioned **reopens the existing
dimension** instead of laying a second one over it. Clicking an annotation
directly does the same, with the Dimension tool as with the Selection tool:
that is the obvious gesture for changing a number already under the cursor.

The two ways of naming one measurement — two traits one way or the other, two
points one way or the other — are brought back to one before being recorded.
Without that, the same dimension would exist twice, in two superimposed copies.

Validating a value that is already the one in force does **nothing**: pressing
✔ twice must not leave two identical steps in the history.

### Where a dimension stands

What is recorded is the position of the annotation **in drawing units**, not in
pixels. A dimension placed somewhere stays there: the old way, an offset in
pixels brought every annotation back onto the shape as soon as one zoomed out.
The automatic dimensions of the trait and the rectangle are frozen the same way
when they are placed.

Only the size of what must stay legible — the text, the arrowheads — goes on
counting in pixels.

### The little reminder trait

A value pulled off to the side, past the ends of the dimension, has nothing
left to say what it belongs to. A **reminder trait** then extends the dimension
line out under the number. Same for an angle whose value has left the opening
of the two traits.

**A trait lying on an axis** is selected by clicking it twice: the first click
takes the trait, the second — which necessarily lands on the same trait — is
read as "and now the axis it rests on". Without that a rectangle drawn along
the axes could never be constrained.

When two things overlap and the wrong one wins, the kind can be forced: the
commands **Cote intelligente**, **Cote point à point**, **Cote de trait**,
**Cote d'angle** and **Cote de rayon** each pin the dimension tool to one
reading. The standard toolbar carries no row for them — they are reached by a
shortcut, or by adding them to the bar from the palette
([configuration.md](../../configuration.md)).

## Measuring without writing

**Mesurer** reads the drawing and puts nothing on it. Nothing enters the
history, nothing is saved, and the part is not marked as modified — a measure
is a way of looking, and it is gone on the next click.

| What is clicked | What one gets |
| --- | --- |
| Two points | The distance between them |
| A trait | Its length |
| A point then a trait, either way round | The distance from the point to the line, taken square |
| A trait then a trait **parallel** to it | The gap between them |
| A trait then a trait that is **not** parallel | The angle they open |
| A circle or an arc | Its radius **and** its diameter |

A distance and a length both carry the reach along the sketch's two axes:
"how much higher" is asked as often as "how far". They are not written as a
list — the three numbers are the three sides of a **right triangle** drawn over
the run, each written on the side it measures. The hypotenuse is the distance;
the two legs are the reaches, drawn in the colours the sketch's own axes wear,
so which is which needs no word.

**A measure is held to six significant figures, and the reader may turn it
down to three** — *Chiffres d'une mesure*, in the viewport preferences beside
the unit. A dimension rounds far harder, because it is a value the drawing is
*held to*: it is typed, and typing 40 has to read back 40 rather than
39.999999999999996. A measure reports what is there instead, and a report that
rounds too hard is how a drawing that has drifted by a hair goes on looking
exact.

Significant figures rather than decimal places, so the precision follows the
size of what is measured: six figures is a hundredth of a micron on a part of a
millimetre and a hundredth of a millimetre on one of a metre. Three is a
thousandth of whatever is being measured, which is where a reading stops
telling a machinist anything new; six is where the arithmetic stops being
trustworthy, a value that has been through the solver and a change of scale
having lost several of the fifteen figures `f64` carries. Rounding happens in
the value and not in the printing, so 1234.5678 to three figures is 1230 —
what three figures means — and not 1235, which is four of them wearing a round
face.

**Every value is shown, and only a reach of nothing at all is left out** — a
trait exactly square to an axis has no second reach, and "0 mm" under its
length says nothing. A reach that is merely small is still true and is still
written.

On a trait a hair off an axis the length and the long reach land on the same
spot. Neither is dropped: the second **steps down onto a line of its own**, so
both stay readable. A number only steps aside for a real overlap — two corners
grazing by a tenth of a point are left alone, since a whole line's jump to
answer that would put the number further from the side it measures than the
graze ever was.

Every number sits on a dark pill, which is what puts it *in front of* the
drawing rather than merely painted after it: over an ellipse or a filled area,
bare text keeps the lines running through its digits.

A circle and an angle are not runs and keep the annotation's own shape, with
their numbers beside it.

All of it is dashed, and in a colour of its own — `measure` in the theme, and
settable like the rest. The one thing a measure must never be mistaken for is a
dimension, which is a promise the drawing is held to.

**One measure at a time.** It goes when the next one starts, on `Échap`, when
another tool is taken, and on any change to the drawing at all — undo, redo,
anything — so it never shows a value that has stopped being true.

It shares the smart dimension's aim, which is why it takes a trait and a point
the same way. Where the two part company is the circle and the pair of
parallels. A dimension has to *be* one value, so a circle gives it the diameter
and the radius has to be asked for by clicking the centre next; a measure has
no such duty and says both at once. And two parallels, which a dimension refuses
because they open no angle, are exactly where a measure has something to say.

**Clicking inside a closed area** reads its surface and how far it is round
it. The area is tinted while the number is up, the way the extrusion tints the
areas it is offered: two shapes one inside the other make it genuinely
ambiguous which was read, and the click takes the innermost one under the
cursor. An area is the largest target there is, so it is tried last — after
everything a click could have been aimed at.

A hole comes out of the surface but not out of the way round: the surface is
the matter an extrusion would make, and the perimeter is the outline one would
cut round. The hole has a perimeter of its own, read by clicking inside it.

Neither number is read off the steps a curve was sampled into. A circle of
radius ten read off its own steps holds under 314 mm² and is under 62.8 mm
round, and the error moves with how finely the drawing happened to sample the
curve — so the answer would be reporting how the tool works rather than what
was drawn. A run of a curve is measured as the curve: Green's theorem for the
surface, and for an ellipse's length the integral that gave the curve its
name, since it has no closed form.
