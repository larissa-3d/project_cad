# The exact kernel: chamfering and filleting a circular edge

Read this page when the work touches a chamfer or a fillet on a circular edge: `body/exact/wedge/circular.rs`, and what it does and declines.

It holds one item of "What the kernel can do, and what is left": chamfer and fillet a circular edge.

What is left to other pages: Straight edges are on [`chamfer_a_straight_edge.md`](chamfer_a_straight_edge.md) and [`fillet_a_straight_edge.md`](fillet_a_straight_edge.md); arcs running on into tangent lines are on [`blend_a_tangent_run.md`](blend_a_tangent_run.md); a chamfer and a fillet on a curved edge still left are on [`what_is_left.md`](what_is_left.md).

Back to the [`larissa_solid` index](README.md).

## What it can do

- **chamfer and fillet a circular edge** (#700, `body/exact/wedge/circular.rs`):
  a whole circle named alone between a plane and a cylinder or a cone about
  its axis — a bore's rim, a shaft's top, a boss's foot. The edge is read as
  the wedge its section through the axis is where it starts, as a straight
  edge's is read, its reach the nearer its two faces run from it all round
  the circle — to where a line of a face's boundary comes nearest the axis,
  or to the axis itself. The tool's section is the straight edge's, drawn by
  the same `Wedge::prism` or `Wedge::rounded`, but turned whole about the
  axis rather than raised along the edge, so a chamfer lays a cone and a
  fillet a torus, numbered where the steps' numbers ended, cut from the body
  or, where the faces meet inwards, joined to it, and checked as a straight
  edge's cut is — but for its corners, read on the true surfaces of the
  edge's two faces rather than on their planes at one point
  (`Exact::cornered_on`). A section reaching past the axis — a shaft's top chamfered
  to its centre, the top taken whole — is cut back to the axis first, so the
  cone ends on a point there. A fill's face squared off a wall taken whole
  lies on the face beyond — the top of a boss whose wall the fill takes —
  and answers to that face's number alone, as a straight fill's does
  (`Exact::merged_at`). Where the room a face gives is set by another
  feature on it — a second bore, the block's side, the outline of the face
  a boss stands on — the value taken is the gap, and the blend's circle in
  that face touches the feature at one point. A chamfer's cone meets the
  feature's plane or wall along a conic the kernel builds; a fillet's torus
  meets a plane along its axis or a cylinder of a parallel axis along a
  curve it builds none of, and such a pair is let through where the round's
  band, bounded by circles about its axis, stands within the cylinder about
  that axis the other surface stands outside of, its bulge that way clear,
  and its farthest circle short of the other or past it by no more than
  `ε²/2ρ`, so that the two points it would cross the other at stand within
  the tolerance of each other — the crossings' own reading of a touch
  (`brep/combine/clear/round.rs`, `touching`): the two meet only where that
  circle touches the other, which its crossings find. A circle past it by
  any more, even within the tolerance, crosses it at two points the
  tolerance tells apart, the band crossing it between them along a curve
  the kernel does not build, and the boolean laid the operands side by side
  as two shells cutting into each other; such a pair stays declined. An arc of a circle on no closed tangent run (one sharp corner at most, #1467), a circle among other edges of the list,
  and a circle between any other two faces are declined `Unsupported`, and so
  is a face bounded by a curve other than a line or a circle, whose nearest
  no closed form says.
