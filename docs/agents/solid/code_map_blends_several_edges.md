# larissa_solid — chamfers and fillets on several edges, first half

Where a chamfer and a fillet on several edges in one step live. The row is long, and is cut in two pages.
The row of the chamfer and fillet on several edges is one long list of cases. It continues in
[`code_map_blends_several_edges_continued.md`](code_map_blends_several_edges_continued.md),
where it ends with its files and its way in.
Back to the [crate page](README.md).

- A chamfer and a fillet on several straight edges in one step, at one value: every edge's wedge
  read on the body as given, the list declined where it is empty, finds one edge twice, or two of
  its edges meet at a corner that is neither convex — every edge ending there straight between two
  flat faces meeting outwards — nor two of one sense beside an edge of the other left out of the
  list, nor two concave beside a third concave, nor three of mixed sense (#829), or an edge of a
  full round meets another at a corner but the edge at its end, bounding the face that is gone and
  meeting both its edges, or the two edges of a pointed end, or of a notch beside its concave
  upright, each bounding that face and meeting one of its edges and the other where no third edge of
  the list ends but a convex one — the upright at a point's tip, rounded at the full round's radius
  too and the three closed there by a piece of sphere about the crown's axis, which the full round
  touches at the crown alone (#837), the concave upright at a notch's bottom declined (#914) —, or
  one of a notch's alone, meeting one of its edges and stopping flush at the notch's bottom on the
  sharp wall's plane where no other edge of the list ends, the full round's prism cut whole and
  ending on that wall along an ellipse whatever the order, a round laid before it that the wall's
  plane leans across running on past its shoulder to the wall the full round takes (#917), or any
  upright, not bounding that face, meeting one of its edges at a convex corner where no third edge
  of the list ends — at either end of the part, under a full round along the top or over one along
  the floor, the two uprights at one end a standing full round themselves, or where the edge at its
  end ends too, the three closed there by a piece of sphere, or where an edge of a pointed end ends
  too, at its shoulder, the three closed there by a piece of the sphere under the crown, the full
  round ending square on the plane through its centre and the pieces at both shoulders sharing the
  crown alone (#911) — whose rounds are laid at the full round's own radius and mitred against their
  neighbours as against any round at a convex corner, or beside a concave one at a notch, the three
  mitres meeting at the crown, an upright's on one ellipse from where the full round leaves the face
  the two share to where the upright's round leaves its other face, the crown at a square end, or an
  edge of a round bottom meets any but the edge at its end, bounding the face that is gone and
  meeting both its edges — the floor's edge on a pocket's end wall, under a round bottom along the
  floor or at the foot of a standing one of the two uprights there, its faces meeting inwards too —
  whose fill is laid at the round bottom's radius and meets it in a valley on two ellipses, down to
  where both touch that face's plane (#838), or an upright at a pocket's end, its fill laid at the
  round bottom's radius too, meeting it in a valley beside the floor's end edge left sharp, where
  every edge ending at that corner meets inwards, or closed with that edge by a hollow piece of
  sphere, a pit's upright where the floor drops over a convex edge declined (#919), or the two edges
  of a pointed or a notched end, each meeting one of its edges where every edge ending there meets
  inwards and the other through the end's other edge, their fills laid at the round bottom's radius,
  each meeting it in a valley and the two meeting in a valley at a point's tip or mitred outside a
  notch's upright left sharp, the pair's prism trimmed flush on both end walls, each half on its own
  whatever the order — what lies past either at a point, past both at a notch, past each on its own
  edge's side of the plane midway between them at a stepped end whose walls share no edge and stand
  square to the edges, the step kept whole — the merge rejoining the edges either side of every
  corner on the plane of the face gone, at either end, where the seam between its two walls ends
  among them, and a fill taking an overlap rejoining the valley an earlier fill stopped on its
  wall's plane, the round bottom alone, or at a point with an upright at a shoulder, ending flush on
  both end walls too, and at a point the upright at its tip, named with both edges, filled and
  closed with them by a hollow piece of sphere, one notch edge alone, both with an upright at a
  point's shoulder or the one at a notch's tip, and a round bottom ending on two faces where either
  has air past it — a slot widening past the end of one edge — declined (#921), and one ending on
  the two walls of a stepped end where either stands at a slant to the edges declined (#1021), and a
  list mixing senses at such an end — a slope with the tread's end edge, a round bottom with a
  convex end edge such as an open slot's end, a standing round bottom with the rim above it — let in
  by `at_their_ends` and refused by the laying, a cut and a fill meeting there not commuting, or an
  edge of a slope or a crease meets any but an upright meeting its cut at a convex corner — the
  front's upright at an end of a tread's nose, its flat laid in turn and mitred against the slope
  along the line where their planes cross, as #699 mitres two flats, the slope read and laid from
  the body as given whatever was laid before it (#814) — the tread's side edge declined with them
  (#935) (#699, #801, #803, #843, #837); the value reduced to the most each edge gives alone and,
  for two parallel edges facing each other across a face they share, to what keeps their set-backs
  from crossing on it, and for any two not meeting at a corner, to what keeps their set-backs from
  reaching one point of a straight edge bounding a face of each — the edge where the face one ends
  on meets a face of the other, or the edge between two that are not parallel on a face they share
  (#792), or on an arc of a circle bounding a face of each, where the larger of their depths is
  least along it (#823), a crossing on an edge of the list itself bounding them only once that
  edge's own set-back closes between theirs, whatever the order the list names them in, the later of
  the two then ending on that edge's walls until its own cut takes the crossing away (#822), each
  set-back reaching only where its blend runs — between the faces its edge ends on, or the mitres an
  edge laid before cuts it to, or that two edges beside one of the other sense run on into whatever
  their order — and each edge's reach read the same way for what stands on its faces — the foot of a
  block standing on the face counted at its corners inside the sweep and where it enters it, never
  at a corner past where the blend stops — the face's own outline read whole (#829) but for a corner
  of a straight edge of it past a mitre at the blend's end, where another edge's blend takes over,
  and an edge's end at a corner of mixed sense it goes round read as the plane square to it there,
  past which it never runs (#863); each edge laid in turn at that value, its face numbered by its
  rank in the list, and two whose set-backs meet across their face laid as one — the fillet's full
  round on a top or its round bottom in a slot, one face answering to both numbers, at the radius
  tangent to the three faces, and the chamfer's slope where a cut's flat and a fill's lie in one
  plane, a tread's nose and foot, the cut and then the fill laid at the value their set-backs meet
  at, one face answering to both numbers (#791) — and wherever the two flats lie at an angle the
  kernel tells from none, within `TANGENT`, a riser turned or leaning by a hair among them, the fill
  raised along the cut's edge on the cut's plane, its run going on behind the riser by as far as the
  two edges part across the part and the shortest set-back the kernel keeps, then cut back to the
  riser's own plane by a box standing on it, so that it ends where the cut's plane crosses the riser
  — but where the fill's set-back reaches within that of the riser's top, the riser taken whole, the
  slope laid through the riser's top edge parallel to the fill's own flat, the cut raised on it
  along the foot's way and the fill on the cut's flat, so that the slope meets the taller block's
  top along that edge however the riser is turned, the distance reported taken the nearest the slope
  stands to either edge, down the nose's front at one end, and its corners at a mitre with the
  front's upright laid before it left there, whatever the order (#928) — and where their flats lie
  at an angle the kernel tells, a tread whose front leans, the two meeting in a crease at that
  value, each answering to its own number, the fill's flat checked on its own, the cut laid first
  whichever is named first (#812); a chain of such pairs, a flight's noses and feet each tread as
  deep as each riser is high, laid as one slope across it at its last edge's turn, every cut first
  and then every fill, each in the order of its faces' numbers whatever the list's, at the least of
  the chain's values, every fill and every other cut on the first cut's plane, one face answering to
  every edge's number, a leaning flight's chain, its riser upright, its flats on two planes — read
  by their facing and how far each stands off the other's plane — laid edge by edge by their own
  prisms, cuts first, each flat checked as left alone on the body, the foot's and the second nose's
  flats one slope across the riser and the first nose's flat meeting it in a crease, in every order
  (#926), the same flight with its riser turned by a hair declined once laid, where the crease
  leaves a sliver of the tread or the riser two of the chain's edges share (#926), a chain whose
  flats lie on more than two planes — a leaning flight whose top rises, two creases — declined
  before anything is laid (#813, #985), and one whose second nose's flat stands a hair off the
  foot's declined once laid, the two in two faces (#985), and one whose riser strays from one plane
  by a hair — turned, tipped back, or a hair higher than its tread is deep — one slope too, each
  other cut's run going on past both its faces into the air and each fill's past the face that
  strays from the slope's way, cut back there, whichever sign the riser is turned by, the two edges
  facing each other across the tread read where it is narrowest, and the distance reported taken the
  nearest the slope stands to any of the chain's edges, along either face at either end, as
  `Wedge::nearest_on` reads it (#929); two meeting at a convex corner laid in turn, each prism
  carried past it, the flats or the rounds mitred there, each edge meeting one laid before at a
  corner, or, it or a pair, one laid before on an edge sharing a corner with an edge laid after it
  that shares one with it too, whose cut carried past that later edge's end reaches its own until
  the later edge cuts between them — a point's far edge and the round at a blunt point's shoulder, a
  top edge and the round of two uprights a point's wall leaves between them (#911) —, and every pair
  laid as one, laid from its reading on the body as given, its prism cut from what the earlier cuts
  left, whatever the order; two cuts meeting beside a concave edge, or two fills beside a convex
  one, each stopped flush there, the later — read on the body as given — taking with it what both
  prisms carried past the corner hold beyond both faces they stop on, cut with a cut and joined with
  a fill, its faces merged into the two flats or rounds, which mitre down to the concave edge or
  outside the convex one, left sharp, the merge rejoining edges across every corner of the body it
  is laid on standing on the plane of either of its two faces, wherever on that plane, so that a
  face it completes, stopped there, runs on past a mitre laid before that ended it (#843), and two
  fills beside a third concave edge, a pocket's bottom corner, each trimmed flush and meeting in a
  valley with nothing past it, an overlap's faces numbered apart so that one standing until a later
  edge covers it — at the far end of an edge shorter than its set-backs reach along it — is held
  once the step is laid, and such an edge's face, laid before the edge it meets there, ending on the
  plane it stops on (#801); and every other found again by its name and read again but for its
  tangent chain, read on the body as given; three chamfered at a convex corner closed by a triangle
  through where each two's set-backs cross, cut flat across the corner after every edge is laid and
  numbered after them

This row continues in [`code_map_blends_several_edges_continued.md`](code_map_blends_several_edges_continued.md).
