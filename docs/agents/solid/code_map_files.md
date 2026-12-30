# larissa_solid — STL and STEP files

Where a body is written to and read from STL and STEP live. The tests that hold what is read are on
[`code_map_step_tests.md`](code_map_step_tests.md). Back to the [crate page](README.md).

- A body written as a binary STL at a gap in millimetres, declined when some round is too wide for
  the most steps a turn is cut into (#580); an STL file, binary or clear text — its keywords in any
  case, its names in any encoding, one solid after another — read back as a body of facets with no
  exact solid behind it, a file it cannot read refused by a case naming what is wrong, and such a
  body written again as exactly its triangles whatever the gap (#1186); the bodies of a part of
  several written one after another into one file, one of them not covered declining them all (#1216)
  File: `solid/src/stl.rs`, `solid/src/stl/read.rs`, `solid/src/body.rs`,
  `brep/tessellation/sampling/capped.rs`
  Way in: `stl::of`, `stl::of_bodies`, `stl::Uncovered`, `stl::read`, `stl::Unread`, `Body::triangles_within`,
  `Cut::capped`
- The bodies of a part written as the clear text of an ISO 10303-21 file under AP214, a manifold
  solid for each in millimetres, all in one representation of one product, each face on its exact
  surface and each edge on its exact curve, the uncertainty declared that of the furthest reach, or
  the widest slack of a body itself read from a file (#1290); declined as a whole when one body is
  empty, of facets or has an edge along a free form (#1469), or when a curve no STEP entity holds would take a
  B-spline of more pieces than the tolerance allows (#688, #1216)
  File: `solid/src/step.rs`, `solid/src/step/instances.rs`, `solid/src/step/product.rs`,
  `solid/src/step/shell.rs`, `solid/src/step/geometry.rs`, `solid/src/step/geometry/spline.rs`,
  `solid/src/step/geometry/conic.rs`, `solid/src/step/geometry/patch.rs`
  Way in: `step::of`, `step::of_bodies`, `Unwritten`, `Instances`, `surface`, `curve`, `written`, `context`,
  `shaped_by`
- A STEP file read back into a body for each instance of each manifold solid it holds, the solids
  in the order of their numbers (#1216), each body where the file places it (#1215): a solid stands
  once for each way up from its representation through the relationships carrying an
  `ITEM_DEFINED_TRANSFORMATION`, the product structure saying which representation is placed in
  which and the first standing for the placed one where it says nothing, the motion applied to each
  point and direction as it is read; its numbered instances parsed, then for each solid the length unit and the plane angle
  unit a cone or a trimmed curve is written in, of its own representation, read — a converted unit
  by its factor and the quantity that factor's value is typed as, never by its name nor by the
  record telling it (#1208) — and the solid
  walked from its closed shells — the outer one, then each void of a solid with voids, an oriented
  shell turning its faces and their bounds inside out — to its faces' surfaces, its edges' curves
  and its points; a conic, a B-spline or a rational B-spline edge read as the kernel's own curve of
  the two surfaces it runs between, never as the file's numbers, the rational one sampled through
  its weights, a seam or split face's edge on its surface's own ruling or circle, one two round faces
  touch all along on the one circle both hold (#1208), a bend and the cone, ball or bend after it
  too (#1311), one parting a flat face laid along the line between its two ends, which goes away
  as the shell is tidied, the file declined by the curve where it does not (`unless_gone`,
  `gone_between`, #1210), a vertex within the declared uncertainty of a single conic laid back onto
  it, an edge ending where its curve crosses itself run between the passages the points of the
  file's curve stand between, one lobe where it comes back to the crossing, a closed edge listed
  with the vertex the file gives it where another edge ends there (`shared`, #1334), and every
  edge's two ends held to the surface of every face
  it bounds; a torus, a ball, a cylinder or a cone its faces' edges stand off by more than the
  body's tolerance built again from the circles bounding them, those of one ball, cylinder or cone
  together and where no other curve bounds them, where every edge then lies on it and no face moves
  past the declared uncertainty (#1209, #1330); a complex instance named by its first meaningful record; a solid
  declined `Unverified` so listed built again with two vertices a loop steps between with no edge
  made one within `Scale::eps` (`stepped_over`, #1342); the body
  built from the listing then held to the way its faces face, `inside_out` stepping behind every
  face from its point inside along its inward normal no further than the next crossing the line
  meets and finding the kernel's winding must hold matter there, and the body enclosing some volume,
  else declined by the face's number as a face turned into its solid; declined by the number of the
  edge its corners stand furthest off where they ask for a slack past 5e-3 mm or for one as wide as
  half the room between two places of the body (#1290); declined `Unverified` where it, or any of its
  faces, does not measure what it is drawn at (#1209); declined as a whole by the entity it stops at —
  malformed, no solid, a closed shell listing no face (#1329), a surface, an instance or a unit it
  does not take, an edge standing off its
  faces, a trim off its vertex — or by the kernel building no body of what it holds, or by a
  placement not read — by another operator, between frames not held, against the
  product structure, coming back on itself, or adding more instances than are read — by a solid
  listed in two representations, either placed, or because a mapped item, which nothing applies,
  takes elsewhere a representation on a solid's way up or one holding such a mapped item, its two
  frames read as written in their own units, or takes it into one where either is placed, or maps
  it by a map of another kind; a saved view, whose map starts from a camera, places nothing
  (#1185, #1198, #1216, #1215, #1209)
  File: `solid/src/step/read.rs`, `solid/src/step/read/text.rs`, `solid/src/step/read/units.rs`,
  `solid/src/step/read/geometry.rs`, `solid/src/step/read/shell.rs`, `solid/src/step/read/ends.rs`,
  `solid/src/step/read/between.rs`, `solid/src/step/read/conic.rs`, `solid/src/step/read/fitted.rs`,
  `solid/src/step/read/laid_back.rs`, `solid/src/step/read/passages.rs`,
  `solid/src/step/read/refitted.rs`, `solid/src/step/read/refitted/torus.rs`,
  `solid/src/step/read/refitted/ball.rs`, `solid/src/step/read/refitted/wall.rs`,
  `solid/src/step/read/analytic.rs`, `solid/src/step/read/placing.rs`,
  `solid/src/step/read/occurring.rs`, `solid/src/step/facing.rs`
  Way in: `step::read` → `Unread`, `listings`, `placements`, `placed_from`, `occurrences`, `maps_elsewhere`, `Unread::EmptyShell`, `Unread::FaceInsideOut`, `Unread::CornerOffItsEdges`, `WIDEST_SLACK`, `inside_out`, `wraps_behind`, `Rays::clear_from`, `point_inside_at`, `listing`, `Numbers`, `Exchange`,
  `Entity`, `instances`, `Value`, `Record`, `shells`, `corners`, `Lying`, `Spline`, `rational`,
  `own`, `parting`, `touched`, `allowance`, `Followed`, `laid_back`, `Run`, `run`, `passages`, `refitted`, `Outline`, `Analytic`,
  `analytic`, `parameter`, `Stretch`, `holds`, `reach`
- A face on a B-spline surface, written as one record or as a complex instance, weighed or not, read
  as it is written; one the kernel does not hold declined by its face for being closed, creased, folded,
  pointed or too long to read, told before it is cut; its edges held to it all along within the
  solid's tolerance (#1457, [`free_forms.md`](free_forms.md))
  File: `solid/src/step/read/patch.rs`, `solid/src/step/read/knots.rs`,
  `solid/src/step/read/shell.rs`, `solid/src/brep/listing.rs`
  Way in: `Exchange::patch`, `cost`, `is_open`, `open_within`, `knots`, `counts`, `borders`,
  `ListedEdge::stands_on`, `Unread::UnheldPatch`, `PatchFlaw`
- The analytic surfaces and curves a STEP file writes swept, trimmed or offset, read onto the
  kernel's own: a surface of revolution of a line or a circle as the cylinder, cone, plane, sphere
  or torus it sweeps, and a surface of linear extrusion of a line or a circle as the plane, cylinder
  or elliptic wall it sweeps, each declined by its face's name where the kernel holds no surface for
  it; a swept curve given trimmed read from the middle of its stretch, the corners of a face and
  whether it faces its surface's way (Lying) telling which part of a surface swept twice it stands
  on, a cone lying on the nappe its face's furthest corner stands on, a circle reaching across its
  axis read on the lobe its face lies on or, whole, faces out of, and declined where only a middle on
  the axis would tell it, a ball turned from a whole circle facing out as OpenCascade reads it; a
  trimmed conic's stretch kept as its middle, its half and whether it runs up the parameter
  (Stretch) and holding a point strictly inside it; a trimmed curve
  read as its basis run the way its sense says, each trim a point or a parameter in the file's
  length or plane-angle unit checked on its edge's vertex, one trimming trimmed curves unwound down
  to the first that is none (Unwound), for an edge and for a swept surface alike, a surface swept
  from such a one declined where an outermost trim is a parameter alone, a stretch whose point and
  parameter trims disagree or whose conic spans more than a turn declined as malformed, and a
  polyline whose points stand in line, in order, within the uncertainty declared or the kernel's
  tolerance, as a straight edge whose ends stand on the edge's vertices; an offset of a plane,
  cylinder, cone, sphere or torus as the same kind moved along the basis's normal, declined by name where the basis
  is another surface or the offset closes a radius to nothing (#1198, #1210)
  File: `solid/src/step/read/analytic.rs`, `solid/src/step/read/swept.rs`,
  `solid/src/step/read/trimmed.rs`, `solid/src/step/read/offset.rs`,
  `solid/src/step/read/geometry.rs`
  Way in: `Analytic`, `analytic`, `parameter`, `Stretch`, `holds`, `middle`, `reach`, `Lying`,
  `revolved`, `extruded`, `trimmed`, `unwound`, `placed`, `stretch`, `polyline`, `offset`
