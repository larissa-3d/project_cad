# larissa_solid

The matter as a `Body`: extrusion, revolution, fillets and chamfers, sections,
booleans and the exact kernel behind them, and the STEP and STL files a body is
written to and read from. A domain: it takes nothing but `glam` and `serde`, and stays flat. It lives in
`crates/solid/`.

Back to the [index](../README.md).

## Subjects

- [`code_map.md`](code_map.md): read it when the work touches `Body`, the exact kernel, a section, a revolution, a join or a cut, or the numbers of faces and edges.
- [`code_map_blends.md`](code_map_blends.md): read it when the work touches a chamfer or a fillet on a single edge.
- [`code_map_blends_several_edges.md`](code_map_blends_several_edges.md): read it when the work touches a chamfer or a fillet on several edges in one step: begin here, then go on to the second half.
- [`code_map_blends_several_edges_continued.md`](code_map_blends_several_edges_continued.md): read it when the work touches a chamfer or a fillet on several edges in one step: this page goes on from the first half.
- [`code_map_spheres_and_tori.md`](code_map_spheres_and_tori.md): read it when the work touches a sphere, a torus, a round face or its triangles, or a distance between two elements of an exact body.
- [`code_map_surface_meets.md`](code_map_surface_meets.md): read it when the work touches two walls at an angle, a cone pair, a conic or a plane a hair from an edge.
- [`code_map_files.md`](code_map_files.md): read it when the work touches an STL or a STEP file, written or read.
- [`code_map_step_tests.md`](code_map_step_tests.md): read it when looking for the test that holds a part or a form of a STEP file read, or before adding one.

## Subject pages

- [`random_solids_soundness.md`](random_solids_soundness.md): read it to know what every solid the kernel returns must satisfy, and to run a campaign over random solids, read a finding and say where it goes.

[`exact-kernel.md`](../../exact-kernel.md) is the index of the kernel's design, whose pages are listed
below; read [`extrusion.md`](../../extrusion.md) for the drawn area becoming a volume.

## Kernel subject pages

The design and the state of the exact kernel, one page per subject. Read the one you need, not the others:

