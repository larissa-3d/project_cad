# Soundness of a drawing: the drawings and their drags

Read this page to know which drawings a campaign draws, and the values, rules and drags it applies to them.

What is left to other pages: the rules, in [`soundness_rules.md`](soundness_rules.md); running a campaign, in [`soundness_campaigns.md`](soundness_campaigns.md).

Back to the [sketch index](README.md).

## The drawings

`random_sketches/drawing.rs` draws a list of gestures from a seed, with every
tool of the sketch mode:

- **drawing** — a chain of traits closed or left open, a rectangle, a circle,
  an arc, an ellipse, half an ellipse, a lone point, each of them now and then
  as construction geometry;
- **changing** — a fillet, a chamfer, a mirror, a circular and a rectangular
  pattern, a division at a crossing, a trim, an erasure.

In the free mode, that is all: no value, no rule and no dragged point — a
mirror's own symmetry aside, which it promises in every mode. The other modes
add them, below.

A gesture acts on what lies **at a place** rather than on an index, the way a
click does, and `random_sketches/laying.rs` lays it the way its tool does
through `larissa_part` and the application: a click landing on a point reuses it,
one landing on a curve is held there, a rectangle's two other corners are
always new points, a circle keeps the point its radius was given at, the
ellipse tool by its ends draws only the half on the side of the rise. Nothing
is solved afterwards. Undo lives in `larissa_part`, out of reach here; #448's part
campaign holds it.

A drawing in general position does not break, so the generator leans towards
where it does. Corners sit on a lattice of round numbers, so that sides land
along each other on their own. Half the shapes are drawn from one already
there: from its corner, along its side, inside it against its edge, standing on
it, sharing a side, about its centre, with a radius that makes two circles
touch, inscribed in a rectangle. Some drawings close nothing. Now and then a
coincidence is **missed by a hair** — from five times the distance under which
the drawing calls two places one, read forty times the drawing's unit out from
the origin, further than the places a hair is drawn at, up to a thousand times
that, never finer. `the_generator_draws_with_every_gesture` holds the *never
finer* on every pair of places its drawings are drawn through. Some drawings
are thirty times larger, where a tolerance taken in absolute units stops
holding.

## Values, rules and drags

A dimension typed, a rule laid and a point dragged are what make the solver
move a drawing, and a drawing it moved has promised something: the value it was
typed, the rule it was given, the green of a piece given all it needs (#501).
They are drawn in one of four **modes**, chosen when the campaign is launched:

| Mode | `CAO_FUZZ_MODE` | What each drawing gets besides what it draws |
| --- | --- | --- |
| Free | `free`, or nothing | nothing: #500's drawings unchanged, held to #500's rules and to a mirror's symmetry |
| Random mix | `mix` | its own three shares, each nought, the whole, or a step between: of the dimensions it could take, of the rules it could take, and of its pieces made entirely constrained; and up to two drags |
| Fixed shares | `shares` | the same three percentages for every drawing, given as `CAO_FUZZ_SHARES=dimensions,rules,constrained`; and up to two drags |
| All constrained | `constrained` | every piece made entirely constrained, and nothing else |

A mode the campaign does not know, or shares that are not three percentages,
stop it before the first drawing. The same seed in the same mode is always the
same case, and in the free mode it is the drawing `drawn` gives: what a mode
adds is drawn from a stream of its own and laid after the drawing
(`random_sketches/modes.rs`, `asking.rs`).

**What a drawing could take** is read off it once drawn: a length for each
trait, an angle at each corner and to an axis, a diameter or a radius for each
circle, a radius and a sweep for each arc, a distance from the origin for each
lone point; and for rules, every one the constraint tool lays — perpendicular,
parallel, equal, collinear, between two traits or against an axis; equal radius;
concentric; a point on a trait, a circle, an arc or an ellipse, or onto another
point; tangent; midpoint; fixed. A drawing is offered a handful of each, picked
at random, so that the solver's time on a large drawing stays the gate's to
spend. A value is drawn **around what the drawing measures** at the moment it
is typed: most of the time that measure or near it, so that the drawing moves
more or less; now and then one it cannot take.

**A piece** is a group of curves joined by their points and by what holds a
point on a curve, the origin joining none. **Made entirely constrained**, it is
given what [`drawing_state_colours.md`](drawing_state_colours.md) says it takes to turn green — attached to
the origin, its shape values, which way round it lies — in that order, each
kept only when it takes some freedom away (`random_sketches/greening.rs`). The
values are what it measures, so it turns green where it stands. It is written
as one gesture, the piece's places and what it was given, which a case shrinks
whole or not at all. A piece whose points the sketch does not all call
settled, or one of whose circles can still change size, claims nothing — when
it is drawn, and again when the case is played: a case shrunk out of a value
the piece leaned on, the angle that said which way a rectangle lies, makes no
claim. Played, it claims green only while every one of what it was given is
still laid and taken and its places still name one piece of the drawing. The
whole drawing is asked whether it is fully constrained once every piece of it
claims green, and never while it holds nothing but its origin.

**A drag** is a press at one place let go at another, with nothing selected:
a point is moved, the centre of an arc or an ellipse carries its curve, and a
press on no point pulls the side or the curve under it — across, a side
travels and a curve is drawn to another size; along, the shape turns.

Each is written as **the clicks that reach it**, like every other gesture, and
`random_sketches/holding.rs` lays it the way the application and `larissa_part`
do. The dimension tool reads its clicks as the smart dimension does — what is
picked, refined by the next click, put down by the last — and the value typed
into it is refused at nought or less but for an angle to an axis, kept as a
readout when it says nothing new, and refused with the drawing put back when
the solver cannot honour it. The constraint tool picks what the application
picks and lays what `rule_intent` makes of it: a rule already carried is not
laid again, two points brought together are joined. A unit of the drawing
stands for a millimetre: the first value a part is given fixes its scale in
`larissa_part`, out of reach here.
