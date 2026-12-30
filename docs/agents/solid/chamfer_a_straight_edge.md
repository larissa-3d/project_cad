# The exact kernel: chamfering one straight edge

Read this page when the work touches a chamfer of one straight edge or of several edges of a step: `Body::chamfer`, the cut and the join, corners where edges meet, and what a chamfer declines.

It holds one item of "What the kernel can do, and what is left": chamfer one straight edge.

What is left to other pages: The fillet is on [`fillet_a_straight_edge.md`](fillet_a_straight_edge.md), the fill of a concave edge on [`fill_a_concave_edge.md`](fill_a_concave_edge.md), a circular edge on [`chamfer_and_fillet_a_circular_edge.md`](chamfer_and_fillet_a_circular_edge.md).

Back to the [`larissa_solid` index](README.md).

## What it can do

- **chamfer one straight edge** (#696, `Body::chamfer` in `body/chamfer.rs`,
  the cut in `body/exact/chamfer.rs`), a step of the kernel beside the join
  and the cut; the step of the history that calls it comes with the
  application (#695). The edge is found by its name, as [`face_and_edge_names.md`](face_and_edge_names.md) says, so a change
  of size, a move or a turn upstream cuts the same edge again. The distance
  is the set-back along each of the edge's two faces, as in every CAD tool,
  not the width of the face laid between them. A distance the kernel
  cannot set a cut back by — not a number, nought or less, or shorter than
  four hairs (`Scale::hair`), within which the kernel would read the
  chamfer's plane and corners back onto the edge and its corners — is
  `Declined::Distance`, before the edge is looked for; past that floor a
  chamfer is cut, a hundred-thousandth on a block as well as a ten on it.
  An infinite distance is reduced like any other too large. A distance the
  faces cannot give is reduced to the nearer face's reach — how far it runs
  from the edge, square to it, to the nearest true corner of its boundary
  off the edge's line, or to where a round or a conic of its boundary turns
  back that way, read off the exact curves, so a D's top reaches the crest
  of its arc whichever way the part is turned, and a hole drawn as one
  whole turn is read from where its turn starts as well as round it — so
  at most one face is consumed whole, and `Chamfered` reports the distance
  asked and the distance taken. The cut is a prism raised along the edge
  and cut from the body (`Wedge` in `body/exact/wedge.rs`, the section in
  `body/exact/chamfer/prism.rs`): in a
  section square to the edge, the corner between the chamfer's plane and
  the edge's two faces, each face pushed out by a margin, an eighth of the
  distance; capped a margin above the edge where the faces meet so sharply
  that the cap is wider than the margin, as on a knife; and carried along
  the edge's line. Past an end it is carried past, it goes a margin beyond
  the furthest the faces meeting the edge there but its own two reach
  along the line, read off their edges, poles and bulges rather than a box
  round them, so that how the part is turned changes nothing — all the
  matter its section takes past that end lies behind them — and no
  further: a second boss standing in line as high is left alone, though
  the edge's own faces run on to it (#924). Past an end it stops flush at
  (below) or is held at, and at either end of a fill, it goes a margin
  beyond the body's box, the trim deciding where it ends. Where the
  chamfer's plane lies nearly flush with a face, as on an edge bent a
  degree off flat, the face is pushed out by less, so that the prism's run
  on the chamfer's plane ends no further than the distance past its
  set-back; a face too nearly flush for that — pushed out by less than two
  hairs — is declined `Unsupported`. However short the distance, the margin
  is never under three square roots of the relative tolerance times the
  part's reach, more as the edge flattens: a raise refuses a section whose
  area is under its tolerance times its reach. Nor is it under two hairs
  (`least_standoff` in `wedge/section.rs`), within which the prism's walls
  would be laid on the faces: the larger of the two only on a part read with
  a slack (#1290), whose corners are closed as
  [`fillet_a_straight_edge.md`](fillet_a_straight_edge.md) says, last. So the
  prism stands outside the part by no more than about the distance taken, or
  that least margin where it is larger. However far it stands
  out, the step lays it at the part's scale, as it lays every solid it
  cuts or joins — at that solid's own reach where a join takes the part
  further — so that neither the step nor any later one decides or draws
  coarser for it (#1023). Its wall on the chamfer's plane is the one face the step
  names, numbered where the steps' numbers ended, and the count moves on by
  one, so no other face changes its number. The chamfer is trimmed by the
  faces it meets at the edge's ends, as the usual CAD tools trim it: where
  one of them leaves the edge at an obtuse corner, or a round meets the
  edge's end at a few degrees, the chamfer's face runs on past the end
  corner until it meets that wall — a hexagonal prism's top edge, the
  slanted top edge of a trapezoid. Two edges a join bridged into one, which
  both names find, are cut whole: one edge on screen, one chamfer (case 2
  of #683, Tom, 2026-11-05). Declined, never cut wrong: an edge its name no
  longer finds is `Declined::Lost`, gone or split, as `Body::lost` says.
  `Declined::Unsupported` is an edge that
  is not straight between two flat faces, one running on
  tangentially into the next edge of either face's loop — a tangent chain,
  taken only where it closes round a flat face, one sharp corner at most (#1467)
  ([`blend_a_tangent_run.md`](blend_a_tangent_run.md)), read within a sine of a
  millionth, well above what a solved sketch leaves between a round and
  the run drawn tangent to it and well below any corner a hand draws — or
  one whose cut, carried along the edge's line, would take matter beyond
  the faces it meets at its ends. That last one checks what the cut left:
  no face of the prism but its chamfer, the chamfer in one piece, each of
  its corners on one of the edge's faces, or on an edge ending at a convex
  corner the edge ends at alone (below), and every face the body held
  still there but the edge's two, which the chamfer may consume, and a
  piece an earlier cut parted from either of them, which may go too. An edge
  ending where matter lies past it, behind the one flat face it runs into
  there — an arm's edge running into the stem of an L, a pocket's rim, an
  upright of a block standing on another — stops flush instead (#801,
  `Exact::laid_flush` in `body/exact/wedge/flush.rs`): the prism is trimmed
  on that face's plane as a fill's is, and that face grows by the cut's end
  section and keeps its number. Where the face it runs into is curved, or
  is not one face, the cut is carried along the line and the check
  declines what it takes, but at a convex corner the edge ends at alone
  (below). Two such edges of one step meeting at a corner
  whose third edge is concave and left out of the list — the L's two top
  edges at its inner corner, two edges of a pocket's rim — each stop flush
  there, and the later takes with it what both prisms, carried past the
  corner, hold beyond both faces they stop on (`wedge/overlap.rs`): the two
  flats or rounds run on into a mitre, a line among flats and an ellipse
  among rounds, down to the concave edge, left sharp and one value short of
  the corner, and no face is laid there. An edge between two such corners
  shorter than its set-backs reach along it — the chamfer's foot round a
  chamfered upright, the fill's top edge at a filled inner corner — has the
  two overlaps at its ends meet across it, and alone it ends in a point on
  both faces it stops on, off its own two. Laid before an edge it meets, its
  face may end on the plane it stops on there, and an overlap laid before
  the other leaves a face standing on one end plane past the other until
  that one is laid: an overlap's faces are numbered apart, from `OVERLAPS`,
  so that the check of each edge passes over them, and the step is declined
  should one still stand once every edge is laid. A known limit: a hair past
  the value at which the short edge's two trims meet — a fillet of 0.7072 on
  the chamfered upright's three feet, or on the filled L's three top edges,
  just past √2/2 — the rounds the step leaves fail the check that each
  stands as a face of its own (`Exact::filleted`), and the step is declined
  `Distance` in the two orders that name the short edge between the other
  two; 0.70711 and 0.7075 are laid. An end the edge runs into several
  faces at is carried past where it is a convex corner the edge ends at
  alone — no other edge of the step ending there, and every edge that
  does straight between two flat faces meeting outwards: a hip's foot on
  a box, or a pyramid's apex, where four edges end (#943,
  `corners::crossed` in `body/exact/wedge/corners.rs`). There, as at a
  corner of three, the prism takes what of it lies inside the corner and
  nothing beyond: each of its lines stops on the last face round the
  corner it meets, so the flat or the round ends across those faces, its
  end kinked where it crosses from one to the next, a corner on the edge
  between them, which the check takes as on a side. Some of the edges
  ending at such a corner named and not all are carried past it the same
  way (#942), each laid in turn, the later mitred against the earlier as at
  a corner of three, the others left sharp and no face laid at the corner.
  Two of them are built chamfered or rounded — at a hip's foot, the hip, an
  eave or the upright under it, on a box, or on a slab so thin that the hip
  alone would cross the upright below the floor, as long as the slab stands
  above the windows below. Three or more are built chamfered at any convex
  vertex of four or more — three of the four edges at a hip's foot, three
  hips of an apex of four whether or not its four flats would cross on one
  plane, three or four of a five-sided apex — each flat a plane the part is
  cut by, since what two flats both take needs no face of its own. The
  earlier edge's face, carried past the corner, may end on the walls of a
  later one there (`corners::sharing`), and once every edge is laid each
  corner it kept on them is to be gone, taken by the later cut
  (`Exact::keeps_a_corner_at` in `wedge/sides.rs`), or the step is
  declined: every order lays the booleans' body or none. Declined so, in
  every order, until #1083 builds it: the chamfer on the upright and the
  hip above it on a slab between `0.0606·d` and `0.1837·d` under the
  pyramid 10 by 6, where the upright's flat takes one of the two corners the
  hip's leaves on the floor and not the other. On a slab thinner still —
  under `(√6/4 − 1/2)·d`, about `0.1124·d`, beneath the square pyramid, and
  under `0.0606·d` beneath the pyramid 10 by 6 — the hip's flat takes all
  of the upright's, and the same pair is declined in every order before
  that check is reached, by the check each cut has as it is laid
  (`Exact::cut_along` in `body/exact/wedge.rs`): the hip laid first, the
  upright's cut leaves no face of its own; the upright laid first, the
  hip's cut takes the upright's face away whole. That too waits on #1083.
  Three or more rounds there
  are declined: the kernel has no surface yet for where they meet beside a
  sharp edge (#1031). A round leaving
  the edge's end at a few degrees inwards trims the chamfer like any other
  end face; one leaving it outwards dips outside the edge's face past the
  end corner, by `r·(1 − cos θ)` for a round of radius `r` leaving at `θ`.
  The prism stands off the edge's faces by the least margin a raise takes,
  whatever the value, and a cut's by as far again as a curved end face
  dips past them, read off that face's boundary when the wedge is read
  (`dip` in `wedge/reading.rs`): it then takes all of the round past the
  face, and nothing standing in the air beside a face that the chamfer
  itself never reaches — a lump clear of the cut, or a low block beside a
  standing block's upright, is left whole (#873). Main's prism stood off by
  an eighth of the distance, which stood in for that dip and declined a
  chamfer too small to reach it. A cut that would take a tab beside the
  edge away whole is declined.
