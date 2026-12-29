# larissa_sketch — curves, cuts and the crossings of a drawing

Where the circle, the arc and the ellipse, trimming and cutting, resizing, the circle constructions, and the crossings of the drawing and the faces they bound live.
Back to the [crate page](README.md).

| What one is after | File | Way in |
| --- | --- | --- |
| A whole circle, as a centre and a size | `sketch/src/circle.rs` | `Circle`, `Sketch::add_circle`, `live_circles`, `nearest_circle` |
| A piece of a circle, and what keeps it round | `sketch/src/arc.rs` | `Arc`, `Sketch::add_arc`, `arc_sweep`, `arc_polyline`, `arc_equations` |
| Which arc the clicks gathered so far mean | `sketch/src/arc_placing.rs` | `arc_from`, `aimed`, `angle_reference`, `ArcMode` |
| The curve an arc is, and the steps it is drawn as | `sketch/src/arcing.rs` | `ArcDraft`, `sweep_of`, `places_along`, `steps_along`, `bounds_of` |
| An ellipse, laid with its two axes as construction traits, and the stretch of it a cut left | `sketch/src/ellipse.rs` | `Ellipse`, `Sketch::add_ellipse`, `ellipse_draft`, `ellipse_run`, `ellipse_ends`, `place_on_ellipse`, `erase_ellipse` |
| How far an ellipse's axes reach, laid across the curve or out from its centre | `sketch/src/ellipse/axes.rs` | `Sketch::ellipse_draft`, `axis_stands_on_the_centre` |
| The curve an ellipse is: where a turn lands, the nearest place, its box | `sketch/src/ellipsing.rs` | `EllipseDraft`, `through`, `at`, `nearest`, `bounds`, `places` |
| Which ellipse the clicks gathered so far mean, once what was typed has had its say, and which half of it a placement by two ends draws | `sketch/src/ellipse_placing.rs` | `EllipseMode`, `ellipse_aimed`, `ellipse_from`, `Rise`, `rise_of` |
| Where an ellipse crosses a trait, a circle, an arc or another ellipse | `sketch/src/crossing/ellipse.rs` | `where_segment_crosses_ellipse`, `where_circle_crosses_ellipse`, `where_arc_crosses_ellipse`, `where_ellipses_cross` |
| An ellipse, the stretch of it the cuts on its ends leave, and the turns at which the drawing runs through it | `sketch/src/ellipse_edges.rs` | `Oval`, `Sketch::ovals` |
| Taking a stretch out of a trait, and cutting one in two | `sketch/src/trimming.rs` | `Sketch::stretch_at`, `Sketch::trim` → `Trimmed` |
| What a cut of a **trait** carries over to a piece, and what it cannot | `sketch/src/trimming/carrying.rs` | `Sketch::carried_by`, `still_holds`, `still_measured`, `Piece` |
| Taking a stretch out of an arc, a cut on it handed to the piece left at its corner | `sketch/src/trimming/arc.rs` | `Sketch::arc_stretch_at`, `Sketch::trim_arc` → `ArcTrimmed` |
| What a cut of an **arc** carries over — nothing that names an arc names a trait, so the two have no rule in common, and the reach is read on one piece with the other held to it | `sketch/src/trimming/arc_carrying.rs` | `still_holds`, `still_measured`, `Piece` |
| Taking a stretch out of a circle, which leaves one piece and that piece is an arc | `sketch/src/trimming/circle.rs` | `Sketch::circle_stretch_at`, `Sketch::trim_circle` → `CircleTrimmed` |
| Taking a stretch out of an ellipse, which leaves the same ellipse with that stretch gone | `sketch/src/trimming/ellipse.rs` | `Sketch::ellipse_stretch_at`, `Sketch::trim_ellipse` → `EllipseTrimmed` |
| What a cut would take out of the drawing, as against what a tool would lay | `sketch/src/trimming/going.rs` | `Sketch::trim_takes`, `arc_trim_takes`, `circle_trim_takes` → `Going`, `Stretch` |
| Dropping a point where curves cross and cutting each of them in two there | `sketch/src/splitting.rs` | `Sketch::crossing_at` → `Crossing`, `Sketch::split` → `Split` |
| The ways a chamfer says what it takes off a corner: one distance, two, or a distance and an angle | `sketch/src/chamfer.rs` | `Chamfer`, `ChamferMode` |
| How a corner is named — its point, its two sides, or both — and which sides meet at a point: `sides_ending_at` is the one answer, read by `sides_of`, the tool's crowd test and `other_side_at` | `sketch/src/corner.rs` | `Corner`, `Sketch::sides_ending_at`, `Sketch::sides_of`, `Sketch::corners_between`, `Sketch::corner_point`, `Sketch::other_side_at` |

