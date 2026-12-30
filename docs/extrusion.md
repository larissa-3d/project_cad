# Extrusion: from the drawn area to a volume

See also: [sketch](sketch.md) · [history](history.md) ·
[rendering](render.md) · [architecture](ARCHITECTURE.md)

## How it goes

1. One draws a sketch and clicks **Terminer**. The sketch does **not** need to
   be entirely constrained: what is there is what gets extruded.
2. The bar switches by itself to the **Extrusion** category, offering the two
   tools. That is where the wish to extrude arrives, rather than having to find
   the tool afterwards.
3. One chooses **adding matter** or **taking matter away**.
4. One clicks **one to n closed areas** of the drawing. A second click on an
   area already taken removes it.
5. One gives a height in millimetres, possibly the other way round, and
   applies.
6. The view swings to a slant: seen head-on from its own plane, a prism looks
   exactly like the drawing it came from.

The two tools are the same work: they differ only in what they do with the
volume at the end.

## Straight or a revolution

The same pair of tools builds the volume in two ways:

| Shape | What one gives |
| --- | --- |
| **Straight** | A height, in millimetres. The matter goes perpendicular to the plane. |
| **Revolution** | An angle, in degrees, and an axis. The area turns around that axis. |

The axis is either one of the two axes of the sketch, or **a trait one has
drawn oneself**: in revolution mode, clicking a trait takes it as the axis. A
trait is a far smaller target than an area, so it is offered first.

A full turn closes on itself and has no ends; a partial turn is closed at both
ends by the profile itself.

