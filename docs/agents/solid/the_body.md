# The exact kernel: the body and what it can do

Read this page when the work touches what `Body` holds, how a profile is raised into the exact kernel's solid, a profile whose loops touch at one point, or how the body's surfaces, curves and faces are kept canonical.

It holds the opening of the section "What the kernel can do, and what is left" with its first two items (computing the part, raising a profile whose loops touch), and the section "The body".

What is left to other pages: The other items of that section are on [`turning.md`](turning.md), [`face_and_edge_names.md`](face_and_edge_names.md), [`chamfer_a_straight_edge.md`](chamfer_a_straight_edge.md) and the pages that follow it; what is left is on [`what_is_left.md`](what_is_left.md).

Back to the [`larissa_solid` index](README.md).

## What the kernel can do, and what is left

Kept current, so that whoever takes the next step knows where to start.

It can:

- **compute the part.** `Body` holds the exact kernel's solid, the only
  kernel since #579 removed the flats: what the exact kernel cannot make is a
  broken step with its reason, never another kernel's answer. Behind a plane
  it declines to cut along, a body is kept as `Matter::Clipped`, the triangles
  of the solid clipped there: a drawing to look inside, which no step takes
  and no file holds (`body/section.rs`). A profile of
  straight runs, arcs and ellipses, holes included, is raised square to its
  plane, then joined or cut, by the exact kernel; the arcs reach it as arcs,
  centre and turn, and an ellipse, whole or in arcs, as its centre, its
  half-axes and its eccentric turn (`Run::Oval`, #571), through
  `Outline::runs`. What is drawn, lit under the cursor and
  picked are its own triangles, each knowing its face, and a click reads the
  true surface's normal. The section view is read off those triangles. An
  exact body is written to the geometry cache whole and read back as the
  replay leaves it.
- **raise a profile whose loops touch at one point**: a whole circle touching
  another loop of its profile — a hole touching its outline, a ring inside
  the circle around it, two holes side by side — within the raise's
  tolerance. The touch is decided once, on the pieces (`prism/touch.rs`),
  and laid as the boolean lays it when it cuts the same hole out: a corner
  both loops share on each cap, the line the two walls touch along between
  them, and each wall parted there. Two corners standing in one place, within
  the tolerance, are laid as one corner the same way: a loop passing twice
  through it, as the opening two windows meeting at a corner leave (#540), a
  shape pinched against its outline, or a hole in a corner of it. A circle
  touching another loop at a corner of that loop is not laid this way. Still
  declined: a stretch run once each way, the corridor a trait joining a loop
  to another leaves, which would stand two walls back to back
  (`prism/corridor.rs`); a corner passed through twice whose walls leave it
  less than a thousandth of a radian apart, the fin a side the solver left
  leaning on its neighbour by a hair would stand; a whole circle sharing its
  loop with other runs; and, by a turn, any profile passing twice through one
  corner.

## The body

- **Geometry is canonical.** A plane keeps the point nearest the origin and a
  normal with a fixed sign; a cylinder the point of its axis nearest the origin,
  an axis with a fixed sign, and a reference direction `u` read off the axis
  alone, so that parallel cylinders share where their angles start. The face
  carries which side the matter is on, not the surface. A rounding of the axis
  may still turn `u` a quarter: a body read from a STEP file that writes one
  wall twice has the curves round both faces read from the reference of the
  wall they are laid on (#1209, `brep/listed/rewalled.rs`).
- **A tolerance of its own.** A body carries the scale its places are told
  apart at: its reach, and, read from a STEP file whose corners stand off their
  edges, the slack they ask for (#1290, `brep/scale.rs`);
  [`deciding_once.md`](deciding_once.md#deciding-once) says how that is taken.
  The file such a body is written to declares the slack as its uncertainty
  where it is the wider of the two.
  A slack past 5e-3 mm, or one that would take two places of the body for one —
  two of them nearer one another than twice the slack — is refused, naming the
  edge that stands furthest off its corners (`brep/listed/room.rs`, which says
  what it does not see).
- **Parameters.** A plane is read in `(s, t)` along its `u` and `v`; a cylinder
  in `(θ, h)`, the angle from `u` and the height along the axis; a sphere or a
  torus in `(θ, φ)`, the angle about the axis and the angle along the meridian
  circle, so that every latitude circle and every meridian is a line of the
  chart. Where a torus's window is cut and a sphere has its poles, the step
  that lays it keeps clear of its edges; a STEP file says nothing of it, so a
  body read from one has both moved off its edges before it is laid (#1209,
  `brep/listed/charted.rs`). Every curve on
  a cylinder or a cone is either a ruling or a graph over `θ`, a conic a plane
  cuts it along included, which is what point location, tessellation and the
  volume stand on.
- **Cones** (#536, `brep/surface/cone.rs`). A cone keeps the origin, axis,
  `u` and `v` every cylinder of its axis has, and its meridian line as a
  foot — the `(h, ρ)` of the line's point nearest `(0, 0)` — and a ruling of
  unit length growing away from the apex: the foot stays within the box and
  the ruling of unit length whether the cone is a hair from a cylinder or a
  hair from a disc, where an apex and a slope would not, and nothing reads
  the apex but the apex itself. It is read in `(θ, l)`, `θ` as on a cylinder
  of the same axis and `l` along the ruling from the foot, which stays well
  conditioned at both limits. Its normal is the chart's own,
  `R(θ)·w_h − A·w_ρ`, pointing away from the axis only where the cone opens
  along it; the face carries the matter's side, as on every surface. The
  apex is the chart's pole, the line `l = l_a`: a face reaching it is closed
  along it for parity and inside points alone, never measured as a boundary
  (`domain/floor.rs`), and only where the apex stands in the box. A point's
  tip on the axis is a vertex of its cone's face, a whole turn's included
  (`Face::poles`, the apex among them): the listing lists it, and soundness
  holds it to the geometry as any other vertex.
- **Elliptic walls** (#571, `brep/surface/elliptic.rs`). An ellipse raised
  is an `EllipticCylinder`, a surface beside the circular cylinder rather
  than a cylinder of two radii, so that every circular path keeps its bits.
  It keeps the point of its axis nearest the origin, an axis with a fixed
  sign, `u` along its major half-axis with a fixed sign, `v = axis × u`,
  and its two half-axes, the major first. It is read in `(θ, h)`, `θ` the
  eccentric angle from `u` towards `v`: parallel elliptic walls do not
  share where their angles start, as circular ones do. Its normal is the
  ellipse's through the point, and a point's distance to it is the true one,
  from the foot of the normal (Eberly's method). Its rims are #552's conic
  read on the elliptic wall, and so is what any plane cuts it along. An
  ellipse is a circle where its half-axes are one, decided once, where the
  profile is read (`piece/oval.rs`): within `EPS`, and within decision 8's
  hair `G` for a whole ellipse, Tom's decision of 2026-10-13, and for an arc
  between two straight runs, his of 2026-11-03 (#574): its two corners are
  laid on the circle along their rays from the centre, by half the hair at
  most, and the straight runs either side end where they now stand. An arc
  beside another curve keeps `EPS`: moved, its corner would leave that
  curve. A hair is below any step the software will show —
  #514 holds the user's precision at a tenth of a micron, and `G` is some
  two nanometres on a part a hundred millimetres across — and kept elliptic,
  such a wall stood within `G` of a circle of its size all round, which
  decision 2 declines. Either way the wall is the circle of the mean
  half-axis, a circular cylinder.
- **Spheres and tori** (#576, `brep/surface/sphere.rs`,
  `brep/surface/torus.rs`, sharing the chart `brep/surface/round.rs`). A
  sphere keeps the origin, axis, `u` and `v` every cylinder of its axis has,
  the height `h_c` of its centre along the axis and its radius; a torus adds
  the ring radius `R`, signed as the profile reads it, and the seam its chart
  is centred on, cut at its antipode. Both are read in `(θ, φ)` about the
  meridian circle's centre `(h_c, R)`: `h(φ) = h_c + r sin φ`, `ρ(φ) = R + r cos φ`, and the normal
  `N = A sin φ + radial(θ) cos φ` points away from that centre, the invariant
  the volume and `Face.flipped` stand on; near a horn, `ρ` is read as
  `(R − r) + 2 r cos²(φ/2)`, which keeps its bits at the point where the tube
  meets the axis. A sphere's poles are the two ends of the axis, a spindle's
  its two ends short of it, a horn's one point on it; a ring has none. A
  torus's chart is the window `(seam − π, seam + π]`: a ring's is centred on
  the arc turned, and a spindle's or a horn's on the crest, `φ = 0`, wherever
  on the lobe the arc stands, so that the lobe is whole in the window with its
  low pole under its high one (#1316). Centred on an arc over or under the
  ring of a tube wider than it, the window cut the lobe, one pole was read at
  the far end of it, and a slice reaching neither was closed along that pole's
  floor. A face holds its poles as
  vertices — `Face.poles`, at most two, a cone's apex among them — and a
  whole ball is one face with no loop and two poles, a whole ring one face
  with no loop and no vertex: both are legal on a closed surface, closed by
  their poles' floors and the ring's cut alone (`domain/floor/round.rs`).
  Which poles a face holds is read by parity along the meridian, and an
  edge the face runs both ways — a slit along a rim a wall touches it along,
  the face on either side — bounds nothing there (#644,
  `topology/poles.rs`): a ball a half band touches along half its equator
  was read as holding one pole of two, and was listed `Pointed` and refused
  through the body (5585606550). The parity is read from the place, of the
  middles of the face's traces, then their quarters and three quarters,
  where a trace runs most steeply across the meridian (#1117): the middle
  of the first trace was taken unless it ran along the meridian within a
  billionth of its pace, and a circle about a point a hair off the equator
  turns back there a hair off the meridian. Its own crossing, which the meridian all
  but touches, was found by rounding further than the pole's room from it
  and counted on the way, and a ball cut by such a flat was read as holding
  one pole of two; a second flat taking the cap about the pole it held left
  the rest of the sphere unbounded in the chart, no face, and its listing
  failed. A loop through the other pole is crossed there on that pole's
  floor, at its height: read as traced, the trace arriving at the pole ran
  on to where the next one leaves it, and every meridian between the two
  crossed it halfway up, below the place the parity is read from as often
  as above it. A sector of a ball turned a quarter, its arc hanging between
  the two meridians it reaches its pole by, was read as holding the far
  pole too once the place moved up that arc, and listed backwards. Nor is
  the parity ever read from a slit, a trace the face's loops also run the
  other way (`domain/floor/round.rs`, `holds`). The poles a body's faces
  are listed with were read with their slits left out (`topology/poles.rs`),
  but the volume and the domain, closed along the floors of the poles a
  face holds, read them off the loops as they stand; `holds` now passes
  over the slits itself, for all three. A slit along a latitude runs across
  the meridian as squarely as any trace, the face on either side of it,
  and the ball a half band touches along half its equator, cut by a flat
  about a pole, was read as holding the wrong pole and held 2.6 where the
  arithmetic gives 526. Crossed twice at one height, a slit changes no
  parity on the way; a face whose traces are slits alone holds every pole,
  as one with no loop does. A
  face of a ring reaching across the cut is closed along what it reaches of
  it (#623, `domain/floor/round/ring.rs`): along each stretch between the
  meridians crossing the cut, read off the way each runs, and along the
  whole cut for a face no meridian crosses that lies above the highest rim
  bounding it — a ring with holes in its tube, a band the cut runs through;
  the volume reads the same closure. A
  ray through a sphere is the quadratic a wall gives, through a torus a
  quartic bracketed between the critical points of its own level; `Hits::At`
  carries four, and a graze is a doubtful hit (`ray/hits.rs`). The volume is
  the flux of the position through the face, anchored at a pole, or at the
  start of an edge where the face reaches none, and read from the anchor, so
  that a shallow cap of a sphere of any radius keeps its digits (#1316,
  `volume/round.rs`).
- **Topology** is arenas of plain structs with `u32` ids: vertices with their
  point and the surfaces they lie on, edges with their curve and parameter
  range, faces with their surface, their side, and loops of oriented uses of
  edges. A loop has its face on its left, seen from outside the matter.
- **The volume and the areas** stand on a closed boundary (#1317,
  `brep/volume/closing.rs`). The volume is a third of the flux of the
  position out through the faces, and each face's flux, as its area, is read
  along its loops. That holds for a boundary with no gap, and the body's is
  closed within the tolerance only: an edge ends within `eps` of its vertex
  (decision 5) and lies within `eps` of a face that uses it (decision 6),
  the slack of a part read from a file counted in `eps` (#1290). A
  gap left open is wrong by its width times its length times the distance to
  the origin, whatever the size of the part. So a face is read as the region
  its edges' feet mark on its own surface, each edge run on to its vertex;
  and the flux through the strip from the edge to its foot is added, the
  strips of the faces round an edge meeting along that edge. At a pole or an
  apex the edge is run on along its own meridian, where the 1-form is
  nought: the turn there is the floors'. So a corner a file writes off its
  edges is not counted as matter: the faces stay on the planes the file gives
  them, and FreeCAD's box with one corner moved encloses the plain box's
  volume to a millionth of a mm³, carried far from the origin too. An edge
  that stands off a wall and has no closed form there is read along its foot,
  so at the wall's own radius, never at the edge's distance to the axis. An
  edge that ends on its vertices and lies on its faces, to within so many
  roundings of the reach (`ROUNDINGS`), is owed nothing and is read where it
  stands, to the bit. The reach is that of everything the body has met, a far
  tool included, since a corner that tool cut carries the rounding of its
  coordinates. What gap that leaves would still cost a plane its width times
  the distance of the face from the origin of the plane's parameters, the
  plane's flux being its offset times the area its loops sweep from there: a
  plane whose face stands far from that origin, against the face's own size,
  is read from the face instead (#1316, `brep/volume/plane.rs`).
- **No seams.** A cylinder's face may go all the way round, and a whole ring
  torus too, its chart cut at a seam that is no edge. A whole circle is an
  edge with no vertex — which is how the application will want to pick it, and
  how Parasolid holds it.
- **Non-manifold edges** have four uses, or six: two blocks touching along an
  edge, a hole tangent to a wall.
