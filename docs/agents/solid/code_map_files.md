# larissa_solid — STL and STEP files

Where a body is written to and read from STL and STEP live, and the files held against other programs.
Back to the [crate page](README.md).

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
  on the flats, or when a curve no STEP entity holds would take a B-spline of more pieces than the
  tolerance allows (#688, #1216)
  File: `solid/src/step.rs`, `solid/src/step/instances.rs`, `solid/src/step/product.rs`,
  `solid/src/step/shell.rs`, `solid/src/step/geometry.rs`, `solid/src/step/geometry/spline.rs`,
  `solid/src/step/geometry/conic.rs`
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
  file's curve stand between, one lobe
  where it comes back to the crossing, and every edge's two ends held to the surface of every face
  it bounds; a torus its face's edges stand off by more than the body's tolerance built again from
  the circles bounding that face, where every edge then lies on it and nothing of it moves past the
  declared uncertainty (#1209); a complex instance named by its first meaningful record; the body
  built from the listing then held to the way its faces face, `inside_out` stepping behind every
  face from its point inside along its inward normal no further than the next crossing the line
  meets and finding the kernel's winding must hold matter there, and the body enclosing some volume,
  else declined by the face's number as a face turned into its solid; declined by the number of the
  edge its corners stand furthest off where they ask for a slack past 5e-3 mm or for one as wide as
  half the room between two places of the body (#1290); declined `Unverified` where it, or any of its
  faces, does not measure what it is drawn at (#1209); declined as a whole by the entity it stops at —
  malformed, no solid, a surface, an instance or a unit it does not take, an edge standing off its
  faces, a trim off its vertex — or by the kernel building no body of what it holds, or by a
  placement not read — by another operator, between frames not held, against the
  product structure, coming back on itself, or adding more instances than are read — by a solid
  listed in two representations, either placed, or because a mapped item, which nothing applies,
  takes elsewhere a representation on a solid's way up or one holding such a mapped item, its two
  frames read as written in their own units, or takes it into one where either is placed, or maps
  it by a map of another kind; a saved view, whose map starts from a camera, places nothing
  (#1185, #1198, #1216, #1215, #1209)
  File: `solid/src/step/read.rs`, `solid/src/step/read/text.rs`, `solid/src/step/read/units.rs`,
  `solid/src/step/read/geometry.rs`, `solid/src/step/read/shell.rs`,
  `solid/src/step/read/between.rs`, `solid/src/step/read/conic.rs`, `solid/src/step/read/fitted.rs`,
  `solid/src/step/read/laid_back.rs`, `solid/src/step/read/passages.rs`,
  `solid/src/step/read/refitted.rs`, `solid/src/step/read/analytic.rs`,
  `solid/src/step/read/placing.rs`, `solid/src/step/read/occurring.rs`, `solid/src/step/facing.rs`
  Way in: `step::read` → `Unread`, `listings`, `placements`, `placed_from`, `occurrences`, `maps_elsewhere`, `Unread::FaceInsideOut`, `Unread::CornerOffItsEdges`, `WIDEST_SLACK`, `inside_out`, `listing`, `Numbers`, `Exchange`,
  `Entity`, `instances`, `Value`, `Record`, `shells`, `corners`, `Lying`, `Spline`, `rational`,
  `own`, `parting`, `touched`, `allowance`, `Followed`, `laid_back`, `Run`, `run`, `passages`, `refitted`, `Analytic`,
  `analytic`, `parameter`, `Stretch`, `holds`, `reach`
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
- A STEP file read back into a body — a block, a bored cylinder, a chamfered shaft, a ball, a ring,
  a spindle, a rugby ball, an elliptic post, a cone cut along a ruling, a shaft cut at a slant,
  mitred pipes, a box with a hole as OpenCascade writes it, the same in inches, in metres or in
  grams — held exact with its volume and the faces it answers to, and the files the reader declines
  by what it stops at: a B-spline face, a B-spline edge off its faces, a conic edge off its cut or a
  few uncertainties within it, a length or a plane angle unit it cannot read, two solids, none
  (#1185)
  File: `solid/tests/a_part_read_from_step.rs`, `solid/tests/fixtures/*.step`
  Way in: `step::read`
- A STEP file another CAD program wrote opens exact — FreeCAD 26.3's own exports of turned, drilled,
  chamfered, rounded and voided parts, NIST's FTC-11 and CTC-03 held to OpenCascade's volume, plus
  each analytic form written the OpenCascade way: rational B-splines, seams and split faces as
  B-splines, surfaces of revolution and of linear extrusion, a cone turned from a line through or
  past its apex or across it, a ball turned from a whole circle however its axis and circle run or
  from half a circle trimmed, a surface raised from trimmed curves, trimmed curves and two-point
  polylines, offsets of analytic surfaces, vertices laid back onto a conic, plane angles in trims,
  and what is declined: a face whose surface stands a millimetre off its edges, a trim whose point
  and parameter disagree, a stretch of a circle longer than a turn, a polyline end off its vertex, a
  trim off its vertex, and the forms declined by name (#1198)
  File: `solid/tests/a_part_other_cad_programs_wrote_reads_from_step.rs`,
  `solid/tests/fixtures/*.step`, `solid/tests/fixtures/*.stp`
  Way in: `step::read`
- The forms #1210 read or declined for good, each written by hand, and one of each form read again
  with its edges written as curves on their faces, as OpenCascade writes them: a flat face parted by
  B-splines from side to side, off one side or in its middle, then bored where they ran, or slit
  along one, never read as another solid; an edge along trimmed curves of trimmed curves; a polyline
  of points in line; a corner off both the circles it stands on; and what is declined by name: a
  B-spline off its plane or between two faces facing opposite ways, a trim landing off its corner, a
  trimmed curve over a curve on surfaces, a polyline bent or turning back; `held.rs` holds what
  every such file is held to once read, its faces, its volume and its drawing, or the instance it is
  declined for (#1210)
  File: `solid/tests/a_step_face_parted_on_its_plane_and_a_curve_trimmed_twice_read_exact.rs`,
  `solid/tests/step_reader/parted_tops.rs`, `solid/tests/step_reader/trimmed_curves.rs`,
  `solid/tests/step_reader/surface_curves.rs`, `solid/tests/step_reader/held.rs`
  Way in: `step::read`, `Unread::Unheld`, `is_sound`, `declined_for`
- The surfaces #1210 read swept from a trimmed curve of a trimmed curve, a raised wall and a turned
  pin whose outermost trims carry points, and the swept or offset ones declined by their face: an
  outermost trim told by a parameter alone, a trim over a curve on surfaces, and the forms
  [`declined_cases.md`](declined_cases.md) gives a reason for (#1210)
  File:
  `solid/tests/a_step_surface_swept_from_a_trimmed_curve_reads_exact_or_is_declined_by_its_face.rs`,
  `solid/tests/step_reader/trimmed_curves.rs`, `solid/tests/step_reader/unread_sweeps.rs`,
  `solid/tests/step_reader/held.rs`
  Way in: `step::read`, `Unread::UnheldSurface`
- The NIST test parts of planes, cylinders, cones, spheres and tori alone, written by commercial CAD
  programs, open exact at their faces and their volume: CTC-01 and FTC-06 kept as NIST publishes
  them and bored once read, the others read by an ignored test from the folder `LARISSA_NIST_STEP`
  names, with the command at the head of its file. What each was declined by is held on the smallest
  body declined the same way: a saved view, an edge ending where its curve crosses itself, a rim in
  arcs an ulp apart, one wall written twice with an axis a rounding apart, a torus a hair off its
  circles, and, in a file of their own, a ring or a ball whose chart is cut or has its pole where an
  edge runs. Each volume is within 1e-6 of OpenCascade's. FTC-11's AP242 file, which opened before,
  is not, by some 3e-6: it writes the outlines of its letters as B-splines up to 1.4e-2 mm off the
  circles of their walls, and their corners some 3e-3 mm under the plane they are cut from; the
  kernel measures it on those walls and that plane, as the arithmetic does (#1209)
  File: `solid/tests/a_part_of_analytic_faces_a_commercial_cad_program_wrote_opens_exact.rs`,
  `solid/tests/a_step_ring_or_ball_whose_chart_is_cut_along_an_edge_reads_exact.rs`,
  `solid/tests/step_reader/hand_written.rs`, `solid/tests/fixtures/*.stp`
  Way in: `step::read`, `LARISSA_NIST_STEP`
- The forms NIST's CTC-04 and CTC-05 are written in, held on small solids written by hand: a unit
  told by the plain `MEASURE_WITH_UNIT`, declined where its measure is of another quantity, and the
  rim two round faces touch along written as B-splines, declined by its number where it strays off
  that rim or the faces do not touch; an ignored test reads NIST's whole set from the folder
  `LARISSA_NIST_STEP` names (#1208)
  File: `solid/tests/the_forms_nist_s_ctc_04_and_ctc_05_are_written_in_read_from_step.rs`,
  `solid/tests/step_reader/hand_written.rs`
  Way in: `step::read`
- A STEP file that bites back — a surface curve naming itself, two naming each other, a B-spline of
  an absurd degree or multiplicity, a rational B-spline weighing a pole by nought, by less than
  nought or past any number the machine holds, or one weight short of its poles, a trimmed curve
  trimming itself, two trimming each other, along an edge or swept, or an offset surface offset from
  itself — declined as malformed, or by the keyword of the curve or surface naming itself round,
  rather than crashing the reader (#1185, #1198, #1210)
  File: `solid/tests/a_broken_step_file_is_declined_rather_than_crashing.rs`
  Way in: `Unread::Malformed`
- A STEP file whose corners stand a hair off its edges — FreeCAD's box with one corner moved, a plate
  whose two rounds are centred 4e-6 apart, a bar whose round is written in single precision — each
  enclosing the matter its shape says, the box carried far away too; bored, notched and joined,
  written to STEP and read back; chamfered and filleted along each edge, down to the least size it
  takes, along several, at each corner and all round in one step; a block a ball,
  a ring or another round face stands on bored and cut there; refused by the edge its corner stands
  furthest off past the cap, or where a step or a wall as thin as that would be lost; and every
  fixture that opens held to the faces, edges, corners and volume it opens with, a new one to be
  listed in `step_reader/fixtures.rs` (#1290)
  File: `solid/tests/a_step_part_whose_corners_stand_off_its_edges.rs`,
  `solid/tests/step_reader/off_its_edges.rs`, `solid/tests/step_reader/thin_features.rs`,
  `solid/tests/step_reader/turned_features.rs`, `solid/tests/step_reader/fixtures.rs`,
  `solid/src/body/tests/corners_off_their_edges.rs`, `solid/src/step/tests.rs`
  Way in: `step::read`, `Unread::CornerOffItsEdges`