- Laying a fillet or a chamfer as a cut on the sharp corner two sides share — live cuts, groups, a
  corner already cut, a cut handed to the piece a trim or a division leaves at the corner, and taken
  away for good with its corner or a side, what hung on it let go where it stands
  File: `sketch/src/corner_cut.rs`
  Way in: `CornerCut`, `CornerCutId`, `CutShape`, `CutRefused`, `Sketch::cut_corner`,
  `Sketch::cut_corner_at`, `Sketch::corner_named`, `Sketch::live_corner_cuts`,
  `Sketch::cuts_standing_at`, `Sketch::cut_standing_between`, `Sketch::cuts_grouped_with`,
  `Sketch::fresh_cut_group`, `cuts_follow_pieces`, `cuts_lose_what_is_erased`

| What one is after | File | Way in |
| --- | --- | --- |
| What a corner asked for is before it is cut: which one two sides mean, whether it takes the cut, whether two names are of one corner, and the group of cuts it changes in place | `sketch/src/corner_cut/asking.rs` | `Sketch::corner_between`, `refuses_a_chamfer`, `is_there_to_cut`, `is_the_same_corner`, `whole_group_at` |
| What a side of a cut corner is — a trait, an arc or an arc of ellipse — its ends, and the curve it names | `sketch/src/corner_cut/side.rs` | `CutSide`, `CutSide::as_trait`, `both_traits`, `side_ends`, `far_end_of`, `is_erased_side` |

- A fillet on a corner with a curve for a side — an arc or an arc of ellipse: its centre a radius
  off each side towards the angle under half a turn, found by Newton's method and followed out of
  the corner, its radius doubled from one small enough for the tangents alone to place, how much of
  each side it takes, in the side's own measure — drawn as not fitting when no such fillet stands —
  and the largest value a gesture with such a corner can lay, found by halving on a copy of the
  drawing
  File: `sketch/src/corner_cut/curved.rs`
  Way in: `worked_beside_a_curve`, `fillet_between`, `share_by_halving`

| What one is after | File | Way in |
| --- | --- | --- |
| The line or the curve such a side lies on, read in plain numbers for the search and over jets for the solver; and the fillet's places with how they move, from one more step of the search taken over jets | `sketch/src/corner_cut/curved/path.rs`, `sketch/src/corner_cut/curved/places.rs` | `Path`, `Run`, `JetPath`, `places_beside_a_curve` |

- What shows of a side once the cuts on its ends have taken their part — a trait, an arc or the
  stretch of an ellipse — as its two ends the way it runs; a curve side split into the stretch that
  shows and the stretches the cuts hide, each as where it starts and how far round it runs
  File: `sketch/src/corner_cut/showing.rs`
  Way in: `what_shows`, `Stretches`, `Sketch::arc_stretches`, `Sketch::ellipse_stretches`
- What a cut draws, worked out from its corner every time it is read: where it meets each side,
  whether it fits with the cuts at the other ends of its sides, what is left to draw of a side, and
  the largest share of a value that fits
  File: `sketch/src/corner_cut/drawn.rs`
  Way in: `DrawnCut`, `CutCurve`, `PulledEnds`, `Worked`, `Sketch::drawn_cuts`,
  `Sketch::pulled_ends`, `Sketch::visible_part`, `Sketch::visible_ends`, `Sketch::fitting_share_at`
- The side of a corner a click names — a trait, an arc or an arc of ellipse; taking a cut by its
  curve, dragging its corner from afar (`Grip`), the places it offers to snap to, and what
  « Mesurer » reads of it
  File: `sketch/src/corner_cut/picking.rs`
  Way in: `Sketch::nearest_side`, `Sketch::nearest_cut`, `Sketch::point_to_drag_at`,
  `nearest_cut_place`, `places_on_cuts`, `Sketch::cut_before_traits`, `Sketch::read_cut`,
  `Sketch::cut_run`, `Sketch::cut_middle`

