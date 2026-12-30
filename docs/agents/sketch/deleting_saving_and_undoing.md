# Deleting, reopening, saving and undoing

Read this page when a sketch is deleted from, reopened, saved or undone, and for what the sketch still lacks.

What is left to other pages: the history of the whole part, in [`history.md`](../../history.md).

Back to the [sketch index](README.md).

## Deleting

With the **Selection** tool, clicking a trait, a point, a circle or a dimension
highlights it; `Suppr` or `Backspace` erases it. The smallest wins: a point
before a trait before a circle before a dimension, since the smaller the
target, the harder it is to aim at on purpose.

Deleting **takes with it whatever leaned on it**. A trait without its point is
not geometry, and a dimension measuring what is no longer there accounts for
nothing. The origin point does not erase: it is what everything else is
measured from.

### Why nothing is really removed

What is deleted is **marked**, not taken out of the list. A trait removed from
the middle would shift the rank of every one after it, and each dimension
already recorded against those ranks would quietly start naming another piece
of the drawing.

That is also what makes a deletion replay and undo like any other step
([history.md](../../history.md)).

## Reopening a sketch

A double-click on a sketch's row in the "Pièce" panel, or « Modifier
l'esquisse » on the right click of its line in the history, reopens it to add
traits, even after clicking "Terminer" or closing the part. The view
puts itself back facing the plane and frames the existing drawing.

The planes offered are the three origin planes (XY, XZ, YZ) **and every flat
face of the part**, as soon as there is matter. A face in front of a plane
takes it, whichever is nearer the camera winning, without ever making the
planes unreachable. The selection code does not care which it is: it tests a
ray against a `WorkPlane`, and a face of the part is one.

## Saving

Every gesture becomes an operation recorded in the `.lpart` — a zip archive,
described in [history.md](../../history.md). The drawing itself is not stored:
it is rebuilt by replaying those operations.

## Undoing

`Ctrl+Z` undoes, `Ctrl+Y` (or `Ctrl+Shift+Z`) redoes, the user's own work alone
when a model works on the part too. A click on a line of the
history also goes straight back to any step. See [history.md](../../history.md).

## What is still missing

- No snapping to the alignments (horizontal, vertical) of an existing point:
  the magnets hold only to points, crossings, the middle of a trait, the body of
  a curve and the grid.
- No snapping to the quadrants of a circle (0°, 90°, …), and no tangent snapping
  while drawing.
- The solver does not say *which* dimensions contradict each other when it does
  not get there.
