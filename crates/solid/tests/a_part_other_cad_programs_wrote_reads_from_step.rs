//! A STEP file another CAD program wrote opens as an exact body: the analytic
//! surfaces and curves other programs write another way than Larissa 3D does
//! are read onto the kernel's own, and a real export of FreeCAD and of a
//! commercial CAD program opens exact.
//!
//! The FreeCAD files, `tests/fixtures/a_*_exported_by_freecad.step`, are
//! FreeCAD 26.3's own STEP export of each part, run headless through
//! `Import.export`, which is OpenCascade's STEP processor writing AP214. The
//! script `tests/fixtures/export_the_freecad_fixtures.py` builds each part and
//! makes the files again; it holds every dimension the closed forms below are
//! written from.
//!
//! The two NIST files, `tests/fixtures/nist_ftc_11_asme1_rb.stp` and
//! `tests/fixtures/nist_ctc_03_asme1_rc.stp`, are test parts of the NIST MBE
//! PMI Validation and Conformance Testing Project, from its AP203
//! geometry-only set, kept as NIST publishes them, courtesy of the National
//! Institute of Standards and Technology. A commercial CAD program exported
//! each; NIST removed which one. NIST states that they can be used without any
//! restrictions, and asks to be credited for them, which this paragraph is.
//!
//! The two fixtures whose curves are rational B-splines,
//! `tests/fixtures/a_box_with_a_hole_whose_rims_are_written_as_rational_b_splines.step`
//! and
//! `tests/fixtures/a_shaft_drilled_from_the_side_whose_meets_are_written_as_rational_b_splines.step`,
//! are made by `tests/fixtures/write_the_rational_b_spline_fixtures.py` out of
//! two fixtures beside them, each curve written as OpenCascade writes a
//! rational one: a complex instance of its seven records in alphabetical
//! order. The rims are the circle itself, of degree two in four quarter arcs,
//! weighed 1 and √2/2 by turns. Each meet is FreeCAD's own B-spline run at
//! another pace: its poles kept, its knots moved, and its poles weighed from
//! about a sixth to ten. Read without their weights, the rims would stray a
//! quarter of a millimetre off the circle and the meets five hundredths of a
//! millimetre off the meet, far past what either file's uncertainty allows.
//!
//! The two fixtures whose B-spline edges run between a face and itself or
//! between two faces on one surface,
//! `tests/fixtures/a_chamfered_shaft_whose_seams_are_written_as_b_splines.step`
//! and `tests/fixtures/a_shaft_split_in_halves_along_b_spline_edges.step`, are
//! made by `tests/fixtures/write_the_seam_fixtures.py` in the way OpenCascade
//! writes for FreeCAD. The first is FreeCAD's chamfered shaft, the seam of its
//! wall written as a B-spline of degree one, as OpenCascade writes a line it
//! converts, and the seam of its chamfer as one of degree three. The second is
//! written whole: a shaft whose wall is two half faces, each on a cylindrical
//! surface of its own, parted by two rulings written as B-splines.
//!
//! The four fixtures whose surfaces are swept,
//! `tests/fixtures/a_*_written_with_surfaces_of_revolution.step` and
//! `tests/fixtures/a_box_with_a_hole_written_with_surfaces_of_linear_extrusion.step`,
//! are made by `tests/fixtures/write_the_swept_surface_fixtures.py` out of
//! FreeCAD's exports of the same parts, every other instance left as FreeCAD
//! wrote it. Each cylinder, cone, sphere and torus of a turned part is written
//! as the line or the circle it turns about its axis, and each plane and the
//! hole's wall of the box as the line or the circle it raises. The axis or the
//! vector, and the curve, run each of the four ways they can, in turns, and
//! where the two together turn the surface's normal over, the face's sense is
//! turned over with it, so that every face faces where FreeCAD's did. A whole
//! circle about a point of the axis is the exception: it sweeps its ball
//! twice, once each way, and OpenCascade's reading of it, which faces out
//! whichever way the two run, is the one files are written for, so the
//! ball's face keeps FreeCAD's sense; the dome is written four times, its
//! ball turned each of the four ways. FreeCAD 26.3 reads every one of these
//! files to the part it was exported from. Its output does not tell a face
//! written the wrong way round, though: a face whose sense alone was turned
//! over was seen to read to the same part, whatever the file says, though
//! OpenCascade's translator itself, `StepToTopoDS_TranslateFace`, follows
//! the sense, so some later stage, likely its healing, unconfirmed, turns it
//! back. So each face's sense is held, besides,
//! by `tests/fixtures/check_the_swept_fixtures_with_open_cascade.py`, to the
//! normal of the surface OpenCascade builds from the file, its own rule for a
//! whole circle about the axis included, against the outward normal of
//! FreeCAD's own face.
//!
//! The fixtures whose edges are trimmed curves and polylines, whose faces are
//! offset surfaces, and those written again in inches,
//! `tests/fixtures/a_box_with_a_hole_whose_edges_are_trimmed_curves_and_polylines.step`,
//! `tests/fixtures/a_*_whose_faces_are_offsets_of_analytic_surfaces*.step`,
//! `tests/fixtures/a_box_with_a_hole_whose_top_is_an_offset_of_a_b_spline_surface.step`
//! and `tests/fixtures/a_box_with_a_hole_written_with_surfaces_of_linear_extrusion_in_inches.step`,
//! are made by `tests/fixtures/write_the_trimmed_offset_and_inch_fixtures.py`
//! out of FreeCAD's exports and the swept fixtures. Each straight edge of the
//! box is in turn a trimmed line, trimmed by points, by parameters, by both,
//! or against a line running the other way, or a polyline of its two ends;
//! one rim of the hole is its circle trimmed from 0 to 2π, the other a circle
//! turning the other way trimmed from 2π back to 0. Each plane is offset by 5
//! or -5 from a parallel plane facing either way, the face turned over where
//! the plane it comes from faces the other way; the box's hole is offset from
//! a cylinder of radius 9 by -3, the dome's wall from one of radius 10 by 5,
//! its half ball from a ball of radius 20 by -5.
//!
//! Closes #1198.
//! - A file using each form above, written the way OpenCascade writes it,
//!   reads exactly — no test: it is answered form by form, in the seven
//!   bullets below. "Reads exactly" is what #1185's tests mean by it: the
//!   body is exact, encloses the expected volume within the kernel's
//!   tolerance times its area, and answers to as many faces as the file has.
//!   FreeCAD 26.3 writes only the fifth form for the parts below, so the
//!   fixtures of the six others are written by hand in the style of an
//!   OpenCascade AP214 export, as #1185's were, and came out of no real CAD
//!   program
//! - the first form, rational B-splines, which OpenCascade writes as complex
//!   instances: a circle written as a rational B-spline reads back on the
//!   kernel's circle, and a meet curve is rebuilt from its two faces as
//!   Larissa's own B-splines are —
//!   `a_box_with_a_hole_whose_rims_are_written_as_rational_b_splines_reads_exact`,
//!   `a_shaft_drilled_from_the_side_whose_meets_are_written_as_rational_b_splines_reads_exact`
//! - the second form, a B-spline edge between a face and itself, or shared
//!   by more than two faces, the seam of a periodic face being one case. As
//!   the comment on the issue reads it: a periodic face's seam written as a
//!   B-spline, an edge one face uses twice, reads, on a cylinder and on a
//!   cone — `a_chamfered_shaft_whose_seams_are_written_as_b_splines_reads_exact`;
//!   so does a B-spline edge between two faces on one same surface, as where
//!   OpenCascade splits a periodic face in halves, whether the two faces name
//!   one surface or two equal ones —
//!   `a_shaft_whose_wall_is_split_in_halves_along_b_spline_edges_reads_exact`;
//!   and an edge used by more than two faces, which no manifold solid has,
//!   is still declined by name —
//!   `a_b_spline_edge_used_by_more_than_two_faces_is_declined_by_name`. Found
//!   on the way: a seam round a torus, along a parallel and along a meridian,
//!   and a meridian seam of a sphere, written as rational B-spline circles,
//!   read too —
//!   `a_ring_whose_seams_are_written_as_rational_b_spline_circles_reads_exact`,
//!   `a_turned_dome_whose_meridian_seam_is_written_as_a_rational_b_spline_reads_exact`
//! - the third form, `SURFACE_OF_REVOLUTION` of a line or a circle, which is
//!   a cone, a cylinder, a sphere or a torus: a line along the axis turned
//!   into a cylinder, a slanted one into a cone, a circle about a point of the
//!   axis into a sphere and one about a point off it into a torus, each face
//!   facing the way it should whichever way the axis and the curve run —
//!   `a_turned_part_written_with_surfaces_of_revolution_reads_exact`; and
//!   `SURFACE_OF_LINEAR_EXTRUSION` of a line or a circle, which is a plane or
//!   a cylinder —
//!   `a_box_with_a_hole_written_with_surfaces_of_linear_extrusion_reads_exact`.
//!   Found on the way: a circle raised at a slant sweeps an elliptic wall,
//!   and reads as one —
//!   `a_circle_raised_at_a_slant_reads_as_the_elliptic_wall_it_sweeps`; a
//!   skew line turned about an axis sweeps a hyperboloid, and is declined by
//!   its face and the keyword of its surface —
//!   `a_skew_line_turned_about_an_axis_is_declined_by_name`; and the swept
//!   curves' points and radii are read in the file's unit, the box written
//!   in inches reading at its true size —
//!   `a_box_with_a_hole_written_with_surfaces_of_linear_extrusion_in_inches_reads_at_its_true_size`.
//!   Found in review, against FreeCAD 26.3: a line turned into a cone may be
//!   written through a point past the apex, or from the apex the other way
//!   along, and the face still lies on the nappe its edges stand on —
//!   `a_cone_turned_from_a_line_whose_point_stands_past_its_apex_reads_exact`;
//!   a ball turned from a whole circle faces out, however its axis and its
//!   circle run and wherever the circle starts, as OpenCascade reads it —
//!   `a_ball_turned_from_a_whole_circle_faces_out_however_its_axis_and_circle_run_and_wherever_the_circle_starts`;
//!   and the form ISO 10303-42 allows, a ball turned from half a circle and a
//!   cone from a stretch of a line, the stretch saying the nappe, reads too,
//!   the half trimmed along the circle or against it, by its poles alone, or
//!   across the circle's start —
//!   `a_ball_turned_from_half_a_circle_and_a_cone_from_a_stretch_of_a_line_read_exact`.
//!   Found in a second review: a stretch of a line may cross the apex, and
//!   the cone still lies on the nappe its face's corners stand on —
//!   `a_cone_turned_from_a_stretch_of_its_line_across_the_apex_reads_exact`;
//!   the trims of a swept curve say which half turns and which way it faces,
//!   so a trim whose point and parameter name different places is declined,
//!   as malformed, there being no edge to name —
//!   `a_half_circle_whose_trims_points_and_parameters_disagree_is_declined_as_malformed`;
//!   so is a stretch of a circle longer than a turn —
//!   `a_stretch_of_a_circle_spanning_more_than_a_turn_is_declined_as_malformed`;
//!   and a surface raised from a trimmed line or circle reads as one raised
//!   from the whole curve — `a_box_with_a_hole_raised_from_trimmed_curves_reads_exact`
//! - the fourth form, `TRIMMED_CURVE`, `POLYLINE` and `OFFSET_SURFACE` of an
//!   analytic surface, where the result is analytic: a trimmed line or circle,
//!   whichever way it is trimmed and whichever way it runs against the curve
//!   it trims, and a polyline of two points, as an edge —
//!   `a_box_with_a_hole_whose_edges_are_trimmed_curves_and_polylines_reads_exact`;
//!   a plane, a cylinder and a sphere offset into another of their kind, the
//!   distance along the normal of the surface it is offset from and in the
//!   file's unit —
//!   `a_box_with_a_hole_whose_faces_are_offsets_of_analytic_surfaces_reads_exact`,
//!   `a_turned_dome_whose_faces_are_offsets_of_analytic_surfaces_reads_exact`.
//!   CTC-03, which NIST writes with trimmed curves, read before this form:
//!   they draw a wireframe beside its solid, which the reader never walks.
//!   Found on the way: each trim stands on its edge's vertex, and one a
//!   millimetre off, a point or a parameter, is declined by its edge —
//!   `a_trim_standing_a_millimetre_off_its_vertex_is_declined_by_its_edge`;
//!   a polyline bent at a third point is several lines and no one curve, and
//!   is declined by name — `a_polyline_bent_at_a_third_point_is_declined_by_name`;
//!   found in review, a polyline's ends stand on their vertices as a trim
//!   does, and one a millimetre off is declined by its edge —
//!   `a_polyline_whose_end_stands_a_millimetre_off_its_vertex_is_declined_by_its_edge`;
//!   a trim or a polyline's end off its vertex is declined as such,
//!   `TrimOffItsVertex`, rather than as an edge off its faces, which is not
//!   what is wrong;
//!   a cone and a torus offset into their own kind read too —
//!   `a_cone_and_a_torus_offset_into_their_own_kind_read_exact`; and an offset
//!   to a tube of no width is declined by name —
//!   `an_offset_to_no_radius_is_declined_by_name`
//! - the fifth form, `BREP_WITH_VOIDS`, a solid with an inner shell, which
//!   FreeCAD writes through OpenCascade as an `ORIENTED_CLOSED_SHELL` turned
//!   inside out: a ball's void, which has no edge —
//!   `a_box_with_a_spherical_void_freecad_exported_opens_exact`; and a
//!   cube's, whose loops turn inside out with its faces, the void standing
//!   where the file puts it and facing into itself —
//!   `a_box_with_a_cubic_void_freecad_exported_opens_exact`; while a void
//!   written as a plain `CLOSED_SHELL`, where the standard asks for an
//!   oriented one, is declined by that keyword —
//!   `a_void_written_as_a_plain_closed_shell_is_declined_by_its_keyword`
//! - the sixth form, ends laid back on their curve: a vertex shared by
//!   several edges and standing within the file's declared uncertainty of a
//!   conic is laid back onto it, rather than kept where the file put it; the
//!   body read, written back out by `step::of`, has the vertex on the circle
//!   to the last digits —
//!   `a_vertex_within_the_declared_uncertainty_of_a_circle_is_laid_back_onto_it`;
//!   and, as the decision comment reads it, a vertex within the uncertainty
//!   of a curve no conic holds is left where the file puts it —
//!   `a_vertex_within_the_declared_uncertainty_of_a_meet_is_left_where_the_file_puts_it`
//! - the seventh form, angles everywhere: the plane-angle unit applies to
//!   every angle the reader reads. It reads two: a cone's semi-angle, in the
//!   unit since #1185, and since the fourth form the parameter a
//!   `TRIMMED_CURVE` trims a circle or an ellipse at, which ISO 10303-42
//!   writes as an angle. A surface of revolution, an extrusion and an offset
//!   carry none, and no other number the reader takes is an angle. The rims
//!   of the trimmed box written in degrees, under a degree written the way
//!   OpenCascade writes one, read to the same body as in radians —
//!   `a_circle_trimmed_at_parameters_written_in_degrees_reads_to_the_same_body_as_in_radians`;
//!   and the same trims under a unit of radians are declined by their edge,
//!   which is what shows the unit is read —
//!   `a_circle_trimmed_in_degrees_under_a_unit_of_radians_is_declined_by_its_edge`
//! - A STEP actually exported by FreeCAD, and one by another CAD program,
//!   opens exactly. "Opens exactly" is the decision comment's reading: the
//!   whole file reads with no decline, to an exact body answering to the
//!   file's faces. A FreeCAD part encloses, within the kernel's tolerance
//!   times its area, the volume of a closed form or of the same part built
//!   by the kernel, never FreeCAD's own figure, which OpenCascade
//!   approximates; and it spans the box it was drawn in —
//!   `a_box_with_a_hole_freecad_exported_opens_exact`,
//!   `a_turned_shaft_with_a_cone_freecad_exported_opens_exact`,
//!   `a_turned_shaft_with_a_rounded_shoulder_freecad_exported_opens_exact`,
//!   `a_turned_dome_freecad_exported_opens_exact`,
//!   `a_box_with_rounded_upright_edges_freecad_exported_opens_exact`,
//!   `a_box_with_every_edge_rounded_freecad_exported_opens_exact`,
//!   `a_chamfered_shaft_freecad_exported_opens_exact`,
//!   `a_ball_freecad_exported_opens_exact`,
//!   `a_ring_freecad_exported_opens_exact`,
//!   `a_cone_to_a_point_freecad_exported_opens_exact`,
//!   `a_shaft_cut_at_a_slant_freecad_exported_opens_exact`,
//!   `a_shaft_drilled_from_the_side_freecad_exported_opens_exact`,
//!   `a_shaft_drilled_beside_its_axis_freecad_exported_opens_exact`,
//!   `a_ball_drilled_beside_its_centre_freecad_exported_opens_exact`,
//!   `a_plate_with_a_countersunk_hole_freecad_exported_opens_exact`,
//!   `a_box_with_a_spherical_void_freecad_exported_opens_exact`,
//!   `a_box_with_a_cubic_void_freecad_exported_opens_exact`.
//!   A NIST part gives no volume, and spans the box its own vertices span
//!   within the uncertainty the file declares —
//!   `the_part_nist_published_as_ctc_03_opens_exact`; but every vertex of
//!   FTC-11 stands on one half-plane, so the box of that washer is read off
//!   its circles and its tori instead, and its section, closed in form, holds
//!   it to its volume besides —
//!   `the_washer_nist_published_as_ftc_11_opens_exact`. Found in review: a
//!   face of CTC-03 read inside out would keep its faces and its box, so it
//!   is held, loosely, to the volume OpenCascade reads in it too —
//!   `the_part_nist_published_as_ctc_03_opens_exact`
//! - from the issue's "What must not break", everything
//!   `a_part_read_from_step.rs` reads today still reads, at the same
//!   tolerance — no test: that file's own tests are the net, and this issue
//!   changes none of them
//! - from the issue's "What must not break", a surface no analytic kind holds
//!   is still declined by name, never approximated: a surface of revolution
//!   of a B-spline curve, and an offset of a B-spline surface, are declined by
//!   the face that lies on them —
//!   `a_surface_of_revolution_of_a_b_spline_curve_is_declined_by_name`,
//!   `an_offset_of_a_b_spline_surface_is_declined_by_name`; a face on a
//!   rational B-spline surface, the commonest free-form face, which OpenCascade
//!   writes as a complex instance, was declined too until #1457 (#1266), and is
//!   read exact since — `a_cube_whose_top_is_a_rational_dome_opens_exact`
//! - found by the mutants campaign: a trim's point and a sweep's facing are
//!   read round a circle wherever a file starts it, its sine and its cosine
//!   both at work — `a_rim_trimmed_from_where_its_circle_does_not_start_reads_exact`,
//!   `a_ball_and_a_ring_turned_from_circles_started_anywhere_round_read_exact`;
//!   an axis, a seam and a cone's nappe are read off the origin as at it —
//!   `turned_parts_and_seams_standing_off_the_origin_read_exact`; a cone to a
//!   point turned from its line, one corner of its face at the apex, reads —
//!   `a_cone_to_a_point_turned_from_its_line_reads_exact`; an ellipse, or a
//!   circle in a plane that does not hold the axis, turned about it is
//!   declined by name — `an_ellipse_turned_about_an_axis_is_declined_by_name`,
//!   `a_circle_turned_about_an_axis_its_plane_does_not_hold_is_declined_by_name`;
//!   a trim written as neither a point nor a parameter is malformed —
//!   `a_trim_written_as_neither_a_point_nor_a_parameter_is_declined_as_malformed`;
//!   a parameter along a line counts lengths of its vector —
//!   `a_line_trimmed_by_parameters_is_measured_in_lengths_of_its_vector`; a
//!   parabola trimmed against its own way reads, the trim's sense composed
//!   with its edge's — `a_parabola_trimmed_against_its_own_way_reads_exact`;
//!   a vertex where two arcs of one circle meet is laid back onto it, one on
//!   two circles, or further off than the declared uncertainty, is left —
//!   `a_vertex_where_two_arcs_of_one_circle_meet_is_laid_back_onto_it`,
//!   `a_vertex_on_two_conics_is_left_where_the_file_puts_it`,
//!   `a_vertex_further_off_its_circle_than_the_declared_uncertainty_is_left_where_the_file_puts_it`;
//!   in a file declaring no uncertainty, a stretch's trims are held at the
//!   reach of its curve —
//!   `a_stretch_s_trims_in_a_file_declaring_no_uncertainty_are_held_at_the_reach_of_its_curve`;
//!   and a plane turned from a stretch of a line faces the way the side of
//!   the axis the stretch stands on says —
//!   `a_plane_turned_from_a_stretch_of_a_line_trimmed_at_its_ends_reads_exact`.
//!   The new variants that read were each read by FreeCAD 26.3 to the same
//!   part, and their swept faces held to OpenCascade's own normals; FreeCAD
//!   cannot read a plane turned from a stretch that reaches the axis, so the
//!   last is FTC-11's underside, which does not. A spindle turned from its
//!   tube circle, whole or trimmed to its lobe, reads as its lobe on the
//!   centre's side —
//!   `a_spindle_turned_from_its_tube_whole_or_trimmed_to_its_lobe_reads_exact`;
//!   a rugby ball turned from the arc of its lobe, across the axis from its
//!   circle's centre, reads as that lobe —
//!   `a_rugby_ball_turned_from_the_arc_of_its_lobe_reads_exact`; a whole
//!   surface written facing into its solid is declined by its face, as
//!   `FaceInsideOut`, rather than read as negative matter —
//!   `a_face_written_facing_into_its_solid_is_declined_rather_than_read`. A
//!   face whose sense alone is turned over keeps its loop, and by ISO
//!   10303-42 bounds the other part of its surface: a ball's face becomes the
//!   pocket below its rim, which reads —
//!   `a_ball_face_turned_over_on_its_own_loop_reads_as_the_pocket_it_bounds`,
//!   where FreeCAD's output is the dome, though OpenCascade's translator
//!   follows the sense as the standard does; and a flat face
//!   becomes the rest of its plane, which bounds nothing and is declined —
//!   `a_flat_face_turned_over_on_its_own_loops_is_declined`. Found in a third review: a ball turned from a stretch that crosses the
//!   axis, which sweeps part of it twice, faces out as from its whole circle,
//!   wherever the circle starts —
//!   `a_ball_turned_from_a_stretch_that_crosses_its_axis_faces_out_as_from_its_whole_circle`;
//!   a rugby ball turned from its whole tube circle reads as the lobe its face
//!   faces out of — `a_rugby_ball_turned_from_its_whole_tube_circle_reads_exact`;
//!   and how a face faces is told the same far from the origin, a plate half
//!   a millimetre thick read alike at 60 m and 600 m —
//!   `a_thin_plate_far_from_the_origin_reads_exact`, the plate FreeCAD's own
//!   export, `tests/fixtures/a_thin_plate_with_a_hole_exported_by_freecad.step`,
//!   which FreeCAD reads to its volume at either distance. Found in a fourth
//!   review: a half circle trimmed by a pole a hair past the axis, within
//!   the file's allowance, is the half circle still —
//!   `a_half_circle_trimmed_within_the_file_s_allowance_past_its_pole_turns_the_ball_it_bounds`;
//!   and a void turned from a whole tube circle takes its lobe from its face
//!   as written, before the void turns it —
//!   `a_rugby_ball_void_turned_from_its_whole_tube_circle_reads_as_its_lobe`.
//!   Found by the last mutants campaign: a face with a corner off the axis
//!   lies on the lobe that corner stands on, wherever the axis's own point
//!   and the stretch's middle stand —
//!   `a_rugby_ball_cut_level_reads_on_the_lobe_its_corner_stands_on`; a
//!   spindle whose tube reaches past the axis further than its centre stands
//!   off it reads as its lobe, about either side and off the origin —
//!   `a_slim_spindle_turned_from_its_whole_tube_circle_reads_exact`; a wall
//!   raised from a tilted circle faces out wherever round the circle its
//!   stretch's middle stands —
//!   `a_tilted_circle_raised_faces_out_wherever_round_it_its_stretch_s_middle_stands`;
//!   and a plane turned from a line reads with a corner of its face off it
//!   within the file's allowance —
//!   `a_plane_turned_from_a_line_reads_exact_with_a_corner_off_it_within_the_allowance`.
//!   FreeCAD 26.3 reads the tilted wall and the plane to the same part; it
//!   reads the cut rugby ball as no solid and the slim spindle short of its
//!   volume, which the closed form gives as the kernel builds it, so it is no
//!   oracle for those two, whose swept faces were held to OpenCascade's own
//!   normals instead
//! - found in review: nothing held a face's corners to its surface, so a
//!   face whose surface stands off edges each read right went through whole;
//!   the top of a box raised a millimetre off its edges is declined by one of
//!   them — `a_face_whose_surface_stands_a_millimetre_off_its_edges_is_declined_by_one_of_them`

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::brep::Scale;
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::step::Unread;
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Loop, step};

