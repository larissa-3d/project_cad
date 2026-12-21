# The exact kernel: the triangles of a sphere cut by another axis or another wall

Read this page when the work touches the triangles of a face of a sphere bounded by a circle of another axis, by the curve a cylinder meets a sphere along, or by a wall touching the sphere along its equator.

It holds three items of the section "Triangles": a circle of another axis on a sphere (#805), the curve a cylinder meets a sphere along and circles of several axes, a wall touching a sphere along its equator (#1112).

What is left to other pages: The rounds are on [`triangles_on_rounds.md`](triangles_on_rounds.md), contact on [`triangles_contact.md`](triangles_contact.md).

Back to the [`larissa_solid` index](README.md).

## Triangles, continued: spheres

- **A circle of another axis on a sphere** (#805, `outline/charted.rs`).
  The strips cannot cut a face of a sphere such a circle bounds, since it
  runs along no line of the chart, nor can the central chart where the face
  reaches ninety degrees or more from every direction, or where a point it
  adds stands inside a wall the face meets along one of the wall's circles,
  on the side the wall runs to, but outside the chords between that
  circle's samples the wall is drawn along (#1138, `outline/knife.rs`).
  That is a knife edge's doing — a shaft of 4.9 less a ball of 5 turned at
  a slant, the sphere meeting the wall at some 11°: the rim is all but a
  great circle, the chart's straight lines between its samples hug it, and
  the middles the refinement lifts onto the sphere fall in the band where
  the sphere stands within a chord's sag of the wall, which the wall's
  triangles there then cross. At a wide angle that band is narrower than
  those lines bow away from the rim, no point falls in it, and the face is
  drawn as before. A face every circle of which turns about one axis —
  half a ball cut at a slant — is cut in strips on its sphere read about
  that axis, where each is a latitude, the pole its loops turn round a
  point added inside it. Beside a knife-edge rim, the wall and the face
  both running from it away from the sphere's equator, no row stands in
  the band reaching from the rim to the latitude where the sphere comes as
  near the axis as the wall's chords — about their sag over the sine of
  the angle between the two surfaces, and bounded as that angle closes, at
  some three quarters of a step of the grid. The strips' lattice points
  stand between the wall's steps, on no ray of the rim's samples, and a
  row inside the band — a shaft of 4.97, its row 0.0026 from the rim
  against a band of 0.0035, where the hundredth of a step the strips keep
  from a level is 0.0004 — put them outside the wall's chords. A row of
  the grid inside the band is moved to its edge rather than dropped: every
  strip beside the rim stays within a step, and the drawing within its
  tolerance. Dropped, beside a band reckoned as the sag over the height of
  the rim's plane, which grows without bound as the wall's radius nears the
  sphere's, a shaft a hair under the ball's radius left its cap one fan,
  some 1.5 off the sphere. Where no row falls in the band, the face is cut
  as before. The strips of the sphere's own chart need no band: the rim, a
  latitude of theirs, takes their grid besides the wall's, and every
  lattice point beside it stands on one of its rays. Any other — the sphere
  of a rib cut from a ball, a chamfer trimmed flush on it — holding and
  reaching no pole and standing within some 87° of the equator, is laid out
  in the sphere's own `(θ, φ)`, each sample of such a circle where it is
  read, swept, and refined as the central chart refines, each point added
  lifted onto the sphere from `(θ, φ)`. Any other falls to the next.
  A point added inside a face of a sphere — a lattice point, a point a
  refinement adds — standing within `EPS` of a plane of the body within
  `EPS` of touching the sphere is laid on the plane (#939,
  `sampling/planes.rs`): the kernel decided the two touch at a point, and a
  lattice point at the touch, left on the sphere a hair through the plane,
  crossed the plane's face by more than the rules allow. A touch at a pole
  needs none of it, decision 12 having moved the plane onto the pole, a
  vertex; one off the poles is not moved, for the reason decision 12 gives.
- **The curve a cylinder meets a sphere along, and circles of several
  axes** (#805, #940, `outline/pierced.rs`). A face of a sphere such a curve
  or such circles bound that the charts above cannot cut — a ball bored or
  notched off its axis, or cut by flats whose planes are not parallel,
  which holds either pole or both, or a band of a sphere the curve or two
  circles wind round — is laid out in the sphere's own `(θ, φ)` as the
  strips lay it, each sample of those curves where it is read, each pole
  the face holds along its floor, a face going round cut open at an angle
  of the grid every loop passes at a sample and its walls split at the
  grid's rows on lattice points both walls share; then swept and refined as
  the central chart refines. A triangle with two corners on a floor stands
  for its pole twice and is dropped, as on a cone. A face whose curves come
  within some 3° of a pole is left open (#962). On the cylinder the curve
  is sampled on the cylinder's grid as the curve of two walls is; on the
  sphere, which has no grid it must stand on, between those wherever a
  chord would leave it. A circle of another axis is sampled besides its own
  grid where it crosses each step of the sphere's grid (#940,
  `sampling/axis.rs`): a band two flats leave round the axis is cut open
  along an angle both its circles pass at a sample. Not at the angles of
  the sphere's vertices, which open nothing — a circle ending at one on a
  rim it stands square to touches that angle's half-plane there, and
  rounding would leave a sample a hair from the corner —, not where it only
  touches a step's half-plane, and not on a circle whose wall stands in a
  group of walls close about one axis, whose other circles would not take
  those places; a crossing is left out, as a ray of the group is, where
  another wall crowds it, and where the circle's contact withholds the step
  but on a wall standing close to another. There, two parallel walls within
  twice a chord's sag of each other, which contact samples on common rays,
  the crossings are handed to contact as the wall's own, and every circle
  of both takes them, the circle itself among the pair's rays, at a step
  withheld too (#1109): a shaft laid onto a ball's touch by decision 12,
  its end plane a hair inside the ball, leaves a ring a hair wide on that
  plane between the ball's circle and the shaft's rim, and the rim, sampled
  on its grid alone, had its chords sag inside the circle's crossings — the
  ring left open, and the ball turned at a slant joined with the shaft
  declined `Undrawn` where the ball turned about the shaft's axis was
  built. A wall close to none keeps them on the circle alone: handed to its
  other circles, they cost a shaft through a ball turned at a slant up to
  half again its triangles, and a third more time, for nothing. On a pair
  they are paid: a peg a hair inside a bore through such a ball, or a bore
  ending where the ball's circle on its floor stands within a chord's sag
  of its wall, takes up to a third more triangles and a fifth more time.
  Faces drawn before #940 along such a circle — a ball cut at a slant, a sector of
  great-circle arcs, the flat beside them — gain those samples: on the
  tests that draw them, a few in a hundred more triangles for most, about a
  tenth more for a sector, and an extra one in a hundred over all of
  them. Of the angles a face going round can be cut open at, it is cut at
  the first no other sample stands beside, within a tenth of a step, or
  where one stands beside each at the one the nearest stands furthest from
  (#1110): the sweep fans a sample beside a wall — a circle's own grid angle
  a hair round from where it crosses the cut's angle, a flat leaning across
  the meridian there — out to every point along it, in slivers all but in
  the meridian's plane that the refinement leaves within the tolerance,
  folded over one another. Not the clearest angle of all: where nothing
  stands beside the first, a cut moved on changes the drawing for nothing,
  and a ball turned about the axis of a slot's round end, its rim a hair
  outside the end's wall, was drawn through that wall's chords.
- **A wall touching a sphere along its equator** (#1112,
  `outline/touched.rs`). A ball zone in a bore of its own radius touches the
  bore's wall along its equator, and the two part there only as the square
  of the distance from it. Where the two layouts above lay a face of the
  sphere in its `(θ, φ)` and refine it, the refinement holds a triangle
  along the boundary by the chord there once its corner stands inside the
  circle on that chord as its diameter: a hair off the equator between the
  chord's ends, outside the chord, and so outside the wall's triangles
  running from that very chord to the wall's far rim — the two crossed
  beside the equator, a ball zone cut by a plane and joined with a ring
  whose bore touches it. Along an equator a cylinder's face runs on, the
  strip between it and the next row of the grid inside the face is laid as
  the strips lay it instead: the row's lattice points, one at each angle of
  the grid the equator is sampled at, joined to each other and at the
  strip's two ends to the equator, both ways. Those are segments of the
  outline: the sweep cuts the strip apart along them, and the refinement
  never cuts or turns them, so no triangle along the equator reaches past
  the row. Inside the strip its sides are the refinement's like any other,
  and a cell of the lattice stands within the tolerance as the strips' do.
  Each triangle along the equator then reaches the row at an end of its
  chord and leans inside the wall's chords by some half the row's angle, as
  two cylinders touching take common rays. Only a stretch between two
  angles of the grid no other boundary of the face comes into is laid so:
  the step at either end of a stretch, up to the vertex where another curve
  leaves the equator or the wall a face going round is cut open along, is
  still the refinement's. Left open: a face the central chart lays, which
  `Outline::cut_of` tries before these two, is refined along a touched
  equator with no strip and keeps the corner inside the chord's circle
  (#1128); and a bore ending a short way past the equator leans inward
  faster than the strip does, since the sphere's grid is a multiple of the
  bore's rather than the same, and the bore's triangle from an equator
  chord to its rim reaches a sample of the rim a step of the sphere's grid
  round, over a height too short to hide it (#1129).
