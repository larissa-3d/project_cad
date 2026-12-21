# Constraints: the rules a drawing holds

Read this page when a rule between parts of a drawing is in question: the constraints, how they are held, the size of a circle as an unknown like any other, the marks, and the 0°, 90° and 180° rules.

What is left to other pages: which rule gives way first, in [`what_gives_way_first.md`](what_gives_way_first.md); how the drawing shows what is settled, in [`drawing_state_colours.md`](drawing_state_colours.md).

Back to the [sketch index](README.md).

## 0°, 90° and 180° are rules

An angle of exactly 0° or 180° says two things run the same way, and 90° that
they stand square: that is « Parallèle » and « Perpendiculaire », with no
number to them (#537). Typed into an angle, those three values lay the rule
**in place of** the dimension:

- against a sketch axis, 0° and 180° lay « Parallèle » to it, 90°
  « Perpendiculaire »;
- between two traits — at a corner, in a T, crossing or apart — 0° and 180° lay
  « Parallèle » between them, 90° « Perpendiculaire », in the order the angle
  was clicked;
- in the angle of a trait drawn at a typed angle, read against its arm, the
  rule is to the horizontal axis, and the arm goes with the dimension;
- a trait **drawn** at 0°, 90° or 180° typed gets the rule straight away, with
  no arm and no angle: to the horizontal axis when drawn from no trait, to the
  trait before when drawn on from one. -90°, 270° and 360° hold it along the
  same line as 90° and 0°. A trait drawn from an axis, along it, keeps
  « Colinéaire » to that axis.

The dimension goes, and the rule shows its mark. It is one step, named after
the rule, and one undo gives the dimension back. To get 5° afterwards, delete
the rule and dimension the angle again.

Only those exact values, typed as a plain number: 0.01° or 89.99° is an angle
someone meant and stays a dimension, and so does a value written from a
variable — « pente » worth 0 — which would otherwise lose its link with it, or
a calculation like « 45*2 ». Between two traits such a value is still refused,
as 0° and 180° always were for a dimension there. A rule that cannot hold is
refused like any rule (#467), and the dimension keeps its value.

Once the rule between two traits apart is deleted, they still run the same
way, and the dimension tool refuses an angle between them: one has to be moved
first.

The option « Poser une règle pour 0°, 90° et 180° », in the « Esquisse »
section of the settings, is on by default. Turned off, those values are
dimensions as before, in the field and in the line tool alike — and a trait
drawn at 0° typed gets an arm lying along it, with an angle of 0 the part
refuses.

## The constraints

A dimension says **how much**; a constraint says **how**. Both take freedom
away from the drawing and count the same when it comes to knowing what is still
free — they are kept apart only because one carries a value the user types and
the other does not.

The **Contraintes** menu, in the « Cotes et contraintes » group, offers nine:

| Rule | What is clicked | What it holds |
| --- | --- | --- |
| **Perpendicular** | Two traits | They stay square |
| **Parallel** | Two traits | They keep the same direction |
| **Equal** | Two traits, or two circles | The second takes the size of the first |
| **Coincident** | A point and a trait, a point and a curve, or two points | The point stays on the line, or on the curve — an arc on its whole circle; two points become one |
| **Collinear** | Two traits, or a trait and an axis of the frame | They rest on the same line |
| **Tangent** | A circle and a trait | The trait grazes the circle, and the contact point is placed |
| **Midpoint** | A point and a trait | The point stays halfway along |
| **Fixed** | Anything: a point, a trait, a circle | It no longer moves from its place (its size is not fixed for all that) |
| **Concentric** | Two circles | They share one single centre |

The order of the clicks does not change the rule: a point and a trait make the
same coincidence either way round. What counts is **what** was clicked, so the
rule is built from the types gathered. The order says only which of the two
stays while it lands — [`what_gives_way_first.md`](what_gives_way_first.md) has it.

Between the first click and the last, **what the rule has already been shown is
drawn in a colour of its own**, set in the appearance settings like the rest.
It is not the colour the cursor paints under itself: an element already taken
would otherwise read as one the next click is about to take, which is the one
thing that cannot be told apart by trying. An axis of the frame shown to a
**Collinear** is drawn out past the whole drawing, so that it reads as an axis
rather than as one more trait. All of it goes when the rule lands, when the
tool is left, or when `Échap` empties what was picked.

**One exception: equality.** The first trait clicked is the one whose length
suits; the second comes to take it. A rule that moved both would leave neither
at the size asked for. A corner the two share does not move either, otherwise
stretching the second would twist the first.

What is **fixed** is drawn in a colour of its own, configurable like the
others: what no longer moves must read at a glance, not be guessed at by trying
to move it. Fixing a trait holds both its ends; fixing a circle holds its
centre and that alone, its radius staying free.

Two of them are not rules but **merges**: two points brought to coincide, and
two circles brought onto a single centre. Holding them at zero distance by an
equation would leave two superimposed points for ever — exactly what the
drawing does not want.

### How they are held

Each becomes one more equation in the same system as the dimensions:
perpendicularity and parallelism are a dot or cross product to cancel, equality
a difference of lengths, coincidence a distance to a line, the midpoint two
equations — being in the middle is two assertions, not one.

**Fixed** falls outside the solver: it goes through the pins, a fixed point
simply having nowhere to go, like the origin point.

### The size of a circle is an unknown like any other

The system counts two unknowns per point **and one per circle**. A circle held
against a trait gives on its size as readily as on its place, and a rule that
could only move it would have to be broken to grow it.

That is what makes three things work at once:

- pulling a corner of a triangle **grows its inscribed circle** instead of
  leaving it askew;
- changing the size of a tangent circle **slides it** so it goes on touching,
  instead of waiting for the next gesture;
- dimensioning the distance from the centre to the line is **a real dimension**,
  which drives the drawing. As long as the radius was not an unknown, the rank
  analysis saw it as identical to the tangency and laid it down read-only.

Radius, diameter and equal radii have therefore become ordinary equations, and
the two passes that caught them by hand have gone.

A rule disappears by itself when what it talks about is deleted.

### The marks

Each rule writes its mark (`|_`, `//`, `=`, `+`, `--`, `T`, `1/2`, `X`) **on
each of the things it holds**: pointing at one of them says what it is caught
by. A parallelism therefore places one on each trait, and not a single one
between the two.

The right angle is the exception: its mark goes **in the corner**, the only
place where it reads as an angle rather than as a note about two traits. A
tangency likewise goes **to the contact point**: the three tangencies of an
inscribed circle would otherwise all land in the same place.

Each mark sits in a **small box, 18 points across**, standing **clear of the
traits** through the place it marks — beside a trait, inside the corner of a
right angle, clear of the corner's own vertex too — so that a click on a trait
or on a vertex is the trait's or the vertex's, not the rule's. A right angle's
box stands inside its corner, on the bisector, as near the corner as clearing
both sides allows; a corner too sharp to hold it takes it outside.

Several rules can hold the same spot — a midpoint and a perpendicularity, for
instance. Marks that would land on one another are therefore **spread side by
side**.

They follow the drawing **during** a move, like the values of dimensions: read
off the recorded drawing, they lagged behind and only caught up on release.

A rule is **taken by its mark**, as a dimension is taken by its value: pointing
at the mark lights it, a click takes the rule alone, `Cmd`/`Shift` adds it, and
`Suppr` erases it. The mark answers on the surface it is drawn on and no
further — just beside it is the trait, whose middle would otherwise become hard
to reach. One function says where each mark is written, side-by-side shifts
included, and both the painter and the click read it, so a mark is found where
it is seen. A rule has no value, so nothing opens.

The symbols of technical drawing — ⊥, ∥, ½ — are not in the fonts shipped with
the interface, and a mark that comes out as an empty box says less than
nothing.
