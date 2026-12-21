# The exact kernel: the triangles where curved faces touch

Read this page when the work touches the triangles where two curved faces face each other closer than a chord's sag: an internal tangency, a near miss.

It holds the last item of the section "Triangles": contact.

What is left to other pages: The rest of the section is on [`triangles.md`](triangles.md) and the pages that follow it.

Back to the [`larissa_solid` index](README.md).

## Triangles, continued: contact

- **Contact.** Chords sag towards their own cylinder's axis, so against a plane
  or a convex neighbour they retreat. Where two curved faces face each other on
  their hollow side closer than a chord's sag — an internal tangency, a near
  miss — both are sampled on common abscissae along the common tangent, or on
  common rays from the smaller centre further out, so that their polylines
  stay ordered. So are two walls crossing each other by less than twice a
  chord's sag — cylinders of one radius a hair off one axis — and every ray
  either takes on its own, through a vertex, a curve it meets a third wall
  along or a line it touches or crosses a third parallel wall along, the
  other takes too, and so on down a chain of walls each touching the next
  inside it: a circle printed on a floor, its wall touching the stock inside,
  takes the line its wall crosses a bore along, and the stock's rim, not
  taking it, would chord inside the printed circle. Walls close one through
  the next all draw their rays from one centre, the smallest's, where it
  stands inside every one of them: three walls touching along one line are
  three pairs, and a ray passed round them from each pair's own smaller
  centre comes back a hair round from where it left, so that every round of
  passing adds rays and the last round's never reach the other walls. Where a step of the
  larger's grid and one of the smaller's fall within `EPS` of each other
  along the circle — walls of one radius, or all but, a hair off one axis —
  they are one place, the smaller's step, and the larger withholds its own
  over the heights the two face each other: kept each on its own grid, a
  hair round, the two would stand off one ray, and the larger's chord from
  the line they touch along, long where the steps beside it are withheld,
  crosses the smaller's next. A ray along which the two stand closer than a
  fifth of `EPS` — twice what the rules tell apart — neither takes: the whole
  of `EPS` would leave walls barely more than it apart with hardly a sample
  round the turn. Two walls decided to touch take no ray either where one
  stands on the wrong side of the other, however deep: the kernel may leave
  them overlapping by up to `EPS`, one poking through the other round the
  line they touch along, and a ray passed on there puts a sample of a cap's
  arc on the wrong side of the other. On the side they were decided to
  stand on, a fifth of `EPS` is room enough, and the whole of it would
  withhold a wide arc of two walls nearly concentric. The gap is measured
  along the common ray from the smaller wall's axis, the same sum on
  either wall, so that a ray is crowded for both or for neither. A circle belongs to
  the nearest wall it lies on: two walls decided apart may both hold it once
  a later leaf grows the tolerance, and an end lies on a surface other than
  its circle's own only as far as rounding allows. Nor does a wall take such a
  ray from a third it shares rays with: a bore touching the stock inside passes its grid on to the stock,
  and the stock would pass back the very steps the bore withholds beside a
  boss crossing it. Such a ray is withheld only where both walls hold a face,
  at a height they share: a union keeps each wall where the other is gone,
  and two cylinders stacked keep each wall at its own heights, so there the
  place is one wall's alone and the step stays, or the chord across would sag
  past the tolerance. And it is withheld only from the circles bounding a
  stretch of height both walls hold a face over there: the rim of a disc
  left whole above a crescent two walls bound below it faces nothing, and
  keeps its whole grid. Its triangles reach down the wall to the circles
  that do withhold the step, and sag less than the other wall's chords
  beside the line the two meet along: that keeps them clear of it where it
  stands on the rim's hollow side further than the rules tell apart, and
  would have them pass through it anywhere else — a bore's rim above a
  boss it touches inside — so there every circle of the wall withholds the
  step. A wall holding no face, its circles printed on a cap, faces the
  other at the heights of its circles alone: a circle printed round a hole
  it touches inside is sampled in common with the hole's rim on that cap,
  and the hole's other rims are not. Two walls of radii apart
  decided to touch face each other too where a circle of each stands at one
  height at that angle, though the walls stand at heights apart: a pocket's
  floor round a hole touching the pocket's wall inside is bounded by both.
  Not two walls crossing or all but one: a union keeps both circles on its
  caps all round. A place two rays put at one vertex is taken once. Two
  walls not parallel decided to touch at a point, side by side, leave no
  curve and no vertex, and may overlap there by up to `EPS`; the point
  stands on a step of both grids, and each wall's ruling through it would
  pass through the other's triangles. Where both hold a face there, the
  point halfway between the two walls along their common perpendicular is
  taken as a vertex of both: their samples at its angle stand square to
  their axes from it, so that both rulings lie in one plane and meet there,
  as two walls touching exactly do. Withholding the step instead would
  leave a coarse wall's chord across two steps the whole length of the
  ruling. The point stands too for a vertex lying on both walls that stands
  off one of them by more than a thousandth of `EPS`: that one's samples
  are anchored at the point, not at the vertex, whose ruling would lean a
  hair over the other wall — a pin touching a 0.01° wedge's wall, one of
  the wedge's edges crossing the pin's ruling 7.6e-9 outside it
  (5550629812). A vertex standing on a wall anchors its samples there
  still: a floor 1e-7 under the touch leaves a line on the other wall
  there (5551116747, 5551409953). So does a vertex on a plane holding the
  wall's ruling through it, however far it stands off the wall: a face of
  that plane ends at the vertex, and the ruling anchored at the point runs
  through it — a cylinder 1e-7 too wide to touch a post, ending square to
  its axis on a plane through the post's, whose rim stands inside the post
  at the corner and whose end face the post's ruling crossed 5e-8 short of
  it (5564306306). A
  curve two perpendicular cylinders meet along is sampled on every ray the
  circles of either take: a wall a hair inside one of them takes the rays of
  that one's other curves, and its chords, shallower between two samples of
  the curve than the curve's own, would pass under the face beyond it. It is
  not sampled where either wall all but lies on one facing it, as a circle
  withholds its steps there, nor where it all but lies on a plane touching
  either wall off the line they touch along: a bar a hair proud of a side a
  cylinder touches meets the cylinder a hair from that line, and a sample
  there lays a strip of the wall on the side. Nor does an arc take a ray a step or less from
  its end where it all but lies on a surface that end lies on and it does
  not: a wall grazing the plane of the arc there stands on the plane's face
  over a band far wider than the rules tell apart — a plane, or a wall
  square to the arc's own, or a wall parallel to it whose own arc ends at
  that vertex. All but lying on it is read along the stretch from the end,
  at the ray and halfway back: a circle crossing the surface again a step
  from where it crossed it at the end — a disc dipping a hair under a plane
  its wall crosses twice — stands on the line of that second crossing there,
  off the plane's face, and keeps the ray, which a wall a hair inside it,
  sampled on common rays, takes too: left to the partner alone, the
  partner's sample stood above the circle's chord across the step, and the
  cap of the sliver between them crossed itself (8538738, 8585618). Nor does
  the curve two
  perpendicular cylinders meet along, a step of the finer grid or less from
  its end: a ray a cylinder takes from a wall a hair off its own would put a
  sample of the curve on the cap's arc ending at the same vertex. Nor a place of its grid
  where it stands within a thousandth of `EPS` of such a surface: two circles
  of one radius crossing a hair apart stand within the rounding of each other
  a long way round from their vertex, and a place of each there, on no ray
  they share, has the two arcs of a cap cross back and forth. Two
  parallel walls, an elliptic one among them (#571), that meet or stand
  within twice a chord's sag of each other are sampled the same way, on
  rays from a point inside both (`tessellation/sampling/abreast.rs`) —
  through the steps of either's grid, the vertices on either, and the
  places an elliptic rim takes alone, where a plane along the axis reaches
  furthest past it. The walls such pairs join into a group are all sampled
  from one point inside every one of them, the axis of the smallest; where
  no such point is, each pair standing close is sampled from its own, and a
  pair that only crosses keeps its grids. Each wall of a pair standing
  that close leaves out, at every height, the steps of its grid within the
  room of the other a step or less from a corner on both, an elliptic wall
  as a circular one: the other takes no place on the ray through such a
  step, and a rim keeping its own there, beside the ruling the same
  ellipse turned a hair crosses itself along, left it outside the other's
  chord (5585713456, #574). A whole rim of an elliptic wall ends where it
  starts, and a place beside that point is measured against
  both ends of it. What
  still crosses is refined locally, and what survives
  that is reported as a failure of the triangles, apart from the kernel's.
