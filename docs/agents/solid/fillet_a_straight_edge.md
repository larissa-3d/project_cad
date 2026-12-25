# The exact kernel: filleting one straight edge

Read this page when the work touches a fillet of one straight edge or of several: `Body::fillet`, the round it lays, the corner it closes, and what it declines.

It holds one item of "What the kernel can do, and what is left": fillet one straight edge.

What is left to other pages: The chamfer, whose step this one is with a radius, is on [`chamfer_a_straight_edge.md`](chamfer_a_straight_edge.md).

Back to the [`larissa_solid` index](README.md).

## What it can do

- **fillet one straight edge** (#697, `Body::fillet` in `body/fillet.rs`,
  the cut in `body/exact/fillet.rs`): the chamfer's step with a radius, the
  edge replaced by one cylinder of that radius tangent to both its faces.
  The two are one step (`Exact::cut_off` in `body/exact/wedge.rs`): the edge
  found by its name and read as a `Wedge` — straight, between two flat faces
  meeting outwards, on no tangent chain, each face with the way it faces,
  the way into it and its reach — a prism raised along it and cut from the
  body, the wall of the prism's first run renumbered as the face the step
  names, and the same check of what the cut left. What differs is the value
  and the section. The radius is not the set-back: each face stops where the
  round takes over, `r / tan(α/2)` from the edge, `α` the angle the faces
  meet at inside the matter — the radius itself at a square edge, more at a
  sharper one, less at an obtuse one. A radius the faces cannot give is
  reduced to the one whose set-back is the nearer face's reach,
  `reach · tan(α/2)`, the reach read as the chamfer reads it, so at most one
  face is consumed whole and the round runs on to what lay beyond it — a
  block's top taken whole leaves the round meeting the back. An infinite
  radius is reduced like any other too large, and `Filleted` reports the
  radius asked and the radius taken. The floor is the chamfer's, read twice,
  and under either a radius is `Declined::Distance`: on the radius itself —
  not a number, nought or less, or shorter than four hairs
  (`Scale::hair`) — and on how far the round taken would stand off the two faces
  at the middle of its turn, where it stands furthest from both,
  `r · (1 − sin(α/2))`. The second grows with the radius, and an edge bent
  nearly flat keeps it small: on a part of 30 bent to 179.9°, the round
  stands off the two halves by under four tenths of a millionth of its
  radius, so a radius under about 6.3 is declined, and a larger one, up to
  the 17 189 the halves give, rounds the edge soundly. Within about one
  tolerance of the faces the kernel reads the round onto them: on fronts
  bent from 170° to 179.9°, such a round came back flat on one of the
  halves, or was declined for another reason — `Unverified`, `Tie`,
  `Profile`, `Unsupported` — while one standing some two tolerances off was
  rounded soundly. The floor keeps the chamfer's four hairs rather than that
  edge, read at the part's scale: one hair is how far the kernel moves an
  operand to lay it on another, so a round within a few of the faces may be
  laid back on them. A result whose round is no face of its own — some face answering to its number,
  each curved and answering to nothing else, the edge gone — is declined
  `Distance` too: a net the floor leaves nothing to catch. The section
  square to the edge (`Wedge::rounded`) starts with the arc from where the
  round touches the second face to where it touches the first, about a
  centre a radius in from each; it goes on square off the first face to a
  margin outside it, along that margin to the cap or the corner the
  chamfer's section is topped with (`Side::top`, `wedge/section.rs`), back
  along the second face's margin, and square down to the round. The margin
  is the chamfer's — an eighth of the set-back, never under the least margin
  — and the prism is carried along the edge as far as the chamfer's is. The
  round's cylinder touches each face along the line its side lies on, which
  the cut reads as a tangency (`Relation::Tangent`), as it reads a hole
  bored flush against a wall; the prism's wall off the round, square to the
  face, meets it along the same line, and that line is an edge of the face
  and of the round. The round is numbered where the steps' numbers ended,
  the count moves on by one, and no other face changes its number; the STEP
  export writes the round on its cylinder. It is trimmed at the edge's ends
  as the chamfer is: a hexagonal prism's top edge runs on past both its ends
  to the walls beside them, a trapezoid's slanted top edge is trimmed by the
  front and the back it meets, and a slot's front runs on over a round
  turning in from its end at a few degrees, trimmed by the round's wall. Two
  edges a join bridged into one are rounded whole. Declined, as the chamfer
  is, `Lost` for an edge its name no longer finds and `Unsupported` for one
  that is no wedge or a cut that left anything but its round; a concave
  edge is filled in, in [`fill_a_concave_edge.md`](fill_a_concave_edge.md). One end the chamfer takes and the fillet does not:
  a round leaving the edge's end outwards bulges past the edge's face beyond
  the end corner. The chamfer's face runs on over that bulge while the
  prism's side reaches it; the matter the bulge holds above the round's side
  belongs neither to the round nor to the face, and no one cylinder takes
  it, so the prism's wall square to the face cuts it off there and leaves a
  face of its own, and the step is declined `Unsupported` — a slot whose
  round leaves its front at 2.9° outwards, standing a quarter of a hundredth
  past it, rounded by 1. An edge bent nearly flat is rounded like any other:
  the prism's walls off the round stand square to the faces, so it needs
  none of the chamfer's narrowing where a face lies nearly flush, and a
  front bent anywhere from 150° to 179.9° either rounds a radius soundly or
  declines it as too short, from the most its halves give down to a
  ten-trillionth of that. Set aside: that outward end, which only a blend of
  its own would round; the rounds standing between some two tolerances and
  the floor off the faces, which the kernel builds soundly on a bent front
  and the floor declines; and the knife edges the chamfer is tested on,
  which the fillet has no test for.
- On a part read from a file whose corners stand off its edges (#1290),
  what closes a corner of a chamfer or a fillet is read off the lines of the
  edges that meet there, which their faces hold, not off the vertex: the way
  each edge runs (`away`, in `body/exact/wedge/corners.rs`), and where the
  round of the odd edge of a corner of mixed sense has its axis (`met`, in
  `body/exact/wedge/odd.rs`). Read from vertex to vertex, a way leans off its
  edge by what the corner is off, and a plane square to it cuts the edge's
  round in an ellipse, along which no sphere closes the corner. A corner that
  lies where its edges end is read as it was, to the bit.
