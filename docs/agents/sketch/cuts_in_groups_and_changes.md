# Cuts in groups, changed in place, and what hangs on a cut

Read this page when a chamfer or a fillet is changed, grouped, or leans on something: construction, groups and what a cut meets, a cut changed in place, and what hangs on a cut.

What is left to other pages: laying a cut down, in [`corner_cuts.md`](corner_cuts.md).

Back to the [sketch index](README.md).

## Construction, groups and what a cut meets

A cut laid while the **Construction** toggle is on is drawn dashed and leaves
the outline sharp, as any construction geometry does. The toggle decides when
the cut is laid, whatever its sides are, and the cut keeps it.

Several corners laid by one gesture form **one group with one value**: they
change together through the variable the value was written from, and one undo
takes the whole gesture back. An equal chamfer is one value.

A side divided or trimmed after the cut keeps its cut on the piece that still
runs into the corner, however that piece is dragged afterwards. A cut whose
corner or either side is erased is gone for good: a trait drawn again from the
corner later is a corner nobody has cut. « Symétrie » and the two patterns cut the copy of a corner whose two sides
are copied, in a group of its own. Compaction lays every cut again, one
operation per group.

The values live in the drawing's units, as its points do; the history records
millimetres and converts on the way in, in `Operation::Fillet` and
`Operation::Chamfer`, each carrying whether the cut is construction. The first
cut a part is given fixes its scale, as any first value does. A cut names its
corner by its point where that point is enough, and by its two traits where a
mode measures from the first; either way the corner is read from the drawing on
replay, so the drags recorded after it do not drift.

A value that no longer fits on replay — a variable it was written from having
changed — leaves the step built and the cut drawn as not fitting. The drawing
can be given room again, and the cut comes back.

## A cut is changed in place

A cut laid is changed where it stands (#618). Each change is one step of the
history, taken back by one undo.

**Its values.** A double-click on a cut, or on the value written beside it,
opens its values again, in the tool that lays its kind: « Congé » for a fillet,
« Chanfrein » in the cut's own mode for a chamfer, every corner laid with it
taken, each field holding what it was written as — the formula of the
variables it follows, or the number to its last digit. `Entrée` lays the new values on the whole group in place, and the
history says « Congé modifié » or « Chanfrein modifié ». A value too big is held
back with the largest offered, as when the cut was laid. « Cote de rayon »
pointed at a fillet opens the same values rather than laying a second radius
beside them.

**Its kind or its mode.** Clicking a corner already cut with « Congé » or
« Chanfrein » cuts it again: what it carried is taken off and the new cut stands
in its place. A corner of a group cut again on its own leaves the group with
its new value; the corners of a whole group retyped in the same kind and mode
— a chamfer's sides named in the order it measures them — are the values
changed in place instead, each cut keeping its sides and whether it is
construction. The preview shows whichever of the two `Entrée` will do.

**Taken off.** `Suppr` with a cut selected takes it off: the corner is sharp
again, its sides whole up to it, and the cuts laid with it stay.

**Its sides.** « Inverser les côtés » shows in a small panel at the top left of
the view, titled « Chanfrein » in the look of the step panels, while one
chamfer in two distances or in a distance and an angle is selected: what one
side gave, the other gives. « Fermer » on that panel lets go of the chamfer. A
fillet and an equal chamfer read both sides alike and offer nothing to swap.

**Construction.** « Construction » with a cut selected switches that cut alone
between construction and the outline. The toggle switches nothing else while a
cut is held, and switching a side does not touch its cut.

« Mesurer » reads a cut as what it draws: a fillet's radius, a chamfer's cut as
a straight run. A press near where a cut meets its side takes whichever of the
two passes nearer, for the selection, the dimension tool and the measure alike.

A trim or a division hands a cut on the side it cuts to the piece left at the
corner; a cut taken off or replaced before it stays as it was.

## What hangs on a cut

A cut's points — the centre of a fillet, and the two places a cut meets its
sides — are drawn as points, in the colour of their cut: red while it does not
fit. They are aimed at like any point, and anything can hang on them (#620):

- a trait drawn from one, or a circle drawn on a fillet's centre;
- a dimension from one — « Cote point à point » between a rounded side's free
  end and its tangent point is how the visible part of the side is
  dimensioned, « Cote de trait » measuring up to the sharp corner;
- a « Coïncidence » between a point and one of them;
- a point laid on the curve itself, with the Point tool.

None of them is a point of the drawing until something hangs on it, so a cut
nothing hangs on costs the solver nothing. Once something does, a point is laid
there, held by a rule that works the place out again from the corner, its two
sides and the value. What hangs follows the cut wherever the corner, the sides
or the value take it — and pulled by something else, a length typed on a trait
hanging there, moves the corner as the other rules allow. A change to a cut
that what hangs on it cannot follow is refused as a value that cannot be held
is: « Cette valeur est impossible avec ce qui est déjà fixé. Rien n'a changé. »

The dimension tool lays the point it measures from in the dimension's own step:
one undo takes both back. A measure given up after the first click leaves the
point laid, held to the cut, one undo away. A click that places a dimension
already chosen hangs nothing, wherever it lands.

A corner merged into another point keeps its cut, and what hangs on it. A point
hung on a cut is taken off it the way any held point is, by dragging it with the
let-go key held; deleting it takes it off too.

Decided with the owner on 2026-11-02:

- **A cut that does not fit** keeps what hangs on it where the cut is drawn in
  red. Nothing jumps, and nothing has moved when it fits again.
- **A cut taken off** leaves what hung on it where it was: the points become
  plain points, one that was an end of the cut still held on its side.
- **A cut given another kind or value** keeps its ends — a fillet's end on a
  side is the chamfer's end on the same side — and a point on its curve goes
  onto the new one. A fillet's centre, which a chamfer has none of, is let go
  where it stands. Cutting a corner again with the tool hands what hung on the
  old cut to the new one the same way.
- **Dragging one of a cut's points** drags the corner from afar, as dragging
  the curve does — whether something hangs on the point or not. With the let-go key
  held, a point something hangs on is taken off the cut and dragged instead.

A fillet beside a curve, an arc or an arc of ellipse for a side, takes all of
the above (#675), and a line held tangent to its curve as well. Its points are
found by a numeric search rather than a formula; what hangs on them follows
them all the same — the corner, the trait, the curve and the value. A trim or
a division of the curve hands the fillet, and what hangs on it, to the piece
left at the corner. Nothing hangs on it until something does, and until then it
costs the solver nothing, as between two traits.

Decided with the owner on 2026-11-04, beside a curve:

- **A red fillet that still has a place**, overrunning its side, keeps what
  hangs on it where it is drawn, as between two traits.
- **A red fillet with no place at all** — a fillet of 6 in the hollow of an arc
  of 5 — is drawn where the corner's tangents alone would put it. What hangs
  follows that stand-in, even when the drawing jumps to it, and comes back with
  the fillet when it finds a place again.
- **A fillet taken off** leaves its centre a plain point, and an end held on its
  side — on the arc or the arc of ellipse, as on a trait. An end that is not on
  its side is let go where it stands, like the centre: that is where a fillet
  with no place touches the corner's tangent rather than the curve, and holding
  it on the curve would move it. Nothing moves when a fillet is taken off.
- **A value change** carries everything. A kind change does not arise: a
  chamfer beside a curve is refused.
- **Dragging one of its points** drags the corner, as between two traits.
