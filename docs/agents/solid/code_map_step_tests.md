# larissa_solid — the tests that hold what a STEP file is read as

Which parts and which forms of a STEP file are held, and by which test. The code they hold is on
[`code_map_files.md`](code_map_files.md). Back to the [crate page](README.md).

- A STEP file read back into a body — a block, a bored cylinder, a chamfered shaft, a ball, a ring,
  a spindle, a rugby ball, an elliptic post, a cone cut along a ruling, a shaft cut at a slant,
  mitred pipes, a box with a hole as OpenCascade writes it, the same in inches, in metres or in
  grams — held exact with its volume and the faces it answers to, and the files the reader declines
  by what it stops at: an offset of a B-spline surface, a B-spline edge off its faces, a conic edge off its cut or a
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
- Half a ball, a ball on a neck, a cylinder, a frustum and a cone up to its tip whose surface is
  written up to 1e-4 mm off its edges, in one face or two, open and take a bore, as do the walls of a
  hollow — a pocket of a ball, a countersink, a hole, a hollow cone — and either along a diagonal of
  two world axes, its axis an ulp off its circles' and read the other way round; a cone all but a
  cylinder keeps the side it faces where its surface opens the other way; a cone or a ball a hair off
  its circles and cut by a bore or a plane along no circle opens as drawn; a ball is laid back by how
  far its face moves, not its centre; one holding its edges is read as written, one ten times past the
  uncertainty is refused (#1330)
  File: `solid/tests/a_ball_a_cylinder_or_a_cone_a_little_off_its_edges_opens_from_step.rs`,
  `solid/tests/step_reader/loose_walls.rs`
  Way in: `step::read`
- A part whose wall touches a face of it along a line — a half ball, a plate or a shaft bored so, two
  bores side by side, a boss, a pocket, a pin — read back as it was built, refused still once its
  file is wrong, and the corner a file gives a whole circle changing nothing (#1334)
  File: `solid/tests/a_part_whose_bore_touches_a_face_of_it_reads_back_from_step.rs`,
  `solid/tests/step_reader/whole_circles.rs`
  Way in: `step::read`
- FreeCAD's exports of parts whose wall touches a face of theirs, where OpenCascade gives a circle a
  vertex of its own at the very place of the line's, open exact; an edge or a gap a little longer
  than the uncertainty the file declares keeps both its ends, two shells touching at a point keep a
  vertex each, and a rim whose own vertex is off the line, by three times the kernel's tolerance or
  more, or a loop missing its line, stays refused; a pocket's wall in two faces, whose dividing lines
  end within that tolerance of its rims' corners, opens (#1342)
  File:
  `solid/tests/a_step_file_whose_circle_has_a_vertex_of_its_own_on_the_line_two_faces_touch_along_opens.rs`,
  `solid/tests/step_reader/touching_shells.rs`, `solid/tests/fixtures/export_the_touching_fixtures.py`
  Way in: `step::read`
- Each face of a part read from a STEP file told to face out of its solid or into it wherever the
  part stands, and where a ball, a cone, a ring or a line of the part touches the face at its
  middle: the part opens as it was built, and with one face turned over it is refused by that face,
  but for the round nose of a hole, which makes another solid of it; one of the several faces a ball
  or a ring has on a part turned over is refused too, whichever axis the file writes its ball about,
  and a part whose round hollows merely touch, or whose two balls or rings stand a hair apart, opens
  (#1346, #1350)
  File: `solid/tests/a_face_touched_at_its_middle_or_far_from_the_origin_is_told_to_face_out_or_in.rs`,
  `solid/tests/step_reader/half_balls.rs`, `solid/tests/step_reader/rewritten.rs`
  Way in: `step::read`, `Unread::FaceInsideOut`
- Solids with a face on a B-spline surface: a bulging box, one of a single piece or of many uneven
  ones, a box with a rounded edge on a rational patch, written transposed, run back, with unclamped
  knots or in inches, each held to its volume, its areas and its lengths, picked and placed twice;
  a patch closed, creased, folded, pointed, of no area or too long to read declined by its face, one
  written badly by its surface, and an edge off it by its number, at the tolerance of the part; and
  every fixture held to the body it opened as before (#1457)
  File: `solid/tests/a_b_spline_face_read_from_step.rs`,
  `solid/tests/a_step_face_on_a_b_spline_surface_not_held_is_declined_by_its_name.rs`,
  `solid/tests/a_b_spline_surface_written_badly_in_a_step_file_is_malformed_and_never_panics.rs`,
  `solid/tests/an_edge_standing_off_its_b_spline_face_declines_the_step_solid.rs`,
  `solid/tests/every_step_fixture_opens_as_the_body_it_was.rs`, `solid/tests/patches/*.rs`
  Way in: `step::read`, `Unread::UnheldPatch`
- Those solids cut behind a plane and written: the cut filled wherever the plane goes, its filling no
  face of the body, and the surfaces in the file as they were read, weights and knots included; with
  the parts of no free form cut and written to the bit as they were (#1469)
  File: `solid/tests/the_section_of_a_part_with_a_b_spline_face_is_filled.rs`,
  `solid/tests/a_b_spline_face_written_to_step.rs`,
  `solid/tests/a_part_of_analytic_faces_is_cut_and_written_as_it_was.rs`
  Way in: `Body::behind`, `step::of`, `Unwritten`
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
- A STEP solid one of whose closed shells lists no face, the outer one or a void's, refused by that
  shell's number before any face of the solid is read, the whole file with it; and a part one body of
  which holds no matter not written (#1329)
  File: `solid/tests/a_step_solid_with_no_face_is_refused_read_or_written.rs`,
  `solid/tests/step_reader/hand_written.rs`
  Way in: `step::read`, `Unread::EmptyShell`, `step::of_bodies`, `Unwritten::Empty`