/// Reads a file of one solid.
fn read_solid(text: &str, millimetres_per_unit: f64) -> Result<Body, step::Unread> {
    step::read(text, millimetres_per_unit).map(|mut bodies| {
        assert_eq!(bodies.len(), 1, "a file of one solid is read as several");
        bodies.remove(0)
    })
}

const GROUND: Frame = Frame {
    origin: DVec3::ZERO,
    u: DVec3::X,
    v: DVec3::Y,
};

fn exact(outline: Contour) -> Profile<'static> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

fn raised(outline: Contour, frame: Frame, height: f64) -> Body {
    Body::default()
        .tool_raised(&exact(outline), frame, frame.normal() * height)
        .expect("the exact kernel raises it")
}

fn on_a_part(tool: Body) -> Body {
    Body::default()
        .union(&tool)
        .expect("the part takes the tool")
}

fn disc(center: DVec2, radius: f64) -> Contour {
    Contour {
        corners: vec![center + DVec2::X * radius],
        runs: vec![Run::Round { center, turn: TAU }],
    }
}

/// A ball of radius 15: a half disc turned about the sketch's Y axis, the
/// half circle sampled as the drawing it was read from.
fn ball() -> Body {
    let sampled: Vec<DVec2> = (0..=32)
        .map(|step| DVec2::from_angle(-FRAC_PI_2 + PI * f64::from(step) / 32.0) * 15.0)
        .collect();
    let sampled: &'static [DVec2] = Box::leak(sampled.into_boxed_slice());
    let profile = Profile {
        exact: Some((
            Contour {
                corners: vec![DVec2::new(0.0, -15.0), DVec2::new(0.0, 15.0)],
                runs: vec![
                    Run::Round {
                        center: DVec2::ZERO,
                        turn: PI,
                    },
                    Run::Straight,
                ],
            },
            Vec::new(),
        )),
        sampled: Loop::straight(sampled),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let about_y = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    on_a_part(
        Body::default()
            .tool_turned(&profile, GROUND, &Turn::of(about_y, TAU, 1e-4, &profile))
            .expect("the exact kernel turns it"),
    )
}

/// The shaft FreeCAD drills: radius 10 standing from 0 to 40, drilled through
/// along X by a hole of radius 4 about the line `y = across, z = 20`, from
/// `x = -20` to `x = 20`.
fn drilled_shaft(across: f64) -> Body {
    let side = Frame {
        origin: DVec3::new(-20.0, 0.0, 0.0),
        u: DVec3::Y,
        v: DVec3::Z,
    };
    on_a_part(raised(disc(DVec2::ZERO, 10.0), GROUND, 40.0))
        .difference(&raised(disc(DVec2::new(across, 20.0), 4.0), side, 40.0))
        .expect("the exact kernel drills it")
}

/// The ball FreeCAD drills: radius 15 about the origin, drilled through along
/// Z by a hole of radius 5 about the line `x = 4, y = 0`, from `z = -20` to
/// `z = 20`.
fn drilled_ball() -> Body {
    let below = Frame {
        origin: DVec3::new(0.0, 0.0, -20.0),
        ..GROUND
    };
    ball()
        .difference(&raised(disc(DVec2::new(4.0, 0.0), 5.0), below, 40.0))
        .expect("the exact kernel drills it")
}

/// The faces a body answers to, which is what a click can light: each number
/// a step gave that a face of it still carries, and each piece a cut parted
/// from a face, numbered past every step's.
fn faces(body: &Body) -> usize {
    let numbered = (0..body.faces_end())
        .filter(|&face| body.has_face(face))
        .count();
    numbered + body.pieces().len()
}

/// The area of the body's surface as its triangles draw it.
fn area(body: &Body) -> f64 {
    body.triangles()
        .iter()
        .map(|[a, b, c]| (*b - *a).cross(*c - *a).length() / 2.0)
        .sum()
}

/// What a part is to open as: the faces it answers to, the matter it
/// encloses, the area its tolerance on that matter is weighed by, and the
/// lowest and the highest corner of its box.
struct Expected {
    faces: usize,
    volume: f64,
    area: f64,
    low: DVec3,
    high: DVec3,
}

impl Expected {
    /// The part the kernel builds of the same operations: its volume, its
    /// area and its box, and the faces the file gives it.
    fn built(body: &Body, faces: usize) -> Expected {
        let (low, high) = body.bounds().expect("the part built holds matter");
        Expected {
            faces,
            volume: body.volume(),
            area: area(body),
            low,
            high,
        }
    }
}

/// The body a file another CAD program wrote opens as, read in millimetres:
/// exact, answering to the faces expected, enclosing the volume expected
/// within the kernel's tolerance times the area — all a surface moved by the
/// tolerance can change — and spanning the box expected within the
/// tolerance.
fn opens_exact(text: &str, part: &str, expected: Expected) -> Body {
    let read =
        read_solid(text, 1.0).unwrap_or_else(|unread| panic!("{part} does not open: {unread:?}"));

    assert!(read.is_exact(), "{part} opens on the flats, not exact");
    assert_eq!(
        faces(&read),
        expected.faces,
        "{part} answers to {} faces, the file holds {}",
        faces(&read),
        expected.faces
    );
    let reach = expected.low.abs().max(expected.high.abs()).max_element();
    let tolerance = Scale::HAIR * Scale::of(reach).eps();
    let allowed = tolerance * expected.area;
    assert!(
        (read.volume() - expected.volume).abs() <= allowed,
        "{part} encloses {} mm³, the part drawn {} mm³ — {} apart, {allowed} allowed",
        read.volume(),
        expected.volume,
        (read.volume() - expected.volume).abs()
    );
    let (low, high) = read.bounds().expect("the body read holds matter");
    assert!(
        (low - expected.low).abs().max_element() <= tolerance
            && (high - expected.high).abs().max_element() <= tolerance,
        "{part} spans {low} to {high}, the part drawn {} to {}",
        expected.low,
        expected.high
    );
    read
}

/// A block 40 by 30 by 20, bored through its height by a hole of radius 6
/// about `(20, 15)`.
fn the_block_bored_by_freecad() -> Expected {
    let section = 40.0 * 30.0 - PI * 6.0 * 6.0;
    Expected {
        faces: 7,
        volume: section * 20.0,
        area: 2.0 * section + 2.0 * (40.0 + 30.0) * 20.0 + TAU * 6.0 * 20.0,
        low: DVec3::ZERO,
        high: DVec3::new(40.0, 30.0, 20.0),
    }
}

#[test]
fn a_box_with_a_hole_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_box_with_a_hole_exported_by_freecad.step"),
        "the box with a hole FreeCAD exported",
        the_block_bored_by_freecad(),
    );
}

/// Turned about Z: radius 20 from 0 to 10, a cone narrowing to radius 12 from
/// 10 to 18, radius 12 up to 40.
fn the_turned_shaft_with_a_cone() -> Expected {
    let cone = PI * 8.0 / 3.0 * (20.0 * 20.0 + 20.0 * 12.0 + 12.0 * 12.0);
    let slant = (8.0f64 * 8.0 + 8.0 * 8.0).sqrt();
    Expected {
        faces: 5,
        volume: PI * 20.0 * 20.0 * 10.0 + cone + PI * 12.0 * 12.0 * 22.0,
        area: PI * 20.0 * 20.0
            + TAU * 20.0 * 10.0
            + PI * (20.0 + 12.0) * slant
            + TAU * 12.0 * 22.0
            + PI * 12.0 * 12.0,
        low: DVec3::new(-20.0, -20.0, 0.0),
        high: DVec3::new(20.0, 20.0, 40.0),
    }
}

#[test]
fn a_turned_shaft_with_a_cone_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_turned_shaft_with_a_cone_exported_by_freecad.step"),
        "the turned shaft with a cone FreeCAD exported",
        the_turned_shaft_with_a_cone(),
    );
}

/// Turned about Z: radius 20 from 0 to 10, a quarter round of radius 6 about
/// the circle of radius 14 at 10 up to radius 14 at 16, radius 14 up to 40.
/// The round's matter and its face are a quarter disc and a quarter circle
/// turned, by Pappus.
fn the_turned_shaft_with_a_rounded_shoulder() -> Expected {
    let quarter_disc = PI * 6.0 * 6.0 / 4.0;
    let quarter_circle = PI * 6.0 / 2.0;
    Expected {
        faces: 5,
        volume: PI * 20.0 * 20.0 * 10.0
            + PI * 14.0 * 14.0 * 30.0
            + TAU * (14.0 + 4.0 * 6.0 / (3.0 * PI)) * quarter_disc,
        area: PI * 20.0 * 20.0
            + TAU * 20.0 * 10.0
            + TAU * (14.0 + 2.0 * 6.0 / PI) * quarter_circle
            + TAU * 14.0 * 24.0
            + PI * 14.0 * 14.0,
        low: DVec3::new(-20.0, -20.0, 0.0),
        high: DVec3::new(20.0, 20.0, 40.0),
    }
}

#[test]
fn a_turned_shaft_with_a_rounded_shoulder_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_turned_shaft_with_a_rounded_shoulder_exported_by_freecad.step"),
        "the turned shaft with a rounded shoulder FreeCAD exported",
        the_turned_shaft_with_a_rounded_shoulder(),
    );
}

/// Turned about Z: radius 15 from 0 to 20, under a half ball of radius 15.
fn the_turned_dome() -> Expected {
    Expected {
        faces: 3,
        volume: PI * 15.0 * 15.0 * 20.0 + 2.0 / 3.0 * PI * 15.0 * 15.0 * 15.0,
        area: PI * 15.0 * 15.0 + TAU * 15.0 * 20.0 + TAU * 15.0 * 15.0,
        low: DVec3::new(-15.0, -15.0, 0.0),
        high: DVec3::new(15.0, 15.0, 35.0),
    }
}

#[test]
fn a_turned_dome_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_turned_dome_exported_by_freecad.step"),
        "the turned dome FreeCAD exported",
        the_turned_dome(),
    );
}

/// A block 40 by 30 by 20, its four upright edges rounded by 4.
fn the_box_with_rounded_upright_edges() -> Expected {
    let section = 40.0 * 30.0 - (4.0 - PI) * 4.0 * 4.0;
    let round = 2.0 * (40.0 + 30.0) - 8.0 * 4.0 + TAU * 4.0;
    Expected {
        faces: 10,
        volume: section * 20.0,
        area: 2.0 * section + round * 20.0,
        low: DVec3::ZERO,
        high: DVec3::new(40.0, 30.0, 20.0),
    }
}

const BOX_WITH_ROUNDED_UPRIGHT_EDGES: &str =
    include_str!("fixtures/a_box_with_rounded_upright_edges_exported_by_freecad.step");

#[test]
fn a_box_with_rounded_upright_edges_freecad_exported_opens_exact() {
    opens_exact(
        BOX_WITH_ROUNDED_UPRIGHT_EDGES,
        "the box with rounded upright edges FreeCAD exported",
        the_box_with_rounded_upright_edges(),
    );
}

/// A block 40 by 30 by 20, every edge rounded by 4: the block 32 by 22 by 12
/// inside it grown by a ball of radius 4, its faces, a quarter cylinder along
/// each edge and an eighth of a ball at each corner.
fn the_box_with_every_edge_rounded() -> Expected {
    let (a, b, c, r) = (32.0, 22.0, 12.0, 4.0);
    let sides = 2.0 * (a * b + b * c + c * a);
    Expected {
        faces: 26,
        volume: a * b * c + sides * r + PI * (a + b + c) * r * r + 4.0 / 3.0 * PI * r * r * r,
        area: sides + TAU * (a + b + c) * r + 4.0 * PI * r * r,
        low: DVec3::ZERO,
        high: DVec3::new(40.0, 30.0, 20.0),
    }
}

const BOX_WITH_EVERY_EDGE_ROUNDED: &str =
    include_str!("fixtures/a_box_with_every_edge_rounded_exported_by_freecad.step");

#[test]
fn a_box_with_every_edge_rounded_freecad_exported_opens_exact() {
    opens_exact(
        BOX_WITH_EVERY_EDGE_ROUNDED,
        "the box with every edge rounded FreeCAD exported",
        the_box_with_every_edge_rounded(),
    );
}

/// A shaft of radius 10 standing from 0 to 30, its top edge chamfered by 2:
/// a ring of a right triangle of legs 2 taken away, by Pappus.
fn the_chamfered_shaft() -> Expected {
    let ring = TAU * (10.0 - 2.0 / 3.0) * (2.0 * 2.0 / 2.0);
    let slant = (2.0f64 * 2.0 + 2.0 * 2.0).sqrt();
    Expected {
        faces: 4,
        volume: PI * 10.0 * 10.0 * 30.0 - ring,
        area: PI * 10.0 * 10.0 + TAU * 10.0 * 28.0 + PI * (10.0 + 8.0) * slant + PI * 8.0 * 8.0,
        low: DVec3::new(-10.0, -10.0, 0.0),
        high: DVec3::new(10.0, 10.0, 30.0),
    }
}

#[test]
fn a_chamfered_shaft_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_chamfered_shaft_exported_by_freecad.step"),
        "the chamfered shaft FreeCAD exported",
        the_chamfered_shaft(),
    );
}

/// A ball of radius 15 about the origin.
#[test]
fn a_ball_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_ball_exported_by_freecad.step"),
        "the ball FreeCAD exported",
        Expected {
            faces: 1,
            volume: 4.0 / 3.0 * PI * 15.0 * 15.0 * 15.0,
            area: 4.0 * PI * 15.0 * 15.0,
            low: DVec3::splat(-15.0),
            high: DVec3::splat(15.0),
        },
    );
}

/// A torus about Z through the origin, of major radius 20 and minor radius 5.
fn the_ring() -> Expected {
    Expected {
        faces: 1,
        volume: TAU * 20.0 * PI * 5.0 * 5.0,
        area: TAU * 20.0 * TAU * 5.0,
        low: DVec3::new(-25.0, -25.0, -5.0),
        high: DVec3::new(25.0, 25.0, 5.0),
    }
}

const RING: &str = include_str!("fixtures/a_ring_exported_by_freecad.step");

#[test]
fn a_ring_freecad_exported_opens_exact() {
    opens_exact(RING, "the ring FreeCAD exported", the_ring());
}

/// A cone about Z of radius 10 on the ground, its apex at 25.
fn the_cone_to_a_point() -> Expected {
    let slant = (10.0f64 * 10.0 + 25.0 * 25.0).sqrt();
    Expected {
        faces: 2,
        volume: PI * 10.0 * 10.0 * 25.0 / 3.0,
        area: PI * 10.0 * 10.0 + PI * 10.0 * slant,
        low: DVec3::new(-10.0, -10.0, 0.0),
        high: DVec3::new(10.0, 10.0, 25.0),
    }
}

const CONE_TO_A_POINT: &str = include_str!("fixtures/a_cone_to_a_point_exported_by_freecad.step");

#[test]
fn a_cone_to_a_point_freecad_exported_opens_exact() {
    opens_exact(
        CONE_TO_A_POINT,
        "the cone to a point FreeCAD exported",
        the_cone_to_a_point(),
    );
}

