# The exact kernel: the numbers of faces, the names of edges and vertices

Read this page when a drawing laid on a face, or a step pointing at an edge or a vertex, must find it again after a size changes: the numbering of faces, the names of edges and vertices, and what they do not catch.

It holds two items of "What the kernel can do, and what is left": numbering the faces as the flats did, and naming edges and vertices.

What is left to other pages: Chamfers and fillets that lay faces and edges of their own are on [`chamfer_a_straight_edge.md`](chamfer_a_straight_edge.md) and its sibling pages.

Back to the [`larissa_solid` index](README.md).

## What it can do

- **number its faces as the flats did**, so a drawing laid on a face keeps it
  when a size changes: 0 for the floor of a raise, 1 for its top, one per run
  for the walls — two runs on one line, or two arcs of one circle, make one
  wall answering to both; a straight run whose two ends are one corner,
  within the tolerance, is left out and names none, as a turn leaves out a
  run laid to no length (`brep/piece.rs`). A face kept from a boolean
  answers to the numbers of every operand face it lies on; a face merged across a seam to all of its
  members'. A face a cut leaves in pieces that no longer touch keeps its
  number on the first piece, and each other piece answers to a number of
  its own, from a range far above any step's (`PIECES`, `body/exact.rs`)
  and counted apart from the steps' numbers: a later step's numbers start
  where the earlier steps' end, whatever any of them left in pieces, so a
  drawing laid on a face a later step made stays on that face (#682). A
  piece's own number is held less well: see what it does not catch, below.
- **number the faces of a solid read from a STEP file** by their rank in its
  closed shells, from 0, the outer shell first and then each void's
  (`step.rs`, `read`). **That order is written in people's parts** (#1196): a
  part may stand on a STEP file, read again at a replay, and the drawings and
  the blends laid on it name its faces by those numbers. So a change to the
  reader keeps the number of every face of a file it already read: a face it
  comes to split keeps its number on one piece, and a face it comes to leave
  out does not shift the ones after it. Bumping `REBUILT_BY` replays the part
  on the new numbers and so protects nothing: a drawing would move to another
  face without a word. Held by
  `the_faces_of_a_step_solid_are_numbered_in_the_order_of_its_shells`
  (`solid/tests/a_part_read_from_step.rs`).
- **name its edges and its vertices** from the numbers of the faces they lie
  between, so a step pointing at one finds it again when a size changes
  (#582, `brep/names.rs`). An edge answers to the sides of its two faces —
  a face's numbers, each taken back to its root, the number of the face a
  piece was parted from — and to its `ends`: the sides of the other faces
  met where it starts and where it ends, read along its first side's loop,
  which runs with the matter on its left; a whole closed edge has two empty
  ends. It also keeps `among`, how many edges lay between the same two
  sides when it was named, whatever their ends. A vertex answers to the
  sides of every face at it and, where another vertex shares them, to the
  names of the edges ending there. That is read off the topology and the way
  the loops run, not off the surfaces' parameters: those are canonical
  against the world's axes, a plane's `u` and a cylinder's angle origin, so a
  part turned would see the order they give flip, and at a pole the angle is
  the arc tangent of two rounding residues. What nothing topological tells
  apart is ranked by one point of it: an edge's halfway between the
  parameters of its two vertices, a whole closed edge's at its curve's own
  origin, a vertex's own. Two edges of one body share no point but at a
  vertex, so one point inside each tells any two apart — concentric rims
  among them, whose origins stand at their own radii. The points are
  compared coordinate by coordinate in the world, a coordinate within the
  body's tolerance counting as equal before the next is read. A move keeps
  that order; a turn may swap two such, even when a feature elsewhere makes
  the part unsymmetric: the two rims of a cross-bore through a shaft, a
  ball's two poles. Telling them apart would take the history of the hole,
  the way its tool travelled, which the canonical surfaces drop.

  A name is found as a face is (`brep/names/found.rs`, `find`): by
  membership, not equality. A side recorded answers in a face sharing one of
  its numbers, so a floor merged flush with another still answers to its
  own; an end answers when each of its sides answers in one of the end's
  sides now, and each of those to one of its. The edges whose two sides
  answer, in either order — read the other way, their ends swapped — are
  the name's siblings. As many whose two ends answer as the name was ranked
  among: found, the one at its rank. More: split. Fewer, and some: gone.
  None, and more siblings than there were edges between those sides: split,
  whatever moved at its ends — an edge a slot parts and a cut shortens at
  its end, a whole rim a slot interrupts. None, and fewer: gone — two pieces
  a shortened slot joins back into one edge would each find it otherwise.
  None, and as many: one sibling keeping its start and another its end is a
  split; a single sibling keeping one end is the edge, its other end moved
  by a cut at it; anything else, both ends moved or more than one
  candidate, is gone (`Lost`). A split counts the edges now between the two
  faces, not the pieces of the named edge alone. A piece of a parted face
  names its edges by its root, so an edge a cut parts along with its face is
  all its pieces, between the same two sides. The exact body keeps the
  number each piece replaced and works the names out once, as it is made,
  by the edge's and the vertex's rank. A root is
  followed only while the number it replaced is smaller, as every one the
  kernel writes is, so roots edited by hand into a cycle cannot hang a part.

  What it does not catch. A piece's own number is `PIECES` past the count
  of every piece parted before it, an earlier cut's included: when an
  earlier change starts or stops parting a face, the pieces a later cut
  leaves answer to other numbers, and a drawing laid on such a piece lands
  on another piece or loses its face. A chamfer or a fillet step, laid in
  several cuts, parts its faces once, on leaving `cut_off`, off the body it
  ends with: a number its own cuts handed out does not survive it, and a face
  one cut parts and a later one takes a piece of whole keeps its number
  whichever edge is named first (#954). Edge names hold, a piece naming its
  edges by its root, and so does every face a step made. A number read off
  the face a piece was parted from and the piece's rank among its pieces,
  set aside in #682, is what would lift it. Two edges a join bridges into
  one, two blocks come to abut with their tops and fronts merging, are both
  found on the merged edge: each name's faces still answer, and each keeps
  one end.
  Vertex names have no lookup yet and hold the names of their edges, so a
  change at an edge's far end renames a vertex nothing touched: a dimension
  from a vertex (#497) needs a `find` of its own.
