# Corner cuts: chamfers and fillets

Read this page when a corner is cut or rounded: a corner cut off straight, rounded off, what a cut draws, a cut that does not fit, and several cuts on one point.

What is left to other pages: cuts in groups, changed in place or hanging on others, in [`cuts_in_groups_and_changes.md`](cuts_in_groups_and_changes.md).

Back to the [sketch index](README.md).

## A corner is cut off straight

The chamfer tool takes a corner two traits share and draws a straight line
across it. Neither side is trimmed: the corner stays a point where two whole
traits meet, and the cut only says what is drawn there instead of it — see
"What a cut draws" below (#617).

Where the mode measures from no side, a click on the corner's point names it
whole; a click on one of its traits names half a corner, which the next click on
the other trait completes. A mode that measures from the first side has no side
to measure from when a point names the corner, so it asks for the two traits one
after the other. One gesture can take several corners, and the values typed
apply to all of them, `Entrée` laying them together. What is taken off each side
is typed in the fields that open — nothing is read off the cursor, because
there is nothing being dragged.

Three ways of saying it, chosen alongside the tool the way a circle's five
constructions are:

| Mode | What is typed |
| --- | --- |
| Equal | One distance, taken the same way along both sides |
| Distance and angle | A distance along the first trait clicked, and the angle the cut leaves it at |
| Two distances | A distance of its own along each side |

The angle is read where the cut meets the first side, between the cut and the
trait itself running to the corner — the angle of the triangle the cut closes.
The corner's own opening and what is left of half a turn give the third, which
is what fixes the second distance.

The values are not left in the drawing as dimensions. The cut is one thing —
the corner, its two sides and the shape — and writing its numbers down beside it
would add rules nobody typed. They are written by the canvas beside the curve,
where they are read and not solved: « 5 mm × 5 mm » or « 5 mm × 45.0° ».

Nothing the corner already carried is disturbed: a length or an angle read from
it is read on the whole sides it always was.

## A corner is rounded off

The fillet takes the same corner as the chamfer and draws a curve across it
instead of a straight line. One value, the radius. The arc meets each side where
the corner's own opening decides — a sharp corner gives ground farther out than
a square one for the same radius, which is why a radius can fit a right angle
and not fit next door.

No tangency is laid and no dimension either. Both sides stay whole, and the arc
is worked out from them and the radius each time the drawing is read, so it
cannot come loose from what it touches: it is tangent because it is computed
that way, never because a rule holds it. The radius is written beside the curve
as « R10 mm », in millimetres read off the drawing's scale.

What a cut draws, when it fits, when it does not, and what every other gesture
and tool makes of a cut corner is the same for both shapes, and is what follows.

## What a cut draws

A fillet or a chamfer is a **property of a sharp corner**, not a piece of the
drawing: the corner point, its two sides in the order they were clicked, the
shape with its value, whether it is construction, and the group it was laid
with. The first side clicked is the one a chamfer measures from.

Nothing about it is solved. The solver holds the corner and its two whole sides
as it would have without the cut; every time the drawing is read, what is drawn
is worked out from the corner, its sides and the value — where the cut meets
each side, then the arc or the straight cut between them
(`Sketch::drawn_cuts`). A gesture on a cut corner is therefore exactly the
gesture on a sharp one: dragging the corner point, a side or a free end, typing
an angle between the sides, laying a rule or a length moves the corner as it
always did, and the cut follows, still the same value, its arc still tangent to
both sides or its cut still taking the same distances.

The cut stands in the angle under 180° between its two sides. A drag taking the
angle through 180° does not turn the cut inside out: it moves round to the other
side of the corner.

The areas read the drawn geometry and not the sharp corner. Each straight trait
is laid from its visible part, and the curve of every cut that fits and is not
construction is added to the area under `CurveId::Corner`. An area's name leaves
the cut out and keeps the sides, and the curve of a cut that took a whole side
answers for it: matter raised from a rounded plate stays raised when its
fillets stop fitting, and when they meet into an obround. The extrusion profile
follows from the areas, so an arc raises an exact cylindrical face and a chamfer
cuts a flat one.

On the canvas each side is solid where it is still drawn, and thin and dashed up
to the sharp corner; the curve of the cut is drawn where the corner was, with
its value beside it — « R10 mm », « 5 mm × 5 mm » or « 5 mm × 45.0° » — and in
the refusal colour while it does not fit. A press on the curve takes the cut
whole (`Selection::Cut`), and dragging it drags the corner point from afar: the
corner moves by what the hand moves, keeping its distance, and the magnets pull
where the corner goes rather than the hand. A cut held or
hovered is lit in full, and every cut laid with it faintly: the group reads at
a glance, and the one `Suppr` or « Inverser les côtés » acts on stands out. A
press on the value takes the cut too, except on the dot of a point, which stays
the point's. The ends and middle of a cut are snaps, and so is the centre of a
fillet.

## A cut that does not fit

A cut fits when each side has room for what it takes, together with what the cuts
drawn as the outline at the side's other end take. Two cuts on the same end of a
side — the side rounded with two other traits of the point — overlap rather than
add up: the larger is what that end gives. A cut in construction takes nothing
from the outline, so it holds no other cut back. Room is measured along the whole trait: a side
too short, two cuts overlapping on one side, or a corner so nearly straight or
so nearly shut that the cut would reach past the sides, and the cut does not
fit.

Nothing is refused for that. A cut that does not fit is still laid, and drawn in
the refusal colour where it would be; the outline, the areas, their tint and the
extrusion take the sharp corner instead, until the drawing makes room and it
fits again. Nothing is blocked: « Ajout de matière » raises the sharp corner,
and a drag or a value that gives the side room brings the cut back. Two cuts
meeting exactly on one side are allowed — a rectangle twenty high rounded to ten
at both ends is an obround.

A corner standing exactly straight, or folded exactly shut, gives the cut no
place to be drawn at all: the corner stays sharp, and the cut waits, drawn
nowhere, until the corner opens or closes again.

The tool does not lay a value too big. `Entrée` applies nothing, the message bar
reads « Trop grand pour ce coin : la plus grande valeur qui tient est proposée,
Entrée pour l'appliquer », and the field takes the largest value that fits —
every length cut down by the same share, an angle kept. A second `Entrée` lays
it.

The sketch itself refuses a cut only when the two traits do not end at one point,
or one of them is an ellipse's axis. A corner already cut is cut again, the new
cut in place of the old. A value too big is laid like any other: it is a cut
that does not fit, not a refusal.

## Several cuts on one point

Every pair of traits meeting at a point is a corner of its own, with its own cut
and its own value: three traits leaving one point can have the top one rounded
with the middle one and, by another value, with the bottom one, across the
middle one. A corner is told from another by its two traits, not by its point
(`Sketch::cut_standing_between`, `Sketch::cuts_standing_at`); cutting a pair
again replaces that pair's cut alone. The tool still asks for the two traits on
such a point, and takes two pairs of it in one gesture as two corners; a click
on the point lets go of neither, since it cannot say which pair is meant, and
asks for the traits instead.

A trait shared by two cuts shows from the tangent point nearest the corner, and
the other cut joins it further along, where it meets it. Two arcs of the same
point may cross: they are two curves of the drawing like any others, and the
areas around them hold every closed place once. The place they close against
the shared trait is bounded by the same curves as the area beyond them, and is
told from it by the place pointed at, as the two halves of a circle a chord
cuts are (#345). A cut held lights the hidden
stretch of its own two sides only.
