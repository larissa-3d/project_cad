# Mirror and patterns

Read this page when copying a shape: a copy laid on the other side of an axis, all the way round, or in rows.

What is left to other pages: the areas the copies enclose, in [`closed_surfaces.md`](closed_surfaces.md).

Back to the [sketch index](README.md).

## A copy lands the other side of an axis

The mirror tool lays a second copy of what is held across an axis. It **carries
over whatever the Selection tool was holding** when it was reached for — taking
things and then saying what to do with them is the gesture the drawing already
has, box-select included.

Everything the tool needs stands in **a panel** over the view, from the moment
the tool is taken: the elements, the axis — or a pattern's centre or direction
— the values, then `Valider` and `Annuler`. One slot is **active**, and a
click in the drawing fills that one and only that one: on the elements it adds
an element or takes it back out, and a box adds what it holds; on the axis it
names the axis. The tool never guesses from what was clicked, so an ordinary
trait can be an axis and a construction trait can be copied. Clicking a slot
makes it active, to change what it holds at any time.

A trait clicked into the elements comes **with its two ends**, shown taken
with it, so the user sees the points that will be copied; an end another trait
shares is taken all the same. Clicking the trait again lets go of it and of
those of its ends no other held trait stands on. The box, and a click on a
circle, an arc, an ellipse or a point, take what they took before. The copy
comes out the same either way: a trait always carried its ends with it.

Once a slot is filled the one below it becomes active, and `Entrée` moves down
one slot too: the panel reads as an order of actions, laid out in numbered
steps. Nothing stands below the last slot of the last step — the mirror's
axis, the rectangular pattern's last count, the circular pattern's direction —
so clicking the mirror's axis leaves the panel on it, and `Entrée` there lays
the copy, as « Valider ↵ » does anywhere, if every slot holds something;
otherwise the first empty slot becomes active and is marked. The copy laid,
the tool stays in hand and the panel is emptied. `Échap` and `Annuler` close it without laying anything and
hand what it held to the Selection tool, selected; another tool taken from the
ribbon closes it too, and only the Selection tool keeps the elements.

A value that cannot be used refuses `Valider` and says why; a click in the
drawing still fills the elements or the target.

The panel is dragged by its title and comes back where it was last let go, one
place for every copy tool, kept across restarts.

The axis is **a trait of the drawing or one of the sketch's own two**, never two
free clicks: a trait follows the drawing when it moves, where a pair of
positions recorded once would go on meaning the same two places after everything
around them had moved. A click that is within reach of both a trait and an axis
takes the trait — it is the smaller target, and the one the user drew.

**A copy that would land on its original is not laid.** The trait serving as the
axis lies on the mirror line; a point or a circle centred on that line covers
itself across it; and the point a circular pattern turns about stays exactly
where it is, once per copy. In each case the drawing would be left with two
things nobody could tell apart, and the solver with the same figure to hold
twice. The rule belongs to the copy rather than to any one tool, so the mirror
and both patterns follow it without having to say so.

**The copy comes out as bare geometry** — points, traits, circles and arcs, with
the joins they had between them, and nothing else. No rule and no dimension
follows. A pattern lays the same copy down many times, and carrying
a rule over each time would hand the solver the same figure to hold once per
copy. What that costs: a mirrored rectangle is no longer held rectangular.

A reflection turns the plane over, so a curve's two ends change places in the
copy — otherwise the arc would come back sweeping the long way round.

## The same copy, all the way round

The circular pattern takes the mirror's gesture and turns it instead of
reflecting it: its panel holds what is to be repeated, the point of the drawing
to turn about, the step and the count.

The **count is how many stand there in the end**, the original among them, so
six lays five. The **step is the angle between one copy and the next**, not the
angle spanned in total: a full ring of six is a step of sixty, and half a ring
of six is a step of thirty. Saying it that way composes — the total is the step
times what is left of the count — where a total would have to be divided by a
number the user also typed.

The two fields **open on a quarter turn, four times round** — the ring anyone
draws when they draw one at all — so the first thing typed is a value being
corrected rather than one guessed at.

The centre is **a point of the drawing**, for the reason the mirror's axis is a
trait of it: a point follows the drawing when it moves.

A turn is not a reflection, so a curve keeps its ends the way round it had them;
only the mirror swaps them.

## The same copy, in rows

The rectangular pattern takes that same gesture once more and slides it: take
what is to be repeated, the trait or axis to run along, a step and a count for
that direction and a step and a count square to it.

The **direction is a trait of the drawing or one of the sketch's own two**,
named by a click exactly as the mirror's axis is, and the second
direction is that one turned a quarter. A leaning trait leans the whole grid
with it, which is what a pattern of holes along a slanted edge wants.

Each **count is how many stand there in the end** along its own direction, the
original among them, so three by two is six. A count of one is a direction the
pattern does not run in, which leaves a single row; one both ways is no pattern
at all, and neither is a step of zero, which would pile every copy on the one
before it.

The four fields **open on the room what is held takes up**: each step on the
widest span of the hold, each count on two. The click naming the direction comes
after the fields appear, so the extent along that direction cannot be read yet —
the widest way round is the one number no direction can make too small, and a
lone circle opens on its own diameter. Nothing is read off the cursor for all
that: a pattern is only ever what it was told, the same way the circular one is.

**What a pattern does not do yet**: nothing stops one from running over itself,
and each element is repeated where it stands rather than by the room it takes
up, so two elements far apart open on a step as wide as the gap between them.
A circle and an arc are read as a square around their centre rather than by
their real shape.