/// A shaft of radius 10 standing from 0, everything above the plane
/// `z = 25 + y tan 30°` taken away: as much matter as the shaft 25 high, and
/// a top an ellipse of half-axes 10 and 10 / cos 30°.
#[test]
fn a_shaft_cut_at_a_slant_freecad_exported_opens_exact() {
    let lean = 30f64.to_radians();
    opens_exact(
        include_str!("fixtures/a_shaft_cut_at_a_slant_exported_by_freecad.step"),
        "the shaft cut at a slant FreeCAD exported",
        Expected {
            faces: 3,
            volume: PI * 10.0 * 10.0 * 25.0,
            area: PI * 10.0 * 10.0 + PI * 10.0 * 10.0 / lean.cos() + TAU * 10.0 * 25.0,
            low: DVec3::new(-10.0, -10.0, 0.0),
            high: DVec3::new(10.0, 10.0, 25.0 + 10.0 * lean.tan()),
        },
    );
}

#[test]
fn a_shaft_drilled_from_the_side_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_shaft_drilled_from_the_side_exported_by_freecad.step"),
        "the shaft drilled from the side FreeCAD exported",
        Expected::built(&drilled_shaft(0.0), 4),
    );
}

#[test]
fn a_shaft_drilled_beside_its_axis_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_shaft_drilled_beside_its_axis_exported_by_freecad.step"),
        "the shaft drilled beside its axis FreeCAD exported",
        Expected::built(&drilled_shaft(3.0), 4),
    );
}

#[test]
fn a_ball_drilled_beside_its_centre_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_ball_drilled_beside_its_centre_exported_by_freecad.step"),
        "the ball drilled beside its centre FreeCAD exported",
        Expected::built(&drilled_ball(), 2),
    );
}

/// A plate 40 by 40 by 10, bored through at `(20, 20)` by a hole of radius 4,
/// countersunk from radius 4 at 5 up to radius 9 at its top.
#[test]
fn a_plate_with_a_countersunk_hole_freecad_exported_opens_exact() {
    let countersink = PI * 5.0 / 3.0 * (4.0 * 4.0 + 4.0 * 9.0 + 9.0 * 9.0);
    let slant = (5.0f64 * 5.0 + 5.0 * 5.0).sqrt();
    opens_exact(
        include_str!("fixtures/a_plate_with_a_countersunk_hole_exported_by_freecad.step"),
        "the plate with a countersunk hole FreeCAD exported",
        Expected {
            faces: 8,
            volume: 40.0 * 40.0 * 10.0 - PI * 4.0 * 4.0 * 5.0 - countersink,
            area: (40.0 * 40.0 - PI * 9.0 * 9.0)
                + (40.0 * 40.0 - PI * 4.0 * 4.0)
                + 4.0 * 40.0 * 10.0
                + TAU * 4.0 * 5.0
                + PI * (4.0 + 9.0) * slant,
            low: DVec3::ZERO,
            high: DVec3::new(40.0, 40.0, 10.0),
        },
    );
}

/// A cube of side 40, hollowed by a ball of radius 10 about its centre, which
/// FreeCAD writes as a `BREP_WITH_VOIDS`: the cube's shell, and the ball's as
/// an `ORIENTED_CLOSED_SHELL` turned inside out.
#[test]
fn a_box_with_a_spherical_void_freecad_exported_opens_exact() {
    opens_exact(
        include_str!("fixtures/a_box_with_a_spherical_void_exported_by_freecad.step"),
        "the box with a spherical void FreeCAD exported",
        Expected {
            faces: 7,
            volume: 40.0 * 40.0 * 40.0 - 4.0 / 3.0 * PI * 10.0 * 10.0 * 10.0,
            area: 6.0 * 40.0 * 40.0 + 4.0 * PI * 10.0 * 10.0,
            low: DVec3::ZERO,
            high: DVec3::splat(40.0),
        },
    );
}

const BOX_WITH_A_CUBIC_VOID: &str =
    include_str!("fixtures/a_box_with_a_cubic_void_exported_by_freecad.step");

/// A cube of side 40, hollowed by a cube of side 10 from `(10, 12, 14)` to
/// `(20, 22, 24)`, which FreeCAD writes as a `BREP_WITH_VOIDS`: the void's
/// faces and their loops written as the small cube's own, and its
/// `ORIENTED_CLOSED_SHELL` turning them all inside out. A ray from within the
/// void meets its ceiling first, facing down into it.
#[test]
fn a_box_with_a_cubic_void_freecad_exported_opens_exact() {
    let read = opens_exact(
        BOX_WITH_A_CUBIC_VOID,
        "the box with a cubic void FreeCAD exported",
        Expected {
            faces: 12,
            volume: 40.0 * 40.0 * 40.0 - 10.0 * 10.0 * 10.0,
            area: 6.0 * 40.0 * 40.0 + 6.0 * 10.0 * 10.0,
            low: DVec3::ZERO,
            high: DVec3::splat(40.0),
        },
    );

    let hit = read
        .ray_hit(DVec3::new(15.0, 17.0, 19.0), DVec3::Z)
        .expect("a ray from within the void meets the box");
    assert!(
        (hit.distance - 5.0).abs() <= 1e-9 && hit.normal.dot(DVec3::NEG_Z) > 1.0 - 1e-9,
        "a ray up from the void's middle meets a face {} away facing {}, not its ceiling 5 \
         away facing down",
        hit.distance,
        hit.normal
    );
}

/// The box with a cubic void, its `BREP_WITH_VOIDS` naming the void's
/// `CLOSED_SHELL` itself rather than the `ORIENTED_CLOSED_SHELL` holding it.
#[test]
fn a_void_written_as_a_plain_closed_shell_is_declined_by_its_keyword() {
    let (oriented, plain) = (
        "#15 = BREP_WITH_VOIDS('',#16,(#165));",
        "#166 = CLOSED_SHELL(",
    );
    assert!(
        BOX_WITH_A_CUBIC_VOID.contains(oriented) && BOX_WITH_A_CUBIC_VOID.contains(plain),
        "the box with a cubic void no longer names its void #165, held in #166"
    );
    let text = BOX_WITH_A_CUBIC_VOID.replace(oriented, "#15 = BREP_WITH_VOIDS('',#16,(#166));");

    let unread = step::read(&text, 1.0).expect_err("a void of a plain closed shell is read");

    assert!(
        matches!(
            &unread,
            Unread::Unheld { entity: 166, keyword } if keyword == "CLOSED_SHELL"
        ),
        "a void of a plain closed shell is declined as {unread:?}, not as the closed shell #166"
    );
}

/// The box with a hole of the rational fixtures: 52.4 by 31.7 by 12.3, bored
/// through its height by a hole of radius 4.35 about `(17.9, 13.3)`.
fn the_box_with_a_hole() -> Expected {
    let (width, depth, height, radius) = (52.4, 31.7, 12.3, 4.35);
    let section = width * depth - PI * radius * radius;
    Expected {
        faces: 7,
        volume: section * height,
        area: 2.0 * section + 2.0 * (width + depth) * height + TAU * radius * height,
        low: DVec3::ZERO,
        high: DVec3::new(width, depth, height),
    }
}

#[test]
fn a_box_with_a_hole_whose_rims_are_written_as_rational_b_splines_reads_exact() {
    opens_exact(
        include_str!(
            "fixtures/a_box_with_a_hole_whose_rims_are_written_as_rational_b_splines.step"
        ),
        "the box with a hole whose rims are written as rational B-splines",
        the_box_with_a_hole(),
    );
}

#[test]
fn a_shaft_drilled_from_the_side_whose_meets_are_written_as_rational_b_splines_reads_exact() {
    opens_exact(
        include_str!(
            "fixtures/a_shaft_drilled_from_the_side_whose_meets_are_written_as_rational_b_splines.step"
        ),
        "the shaft drilled from the side whose meets are written as rational B-splines",
        Expected::built(&drilled_shaft(0.0), 4),
    );
}

/// The section of FTC-11 by a half-plane through its axis, Z: a band from
/// radius 16 to 31.5 and from -1.5 to 0, and on top of it two beads, arcs of
/// radius 1.5 about the points at radius 17.5 and 30 on the ground, with the
/// flat at 0.425 between them. Turned, by Pappus, into the volume and the
/// area of the washer.
fn the_washer_s_volume_and_area() -> (f64, f64) {
    let (tube, flat) = (1.5f64, 0.425f64);
    let meets = (flat / tube).asin();
    let (inner, outer) = (17.5, 30.0);
    let (from, to) = (inner + tube * meets.cos(), outer - tube * meets.cos());
    let under = |centre: f64, from: f64, to: f64| {
        let swept =
            |t: f64| centre * (t / 2.0 - (2.0 * t).sin() / 4.0) + tube * t.sin().powi(3) / 3.0;
        TAU * tube * tube * (swept(to) - swept(from))
    };
    let along = |centre: f64, from: f64, to: f64| {
        let swept = |t: f64| centre * t + tube * t.sin();
        TAU * tube * (swept(to) - swept(from))
    };
    let band = PI * (31.5 * 31.5 - 16.0 * 16.0);
    let between = PI * (to * to - from * from);
    let volume =
        band * 1.5 + under(inner, meets, PI) + between * flat + under(outer, 0.0, PI - meets);
    let area = TAU * 16.0 * 1.5
        + TAU * 31.5 * 1.5
        + band
        + between
        + along(inner, meets, PI)
        + along(outer, 0.0, PI - meets);
    (volume, area)
}

#[test]
fn the_washer_nist_published_as_ftc_11_opens_exact() {
    opens_exact(WASHER, "FTC-11, as NIST publishes it", the_washer());
}

const WASHER: &str = include_str!("fixtures/nist_ftc_11_asme1_rb.stp");

/// FTC-11: six faces, its volume and its area turned from its section, and
/// the box its outer wall and its beads' crests span.
fn the_washer() -> Expected {
    let (volume, area) = the_washer_s_volume_and_area();
    Expected {
        faces: 6,
        volume,
        area,
        low: DVec3::new(-31.5, -31.5, -1.5),
        high: DVec3::new(31.5, 31.5, 1.5),
    }
}

/// CTC-03 spans the box its vertices span, within the uncertainty the file
/// declares; and it encloses, within a hundred-thousandth, the volume
/// OpenCascade reads in the same file through FreeCAD 26.3. That figure is
/// OpenCascade's approximation, not the part's: the bound only keeps a face
/// read inside out, which leaves the faces and the box as they were, from
/// passing.
#[test]
fn the_part_nist_published_as_ctc_03_opens_exact() {
    const INCH: f64 = 25.4;
    let read = read_solid(include_str!("fixtures/nist_ctc_03_asme1_rc.stp"), 1.0)
        .unwrap_or_else(|unread| panic!("CTC-03, as NIST publishes it, does not open: {unread:?}"));

    assert!(read.is_exact(), "CTC-03 opens on the flats, not exact");
    assert_eq!(
        faces(&read),
        139,
        "CTC-03 answers to {} faces, the file holds 139",
        faces(&read)
    );
    let vertices_low = DVec3::new(-9.82523965131532, -1.0244429976241e-16, 0.0) * INCH;
    let vertices_high = DVec3::new(2.10245064736294, 19.112, 6.40473030437686) * INCH;
    let uncertainty = 7.8740157480315e-7 * INCH;
    let (low, high) = read.bounds().expect("CTC-03 holds matter");
    assert!(
        (low - vertices_low).abs().max_element() <= uncertainty
            && (high - vertices_high).abs().max_element() <= uncertainty,
        "CTC-03 spans {low} to {high}, its vertices {vertices_low} to {vertices_high}"
    );
    let opencascade = 331_938.272;
    assert!(
        (read.volume() - opencascade).abs() <= 1e-5 * opencascade,
        "CTC-03 encloses {} mm³, OpenCascade reads {opencascade} mm³ in it",
        read.volume()
    );
}

#[test]
fn a_chamfered_shaft_whose_seams_are_written_as_b_splines_reads_exact() {
    opens_exact(
        include_str!("fixtures/a_chamfered_shaft_whose_seams_are_written_as_b_splines.step"),
        "the chamfered shaft whose seams are written as B-splines",
        the_chamfered_shaft(),
    );
}

const SHAFT_SPLIT_IN_HALVES: &str =
    include_str!("fixtures/a_shaft_split_in_halves_along_b_spline_edges.step");

/// The line of the shaft split in halves that sets its second half on a
/// cylindrical surface of its own, `#67`, and the same line setting it on
/// the first half's, `#55`.
const SECOND_HALF_ON_ITS_OWN_SURFACE: &str = "#74 = ADVANCED_FACE('',(#73),#67,.T.);";
const SECOND_HALF_ON_THE_FIRST_S_SURFACE: &str = "#74 = ADVANCED_FACE('',(#73),#55,.T.);";

/// A shaft of radius 10 standing from 0 to 30 about Z.
fn the_shaft_split_in_halves() -> Expected {
    Expected {
        faces: 4,
        volume: PI * 10.0 * 10.0 * 30.0,
        area: 2.0 * PI * 10.0 * 10.0 + TAU * 10.0 * 30.0,
        low: DVec3::new(-10.0, -10.0, 0.0),
        high: DVec3::new(10.0, 10.0, 30.0),
    }
}

#[test]
fn a_shaft_whose_wall_is_split_in_halves_along_b_spline_edges_reads_exact() {
    assert!(
        SHAFT_SPLIT_IN_HALVES.contains(SECOND_HALF_ON_ITS_OWN_SURFACE),
        "the shaft split in halves no longer sets its second half on #67"
    );
    let on_one_surface = SHAFT_SPLIT_IN_HALVES.replace(
        SECOND_HALF_ON_ITS_OWN_SURFACE,
        SECOND_HALF_ON_THE_FIRST_S_SURFACE,
    );

    opens_exact(
        SHAFT_SPLIT_IN_HALVES,
        "the shaft split in halves on two equal surfaces",
        the_shaft_split_in_halves(),
    );
    opens_exact(
        &on_one_surface,
        "the shaft split in halves on one surface",
        the_shaft_split_in_halves(),
    );
}

/// `text`, `instances` added at the end of its data section.
fn with_instances_added(text: &str, instances: &[String]) -> String {
    let end = text.rfind("ENDSEC;").expect("the data section closes");
    format!("{}{}\n{}", &text[..end], instances.join("\n"), &text[end..])
}

/// The shaft split in halves, a third face listed in its shell on the first
/// half's surface and its very loop: each edge of that loop, its two
/// B-spline rulings among them, used by three faces.
#[test]
fn a_b_spline_edge_used_by_more_than_two_faces_is_declined_by_name() {
    let shell = "#95 = CLOSED_SHELL('',(#62,#74,#84,#94));";
    assert!(
        SHAFT_SPLIT_IN_HALVES.contains(shell)
            && SHAFT_SPLIT_IN_HALVES.contains("#62 = ADVANCED_FACE('',(#61),#55,.T.);"),
        "the shaft split in halves no longer lists its faces in #95, the first #62"
    );
    let text = with_instances_added(
        &SHAFT_SPLIT_IN_HALVES.replace(shell, "#95 = CLOSED_SHELL('',(#62,#74,#84,#94,#200));"),
        &["#200 = ADVANCED_FACE('',(#61),#55,.T.);".to_owned()],
    );
    let splines: Vec<usize> = (text.lines())
        .filter(|line| line.contains("= B_SPLINE_CURVE_WITH_KNOTS("))
        .map(|line| {
            line.trim_start_matches('#')
                .split_once(" =")
                .and_then(|(number, _)| number.parse().ok())
                .expect("an instance number")
        })
        .collect();

    let unread = step::read(&text, 1.0).expect_err("an edge of three faces is read");

    assert!(
        matches!(
            &unread,
            Unread::Unheld { entity, keyword }
                if keyword == "B_SPLINE_CURVE_WITH_KNOTS" && splines.contains(entity)
        ),
        "an edge of three faces is declined as {unread:?}, not by one of its B-splines {splines:?}"
    );
}

/// The box with a cubic void, its top — face `#88`, on the plane `#107` —
/// named 'Dome' and set on a rational B-spline surface written the way
/// OpenCascade writes one: a complex instance of seven records in
/// alphabetical order, of degree two each way over the top's square, its
/// edges the square's own and its middle raised 10 and weighed 2. What it
/// holds over the 40 cube less the void's 10 cube, and its area, are integrals
/// worked out apart, by Gauss's rule at 24 places each way.
#[test]
fn a_cube_whose_top_is_a_rational_dome_opens_exact() {
    let (face, plane) = (
        "#88 = ADVANCED_FACE('',(#89),#107,.T.);",
        "#107 = PLANE('',#108);",
    );
    assert!(
        BOX_WITH_A_CUBIC_VOID.contains(face) && BOX_WITH_A_CUBIC_VOID.contains(plane),
        "the box with a cubic void no longer sets its top, #88, on the plane #107"
    );
    let poles: Vec<String> = [0.0, 20.0, 40.0]
        .iter()
        .flat_map(|&x| [0.0, 20.0, 40.0].map(|y| (x, y)))
        .enumerate()
        .map(|(rank, (x, y))| {
            let z = if x == 20.0 && y == 20.0 { 50.0 } else { 40.0 };
            format!(
                "#{} = CARTESIAN_POINT('',({x:?},{y:?},{z:?}));",
                1001 + rank
            )
        })
        .collect();
    let dome = "#107 = ( BOUNDED_SURFACE() B_SPLINE_SURFACE(2,2,((#1001,#1002,#1003),\n  \
        (#1004,#1005,#1006),(#1007,#1008,#1009)),.UNSPECIFIED.,.F.,.F.,.F.)\n  \
        B_SPLINE_SURFACE_WITH_KNOTS((3,3),(3,3),(0.,1.),(0.,1.),.UNSPECIFIED.)\n  \
        GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE(((1.,1.,1.),\n  \
        (1.,2.,1.),(1.,1.,1.))) REPRESENTATION_ITEM('') SURFACE() );";
    let text = with_instances_added(
        &BOX_WITH_A_CUBIC_VOID
            .replace(face, "#88 = ADVANCED_FACE('Dome',(#89),#107,.T.);")
            .replace(plane, dome),
        &poles,
    );

    let read = read_solid(&text, 1.0)
        .unwrap_or_else(|unread| panic!("the cube under its dome is not read: {unread:?}"));

    let (volume, dome) = (65_686.108_472_885, 1_640.520_470_744_667);
    assert!(read.is_exact(), "the cube under its dome is on the flats");
    assert_eq!(faces(&read), 12, "the cube's six faces and its void's six");
    assert!(
        (read.volume() - volume).abs() <= 1e-9 * volume,
        "the cube under its dome encloses {} mm³, not {volume}",
        read.volume()
    );
    assert!(
        (0..read.faces_end())
            .filter_map(|face| read.area_of(face))
            .any(|area| (area - dome).abs() <= 1e-9 * dome),
        "no face of the cube measures the dome's {dome} mm²"
    );
    let (low, high) = read.bounds().expect("the cube holds matter");
    assert!(
        low.length() <= 1e-6 && high.distance(DVec3::new(40.0, 40.0, 44.0)) <= 1e-6,
        "the cube under its dome spans {low} to {high}"
    );
}

/// A circle's arc written the way OpenCascade writes it as a rational
/// B-spline: of degree two, in `quarters` quarter turns about `centre` from
/// `centre + radius * first` towards `second`, the poles on the circle
/// weighed 1 and those at the corners between them √2/2. Handed back as the
/// curve's instance `#number`, and its poles' instances numbered from
/// `#poles` on.
fn rational_arc(
    (number, poles): (usize, usize),
    centre: DVec3,
    (first, second): (DVec3, DVec3),
    radius: f64,
    quarters: usize,
) -> (String, Vec<String>) {
    let ways = [first, second, -first, -second];
    let points: Vec<DVec3> = (0..=2 * quarters)
        .map(|rank| {
            let (quarter, corner) = (rank / 2, rank % 2 == 1);
            let way = if corner {
                ways[quarter % 4] + ways[(quarter + 1) % 4]
            } else {
                ways[quarter % 4]
            };
            centre + way * radius
        })
        .collect();
    let numbered: Vec<String> = (0..points.len())
        .map(|rank| format!("#{}", poles + rank))
        .collect();
    let weights: Vec<&str> = (0..points.len())
        .map(|rank| {
            if rank % 2 == 1 {
                "0.707106781187"
            } else {
                "1."
            }
        })
        .collect();
    let multiplicities: Vec<&str> = (0..=quarters)
        .map(|rank| {
            if rank == 0 || rank == quarters {
                "3"
            } else {
                "2"
            }
        })
        .collect();
    let knots: Vec<String> = (0..=quarters)
        .map(|rank| format!("{:?}", FRAC_PI_2 * rank as f64))
        .collect();
    let closed = if quarters == 4 { ".T." } else { ".F." };
    let curve = format!(
        "#{number} = ( BOUNDED_CURVE() B_SPLINE_CURVE(2,({}),.UNSPECIFIED.,{closed},.F.) \
         B_SPLINE_CURVE_WITH_KNOTS(({}),({}),.UNSPECIFIED.) CURVE() \
         GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE(({})) \
         REPRESENTATION_ITEM('') );",
        numbered.join(","),
        multiplicities.join(","),
        knots.join(","),
        weights.join(",")
    );
    let points = (points.iter().zip(&numbered))
        .map(|(point, number)| {
            format!(
                "{number} = CARTESIAN_POINT('',({:?},{:?},{:?}));",
                point.x, point.y, point.z
            )
        })
        .collect();
    (curve, points)
}