| What one is after | File | Way in |
| --- | --- | --- |
| A cut changed in place: a group's new shape, a cut taken off, a chamfer's sides swapped, one cut switched to construction | `sketch/src/corner_cut/changing.rs` | `Sketch::reshape_cuts`, `Sketch::take_cut_off`, `Sketch::swap_cut_sides`, `Sketch::set_cut_construction`, `Sketch::write_cuts_as`, `Sketch::cut_written` |

- The points a cut offers to hang something on — a fillet's centre, where a cut meets each side —
  where they stand, the nearest to a cursor, and each worked out again with how it moves with what
  the cut stands on: the corner, the far ends of the sides, and what a curve side is drawn about
  File: `sketch/src/corner_cut/points.rs`
  Way in: `CutPoint`, `Sketch::cut_point`, `Sketch::cut_points`, `Sketch::nearest_cut_point`,
  `cut_places` → `CutPlaces`
- What hangs on a cut through what the cut goes through: taken off — an end held on its side if it
  lies on it, let go if not — given another shape, its sides swapped, cut again, its side trimmed or
  divided, hung again on the piece left at the corner; and what a point laid on a cut lands on
  File: `sketch/src/corner_cut/hanging.rs`
  Way in: `cut_supports_at`, `onto_cut`, `let_go_of_the_cut`, `keep_what_the_shape_offers`,
  `hand_hung_over`, `rules_hung_on`, `hang_again`

| What one is after | File | Way in |
| --- | --- | --- |
| The rows a point hung on a cut's point, or held on its curve, asks of the solver | `sketch/src/solver/hold_solver/on_a_cut.rs` | `cut_hold_equations` |
| A number carrying its derivative along each coordinate it was worked out from, for a place the solver reads with its gradient | `sketch/src/jet.rs` | `Jet`, `JetPlace` |
| The traits, the cuts and the arcs as the face graph reads them: each trait and arc from where its cuts leave it, the curve of every cut that fits and is not construction, named `CurveId::Corner` | `sketch/src/edges/drawn.rs` | `sides_and_cuts`, `Sketch::name_the_sides_cuts_took` |
| A circle, an arc or an ellipse drawn to another size about its centre | `sketch/src/resizing.rs` | `Curved`, `Sketch::curve_at`, `reach_through`, `resize`, `resize_in_place`, `resize_circle`, `resize_arc`, `resize_ellipse` |
| The five circle constructions, and the ways of drawing one | `sketch/src/construct.rs` | `centre_through`, `centre_touching_two`, `circle_touching_three`, `CircleMode` |
| Where two curves of the drawing cross | `sketch/src/crossing.rs` | `where_segments_cross`, `where_segment_crosses_arc`, `where_arcs_cross`, `where_segment_crosses_circle`, `where_arc_crosses_circle`, `where_circles_cross` |
| A circle, and the turns at which the drawing runs through it | `sketch/src/circle_edges.rs` | `Sketch::rounds`, `Round` |
| The drawing as half-edges a face walk can turn at, cut wherever two curves cross and wherever a point sits on one | `sketch/src/edges.rs` | `Sketch::crossed`, `Sketch::crossings`, `Crossed`, `ArcHalfEdge` |
| Points drawn in one place, taken by that graph as one vertex while the drawing keeps both | `sketch/src/edges/weld.rs` | `welded` |
| One end of a curved piece as the walk reads it: its departing tangent, how hard it bends, the places it draws | `sketch/src/edges/half_edge.rs` | `CurvedHalfEdge`, `Bend` |
| One curve of the drawing as that graph reads it: where it runs, how far along a place stands, the runs it is left as | `sketch/src/edges/curve.rs` | `Curve`, `between`, `pieces` |
| A stretch two curves lie along, entering that graph as the one border it is and named by both, and a circle or an ellipse drawn twice as one loop | `sketch/src/edges/border.rs` | `Borders`, `Loops`, `also_named` |
