# larissa_solid — chamfers and fillets on one edge

Where a chamfer and a fillet on one edge live, straight, concave, convex or circular, and the tests held on them.
Back to the [crate page](README.md).

- A chamfer on one straight edge between two flat faces, found by its name and set back by a
  distance along each face, reduced to the nearer face's reach; a prism raised along the edge over
  the corner it takes, standing outside the part by the least margin a raise takes and, for a cut
  carried on over a curved end face that dips past the edge's faces, by that dip again (#873), cut
  from the body, its wall on the chamfer's plane the one face the step names; an edge its name no
  longer finds declined as gone or split, and one the cut cannot honestly take declined as
  unsupported (#696, [`exact-kernel.md`](../../exact-kernel.md)); an edge ending alone at a convex
  corner of four or more edges — a hip's foot on a box, a pyramid's apex — carried past it as past a
  corner of three, its flat ending across the faces round it, a corner on each edge between two of
  them (#943)
  File: `solid/src/body/chamfer.rs`, `solid/src/body/exact/chamfer.rs`,
  `solid/src/body/exact/chamfer/prism.rs`; what it shares with the fillet in
  `solid/src/body/exact/wedge.rs` and `wedge/section.rs`; the tangent chain it declines in
  `wedge/chain.rs`; the edge read as a wedge in `wedge/reading.rs`, how far a face runs in
  `wedge/reach.rs`, the edges its face crosses at a convex corner it ends at alone in
  `wedge/corners.rs`
  Way in: `Body::chamfer`, `Chamfered`, `Exact::chamfered`, `Exact::cut_off`, `Wedge`,
  `Wedge::prism`, `Wedge::margin`, `dip`, `reach_within`, `runs_on`, `crossed`, `lies_on`,
  `Exact::cut_along`, `Declined::Lost`, `Declined::Distance`
- A fillet on one straight edge between two flat faces, found by its name and rounded by a cylinder
  of a radius tangent to both, each face set back by the radius over the tangent of half the angle
  they meet at, the radius reduced to the one whose set-back is the nearer face's reach; the
  chamfer's step, cut with a prism whose section's first run is the round, its wall on the round the
  one face the step names; a round leaving the edge's end outwards declined as unsupported (#697,
  [`exact-kernel.md`](../../exact-kernel.md)); an edge ending alone at a convex corner of four or
  more edges carried past it as the chamfer is, its round ending across the faces round it along the
  curves they cut from its cylinder (#943)
  File: `solid/src/body/fillet.rs`, `solid/src/body/exact/fillet.rs`; the step it shares with the
  chamfer in `solid/src/body/exact/wedge.rs`, the edges its round crosses at such a corner in
  `wedge/corners.rs`
  Way in: `Body::fillet`, `Filleted`, `Exact::filleted`, `Exact::cut_off`, `Wedge::half_tangent`,
  `Wedge::rounded`
- A chamfer and a fillet on a concave straight edge between two flat faces, filling the corner in:
  the convex steps' prism with its sides sunk a margin into the matter — the chamfer's the fillet's
  section with a straight first run, stopping at the set-backs — raised over the body's box, trimmed
  flush at each of the edge's ends by a box standing on the plane of the face there, square or
  leaning, out of the matter or — where that face faces back along the edge, a pocket's floor or
  wall, the plate under a boss (#801) — into it, the join swallowing the fill's end — or, from where
  the prism's long edges leave a round end, by the rectangle round them less a cylinder's disc
  raised along its axis, or a piece turned about a cone's axis from its meridian line out (#788),
  or, at a pillar the edge runs into (#908) — a boss whose bore stands inside its outer cylinder
  among them (#915) — by the box past the plane through its axis and the pillar's disc raised along
  it, so that nothing of the fill enters the pillar — and joined to the body, every face of the body
  it merged into — its ends, a wall lying flush — answering to its own numbers alone, and the edges
  either side of a corner it cleared made one (#778, [`exact-kernel.md`](../../exact-kernel.md));
  the later of two fills meeting beside a convex edge read on the body as given and joined with what
  both prisms hold past the corner, the two mitred outside it (#801)
  File: `solid/src/body/exact/wedge/fill.rs`, its round ends in `wedge/fill/round.rs`, the face at
  an end, the box on a plane and the merge in `wedge/end.rs`, where its ends are read and what it
  takes past a corner in `wedge/flush.rs` and `wedge/overlap.rs`; the section's side and close in
  `solid/src/body/exact/wedge/section.rs`; the corners it clears joined in
  `solid/src/brep/assembly.rs` and `assembly/merged.rs`
  Way in: `Exact::filled`, `Exact::merged_at`, `end_face`, `past_the_end`, `beyond`,
  `outside_cylinder`, `inside_cylinder`, `outside_cone`, `Wedge::inwards`, `Wedge::off`,
  `Wedge::closed`, `Wedge::squared_off`, `Body::rejoined_at`
- A chamfer and a fillet on a convex straight edge ending where matter lies past it, behind the one
  flat face it runs into there — the inner corner of an L, a pocket's rim, an upright of a block
  standing on another: the cut's prism trimmed flush on that face's plane by the fill's box, the
  trimmed end merged into that face under its own number and the edges either side of the old corner
  made one; any other end carried past, as at a block's corner (#801,
  [`exact-kernel.md`](../../exact-kernel.md)), only as far as the faces met there but the edge's own
  two reach, leaving a second boss in line alone (#924); the same reading of an edge's ends serves a
  fill, whose stops are where air lies past, and the later of two edges at a corner beside an edge
  of the other sense reads its ends on the body as given
  File: `solid/src/body/exact/wedge/flush.rs`, which lays a cut and hands a fill to `wedge/fill.rs`;
  the face at an end, the box and the merge it shares with the fill in `wedge/end.rs`; how far a
  face at an end reaches along the edge in `wedge/reading.rs`
  Way in: `Exact::laid_flush`, `Flush`, `Flush::at`, `Flush::carried_over`, `reaching`, `Trim`,
  `Stop`, `Stop::holds`, `stops`, `open`, `flat`, `end_face`, `end_faces`, `beyond`,
  `Exact::merged_at`
- A chamfer and a fillet on one circular edge between a plane and a cylinder or a cone about its
  axis — a bore's rim, a shaft's top, a boss's foot: read as the wedge of its section through the
  axis, its reach the nearer its faces run from it all round the circle, and the straight edge's
  section, cut back to the axis where it reaches past it, turned whole about the axis into a cone or
  a torus, cut from the body or joined to it, a fill's face lying on a face of the body answering to
  that face's number (#700, [`exact-kernel.md`](../../exact-kernel.md))
  File: `solid/src/body/exact/wedge/circular.rs`
  Way in: `Circular`, `Exact::circular`, `Exact::turned_off`, `this_side`, `Exact::cornered_on`,
  `Exact::laid_alone`
- A shaft rounded along its top, ours, turned and moved, or read from a file, and a plate rounded at
  its corners and along its top, drilled, pocketed or joined to a post anywhere in the flat the round
  leaves, each body written to STEP and read back; a hole a few tolerances from the round, one that
  reaches it, and one that reaches a ring's inner side between the edges of its face, declined or
  built right (#1402)
  File: `solid/tests/a_rounded_shaft_or_plate_is_drilled_anywhere_in_its_flat_top.rs`,
  `solid/tests/step_reader/rounded_plates.rs`
  Way in: `Body::difference`, `Body::union`, `clear::round::in_the_hollow`
- A chamfer and a fillet of a closed run of tangent lines and arcs round a flat face, its walls
  square to it — a plate with rounded corners, a pocket's rim — named by any of its edges: laid
  straight into the body, no boolean, every face under one number, once the run is known to leave
  itself room and nothing else of the body to stand in the matter taken; one corner of it may be
  sharp, between two lines, a teardrop's tip (#1467) (#1403,
  [`blend_a_tangent_run.md`](blend_a_tangent_run.md))
  File: `solid/src/body/exact/wedge/tangent_run.rs`, its `outline.rs`, `most.rs` (the value it is
  reduced to, #1417), `foot.rs` (what its walls stand on, #1423),
  `key.rs` (a key taken at half its width, #1431), `clear.rs` and `laid.rs`;
  the corners, edges and surfaces added to a body in `solid/src/brep/assembly/relaid.rs`;
  how far the curve of two walls strays from a point of it, bounded by the walls and not by samples,
  in `solid/src/brep/meet/stray.rs`
  Way in: `Exact::blended_round`, `Section`, `TangentRun::of`, `TangentRun::points`, `Outline::taken`,
  `Outline::has_room`, `Outline::back`,
  `stands_clear`, `laid`, `Body::relaid`, `Body::edge_beside`, `Body::edge_between`,
  `Meet::stray`

| What one is after | File | Way in |
| --- | --- | --- |
| A chamfer on a block, at a slant, asked more than its faces give, after a resize, a move and a turn, on a lost edge, on a bridged edge, every other face keeping its number, written to STEP, and the edges it declines (#696) | `solid/tests/a_chamfer_cuts_one_straight_edge.rs` | `Body::chamfer` |

- A fillet on a block, at a slant, on a hexagon's, a trapezoid's and a slot's edges, asked more than
  its faces give or an infinite radius, after a resize, a move and a turn, on a lost edge, on a
  bridged edge, every other face keeping its number, written to STEP, and the edges and radii it
  declines, a slot's round end bulging out among them (#697); the listing of every body it leaves in
  `solid/src/body/tests/fillet.rs`
  File: `solid/tests/a_fillet_rounds_one_straight_edge.rs`
  Way in: `Body::fillet`
- A tangent run whose two ends meet at one sharp corner, a teardrop or a plate with one corner left
  sharp, chamfered and rounded whole; and the corners that are no such tip (#1467)
  File: `solid/tests/a_tangent_run_ending_at_a_sharp_corner_is_chamfered_or_rounded_whole.rs`,
  `solid/tests/tangent_runs/tip.rs`,
  `part/tests/a_tangent_run_ending_at_a_sharp_corner_is_replayed_by_name.rs`
  Way in: `Body::chamfer_edges`, `Body::fillet_edges`
- A closed tangent run chamfered and rounded whole: rounded blocks, pockets, slots, brackets and
  waisted outlines, tilted, named by each edge or by all, then drilled or blended again; and what
  stands in its way, a value too large, an open run and one to fill, declined or never built wrong
  (#1403); replayed by name on a sketched plate in `larissa_part`
  File: `solid/tests/a_closed_run_of_tangent_edges_is_chamfered_or_rounded_whole.rs`,
  `solid/tests/a_run_of_tangent_edges_is_declined_rather_than_built_wrong.rs`,
  `solid/tests/tangent_runs/`,
  `part/tests/a_run_of_tangent_edges_is_replayed_by_the_name_of_one.rs`
  Way in: `Body::chamfer_edges`, `Body::fillet_edges`

| What one is after | File | Way in |
| --- | --- | --- |
| A chamfer and a fillet filling a concave edge: the inner corner of an L, an obtuse and an acute corner, an edge ending on a leaning top, the foot of a rib ending short of its plate, a value larger than a face gives and one just short of it (#778) | `solid/tests/a_chamfer_and_a_fillet_fill_a_concave_edge.rs` | `Body::chamfer`, `Body::fillet` |

- A chamfer and a fillet filling a concave edge in up to a curved end, trimmed flush on it: a rib's
  round end bulging out, a slot's round end met at a few degrees, a rib's drafted round end on its
  cone, a rib cut from a ball on its sphere (#805); a slot's drafted round end its drafted walls
  meet at a few degrees, the chamfer (#807) and the fillet (#907); a wall running into a round
  pillar, upright or leaning (#908), or into a boss whose bore stands inside its outer cylinder
  (#915); the round too short of the fill's reach, a slot's round end the edge runs into, drafted or
  not (#807), and a bore breaking out of the boss's round where the fill meets it, or into the wall,
  declined; the edge found again by name, and the STEP export (#788)
  File: `solid/tests/a_chamfer_and_a_fillet_fill_a_concave_edge_up_to_a_curved_end.rs`
  Way in: `Body::chamfer`, `Body::fillet`