/// FreeCAD's ring, both its seams — the parallel `#24`, round the axis, and
/// the meridian `#31`, round the tube — written as rational B-spline
/// circles: each an edge of the torus's one face with itself.
#[test]
fn a_ring_whose_seams_are_written_as_rational_b_spline_circles_reads_exact() {
    let (parallel, meridian) = ("#24 = CIRCLE('',#25,25.);", "#31 = CIRCLE('',#32,5.);");
    assert!(
        RING.contains(parallel) && RING.contains(meridian),
        "FreeCAD's ring no longer writes its seams as the circles #24 and #31"
    );
    let (round_the_axis, round_the_axis_poles) =
        rational_arc((24, 1001), DVec3::ZERO, (DVec3::X, DVec3::Y), 25.0, 4);
    let (round_the_tube, round_the_tube_poles) = rational_arc(
        (31, 1011),
        DVec3::new(20.0, 0.0, 0.0),
        (DVec3::X, DVec3::Z),
        5.0,
        4,
    );
    let text = with_instances_added(
        &RING
            .replace(parallel, &round_the_axis)
            .replace(meridian, &round_the_tube),
        &[round_the_axis_poles, round_the_tube_poles].concat(),
    );

    opens_exact(
        &text,
        "the ring whose seams are written as rational B-spline circles",
        the_ring(),
    );
}

/// FreeCAD's turned dome, the seam of its half ball — the quarter of a
/// meridian `#67` from the rim to the pole — written as a rational B-spline
/// arc.
#[test]
fn a_turned_dome_whose_meridian_seam_is_written_as_a_rational_b_spline_reads_exact() {
    let dome = include_str!("fixtures/a_turned_dome_exported_by_freecad.step");
    let meridian = "#67 = CIRCLE('',#68,15.);";
    assert!(
        dome.contains(meridian),
        "FreeCAD's turned dome no longer writes its half ball's seam as the circle #67"
    );
    let (arc, poles) = rational_arc(
        (67, 1001),
        DVec3::new(0.0, 0.0, 20.0),
        (DVec3::X, DVec3::Z),
        15.0,
        1,
    );
    let text = with_instances_added(&dome.replace(meridian, &arc), &poles);

    opens_exact(
        &text,
        "the turned dome whose meridian seam is written as a rational B-spline",
        the_turned_dome(),
    );
}

#[test]
fn a_turned_part_written_with_surfaces_of_revolution_reads_exact() {
    let parts = [
        (
            include_str!(
                "fixtures/a_turned_shaft_with_a_rounded_shoulder_written_with_surfaces_of_revolution.step"
            ),
            "the turned shaft with a rounded shoulder, its cylinders and its torus turned lines and a circle",
            the_turned_shaft_with_a_rounded_shoulder(),
        ),
        (
            include_str!(
                "fixtures/a_turned_shaft_with_a_cone_written_with_surfaces_of_revolution.step"
            ),
            "the turned shaft with a cone, its cylinders and its cone turned lines",
            the_turned_shaft_with_a_cone(),
        ),
        (
            include_str!("fixtures/a_turned_dome_written_with_surfaces_of_revolution.step"),
            "the turned dome, its cylinder a turned line and its half ball a turned circle",
            the_turned_dome(),
        ),
    ];

    for (text, part, expected) in parts {
        opens_exact(text, part, expected);
    }
}

#[test]
fn a_box_with_a_hole_written_with_surfaces_of_linear_extrusion_reads_exact() {
    opens_exact(
        include_str!("fixtures/a_box_with_a_hole_written_with_surfaces_of_linear_extrusion.step"),
        "the box with a hole, its planes raised lines and its hole a raised circle",
        the_block_bored_by_freecad(),
    );
}

const SHOULDER_OF_REVOLUTION: &str = include_str!(
    "fixtures/a_turned_shaft_with_a_rounded_shoulder_written_with_surfaces_of_revolution.step"
);

/// The turned shaft with a rounded shoulder written with surfaces of
/// revolution, the circle its shoulder `#83` turns, `#84`, rewritten as a
/// cubic B-spline from the same end to the same end: a curve no conic holds,
/// turned into a surface no analytic kind holds.
#[test]
fn a_surface_of_revolution_of_a_b_spline_curve_is_declined_by_name() {
    let (shoulder, circle) = (
        "#83 = SURFACE_OF_REVOLUTION('',#84,#89);",
        "#84 = CIRCLE('',#85,6.);",
    );
    let face = (SHOULDER_OF_REVOLUTION.lines())
        .find(|line| line.contains("ADVANCED_FACE(") && line.contains(",#83,"))
        .and_then(|line| line.trim_start_matches('#').split_once(" ="))
        .and_then(|(number, _)| number.parse::<usize>().ok());
    assert!(
        SHOULDER_OF_REVOLUTION.contains(shoulder) && SHOULDER_OF_REVOLUTION.contains(circle),
        "the shoulder no longer turns the circle #84 into the surface #83"
    );
    let face = face.expect("a face of the shaft lies on the shoulder #83");
    let spline = "#84 = B_SPLINE_CURVE_WITH_KNOTS('',3,(#1001,#1002,#1003,#1004),\
                  .UNSPECIFIED.,.F.,.F.,(4,4),(0.,1.),.UNSPECIFIED.);";
    let poles = [(20.0, 10.0), (20.0, 13.0), (17.0, 16.0), (14.0, 16.0)]
        .iter()
        .enumerate()
        .map(|(rank, (x, z))| format!("#{} = CARTESIAN_POINT('',({x:?},0.,{z:?}));", 1001 + rank))
        .collect::<Vec<_>>();
    let text = with_instances_added(&SHOULDER_OF_REVOLUTION.replace(circle, spline), &poles);

    let unread = step::read(&text, 1.0).err();

    assert_eq!(
        unread,
        Some(Unread::UnheldSurface {
            face,
            name: String::new(),
            keyword: "SURFACE_OF_REVOLUTION".to_owned(),
        }),
        "the shaft is not declined at its shoulder, #{face}, turned from a B-spline"
    );
}

/// The numbers of the instances a line of a file names, in order, the
/// instance's own first.
fn instances_named(line: &str) -> Vec<usize> {
    line.split('#')
        .skip(1)
        .filter_map(|after| {
            let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().ok()
        })
        .collect()
}

/// An ellipse of semi-axes 15 and 8 raised 10, as `a_part_read_from_step.rs`
/// has Larissa write it: its wall a `SURFACE_OF_LINEAR_EXTRUSION` of the
/// ellipse.
fn elliptic_post() -> Body {
    on_a_part(raised(
        Contour {
            corners: vec![DVec2::new(15.0, 0.0)],
            runs: vec![Run::Oval {
                center: DVec2::ZERO,
                first: DVec2::new(15.0, 0.0),
                second: 8.0,
                turn: TAU,
            }],
        },
        GROUND,
        10.0,
    ))
}

/// The elliptic post Larissa writes, the ellipse its wall raises along Z
/// rewritten as a circle of radius 15 tilted about X until it stands over
/// that ellipse: its plane leaning by the angle whose cosine is 8/15.
#[test]
fn a_circle_raised_at_a_slant_reads_as_the_elliptic_wall_it_sweeps() {
    let (text, expected) = the_elliptic_post_raising_a_tilted_circle();

    opens_exact(
        &text,
        "the elliptic post whose wall raises a tilted circle",
        expected,
    );
}

/// The elliptic post whose wall raises a tilted circle, the circle started
/// an eighth of a turn back round its own plane, the wall raising a whole
/// turn of it trimmed from -π/2 - 5·10⁻⁴ to 3π/2 - 5·10⁻⁴: the stretch's
/// middle, where the wall's facing is read, stands a hair short of a quarter
/// turn round. The wall is the same, and faces out the same, wherever round
/// its circle its facing is read. FreeCAD reads it to the post.
#[test]
fn a_tilted_circle_raised_faces_out_wherever_round_it_its_stretch_s_middle_stands() {
    let (text, expected) = the_elliptic_post_raising_a_tilted_circle();
    let line_holding = |piece: &str| {
        (text.lines())
            .find(|line| line.contains(piece))
            .unwrap_or_else(|| panic!("the elliptic post's file holds no {piece}"))
            .to_owned()
    };
    let wall = line_holding("=SURFACE_OF_LINEAR_EXTRUSION(");
    let circle = instances_named(&wall)[1];
    let placement = instances_named(&line_holding(&format!("#{circle}=CIRCLE(")))[1];
    let placement = line_holding(&format!("#{placement}=AXIS2_PLACEMENT_3D("));
    let reference = instances_named(&placement)[3];
    let (cosine, eighth) = (8.0f64 / 15.0, -PI / 4.0);
    let sine = (1.0 - cosine * cosine).sqrt();
    let started = DVec3::new(eighth.cos(), eighth.sin() * cosine, eighth.sin() * sine);
    let from = -FRAC_PI_2 - 5e-4;
    let text = with_instances_added(
        &text
            .replace(
                &wall,
                &wall.replace(&format!("('',#{circle},"), "('',#9102,"),
            )
            .replace(
                &placement,
                &placement.replace(&format!(",#{reference});"), ",#9101);"),
            ),
        &[
            format!(
                "#9101=DIRECTION('',({:?},{:?},{:?}));",
                started.x, started.y, started.z
            ),
            format!(
                "#9102=TRIMMED_CURVE('',#{circle},(PARAMETER_VALUE({from:?})),\
                 (PARAMETER_VALUE({:?})),.T.,.PARAMETER.);",
                from + TAU
            ),
        ],
    );

    opens_exact(
        &text,
        "the elliptic post whose wall raises a whole turn of its tilted circle, read a hair short \
         of a quarter turn round",
        expected,
    );
}

/// The elliptic post Larissa writes, the ellipse its wall raises along Z
/// rewritten as a circle of radius 15 tilted about X until it stands over
/// that ellipse, and what it reads to.
fn the_elliptic_post_raising_a_tilted_circle() -> (String, Expected) {
    let post = elliptic_post();
    let text = step::of(&post, 1.0).expect("the elliptic post is written");
    let line_of = |number: usize| {
        let opening = format!("#{number}=");
        (text.lines())
            .find(|line| line.starts_with(&opening))
            .unwrap_or_else(|| panic!("the elliptic post's file holds no #{number}"))
            .to_owned()
    };
    let wall = (text.lines())
        .find(|line| line.contains("=SURFACE_OF_LINEAR_EXTRUSION("))
        .expect("the elliptic post's wall is raised");
    let ellipse = line_of(instances_named(wall)[1]);
    assert!(
        ellipse.contains("=ELLIPSE(") && ellipse.ends_with(",15.0,8.0);"),
        "the elliptic post's wall raises no ellipse of 15 by 8: {ellipse}"
    );
    let placement = line_of(instances_named(&ellipse)[1]);
    let axis = line_of(instances_named(&placement)[2]);
    assert!(
        axis.ends_with("=DIRECTION('',(0.0,0.0,1.0));"),
        "the elliptic post's ellipse is not square to Z: {axis}"
    );
    let cosine = 8.0f64 / 15.0;
    let sine = (1.0 - cosine * cosine).sqrt();
    let tilted = format!(
        "#{}=DIRECTION('',(0.0,{:?},{cosine:?}));",
        instances_named(&axis)[0],
        -sine
    );
    let circle = format!(
        "#{}=CIRCLE('',#{},15.0);",
        instances_named(&ellipse)[0],
        instances_named(&ellipse)[1]
    );
    let text = text.replace(&axis, &tilted).replace(&ellipse, &circle);
    let (low, high) = post.bounds().expect("the post holds matter");

    (
        text,
        Expected {
            faces: 3,
            volume: PI * 15.0 * 8.0 * 10.0,
            area: area(&post),
            low,
            high,
        },
    )
}

/// The turned shaft with a rounded shoulder written with surfaces of
/// revolution, the line its first wall `#54` turns, `#55`, leant across the
/// axis without meeting it: what it sweeps is a hyperboloid, which no
/// analytic kind of the kernel holds.
#[test]
fn a_skew_line_turned_about_an_axis_is_declined_by_name() {
    let (wall, line, way) = (
        "#54 = SURFACE_OF_REVOLUTION('',#55,#59);",
        "#55 = LINE('',#56,#57);",
        "#58 = DIRECTION('',(0.,0.,1.));",
    );
    assert!(
        SHOULDER_OF_REVOLUTION.contains(wall)
            && SHOULDER_OF_REVOLUTION.contains(line)
            && SHOULDER_OF_REVOLUTION.contains("#57 = VECTOR('',#58,1.);")
            && SHOULDER_OF_REVOLUTION.contains(way)
            && SHOULDER_OF_REVOLUTION.contains("#34 = ADVANCED_FACE('',(#35),#54,.T.);"),
        "the shoulder's first wall, #34, no longer turns the line #55 along #58"
    );
    let text = SHOULDER_OF_REVOLUTION.replace(way, "#58 = DIRECTION('',(0.,0.6,0.8));");

    let unread = step::read(&text, 1.0).err();

    assert_eq!(
        unread,
        Some(Unread::UnheldSurface {
            face: 34,
            name: String::new(),
            keyword: "SURFACE_OF_REVOLUTION".to_owned(),
        }),
        "the shaft is not declined at its first wall, #34, turned from a skew line"
    );
}

#[test]
fn a_box_with_a_hole_written_with_surfaces_of_linear_extrusion_in_inches_reads_at_its_true_size() {
    opens_exact(
        include_str!(
            "fixtures/a_box_with_a_hole_written_with_surfaces_of_linear_extrusion_in_inches.step"
        ),
        "the box with a hole written with surfaces of linear extrusion in inches",
        the_block_bored_by_freecad(),
    );
}

#[test]
fn a_box_with_a_hole_whose_edges_are_trimmed_curves_and_polylines_reads_exact() {
    opens_exact(
        include_str!(
            "fixtures/a_box_with_a_hole_whose_edges_are_trimmed_curves_and_polylines.step"
        ),
        "the box with a hole whose edges are trimmed curves and polylines",
        the_block_bored_by_freecad(),
    );
}

#[test]
fn a_box_with_a_hole_whose_faces_are_offsets_of_analytic_surfaces_reads_exact() {
    opens_exact(
        include_str!(
            "fixtures/a_box_with_a_hole_whose_faces_are_offsets_of_analytic_surfaces.step"
        ),
        "the box with a hole whose faces are offsets of analytic surfaces",
        the_block_bored_by_freecad(),
    );
    opens_exact(
        include_str!(
            "fixtures/a_box_with_a_hole_whose_faces_are_offsets_of_analytic_surfaces_in_inches.step"
        ),
        "the box with a hole whose faces are offsets of analytic surfaces, in inches",
        the_block_bored_by_freecad(),
    );
}

#[test]
fn a_turned_dome_whose_faces_are_offsets_of_analytic_surfaces_reads_exact() {
    opens_exact(
        include_str!("fixtures/a_turned_dome_whose_faces_are_offsets_of_analytic_surfaces.step"),
        "the turned dome whose faces are offsets of analytic surfaces",
        the_turned_dome(),
    );
}

/// The box with a hole whose faces are offsets, its top offset from a
/// B-spline surface bulging over it rather than from a plane: a surface no
/// analytic kind holds, offset into another.
#[test]
fn an_offset_of_a_b_spline_surface_is_declined_by_name() {
    let text = include_str!(
        "fixtures/a_box_with_a_hole_whose_top_is_an_offset_of_a_b_spline_surface.step"
    );
    let instance = |keyword: &str, naming: Option<usize>| {
        (text.lines())
            .find(|line| {
                line.contains(&format!(" = {keyword}("))
                    && naming.is_none_or(|named| instances_named(line)[1..].contains(&named))
            })
            .map(|line| instances_named(line)[0])
            .unwrap_or_else(|| panic!("the box holds no {keyword} naming {naming:?}"))
    };
    let spline = instance("B_SPLINE_SURFACE_WITH_KNOTS", None);
    let offset = instance("OFFSET_SURFACE", Some(spline));
    let top = instance("ADVANCED_FACE", Some(offset));

    let unread = step::read(text, 1.0).err();

    assert_eq!(
        unread,
        Some(Unread::UnheldSurface {
            face: top,
            name: String::new(),
            keyword: "OFFSET_SURFACE".to_owned(),
        }),
        "the box is not declined at its top, #{top}, offset from the B-spline surface #{spline}"
    );
}

const TRIMMED_BOX: &str =
    include_str!("fixtures/a_box_with_a_hole_whose_edges_are_trimmed_curves_and_polylines.step");

/// `text`, each of `rewrites` made in it, each found there first.
fn rewritten(text: &str, rewrites: &[(&str, &str)]) -> String {
    rewrites.iter().fold(text.to_owned(), |text, (from, to)| {
        assert!(text.contains(from), "the file holds no {from}");
        text.replace(from, to)
    })
}

/// The box whose edges are trimmed curves, the end trim of its edge `#21`,
/// the point `#31`, moved a millimetre along the edge, and that of its edge
/// `#34`, the parameter 30 of the line it trims, moved to 31.
#[test]
fn a_trim_standing_a_millimetre_off_its_vertex_is_declined_by_its_edge() {
    let moved = [
        (
            21,
            rewritten(
                TRIMMED_BOX,
                &[(
                    "#31 = CARTESIAN_POINT('',(0.,0.,20.));",
                    "#31 = CARTESIAN_POINT('',(0.,0.,21.));",
                )],
            ),
        ),
        (
            34,
            rewritten(
                TRIMMED_BOX,
                &[(
                    "#37 = TRIMMED_CURVE('',#38,(PARAMETER_VALUE(0.)),(PARAMETER_VALUE(30.)),",
                    "#37 = TRIMMED_CURVE('',#38,(PARAMETER_VALUE(0.)),(PARAMETER_VALUE(31.)),",
                )],
            ),
        ),
    ];
    assert!(
        TRIMMED_BOX.contains("#21 = EDGE_CURVE('',#22,#24,#26,.T.);")
            && TRIMMED_BOX.contains("#26 = TRIMMED_CURVE('',#27,(#30),(#31),.T.,.CARTESIAN.);")
            && TRIMMED_BOX.contains("#34 = EDGE_CURVE('',#22,#35,#37,.T.);"),
        "the trimmed box no longer trims its edges #21 and #34 at #31 and at 30"
    );

    for (edge, text) in moved {
        let unread = step::read(&text, 1.0).err();

        assert_eq!(
            unread,
            Some(Unread::TrimOffItsVertex { edge }),
            "the box whose edge #{edge} is trimmed a millimetre off its vertex is not declined \
             by that edge"
        );
    }
}

/// The box whose edges are trimmed curves, its polyline `#74` bent at a third
/// point off the line between its two: several lines, which no one edge runs
/// along.
#[test]
fn a_polyline_bent_at_a_third_point_is_declined_by_name() {
    let text = with_instances_added(
        &rewritten(
            TRIMMED_BOX,
            &[(
                "#74 = POLYLINE('',(#75,#76));",
                "#74 = POLYLINE('',(#75,#1001,#76));",
            )],
        ),
        &["#1001 = CARTESIAN_POINT('',(20.,-5.,0.));".to_owned()],
    );

    let unread = step::read(&text, 1.0).err();

    assert_eq!(
        unread,
        Some(Unread::Unheld {
            entity: 74,
            keyword: "POLYLINE".to_owned(),
        }),
        "the box whose edge is a bent polyline is not declined by the polyline #74"
    );
}

