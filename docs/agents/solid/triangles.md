# The exact kernel: the triangles, sampling and strips

Read this page when the work touches how a body of the exact kernel is cut into triangles: watertightness, how edges and faces are sampled, cones, conics and elliptic walls.

It holds the opening of the section "Triangles" with its first six items: watertight by construction, sampling, faces, cones, conics, elliptic walls.

What is left to other pages: Rounds are on [`triangles_on_rounds.md`](triangles_on_rounds.md), spheres on [`triangles_on_spheres.md`](triangles_on_spheres.md), contact on [`triangles_contact.md`](triangles_contact.md).

Back to the [`larissa_solid` index](README.md).

## Triangles

- **Watertight by construction.** Every edge is sampled once, and every face
  using it takes those samples, bit for bit, with the vertices' own points at
  the ends. No sample between stands within `EPS` of an end. A sample
  within rounding of another vertex — a corner the kernel left on the curve
  within rounding, not at its end, which a ray through it lands on — is that
  vertex's own point: a second point there would be the vertex twice, and
  with none the edge's chord passes a hair beside the corner, on the wrong
  side of the curve ending there, crossing it. A face beside the edge
  pinches there, or runs out to the vertex and back along the edge as a
  hair bounding nothing, which the sweep follows. A
  sample a hair from a vertex off the edge stays: on the ray through the end
  of a curve beside it, it keeps the two in order. Two edges touching
  between their vertices share the place they touch at: a line takes every
  sample standing on it within rounding, vertex or not, in its order along
  it, and a sample within rounding of another edge's is that one. The kernel
  puts no vertex where two edges touch without crossing — a rim touching the
  line a floor through a wall's axis cuts on it, at the rim's vertex or at a
  step of its grid; two curves grazing at a step of both — and with the line
  sampled at its ends alone, or a sample on each edge a rounding apart, the
  face holding both met its own loop in the middle of a segment, which no
  sweep cuts: the body was declined as undrawn (533647113, 533643649,
  533786336, 533600448). Of the edges running between the same two
  vertices, where one is sampled at its ends alone, any other within `EPS` of
  the chord between its ends is too: the sliver between them is then a slit,
  a side of the triangles on both its sides, where a sample on one alone had
  the loop touch itself the same way (#853, `sampling/slit.rs`).
- **Sampling.** A line at its ends. A curve on a cylinder at the cylinder's
  grid `θ_k = 2πk/N`, `N` a multiple of four chosen so a chord stands within
  the tolerance asked of the surface, anchored at the cylinder's `u`: the
  points where planes of the origin touch a cylinder are always samples. A
  ring takes each step and each ray once, wherever the range a merge left
  it starts: a range starting on a step or a ray, or a rounding past it,
  would lose that place at both ends — a ray at the very angle it starts
  at too, past half a turn, its angle given on the other half. A
  circle is also sampled at the angle of every vertex on its cylinder, so that
  a ruling from a vertex off the grid meets a sample on every rim of its wall:
  otherwise a strip a hair high — a skin left under a cap — is cut by a
  triangle reaching from the vertex to the next step of the other rim, lying
  flat over the face beside it. It keeps that ray even where it stands
  within the room of another wall that [`triangles_contact.md`](triangles_contact.md) speaks of, where the
  rays passed between walls are dropped. That sample stands where the vertex nearest
  it in height stands, moved along the axis: a tangency decided within `EPS`
  leaves the exact surfaces overlapping by up to `EPS`, ten times what the
  rules tell apart, and the vertices of the line they touch along are where
  both walls' samples meet. A vertex standing inside a wall closer than
  twice a chord's sag — a pocket's corner a hair inside it — gives the wall's
  circles a sample at its angle too, so that no chord passes inside it: within
  the room of another wall and beside an arc's end alike, where a third wall
  crossing two that touch, a hair from the line they touch along, leaves a
  vertex of the inner one just inside the outer, whose arc ends where the
  third crosses it. So does a sample of a curve not parallel to the wall
  standing there, where the wall holds a face: the rim of a bore's cap
  ending inside a lying post a hair under its wall, with no vertex there —
  however little inside, as for a vertex: the kernel puts no vertex where
  the rim passes the line the cap's plane leaves on the wall by `EPS`, and
  seen from the wall's axis the rim stands inside by less than that.
  So does the point where a line across the wall's axis passes through the
  plane of one of its rims, standing inside it as close: a pocket's side
  leaving a step's plane 6e-4 inside its inner rim passed under the step's
  triangles, which reach as far inside as the rim's chords sag
  (5550106720). Not a line along the axis, whose ends are vertices.
  The edges are then sampled a second time, on those rays. An
  arc ending where a plane touches its wall takes no sample so near that end
  that it would stand on the plane's edge, and no circle of the wall takes a
  ray so near the line the plane touches along that it would stand on the
  plane: a strip of the wall a hair wide would lie on the plane's face. A
  plane touches a wall only where the body holds the line, a vertex lying on
  both and on a face of the plane: the plane of a face far off along it
  touches nothing, and the rays it would take from the wall leave the rim of
  a disc a bore hollowed a hair off its axis without a sample for two steps —
  nor does a block's top far off across the wall, though a side crossing the
  wall a hair from where that top would touch it leaves a vertex taken to
  lie on it: the line two walls of one radius cross along there, a ray of
  both, would be dropped beside the steps they withhold. Two cylinders touching are both
  sampled on the line they touch along, vertex or not, and a circle whose
  wall is gone is sampled as its own cylinder's. An arc ending on that line,
  though, is sampled there at its end alone: the kernel may lay the line
  leaning a hair, its two ends within `EPS` of both walls, and a ray through
  the other end, or through the exact line, would put a sample a hair from
  the vertex, as good as on the other wall's arc ending at the same vertex —
  a cap holding both arcs would fold back on itself there. Only there,
  though: where no arc of the other wall ends at that vertex, a ray through
  a vertex a third wall puts where it crosses the other is taken, or the
  arc chords past the third wall's sample on the same ray.
- **Faces** are cut into vertical strips in their parameters, at every vertex,
  at every place a curve turns back, and on a cylinder at every grid angle.
  Inside a strip the arcs are graphs that do not cross, so each piece of face
  is a band between two of them, zipped into triangles. No triangle spans more
  than one grid step, so none leaves the cylinder by more than the tolerance.
  Each face is cut alone, and a triangle of one lying on a triangle of
  another across an edge they share, or passing through one beside a
  corner they share, is cut the other way with a neighbour where the flip
  makes neither: at a corner where a face turns into the matter, a wall's
  triangle cut across the corner, true to the region in the wall's
  parameters, sags by its chord through the face beyond — a post's wall
  where a hole cut into its foot leaves its ceiling (5550629622).
- **Cut again where triangles cross** (#786). Once cut, a body with a curved
  face is read whole for two triangles crossing (`brep/crossing/whole.rs`),
  and where some do, or a face could not be cut, it is cut again in the ways
  of `AGAIN`, in order: at the tolerance asked, with the relays dropped, then
  with the touches joined, then with both; then, as the first cut was made, at
  0.9, 0.75, 0.5 and 0.35 of it, and last, after a gap, at 0.1 (#755). The
  steps down to 0.35 catch a sampling that falls badly, which a neighbouring
  one does not; the last is for two walls a hair apart that part so slowly,
  beside a third, that no neighbouring cut tells them apart. Only far finer
  triangles do: on the body that asked for it, every fraction tried down to a
  fifth left it crossed, and every one tried from 0.15 down drew it whole. It
  is tried last because it lays the most triangles and can take as long as two
  of the others. A body that no way makes right pays for this cut, the finest,
  on top of all the others, each time it is drawn, and is drawn as first cut
  all the same, unless a cut was given up. **The folds that stay are tried
  within a count** (#1335): where the grids of two walls a hair apart are not
  lined up, the ring between them folds all round, no flip undoes it, and
  trying them all took minutes. The triangles looked at for a fold that stays
  are counted over all the cuts of a body together, up to `LOOKED_AT`, one
  million, or `LOOKED_AT_EACH`, fifty, for each triangle of its first cut,
  before its folds are undone, where that is more: a large part folding in many
  places is not declined for being large. A fold that comes out gives back what
  it cost: some bodies drawn right take out so many that a bound on all the
  work would decline them. A count, never seconds: every machine draws or
  declines the same. A cut that uses the count up is given up, the face it was
  at listed in `Cut::uncut`, and `ONCE_GIVEN_UP`, 0.35, is the one way still
  tried, right only if it folds nowhere. Where it is not, the body is declined
  `Undrawn`, whichever cut was given up. The triangles near one and along its
  sides are found in `folds/nearby.rs` and `folds/sides.rs`, laid at the first
  fold. A way that would make a cut over again is skipped: dropping the relays
  of a body with none, joining touches where the samples hold none apart. The
  first cut whole, closed and uncrossed is drawn — capped only where the first
  was, an export refusing a capped cut — and the first of all when none is. A
  relay (#866) is a third
  wall crossing two walls that lean a hair off each other: it carries the
  angles of its meet with one across to its meet with the other, a drift
  further off the tip of a cap the two leave each time the meets are sampled,
  until the cap's rims cross, at any tolerance. Dropped on every body it broke as
  many draws as it cured. A touch left apart (#872) is two samples of two edges
  the kernel takes to touch, further apart than the rounding they are one place
  within: two walls within `EPS` of each other, crossed at a slant by a third,
  leave them further apart than that on one of its rays, out of order, and the
  chords either side of the ray cross. Those within twice `EPS` (`TOUCHING`)
  are joined. Joined on every body, it broke eighty-two draws for one cured. The samples are joined once all are
  placed (`Samples::join_touches`), so that such a way starts from those of the
  cut it joins them in: sampling is most of what a cut costs. Where three walls pass through one point, the chords
  either side of it stand in the third wall by as much as the wall's own sag,
  whatever the tolerance, so that no density is right for every body; and the
  rays the walls give each other do not settle, so that a pass added after
  them cured one body and crossed another (#761, #764, #866, #872). A cut
  replaced only when it is wrong leaves every other as it was, bit for bit. A
  step whose first cut leaves a face uncut is declined `Undrawn` only when no
  other way tried cuts it right either: a body declined before #786 may be
  built. A cut of more than `WEIGHED` triangles is not read for a crossing, and is
  drawn crossed or not: reading it costs more than cutting it, and the bodies
  found cut wrong are cut into a few thousand at most. `Cut::cutting` is the
  way the cut was made, which the edges must be sampled by to stand on its
  triangles.
- **As fine wherever it stands** (#1347). The view's tolerance is a share of
  the largest side of the body's box, or of its distance from the origin where
  that is less. Two walls a hair off parallel far away may cross so fine: a
  first cut wrong there, read whatever its size, every way is tried at that
  distance's share (`triangles_by_face`), but not for an export (`cut_within`).
- **Cones.** A cone has one grid, cut for the furthest from its axis any
  circle or vertex on it stands, and every circle lying on it is sampled on
  that grid as well as on its own: the narrow rim and the wide one then
  stand at the same angles, and the strip between two of them is a flat
  trapezoid whose sag is the wide rim's chord's. A circle on no cone is
  sampled as before, bit for bit. A face is laid out in `(θ, l)`, `l` along
  the ruling; at the apex every angle is one point, so a loop passing
  through it — a point turned part way — is laid along the line of the apex
  from the angle it comes in at to the one it leaves at, and a face holding
  its apex within it — a point turned whole — takes that line as a loop of
  its own, once round the other way. A triangle with two corners on that
  line is the apex twice and is dropped: what is left is a fan from the tip.
- **Conics** (#552, `tessellation/sampling/conic.rs`). An edge along a conic
  is sampled the way the curve two perpendicular cylinders meet is, with one
  wall: at every grid angle of its wall, each sample the point of the cut on
  the ruling at that angle, so that the wall's outline finds one at every
  grid angle as it does on a circle; at the angle of every vertex on its
  wall; on every ray the wall's circles take; at its ends. Then wherever a
  chord would stand further from it than the tolerance, halved: seen on its
  plane the conic bends more than its wall's grid allows for, by as much as
  the plane leans from square to the axis. A cone's grid is cut for the
  widest any conic on it reaches, a ring with no vertex included. Two
  conics of one plane cut on walls whose axes cross, leaving a vertex they
  share together — a plane through a node of two walls of one radius cuts
  both along curves tangent there — each take the other's samples as rays
  of their own wall: sampled each on its own wall's angles, one chord of
  one crossed the other's samples by the node, and the horn of face
  between them could not be cut (5550117749). Not on two parallel walls,
  sampled on the rays they share already (5551609285). A circle and a
  conic ending at one vertex on the circle's own wall are the two rims of
  a strip of that wall pinching there, and drop the same grid angles beside
  it: within a fifth of `EPS` of the conic's plane, as the conic drops its
  own, where the circle drops one only within a thousandth of `EPS` of any
  other surface. Kept by the circle and dropped by the conic, the angle
  left the strip's one triangle across the step lying on the leaning face
  beside it — a half turn cut by a face decision 11 laid square and one
  leaning 9.4e-6° past the hair (5550133356). Not every plane an end lies
  on: a circle a hair off a block's face all along lost a grid angle by
  each end, and the drawing lost matter (5561366633).
- **Elliptic walls** (#571). An elliptic wall is divided as a circle of its
  major half-axis, on a grid of eccentric angles. The curve it meets a wall
  square to it along is sampled as two cylinders' is, on that grid. Its
  rims, and that curve, take a sample at the eccentric angle of every
  sample of the curve, as a cylinder's circles take a ray through it, so
  that two walls cut from each other are cut in strips between them and
  stay ordered (5571534144); and at that of every sample of another curve
  standing inside the wall closer than twice a chord's sag where the wall
  holds a face, found after a first sampling as a cylinder's are
  (`sampling/beneath/oval.rs`): a bar's cap ending inside a boss a hair
  above its rim (5571519943).
