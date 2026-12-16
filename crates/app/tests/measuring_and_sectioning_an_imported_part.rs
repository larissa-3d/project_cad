//! A part imported from a STEP, measured and cut through the whole
//! application: « Mesurer » pointed at a face, a vertex or an edge of its body
//! reads in the top bar, as the measure of a sketch reads there, and writes
//! nothing in the part; the section view cuts it as it cuts a part of one's
//! own. An imported STL is a mesh, which has no face to measure.
//!
//! Closes #1197. What the body answers — an area, a length, a shortest
//! distance, what is left of it behind a plane — is the kernel's, held in
//! `crates/solid/tests/a_body_read_from_step_is_measured.rs`; these are the
//! bullets only the whole application holds. The issue writes the tool's name
//! in bold; it is quoted here, as the interface's own words are.
//! - Pointing at a face of an imported STEP body with « Mesurer » reads its
//!   area; pointing at two vertices or edges reads the shortest distance
//!   between them; under test, on a body with a curved face and a void — the
//!   box FreeCAD hollowed by a ball, cut open through the section view, its
//!   void's ball pointed at with « Mesurer », reads the area of the sphere in
//!   the top bar —
//!   `the_measure_tool_on_the_ball_of_an_imported_void_reads_its_area_in_the_top_bar`;
//!   two corners of an imported box pointed at in turn read their distance
//!   in the top bar —
//!   `the_measure_tool_on_two_vertices_of_an_imported_step_body_reads_their_distance_in_the_top_bar`;
//!   and the rim of a hole and a straight edge beside it read the shortest
//!   distance between them —
//!   `the_measure_tool_on_two_edges_of_an_imported_step_body_reads_their_shortest_distance_in_the_top_bar`;
//!   each figure against its closed form is the kernel's, held beside its
//!   tests
//! - from the issue's "What it does", an edge picked alone reads its length at
//!   once — `the_measure_tool_on_one_edge_of_an_imported_step_body_reads_its_length_at_once`;
//!   and a vertex wins over an edge, and an edge over a face, when several are
//!   under the pointer —
//!   `under_the_measure_tool_a_vertex_wins_over_an_edge_and_an_edge_over_a_face`
//! - from the issue's "What must not break", a measure writes nothing in the
//!   part: after a face, a vertex and an edge are measured, the history, the
//!   body and the file it came from are as they were, and nothing is written —
//!   `measuring_an_imported_step_body_writes_nothing_in_the_part`
//! - On an imported STL, « Mesurer » reads nothing and says a mesh has no faces
//!   — the tool pointed at the mesh reads no figure, and the top bar says a
//!   mesh has no faces —
//!   `the_measure_tool_on_an_imported_stl_reads_nothing_and_says_a_mesh_has_no_faces`;
//!   that the kernel gives a mesh no area and no length is held beside its
//!   tests
//! - The section view cuts an imported STEP body through its void, under
//!   test, and leaves the part as it was — the box FreeCAD hollowed by a ball,
//!   the section panel opened and its plane set through the ball's centre,
//!   shows the void, and once the view is turned off the part's history and
//!   body are as they were and nothing is written —
//!   `the_section_view_cuts_an_imported_step_body_through_its_void_and_leaves_the_part_as_it_was`;
//!   the cut itself is the kernel's, held beside its tests
//! - from the issue's "What must not break", « Mesurer » on a sketch reads as
//!   before — no test: `measuring.rs` is the net, and this issue changes none
//!   of its tests
//! - from the issue's "What must not break", the section view of a part of
//!   one's own and of an STL reference — no test: `section_view.rs` and
//!   `importing_an_stl_file.rs` are the net, and this issue changes none of
//!   their tests
//! - from the issue's "What must not break", STEP export and its round trip —
//!   no test: `crates/solid/tests/a_part_read_from_step.rs` and
//!   `a_part_written_to_step.rs` are the net, and this issue changes none of
//!   their tests
