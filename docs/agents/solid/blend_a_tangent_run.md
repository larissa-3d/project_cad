# The exact kernel: chamfering and filleting a closed run of tangent edges

Read this page when the work touches a chamfer or a fillet of a closed run of tangent edges: `body/exact/wedge/tangent_run.rs`, how it is read, laid and guarded, and what it declines.

What is left to other pages: Straight edges are on [`chamfer_a_straight_edge.md`](chamfer_a_straight_edge.md) and [`fillet_a_straight_edge.md`](fillet_a_straight_edge.md), a whole circle on [`chamfer_and_fillet_a_circular_edge.md`](chamfer_and_fillet_a_circular_edge.md).

Back to the [`larissa_solid` index](README.md).

## What it can do

- **take a whole run by the name of one edge** (#1403,
  `Exact::blended_round`): the loop of a flat face made of lines against flat
  walls and arcs against cylinders, all square to it and meeting it outwards —
  the top of a plate with rounded corners, a slot, the rim of a pocket. The
  loop is a run where, at every corner, three edges end and no more, the third
  being the straight upright between two walls that face one way there within
  `TANGENT` (`wedge/chain.rs`). An upright stands there in every raised
  outline, so that "only the two edges of the run end there" would never hold.
  Several names on one run give the body one of them gives.