- [`the_body.md`](the_body.md): read it when the work touches what `Body` holds, how a profile is raised into the exact kernel's solid, a profile whose loops touch at one point, or how the body's surfaces, curves and faces are kept canonical.
- [`free_forms.md`](free_forms.md): read it when the work touches a B-spline surface or curve: how it is held and refused, how its nearest place is proven, how it is read from a STEP file, how a line meets it, how it is drawn, and why no step is taken on a body holding one.
- [`the_volume.md`](the_volume.md): read it when the work touches the exact volume of a body or the area of a face, the gaps of a boundary closed before they are read, or the volume of a body read from a STEP file held against its drawing.
- [`turning.md`](turning.md): read it when the work touches a revolution in the exact kernel: a profile of straight runs and arcs turned about an axis, the cones, spheres and tori it makes, a partial turn, or what a turn declines.
- [`face_and_edge_names.md`](face_and_edge_names.md): read it when a drawing laid on a face, or a step pointing at an edge or a vertex, must find it again after a size changes: the numbering of faces, the names of edges and vertices, and what they do not catch.
- [`chamfer_a_straight_edge.md`](chamfer_a_straight_edge.md): read it when the work touches a chamfer of one straight edge or of several edges of a step: `Body::chamfer`, the cut and the join, corners where edges meet, and what a chamfer declines.
- [`fillet_a_straight_edge.md`](fillet_a_straight_edge.md): read it when the work touches a fillet of one straight edge or of several: `Body::fillet`, the round it lays, the corner it closes, and what it declines.
- [`fill_a_concave_edge.md`](fill_a_concave_edge.md): read it when the work touches the join of a concave edge, a chamfer or a fillet that adds matter, a rib or a slot and their ends, or a fill against a cone, a sphere or a ring.
- [`blend_a_tangent_run.md`](blend_a_tangent_run.md): read it when the work touches a chamfer or a fillet of a closed run of tangent edges, the top of a plate with rounded corners or a pocket's rim: `body/exact/wedge/tangent_run.rs`, how it is read, laid and guarded, and what it declines.
- [`chamfer_and_fillet_a_circular_edge.md`](chamfer_and_fillet_a_circular_edge.md): read it when the work touches a chamfer or a fillet on a circular edge: `body/exact/wedge/circular.rs`, and what it does and declines.
- [`declined_cases.md`](declined_cases.md): read it when a step is a broken step: the reasons the kernel declines (`Declined`), how a panic is caught at `Body`, faces at a slant that never touch, and the revolution of a profile with an ellipse; or when a STEP file is declined for a form it writes: the forms that stay declined, each with its reason.
- [`what_is_left.md`](what_is_left.md): read it to know where the next step of the exact kernel starts: what is left in the order #497 set, and the failures known and still open.
- [`scope.md`](scope.md): read it for the surfaces, the curves and the operations the exact kernel holds, and nothing else.
- [`deciding_once.md`](deciding_once.md): read it when the work touches the one tolerance `EPS`, the rule that each geometric fact is decided once and stored as a symbol, the surface identity (decision 1), or the first half of the relation of a pair of surfaces (decision 2).
- [`deciding_once_continued.md`](deciding_once_continued.md): read it when the work touches how a pair of surfaces is decided apart, touching, tangent or crossing: cones, spheres and tori against surfaces of their axis, a plane at a slant to a wall, two conics.
- [`line_and_point_identity.md`](line_and_point_identity.md): read it when the work touches how the same line coming out of several pairs, a line meeting a cylinder at a double root, or corners within `EPS` are made one.
- [`arcs_and_the_band.md`](arcs_and_the_band.md): read it when the work touches how curves are cut into arcs once pooled, or the band where a plane and a cylinder, or two cylinders, are decided to touch.
- [`walls_a_hair_apart.md`](walls_a_hair_apart.md): read it when the work touches two walls of one radius a hair apart, how the band is laid out, or a wall touching one of two planes a hair apart.
- [`a_plane_a_hair_off_a_wall.md`](a_plane_a_hair_off_a_wall.md): read it when the work touches a plane a hair off square to, or along, the axis of a cylinder, a cone, an elliptic wall, a sphere or a torus, or off parallel to a plane.
- [`a_round_or_an_edge_a_hair_away.md`](a_round_or_an_edge_a_hair_away.md): read it when the work touches a coaxial surface a hair from touching a round (#626), a plane a hair from an edge (#644), or what the kernel derives from the decisions rather than deciding again.
- [`the_boolean.md`](the_boolean.md): read it when the work touches the boolean of two bodies in the exact kernel: the overlay of faces on one surface, the regions kept, the numbered steps of the combine, the lean read unstably.
- [`the_conic_a_plane_cuts.md`](the_conic_a_plane_cuts.md): read it when the work touches the one curve that holds every conic a plane cuts a cylinder or a cone along (#552, `brep/conic.rs`), or what #552 ends with.
- [`the_curve_two_walls_meet.md`](the_curve_two_walls_meet.md): read it when the work touches the curve two cylinders meet along, square to each other or at any angle (#577), or an elliptic wall.
- [`a_cone_against_another_wall.md`](a_cone_against_another_wall.md): read it when the work touches a cone meeting a cylinder, an elliptic wall or a cone of another axis: the curve they meet along, what is declined, and how a cone's face is cut into triangles for it.
- [`triangles.md`](triangles.md): read it when the work touches how a body of the exact kernel is cut into triangles: watertightness, how edges and faces are sampled, cones, conics and elliptic walls.
- [`triangles_on_rounds.md`](triangles_on_rounds.md): read it when the work touches the triangles of a sphere or a torus, the rounds: their sampling, outlines and strips.
- [`triangles_on_spheres.md`](triangles_on_spheres.md): read it when the work touches the triangles of a face of a sphere bounded by a circle of another axis, by the curve a cylinder meets a sphere along, or by a wall touching the sphere along its equator.
- [`triangles_contact.md`](triangles_contact.md): read it when the work touches the triangles where two curved faces face each other closer than a chord's sag: an internal tangency, a near miss.
- [`which_side_a_point_stands_on.md`](which_side_a_point_stands_on.md): read it when the work touches the exact predicates (#585, `orientation.rs`): which side of a line, a plane or a surface a point stands on, by family, and what they do not settle.
- [`how_it_is_held.md`](how_it_is_held.md): read it when the work touches the rules that hold the exact kernel: the harness's line rule and why it does not fit, the table, the campaign and the listing, and the place of the kernel in `crates/solid/src/brep.rs`.

## What must not break

Read [`code-map.md`, The invariants](../../code-map.md#the-invariants), and the rules of
`architecture.rs` as [`AGENTS.md`](../../../AGENTS.md) states them.

## Where the nets are missing

Where the nets are missing: [`code-map.md`, What has no net](../../code-map.md#what-has-no-net); none of the files of this crate is listed there.
