# larissa_solid — chamfers and fillets on several edges, second half

Where a chamfer and a fillet on several edges in one step live, from where the first half stops, with the corner of mixed sense and the tests held on them.
This page continues [`code_map_blends_several_edges.md`](code_map_blends_several_edges.md):
the row of the chamfer and fillet on several edges is cut at a clause between the two, and its
files and its way in come at the end of its second half.
Back to the [crate page](README.md).

- — two such at the ends of an edge whose flat has no width between them, a tongue's tip as wide as
  two distances, meeting on a ridge in its place, the flat gone and its number answering to no face
  (#837) — and three rounded there by a piece of sphere one radius from the corner's three faces:
  the rounds laid whole, the corner cut back to the planes through the sphere's centre square to the
  edges, and the three quarter discs that leaves replaced by the piece of sphere their arcs bound
  (#699), and two corners at the ends of one edge whose centres are one, its round closing to
  nothing between them — a tongue's tip as wide as two radii — on one sphere, the later piece taking
  in the earlier and that round's number, one quarter of a ball read about that edge's line (#837),
  the tip and a shoulder of a point likewise, on one piece, read about the crown's axis, and a
  tongue's slanted end, read about the line through its two feet, where that edge's line would put a
  pole of its chart inside the arc the uprights' one round meets it along — a pole stands only at a
  corner that stays one or off the piece's boundary, so that a seam of one circle stays one edge —
  declined where no chart anchors both poles (#911, #910), and two whose pieces touch at a point
  alone, a pointed end's two shoulders under its crown, a piece each (#911); at a concave corner, a
  pocket's bottom, the three fills laid trimmed flush, the hollow they leave filled by the
  triangle's prism, joined, or the corner filled up to the three planes through the centre one
  radius out from its faces and the three quarter discs that leaves replaced by a hollow piece of
  sphere facing its centre (#801), and the two at the ends of a pocket's floor edge as wide as two
  values, its uprights and the floor's two edges along it named, on one hollow quarter of a ball,
  the two round bottoms stopping tangent to it, or meeting in a crease, the edge's flat filled whole
  and its number answering to no face (#919); four or more convex edges at a corner, every edge
  ending there named — a right pyramid's apex — closed the same way on one surface, the corner
  cleared before any edge is laid so that no cut carried past it takes the matter of a face its edge
  does not lie on: among flats the tip past the polygon through the crossings cut off where those
  lie on one plane, and the face it leaves, trimmed by the flats, numbered as that polygon after
  them; among rounds the corner cut back to the planes through the centre one radius from the first
  crossing's face square to the edges, taking nothing farther out than an eighth of the value past
  the corner's own faces, so that a block standing past that just above the apex is kept and one
  within it, which the cut would take whole, declined (#948), and the faces that leaves replaced
  once every round is laid by the piece of sphere their arcs bound, declined where the faces touch
  no one sphere and a round's arc is about another point; some of the edges at a convex vertex of
  four or more named and not all — two, rounds or flats, at a hip's foot on a box or on a slab so
  thin that the hip alone would cross the upright below the floor, or three or more flats at any
  such vertex, three of the four at a hip's foot, three hips of an apex of four whatever its shape,
  three or four of five, each a plane the part is cut by — each laid in turn and mitred against
  those laid before, its face ending across what the mitres leave of the faces round the corner, a
  corner on each edge ending there, and, laid before a later one ending there, on that one's walls
  (`sharing`, `completing`), each such corner to be gone once every edge is laid, taken by the later
  cut, or the step declined (`off_its_sides`, `keeps_a_corner_at`), so that every order lays the
  booleans' body or none — the chamfer on the upright and the hip above it declined so on a slab
  between `0.0606·d` and `0.1837·d` under the pyramid 10 by 6, and before that check is reached, by
  `Exact::cut_along`, on a slab thinner than about `0.1124·d` under the square pyramid or than
  `0.0606·d` under the pyramid 10 by 6, where the hip's flat takes all of the upright's: the hip
  laid first, the upright's cut leaves no face of its own, and the upright laid first, the hip's
  takes the upright's face away whole (#1083) — the others left sharp and nothing closing the
  corner, and three or more rounds declined, the fillet's `Apex` opening no corner partly named
  (#804, #942, #1031); rounds meeting only on a curved edge left to the laying's checks (#698)
  File: `solid/src/body/fillet.rs`, `solid/src/body/chamfer.rs`, `solid/src/body/exact/wedge.rs`;
  the step's edges read, its value bounded and its edges laid in turn in
  `solid/src/body/exact/wedge/step.rs`, where each set-back runs in `wedge/extent.rs` and how far a
  face runs there in `wedge/reach.rs`; the corners two edges meet at, and those three or more meet
  at, in `solid/src/body/exact/wedge/corners.rs`, where the corners of a face a step lays may stand,
  and those a later edge's cut is to take, in `wedge/sides.rs`, what two cuts beside a concave edge,
  or two fills beside a convex one, take past their corner in `wedge/overlap.rs`; a corner three or
  more edges meet at read, cleared where four or more do, and closed in
  `solid/src/body/exact/wedge/closing.rs`, the triangle three chamfers close it with, and the
  polygon four or more do and the tip cut before them, in `wedge/triangle.rs`, the piece of sphere
  three or more fillets close it with, and the cell cut before four or more, in `wedge/sphere.rs`,
  the axis it is read about in `wedge/sphere/chart.rs`, and the faces it replaces in
  `solid/src/brep/assembly.rs`; the pairs of edges facing each other in
  `solid/src/body/exact/wedge/pairs.rs`; two edges' set-backs reaching one edge of the body in
  `solid/src/body/exact/wedge/set_backs.rs`; the full round's section in
  `solid/src/body/exact/fillet/full_round.rs`; the chamfer's slope in
  `solid/src/body/exact/wedge/slope.rs`; a pair filled in through
  `solid/src/body/exact/wedge/fill.rs`
  Way in: `Body::fillet_edges`, `Body::chamfer_edges`, `Exact::cut_off`, `Step`, `Kind`,
  `Step::bound`, `Exact::in_turn`, `runs`, `span`, `reach_within`, `Meeting`, `admit`, `Beside`,
  `Flush::beside`, `overlap`, `Overlap`, `OVERLAPS`, `Exact::overlaps_covered`, `Exact::laid_as`,
  `closed`, `Closed`, `Corner`, `closings`, `cut_across`, `rounded_across`, `Exact::closed`,
  `Close`, `Closing`, `Apex`, `Clear`, `Exact::cleared`, `CLEARED`, `tip`, `polygon_across`, `cell`,
  `sphere_across`, `Corner::sunk`, `Corner::snug`, `slab`, `joined_across`, `hollowed_across`,
  `filling`, `sphered`, `brep::Body::replaced`, `facing`, `bound`, `reached_on_arc`, `crossing_on`,
  `completing`, `meeting`, `Pair`, `Together`, `Raise`, `Exact::laid_together`, `at_their_ends`,
  `past_two_faces`, `Exact::sloped`, `Wedge::raised_on`, `Wedge::taken_whole`, `Wedge::nearest_on`,
  `Exact::cut_on`, `behind`, `Exact::paired`, `Wedge::rounded_with`, `Wedge::rim`, `Wedge::square`,
  `Exact::rounded_as`, `Exact::closed_between`, `laid_before`, `chart::about`
- A chamfer and a fillet on the three edges at a corner of mixed sense in one step — two feet of a
  block standing on another and the upright above them, and on every foot corner of such a block at
  once, or the two top edges at an L's inner corner and the upright below them, or a foot and the
  upright above it, the other foot left sharp, or the mirror, a top edge at the L's inner corner and
  the upright below it, the other top edge left sharp (#846) — chamfered, the fill along the flat's
  foot held in the air, or the cut along the fill's top dug into the top, on the plane square to the
  sharp edge, its end a face numbered after the patches; filleted, the piece of torus over the whole
  arc and stopping on that plane along its tube's meridian, its end section a flat face numbered
  after the patches: the odd edge's outline laid first and the others going round it, each edge
  followed onto the body laid on since by its line and the faces it lies between. Among flats the
  odd edges laid alone, then the others with the edge where each odd edge's face meets the face they
  share — a flat's foot filled among the feet, a fill's top cut among the top edges — and mitred, as
  two steps would; among rounds each corner first filled up to the planes through the upright
  round's axis square to the feet, every edge then laid against that as alone, and the four faces
  the filling left replaced by a piece of torus about that axis, its tube of the radius and its
  centre circle twice it out, tangent to the four faces it meets, as #699 lays its piece of sphere;
  at the L's inner top corner, the mirror, the corner propped between the walls and those planes,
  every edge laid, the sector cut away and the piece of torus cut out — declined where the filling
  would swallow, or the clearing cut, a face of the body, a block standing where the patch sweeps.
  Where the convex odd edge leans on the face its two others share past `TANGENT`, the sketch's
  noise — a pyramid's hip above its two feet on a plate (#944); within it an upright a hair off
  plumb reads as upright and goes to the torus — the fillet lays no torus: each of the two others
  laid first, alone, held at the corner on the plane through the odd round's axis square to the face
  it shares with the odd edge, its end a flat face of its own section numbered after the patches,
  two ends at one corner each trimmed on its own; the odd edges, and the apex they close, then laid
  on that, each round running on down to the plate between the two ends and meeting it along one
  sharp edge, a wall of its prism lying on an end's plane merging into it; a foot left sharp at such
  a corner, or a step mixing one with a corner that does not lean, declined `Unsupported` in
  `Exact::round_the_odd` before any torus is tried. Each named edge's face numbered by its rank, and
  every patch — a flat's foot, a piece of torus, a corner closed on the way such as a pyramid's apex
  — past them by its corner's ranks; an odd edge whose other end closes a corner of one sense with
  edges of the list — an upright and its block's top edges, every edge of a standing block at once —
  laid with them first, that corner closed as #699 closes it, a post's upright between a floor plate
  and a ceiling plate, odd at both its ends, gone round at each, the ceiling's feet and piece of
  torus the mirror of the floor's (#847), and an odd edge whose other end meets the list any other
  way declined (#829)
  File: `solid/src/body/exact/wedge/odd.rs`, the way round by the edge of the odd edge's face — the
  chamfer's, and the end held in the air where an edge is left sharp — in `wedge/odd/edge.rs`, the
  piece of torus and what fills the corner before it in `wedge/torus.rs`, the way short of a leaning
  odd edge's round in `wedge/odd/leaning.rs`, the loop it replaces parted where it runs on the sharp
  edge's plane in `wedge/torus/loops.rs`, the loop replaced faces make and the replacement it shares
  with the piece of sphere in `wedge/sphere.rs`, the corner taken in `wedge/corners.rs`; the torus
  itself in `solid/src/brep/surface/torus.rs`
  Way in: `Odd`, `Around`, `corners`, `laid_first`, `alike`, `Exact::round_the_odd`,
  `Exact::round_the_edge`, `Exact::following`, `Exact::edge_on`, `ranked_patches`,
  `Exact::round_the_edge_at`, `ROUNDS`, `Exact::held_where`, `Held`, `Held::beyond`, `holding`,
  `ENDS`, `sharp`, `leans`, `held`, `Exact::short_of_the_round`, `Exact::laid_at`,
  `Exact::through_a_torus`, `Exact::torused`, `parted`, `brep::Body::with_arc`,
  `brep::Body::replaced_by`, `filling`, `clearing`, `sector`, `axis_at`, `lap`, `Exact::patched`,
  `Torus::through`, `brep::Body::renamed_by`
- A chamfer and a fillet on several edges in one step: the four long edges of a block, each face
  numbered by its edge's rank, one value reduced for the whole step and reported with the value
  asked, the full round on a top and on a prism with slanted sides, the round bottom in a slot, the
  ridge and the valley, an outward edge beside an inward one, a tread, a square bar, two alternate
  top edges of a hexagonal prism, after a change of size, and the lists it declines — empty, a lost
  name, two names for one edge (#698)
  File: `solid/tests/a_chamfer_and_a_fillet_take_several_edges_in_one_step.rs`
  Way in: `Body::fillet_edges`, `Body::chamfer_edges`