- **go up to one sharp corner** (#1467, `Corner::tip`): at one corner of the loop,
  and one at most, two lines may meet sharply round the matter, as at the tip of
  a teardrop or of a plate with one corner left sharp. The blend's two ends meet
  there on the plane halving the corner. For an inside angle θ and a value `v`,
  the corner set back in the flat face stands `v / sin(θ/2)` from the tip, each of the two
  lines set back loses `v·cot(θ/2)` of its length, and one edge joins that corner
  to the one down the upright: a segment for a chamfer, a quarter of an ellipse
  for a fillet, read off `relation` of one of the two cylinders and that plane.
  Two sharp corners are no run: each edge is read alone, as a box's are. A run
  that ends on a wall at each end is #1479.
- **lay it without a boolean** (`tangent_run/laid.rs`): cut piece by piece, a
  torus would meet a wall it is tangent to about another axis, which the
  kernel does not hold. Each corner of the run gives way to one set back in the
  flat face and one down the upright, the value from it, and the section square
  to the run joins them: a segment for a chamfer, a quarter circle for a
  fillet. Along each edge a plane or a cylinder, a cone or a torus is bounded
  by two such sections, a copy of the edge set back and one lowered. The flat
  face and the walls keep their surface and their number; `Body::relaid`
  checks that every face touched holds its edges.
- **reduce the value to the least round corner** (#1417, `tangent_run/most.rs`,
  `Outline::taken`): asked for as much as the least radius of the corners the
  matter is within, or more, or less by no more than the shortest cut the kernel
  makes, the whole run is blended at that radius, and `taken` is the radius
  itself. The arc set back is a point there, the middle of the corner: a chamfer
  lays a cone up to its apex, a fillet a piece of a ball whose pole it is, and
  the flat face keeps a sharp corner where four edges end. An arc within the
  tolerance of that radius comes to a point too; one a little wider would leave
  a sliver, and declines the step. A corner that turns away from the matter sets
  no limit.
- **reduce it to the height of the walls** (#1423, `tangent_run/foot.rs`), where
  that is less than the corners give, and by the same reading of a hair. Every
  wall has to be of one height and to stand on a flat face level with the
  run's, by one edge, with nothing else ending at its corners: a plate's
  bottom, a pocket's floor, the wider face round a boss. The walls and the
  uprights go, their numbers with them, and the blend ends on the edges they
  stood on, which the foot keeps as they were. At a height that is the corners'
  radius too, it comes to its points and to the foot at once.
- **take a key at half its width** (#1431, `tangent_run/key.rs`): on two parallel
  lines and the half circle at each end, that is the radius of the ends, where
  the lines set back meet too and nothing is left of the flat face. Its number
  goes. A fillet lays one half cylinder and a quarter of a ball at each end,
  read about the line through the two feet of the half circle between them: a
  pole elsewhere would stand within that circle. A chamfer lays two slants up to
  one ridge and half a cone at each end. Walls as high as half the width go at
  the same time. The ends have to be that radius to a billionth of it, where a
  corner elsewhere is held by the kernel's tolerance: that is microns metres from
  the origin, and what they leave of the flat face would be lost all along.
- **answer to one number**: every face laid is numbered where the steps'
  numbers ended, one face apiece. A step of one edge keeps one number in
  `larissa_part`, so that the faces after it are found again however many edges
  the run comes to have. A chamfered run therefore has no one plane: no sketch
  is laid on a single flat of it, and one laid on the flat of an edge that
  becomes part of a run is adrift (`Body::plane_of` answers only where
  `is_flat` does).

## What keeps it from a wrong body

The checks on a body laid read its loops, not whether two of its faces cross:
a tunnel through the matter taken off would be kept, a wrong body with no
word. Two questions are answered before anything is laid.

- **Does the run leave itself room?** (`tangent_run/most.rs`) An arc with
  the matter within it has to come to a point or keep a radius, and the outline set back
  by the value has to stay further than it from every piece of the outline but
  the one it was set back from and the two next to that one, which cannot come
  nearer: they are tangent and turn a quarter at most each. Beside a tip a line is
  read over what the tip leaves of it (`Piece::kept`), and has to be left some:
  a value past that is declined, not reduced. Two pieces set back
  to one point part from each other there as the sine of what the outline turns
  between them, and are read so beside it (`Outline::parts_from`).
- **Is the matter taken off matter alone?** (`tangent_run/clear.rs`) It is a
  ring, each point of which stays in it when raised to the flat face or carried
  straight out to the walls. A face reaching into it without an edge there
  would, if upright on the flat face or level with it, run on until it crossed
  the flat face or a wall, which no body does but along an edge: the edges of
  such a face are read alone. Any other — a tilted plane, a cone, a ball, a
  leaning bore — is read by a box round the whole of it. The edges of the run's
  own faces are read with the other face each bounds, or, between two of them
  — what is left of an upright under a hole through it — alone.

Each distance to the ring is never more than the true one, so that a doubt
declines, and no curve is read by samples alone. A line, a circle and a conic
have their extent in closed form. The curve two walls meet along has a bound on
how far it strays from the middle of a stretch (`Meet::stray`,
`brep/meet/stray.rs`): on a cone, or round a ring, the stretch is held in a
strip of one wall whose two sides stand clear of the other wall, and so cannot
be crossed; two cylinders or elliptic walls, or a cylinder and a ball, have a
greatest speed. A stretch with no bound, or one too wide to tell, is halved,
and what is left without an answer declines the step. Samples missed the spike
a thin cylinder leaves on a cone along one of its rulings.

The box is what declines too often: a leaning bore or pocket breaking out of the
flat face beside the run, clear of it where its box is not.

Down to the foot of the walls, the edges the blend ends on are its own. The
faces of the foot are level with the run's, and so are read by their other
edges: a hole through the plate, or a pit in its bottom, is held off the ring
as anywhere, and what stands on the other side of the foot's edges, a pit beside
a boss, is out of it.

Outside a tip, the nearest point of the outline is the tip itself, on both lines:
`Piece::off` reads such a point as out of the matter, though it may stand on the
matter's side of one of them carried on.

## What it declines

`Unsupported`, all read at the value taken: one that brings two set-backs
together — a line shorter than what a tip takes of it, a teardrop asked for the
radius of its round, a neck, two sides that face each other on anything
but a key, a key whose ends are a hair apart —; one as large as a wall is high
where the walls are of uneven height, or bored, or stand on a foot that leans, is
blended already or is flush with another wall; an arc left a sliver; something
else of the part in the matter taken off, or nearer than the shortest cut the
kernel makes. Read as any other edge, and declined as a tangent chain is: a run
that does not close, one whose sharp corner is between a line and an arc or
hollow in the matter, one to be filled in, one with a wall that leans or a cone
in it, one past a corner where a fourth edge ends, edges of two runs, or of a
run and others, in one step. The value is reduced to a round
corner and to the height of the walls, and to no other limit; what is to come is
in #1204.