An area **astride the axis** would pass through itself while turning. It is
cut along the axis first, each side is turned on its own, and the two are
joined: the matter one side turns into the other simply merges with it. That
is what already happens when the axis is a drawn trait, which splits the area
into two areas the user picks; a construction trait, the axes of the sketch
and the line a trait runs along past its ends split nothing, so the turn cuts
the area itself (#533).

A corner within a thousandth of the area's reach from the axis, on either
side, is taken as on it: the solver leaves such hairs when "Colinéaire" lays a
side on the axis, and turned where they stand they would leave a slit.

## What an area is, and why the tube works

An area is a closed outline **minus what is drawn directly inside it**. Two
circles one inside the other therefore give:

| What one clicks | The area obtained |
| --- | --- |
| The ring (the light tint) | The tube: the middle stays empty |
| The middle (the deeper tint) | The inner disc alone |

That is exactly the rule "one selects the area of the same colour": what is
tinted one shade is one area, what is tinted more strongly is another. What is
drawn **inside a hole** is matter again, and forms an area of its own.

Shapes drawn inside an area that **touch each other** — two windows sharing a
side, part of one, or a corner — leave it **one** opening, not two: where the
areas directly inside it touch, the outside they make together is what it is
hollow of. Raised, the frame has no wall standing between the windows (#540).
A trait merely joining two windows leaves them two openings, and stands no
wall of its own.

The chosen area is filled on screen with the colour of the matter it is about
to become — green for an addition, red for a removal — holes included, so what
is shown solid is exactly what will become solid.

### Cutting up an area with a hole

A ring cannot be cut into triangles as it is: no walk leaves both the hole
empty and the outline closed. A **corridor** is therefore dug from the hole out
to the outline, and walked down one side and back up the other. The two edges
of the corridor coincide: it has no area, and the face is unchanged.

## An area is named by a point, not by its rank

The recorded operation does not keep "the second area" but **the position
clicked**. A rank would move as soon as something else is drawn in the sketch,
and the extrusion would silently start applying elsewhere. On replay, the area
is found as the one containing that point — the innermost if there are several.

It is the same principle as for the points of a trait
([history.md](history.md)): the decision is taken at the click and kept.

## Adding and taking away matter

The part is **one single volume**, not a pile of pieces: a pocket dug in a
block must really be a hole in that block.

A part is computed by the **exact kernel**: a profile of
straight runs and arcs, holes included, is raised on its true planes and
cylinders, then joined or cut exactly. A circle raised is a cylinder, not
forty-eight flats inscribed in it, and its volume is the arithmetic's. How it
decides, and what it cannot do yet, is [exact-kernel.md](exact-kernel.md).

Every part is computed by the exact kernel: an area bounded by an **ellipse**
is raised on its elliptic wall since #571, and a **revolution** of straight
runs or of arcs turns into cones, spheres and tori, an arc since #576. There
is no other kernel to take a part over; the polygon one the flats were, a mesh
and a binary space partition, was removed by #579.

### A step the exact kernel declines

Some steps the exact kernel does not build yet — a radial hole in a cone, two
cylinders at a skew angle where they actually cross. A hole drilled through a
slanted face, a shaft cut at a slant or a flat milled on a chamfer are built
since #552: a plane meets a cylinder or a cone at any angle along a conic. It
then
declines rather than hand back a solid it cannot vouch for, and the step is
**broken**: the part stands as it was before it, the notice says the kernel
cannot build that operation yet, and the part tree marks the step. There is
no silent fall back to another kernel, which would hide exactly what the kernel
still cannot do. Faces that stand at a slant without touching are not a
decline: a hole bored square into one side of a hexagonal prism is cut.

When several areas are extruded together, they are first joined into one single
tool, then applied at once: two areas extruded together must behave as one
shape.

### From a copy set square

An outline held tangent is left by the solver a hair off tangent, which no eye
sees and which the kernel reads as a corner. So the areas of a step, and the
trait it turns about, are read on **a copy of the drawing** whose arcs stand
truly tangent to the traits they share an end with; the drawing itself does not
move (#1407). The matter may stand a few thousandths of a millimetre off the
drawing on a part of a hundred, never more than a twenty-thousandth of it.

- The copy is used only where it encloses the same areas, in the same order, as
  the drawing. Where the kernel declines it, alone or against the part, the
  drawing as it stands is tried, and a refusal is of that one.
- Two steps on one drawing share their walls exactly: everything reached from an
  area through shared borders is squared with it, and always the same way. Two
  steps may stand that hair apart in one case only: the kernel, or the areas
  enclosed, took the copy for one and the drawing for the other.
- The panel shows the matter alone. Where only the part makes the kernel decline
  the copy, the step is made from the drawing, a hair from what was shown.

## The direction

The matter goes along the **normal of the plane** of the sketch. The *Sens
inverse* box pushes it the other way; that is often what is wanted for digging,
since the matter is not always on the side the plane points at.

A removal that meets nothing says so, instead of letting one believe the tool
is broken.

## The scale

The height is given in millimetres, like the dimensions. It is converted into
world units with the scale of the document.

**A depth typed before anything was measured is the part's first value**, and
fixes a unit at a millimetre: there is nothing drawn for it to be read against,
the way a length on the drawing is. Every value after it — a dimension on the
sketch the matter stands on included — is a rule the drawing gives way to, so
the plate keeps the depth that was typed for it. The step of a rectangular
pattern follows the same rule; an angle, a revolution's or a circular pattern's,
says nothing about size and sets nothing.

Which value came first is asked in the order things were **typed**, and that is
not the order the history replays in: a dimension on a sketch replays with that
sketch's step, so one typed long after an extrusion still reaches the part
before it. The question is put to the history before a single operation runs.

## Sketching on a face of the part

Once there is matter, **its flat faces are sketch planes**. Choosing a plane
offers them first where they are, and the three origin planes stay available
everywhere else — they fade visually so as not to hide the part.

The face on top wins over the three planes rather than "the nearest to the
camera": the origin planes are infinite sheets crossing the part, and the
nearest would almost always be one of them.

A whole face lights up together: it is drawn as many triangles, a curved wall
more than any, and lighting only the one under the cursor would read as
choosing a fragment. A curved face offers no plane, and a click on it starts
nothing.

The origin of the sketch falls where the origin of the world projects onto the
face, and the view settles on the spot clicked. A sketch laid on a face is
recorded with **its complete plane**, not with a reference to the face: if the
part changes afterwards, the drawing stays where it was made rather than
following a face that may no longer exist.

## Why the application used to close

History, from the polygon kernel the flats were, which #579 removed. A case met
in use: a cylinder of revolution, then a pocket dug into it from its own face —
the application closed all at once, with no message, and not always. The cause
was a binary space partition that sorted faces by the plane they lie on, and in
`f32` a triangle could come back on both sides of its own plane, be cut in two
and start again without end. The exact kernel has no partition of space, and
its tolerance is one share of how far the body reaches
([exact-kernel.md](exact-kernel.md)).

## What is still missing

- No "up to the next face" and no "through everything": only a height, or an
  angle, given.
- No draft and no sweep along a curve.
- A sketch laid on a face does not follow that face if the part changes: it
  stays on the plane where it was made.
- An extrusion cannot be edited afterwards: one has to go back in the history
  and do it again.