/// `text`, its surface `#surface` rewritten as an offset by `distance` from
/// `basis`, an instance of its own numbered 1001.
fn offset_from(text: &str, surface: &str, distance: &str, basis: &str) -> String {
    let number = surface.split(" =").next().expect("an instance");
    with_instances_added(
        &rewritten(
            text,
            &[(
                surface,
                &format!("{number} = OFFSET_SURFACE('',#1001,{distance},.F.);"),
            )],
        ),
        &[format!("#1001 = {basis}")],
    )
}

const SHAFT_WITH_A_CONE: &str =
    include_str!("fixtures/a_turned_shaft_with_a_cone_exported_by_freecad.step");

/// FreeCAD's turned shaft with a cone, its cone `#79` an offset by 2 from the
/// cone of the same axis and slope whose radius at the same place is
/// 2 / cos 45° less; and FreeCAD's ring, its torus `#38` an offset by 2 from
/// the torus of minor radius 3.
#[test]
fn a_cone_and_a_torus_offset_into_their_own_kind_read_exact() {
    let lean = "0.785398163397";
    let narrower = 20.0 - 2.0 / lean.parse::<f64>().expect("the cone's slope").cos();
    let cone = offset_from(
        SHAFT_WITH_A_CONE,
        &format!("#79 = CONICAL_SURFACE('',#80,20.,{lean});"),
        "2.",
        &format!("CONICAL_SURFACE('',#80,{narrower:?},{lean});"),
    );
    let ring = offset_from(
        RING,
        "#38 = TOROIDAL_SURFACE('',#39,20.,5.);",
        "2.",
        "TOROIDAL_SURFACE('',#39,20.,3.);",
    );

    opens_exact(
        &cone,
        "the turned shaft whose cone is an offset of another",
        the_turned_shaft_with_a_cone(),
    );
    opens_exact(
        &ring,
        "the ring whose torus is an offset of another",
        the_ring(),
    );
}

/// FreeCAD's ring, its torus `#38` an offset by -5 from a torus of minor
/// radius 5: a tube of no width.
#[test]
fn an_offset_to_no_radius_is_declined_by_name() {
    let text = offset_from(
        RING,
        "#38 = TOROIDAL_SURFACE('',#39,20.,5.);",
        "-5.",
        "TOROIDAL_SURFACE('',#39,20.,5.);",
    );

    let unread = step::read(&text, 1.0).err();

    assert_eq!(
        unread,
        Some(Unread::UnheldSurface {
            face: 17,
            name: String::new(),
            keyword: "OFFSET_SURFACE".to_owned(),
        }),
        "the ring offset to a tube of no width is not declined at its face #17"
    );
}

/// The plane angle unit of the box whose edges are trimmed curves, `#233`, a
/// radian, written instead as OpenCascade writes a degree.
const IN_DEGREES: (&str, &str) = (
    "#233 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );",
    "#233 = ( CONVERSION_BASED_UNIT('DEGREE',#1001) NAMED_UNIT(#1003) PLANE_ANGLE_UNIT() );",
);

/// The degree `IN_DEGREES` names, as OpenCascade writes it.
fn the_degree() -> Vec<String> {
    vec![
        "#1001 = PLANE_ANGLE_MEASURE_WITH_UNIT(PLANE_ANGLE_MEASURE(0.0174532925199433),#1002);"
            .to_owned(),
        "#1002 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );".to_owned(),
        "#1003 = DIMENSIONAL_EXPONENTS(0.,0.,0.,0.,0.,0.,0.);".to_owned(),
    ]
}

/// A whole turn round the hole's rims, `#132` and `#188`, trimmed at 2π.
const A_TURN_IN_RADIANS: &str = "PARAMETER_VALUE(6.28318530718)";

/// The box whose edges are trimmed curves, its unit of plane angle the degree
/// and its rims trimmed at 360 rather than 2π: the whole turn they were.
#[test]
fn a_circle_trimmed_at_parameters_written_in_degrees_reads_to_the_same_body_as_in_radians() {
    assert_eq!(
        TRIMMED_BOX.matches(A_TURN_IN_RADIANS).count(),
        2,
        "the trimmed box no longer trims both its rims at 2π"
    );
    let in_degrees = with_instances_added(
        &rewritten(
            TRIMMED_BOX,
            &[IN_DEGREES, (A_TURN_IN_RADIANS, "PARAMETER_VALUE(360.)")],
        ),
        &the_degree(),
    );

    opens_exact(
        TRIMMED_BOX,
        "the box whose rims are trimmed in radians",
        the_block_bored_by_freecad(),
    );
    opens_exact(
        &in_degrees,
        "the box whose rims are trimmed in degrees",
        the_block_bored_by_freecad(),
    );
}

/// The box whose edges are trimmed curves, its rims trimmed at 360 while its
/// unit of plane angle stays the radian: 360 radians round, a point off the
/// rims' vertices.
#[test]
fn a_circle_trimmed_in_degrees_under_a_unit_of_radians_is_declined_by_its_edge() {
    let text = rewritten(TRIMMED_BOX, &[(A_TURN_IN_RADIANS, "PARAMETER_VALUE(360.)")]);
    let rims: Vec<usize> = ["#132", "#188"]
        .iter()
        .map(|trimmed| {
            (TRIMMED_BOX.lines())
                .find(|line| line.contains("EDGE_CURVE(") && line.contains(&format!(",{trimmed},")))
                .map(|line| instances_named(line)[0])
                .unwrap_or_else(|| panic!("no edge of the trimmed box runs along {trimmed}"))
        })
        .collect();

    let unread = step::read(&text, 1.0).err();

    assert!(
        matches!(unread, Some(Unread::TrimOffItsVertex { edge }) if rims.contains(&edge)),
        "the box whose rims are trimmed at 360 radians is declined as {unread:?}, not by one of \
         its rims {rims:?}"
    );
}

/// The vertex of `text`, a file Larissa wrote, standing nearest `near`.
fn vertex_nearest(text: &str, near: DVec3) -> DVec3 {
    let points: std::collections::BTreeMap<usize, DVec3> = (text.lines())
        .filter(|line| line.contains("=CARTESIAN_POINT("))
        .map(|line| {
            let inside = line
                .split_once(",(")
                .map(|(_, inside)| inside.trim_end_matches(");").trim_end_matches(')'))
                .expect("a point's coordinates");
            let coordinates: Vec<f64> = inside
                .split(',')
                .map(|value| value.parse().expect("a coordinate"))
                .collect();
            (
                instances_named(line)[0],
                DVec3::new(coordinates[0], coordinates[1], coordinates[2]),
            )
        })
        .collect();
    (text.lines())
        .filter(|line| line.contains("=VERTEX_POINT("))
        .map(|line| points[&instances_named(line)[1]])
        .min_by(|one, other| one.distance(near).total_cmp(&other.distance(near)))
        .expect("the file holds a vertex")
}

/// FreeCAD's box with rounded upright edges, the vertex `#129` where the round
/// of its front left edge meets its floor — on the circle of radius 4 about
/// `(4, 4, 0)`, and on two lines — moved half the uncertainty the file
/// declares, 10⁻⁷ mm, away from that circle's centre: off the circle and both
/// lines, within what the file says two points are one under. Read, it is
/// laid back on the circle: written back out, it stands on it to the last
/// digits, where the file put it 5·10⁻⁸ off.
#[test]
fn a_vertex_within_the_declared_uncertainty_of_a_circle_is_laid_back_onto_it() {
    assert!(
        [
            "#128 = EDGE_CURVE('',#32,#129,#131,.T.);",
            "#129 = VERTEX_POINT('',#130);",
            "#131 = CIRCLE('',#132,4.);",
            "#133 = CARTESIAN_POINT('',(4.,4.,0.));",
            "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-07)",
        ]
        .iter()
        .all(|line| BOX_WITH_ROUNDED_UPRIGHT_EDGES.contains(line)),
        "the rounded box no longer ends its round #128 at #129, on a circle of radius 4 about \
         (4, 4, 0), in a file declaring an uncertainty of 10⁻⁷"
    );
    let text = rewritten(
        BOX_WITH_ROUNDED_UPRIGHT_EDGES,
        &[(
            "#130 = CARTESIAN_POINT('',(4.,-8.881784197001E-16,0.));",
            "#130 = CARTESIAN_POINT('',(4.,-5.E-08,0.));",
        )],
    );
    let read = opens_exact(
        &text,
        "the box with rounded upright edges, a vertex off its round",
        the_box_with_rounded_upright_edges(),
    );

    let written = step::of(&read, 1.0).expect("the box read is written");
    let vertex = vertex_nearest(&written, DVec3::new(4.0, 0.0, 0.0));

    let centre = DVec3::new(4.0, 4.0, 0.0);
    let off = (vertex - centre).truncate().length() - 4.0;
    let off = off.hypot(vertex.z);
    assert!(
        off <= 1e-12,
        "the vertex the file moved off its round stands at {vertex}, {off:e} off the circle"
    );
}

const SHAFT_DRILLED_FROM_THE_SIDE: &str =
    include_str!("fixtures/a_shaft_drilled_from_the_side_exported_by_freecad.step");

/// FreeCAD's shaft drilled from the side, the vertex `#40` where the meets of
/// the two walls cross the shaft's seam — on no conic — moved half the
/// declared uncertainty away from the shaft's axis. Read, it is left where
/// the file put it.
#[test]
fn a_vertex_within_the_declared_uncertainty_of_a_meet_is_left_where_the_file_puts_it() {
    let moved_to = DVec3::new(10.0 + 5e-8, -2.449293598295e-15, 16.0);
    assert!(
        [
            "#39 = EDGE_CURVE('',#40,#22,#42,.T.);",
            "#40 = VERTEX_POINT('',#41);",
            "#96 = EDGE_CURVE('',#97,#40,#99,.T.);",
            "#99 = LINE(",
            "#112 = EDGE_CURVE('',#22,#40,#113,.T.);",
            "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(2.E-07)",
        ]
        .iter()
        .all(|line| SHAFT_DRILLED_FROM_THE_SIDE.contains(line)),
        "the drilled shaft's vertex #40 no longer ends its two meets and its seam's line, in a \
         file declaring an uncertainty of 2·10⁻⁷"
    );
    let text = rewritten(
        SHAFT_DRILLED_FROM_THE_SIDE,
        &[(
            "#41 = CARTESIAN_POINT('',(10.,-2.449293598295E-15,16.));",
            "#41 = CARTESIAN_POINT('',(10.00000005,-2.449293598295E-15,16.));",
        )],
    );
    let read = opens_exact(
        &text,
        "the shaft drilled from the side, a vertex off its meets",
        Expected::built(&drilled_shaft(0.0), 4),
    );

    let written = step::of(&read, 1.0).expect("the shaft read is written");
    let vertex = vertex_nearest(&written, DVec3::new(10.0, 0.0, 16.0));

    assert!(
        vertex.distance(moved_to) <= 1e-12,
        "the vertex the file moved off the meets stands at {vertex}, not where the file put it, \
         {moved_to}"
    );
}

/// `text`, each of `rewrites` made in it, and `added` set at the end of its
/// data section.
fn variant(text: &str, rewrites: &[(&str, &str)], added: &[&str]) -> String {
    let added: Vec<String> = added.iter().map(|&instance| instance.to_owned()).collect();
    with_instances_added(&rewritten(text, rewrites), &added)
}

const CONE_OF_REVOLUTION: &str =
    include_str!("fixtures/a_turned_shaft_with_a_cone_written_with_surfaces_of_revolution.step");

/// The cone of the turned shaft written with surfaces of revolution, `#82`,
/// is the line `#83` turned: through `#84`, (20, 0, 10), on the face's nappe,
/// along `#86`. Written through a point of the same line past the apex,
/// (-20, 0, 50); or from the apex, (0, 0, 30), the other way along, its face
/// turned over with it. Either way the line is the one it was, and the face
/// lies on the nappe its edges stand on.
#[test]
fn a_cone_turned_from_a_line_whose_point_stands_past_its_apex_reads_exact() {
    let point = "#84 = CARTESIAN_POINT('',(20.,0.,10.));";
    let past_the_apex = variant(
        CONE_OF_REVOLUTION,
        &[(point, "#84 = CARTESIAN_POINT('',(-20.,0.,50.));")],
        &[],
    );
    let from_the_apex_the_other_way = variant(
        CONE_OF_REVOLUTION,
        &[
            (point, "#84 = CARTESIAN_POINT('',(0.,0.,30.));"),
            (
                "#86 = DIRECTION('',(0.7071067811862,0.,-0.7071067811869));",
                "#86 = DIRECTION('',(-0.7071067811862,0.,0.7071067811869));",
            ),
            (
                "#62 = ADVANCED_FACE('',(#63),#82,.F.);",
                "#62 = ADVANCED_FACE('',(#63),#82,.T.);",
            ),
        ],
        &[],
    );

    opens_exact(
        &past_the_apex,
        "the turned shaft whose cone turns a line through a point past its apex",
        the_turned_shaft_with_a_cone(),
    );
    opens_exact(
        &from_the_apex_the_other_way,
        "the turned shaft whose cone turns a line from its apex away from the face",
        the_turned_shaft_with_a_cone(),
    );
}

const DOME_OF_REVOLUTION: &str =
    include_str!("fixtures/a_turned_dome_written_with_surfaces_of_revolution.step");

/// The half ball of the turned dome is a whole circle about a point of the
/// axis turned: a ball swept twice over, once each way, which ISO 10303-42
/// does not allow. OpenCascade reads it as the half of the circle on the side
/// the axis crossed with the circle's normal points to, which faces out
/// whichever way the two run, and files are written for that reader: written
/// in each of the four ways its axis and its circle can run, and once more,
/// the circle `#77` starting half a turn on, its reference `#81` turned
/// round, the face kept as FreeCAD wrote it reads facing out.
#[test]
fn a_ball_turned_from_a_whole_circle_faces_out_however_its_axis_and_circle_run_and_wherever_the_circle_starts()
 {
    let half_a_turn_on = variant(
        DOME_OF_REVOLUTION,
        &[(
            "#81 = DIRECTION('',(1.,0.,0.));",
            "#81 = DIRECTION('',(-1.,0.,0.));",
        )],
        &[],
    );
    let domes = [
        (
            DOME_OF_REVOLUTION,
            "the turned dome, the axis and the circle of its ball against their own",
        ),
        (
            include_str!(
                "fixtures/a_turned_dome_written_with_surfaces_of_revolution_the_ball_s_axis_and_circle_along_its_own.step"
            ),
            "the turned dome, the axis and the circle of its ball along their own",
        ),
        (
            include_str!(
                "fixtures/a_turned_dome_written_with_surfaces_of_revolution_the_ball_s_circle_against_its_own.step"
            ),
            "the turned dome, the circle of its ball against its own",
        ),
        (
            include_str!(
                "fixtures/a_turned_dome_written_with_surfaces_of_revolution_the_ball_s_axis_against_its_own.step"
            ),
            "the turned dome, the axis of its ball against its own",
        ),
        (
            &half_a_turn_on,
            "the turned dome, the circle of its ball starting half a turn on",
        ),
    ];

    for (text, part) in domes {
        opens_exact(text, part, the_turned_dome());
    }
}

/// The dome's ball turned from its circle `#77`, trimmed to the half on the
/// side of the axis its face is, the one ISO 10303-42 allows, by trims each
/// written its own way.
fn the_dome_s_ball_turned_from(trims: &str, added: &[&str]) -> String {
    let added: Vec<&str> = ["#1001 = CIRCLE('',#78,15.);"]
        .into_iter()
        .chain(added.iter().copied())
        .collect();
    variant(
        DOME_OF_REVOLUTION,
        &[(
            "#77 = CIRCLE('',#78,15.);",
            &format!("#77 = TRIMMED_CURVE('',#1001,{trims});"),
        )],
        &added,
    )
}

/// The poles of the dome's ball, where its half circle starts and ends.
const THE_POLES: [&str; 2] = [
    "#1002 = CARTESIAN_POINT('',(0.,0.,35.));",
    "#1003 = CARTESIAN_POINT('',(0.,0.,5.));",
];

/// The half ball of the turned dome turned from half its circle, the one ISO
/// 10303-42 allows, `#77` trimmed: from -π/2 to π/2 along the circle; from
/// -π/2 to π/2 against it, the other half run the other way, which faces out
/// all the same; by its two poles alone; and from 3π/2 to π/2 along it, a
/// whole turn added to the second. And the cone of the turned shaft turned
/// from a stretch of its line: the line through a point past the apex,
/// (-20, 0, 50), trimmed to the stretch from (12, 0, 18) to (20, 0, 10) its
/// face spans, which is what says the nappe.
#[test]
fn a_ball_turned_from_half_a_circle_and_a_cone_from_a_stretch_of_a_line_read_exact() {
    let halves = [
        (
            the_dome_s_ball_turned_from(
                "(PARAMETER_VALUE(-1.570796326795)),(PARAMETER_VALUE(1.570796326795)),.T.,\
                 .PARAMETER.",
                &[],
            ),
            "the turned dome whose half ball turns half a circle",
        ),
        (
            the_dome_s_ball_turned_from(
                "(PARAMETER_VALUE(-1.570796326795)),(PARAMETER_VALUE(1.570796326795)),.F.,\
                 .PARAMETER.",
                &[],
            ),
            "the turned dome whose half ball turns half a circle run against it",
        ),
        (
            the_dome_s_ball_turned_from("(#1002),(#1003),.T.,.CARTESIAN.", &THE_POLES),
            "the turned dome whose half ball turns half a circle trimmed at its poles",
        ),
        (
            the_dome_s_ball_turned_from(
                "(PARAMETER_VALUE(4.712388980385)),(PARAMETER_VALUE(1.570796326795)),.T.,\
                 .PARAMETER.",
                &[],
            ),
            "the turned dome whose half ball turns half a circle trimmed across its start",
        ),
    ];
    let stretch = format!(
        "#1001 = TRIMMED_CURVE('',#83,(PARAMETER_VALUE({:?})),(PARAMETER_VALUE({:?})),.T.,\
         .PARAMETER.);",
        32.0 * 2f64.sqrt(),
        40.0 * 2f64.sqrt()
    );
    let stretch_of_a_line = variant(
        CONE_OF_REVOLUTION,
        &[
            (
                "#82 = SURFACE_OF_REVOLUTION('',#83,#87);",
                "#82 = SURFACE_OF_REVOLUTION('',#1001,#87);",
            ),
            (
                "#84 = CARTESIAN_POINT('',(20.,0.,10.));",
                "#84 = CARTESIAN_POINT('',(-20.,0.,50.));",
            ),
        ],
        &[&stretch],
    );

    for (text, part) in halves {
        opens_exact(&text, part, the_turned_dome());
    }
    opens_exact(
        &stretch_of_a_line,
        "the turned shaft whose cone turns a stretch of a line",
        the_turned_shaft_with_a_cone(),
    );
}

/// The cone of the turned shaft turned from a stretch of its line `#83` that
/// runs from (20, 0, 10), against the line, across the apex to
/// (-36.6, 0, 66.6): no two of its points stand at one distance from the axis
/// and one height, so ISO 10303-42 allows it, though its middle stands on the
/// other nappe. The stretch running against the line, the cone's face is
/// turned over with it, `#62` written true, as the standard has it and
/// OpenCascade reads it.
#[test]
fn a_cone_turned_from_a_stretch_of_its_line_across_the_apex_reads_exact() {
    let across_the_apex = variant(
        CONE_OF_REVOLUTION,
        &[
            (
                "#82 = SURFACE_OF_REVOLUTION('',#83,#87);",
                "#82 = SURFACE_OF_REVOLUTION('',#1001,#87);",
            ),
            (
                "#62 = ADVANCED_FACE('',(#63),#82,.F.);",
                "#62 = ADVANCED_FACE('',(#63),#82,.T.);",
            ),
        ],
        &[
            "#1001 = TRIMMED_CURVE('',#83,(PARAMETER_VALUE(0.)),(PARAMETER_VALUE(-80.)),.F.,\
           .PARAMETER.);",
        ],
    );

    opens_exact(
        &across_the_apex,
        "the turned shaft whose cone turns a stretch of its line across the apex",
        the_turned_shaft_with_a_cone(),
    );
}

