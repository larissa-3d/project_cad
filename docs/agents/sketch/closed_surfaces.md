# Closed surfaces, crossings and construction geometry

Read this page when the tint of an area, the walk that finds outlines, a crossing turned into a point, or construction geometry is in question.

What is left to other pages: copies in [`mirror_and_patterns.md`](mirror_and_patterns.md); cuts of a corner in [`corner_cuts.md`](corner_cuts.md).

Back to the [sketch index](README.md).

## Closed surfaces

As soon as an outline closes, the area it encloses is **lightly tinted**. Four
separate traits become a face, and one sees at a glance whether a shape is
really closed.

A shape drawn **inside another** is tinted more strongly: without that an
outline and the pocket in it would blend into one another. The tint of the
outer area is not taken away underneath — the doubling is the cue. What
**becomes matter** is another matter: an inner outline is a hole there, and two
circles one inside the other extrude to a tube and not a rod. See
[extrusion.md](../../extrusion.md).

Outlines are found as a map finds its countries: one walks along each trait
always turning as tightly as possible, and the walk comes back on itself around
exactly one area. Counting the traits would not do — one and the same side
belongs to two areas when two shapes share it.

The walk reads nothing but the points and the order the traits leave each of
them in, so two traits meeting in mid-air are invisible to it. They are given a
point of their own before the walk starts, one the drawing does not hold and
nothing can take hold of: a shape folded over on itself is tinted as the areas
its crossing actually bounds, a square dragged into a bowtie becoming two
triangles rather than nothing at all. A trait crossing a curve, and two curves
crossing each other, are cut apart the same way.

Two curves laid along each other are **one border**, as on a map: a rectangle
drawn against part of another's side, a side drawn a second time corner to
corner, an arc drawn over part of its circle. Each is cut where the other ends,
and where two pieces join the same two points along the same curve only one of
them enters the walk. Kept both, they would be a sliver of no width, and the
walk would step across it into the shape next door and tint the two as one.
Both curves name that border, and either one answers for it: a shape raised
against its neighbour keeps its matter when the neighbour is erased. A circle
drawn twice on one centre is one loop the same way, and so is an ellipse whose
two axes reach alike laid on a circle. Two corners standing in one place
without being one point are one vertex of the walk (#494): a rectangle's two
generated corners are always new points, and one landing on a point already
drawn joins it there. The drawing keeps both points; only the walk welds them.

The walk is made **once per state of the drawing**: a sketch keeps its areas and
its crossings against a print of everything the walk reads. A field the walk
starts to read has to enter that print, `print_of_what_is_walked`
(`crates/sketch/src/sketch/walked.rs`), or the areas of the drawing as it was
are shown. It is not the print the settled points are kept against: that one
leaves out construction and corner cuts, and this one the rules and the values.
What reads the areas at every frame asks for `shared_regions`, which copies
nothing.

### The matter in front stops hiding the drawing

The part is drawn whole in the 3D view, and the solid is the only geometry that
writes depth — so while a sketch is open, anything standing between the eye and
the sketch plane hides what is being drawn. One draws inside the part without
seeing what one draws.

So the body is **cut by the plane of the sketch**, and only the far side is
drawn. What lies behind stays: that is what one draws against, an edge to line
up with, a hole to centre on. Hiding the body altogether would trade one problem
for another.

The plane is the sketch's, never the camera's, so it holds in an oblique view
too. Which of its two halves counts as *in front* is the one question the camera
answers: the same matter is in the way from one side and out of the way from the
other. The face a sketch was started **on** lies in the plane itself, and stays.

How the matter in front shows is chosen with « Matière devant » in the view
bar, a menu of its three states: « cachée », the cut above, the state a sketch
opens in; « transparente », the half in front drawn see-through; « opaque », the
body drawn whole. Put back on the ribbon from the preferences,
« Matière devant » steps round the same three.

The cut is a way of looking. No operation enters the history, the `.lpart` is
unchanged, and closing the sketch puts the whole body back. Nothing is put back
to close the surface where the plane went through — the body reads as open,
which is what a section view (#193) will be for.

### A crossing becomes a point

The division tool turns a crossing into something the drawing names. One click
where two curves run through the same place lays a point there and cuts each of
them in two, so the place can be dimensioned, constrained and dragged like any
other vertex. Traits and arcs are both cut; the pieces are left loose, neither
held collinear nor held concentric, exactly as a trim leaves them.

A **circle** running through the crossing stops the whole division. A circle has
no ends: one point divides it into nothing at all, and the two points a division
of it would need are another gesture. Cutting the traits and leaving the circle
round would say something nobody asked for, so nothing is cut and the tool says
so.

### Construction geometry

The **Construction** toggle, next to the drawing tools, marks the next shape a
tool places as construction: still real, still draggable, still solved and
snapped onto like any other trait or circle, but excluded from the area of any
region it sits inside or across, drawn dashed to say so. It stays pressed
across shapes — off again is a second click — the same way a circle mode
stays chosen until another is picked.

It is there to help build a profile without becoming part of it: a
symmetry line, a construction axis to dimension an angle against, a helper
circle to centre a pattern on.
