# The exact kernel: filling a concave straight edge

Read this page when the work touches the join of a concave edge, a chamfer or a fillet that adds matter, a rib or a slot and their ends, or a fill against a cone, a sphere or a ring.

It holds one item of "What the kernel can do, and what is left": fill a concave straight edge.

What is left to other pages: The convex cases are on [`chamfer_a_straight_edge.md`](chamfer_a_straight_edge.md) and [`fillet_a_straight_edge.md`](fillet_a_straight_edge.md).

Back to the [`larissa_solid` index](README.md).

## What it can do

- **fill a concave straight edge** (#778, the join in
  `body/exact/wedge/fill.rs`): on an edge whose two flat faces meet inwards —
  the inner corner of an L — the chamfer and the fillet fill the corner in
  rather than cut it off, one mechanism for both (Tom, 2026-11-08). The
  `Wedge` reads such an edge as it reads the others and notes that its faces
  meet inwards: the way into either face runs to the side the other one faces.
  The values are the convex steps': the chamfer's distance along each face,
  the fillet's set-back `r / tan(α/2)`, `α` now the angle between the faces
  outside the matter. The prism is the cut's turned inside out: its sides
  stand the margin off the two faces into the matter rather than out of it,
  and close where they meet there, so that the matter covers every wall of it
  but the face the step lays. The chamfer's section for a fill is the fillet's
  with a straight first run (`Wedge::squared_off`): from set-back to set-back,
  then square off each face into the matter, so that nothing of it runs on
  along a face past a set-back. The cut's section carries the chamfer's run
  past the set-backs to the faces pushed out; pushed into the matter, that run
  came out past a face whose far end stood within the margin of the set-back —
  a chamfer of 7.5 on a wall 8 wide — and the step was declined. A value the
  faces cannot give is reduced to the nearer face's reach, as for a cut, and
  that face is taken whole, the new face meeting the face beyond it. The prism
  is raised over the body's box, for at a sharp corner its section reaches
  the plane it ends on well past the edge's end, then trimmed flush at each of
  the edge's ends by the plane of the one face, besides the edge's two, that
  meets the edge there, square to it or leaning: a box standing on that plane
  over what of the prism stands past it, an eighth of the section's reach
  clear of it, is cut from the prism, so the fill ends on the plane wherever
  it crosses it — on an L cut down to a leaning top, higher on one wall than
  on the other. Where that face is a cylinder or a cone (#788), the solid cut
  from the prism is bounded by the round itself and starts where the prism's
  long edges leave it, so the fill ends on the round. A boolean decides at
  the larger reach of its operands, so a solid standing far out of the
  part's box would cut the prism coarser than the part asks; the fill is
  then joined to the part at the part's scale whatever its trims reach
  (#1023). A cylinder's is raised along its
  axis, the rectangle round the long edges less the cylinder's disc, from a
  line across them where every one that meets the round stands inside it,
  and stands no further out than the prism. A cone, which no raise bounds,
  has a piece turned about its axis from its meridian line out, between
  planes through the axis turned clear of where the long edges leave it:
  that piece sweeps the radius of the prism's far end sideways, and may still
  stand out of the part where the rib stands near its side (#807). The ends
  so trimmed: a rib's round end bulging out of the matter, or
  drawn in by draft, and a slot's round end that turns in toward the slot off
  its wall at a few degrees, which the fill runs on into — drafted with the
  slot's walls too, the chamfer (#807) and the fillet (#907) alike, the
  fillet's round meeting the cone at the front's own few degrees at its
  shallowest. The round stays one
  face and takes in the fill's section. A round the edge runs into, its
  matter inside — a pillar at the end of a wall (#908) — trims the prism by
  the box past the plane through its axis and by its own disc, raised along
  the axis over what the long edges span between its near side and that
  plane: the fill ends flush on the round and nothing of it enters the
  pillar, so a bore through a boss, inside its outer cylinder, stays one
  whole face (#915, `fill/round.rs`). A sphere end the edge runs out of
  trims a chamfer's prism by the box past where its long edges leave the
  sphere, raised as a plane's end is, less the piece of the ball that box
  takes in, turned about the sphere's own axis, so that the fill's end lies
  on the very sphere of the face it merges into (#805, `fill/ball.rs`). The
  piece is bounded round the box, as a cone's is (#941): between planes
  square to the axis, out to a cylinder about it, and round it between
  planes through it from a cylinder inside the box — or a whole turn from
  the axis out where the box stands round it. It no longer carries the
  dome's size, but it is not held inside the box: the sector's arc bulges
  past it between its planes, and the whole turn's disc stands all round
  the axis, each by no more than about the box's furthest distance from the
  axis; the reach its profile is laid at, its corners' place plus their
  furthest from the axis, is larger still. The fill is joined to its part
  at the part's scale all the same, and leaves its reach as it was (#1023). A
  fillet on a
  sphere end, which meets it along a cylinder of
  another axis, and a torus end are still declined. The trimmed prism is
  joined to the body. Its ends merge into
  the faces at the edge's ends, which a join would leave answering to the
  numbers of both operands: each face the prism merged into answers to the
  body's numbers alone, so a cap stays the one face it was, its number with
  it. Where a rib ends short of its plate, the plate's top meets the rib's end
  along one edge again across the fill's foot: the edge's two end corners are
  handed back to the boolean's step 8 as cleared, and the edges either side of
  each are joined — where no flat face on a surface the corner lies on may
  still reach it, read off the box of its edges, each arc's taken over its
  own stretch: a rib's side ending on a sphere is bounded by an arc of its
  rim, whose whole circle reaches past the corner under the fill (#805).
  The check is the cut's: one new face, in one piece, its
  corners on the edge's two faces, nothing else of the prism left, and no face
  of the body gone but those two, or a piece an earlier cut parted from
  either. A flat face facing back along the edge,
  matter lying past it — the floor a pocket's upright stands on, the plate's
  top under a boss's inner corner, a pocket's wall at the end of its floor
  edge, where three concave edges meet at one corner — trims the fill flush
  as well (#801): the box stands on its plane in the matter, the fill's end
  lies on the face, and the join swallows it, the face giving up the fill's
  section and keeping its number. Declined `Unsupported`: an end where no
  face but the edge's two meets the edge, or several do; a flat one lying
  along the edge; a round the edge runs into at its end, its matter outside
  — a slot's round end — or a cone or a sphere it runs into, or a round
  that turns away short of the fill's reach; a bore breaking out of a
  boss's round where the fill meets it, or into the wall, the fill ending on
  the bore or the boss's disc leaving a face of its own on it (#915); or a
  cone a long edge of
  the prism misses — a drafted slot's round end, the margin sunk into its
  wall passing outside the cone (#807); and one leaning so far that its
  plane misses the prism's long edges between the prism's two ends. And a
  wall too thin for the prism: its sides sink
  the margin into the matter — an eighth of the set-back, or the least margin
  where that is larger, and further in where a sharp corner's sunk sides meet
  — so behind a wall thinner than that the prism comes out the other side, a
  face of it is left standing alone, and the check finds it stray: a bracket a
  millimetre thick, rounded on its inner corner by more than 8. Two such edges
  of one step meeting at a corner whose third edge is convex and left out of
  the list — two feet of a block standing on another — mirror the two cuts
  beside a concave edge (#801): each fill is trimmed flush there, the later
  read on the body as given, since the earlier's end has grown the wall it
  runs into, and the later takes with it what both prisms, carried past the
  corner, hold beyond both faces they stop on (`wedge/overlap.rs`), joined
  where the cuts' is cut. The two flats or rounds run on into a mitre outside
  the convex edge, a line among flats and an ellipse among rounds, and no
  face is laid there. Two fills meeting where the third edge is concave too
  — two edges of a pocket's floor, or one and the upright it meets — need
  nothing past the corner: each is trimmed flush into the matter on the face
  the other runs along, the later read on the body as given, and their join
  is the valley, a line among flats and an ellipse among rounds, the third
  edge left sharp and ending one value short. All three edges of such a
  corner, a pocket's bottom, are laid so and closed as #699 closes a convex
  corner, mirrored (`wedge/triangle.rs`, `wedge/sphere.rs`): the three fills
  leave a hollow behind the point where they would meet, which chamfers fill
  with the prism `across` raises, its floor the triangle through where each
  two fills' set-backs cross, joined where a convex corner's is cut. Fillets
  fill the corner up to the three planes through the centre, one radius out
  from the three faces, square to the edges, and replace the three quarter
  discs that leaves, facing the centre, with the hollow piece of sphere their
  arcs bound, facing its centre: the matter lies outside the ball. What
  either joins is cut back to an eighth of the value past the corner's three
  faces (`Corner::sunk` in `wedge/closing.rs`), so that a wall or a floor
  thicker than that holds it — a tray with walls of 2 chamfered 2 at its
  bottom corners — and a thinner one leaves a face of it standing, which the
  check declines. Each patch is numbered after the edges' faces, as #699's
  are.