/// The dome's ball turned from half its circle `#77`, each trim written with
/// a point and a parameter that name different places: the poles, in their
/// places, beside π/2 and 3π/2, which name them the other way round; and
/// beside 270 and 450, or 270 and 90, degrees written under the file's unit
/// of radians. The parameters are what would say which half turns, and which
/// way its ball faces: a trim that cannot be trusted is no trim, and the
/// curve it trims is declined as malformed, there being no edge to name.
#[test]
fn a_half_circle_whose_trims_points_and_parameters_disagree_is_declined_as_malformed() {
    let disagreeing = [
        "(#1002,PARAMETER_VALUE(1.570796326795)),(#1003,PARAMETER_VALUE(4.7123889803850005)),\
         .T.,.CARTESIAN.",
        "(#1002,PARAMETER_VALUE(270.)),(#1003,PARAMETER_VALUE(450.)),.T.,.CARTESIAN.",
        "(#1002,PARAMETER_VALUE(270.)),(#1003,PARAMETER_VALUE(90.)),.T.,.CARTESIAN.",
    ];

    for trims in disagreeing {
        let unread = step::read(&the_dome_s_ball_turned_from(trims, &THE_POLES), 1.0).err();

        assert_eq!(
            unread,
            Some(Unread::Malformed { entity: Some(77) }),
            "the dome whose half circle is trimmed at {trims} is not declined as malformed at \
             its curve #77"
        );
    }
}

/// The dome's ball turned from its circle `#77` trimmed from 270 to 450 under
/// the file's unit of radians, by parameters alone: a stretch of 180 radians,
/// more than any turn of a circle, which no point is there to check.
#[test]
fn a_stretch_of_a_circle_spanning_more_than_a_turn_is_declined_as_malformed() {
    let text = the_dome_s_ball_turned_from(
        "(PARAMETER_VALUE(270.)),(PARAMETER_VALUE(450.)),.T.,.PARAMETER.",
        &[],
    );

    let unread = step::read(&text, 1.0).err();

    assert_eq!(
        unread,
        Some(Unread::Malformed { entity: Some(77) }),
        "the dome whose half circle stretches 180 radians is not declined as malformed at its \
         curve #77"
    );
}

/// The box with a hole written with surfaces of linear extrusion, its first
/// side `#52` raised from a stretch of its line `#53` run against the line,
/// from 100 to -100, the face `#17` turned over with it; and its hole's wall
/// `#211` from its circle `#212` trimmed from 0 to 2π.
#[test]
fn a_box_with_a_hole_raised_from_trimmed_curves_reads_exact() {
    let text = variant(
        include_str!("fixtures/a_box_with_a_hole_written_with_surfaces_of_linear_extrusion.step"),
        &[
            (
                "#52 = SURFACE_OF_LINEAR_EXTRUSION('',#53,#57);",
                "#52 = SURFACE_OF_LINEAR_EXTRUSION('',#1001,#57);",
            ),
            (
                "#17 = ADVANCED_FACE('',(#18),#52,.F.);",
                "#17 = ADVANCED_FACE('',(#18),#52,.T.);",
            ),
            (
                "#211 = SURFACE_OF_LINEAR_EXTRUSION('',#212,#217);",
                "#211 = SURFACE_OF_LINEAR_EXTRUSION('',#1002,#217);",
            ),
        ],
        &[
            "#1001 = TRIMMED_CURVE('',#53,(PARAMETER_VALUE(100.)),(PARAMETER_VALUE(-100.)),.F.,\
             .PARAMETER.);",
            "#1002 = TRIMMED_CURVE('',#212,(PARAMETER_VALUE(0.)),(PARAMETER_VALUE(6.28318530718)),\
             .T.,.PARAMETER.);",
        ],
    );

    opens_exact(
        &text,
        "the box with a hole raised from trimmed curves",
        the_block_bored_by_freecad(),
    );
}

/// Every instance of `text` by its number, its lines joined.
fn instances_of(text: &str) -> std::collections::BTreeMap<usize, String> {
    let data = text.split_once("DATA;").map_or(text, |(_, data)| data);
    data.split(';')
        .filter_map(|instance| {
            let instance: String = instance.split_whitespace().collect::<Vec<_>>().join(" ");
            let number = instance
                .strip_prefix('#')?
                .split_once('=')?
                .0
                .trim()
                .parse()
                .ok()?;
            Some((number, instance))
        })
        .collect()
}

/// The edges the loops of the face `#face` run along.
fn edges_of_face(text: &str, face: usize) -> Vec<usize> {
    let instances = instances_of(text);
    let named = |number: usize| instances_named(&instances[&number]);
    let surface_rank = named(face).len() - 1;
    named(face)[1..surface_rank]
        .iter()
        .flat_map(|&bound| named(named(bound)[1])[1..].to_vec())
        .map(|used| named(used)[1])
        .collect()
}

/// FreeCAD's box with a hole, the plane of its top, `#118`, raised a
/// millimetre from its edges, which stay at 20: a face whose loops stand off
/// its surface, which no edge reads wrong alone. The edges' allowance off the
/// faces they bound is the reader's, `EdgeOffItsFaces`, and it names one of
/// the top's edges.
#[test]
fn a_face_whose_surface_stands_a_millimetre_off_its_edges_is_declined_by_one_of_them() {
    let freecad_box = include_str!("fixtures/a_box_with_a_hole_exported_by_freecad.step");
    assert!(
        freecad_box.contains("#88 = ADVANCED_FACE('',(#89,#107),#118,.T.);")
            && freecad_box.contains("#119 = AXIS2_PLACEMENT_3D('',#120,#121,#122);"),
        "FreeCAD's box no longer lays its top, #88, on the plane #118 placed at #120"
    );
    let text = rewritten(
        freecad_box,
        &[(
            "#120 = CARTESIAN_POINT('',(0.,0.,20.));",
            "#120 = CARTESIAN_POINT('',(0.,0.,21.));",
        )],
    );
    let top = edges_of_face(freecad_box, 88);

    let unread = read_solid(&text, 1.0);

    assert!(
        matches!(&unread, Err(Unread::EdgeOffItsFaces { edge }) if top.contains(edge)),
        "the box whose top stands a millimetre off its edges {top:?} is read as {:?}",
        unread.as_ref().map(Body::volume)
    );
}

/// The box whose edges are trimmed curves, the first point of its polyline
/// `#74`, `#75`, raised a millimetre off the vertex its edge `#71` starts at.
#[test]
fn a_polyline_whose_end_stands_a_millimetre_off_its_vertex_is_declined_by_its_edge() {
    assert!(
        TRIMMED_BOX.contains("#71 = EDGE_CURVE('',#22,#72,#74,.T.);")
            && TRIMMED_BOX.contains("#74 = POLYLINE('',(#75,#76));"),
        "the trimmed box's edge #71 no longer runs along the polyline #74"
    );
    let text = rewritten(
        TRIMMED_BOX,
        &[(
            "#75 = CARTESIAN_POINT('',(0.,0.,0.));",
            "#75 = CARTESIAN_POINT('',(0.,0.,1.));",
        )],
    );

    let unread = read_solid(&text, 1.0);

    assert_eq!(
        unread.as_ref().err(),
        Some(&Unread::TrimOffItsVertex { edge: 71 }),
        "the box whose polyline starts a millimetre off its vertex is not declined by its edge \
         #71: {:?}",
        unread.as_ref().map(Body::volume)
    );
}

/// The reference direction a circle starts at, `ref`, turned by `angle`
/// about the circle's normal `normal`, as a file writes a direction.
fn turned_reference(reference: DVec3, normal: DVec3, angle: f64) -> String {
    let turned = reference * angle.cos() + normal.cross(reference) * angle.sin();
    format!("({:?},{:?},{:?})", turned.x, turned.y, turned.z)
}

/// The trimmed box, the circles of its rims, `#133` about +Z and `#189`
/// about -Z, started a radian before their vertex rather than at it, and
/// trimmed from 1 to 1 + 2π, along the one and against the other: each trim
/// is placed a radian round its circle, where its sine and its cosine are
/// both at work.
fn the_trimmed_box_its_rims_started_a_radian_before_their_vertex() -> String {
    let after_a_turn = 1.0 + TAU;
    rewritten(
        TRIMMED_BOX,
        &[
            (
                "#137 = DIRECTION('',(1.,0.,0.));",
                &format!(
                    "#137 = DIRECTION('',{});",
                    turned_reference(DVec3::X, DVec3::Z, -1.0)
                ),
            ),
            (
                "#132 = TRIMMED_CURVE('',#133,(PARAMETER_VALUE(0.)),(PARAMETER_VALUE(6.28318530718)),\
                 .T.,.PARAMETER.);",
                &format!(
                    "#132 = TRIMMED_CURVE('',#133,(PARAMETER_VALUE(1.)),\
                     (PARAMETER_VALUE({after_a_turn:?})),.T.,.PARAMETER.);"
                ),
            ),
            (
                "#193 = DIRECTION('',(1.,0.,0.));",
                &format!(
                    "#193 = DIRECTION('',{});",
                    turned_reference(DVec3::X, DVec3::NEG_Z, -1.0)
                ),
            ),
            (
                "#188 = TRIMMED_CURVE('',#189,(PARAMETER_VALUE(6.28318530718)),(PARAMETER_VALUE(0.)),\
                 .F.,.PARAMETER.);",
                &format!(
                    "#188 = TRIMMED_CURVE('',#189,(PARAMETER_VALUE({after_a_turn:?})),\
                     (PARAMETER_VALUE(1.)),.F.,.PARAMETER.);"
                ),
            ),
        ],
    )
}

#[test]
fn a_rim_trimmed_from_where_its_circle_does_not_start_reads_exact() {
    opens_exact(
        &the_trimmed_box_its_rims_started_a_radian_before_their_vertex(),
        "the box whose rims are trimmed a radian round their circles",
        the_block_bored_by_freecad(),
    );
}

/// The dome's ball turned from the half circle on its face's side, the
/// circle `#77` started `start` radians round from where it was, `#81`
/// turned, and trimmed `trims` along it: the middle of the stretch stands
/// where the ball is read, `start` short of the half's middle.
fn the_dome_s_ball_its_circle_started_round(start: f64, trims: (f64, f64)) -> String {
    let ([from, to], started) = (
        [trims.0, trims.1].map(|trim| format!("{trim:?}")),
        turned_reference(DVec3::X, DVec3::Y, start),
    );
    the_dome_s_ball_turned_from(
        &format!("(PARAMETER_VALUE({from})),(PARAMETER_VALUE({to})),.T.,.PARAMETER."),
        &[],
    )
    .replace(
        "#81 = DIRECTION('',(1.,0.,0.));",
        &format!("#81 = DIRECTION('',{started});"),
    )
}

/// The ball of the turned dome and the ring of the shoulder are read where a
/// file's trims or the ring's crest put them round their circles, wherever
/// that is: the ball's circle started 2, 3 and -2 radians round, the half on
/// its face's side then trimmed from -π/2 - 2 to π/2 - 2, from -π/2 - 3 to
/// π/2 - 3, from -π/2 + 2 to π/2 + 2, and from 3π/2 - 2 to π/2 - 2 across
/// the circle's start, and, its circle started 2 round, from π/2 - 2 back to
/// -π/2 - 2 against it, the face turned over with it; the shoulder's whole
/// circle `#84` started 2 and -2 radians round, its crest then that far short
/// of its start. FreeCAD reads each to the dome or the shaft, and
/// OpenCascade turns the ball run against its circle facing out.
#[test]
fn a_ball_and_a_ring_turned_from_circles_started_anywhere_round_read_exact() {
    let balls = [(2.0, false), (3.0, false), (-2.0, false), (2.0, true)].map(|(start, across)| {
        let from = if across { 1.5 * PI } else { -FRAC_PI_2 } - start;
        (
            the_dome_s_ball_its_circle_started_round(start, (from, FRAC_PI_2 - start)),
            format!("the turned dome whose ball's circle starts {start} radians round"),
        )
    });
    assert!(
        SHOULDER_OF_REVOLUTION.contains("#88 = DIRECTION('',(1.,0.,0.));")
            && SHOULDER_OF_REVOLUTION.contains("#85 = AXIS2_PLACEMENT_3D('',#86,#87,#88);")
            && SHOULDER_OF_REVOLUTION.contains("#87 = DIRECTION('',(0.,1.,0.));"),
        "the shoulder's circle #84 no longer starts along +X about +Y"
    );
    let rings = [2.0, -2.0].map(|start| {
        (
            SHOULDER_OF_REVOLUTION.replace(
                "#88 = DIRECTION('',(1.,0.,0.));",
                &format!(
                    "#88 = DIRECTION('',{});",
                    turned_reference(DVec3::X, DVec3::Y, start)
                ),
            ),
            format!("the turned shaft whose shoulder's circle starts {start} radians round"),
        )
    });

    let against = the_dome_s_ball_turned_from(
        &format!(
            "(PARAMETER_VALUE({:?})),(PARAMETER_VALUE({:?})),.F.,.PARAMETER.",
            FRAC_PI_2 - 2.0,
            -FRAC_PI_2 - 2.0
        ),
        &[],
    )
    .replace(
        "#81 = DIRECTION('',(1.,0.,0.));",
        &format!(
            "#81 = DIRECTION('',{});",
            turned_reference(DVec3::X, DVec3::Y, 2.0)
        ),
    )
    .replace(
        "#62 = ADVANCED_FACE('',(#63),#76,.T.);",
        "#62 = ADVANCED_FACE('',(#63),#76,.F.);",
    );

    for (text, part) in &balls {
        opens_exact(text, part, the_turned_dome());
    }
    opens_exact(
        &against,
        "the turned dome whose ball's circle starts 2 radians round, run against it",
        the_turned_dome(),
    );
    for (text, part) in &rings {
        opens_exact(text, part, the_turned_shaft_with_a_rounded_shoulder());
    }
}

/// `text`, every point of it moved by `by`.
fn moved_by(text: &str, by: DVec3) -> String {
    let opening = "CARTESIAN_POINT('',(";
    let (mut moved, mut rest) = (String::new(), text);
    while let Some(at) = rest.find(opening) {
        let open = at + opening.len();
        let close = open + rest[open..].find(')').expect("a point closes");
        let coordinates: Vec<f64> = rest[open..close]
            .split(',')
            .map(|coordinate| coordinate.trim().parse().expect("a coordinate"))
            .collect();
        let point = DVec3::new(coordinates[0], coordinates[1], coordinates[2]) + by;
        moved.push_str(&rest[..open]);
        moved.push_str(&format!("{:?},{:?},{:?}", point.x, point.y, point.z));
        rest = &rest[close..];
    }
    moved.push_str(rest);
    moved
}

/// `expected`, moved by `by`.
fn moved(expected: Expected, by: DVec3) -> Expected {
    Expected {
        low: expected.low + by,
        high: expected.high + by,
        ..expected
    }
}

/// Where the parts below are moved to: off the origin across the axis they
/// turn about, the other way from the side their sweeps are read on, and down
/// past the origin, the origin then standing on the other nappe of the cone.
const OFF_THE_ORIGIN: DVec3 = DVec3::new(-60.0, 10.0, -60.0);

/// The turned parts written with surfaces of revolution, and the shafts
/// whose seams and halves are parted along B-spline edges, each moved off the
/// origin: an axis, a seam and a nappe read off the origin, where any point
/// taken for a difference from it would show.
#[test]
fn turned_parts_and_seams_standing_off_the_origin_read_exact() {
    let parts = [
        (
            CONE_OF_REVOLUTION,
            "the turned shaft with a cone of revolution",
            the_turned_shaft_with_a_cone(),
        ),
        (
            SHOULDER_OF_REVOLUTION,
            "the turned shaft with a rounded shoulder of revolution",
            the_turned_shaft_with_a_rounded_shoulder(),
        ),
        (
            DOME_OF_REVOLUTION,
            "the turned dome of revolution",
            the_turned_dome(),
        ),
        (
            include_str!("fixtures/a_chamfered_shaft_whose_seams_are_written_as_b_splines.step"),
            "the chamfered shaft whose seams are B-splines",
            the_chamfered_shaft(),
        ),
        (
            SHAFT_SPLIT_IN_HALVES,
            "the shaft split in halves along B-splines",
            the_shaft_split_in_halves(),
        ),
    ];

    for (text, part, expected) in parts {
        opens_exact(
            &moved_by(text, OFF_THE_ORIGIN),
            &format!("{part}, moved off the origin"),
            moved(expected, OFF_THE_ORIGIN),
        );
    }
}

/// FreeCAD's cone to a point, its cone `#38` written as the line from the
/// rim's vertex, (10, 0, 0), through the apex, turned about the axis down
/// along -Z the cone was written about: one corner of its face, the apex,
/// stands where the line crosses the axis.
fn the_cone_to_a_point_turned_from_its_line() -> String {
    variant(
        CONE_TO_A_POINT,
        &[(
            "#38 = CONICAL_SURFACE('',#39,10.,0.380506377112);",
            "#38 = SURFACE_OF_REVOLUTION('',#1001,#1004);",
        )],
        &[
            "#1001 = LINE('',#1002,#1003);",
            "#1002 = CARTESIAN_POINT('',(10.,0.,0.));",
            "#1003 = VECTOR('',#1005,1.);",
            "#1005 = DIRECTION('',(0.371390676354,0.,-0.928476690885));",
            "#1004 = AXIS1_PLACEMENT('',#1006,#1007);",
            "#1006 = CARTESIAN_POINT('',(0.,0.,0.));",
            "#1007 = DIRECTION('',(0.,0.,-1.));",
        ],
    )
}

#[test]
fn a_cone_to_a_point_turned_from_its_line_reads_exact() {
    opens_exact(
        &the_cone_to_a_point_turned_from_its_line(),
        "the cone to a point turned from its line",
        the_cone_to_a_point(),
    );
}

/// The dome's ball turned from an ellipse, `#77` written of half-axes 15 and
/// 10 rather than as the circle: no surface the kernel holds.
#[test]
fn an_ellipse_turned_about_an_axis_is_declined_by_name() {
    let text = rewritten(
        DOME_OF_REVOLUTION,
        &[(
            "#77 = CIRCLE('',#78,15.);",
            "#77 = ELLIPSE('',#78,15.,10.);",
        )],
    );

    let unread = step::read(&text, 1.0).err();

    assert_eq!(
        unread,
        Some(Unread::UnheldSurface {
            face: 62,
            name: String::new(),
            keyword: "SURFACE_OF_REVOLUTION".to_owned(),
        }),
        "the dome whose ball turns an ellipse is not declined at its face #62"
    );
}

/// The dome's ball turned from its circle `#77` in a plane that does not hold
/// the axis: tilted, its normal `#80` leaning on the axis, or moved 5 along
/// its normal, its centre `#79` off the plane through the axis.
#[test]
fn a_circle_turned_about_an_axis_its_plane_does_not_hold_is_declined_by_name() {
    let tilted = rewritten(
        DOME_OF_REVOLUTION,
        &[(
            "#80 = DIRECTION('',(0.,1.,0.));",
            "#80 = DIRECTION('',(0.,0.8,0.6));",
        )],
    );
    let beside = rewritten(
        DOME_OF_REVOLUTION,
        &[(
            "#79 = CARTESIAN_POINT('',(2.6645352591E-15,0.,20.));",
            "#79 = CARTESIAN_POINT('',(2.6645352591E-15,5.,20.));",
        )],
    );

    for (text, circle) in [(tilted, "tilted"), (beside, "moved beside the axis")] {
        let unread = step::read(&text, 1.0).err();

        assert_eq!(
            unread,
            Some(Unread::UnheldSurface {
                face: 62,
                name: String::new(),
                keyword: "SURFACE_OF_REVOLUTION".to_owned(),
            }),
            "the dome whose ball turns a circle {circle} is not declined at its face #62"
        );
    }
}

