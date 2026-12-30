# The exact kernel: the volume and the areas

Read this page when the work touches the exact volume of a body or the area of a face, how the gaps a tolerance leaves in a boundary are closed before they are read, or how the volume of a body read from a STEP file is held against its drawing.

It holds the items of the section "The body" on the volume and the areas.

What is left to other pages: What a body holds, and the 1-form each round face is read by, are on [`the_body.md`](the_body.md).

Back to the [`larissa_solid` index](README.md).

## The body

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
  is read from the face instead (#1316, `brep/volume/plane.rs`). A face of a
  cone standing as far from the foot of its meridian line, and short of the
  apex, is anchored at the edge starting nearest the apex
  (`brep/volume/cone.rs`): read from the foot, as far off as the
  origin, the angle a rounding moves on the tiny circle left of a round
  corner was worth a hundred-thousandth of a plate (#1403). A cylinder or an
  elliptic wall a cone meets is read from beside its face as a plane is (#1419);
  any other counts its heights from the foot.
- **The curve a cone meets another wall along is read in panels that settle**
  (#1419, `brep/volume/quadrature.rs`). It is read at the angle about the cone's
  axis, and where it passes a hair from the apex that angle turns nearly half way
  round within the hair, so nearly all its length is run through in slivers of
  the parameter as narrow as the hair. Panels laid ahead miss them: each is cut
  in two until the rule on it and on its halves agree, to 1e-12 of what the whole
  stretch adds without its sign, or to a few roundings of the distance to the
  origin where that is more. The flux, the area, the shares and a length all go
  through `integrated`; a stretch still not settled after `CUTS` gives no
  number, and a listing with one is declined `Unproven`. That the panels agree
  says the reading settled, not that the curve is read right: its speed is held
  to its own places by `meet/tests/speeds.rs`.
  The places of that curve are read far from the origin too: the terms of its
  equation are counted from the apex or from beside the other wall, not from the
  ruling's foot, from which they are the square of the distance and cancel
  (`brep/meet/ruled/base.rs`). Two walls that touch, laid a hair off by the
  rounding of that distance, are read as touching. Where they touch, the curve
  passes a node, or comes to a corner there and turns back: its root is one
  rounding over another, so it is read off the slope of the equation's
  discriminant summed from the node, and its speed in closed form from that, on
  the side it is asked on (`brep/meet/ruled/node.rs`). A difference taken across
  the corner gave neither side's speed, and volumes wrong in silence.
- **A face or an edge of a free form is read by its shadow** (#1415,
  `brep/volume/spline.rs`), the trace of [`free_forms.md`](free_forms.md). A patch
  has no closed form, so its 1-form is `−(∫ g dv) du`, `g` what a unit of its
  parameters adds, and the inner integral is read up to the shadow. The strip
  from the edge to the shadow is added to a flux all along, whatever the gap.
  Both integrals are read between the knots of the patch and of the edge, by the
  eight-point rule on a panel against its two halves: where the two agree to
  1e-10 the halves are kept, whose own error is some 2^16 times less, the rule
  being of the sixteenth order; otherwise each half is cut again. Where that does
  not settle, or an edge has no shadow on its face, the volume and the area are
  no number: a failure is never a figure, and a listing with a face of no area
  told is declined `Unproven`, since nothing says which way its loops run.
- **A body read from a STEP file measures what it is drawn at** (#1209,
  `measures_what_it_draws`, `body/exact/listed.rs`), or is declined
  `Unverified`. A chart read wrong moves a face's flux and not its triangles, so
  the two are held together face by face, where no other face hides a fault or
  takes it back, and about the middle of the body (`brep/volume/shares.rs`), as
  the distance to the origin would magnify any gap on a face's boundary. The
  triangles stand within the tolerance they are cut at of a curved face and of a
  bent edge, and within the body's hair of a flat face and a straight edge: a
  face may be off by that much over its area and along its rim, the whole body
  over its areas alone, each rim being that of two faces. A face too thin to be
  drawn is given its own area.
  Two faces that leave out triangles lying on each other's, and those of a ring
  too thin to be cut (`skins.rs`), are drawn right together only, and are held
  together (`brep::Body::folded`, asked for only where a face is off).