/// The trimmed box, the end of its edge `#34`'s line trimmed by a length
/// rather than by a point or a parameter.
#[test]
fn a_trim_written_as_neither_a_point_nor_a_parameter_is_declined_as_malformed() {
    let text = rewritten(
        TRIMMED_BOX,
        &[(
            "#37 = TRIMMED_CURVE('',#38,(PARAMETER_VALUE(0.)),(PARAMETER_VALUE(30.)),",
            "#37 = TRIMMED_CURVE('',#38,(PARAMETER_VALUE(0.)),(LENGTH_MEASURE(30.)),",
        )],
    );

    let unread = step::read(&text, 1.0).err();

    assert_eq!(
        unread,
        Some(Unread::Malformed { entity: Some(37) }),
        "the box whose trim is a length is not declined as malformed at its trimmed curve #37"
    );
}

/// The trimmed box, the line `#38` of its edge `#34` written with a vector
/// `#41` 2.5 long, its trims then 0 and 12: a parameter along a line counts
/// its vector's lengths, and 12 of them is the 30 the edge runs.
#[test]
fn a_line_trimmed_by_parameters_is_measured_in_lengths_of_its_vector() {
    let text = rewritten(
        TRIMMED_BOX,
        &[
            ("#41 = VECTOR('',#40,1.);", "#41 = VECTOR('',#40,2.5);"),
            (
                "#37 = TRIMMED_CURVE('',#38,(PARAMETER_VALUE(0.)),(PARAMETER_VALUE(30.)),",
                "#37 = TRIMMED_CURVE('',#38,(PARAMETER_VALUE(0.)),(PARAMETER_VALUE(12.)),",
            ),
        ],
    );
    assert!(
        TRIMMED_BOX.contains("#38 = LINE('',#39,#41);"),
        "the trimmed box's edge #34 no longer trims the line #38 of the vector #41"
    );

    opens_exact(
        &text,
        "the box whose edge trims a line of a vector 2.5 long",
        the_block_bored_by_freecad(),
    );
}

/// A profile of straight runs turned whole about the sketch's Y axis, its
/// corners the drawing it was read from.
fn turned(corners: Vec<DVec2>) -> Body {
    let runs = vec![Run::Straight; corners.len()];
    turned_from(corners.clone(), runs, corners)
}

/// A profile turned whole about the sketch's Y axis, `sampled` the drawing
/// the profile was read from.
fn turned_from(corners: Vec<DVec2>, runs: Vec<Run>, sampled: Vec<DVec2>) -> Body {
    let sampled: &'static [DVec2] = Box::leak(sampled.into_boxed_slice());
    let profile = Profile {
        exact: Some((Contour { corners, runs }, Vec::new())),
        sampled: Loop::straight(sampled),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let about_y = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    on_a_part(
        Body::default()
            .tool_turned(&profile, GROUND, &Turn::of(about_y, TAU, 1e-4, &profile))
            .expect("the exact kernel turns it"),
    )
}

/// A cone of radius 10 on the ground and height 20 along Y, cut by the plane
/// `2x + y = 10`, parallel to a ruling: the cut runs along a parabola.
fn cone_cut_along_a_ruling() -> Body {
    let plane = Frame {
        origin: DVec3::new(5.0, 0.0, 0.0),
        u: DVec3::new(-1.0, 2.0, 0.0).normalize(),
        v: DVec3::Z,
    };
    turned(vec![
        DVec2::new(0.0, 0.0),
        DVec2::new(10.0, 0.0),
        DVec2::new(0.0, 20.0),
    ])
    .difference(&raised(
        Contour::rectangle(DVec2::splat(-40.0), DVec2::splat(40.0)),
        plane,
        30.0,
    ))
    .expect("the exact kernel cuts the cone")
}

/// The cone cut along a ruling, as Larissa writes it, its parabola edge
/// rewritten as a trimmed curve of the parabola run against it, from the
/// edge's end to its start, and the edge run against that.
fn the_cone_cut_its_parabola_trimmed_against_it(text: &str) -> String {
    let instances = instances_of(text);
    let parabola = (instances.values())
        .find(|instance| instance.contains("=PARABOLA("))
        .map(|instance| instances_named(instance)[0])
        .expect("the cone cut along a ruling has a parabola");
    let edge = (text.lines())
        .find(|line| line.contains("=EDGE_CURVE(") && line.contains(&format!(",#{parabola},")))
        .expect("an edge runs along the parabola");
    assert!(
        edge.ends_with(".T.);"),
        "the parabola's edge does not run its way: {edge}"
    );
    let [number, start, end, _] = instances_named(edge)[..] else {
        panic!("an edge of two vertices and a curve: {edge}");
    };
    let point = |vertex: usize| instances_named(&instances[&vertex])[1];
    let trimmed = format!(
        "#9001=TRIMMED_CURVE('',#{parabola},(#{}),(#{}),.F.,.CARTESIAN.);",
        point(end),
        point(start)
    );
    with_instances_added(
        &text.replace(
            edge,
            &format!("#{number}=EDGE_CURVE('',#{start},#{end},#9001,.F.);"),
        ),
        &[trimmed],
    )
}

#[test]
fn a_parabola_trimmed_against_its_own_way_reads_exact() {
    let cut = cone_cut_along_a_ruling();
    let text = step::of(&cut, 1.0).expect("the cone cut along a ruling is written");

    opens_exact(
        &the_cone_cut_its_parabola_trimmed_against_it(&text),
        "the cone cut along a ruling, its parabola trimmed against it",
        Expected::built(&cut, faces(&cut)),
    );
}

/// The split shaft, its vertex `#10` where the two halves of its floor's
/// rim meet, at (10, 0, 0), moved half the declared uncertainty out from the
/// rim: it stands on two arcs of one circle, and is laid back onto it.
#[test]
fn a_vertex_where_two_arcs_of_one_circle_meet_is_laid_back_onto_it() {
    assert!(
        SHAFT_SPLIT_IN_HALVES.contains("#10 = VERTEX_POINT('',#11);")
            && SHAFT_SPLIT_IN_HALVES.contains("#23 = EDGE_CURVE('',#10,#12,#22,.T.);")
            && SHAFT_SPLIT_IN_HALVES.contains("#29 = EDGE_CURVE('',#12,#10,#28,.T.);"),
        "the split shaft's vertex #10 no longer joins its floor's two arcs"
    );
    let text = rewritten(
        SHAFT_SPLIT_IN_HALVES,
        &[(
            "#11 = CARTESIAN_POINT('',(10.,0.,0.));",
            "#11 = CARTESIAN_POINT('',(10.00000005,0.,0.));",
        )],
    );
    let read = opens_exact(
        &text,
        "the split shaft, a vertex of its floor off its rim",
        the_shaft_split_in_halves(),
    );

    let written = step::of(&read, 1.0).expect("the shaft read is written");
    let vertex = vertex_nearest(&written, DVec3::new(10.0, 0.0, 0.0));

    let off = (vertex.truncate().length() - 10.0).hypot(vertex.z);
    assert!(
        off <= 1e-12,
        "the vertex where the rim's two arcs meet stands at {vertex}, {off:e} off the rim"
    );
}

/// FreeCAD's box with every edge rounded, its vertex `#22` at (0, 4, 4),
/// where the round of an upright edge meets the round of a floor's edge,
/// moved half the declared uncertainty off both: it stands on two circles of
/// one centre and of two axes, either of which the laying back could pick,
/// and is left where the file puts it.
#[test]
fn a_vertex_on_two_conics_is_left_where_the_file_puts_it() {
    assert!(
        [
            "#22 = VERTEX_POINT('',#23);",
            "#62 = EDGE_CURVE('',#22,#63,#65,.T.);",
            "#94 = EDGE_CURVE('',#95,#22,#97,.T.);",
            "#68 = DIRECTION('',(0.,0.,1.));",
            "#100 = DIRECTION('',(0.,1.,-0.));",
        ]
        .iter()
        .all(|line| BOX_WITH_EVERY_EDGE_ROUNDED.contains(line)),
        "the rounded box's vertex #22 no longer joins its rounds #62 and #94 about Z and Y"
    );
    let moved_to = DVec3::new(-5e-8, 4.0, 4.0);
    let text = rewritten(
        BOX_WITH_EVERY_EDGE_ROUNDED,
        &[(
            "#23 = CARTESIAN_POINT('',(-8.881784197001E-16,4.,4.));",
            "#23 = CARTESIAN_POINT('',(-5.E-08,4.,4.));",
        )],
    );
    let read = opens_exact(
        &text,
        "the box with every edge rounded, a vertex off its two rounds",
        the_box_with_every_edge_rounded(),
    );

    let written = step::of(&read, 1.0).expect("the box read is written");
    let vertex = vertex_nearest(&written, DVec3::new(0.0, 4.0, 4.0));

    assert!(
        vertex.distance(moved_to) <= 1e-12,
        "the vertex on two circles stands at {vertex}, not where the file put it, {moved_to}"
    );
}

/// FreeCAD's box with rounded upright edges, the vertex `#129` where the
/// round of its front left edge meets its floor moved five times the
/// declared uncertainty off the round's circle, still within the kernel's
/// tolerance of it: further than a file puts a vertex it means on the
/// circle, and left where it is.
#[test]
fn a_vertex_further_off_its_circle_than_the_declared_uncertainty_is_left_where_the_file_puts_it() {
    let moved_to = DVec3::new(4.0, -5e-7, 0.0);
    let text = rewritten(
        BOX_WITH_ROUNDED_UPRIGHT_EDGES,
        &[(
            "#130 = CARTESIAN_POINT('',(4.,-8.881784197001E-16,0.));",
            "#130 = CARTESIAN_POINT('',(4.,-5.E-07,0.));",
        )],
    );
    let read = opens_exact(
        &text,
        "the box with rounded upright edges, a vertex far off its round",
        the_box_with_rounded_upright_edges(),
    );

    let written = step::of(&read, 1.0).expect("the box read is written");
    let vertex = vertex_nearest(&written, DVec3::new(4.0, 0.0, 0.0));

    assert!(
        vertex.distance(moved_to) <= 1e-12,
        "the vertex five uncertainties off its round stands at {vertex}, not where the file put \
         it, {moved_to}"
    );
}

/// `text`, its context assigning no uncertainty.
fn declaring_no_uncertainty(text: &str) -> String {
    let start = text
        .find("GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT(")
        .expect("the context assigns an uncertainty");
    let end = start + text[start..].find("))").expect("closed") + 2;
    format!("{}{}", &text[..start], &text[end..])
}

/// The dome's ball turned from its half circle, trimmed at its poles by
/// points beside parameters a little off them, in a file declaring no
/// uncertainty: the trims are then held to the kernel's tolerance at the
/// circle's reach, its centre's furthest coordinate and its radius, 35, which
/// lets 3·10⁻⁴ through and holds 2·10⁻³ off.
#[test]
fn a_stretch_s_trims_in_a_file_declaring_no_uncertainty_are_held_at_the_reach_of_its_curve() {
    let trimmed_at = |top: f64| {
        declaring_no_uncertainty(&the_dome_s_ball_turned_from(
            &format!(
                "(#1002,PARAMETER_VALUE({top:?})),(#1003,PARAMETER_VALUE(1.570796326795)),.T.,\
                 .PARAMETER."
            ),
            &THE_POLES,
        ))
    };
    let a_gap_of = |gap: f64| -FRAC_PI_2 + gap / 15.0;
    let a_little_off = trimmed_at(a_gap_of(3e-4));
    let too_far_off = trimmed_at(a_gap_of(2e-3));

    opens_exact(
        &a_little_off,
        "the dome whose half circle is trimmed 3·10⁻⁴ off its pole",
        the_turned_dome(),
    );
    assert_eq!(
        step::read(&too_far_off, 1.0).err(),
        Some(Unread::Malformed { entity: Some(77) }),
        "the dome whose half circle is trimmed 2·10⁻³ off its pole is not declined as malformed \
         at its curve #77"
    );
}

/// FTC-11's underside `#100`, a plane, written as the line square to the
/// axis turned about it, trimmed by two points to the band the underside
/// spans, from radius 16 to 31.5: the line through (-40, 0, -1.5) along +X,
/// run outward, which faces down; and the line through (40, 0, -1.5) along
/// -X, run inward, which faces up, the underside `#115` turned over with it.
/// Which side of the axis the stretch stands on is what says which way the
/// plane faces.
fn the_washer_s_underside_turned_from(through: &str, along: &str, trims: &str) -> String {
    let facing = if along.starts_with("(-") {
        ".F."
    } else {
        ".T."
    };
    variant(
        WASHER,
        &[
            (
                "#100=PLANE('',#99);",
                "#100=SURFACE_OF_REVOLUTION('',#2001,#2006);",
            ),
            (
                "#115=ADVANCED_FACE('',(#111,#114),#100,.T.);",
                &format!("#115=ADVANCED_FACE('',(#111,#114),#100,{facing});"),
            ),
        ],
        &[
            &format!("#2001=TRIMMED_CURVE('',#2002,{trims},.T.,.CARTESIAN.);"),
            "#2002=LINE('',#2003,#2007);",
            &format!("#2003=CARTESIAN_POINT('',{through});"),
            "#2007=VECTOR('',#2008,1.);",
            &format!("#2008=DIRECTION('',{along});"),
            "#2004=CARTESIAN_POINT('',(16.,0.,-1.5));",
            "#2005=CARTESIAN_POINT('',(31.5,0.,-1.5));",
            "#2006=AXIS1_PLACEMENT('',#2009,#2010);",
            "#2009=CARTESIAN_POINT('',(0.,0.,0.));",
            "#2010=DIRECTION('',(0.,0.,1.));",
        ],
    )
}

#[test]
fn a_plane_turned_from_a_stretch_of_a_line_trimmed_at_its_ends_reads_exact() {
    let outward =
        the_washer_s_underside_turned_from("(-40.,0.,-1.5)", "(1.,0.,0.)", "(#2004),(#2005)");
    let inward =
        the_washer_s_underside_turned_from("(40.,0.,-1.5)", "(-1.,0.,0.)", "(#2005),(#2004)");

    opens_exact(
        &outward,
        "FTC-11 whose underside turns a stretch of a line run outward",
        the_washer(),
    );
    opens_exact(
        &inward,
        "FTC-11 whose underside turns a stretch of a line run inward",
        the_washer(),
    );
}

/// FTC-11 whose underside turns a stretch of a line run outward, the point
/// `#101` of its outer rim's vertex raised 10⁻⁵ off the underside's plane:
/// further than the kernel's tolerance there, within the allowance the
/// file's uncertainty of 10⁻⁶ gives. The vertex is laid back onto its rim,
/// and the plane a line square to its axis turns into is read where its
/// stretch's middle stands, whatever height its face's corners stand at.
/// FreeCAD reads it to FTC-11.
#[test]
fn a_plane_turned_from_a_line_reads_exact_with_a_corner_off_it_within_the_allowance() {
    let text = rewritten(
        &the_washer_s_underside_turned_from("(-40.,0.,-1.5)", "(1.,0.,0.)", "(#2004),(#2005)"),
        &[(
            "#101=CARTESIAN_POINT('',(0.0,-31.5,-1.500000000000001));",
            "#101=CARTESIAN_POINT('',(0.0,-31.5,-1.49999));",
        )],
    );

    opens_exact(
        &text,
        "FTC-11 whose underside turns a line, a vertex of its rim 10⁻⁵ off it",
        the_washer(),
    );
}

fn arc(center: DVec2, radius: f64, from: f64, turn: f64) -> Vec<DVec2> {
    (0..=32)
        .map(|step| center + DVec2::from_angle(from + turn * f64::from(step) / 32.0) * radius)
        .collect()
}

/// An arc of radius 3 about (2, 0), from the axis back to the axis the long
/// way round, turned about Y: a spindle, the outer part of a degenerate torus
/// of major radius 2, its two apexes on the axis at ±√5. As
/// `a_part_read_from_step.rs` builds it.
fn spindle() -> Body {
    spindle_of_major_radius(2.0)
}

/// An arc of radius 3 about (`major`, 0), from the axis back to the axis the
/// long way round, turned about Y: the outer part of a degenerate torus of
/// major radius `major`, its two apexes on the axis at ±√(9 - `major`²).
fn spindle_of_major_radius(major: f64) -> Body {
    let center = DVec2::new(major, 0.0);
    let reach = (9.0 - major * major).sqrt();
    let from = DVec2::new(-major, -reach).to_angle();
    let turn = (DVec2::new(-major, reach).to_angle() - from).rem_euclid(TAU);
    turned_from(
        vec![DVec2::new(0.0, -reach), DVec2::new(0.0, reach)],
        vec![Run::Round { center, turn }, Run::Straight],
        arc(center, 3.0, from, turn),
    )
}

/// An arc of radius 3 about (-2, 0), from the axis back to the axis the
/// short way, turned about Y: a rugby ball, the inner part of the same
/// degenerate torus. As `a_part_read_from_step.rs` builds it.
fn rugby_ball() -> Body {
    let center = DVec2::new(-2.0, 0.0);
    let reach = 5f64.sqrt();
    let from = DVec2::new(2.0, -reach).to_angle();
    let turn = DVec2::new(2.0, reach).to_angle() - from;
    turned_from(
        vec![DVec2::new(0.0, -reach), DVec2::new(0.0, reach)],
        vec![Run::Round { center, turn }, Run::Straight],
        arc(center, 3.0, from, turn),
    )
}

/// How a degenerate torus's tube circle is written turned about its axis:
/// about which centre on X, whole or trimmed between the two apexes from the
/// one to the other, and which way the face then faces.
struct Tube {
    center: f64,
    trims: Option<(&'static str, &'static str)>,
    facing: &'static str,
}

/// `body`, a spindle or a rugby ball, as Larissa writes it, its
/// `DEGENERATE_TOROIDAL_SURFACE` written instead as a `SURFACE_OF_REVOLUTION`
/// of a circle of radius 3 in the plane Z = 0 about (`tube.center`, 0, 0),
/// turned about Y; trimmed, where `tube.trims` say, between the apexes
/// `bottom` and `top` on the axis along the circle, at ±√5 for a torus of
/// major radius 2.
fn turned_from_its_tube(body: &Body, tube: &Tube) -> String {
    let text = step::of(body, 1.0).expect("the body is written");
    let line_holding = |keyword: &str| {
        (text.lines())
            .find(|line| line.contains(&format!("={keyword}(")))
            .unwrap_or_else(|| panic!("the body's file holds no {keyword}"))
            .to_owned()
    };
    let (torus, face) = (
        line_holding("DEGENERATE_TOROIDAL_SURFACE"),
        line_holding("ADVANCED_FACE"),
    );
    let (major, reach) = (tube.center.abs(), (9.0 - tube.center * tube.center).sqrt());
    assert!(
        torus.contains(&format!("#12,{major:?},3.0"))
            && text.contains(&format!("#1=CARTESIAN_POINT('',(0.0,{:.3}", -reach))
            && text.contains(&format!("#3=CARTESIAN_POINT('',(0.0,{reach:.3}")),
        "the body is no longer a torus of major radius {major} and minor 3 between apexes #1 \
         and #3"
    );
    let surface = instances_named(&torus)[0];
    let swept = if tube.trims.is_some() { 9010 } else { 9001 };
    let mut added = vec![
        "#9001=CIRCLE('',#9002,3.0);".to_owned(),
        "#9002=AXIS2_PLACEMENT_3D('',#9003,#9004,#9005);".to_owned(),
        format!("#9003=CARTESIAN_POINT('',({:?},0.0,0.0));", tube.center),
        "#9004=DIRECTION('',(0.0,0.0,1.0));".to_owned(),
        "#9005=DIRECTION('',(1.0,0.0,0.0));".to_owned(),
        "#9006=AXIS1_PLACEMENT('',#9007,#9008);".to_owned(),
        "#9007=CARTESIAN_POINT('',(0.0,0.0,0.0));".to_owned(),
        "#9008=DIRECTION('',(0.0,1.0,0.0));".to_owned(),
    ];
    if let Some((from, to)) = tube.trims {
        let apex = |name: &str| if name == "bottom" { "#1" } else { "#3" };
        added.push(format!(
            "#9010=TRIMMED_CURVE('',#9001,({}),({}),.T.,.CARTESIAN.);",
            apex(from),
            apex(to)
        ));
    }
    let face_now = format!(
        "{},{});",
        face.rsplit_once(',').expect("a face's sense").0,
        tube.facing
    );
    with_instances_added(
        &text
            .replace(
                &torus,
                &format!("#{surface}=SURFACE_OF_REVOLUTION('',#{swept},#9006);"),
            )
            .replace(&face, &face_now),
        &added,
    )
}

/// The spindle's tube circle turned about its axis: the whole circle about
/// (2, 0, 0), which reaches past the axis, read as the lobe on its centre's
/// side; and the arc of it the face lies on, trimmed from the bottom apex the
/// long way round to the top one. FreeCAD reads the arc to the same volume
/// and OpenCascade turns it facing out; the whole circle, which sweeps both
/// lobes, FreeCAD reads otherwise.
#[test]
fn a_spindle_turned_from_its_tube_whole_or_trimmed_to_its_lobe_reads_exact() {
    let body = spindle();
    let tubes = [
        (
            Tube {
                center: 2.0,
                trims: None,
                facing: ".T.",
            },
            "the spindle turned from its whole tube circle",
        ),
        (
            Tube {
                center: 2.0,
                trims: Some(("bottom", "top")),
                facing: ".T.",
            },
            "the spindle turned from the arc of its lobe",
        ),
    ];

    for (tube, part) in tubes {
        opens_exact(
            &turned_from_its_tube(&body, &tube),
            part,
            Expected::built(&body, faces(&body)),
        );
    }
}

/// The spindle of major radius 1, whose tube reaches 2 past the axis, further
/// than the axis stands from the tube's centre, turned from its whole tube
/// circle: about (1, 0, 0), its face true, where it stands and moved off the
/// origin; and about (-1, 0, 0), its face false. Read, like the spindle, as
/// the lobe on the circle's centre's side, facing out. Across the axis, past
/// the tube's centre's mirror, the torus the kernel holds faces the other way
/// from the circle's sweep: only a point of the lobe itself tells which way
/// the face does. The part is the kernel's, whose volume the closed form
/// gives; FreeCAD reads it short of that, Larissa's own file as well, and
/// OpenCascade turns both faces facing out.
#[test]
fn a_slim_spindle_turned_from_its_whole_tube_circle_reads_exact() {
    let body = spindle_of_major_radius(1.0);
    let [about_plus, about_minus] = [(1.0, ".T."), (-1.0, ".F.")].map(|(center, facing)| {
        turned_from_its_tube(
            &body,
            &Tube {
                center,
                trims: None,
                facing,
            },
        )
    });
    let tubes = [
        (
            about_plus.clone(),
            "the slim spindle turned from its whole tube circle about (1, 0, 0)",
            Expected::built(&body, faces(&body)),
        ),
        (
            moved_by(&about_plus, OFF_THE_ORIGIN),
            "the slim spindle turned from its whole tube circle about (1, 0, 0), off the origin",
            moved(Expected::built(&body, faces(&body)), OFF_THE_ORIGIN),
        ),
        (
            about_minus,
            "the slim spindle turned from its whole tube circle about (-1, 0, 0)",
            Expected::built(&body, faces(&body)),
        ),
    ];

    for (text, part, expected) in tubes {
        opens_exact(&text, part, expected);
    }
}

/// The rugby ball's tube circle turned about its axis, trimmed to the arc
/// its face lies on, the one ISO 10303-42 allows: about (-2, 0, 0), from the
/// bottom apex to the top one through (1, 0, 0); and about (2, 0, 0), from the
/// top apex to the bottom one through (-1, 0, 0), which faces in, the face
/// turned over with it. Either way the arc stands across the axis from its
/// circle's centre, on the inner lobe. FreeCAD reads both to the rugby
/// ball's volume and OpenCascade turns both facing out.
#[test]
fn a_rugby_ball_turned_from_the_arc_of_its_lobe_reads_exact() {
    let body = rugby_ball();
    let tubes = [
        (
            Tube {
                center: -2.0,
                trims: Some(("bottom", "top")),
                facing: ".T.",
            },
            "the rugby ball turned from the arc of its lobe about (-2, 0, 0)",
        ),
        (
            Tube {
                center: 2.0,
                trims: Some(("top", "bottom")),
                facing: ".F.",
            },
            "the rugby ball turned from the arc of its lobe about (2, 0, 0)",
        ),
    ];

    for (tube, part) in tubes {
        opens_exact(
            &turned_from_its_tube(&body, &tube),
            part,
            Expected::built(&body, faces(&body)),
        );
    }
}

/// FreeCAD's ball and ring, their one face's sense turned over: the face's
/// whole surface then faces into the solid it bounds, which encloses no
/// matter. Each is declined by that face, `#17`, rather than read as a body of
/// negative matter.
#[test]
fn a_face_written_facing_into_its_solid_is_declined_rather_than_read() {
    let turned_over = [
        (
            include_str!("fixtures/a_ball_exported_by_freecad.step"),
            "#17 = ADVANCED_FACE('',(#18),#22,.T.);",
            "the ball",
        ),
        (RING, "#17 = ADVANCED_FACE('',(#18),#38,.T.);", "the ring"),
    ];

    for (text, face, part) in turned_over {
        let text = rewritten(text, &[(face, &face.replace(".T.);", ".F.);"))]);

        let read = read_solid(&text, 1.0);

        assert_eq!(
            read.as_ref().err(),
            Some(&Unread::FaceInsideOut { face: 17 }),
            "{part} whose face is written facing into it is not declined by its face #17: read \
             as a body of {:?} mm³",
            read.as_ref().map(Body::volume).ok()
        );
    }
}

/// FreeCAD's turned dome, the sense of its ball's face `#59` alone turned
/// over, its loop left as it is. By ISO 10303-42 a face's normal is its
/// surface's, turned over where its sense is false, and its loops run with
/// the face on their left seen from that normal: the same rim then bounds the
/// other part of the ball, the half below it, facing its centre. With the
/// wall and the floor that is a closed shell, a shaft of radius 15 and
/// height 20 hollowed by a half ball of radius 15 from its top, a knife edge
/// round its rim. OpenCascade's translator, `StepToTopoDS_TranslateFace`,
/// reads it the same way: where a face's sense is false it turns each loop
/// round and then the face. FreeCAD's output is nonetheless the dome, from
/// some later stage, most likely its shape healing, which is not confirmed.
#[test]
fn a_ball_face_turned_over_on_its_own_loop_reads_as_the_pocket_it_bounds() {
    let text = rewritten(
        include_str!("fixtures/a_turned_dome_exported_by_freecad.step"),
        &[(
            "#59 = ADVANCED_FACE('',(#60),#73,.T.);",
            "#59 = ADVANCED_FACE('',(#60),#73,.F.);",
        )],
    );

    opens_exact(
        &text,
        "the dome whose ball's face is turned over on its own rim",
        Expected {
            faces: 3,
            volume: PI * 15.0 * 15.0 * 20.0 - 2.0 / 3.0 * PI * 15.0 * 15.0 * 15.0,
            area: PI * 15.0 * 15.0 + TAU * 15.0 * 20.0 + TAU * 15.0 * 15.0,
            low: DVec3::new(-15.0, -15.0, 0.0),
            high: DVec3::new(15.0, 15.0, 20.0),
        },
    );
}

/// FreeCAD's box with a hole, the sense of its top `#88` turned over, its
/// loops left as they are: by the same reading, the top is then the rest of
/// its plane, outside its square and inside its hole, which bounds nothing.
#[test]
fn a_flat_face_turned_over_on_its_own_loops_is_declined() {
    let text = rewritten(
        include_str!("fixtures/a_box_with_a_hole_exported_by_freecad.step"),
        &[(
            "#88 = ADVANCED_FACE('',(#89,#107),#118,.T.);",
            "#88 = ADVANCED_FACE('',(#89,#107),#118,.F.);",
        )],
    );

    let read = read_solid(&text, 1.0);

    assert!(
        read.is_err(),
        "the box whose top is turned over on its own loops is read, as a body of {:?} mm³",
        read.as_ref().map(Body::volume).ok()
    );
}

/// The dome's ball turned from its circle trimmed to a stretch that crosses
/// the axis: a whole turn, from 0 to 2π, with the circle `#77` starting at +X
/// and, `#81` turned round, half a turn on; and the half on the face's side
/// stretched 0.2 past each pole. Such a stretch sweeps part of the ball
/// twice, once each way, which ISO 10303-42 does not allow, and is read as a
/// whole circle is, facing out of its ball, wherever it starts.
#[test]
fn a_ball_turned_from_a_stretch_that_crosses_its_axis_faces_out_as_from_its_whole_circle() {
    let whole_turn = "(PARAMETER_VALUE(0.)),(PARAMETER_VALUE(6.28318530718)),.T.,.PARAMETER.";
    let past_the_poles = format!(
        "(PARAMETER_VALUE({:?})),(PARAMETER_VALUE({:?})),.T.,.PARAMETER.",
        -FRAC_PI_2 - 0.2,
        FRAC_PI_2 + 0.2
    );
    let stretches = [
        (
            the_dome_s_ball_turned_from(whole_turn, &[]),
            "a whole turn of its circle, started at +X",
        ),
        (
            the_dome_s_ball_turned_from(whole_turn, &[]).replace(
                "#81 = DIRECTION('',(1.,0.,0.));",
                "#81 = DIRECTION('',(-1.,0.,0.));",
            ),
            "a whole turn of its circle, started half a turn on",
        ),
        (
            the_dome_s_ball_turned_from(&past_the_poles, &[]),
            "its half circle stretched past the poles",
        ),
    ];

    for (text, stretch) in stretches {
        opens_exact(
            &text,
            &format!("the turned dome whose ball turns {stretch}"),
            the_turned_dome(),
        );
    }
}

const THIN_PLATE: &str = include_str!("fixtures/a_thin_plate_with_a_hole_exported_by_freecad.step");

/// FreeCAD's plate 40 by 20 and 0.5 thick, bored through by a hole of radius
/// 3 about `(20, 10)`.
fn the_thin_plate() -> Expected {
    let section = 40.0 * 20.0 - PI * 3.0 * 3.0;
    Expected {
        faces: 7,
        volume: section * 0.5,
        area: 2.0 * section + 2.0 * (40.0 + 20.0) * 0.5 + TAU * 3.0 * 0.5,
        low: DVec3::ZERO,
        high: DVec3::new(40.0, 20.0, 0.5),
    }
}

/// FreeCAD's thin plate, where FreeCAD put it and moved 60 m and 600 m along
/// X: half a millimetre thick, a ten-thousandth of a hair of the tolerance
/// at 600 m, and read the same wherever it stands.
#[test]
fn a_thin_plate_far_from_the_origin_reads_exact() {
    for metres in [0.0, 60.0, 600.0] {
        let by = DVec3::X * metres * 1000.0;
        opens_exact(
            &moved_by(THIN_PLATE, by),
            &format!("the thin plate {metres} m along X"),
            moved(the_thin_plate(), by),
        );
    }
}

/// The rugby ball's whole tube circle turned about its axis: about
/// (-2, 0, 0), its face true; and about (2, 0, 0), its face false. The circle
/// reaches past the axis and sweeps both lobes, of which the face, bounded
/// by its two apexes alone, faces out of the inner one: the rugby ball.
#[test]
fn a_rugby_ball_turned_from_its_whole_tube_circle_reads_exact() {
    let body = rugby_ball();
    let tubes = [
        (
            Tube {
                center: -2.0,
                trims: None,
                facing: ".T.",
            },
            "the rugby ball turned from its whole tube circle about (-2, 0, 0)",
        ),
        (
            Tube {
                center: 2.0,
                trims: None,
                facing: ".F.",
            },
            "the rugby ball turned from its whole tube circle about (2, 0, 0)",
        ),
    ];

    for (tube, part) in tubes {
        opens_exact(
            &turned_from_its_tube(&body, &tube),
            part,
            Expected::built(&body, faces(&body)),
        );
    }
}

/// The dome's ball turned from its half circle trimmed by its two poles
/// alone, from the bottom one to the top one against the circle, the face
/// `#62` turned over with it: with the poles where they are, with the bottom
/// one 2·10⁻⁶ past the axis, and 5·10⁻⁵ past it, both within the allowance
/// the file's uncertainty of 10⁻⁷ gives an edge. A trim that close to a pole
/// is at the pole, and the stretch is the half circle, not one across the
/// axis.
#[test]
fn a_half_circle_trimmed_within_the_file_s_allowance_past_its_pole_turns_the_ball_it_bounds() {
    for past in [0.0, 2e-6, 5e-5] {
        let text = the_dome_s_ball_turned_from(
            "(#1002),(#1003),.F.,.CARTESIAN.",
            &[
                &format!("#1002 = CARTESIAN_POINT('',({:?},0.,5.));", -past),
                "#1003 = CARTESIAN_POINT('',(0.,0.,35.));",
            ],
        )
        .replace(
            "#62 = ADVANCED_FACE('',(#63),#76,.T.);",
            "#62 = ADVANCED_FACE('',(#63),#76,.F.);",
        );

        opens_exact(
            &text,
            &format!("the turned dome whose half circle is trimmed {past} past its bottom pole"),
            the_turned_dome(),
        );
    }
}

/// FreeCAD's box with a spherical void, its void's shell `#166` holding
/// instead the rugby ball turned from its whole tube circle about its axis
/// along Y through the box's centre, bounded by its two apexes alone, its
/// face true, in the `ORIENTED_CLOSED_SHELL` turned inside out that FreeCAD
/// writes for a void. The lobe is the one this reader takes for a whole
/// circle across its axis: the one the face, as written in its own shell,
/// faces out of, before the void turns it round. FreeCAD reads the other
/// lobe, so it is no oracle for this form, which ISO 10303-42 does not allow.
#[test]
fn a_rugby_ball_void_turned_from_its_whole_tube_circle_reads_as_its_lobe() {
    let spherical_void =
        include_str!("fixtures/a_box_with_a_spherical_void_exported_by_freecad.step");
    let text = variant(
        spherical_void,
        &[(
            "#166 = CLOSED_SHELL('',(#167));",
            "#166 = CLOSED_SHELL('',(#20014));",
        )],
        &[
            "#20001 = CARTESIAN_POINT('',(20.0,17.76393202250021,20.0));",
            "#20002 = VERTEX_POINT('',#20001);",
            "#20003 = CARTESIAN_POINT('',(20.0,22.23606797749979,20.0));",
            "#20004 = VERTEX_POINT('',#20003);",
            "#20005 = VERTEX_LOOP('',#20002);",
            "#20006 = FACE_BOUND('',#20005,.T.);",
            "#20007 = VERTEX_LOOP('',#20004);",
            "#20008 = FACE_BOUND('',#20007,.T.);",
            "#20013 = SURFACE_OF_REVOLUTION('',#29001,#29006);",
            "#20014 = ADVANCED_FACE('',(#20006,#20008),#20013,.T.);",
            "#29001 = CIRCLE('',#29002,3.0);",
            "#29002 = AXIS2_PLACEMENT_3D('',#29003,#29004,#29005);",
            "#29003 = CARTESIAN_POINT('',(18.0,20.0,20.0));",
            "#29004 = DIRECTION('',(0.0,0.0,1.0));",
            "#29005 = DIRECTION('',(1.0,0.0,0.0));",
            "#29006 = AXIS1_PLACEMENT('',#29007,#29008);",
            "#29007 = CARTESIAN_POINT('',(20.0,20.0,20.0));",
            "#29008 = DIRECTION('',(0.0,1.0,0.0));",
        ],
    );
    let rugby = rugby_ball();

    opens_exact(
        &text,
        "the box hollowed by a rugby ball turned from its whole tube circle",
        Expected {
            faces: 7,
            volume: 40.0 * 40.0 * 40.0 - rugby.volume(),
            area: 6.0 * 40.0 * 40.0 + area(&rugby),
            low: DVec3::ZERO,
            high: DVec3::splat(40.0),
        },
    );
}

/// The rugby ball cut level at Y = 1, as Larissa writes it, its
/// `DEGENERATE_TOROIDAL_SURFACE` written instead as an arc of its tube
/// circle about (-2, 0, 0), from the bottom apex round through (1, 0, 0) to
/// `to` in the plane Z = 0, turned about Y, the face turned true with it: a
/// face whose corner on the cut stands off the axis, on the lobe across the
/// axis from the circle's centre. Handed back with the body it was written
/// from.
fn the_rugby_ball_cut_level_turned_from_its_tube_up_to(to: DVec2) -> (String, Body) {
    let slab = Frame {
        origin: DVec3::new(0.0, 1.0, 0.0),
        u: DVec3::Z,
        v: DVec3::X,
    };
    let cut = rugby_ball()
        .difference(&raised(
            Contour::rectangle(DVec2::splat(-5.0), DVec2::splat(5.0)),
            slab,
            5.0,
        ))
        .expect("the exact kernel cuts the rugby ball");
    let text = step::of(&cut, 1.0).expect("the cut rugby ball is written");
    let torus = (text.lines())
        .find(|line| line.contains("=DEGENERATE_TOROIDAL_SURFACE("))
        .expect("the cut rugby ball lies on a degenerate torus")
        .to_owned();
    let surface = instances_named(&torus)[0];
    let face = (text.lines())
        .find(|line| {
            line.contains("=ADVANCED_FACE(") && line.ends_with(&format!(",#{surface},.F.);"))
        })
        .expect("a face lies on the torus, against it")
        .to_owned();
    let bottom = (text.lines())
        .find(|line| line.contains("=CARTESIAN_POINT('',(0.0,-2.236"))
        .map(|line| instances_named(line)[0])
        .expect("the bottom apex");
    let text = with_instances_added(
        &text
            .replace(
                &torus,
                &format!("#{surface}=SURFACE_OF_REVOLUTION('',#9010,#9006);"),
            )
            .replace(&face, &face.replace(",.F.);", ",.T.);")),
        &[
            "#9001=CIRCLE('',#9002,3.0);".to_owned(),
            "#9002=AXIS2_PLACEMENT_3D('',#9003,#9004,#9005);".to_owned(),
            "#9003=CARTESIAN_POINT('',(-2.0,0.0,0.0));".to_owned(),
            "#9004=DIRECTION('',(0.0,0.0,1.0));".to_owned(),
            "#9005=DIRECTION('',(1.0,0.0,0.0));".to_owned(),
            "#9006=AXIS1_PLACEMENT('',#9007,#9008);".to_owned(),
            "#9007=CARTESIAN_POINT('',(0.0,0.0,0.0));".to_owned(),
            "#9008=DIRECTION('',(0.0,1.0,0.0));".to_owned(),
            format!("#9009=CARTESIAN_POINT('',({:?},{:?},0.0));", to.x, to.y),
            format!("#9010=TRIMMED_CURVE('',#9001,(#{bottom}),(#9009),.T.,.CARTESIAN.);"),
        ],
    );
    (text, cut)
}

/// The rugby ball cut level, turned from the arc of its tube from the bottom
/// apex to the cut, where it stands and moved 10 along its axis; and turned
/// from the arc run on past the top apex to (-5, 0, 0), half a turn round
/// from (1, 0, 0), whose middle stands on the other lobe, on the circle's
/// centre's side. The corner of the face on the cut, off the axis, is what
/// says the face lies on the lobe across the axis from the circle's centre,
/// wherever the axis's own point stands along it and wherever the stretch's
/// middle does. The part is the kernel's, whose volume the closed form's
/// integral gives; FreeCAD reads none of these as a solid, and OpenCascade
/// turns each face facing out.
#[test]
fn a_rugby_ball_cut_level_reads_on_the_lobe_its_corner_stands_on() {
    let (to_the_cut, cut) =
        the_rugby_ball_cut_level_turned_from_its_tube_up_to(DVec2::new(8f64.sqrt() - 2.0, 1.0));
    let (past_the_top, _) =
        the_rugby_ball_cut_level_turned_from_its_tube_up_to(DVec2::new(-5.0, 0.0));
    let along_the_axis = DVec3::new(0.0, 10.0, 0.0);

    opens_exact(
        &to_the_cut,
        "the rugby ball cut level, turned from its lobe's arc",
        Expected::built(&cut, faces(&cut)),
    );
    opens_exact(
        &moved_by(&to_the_cut, along_the_axis),
        "the rugby ball cut level, turned from its lobe's arc, moved along its axis",
        moved(Expected::built(&cut, faces(&cut)), along_the_axis),
    );
    opens_exact(
        &past_the_top,
        "the rugby ball cut level, turned from an arc run on past its top apex",
        Expected::built(&cut, faces(&cut)),
    );
}
