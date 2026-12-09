//! A rule the drawing cannot hold is refused, as a value is, rather than kept
//! untrue.
//!
//! Closes #467.
//! - a rule contradicting a value is refused: the drawing is as it was, and the
//!   history has no new step —
//!   `a_rule_contradicting_a_value_is_refused_and_leaves_no_step`
//! - the message reads « Règle impossible : elle contredit le dessin » — no
//!   test: the sentence is the interface's, held beside it in
//!   `crates/app/src/wording/outcome/tests.rs`
//! - a rule only fixed points stand in the way of still lands —
//!   `a_rule_only_fixed_points_stand_in_the_way_of_still_lands`
//! - a rule the drawing can take still lands, and is recorded —
//!   `a_rule_the_drawing_can_take_lands_and_is_recorded`
//!
//! Closes #1038.
//! - The circle, arc and half-ellipse cases are refused with the drawing
//!   unchanged — `a_circle_s_centre_put_on_its_own_circle_is_refused`,
//!   `an_arc_s_centre_put_on_its_own_arc_is_refused`,
//!   `half_an_ellipse_s_centre_put_on_its_own_curve_is_refused`
//! - The cases above hold in #501's campaign — no test: the campaign lives in
//!   `larissa_sketch`, and the three drawings are held to its rules there, under
//!   the same names, in `crates/sketch/tests/what_random_sketches_found.rs`
//!
//! Closes #1037.
//! - Both kinds of curve refuse the tangency with the drawing unchanged,
//!   whether the radius is typed or not —
//!   `a_tangency_between_an_arc_and_a_trait_through_its_centre_is_refused`,
//!   `a_tangency_between_an_arc_of_free_radius_and_a_trait_through_its_centre_is_refused`,
//!   `a_tangency_between_a_circle_and_a_trait_through_its_centre_is_refused`,
//!   `a_tangency_between_a_circle_of_free_radius_and_a_trait_through_its_centre_is_refused`;
//!   so are the traits the centre is held on or is the middle of —
//!   `a_tangency_between_a_circle_of_free_radius_and_a_trait_its_centre_is_held_on_is_refused`,
//!   `a_tangency_between_a_circle_of_free_radius_and_a_trait_its_centre_is_the_middle_of_is_refused`,
//!   `a_tangency_between_an_arc_of_free_radius_and_a_trait_its_centre_is_held_on_is_refused`,
//!   `a_tangency_between_an_arc_of_free_radius_and_a_trait_its_centre_is_the_middle_of_is_refused`;
//!   and a centre held on a trait its curve was made tangent to first is
//!   refused alike —
//!   `a_circle_s_centre_held_on_a_trait_it_is_tangent_to_is_refused`,
//!   `a_circle_s_centre_made_the_middle_of_a_trait_it_is_tangent_to_is_refused`,
//!   `an_arc_s_centre_held_on_a_trait_it_is_tangent_to_is_refused`,
//!   `an_arc_s_centre_made_the_middle_of_a_trait_it_is_tangent_to_is_refused`;
//!   half an ellipse is refused alike —
//!   `a_tangency_between_half_an_ellipse_and_a_trait_through_its_centre_is_refused`;
//!   and a trait merely crossing the centre, nothing holding the centre on it,
//!   still takes the tangency —
//!   `a_tangency_between_a_circle_and_a_trait_merely_crossing_its_centre_lands`,
//!   `a_tangency_between_an_arc_and_a_trait_merely_crossing_its_centre_lands`
//! - The cases above hold in #501's campaign — no test: the campaign lives in
//!   `larissa_sketch`, and the drawings are held to its rules there, under the
//!   same names, in `crates/sketch/tests/what_random_sketches_found.rs`
//!
//! Closes #1042.
//! - The three cases are refused with the drawing unchanged —
//!   `a_trait_given_a_horizontal_value_is_not_turned_vertical`,
//!   `an_ellipse_given_a_horizontal_value_across_its_axis_is_not_turned`,
//!   `a_trait_given_a_vertical_value_is_not_turned_square_to_a_vertical_one`;
//!   the same rules with no value against them still land —
//!   `a_trait_with_no_value_is_turned_vertical`,
//!   `a_trait_given_a_vertical_value_is_still_made_vertical`,
//!   `an_ellipse_with_no_value_is_turned`,
//!   `a_trait_with_no_value_is_turned_square_to_a_vertical_one`;
//!   and two points a horizontal value holds apart are not made one —
//!   `two_points_a_horizontal_value_holds_apart_are_not_made_one`
//! - The cases above hold in #501's campaign — no test: the campaign lives in
//!   `larissa_sketch`, and the trait, the half-ellipse and the perpendicular
//!   drawings it found are held to its rules there, in
//!   `crates/sketch/tests/what_random_sketches_found.rs`
//!
//! Closes #1036.
//! - That join returns false and the drawing is as it was —
//!   `a_corner_a_distance_holds_apart_from_the_origin_is_not_made_one_with_it`;
//!   so it does for any two points a distance holds apart —
//!   `two_free_points_a_distance_holds_apart_are_not_made_one`; the join
//!   itself is held at the sketch's level under the same names, with the
//!   horizontal value beside them, in
//!   `crates/sketch/src/sketch/merging/tests.rs`; so is what the refusal
//!   leaves alone — two points with nothing between them, a read-out distance
//!   between them, and a distance elsewhere in the drawing do not keep them
//!   apart
//! - The case above holds in #501's campaign — no test: the campaign lives in
//!   `larissa_sketch`, and the drawing is held to its rules there, in
//!   `crates/sketch/tests/what_random_sketches_found.rs`
//!
//! Closes #1044.
//! - The rule is refused with the drawing unchanged —
//!   `collinear_between_two_equal_sides_an_angle_holds_apart_is_refused`;
//!   so is the same rule with no « Égalité » between the two sides —
//!   `collinear_between_two_sides_an_angle_holds_apart_is_refused`; and two
//!   equal sides no angle holds apart still become collinear, both keeping
//!   their length — `collinear_between_two_equal_sides_no_angle_holds_apart_lands`
//! - The case above holds in #501's campaign — no test: the campaign lives in
//!   `larissa_sketch`, and the drawing is held to its rules there, under the same
//!   name, in `crates/sketch/tests/what_random_sketches_found.rs`
//!
//! Closes #1054.
//! - The three cases are refused with the drawing unchanged —
//!   `a_point_a_value_holds_off_a_trait_is_not_put_on_it`,
//!   `a_point_a_value_holds_off_a_trait_is_not_made_its_middle`,
//!   `a_trait_a_value_holds_off_a_point_is_not_made_collinear_through_it`
//! - The same rules without a value standing against them still land —
//!   `a_free_point_is_put_on_a_trait`,
//!   `a_free_point_is_made_a_trait_s_middle`,
//!   `a_trait_is_made_collinear_through_a_free_point`
//! - Also: the merge above is refused with the drawing unchanged —
//!   `a_point_a_value_holds_off_a_trait_is_not_made_one_with_its_end`
//!
//! Closes #1043.
//! - The merge is refused or the half-ellipse goes; no area appears — as for an
//!   arc: refused while a length typed on either of its axes holds its size,
//!   so that no value typed vanishes, for either end and either click order —
//!   `half_an_ellipse_s_end_made_one_with_its_centre_is_refused_while_its_axis_length_is_typed`;
//!   the same with half an ellipse a trim left between the ends of its second
//!   axis, that axis's length typed —
//!   `half_an_ellipse_a_trim_left_on_its_second_axis_is_refused_while_its_height_is_typed`;
//!   with no value, the issue's case, it goes, held in `two_points_made_one.rs`
//! - The cases above hold in #501's campaign — no test: the campaign lives in
//!   `larissa_sketch`, and the drawing is held to its rules there, in
//!   `crates/sketch/tests/what_random_sketches_found.rs`
//!
//! Closes #1060.
//! - A rule that would shrink a side of a typed angle between two traits to
//!   nothing is refused with the drawing unchanged —
//!   `collinear_between_two_traits_an_angle_holds_apart_is_refused`
//! - The same for an angle typed to an axis —
//!   `collinear_between_an_upright_trait_and_one_typed_slanted_to_an_axis_is_refused`
//! - No test reaches these two equations' collapse today: the first step is to
//!   find a gesture that does — no test: it is the search that found the two
//!   gestures above, « Colinéaire » between the angle's two traits
//! - Also, from the review of #1044: the length under which the three angle
//!   equations give up scales with the drawing, rather than being an absolute
//!   1e-6 — `an_angle_at_a_corner_follows_on_a_drawing_a_million_times_smaller`,
//!   `an_angle_between_two_traits_follows_on_a_drawing_a_million_times_smaller`,
//!   `an_angle_to_an_axis_holds_on_a_drawing_a_million_times_smaller`
//!
//! Closes #1063.
//! - Joining the two ends of an arc of ellipse with a length typed on an axis
//!   is refused with the drawing unchanged, the length typed on the first axis
//!   or on the second, either end clicked first —
//!   `an_arc_of_ellipse_whose_two_ends_are_made_one_is_refused_while_its_axis_length_is_typed`
//! - With no value, the arc of ellipse still goes — no test: a merge that
//!   lands is held beside the other merges, in `two_points_made_one.rs`
//!
//! Closes #1072.
//! - The decision is written here — no test: it is the issue's comment of
//!   2026-11-20, one guard after every solve
//! - The five cases above hold in #501's campaign: a rule whose solution
//!   would shrink a circle or an arc to nothing is refused with the drawing
//!   as it was, as seed 30000491 lays it —
//!   `a_tangency_between_a_circle_and_the_axis_of_an_ellipse_of_the_same_centre_is_refused`,
//!   `a_tangency_between_an_arc_and_the_axis_of_an_ellipse_of_the_same_centre_is_refused`;
//!   so are the « Tangente » to a free trait ending at the circle's centre of
//!   seed 30001541 and the « Colinéaire » of seed 30005567 that brings a trait
//!   already tangent to a circle through its centre, laid as the seeds lay
//!   them —
//!   `a_tangency_to_a_trait_from_a_rim_point_straight_above_or_below_the_centre_is_refused`,
//!   `collinear_bringing_a_trait_tangent_to_a_circle_through_its_centre_is_refused`;
//!   the campaign's own cases are held in `larissa_sketch`, in
//!   `crates/sketch/tests/what_random_sketches_found.rs`, and the merges of
//!   seeds 30005683 and 31000310 at the sketch's level in
//!   `crates/sketch/tests/a_curve_is_never_shrunk_to_nothing.rs`. Only a
//!   curve the solve brings down is refused: one drawn tiny by its own step,
//!   under what the drawing reads as nothing, does not stop a rule laid
//!   elsewhere, nor its replay when the part is opened again —
//!   `a_rule_elsewhere_still_lands_beside_a_circle_drawn_tiny`,
//!   `a_rule_elsewhere_still_lands_beside_an_arc_drawn_tiny`
//! - The drag of seed 31000310 stops short — no test: a drag is the sketch's,
//!   held in `larissa_sketch`
//! - The 88 seeds no longer shrink a curve to nothing — no test: it is a
//!   measurement over #501's campaign once the guard is in, not a test the
//!   gate can hold
//!
//! Closes #1081.
//! - The two seeds above land with the radius kept, and the two tests named
//!   above are turned to say so — no test: neither seed has a solution that
//!   keeps the radius, so both stay refused and become the guard that a truly
//!   impossible case still is. In 30000491 the ellipse's axis is halved by its
//!   centre, which is the circle's, so its line lies at no distance from the
//!   centre whatever moves. In 30001541 the trait's end is the circle's own
//!   rim point; a line through a rim point touches the circle only square to
//!   the radius there, which is upright, so the trait must lie flat on U and
//!   the upright trait from the origin collapses —
//!   `a_tangency_between_a_circle_and_the_axis_of_an_ellipse_of_the_same_centre_is_refused`,
//!   `a_tangency_to_a_trait_from_a_rim_point_straight_above_or_below_the_centre_is_refused`
//! - Every other test of #1072 stays green — no test: the gate runs them
//! - Rescoped (2026-12-06): where a trait merely ends at the circle's centre,
//!   held on nothing there, the trait moves away and the radius stays as
//!   drawn — `a_tangency_to_a_trait_merely_ending_at_the_circle_s_centre_moves_the_trait_away`;
//!   so it does as the app lays it, the centre clicked on V keeping the
//!   cursor's height a hair above the corner, and with the gap a thousandth of
//!   the radius, the move not tied to the solver's tolerances —
//!   `a_tangency_to_a_trait_ending_a_hair_off_the_circle_s_centre_moves_the_trait_away`,
//!   `a_tangency_to_a_trait_ending_a_thousandth_of_the_radius_off_the_circle_s_centre_moves_the_trait_away`;
//!   picked the trait first, that trait drawn out from the centre to its
//!   foot, the tangency is refused with nothing moved, as before the fix, or
//!   lands with the radius kept, never a shrunk circle kept as a step; the
//!   same trait drawn from its foot in to the centre is not held here —
//!   `a_tangency_picked_trait_first_to_a_trait_drawn_out_from_the_circle_s_centre_never_shrinks_the_circle`;
//!   and a tangency that landed before lands as it did, so that a part opened
//!   again replays to the same drawing — reversed by #1160: it lands with
//!   the radius kept, and a part saved before replays differently —
//!   `a_tangency_to_a_trait_through_a_free_circle_s_centre_lands_with_the_radius_kept_in_every_click_order_and_direction`
//! - Also, pinning what already held before the fix: a free trait from a point
//!   laid on the centre, the simpler drawing the issue cites, moves away —
//!   `a_tangency_to_a_free_trait_from_a_point_on_the_circle_s_centre_moves_the_trait_away`;
//!   and a circle whose centre only stands on an ellipse's moves off its axis —
//!   `a_tangency_between_a_circle_and_the_axis_of_an_ellipse_standing_on_its_centre_lands`
//!
//! Closes #1159.
//! - The drawing above, after « Parallèle », has its point on the circle
//!   within the solver's tolerance, or the rule is refused —
//!   `parallel_to_v_brings_a_point_held_on_a_circle_onto_its_rim_without_collapsing_the_circle`
//! - A solve never reports `Solved` while a hold on a circle is untrue —
//!   `a_solve_never_reports_solved_while_a_point_held_on_a_circle_sits_at_its_centre`
//!
//! Closes #1160.
//! - A decision is taken among the above — no test: option 1, the issue's
//!   comment of 2026-12-06; the radius is held while a « Tangente » lands, in
//!   both click orders, the trait or the centre moves, and the rule is refused
//!   when nothing else can. Every other rule is #1165's
//! - The drawings above land or are refused as it says, in both click orders
//!   and both drawing directions: #1081's drawing, the second trait drawn foot
//!   to corner or corner to foot, lands with r 3 and the tangency true, the
//!   trait able to move —
//!   `a_tangency_to_a_trait_ending_at_the_circle_s_centre_lands_with_the_radius_kept_in_every_click_order_and_direction`;
//!   a trait whose two ends are held on U and a circle of radius 5 whose
//!   centre is held on U are refused, the centre merely drawn on U lands with
//!   r 5 —
//!   `a_tangency_between_a_trait_held_on_u_and_a_circle_whose_centre_is_held_on_u_is_refused_in_every_click_order_and_direction`,
//!   `a_tangency_between_a_trait_held_on_u_and_a_circle_merely_centred_on_u_lands_with_the_radius_kept_in_every_click_order_and_direction`;
//!   a trait through the centre of a free circle r 25, of the same circle
//!   fixed, and of an arc r 25, lands with r 25 —
//!   `a_tangency_to_a_trait_through_a_free_circle_s_centre_lands_with_the_radius_kept_in_every_click_order_and_direction`,
//!   `a_tangency_to_a_trait_through_a_fixed_circle_s_centre_lands_with_the_radius_kept_in_every_click_order_and_direction`,
//!   `a_tangency_to_a_trait_through_an_arc_s_centre_lands_with_the_radius_kept_in_every_click_order_and_direction`
//! - Also, from the review: an arc whose start ends a trait typed 25 long
//!   lands in both click orders with its radius, the tangency and the typed
//!   length kept, whether the free trait passes above the arc or through its
//!   centre —
//!   `a_tangency_to_an_arc_tied_to_a_trait_of_typed_length_lands_with_the_radius_and_the_length_kept_in_every_click_order_and_direction`
//! - Also, from the review: where only the radius or what is fixed could move,
//!   the tangency is refused with the drawing unchanged and nothing fixed
//!   turned, in both click orders — a fixed circle r 5 and a fixed trait 18
//!   from its centre —
//!   `a_tangency_between_a_fixed_circle_and_a_fixed_trait_off_its_rim_is_refused_in_every_click_order_and_direction`;
//!   a circle r 10 tangent to a fixed line and a second fixed line 30 from it —
//!   `a_tangency_to_a_second_fixed_line_too_far_from_the_first_is_refused_in_every_click_order_and_direction`
//! - Also, from the review: a tangency laid from nowhere, as the circle tool's
//!   two- and three-tangent modes lay theirs, is out of this issue and still
//!   shares the gap with the radius as on `main` —
//!   `a_tangency_the_circle_tool_lays_shares_the_gap_with_the_radius_as_it_always_has`
//! - Also, from the review: a slot of two arcs r 10 joined by two traits, made
//!   tangent at its near arc to a free trait, lands in both click orders with
//!   both arcs' radii and both traits' lengths kept, the far arc's radius free
//!   or typed; picked trait first, the rule is kept as laid from the trait, so
//!   that a replay takes the same path —
//!   `a_tangency_to_one_arc_of_a_slot_lands_with_both_radii_and_both_sides_kept_in_every_click_order_and_direction`,
//!   `a_tangency_to_one_arc_of_a_slot_whose_far_radius_is_typed_lands_with_both_radii_and_both_sides_kept_in_every_click_order_and_direction`
//! - Also, from the review: the same slot tied to the outside lands in both
//!   click orders with both radii, both sides, the tangency and the tie
//!   kept — the slot already tangent to a free circle beside it —
//!   `a_tangency_to_one_arc_of_a_slot_already_tangent_to_a_circle_lands_in_every_click_order_and_direction`;
//!   a distance typed from a corner of the slot to a free point —
//!   `a_tangency_to_one_arc_of_a_slot_held_at_a_typed_distance_from_a_point_lands_in_every_click_order_and_direction`;
//!   a trait of typed length from the origin to a corner of the slot —
//!   `a_tangency_to_one_arc_of_a_slot_tied_to_the_origin_by_a_typed_trait_lands_in_every_click_order_and_direction`
//! - Also, from the review: a full ellipse with a free trait through its
//!   centre, picked trait first, lands as it does picked ellipse first — the
//!   ellipse as drawn and the trait brought to touch it, the rule kept as laid
//!   from the trait —
//!   `a_tangency_picked_trait_first_to_an_ellipse_a_trait_crosses_through_its_centre_lands_with_the_ellipse_as_drawn`
//! - Also, from the review: an arc whose circle a trait cuts a fifth of the
//!   radius off its centre lands in both click orders and both directions
//!   with its radius kept and on the side of the trait it was drawn on, the
//!   arc free or fixed —
//!   `a_tangency_to_a_trait_cutting_an_arc_off_its_centre_keeps_the_arc_on_the_side_it_was_drawn_on`
//! - Also, from the review: a tangency never turns or moves a fixed element,
//!   even with the radius typed, and is refused with the drawing unchanged —
//!   a fixed circle of typed diameter and a fixed trait 1 off its rim —
//!   `a_tangency_between_a_fixed_circle_of_typed_diameter_and_a_fixed_trait_off_its_rim_is_refused_in_every_click_order_and_direction`;
//!   a fixed circle of typed diameter and a level trait of typed length from a
//!   fixed point —
//!   `a_tangency_between_a_fixed_circle_of_typed_diameter_and_a_level_trait_from_a_fixed_point_is_refused_in_every_click_order_and_direction`
//!
//! Closes #1163.
//! - #1159's drawing with an arc in place of the circle, after « Parallèle »,
//!   has its point on the arc within the solver's tolerance, or the rule is
//!   refused —
//!   `parallel_to_v_brings_a_point_held_on_an_arc_onto_its_curve_without_collapsing_the_arc`
//! - A solve never reports `Solved` while a hold on an arc or an ellipse is
//!   untrue, the point laid at the curve's centre — an ellipse whose first
//!   axis ends on the origin, held on it, its centre then put on the axis
//!   across, is refused with the drawing unchanged or keeps the origin on its
//!   curve —
//!   `the_centre_of_an_ellipse_through_the_origin_put_on_the_axis_across_is_refused_or_keeps_the_origin_on_it`;
//!   the solve itself is held at the sketch's level, for a free point and for
//!   the fixed origin on an arc and on an ellipse, in
//!   `crates/sketch/src/solver/hold_solver/tests.rs`
//!
//! Closes #1167.
//! - The drawing above lands in both click orders with the arc's radius 10
//!   kept and the tangency true — the trait fixed —
//!   `a_tangency_to_the_rounded_corner_of_a_free_outline_against_a_fixed_trait_lands_with_the_radius_kept_in_every_click_order_and_direction`;
//!   the trait of a typed length standing on a fixed foot, held upright so
//!   that, like the fixed one, it cannot move —
//!   `a_tangency_to_the_rounded_corner_of_a_free_outline_against_an_upright_of_typed_length_on_a_fixed_foot_lands_with_the_radius_kept_in_every_click_order_and_direction`;
//!   left free to turn about its foot it already lands, the trait turning,
//!   and keeps landing —
//!   `a_tangency_to_the_rounded_corner_of_a_free_outline_against_a_trait_of_typed_length_free_to_turn_on_a_fixed_foot_lands_with_the_radius_kept_in_every_click_order_and_direction`
//! - The tests of #1160 stay green — no test: they are the ones above, under
//!   `Closes #1160.`, and the gate runs them
//! - Also, from the review: a tangency never lands an arc with its sweep
//!   turned — it lands with the arc's sweep as drawn, or it is refused with
//!   the drawing unchanged; the three tests above hold the sweep, and the same
//!   outline with its sides held along the axes and its bottom left corner
//!   fixed, against the fixed trait or the upright of typed length, is held
//!   in both click orders and directions —
//!   `a_tangency_to_the_rounded_corner_of_a_squared_outline_on_a_fixed_corner_never_turns_the_arc_s_sweep_in_every_click_order_and_direction`
//! - Also, from the mutants: the same free outline against a fixed trait
//!   turned 30° off the upright, so that the arc comes to it across both
//!   axes, lands in both click orders and directions with the radius 10, the
//!   tangency and the sweep kept and the trait unmoved —
//!   `a_tangency_to_the_rounded_corner_of_a_free_outline_against_a_fixed_trait_aslant_lands_with_the_radius_and_the_sweep_kept_in_every_click_order_and_direction`
//! - Added on reopening (2026-12-07): the drawing above, built with the app's
//!   own tools (corner rules included), lands in both click orders with the
//!   arc's radius 20 kept and the tangency true — the outline moved about 20
//!   to the right — or is refused if nothing else can move. Nothing in the
//!   outline is fixed, so it lands; it may turn a little, as the comment of
//!   2026-12-07 decides, its sides keeping their lengths and their right
//!   angles and the arc its sweep —
//!   `a_tangency_to_the_rounded_corner_of_the_outline_the_tools_draw_against_a_fixed_trait_lands_with_the_radius_the_sides_and_the_right_angles_kept_in_both_click_orders`
//! - Added on reopening: the test drives that drawing through the tools, or
//!   replays the exact ops they record, not a clean-room outline — the test
//!   above replays the operations the « Ligne » and « Arc » tools record, the
//!   three « Perpendiculaire » included; the tools themselves are driven in
//!   `crates/app/tests/laying_a_tangency.rs` —
//!   `a_tangency_to_the_rounded_corner_of_the_outline_the_tools_draw_against_a_fixed_trait_lands_with_the_radius_the_sides_and_the_right_angles_kept_in_both_click_orders`
//!
//! Closes #1170.
//! - The ellipses slid to 1e-3, 1e-6 and 1e-9 from the fixed origin come out
//!   `Solved` with the origin on the ellipse and the axes within a small
//!   factor of their drawn length — no test: it is a solve with no rule laid,
//!   held at the sketch's level in `crates/sketch/src/solver/hold_solver/tests.rs`
//! - The axis-aligned ellipse with its centre laid on V lands with the origin
//!   on the ellipse — the rule landing, not refused, along U with its centre on
//!   V and upright with its centre on U, its axes as drawn, to a millionth,
//!   as « What it should do » asks —
//!   `the_centre_of_an_ellipse_through_the_origin_put_on_the_axis_across_lands_with_the_origin_on_it`
//!
//! Closes #1179.
//! - The drawing above lands in both click orders, the trait's end on the rim
//!   and tangent there, with the radius 60 kept —
//!   `a_tangency_to_a_trait_whose_end_is_held_on_the_circle_s_rim_lands_touching_at_that_end_in_both_click_orders`
//! - The test drives the drawing through the tools, or replays the ops they
//!   record — no test: it is how the test above is written, replaying the ops
//!   « Cercle » and « Ligne » record, the trait's end held on the rim
//! - Also, from the review: the same drawing with « Fixe » on the circle and
//!   on the trait, nothing left to move, is refused in both click orders with
//!   the drawing unchanged —
//!   `a_tangency_to_a_fixed_trait_whose_end_is_held_on_the_rim_of_a_fixed_circle_is_refused_in_both_click_orders`

use glam::DVec2;
use larissa_part::{DimensionOutcome, Operation, Outcome, PartDocument, PartState, PointRef};
use larissa_sketch::{
    Along, AxisToward, Constraint, DimensionTarget, Element, EllipseId, LengthOutcome, PointId,
    Rule, RuleIntent, RulePick, SegmentId, Sketch, SketchAxis, Support, Toward, WorkPlane,
    rule_intent,
};

/// Two traits apart, 50 and 80 long, both typed.
fn two_typed_traits() -> PartDocument {
    let mut document = PartDocument::new("part", chrono::Utc::now());
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    for (start, end) in [
        (DVec2::new(10.0, 10.0), DVec2::new(60.0, 10.0)),
        (DVec2::new(10.0, 40.0), DVec2::new(90.0, 40.0)),
    ] {
        document.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::New(start),
            end: PointRef::New(end),
            construction: false,
        });
    }
    for (side, value) in [(SegmentId(0), 50.0), (SegmentId(1), 80.0)] {
        document.apply(Operation::SetDimension {
            sketch: 0,
            target: DimensionTarget::Length(side),
            value: value.into(),
            placement: None,
        });
    }
    document
}

fn steps(document: &PartDocument) -> usize {
    document.history.applied_operations().len()
}

#[test]
fn a_rule_contradicting_a_value_is_refused_and_leaves_no_step() {
    let mut document = two_typed_traits();
    let before = document.sketches()[0].clone();
    let recorded = steps(&document);
    let equal = Constraint::Equal {
        first: SegmentId(0),
        second: SegmentId(1),
    };

    let outcome = document.apply(Operation::Constrain {
        sketch: 0,
        constraint: equal,
    });

    assert_eq!(outcome, Some(Outcome::RuleRefused));
    let sketch = &document.sketches()[0];
    assert!(!sketch.carries(equal), "the rule is not kept");
    assert!(
        sketch
            .points()
            .iter()
            .zip(before.points())
            .all(|(now, was)| now.distance(*was) < 1e-9),
        "nothing about the drawing moved"
    );
    assert_eq!(steps(&document), recorded, "the history has no new step");
}

#[test]
fn a_rule_only_fixed_points_stand_in_the_way_of_still_lands() {
    let mut document = two_typed_traits();
    document.apply(Operation::Constrain {
        sketch: 0,
        constraint: Constraint::Fixed {
            element: Element::Segment(SegmentId(0)),
        },
    });
    let along = Constraint::AxisCollinear {
        segment: SegmentId(0),
        axis: SketchAxis::U,
    };

    let outcome = document.apply(Operation::Constrain {
        sketch: 0,
        constraint: along,
    });

    assert_eq!(outcome, None, "nothing to say: the rule holds");
    let sketch = &document.sketches()[0];
    assert!(sketch.carries(along));
    let (start, end) = sketch.endpoints(SegmentId(0));
    assert!(
        start.y.abs() < 1e-3 && end.y.abs() < 1e-3,
        "the fixed trait came onto the axis: {start} to {end}"
    );
}

#[test]
fn a_rule_the_drawing_can_take_lands_and_is_recorded() {
    let mut document = two_typed_traits();
    let recorded = steps(&document);
    let parallel = Constraint::Parallel {
        first: SegmentId(0),
        second: SegmentId(1),
    };

    let outcome = document.apply(Operation::Constrain {
        sketch: 0,
        constraint: parallel,
    });

    assert_eq!(outcome, None);
    assert!(document.sketches()[0].carries(parallel));
    assert_eq!(steps(&document), recorded + 1, "the rule is a step");
}

fn a_blank_sketch() -> PartDocument {
    let mut document = PartDocument::new("part", chrono::Utc::now());
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document
}

fn centre_put_on_its_own_curve_is_refused(document: PartDocument, curve: Element) {
    let sketch = &document.sketches()[0];
    let centre: PointId = match curve {
        Element::Circle(circle) => sketch.circles()[circle.0].center,
        Element::Arc(arc) => sketch.arcs()[arc.0].center,
        Element::Ellipse(ellipse) => sketch.ellipses()[ellipse.0].center,
        other => panic!("not a curve: {other:?}"),
    };
    let picks = [
        RulePick::Element(Element::Point(centre)),
        RulePick::Element(curve),
    ];
    let rule = the_rule(&document, Rule::Coincident, &picks);
    refused_with_the_drawing_unchanged(document, rule, Some(curve));
}

fn the_rule(document: &PartDocument, rule: Rule, picks: &[RulePick]) -> Constraint {
    match rule_intent(rule, picks, &document.sketches()[0]) {
        Some(RuleIntent::Constrain(rule)) => rule,
        other => panic!("the tool offers no rule for {picks:?}: {other:?}"),
    }
}

fn landed(document: &mut PartDocument, rule: Rule, picks: &[RulePick]) {
    let rule = the_rule(document, rule, picks);
    let recorded = steps(document);

    let outcome = document.apply(Operation::Constrain {
        sketch: 0,
        constraint: rule,
    });

    assert_eq!(outcome, None, "{rule:?} was refused");
    assert!(document.sketches()[0].carries(rule), "the rule is kept");
    assert_eq!(steps(document), recorded + 1, "the rule is a step");
}

#[test]
fn a_circle_s_centre_put_on_its_own_circle_is_refused() {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::New(DVec2::new(20.0, 15.0)),
        radius: 25.0,
        rim: Vec::new(),
        construction: false,
    });

    centre_put_on_its_own_curve_is_refused(document, Element::Circle(larissa_sketch::CircleId(0)));
}

#[test]
fn an_arc_s_centre_put_on_its_own_arc_is_refused() {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddArc {
        sketch: 0,
        center: PointRef::New(DVec2::new(20.0, 15.0)),
        start: PointRef::New(DVec2::new(45.0, 15.0)),
        end: PointRef::New(DVec2::new(20.0, 40.0)),
        construction: false,
    });

    centre_put_on_its_own_curve_is_refused(document, Element::Arc(larissa_sketch::ArcId(0)));
}

#[test]
fn half_an_ellipse_s_centre_put_on_its_own_curve_is_refused() {
    let mut document = a_blank_sketch();
    let centre = PointRef::New(DVec2::new(20.0, 0.0));
    let (left, right) = (
        PointRef::New(DVec2::new(0.0, 0.0)),
        PointRef::New(DVec2::new(40.0, 0.0)),
    );
    document.apply(Operation::AddEllipse {
        sketch: 0,
        center: centre.clone(),
        first: [left.clone(), right.clone()],
        second: [centre, PointRef::New(DVec2::new(20.0, 15.0))],
        construction: false,
        drawn: Some([right, left]),
    });

    centre_put_on_its_own_curve_is_refused(
        document,
        Element::Ellipse(larissa_sketch::EllipseId(0)),
    );
}

/// A circle of radius 25 about (20, 15), and a trait starting on its centre,
/// the radius typed when `typed`.
fn a_circle_and_a_trait_from_its_centre(typed: bool) -> PartDocument {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::New(DVec2::new(20.0, 15.0)),
        radius: 25.0,
        rim: Vec::new(),
        construction: false,
    });
    let centre = document.sketches()[0].circles()[0].center;
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::Existing(centre),
        end: PointRef::New(DVec2::new(60.0, 45.0)),
        construction: false,
    });
    if typed {
        document.apply(Operation::SetDimension {
            sketch: 0,
            target: DimensionTarget::Radius(larissa_sketch::CircleId(0)),
            value: 25.0.into(),
            placement: None,
        });
    }
    document
}

/// An arc of radius 25 about (20, 15), a quarter turn from (45, 15), and a
/// trait starting on its centre, the radius typed when `typed`.
fn an_arc_and_a_trait_from_its_centre(typed: bool) -> PartDocument {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddArc {
        sketch: 0,
        center: PointRef::New(DVec2::new(20.0, 15.0)),
        start: PointRef::New(DVec2::new(45.0, 15.0)),
        end: PointRef::New(DVec2::new(20.0, 40.0)),
        construction: false,
    });
    let centre = document.sketches()[0].arcs()[0].center;
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::Existing(centre),
        end: PointRef::New(DVec2::new(60.0, 45.0)),
        construction: false,
    });
    if typed {
        document.apply(Operation::SetDimension {
            sketch: 0,
            target: DimensionTarget::ArcRadius(larissa_sketch::ArcId(0)),
            value: 25.0.into(),
            placement: None,
        });
    }
    document
}

fn size_of(document: &PartDocument, curve: Element) -> f64 {
    let sketch = &document.sketches()[0];
    match curve {
        Element::Circle(circle) => sketch.circle(circle).radius,
        Element::Arc(arc) => sketch.arc_radius(arc),
        Element::Ellipse(ellipse) => {
            let (from, to) = sketch.endpoints(sketch.ellipses()[ellipse.0].first);
            from.distance(to)
        }
        other => panic!("not a curve: {other:?}"),
    }
}

fn tangency_through_the_centre_is_refused(document: PartDocument, curve: Element) {
    let sketch = &document.sketches()[0];
    let picks = [
        RulePick::Element(Element::Segment(last_trait(sketch))),
        RulePick::Element(curve),
    ];
    let Some(RuleIntent::Constrain(rule)) = rule_intent(Rule::Tangent, &picks, sketch) else {
        panic!("the tool offers no tangency for a trait and a curve");
    };
    refused_with_the_drawing_unchanged(document, rule, Some(curve));
}

/// `rule` refused, and nothing of the drawing touched: its rules, its values,
/// its points, the size of `curve` when one is named, and the history.
fn refused_with_the_drawing_unchanged(
    document: PartDocument,
    rule: Constraint,
    curve: Option<Element>,
) {
    let constrain = Operation::Constrain {
        sketch: 0,
        constraint: rule,
    };
    let document = step_refused_with_the_drawing_unchanged(document, constrain, curve);
    assert!(
        !document.sketches()[0].carries(rule),
        "the rule is not kept"
    );
}

fn step_refused_with_the_drawing_unchanged(
    mut document: PartDocument,
    step: Operation,
    curve: Option<Element>,
) -> PartDocument {
    let before = document.sketches()[0].clone();
    let size = curve.map(|curve| size_of(&document, curve));
    let recorded = steps(&document);
    let tried = format!("{step:?}");

    let outcome = document.apply(step);

    assert_eq!(
        outcome,
        Some(Outcome::RuleRefused),
        "{tried} was laid, the curve's size now {:?}",
        curve.map(|curve| size_of(&document, curve))
    );
    let sketch = &document.sketches()[0];
    assert_eq!(
        sketch.constraints(),
        before.constraints(),
        "the rules are as they were"
    );
    assert!(
        sketch
            .dimensions()
            .iter()
            .map(|dimension| (dimension.target, dimension.value))
            .eq(before
                .dimensions()
                .iter()
                .map(|dimension| (dimension.target, dimension.value))),
        "the values are as they were"
    );
    assert_eq!(sketch.points().len(), before.points().len());
    assert!(
        sketch
            .points()
            .iter()
            .zip(before.points())
            .all(|(now, was)| now.distance(*was) < 1e-9),
        "nothing about the drawing moved"
    );
    if let (Some(curve), Some(size)) = (curve, size) {
        assert!(
            (size_of(&document, curve) - size).abs() < 1e-9,
            "the curve's size stays {size}, got {}",
            size_of(&document, curve)
        );
    }
    assert_eq!(steps(&document), recorded, "the history has no new step");
    document
}

#[test]
fn a_tangency_between_an_arc_and_a_trait_through_its_centre_is_refused() {
    tangency_through_the_centre_is_refused(
        an_arc_and_a_trait_from_its_centre(true),
        Element::Arc(larissa_sketch::ArcId(0)),
    );
}

#[test]
fn a_tangency_between_an_arc_of_free_radius_and_a_trait_through_its_centre_is_refused() {
    tangency_through_the_centre_is_refused(
        an_arc_and_a_trait_from_its_centre(false),
        Element::Arc(larissa_sketch::ArcId(0)),
    );
}

#[test]
fn a_tangency_between_a_circle_and_a_trait_through_its_centre_is_refused() {
    tangency_through_the_centre_is_refused(
        a_circle_and_a_trait_from_its_centre(true),
        Element::Circle(larissa_sketch::CircleId(0)),
    );
}

#[test]
fn a_tangency_between_a_circle_of_free_radius_and_a_trait_through_its_centre_is_refused() {
    tangency_through_the_centre_is_refused(
        a_circle_and_a_trait_from_its_centre(false),
        Element::Circle(larissa_sketch::CircleId(0)),
    );
}

fn last_trait(sketch: &larissa_sketch::Sketch) -> SegmentId {
    SegmentId(sketch.segments().len() - 1)
}

#[test]
fn a_tangency_between_half_an_ellipse_and_a_trait_through_its_centre_is_refused() {
    let mut document = a_blank_sketch();
    let centre = PointRef::New(DVec2::new(20.0, 0.0));
    let (left, right) = (
        PointRef::New(DVec2::new(0.0, 0.0)),
        PointRef::New(DVec2::new(40.0, 0.0)),
    );
    document.apply(Operation::AddEllipse {
        sketch: 0,
        center: centre.clone(),
        first: [left.clone(), right.clone()],
        second: [centre, PointRef::New(DVec2::new(20.0, 15.0))],
        construction: false,
        drawn: Some([right, left]),
    });
    let centre = document.sketches()[0].ellipses()[0].center;
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::Existing(centre),
        end: PointRef::New(DVec2::new(40.0, 30.0)),
        construction: false,
    });

    tangency_through_the_centre_is_refused(
        document,
        Element::Ellipse(larissa_sketch::EllipseId(0)),
    );
}

/// `curve`'s centre held on a trait from (0, 0) to (40, 30) — whose middle is
/// (20, 15), where the centre stands — by `rule` laid as the tool lays it.
fn the_centre_held_on_a_trait(
    mut document: PartDocument,
    curve: Element,
    rule: Rule,
) -> PartDocument {
    let sketch = &document.sketches()[0];
    let centre = match curve {
        Element::Circle(circle) => sketch.circles()[circle.0].center,
        Element::Arc(arc) => sketch.arcs()[arc.0].center,
        other => panic!("not a round curve: {other:?}"),
    };
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(0.0, 0.0)),
        end: PointRef::New(DVec2::new(40.0, 30.0)),
        construction: false,
    });
    let sketch = &document.sketches()[0];
    let picks = [
        RulePick::Element(Element::Point(centre)),
        RulePick::Element(Element::Segment(last_trait(sketch))),
    ];
    let Some(RuleIntent::Constrain(held)) = rule_intent(rule, &picks, sketch) else {
        panic!("the tool offers no {rule:?} for a centre and a trait");
    };
    let outcome = document.apply(Operation::Constrain {
        sketch: 0,
        constraint: held,
    });
    assert_eq!(outcome, None, "{held:?} could not be laid");
    assert!(document.sketches()[0].carries(held));
    document
}

fn a_free_circle() -> PartDocument {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::New(DVec2::new(20.0, 15.0)),
        radius: 25.0,
        rim: Vec::new(),
        construction: false,
    });
    document
}

fn a_free_arc() -> PartDocument {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddArc {
        sketch: 0,
        center: PointRef::New(DVec2::new(20.0, 15.0)),
        start: PointRef::New(DVec2::new(45.0, 15.0)),
        end: PointRef::New(DVec2::new(20.0, 40.0)),
        construction: false,
    });
    document
}

#[test]
fn a_tangency_between_a_circle_of_free_radius_and_a_trait_its_centre_is_held_on_is_refused() {
    let circle = Element::Circle(larissa_sketch::CircleId(0));
    tangency_through_the_centre_is_refused(
        the_centre_held_on_a_trait(a_free_circle(), circle, Rule::Coincident),
        circle,
    );
}

#[test]
fn a_tangency_between_an_arc_of_free_radius_and_a_trait_its_centre_is_held_on_is_refused() {
    let arc = Element::Arc(larissa_sketch::ArcId(0));
    tangency_through_the_centre_is_refused(
        the_centre_held_on_a_trait(a_free_arc(), arc, Rule::Coincident),
        arc,
    );
}

#[test]
fn a_tangency_between_a_circle_of_free_radius_and_a_trait_its_centre_is_the_middle_of_is_refused() {
    let circle = Element::Circle(larissa_sketch::CircleId(0));
    tangency_through_the_centre_is_refused(
        the_centre_held_on_a_trait(a_free_circle(), circle, Rule::Midpoint),
        circle,
    );
}

#[test]
fn a_tangency_between_an_arc_of_free_radius_and_a_trait_its_centre_is_the_middle_of_is_refused() {
    let arc = Element::Arc(larissa_sketch::ArcId(0));
    tangency_through_the_centre_is_refused(
        the_centre_held_on_a_trait(a_free_arc(), arc, Rule::Midpoint),
        arc,
    );
}

fn a_tangency_with_a_trait_merely_crossing_the_centre_lands(
    mut document: PartDocument,
    curve: Element,
) -> PartDocument {
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(0.0, 0.0)),
        end: PointRef::New(DVec2::new(40.0, 30.0)),
        construction: false,
    });
    let sketch = &document.sketches()[0];
    let picks = [
        RulePick::Element(Element::Segment(last_trait(sketch))),
        RulePick::Element(curve),
    ];
    let Some(RuleIntent::Constrain(rule)) = rule_intent(Rule::Tangent, &picks, sketch) else {
        panic!("the tool offers no tangency for a trait and a curve");
    };
    let radius = size_of(&document, curve);

    let outcome = document.apply(Operation::Constrain {
        sketch: 0,
        constraint: rule,
    });

    assert_eq!(outcome, None, "{rule:?} was refused");
    let sketch = &document.sketches()[0];
    assert!(
        sketch.constraints().iter().any(|held| match (*held, rule) {
            (
                Constraint::Tangent {
                    circle, segment, ..
                },
                Constraint::Tangent {
                    circle: c,
                    segment: s,
                    ..
                },
            ) => circle == c && segment == s,
            (
                Constraint::ArcTangent { arc, segment, .. },
                Constraint::ArcTangent {
                    arc: a, segment: s, ..
                },
            ) => arc == a && segment == s,
            _ => false,
        }),
        "{rule:?} is not kept: {:?}",
        sketch.constraints()
    );
    assert!(
        size_of(&document, curve) > radius * 1e-3,
        "the curve keeps a size: radius {radius} became {}",
        size_of(&document, curve)
    );
    document
}

#[test]
fn a_tangency_between_a_circle_and_a_trait_merely_crossing_its_centre_lands() {
    a_tangency_with_a_trait_merely_crossing_the_centre_lands(
        a_free_circle(),
        Element::Circle(larissa_sketch::CircleId(0)),
    );
}

#[test]
fn a_tangency_between_an_arc_and_a_trait_merely_crossing_its_centre_lands() {
    a_tangency_with_a_trait_merely_crossing_the_centre_lands(
        a_free_arc(),
        Element::Arc(larissa_sketch::ArcId(0)),
    );
}

fn the_centre_then_held_on_the_tangent_trait_is_refused(
    curve: Element,
    drawn: PartDocument,
    rule: Rule,
) {
    let document = a_tangency_with_a_trait_merely_crossing_the_centre_lands(drawn, curve);
    let sketch = &document.sketches()[0];
    let centre = match curve {
        Element::Circle(circle) => sketch.circles()[circle.0].center,
        Element::Arc(arc) => sketch.arcs()[arc.0].center,
        other => panic!("not a round curve: {other:?}"),
    };
    let picks = [
        RulePick::Element(Element::Point(centre)),
        RulePick::Element(Element::Segment(last_trait(sketch))),
    ];
    let Some(RuleIntent::Constrain(held)) = rule_intent(rule, &picks, sketch) else {
        panic!("the tool offers no {rule:?} for a centre and a trait");
    };

    refused_with_the_drawing_unchanged(document, held, Some(curve));
}

#[test]
fn a_circle_s_centre_held_on_a_trait_it_is_tangent_to_is_refused() {
    the_centre_then_held_on_the_tangent_trait_is_refused(
        Element::Circle(larissa_sketch::CircleId(0)),
        a_free_circle(),
        Rule::Coincident,
    );
}

#[test]
fn a_circle_s_centre_made_the_middle_of_a_trait_it_is_tangent_to_is_refused() {
    the_centre_then_held_on_the_tangent_trait_is_refused(
        Element::Circle(larissa_sketch::CircleId(0)),
        a_free_circle(),
        Rule::Midpoint,
    );
}

#[test]
fn an_arc_s_centre_held_on_a_trait_it_is_tangent_to_is_refused() {
    the_centre_then_held_on_the_tangent_trait_is_refused(
        Element::Arc(larissa_sketch::ArcId(0)),
        a_free_arc(),
        Rule::Coincident,
    );
}

#[test]
fn an_arc_s_centre_made_the_middle_of_a_trait_it_is_tangent_to_is_refused() {
    the_centre_then_held_on_the_tangent_trait_is_refused(
        Element::Arc(larissa_sketch::ArcId(0)),
        a_free_arc(),
        Rule::Midpoint,
    );
}

/// A slanted trait from (10, 10) to (30, 25): 20 across and 15 up, given the
/// values named.
fn a_slanted_trait_given(values: &[(SketchAxis, f64)]) -> PartDocument {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(10.0, 10.0)),
        end: PointRef::New(DVec2::new(30.0, 25.0)),
        construction: false,
    });
    let trait_ = document.sketches()[0].segments()[0];
    for &(axis, value) in values {
        document.apply(Operation::SetDimension {
            sketch: 0,
            target: DimensionTarget::Projected {
                from: trait_.start,
                to: trait_.end,
                axis,
            },
            value: value.into(),
            placement: None,
        });
    }
    document
}

fn the_trait_and_the_axis(axis: SketchAxis) -> [RulePick; 2] {
    [
        RulePick::Element(Element::Segment(SegmentId(0))),
        RulePick::Axis(axis),
    ]
}

#[test]
fn a_trait_given_a_horizontal_value_is_not_turned_vertical() {
    let document = a_slanted_trait_given(&[(SketchAxis::U, 20.0)]);

    let rule = the_rule(
        &document,
        Rule::Parallel,
        &the_trait_and_the_axis(SketchAxis::V),
    );
    refused_with_the_drawing_unchanged(document, rule, None);
}

#[test]
fn a_trait_with_no_value_is_turned_vertical() {
    let mut document = a_slanted_trait_given(&[]);

    landed(
        &mut document,
        Rule::Parallel,
        &the_trait_and_the_axis(SketchAxis::V),
    );

    let (start, end) = document.sketches()[0].endpoints(SegmentId(0));
    assert!(
        (start.x - end.x).abs() < 1e-6,
        "the trait stands vertical: {start} to {end}"
    );
}

#[test]
fn a_trait_given_a_vertical_value_is_still_made_vertical() {
    let mut document = a_slanted_trait_given(&[(SketchAxis::V, 15.0)]);

    landed(
        &mut document,
        Rule::Parallel,
        &the_trait_and_the_axis(SketchAxis::V),
    );

    let (start, end) = document.sketches()[0].endpoints(SegmentId(0));
    assert!(
        (start.x - end.x).abs() < 1e-6 && ((end.y - start.y).abs() - 15.0).abs() < 1e-6,
        "the trait stands vertical, 15 up: {start} to {end}"
    );
}

/// An ellipse about (50, 50), its first axis 20 across along U, its second 10
/// up along V, given the values named across its first axis.
fn an_ellipse_given(values: &[(SketchAxis, f64)]) -> PartDocument {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddEllipse {
        sketch: 0,
        center: PointRef::New(DVec2::new(50.0, 50.0)),
        first: [
            PointRef::New(DVec2::new(40.0, 50.0)),
            PointRef::New(DVec2::new(60.0, 50.0)),
        ],
        second: [
            PointRef::New(DVec2::new(50.0, 45.0)),
            PointRef::New(DVec2::new(50.0, 55.0)),
        ],
        construction: false,
        drawn: None,
    });
    let sketch = &document.sketches()[0];
    let first = sketch.segments()[sketch.ellipses()[0].first.0];
    for &(axis, value) in values {
        document.apply(Operation::SetDimension {
            sketch: 0,
            target: DimensionTarget::Projected {
                from: first.start,
                to: first.end,
                axis,
            },
            value: value.into(),
            placement: None,
        });
    }
    document
}

fn the_second_axis_and_u(document: &PartDocument) -> [RulePick; 2] {
    let second = document.sketches()[0].ellipses()[EllipseId(0).0].second;
    [
        RulePick::Element(Element::Segment(second)),
        RulePick::Axis(SketchAxis::U),
    ]
}

#[test]
fn an_ellipse_given_a_horizontal_value_across_its_axis_is_not_turned() {
    let document = an_ellipse_given(&[(SketchAxis::U, 20.0)]);
    let picks = the_second_axis_and_u(&document);

    let rule = the_rule(&document, Rule::Parallel, &picks);
    refused_with_the_drawing_unchanged(document, rule, Some(Element::Ellipse(EllipseId(0))));
}

#[test]
fn an_ellipse_with_no_value_is_turned() {
    let mut document = an_ellipse_given(&[]);
    let picks = the_second_axis_and_u(&document);

    landed(&mut document, Rule::Parallel, &picks);

    let sketch = &document.sketches()[0];
    let ellipse = sketch.ellipses()[0];
    let (start, end) = sketch.endpoints(ellipse.second);
    assert!(
        (start.y - end.y).abs() < 1e-6,
        "the second axis lies along U: {start} to {end}"
    );
    let (start, end) = sketch.endpoints(ellipse.first);
    assert!(
        (start.x - end.x).abs() < 1e-6,
        "the first axis turned with it, along V: {start} to {end}"
    );
}

/// A trait held vertical from (10, 10) to (10, 40), and a slanted one from
/// (30, 10) to (50, 25) given the values named.
fn a_vertical_trait_and_a_slanted_one_given(values: &[(SketchAxis, f64)]) -> PartDocument {
    let mut document = a_blank_sketch();
    for (start, end) in [
        (DVec2::new(10.0, 10.0), DVec2::new(10.0, 40.0)),
        (DVec2::new(30.0, 10.0), DVec2::new(50.0, 25.0)),
    ] {
        document.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::New(start),
            end: PointRef::New(end),
            construction: false,
        });
    }
    document.apply(Operation::Constrain {
        sketch: 0,
        constraint: Constraint::AxisParallel {
            segment: SegmentId(0),
            axis: SketchAxis::V,
        },
    });
    let slanted = document.sketches()[0].segments()[1];
    for &(axis, value) in values {
        document.apply(Operation::SetDimension {
            sketch: 0,
            target: DimensionTarget::Projected {
                from: slanted.start,
                to: slanted.end,
                axis,
            },
            value: value.into(),
            placement: None,
        });
    }
    document
}

const THE_TWO_TRAITS: [RulePick; 2] = [
    RulePick::Element(Element::Segment(SegmentId(0))),
    RulePick::Element(Element::Segment(SegmentId(1))),
];

#[test]
fn a_trait_given_a_vertical_value_is_not_turned_square_to_a_vertical_one() {
    let document = a_vertical_trait_and_a_slanted_one_given(&[(SketchAxis::V, 15.0)]);

    let rule = the_rule(&document, Rule::Perpendicular, &THE_TWO_TRAITS);
    refused_with_the_drawing_unchanged(document, rule, None);
}

#[test]
fn a_trait_with_no_value_is_turned_square_to_a_vertical_one() {
    let mut document = a_vertical_trait_and_a_slanted_one_given(&[]);

    landed(&mut document, Rule::Perpendicular, &THE_TWO_TRAITS);

    let (start, end) = document.sketches()[0].endpoints(SegmentId(1));
    assert!(
        (start.y - end.y).abs() < 1e-6,
        "the slanted trait lies horizontal: {start} to {end}"
    );
}

#[test]
fn two_points_a_horizontal_value_holds_apart_are_not_made_one() {
    let mut document = a_blank_sketch();
    for position in [DVec2::new(10.0, 10.0), DVec2::new(30.0, 25.0)] {
        document.apply(Operation::AddPoint {
            sketch: 0,
            position,
            on: Vec::new(),
        });
    }
    let count = document.sketches()[0].points().len();
    let (first, second) = (PointId(count - 2), PointId(count - 1));
    document.apply(Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Projected {
            from: first,
            to: second,
            axis: SketchAxis::U,
        },
        value: 20.0.into(),
        placement: None,
    });
    let picks = [
        RulePick::Element(Element::Point(first)),
        RulePick::Element(Element::Point(second)),
    ];
    let Some(RuleIntent::Merge { kept, dropped }) =
        rule_intent(Rule::Coincident, &picks, &document.sketches()[0])
    else {
        panic!("the tool does not make two points one");
    };

    step_refused_with_the_drawing_unchanged(
        document,
        Operation::MergePoints {
            sketch: 0,
            kept,
            dropped,
        },
        None,
    );
}

fn the_merge(document: &PartDocument, first: PointId, second: PointId) -> Operation {
    let picks = [
        RulePick::Element(Element::Point(first)),
        RulePick::Element(Element::Point(second)),
    ];
    let Some(RuleIntent::Merge { kept, dropped }) =
        rule_intent(Rule::Coincident, &picks, &document.sketches()[0])
    else {
        panic!("the tool does not make two points one");
    };
    Operation::MergePoints {
        sketch: 0,
        kept,
        dropped,
    }
}

fn a_distance_typed(document: &mut PartDocument, from: PointId, to: PointId, value: f64) {
    a_value_typed(document, DimensionTarget::Distance { from, to }, value);
}

fn a_value_typed(document: &mut PartDocument, target: DimensionTarget, value: f64) {
    let outcome = document.apply(Operation::SetDimension {
        sketch: 0,
        target,
        value: value.into(),
        placement: None,
    });
    assert!(
        matches!(
            outcome,
            None | Some(Outcome::Dimension(DimensionOutcome::ScaleDefined { .. }))
        ),
        "{target:?} = {value} does not land: {outcome:?}"
    );
    assert!(
        document.sketches()[0]
            .dimensions()
            .iter()
            .any(|laid| laid.target == target && !laid.driven),
        "{target:?} does not drive the drawing"
    );
}

#[test]
fn a_corner_a_distance_holds_apart_from_the_origin_is_not_made_one_with_it() {
    let mut document = a_blank_sketch();
    let corners = [[2.0, 0.0], [0.5, 0.0], [0.5, 1.0], [2.0, 1.0]].map(|[x, y]| {
        document.apply(Operation::AddPoint {
            sketch: 0,
            position: DVec2::new(x, y),
            on: Vec::new(),
        });
        PointId(document.sketches()[0].points().len() - 1)
    });
    for index in 0..4 {
        document.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::Existing(corners[index]),
            end: PointRef::Existing(corners[(index + 1) % 4]),
            construction: false,
        });
    }
    let corner = corners[1];
    assert!(
        document.sketches()[0]
            .point(corner)
            .distance(DVec2::new(0.5, 0.0))
            < 1e-9,
        "the corner is not at (0.5, 0)"
    );
    a_distance_typed(&mut document, corner, Sketch::ORIGIN, 0.5);
    let merge = the_merge(&document, corner, Sketch::ORIGIN);

    step_refused_with_the_drawing_unchanged(document, merge, None);
}

#[test]
fn two_free_points_a_distance_holds_apart_are_not_made_one() {
    let mut document = a_blank_sketch();
    for position in [DVec2::new(10.0, 10.0), DVec2::new(30.0, 25.0)] {
        document.apply(Operation::AddPoint {
            sketch: 0,
            position,
            on: Vec::new(),
        });
    }
    let count = document.sketches()[0].points().len();
    let (first, second) = (PointId(count - 2), PointId(count - 1));
    a_distance_typed(&mut document, first, second, 20.0);
    let merge = the_merge(&document, first, second);

    step_refused_with_the_drawing_unchanged(document, merge, None);
}

/// The rectangle from (0, 1) to (1, -2.5), its first corner held on V: the
/// top, the right side, the bottom, the left. The left side is held at 0° to
/// V, the right side typed 3.535; the bottom and the left are made equal when
/// `equal`, and given 81.258° at both their ends when `apart`.
fn a_quadrilateral(equal: bool, apart: bool) -> PartDocument {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::Held {
            at: DVec2::new(0.0, 1.0),
            on: vec![Support::Axis(SketchAxis::V)],
        },
        opposite: PointRef::New(DVec2::new(1.0, -2.5)),
        construction: false,
    });
    let [right, bottom, left] = [SegmentId(1), SegmentId(2), SegmentId(3)];
    if equal {
        let rule = the_rule(
            &document,
            Rule::Equal,
            &[
                RulePick::Element(Element::Segment(bottom)),
                RulePick::Element(Element::Segment(left)),
            ],
        );
        document.apply(Operation::Constrain {
            sketch: 0,
            constraint: rule,
        });
        assert!(document.sketches()[0].carries(rule), "the sides are equal");
    }
    let mut values = vec![
        (
            DimensionTarget::AxisAngle {
                segment: left,
                segment_toward: Toward::End,
                axis: SketchAxis::V,
                axis_toward: AxisToward::Positive,
            },
            0.0,
        ),
        (DimensionTarget::Length(right), 3.535),
    ];
    if apart {
        values.extend([
            (
                DimensionTarget::Angle {
                    first: right,
                    first_along: Along::Trait,
                    second: bottom,
                    second_along: Along::Prolongation,
                },
                81.258,
            ),
            (
                DimensionTarget::Angle {
                    first: bottom,
                    first_along: Along::Trait,
                    second: left,
                    second_along: Along::Trait,
                },
                81.258,
            ),
        ]);
    }
    for (target, value) in values {
        document.apply(Operation::SetDimension {
            sketch: 0,
            target,
            value: value.into(),
            placement: None,
        });
        assert!(
            document.sketches()[0]
                .dimensions()
                .iter()
                .any(|laid| laid.target == target && !laid.driven),
            "{target:?} drives the drawing"
        );
    }
    document
}

fn the_bottom_and_the_left() -> [RulePick; 2] {
    [
        RulePick::Element(Element::Segment(SegmentId(3))),
        RulePick::Element(Element::Segment(SegmentId(2))),
    ]
}

#[test]
fn collinear_between_two_equal_sides_an_angle_holds_apart_is_refused() {
    let document = a_quadrilateral(true, true);

    let rule = the_rule(&document, Rule::Collinear, &the_bottom_and_the_left());
    refused_with_the_drawing_unchanged(document, rule, None);
}

#[test]
fn collinear_between_two_sides_an_angle_holds_apart_is_refused() {
    let document = a_quadrilateral(false, true);

    let rule = the_rule(&document, Rule::Collinear, &the_bottom_and_the_left());
    refused_with_the_drawing_unchanged(document, rule, None);
}

#[test]
fn collinear_between_two_equal_sides_no_angle_holds_apart_lands() {
    let mut document = a_quadrilateral(true, false);

    landed(&mut document, Rule::Collinear, &the_bottom_and_the_left());

    let sketch = &document.sketches()[0];
    let (bottom, left) = (
        sketch.endpoints(SegmentId(2)),
        sketch.endpoints(SegmentId(3)),
    );
    let lengths = [bottom.0.distance(bottom.1), left.0.distance(left.1)];
    assert!(
        lengths.iter().all(|length| (length - 1.0).abs() < 1e-6),
        "both sides keep their length of 1: {lengths:?}"
    );
    let (along, across) = (bottom.0 - bottom.1, left.1 - left.0);
    assert!(
        along.perp_dot(across).abs() < 1e-6 * along.length() * across.length(),
        "the two sides lie on one line: {bottom:?} and {left:?}"
    );
}

/// A trait from (10, 10) to (60, 10), and a free point at (35, 20) beside it,
/// held 10 off its line when `held` says so.
fn a_trait_and_a_point_beside_it(held: bool) -> (PartDocument, PointId) {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(10.0, 10.0)),
        end: PointRef::New(DVec2::new(60.0, 10.0)),
        construction: false,
    });
    document.apply(Operation::AddPoint {
        sketch: 0,
        position: DVec2::new(35.0, 20.0),
        on: Vec::new(),
    });
    let point = PointId(document.sketches()[0].points().len() - 1);
    if held {
        a_value_typed(
            &mut document,
            DimensionTarget::PointToSegment {
                point,
                segment: SegmentId(0),
            },
            10.0,
        );
    }
    (document, point)
}

/// The same, with a second trait running from the point to (55, 30).
fn a_trait_and_one_from_a_point_beside_it(held: bool) -> (PartDocument, PointId) {
    let (mut document, point) = a_trait_and_a_point_beside_it(held);
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::Existing(point),
        end: PointRef::New(DVec2::new(55.0, 30.0)),
        construction: false,
    });
    (document, point)
}

fn the_point_and_the_trait(point: PointId) -> [RulePick; 2] {
    [
        RulePick::Element(Element::Point(point)),
        RulePick::Element(Element::Segment(SegmentId(0))),
    ]
}

fn off_the_first_trait_s_line(document: &PartDocument, point: PointId) -> f64 {
    let sketch = &document.sketches()[0];
    let (start, end) = sketch.endpoints(SegmentId(0));
    let along = (end - start).normalize();
    along.perp_dot(sketch.point(point) - start).abs()
}

#[test]
fn a_point_a_value_holds_off_a_trait_is_not_put_on_it() {
    let (document, point) = a_trait_and_a_point_beside_it(true);

    let rule = the_rule(&document, Rule::Coincident, &the_point_and_the_trait(point));
    refused_with_the_drawing_unchanged(document, rule, None);
}

#[test]
fn a_free_point_is_put_on_a_trait() {
    let (mut document, point) = a_trait_and_a_point_beside_it(false);

    landed(
        &mut document,
        Rule::Coincident,
        &the_point_and_the_trait(point),
    );

    let off = off_the_first_trait_s_line(&document, point);
    assert!(off < 1e-6, "the point lies on the trait, {off} off it");
}

#[test]
fn a_point_a_value_holds_off_a_trait_is_not_made_its_middle() {
    let (document, point) = a_trait_and_a_point_beside_it(true);

    let rule = the_rule(&document, Rule::Midpoint, &the_point_and_the_trait(point));
    refused_with_the_drawing_unchanged(document, rule, None);
}

#[test]
fn a_free_point_is_made_a_trait_s_middle() {
    let (mut document, point) = a_trait_and_a_point_beside_it(false);

    landed(
        &mut document,
        Rule::Midpoint,
        &the_point_and_the_trait(point),
    );

    let sketch = &document.sketches()[0];
    let (start, end) = sketch.endpoints(SegmentId(0));
    let middle = (start + end) / 2.0;
    assert!(
        sketch.point(point).distance(middle) < 1e-6,
        "the point stands at the trait's middle {middle}, not at {}",
        sketch.point(point)
    );
}

#[test]
fn a_trait_a_value_holds_off_a_point_is_not_made_collinear_through_it() {
    let (document, _) = a_trait_and_one_from_a_point_beside_it(true);

    let rule = the_rule(&document, Rule::Collinear, &THE_TWO_TRAITS);
    refused_with_the_drawing_unchanged(document, rule, None);
}

#[test]
fn a_trait_is_made_collinear_through_a_free_point() {
    let (mut document, point) = a_trait_and_one_from_a_point_beside_it(false);

    landed(&mut document, Rule::Collinear, &THE_TWO_TRAITS);

    let off = off_the_first_trait_s_line(&document, point);
    assert!(
        off < 1e-6,
        "the trait's line runs through the point, {off} off it"
    );
}

#[test]
fn a_point_a_value_holds_off_a_trait_is_not_made_one_with_its_end() {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(10.0, 10.0)),
        end: PointRef::New(DVec2::new(20.0, 10.0)),
        construction: false,
    });
    document.apply(Operation::AddPoint {
        sketch: 0,
        position: DVec2::new(15.0, 15.0),
        on: Vec::new(),
    });
    let point = PointId(document.sketches()[0].points().len() - 1);
    a_value_typed(
        &mut document,
        DimensionTarget::PointToSegment {
            point,
            segment: SegmentId(0),
        },
        5.0,
    );
    let end = document.sketches()[0].segments()[0].start;
    let merge = the_merge(&document, end, point);

    step_refused_with_the_drawing_unchanged(document, merge, None);
}

#[test]
fn half_an_ellipse_s_end_made_one_with_its_centre_is_refused_while_its_axis_length_is_typed() {
    for end_first in [true, false] {
        for which in [0, 1] {
            let mut document = a_blank_sketch();
            let centre = PointRef::New(DVec2::new(20.0, 0.0));
            let (left, right) = (
                PointRef::New(DVec2::new(0.0, 0.0)),
                PointRef::New(DVec2::new(40.0, 0.0)),
            );
            document.apply(Operation::AddEllipse {
                sketch: 0,
                center: centre.clone(),
                first: [left.clone(), right.clone()],
                second: [centre, PointRef::New(DVec2::new(20.0, 15.0))],
                construction: false,
                drawn: Some([right, left]),
            });
            let curve = EllipseId(0);
            let axis = document.sketches()[0].ellipses()[curve.0].first;
            let outcome = document.apply(Operation::SetDimension {
                sketch: 0,
                target: DimensionTarget::Length(axis),
                value: 40.0.into(),
                placement: None,
            });
            assert!(
                matches!(
                    outcome,
                    None | Some(Outcome::Dimension(DimensionOutcome::ScaleDefined { .. }))
                ),
                "the axis length does not land: {outcome:?}"
            );
            let sketch = &document.sketches()[0];
            let centre = sketch.ellipses()[curve.0].center;
            let (from, to) = sketch
                .ellipse_ends(curve)
                .expect("half an ellipse has two ends");
            let end = [from, to][which];
            let merge = match end_first {
                true => the_merge(&document, end, centre),
                false => the_merge(&document, centre, end),
            };

            let document = step_refused_with_the_drawing_unchanged(
                document,
                merge,
                Some(Element::Ellipse(curve)),
            );

            let sketch = &document.sketches()[0];
            assert!(
                !sketch.is_erased_ellipse(curve) && sketch.ellipse_ends(curve) == Some((from, to)),
                "the end clicked first: {end_first}, and the curve went or its stretch changed"
            );
            assert!(
                sketch.regions().is_empty(),
                "the end clicked first: {end_first}, and an area appeared"
            );
        }
    }
}

/// An ellipse about (0, 50), 60 wide and 40 high, trimmed down to the half
/// running between the two ends of its second axis, with that axis's length
/// typed: the document, the curve, its centre and its two ends.
fn half_an_ellipse_a_trim_left_on_its_second_axis_its_height_typed()
-> (PartDocument, EllipseId, PointId, [PointId; 2]) {
    let mut document = a_blank_sketch();
    let middle = DVec2::new(0.0, 50.0);
    document.apply(Operation::AddEllipse {
        sketch: 0,
        center: PointRef::New(middle),
        first: [-30.0, 30.0].map(|x| PointRef::New(middle + DVec2::new(x, 0.0))),
        second: [-20.0, 20.0].map(|y| PointRef::New(middle + DVec2::new(0.0, y))),
        construction: false,
        drawn: None,
    });
    let curve = EllipseId(0);
    let sketch = &document.sketches()[0];
    let second = sketch.ellipses()[curve.0].second;
    let handles = [
        sketch.segments()[second.0].start,
        sketch.segments()[second.0].end,
    ];
    document.apply(Operation::TrimEllipse {
        sketch: 0,
        ellipse: curve,
        between: Some((handles[0], handles[1])),
    });
    let ends = document.sketches()[0]
        .ellipse_ends(curve)
        .expect("the trim leaves half an ellipse");
    assert!(
        [ends.0, ends.1].iter().all(|end| handles.contains(end)),
        "the half runs between {ends:?}, not the second axis's ends {handles:?}"
    );
    let outcome = document.apply(Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Length(second),
        value: 40.0.into(),
        placement: None,
    });
    assert!(
        matches!(
            outcome,
            None | Some(Outcome::Dimension(DimensionOutcome::ScaleDefined { .. }))
        ),
        "the height does not land: {outcome:?}"
    );
    let centre = document.sketches()[0].ellipses()[curve.0].center;
    (document, curve, centre, handles)
}

#[test]
fn half_an_ellipse_a_trim_left_on_its_second_axis_is_refused_while_its_height_is_typed() {
    let (_, _, centre, ends) = half_an_ellipse_a_trim_left_on_its_second_axis_its_height_typed();
    for end in ends {
        for (first, second) in [(end, centre), (centre, end)] {
            let (document, curve, _, _) =
                half_an_ellipse_a_trim_left_on_its_second_axis_its_height_typed();
            let merge = the_merge(&document, first, second);

            let document = step_refused_with_the_drawing_unchanged(
                document,
                merge,
                Some(Element::Ellipse(curve)),
            );

            assert!(
                !document.sketches()[0].is_erased_ellipse(curve),
                "{second:?} onto {first:?}: the curve went"
            );
        }
    }
}

fn an_angle_typed(document: &mut PartDocument, target: DimensionTarget, degrees: f64) {
    let outcome = document.apply(Operation::SetDimension {
        sketch: 0,
        target,
        value: degrees.into(),
        placement: None,
    });
    assert_eq!(
        outcome,
        Some(Outcome::Dimension(DimensionOutcome::Geometry(
            LengthOutcome::Exact
        ))),
        "{target:?} = {degrees}° does not land"
    );
    assert!(
        document.sketches()[0]
            .dimensions()
            .iter()
            .any(|laid| laid.target == target && !laid.driven),
        "{target:?} does not drive the drawing"
    );
}

fn an_upright_trait_and_a_slanted_one_apart(document: &mut PartDocument) {
    for (start, end) in [
        (DVec2::new(0.0, 0.0), DVec2::new(0.0, 2.0)),
        (DVec2::new(1.0, 0.5), DVec2::new(2.0, 1.5)),
    ] {
        document.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::New(start),
            end: PointRef::New(end),
            construction: false,
        });
    }
}

const THE_UPRIGHT_THEN_THE_SLANTED: [RulePick; 2] = [
    RulePick::Element(Element::Segment(SegmentId(0))),
    RulePick::Element(Element::Segment(SegmentId(1))),
];

#[test]
fn collinear_between_two_traits_an_angle_holds_apart_is_refused() {
    let mut document = a_blank_sketch();
    an_upright_trait_and_a_slanted_one_apart(&mut document);
    let between = document.sketches()[0].angle_between_traits(SegmentId(0), SegmentId(1));
    an_angle_typed(&mut document, between, 60.0);

    let rule = the_rule(&document, Rule::Collinear, &THE_UPRIGHT_THEN_THE_SLANTED);
    refused_with_the_drawing_unchanged(document, rule, None);
}

#[test]
fn collinear_between_an_upright_trait_and_one_typed_slanted_to_an_axis_is_refused() {
    let mut document = a_blank_sketch();
    an_upright_trait_and_a_slanted_one_apart(&mut document);
    landed(
        &mut document,
        Rule::Parallel,
        &[
            RulePick::Element(Element::Segment(SegmentId(0))),
            RulePick::Axis(SketchAxis::V),
        ],
    );
    let slant = document.sketches()[0].angle_to_axis(SegmentId(1), SketchAxis::U);
    an_angle_typed(&mut document, slant, 45.0);

    let rule = the_rule(&document, Rule::Collinear, &THE_UPRIGHT_THEN_THE_SLANTED);
    refused_with_the_drawing_unchanged(document, rule, None);
}

/// An upright trait 20 long and a short one 0.5 long, from its foot when
/// `at_its_foot` says so and apart from it otherwise, every coordinate
/// multiplied by `size`: a million times smaller, the short one is under the
/// 1e-6 an angle equation used to give up at, and far over what counts as
/// collapsed on a drawing that size.
fn a_long_trait_and_a_short_one(size: f64, at_its_foot: bool) -> PartDocument {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(1.0, 1.0) * size),
        end: PointRef::New(DVec2::new(1.0, 21.0) * size),
        construction: false,
    });
    let (start, end) = match at_its_foot {
        true => (
            PointRef::Existing(document.sketches()[0].segments()[0].start),
            DVec2::new(1.3, 1.4),
        ),
        false => (
            PointRef::New(DVec2::new(5.0, 5.0) * size),
            DVec2::new(5.3, 5.4),
        ),
    };
    document.apply(Operation::AddSegment {
        sketch: 0,
        start,
        end: PointRef::New(end * size),
        construction: false,
    });
    document
}

fn reads(document: &PartDocument, target: DimensionTarget, degrees: f64, size: f64) {
    let read = document.sketches()[0]
        .opening(target)
        .unwrap_or_else(|| panic!("{target:?} reads nothing"));
    assert!(
        (read - degrees).abs() < 1e-6,
        "at {size} times the size, {target:?} reads {read}° where {degrees}° was typed"
    );
}

fn an_angle_to_the_short_trait_follows_the_long_one_turned(at_its_foot: bool) {
    for size in [1.0, 1e-6] {
        let mut document = a_long_trait_and_a_short_one(size, at_its_foot);
        let angle = match at_its_foot {
            true => document.sketches()[0].corner_angle(SegmentId(0), SegmentId(1)),
            false => document.sketches()[0].angle_between_traits(SegmentId(0), SegmentId(1)),
        };
        an_angle_typed(&mut document, angle, 60.0);
        let upright = document.sketches()[0].angle_to_axis(SegmentId(0), SketchAxis::U);

        an_angle_typed(&mut document, upright, 80.0);

        reads(&document, upright, 80.0, size);
        reads(&document, angle, 60.0, size);
    }
}

#[test]
fn an_angle_at_a_corner_follows_on_a_drawing_a_million_times_smaller() {
    an_angle_to_the_short_trait_follows_the_long_one_turned(true);
}

#[test]
fn an_angle_between_two_traits_follows_on_a_drawing_a_million_times_smaller() {
    an_angle_to_the_short_trait_follows_the_long_one_turned(false);
}

#[test]
fn an_angle_to_an_axis_holds_on_a_drawing_a_million_times_smaller() {
    for size in [1.0, 1e-6] {
        let mut document = a_long_trait_and_a_short_one(size, false);
        let slant = document.sketches()[0].angle_to_axis(SegmentId(1), SketchAxis::U);
        an_angle_typed(&mut document, slant, 20.0);

        landed(&mut document, Rule::Parallel, &THE_UPRIGHT_THEN_THE_SLANTED);

        reads(&document, slant, 20.0, size);
    }
}

/// An ellipse about (0, 50), 60 wide and 40 high, trimmed down to the stretch
/// a trim leaves between two points laid on it at 45° and 135°, with the
/// length of one of its axes typed: the document, the curve and the two ends.
fn an_arc_of_ellipse_an_axis_length_typed(
    second_axis: bool,
) -> (PartDocument, EllipseId, [PointId; 2]) {
    let mut document = a_blank_sketch();
    let middle = DVec2::new(0.0, 50.0);
    document.apply(Operation::AddEllipse {
        sketch: 0,
        center: PointRef::New(middle),
        first: [-30.0, 30.0].map(|x| PointRef::New(middle + DVec2::new(x, 0.0))),
        second: [-20.0, 20.0].map(|y| PointRef::New(middle + DVec2::new(0.0, y))),
        construction: false,
        drawn: None,
    });
    let curve = EllipseId(0);
    let on_the_curve = |degrees: f64| {
        let turn = DVec2::from_angle(f64::to_radians(degrees));
        middle + DVec2::new(30.0 * turn.x, 20.0 * turn.y)
    };
    for degrees in [45.0, 135.0] {
        document.apply(Operation::AddPoint {
            sketch: 0,
            position: on_the_curve(degrees),
            on: vec![Support::Ellipse(curve)],
        });
    }
    let sketch = &document.sketches()[0];
    let [right, left] = [45.0, 135.0].map(|degrees| {
        sketch
            .nearest_point(on_the_curve(degrees), 1e-6)
            .expect("a point there")
    });
    document.apply(Operation::TrimEllipse {
        sketch: 0,
        ellipse: curve,
        between: Some((right, left)),
    });
    let sketch = &document.sketches()[0];
    let (from, to) = sketch
        .ellipse_ends(curve)
        .expect("the trim leaves an arc of ellipse");
    let ellipse = &sketch.ellipses()[curve.0];
    let (axis, length) = match second_axis {
        false => (ellipse.first, 60.0),
        true => (ellipse.second, 40.0),
    };
    a_value_typed(&mut document, DimensionTarget::Length(axis), length);
    (document, curve, [from, to])
}

#[test]
fn an_arc_of_ellipse_whose_two_ends_are_made_one_is_refused_while_its_axis_length_is_typed() {
    for second_axis in [false, true] {
        let (_, _, [from, to]) = an_arc_of_ellipse_an_axis_length_typed(second_axis);
        for (first, second) in [(from, to), (to, from)] {
            let (document, curve, _) = an_arc_of_ellipse_an_axis_length_typed(second_axis);
            let merge = the_merge(&document, first, second);

            let document = step_refused_with_the_drawing_unchanged(
                document,
                merge,
                Some(Element::Ellipse(curve)),
            );

            let sketch = &document.sketches()[0];
            assert!(
                !sketch.is_erased_ellipse(curve) && sketch.ellipse_ends(curve) == Some((from, to)),
                "second axis: {second_axis}, {second:?} onto {first:?}: the curve went or its \
                 stretch changed"
            );
        }
    }
}

/// `curve`'s centre made the centre of an ellipse too, its first axis 40 to
/// either side along U and its second 20 along V; the rule is a tangency
/// between `curve` and that first axis, as the tool lays it.
fn a_tangency_to_the_axis_of_an_ellipse_of_the_same_centre(
    mut document: PartDocument,
    curve: Element,
) -> (PartDocument, Constraint) {
    let sketch = &document.sketches()[0];
    let centre = match curve {
        Element::Circle(circle) => sketch.circles()[circle.0].center,
        Element::Arc(arc) => sketch.arcs()[arc.0].center,
        other => panic!("not a round curve: {other:?}"),
    };
    document.apply(Operation::AddEllipse {
        sketch: 0,
        center: PointRef::Existing(centre),
        first: [
            PointRef::New(DVec2::new(-20.0, 15.0)),
            PointRef::New(DVec2::new(60.0, 15.0)),
        ],
        second: [
            PointRef::New(DVec2::new(20.0, -5.0)),
            PointRef::New(DVec2::new(20.0, 35.0)),
        ],
        construction: false,
        drawn: None,
    });
    let axis = document.sketches()[0].ellipses()[0].first;
    let picks = [
        RulePick::Element(curve),
        RulePick::Element(Element::Segment(axis)),
    ];
    let rule = the_rule(&document, Rule::Tangent, &picks);
    (document, rule)
}

#[test]
fn a_tangency_between_a_circle_and_the_axis_of_an_ellipse_of_the_same_centre_is_refused() {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::New(DVec2::new(20.0, 15.0)),
        radius: 25.0,
        rim: Vec::new(),
        construction: false,
    });
    let circle = Element::Circle(larissa_sketch::CircleId(0));

    let (document, rule) =
        a_tangency_to_the_axis_of_an_ellipse_of_the_same_centre(document, circle);
    refused_with_the_drawing_unchanged(document, rule, Some(circle));
}

#[test]
fn a_tangency_between_an_arc_and_the_axis_of_an_ellipse_of_the_same_centre_is_refused() {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddArc {
        sketch: 0,
        center: PointRef::New(DVec2::new(20.0, 15.0)),
        start: PointRef::New(DVec2::new(45.0, 15.0)),
        end: PointRef::New(DVec2::new(20.0, 40.0)),
        construction: false,
    });
    let arc = Element::Arc(larissa_sketch::ArcId(0));

    let (document, rule) = a_tangency_to_the_axis_of_an_ellipse_of_the_same_centre(document, arc);
    refused_with_the_drawing_unchanged(document, rule, Some(arc));
}

/// A slanted trait 1000 long, from (0, 0) to (800, 600), and `curve` drawn
/// about (500, 100) with a radius of 1e-5: laid by its own step, far under
/// the 1e-4 a drawing that size reads as nothing.
fn a_long_trait_beside(curve: Operation) -> PartDocument {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(0.0, 0.0)),
        end: PointRef::New(DVec2::new(800.0, 600.0)),
        construction: false,
    });
    document.apply(curve);
    document
}

const A_TINY_PLACE: DVec2 = DVec2::new(500.0, 100.0);

/// The long trait made horizontal, as the tool lays it, and the part opened
/// again: the rule is laid, and replayed, both times the trait lying flat.
fn the_trait_is_made_horizontal_and_replayed(mut document: PartDocument) {
    let picks = the_trait_and_the_axis(SketchAxis::U);
    let rule = the_rule(&document, Rule::Parallel, &picks);

    landed(&mut document, Rule::Parallel, &picks);
    let replayed = PartState::rebuild(&document.history);

    for (when, sketch) in [
        ("laid", &document.sketches()[0]),
        ("replayed", &replayed.sketches[0]),
    ] {
        assert!(sketch.carries(rule), "{when}: the rule is kept");
        let (start, end) = sketch.endpoints(SegmentId(0));
        assert!(
            (start.y - end.y).abs() < 1e-6,
            "{when}: the trait lies horizontal: {start} to {end}"
        );
    }
}

#[test]
fn a_rule_elsewhere_still_lands_beside_a_circle_drawn_tiny() {
    let document = a_long_trait_beside(Operation::AddCircle {
        sketch: 0,
        center: PointRef::New(A_TINY_PLACE),
        radius: 1e-5,
        rim: Vec::new(),
        construction: false,
    });
    assert_eq!(
        document.sketches()[0].circles().len(),
        1,
        "the circle is drawn"
    );

    the_trait_is_made_horizontal_and_replayed(document);
}

#[test]
fn a_rule_elsewhere_still_lands_beside_an_arc_drawn_tiny() {
    let document = a_long_trait_beside(Operation::AddArc {
        sketch: 0,
        center: PointRef::New(A_TINY_PLACE),
        start: PointRef::New(A_TINY_PLACE + DVec2::new(1e-5, 0.0)),
        end: PointRef::New(A_TINY_PLACE + DVec2::new(0.0, 1e-5)),
        construction: false,
    });
    assert_eq!(document.sketches()[0].arcs().len(), 1, "the arc is drawn");

    the_trait_is_made_horizontal_and_replayed(document);
}

fn a_point_held_on(document: &mut PartDocument, at: (f64, f64), on: Vec<Support>) -> PointId {
    document.apply(Operation::AddPoint {
        sketch: 0,
        position: DVec2::new(at.0, at.1),
        on,
    });
    PointId(document.sketches()[0].points().len() - 1)
}

#[test]
fn a_tangency_to_a_trait_from_a_rim_point_straight_above_or_below_the_centre_is_refused() {
    let mut document = a_blank_sketch();
    let centre = a_point_held_on(
        &mut document,
        (0.0, 6.0),
        vec![Support::Axis(SketchAxis::V)],
    );
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::Existing(centre),
        radius: 3.0,
        rim: Vec::new(),
        construction: false,
    });
    let circle = Element::Circle(larissa_sketch::CircleId(0));
    let corner = a_point_held_on(
        &mut document,
        (3.0, 6.0),
        vec![Support::Circle(larissa_sketch::CircleId(0))],
    );
    let foot = a_point_held_on(
        &mut document,
        (1.0, 0.0),
        vec![Support::Axis(SketchAxis::U)],
    );
    let origin = PointId(0);
    for (start, end) in [(origin, corner), (corner, foot)] {
        document.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::Existing(start),
            end: PointRef::Existing(end),
            construction: false,
        });
    }
    landed(
        &mut document,
        Rule::Parallel,
        &the_trait_and_the_axis(SketchAxis::V),
    );
    let sketch = &document.sketches()[0];
    let (end, middle) = (sketch.point(corner), sketch.point(centre));
    let radius = sketch.circle(larissa_sketch::CircleId(0)).radius;
    assert!(
        end.x.abs() < 1e-6 && middle.x.abs() < 1e-6 && (end.distance(middle) - radius).abs() < 1e-6,
        "the corner {end} stands on the rim, straight above or below the centre {middle}, \
         radius {radius}"
    );

    let rule = the_rule(
        &document,
        Rule::Tangent,
        &[
            RulePick::Element(circle),
            RulePick::Element(Element::Segment(SegmentId(1))),
        ],
    );
    refused_with_the_drawing_unchanged(document, rule, Some(circle));
}

#[test]
fn collinear_bringing_a_trait_tangent_to_a_circle_through_its_centre_is_refused() {
    let mut document = a_blank_sketch();
    let centre = a_point_held_on(
        &mut document,
        (1.5, 0.0),
        vec![Support::Axis(SketchAxis::U)],
    );
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::Existing(centre),
        radius: 3.0,
        rim: Vec::new(),
        construction: false,
    });
    let circle = Element::Circle(larissa_sketch::CircleId(0));
    document.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(DVec2::new(7.0, 9.0)),
        opposite: PointRef::New(DVec2::new(12.5, 11.5)),
        construction: false,
    });
    let sketch = &document.sketches()[0];
    let (bottom, _) = sketch
        .live_segments()
        .find(|(_, side)| sketch.point(side.start).y == 9.0 && sketch.point(side.end).y == 9.0)
        .expect("the rectangle's bottom side");
    let tangent = the_rule(
        &document,
        Rule::Tangent,
        &[
            RulePick::Element(circle),
            RulePick::Element(Element::Segment(bottom)),
        ],
    );
    let outcome = document.apply(Operation::Constrain {
        sketch: 0,
        constraint: tangent,
    });
    assert_eq!(outcome, None, "the tangency was refused");

    let rule = the_rule(
        &document,
        Rule::Collinear,
        &[
            RulePick::Element(Element::Segment(bottom)),
            RulePick::Axis(SketchAxis::U),
        ],
    );
    refused_with_the_drawing_unchanged(document, rule, Some(circle));
}

/// Seed 30001541's drawing with the corner held on nothing: a circle of
/// radius 3 about (0, 6) held on V, a trait from the origin to (3, 6) made
/// parallel to V, which brings the corner onto the centre, and a trait on from
/// there to (1, 0) held on U.
fn a_trait_merely_ending_at_the_circle_s_centre() -> PartDocument {
    let mut document = a_blank_sketch();
    let centre = a_point_held_on(
        &mut document,
        (0.0, 6.0),
        vec![Support::Axis(SketchAxis::V)],
    );
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::Existing(centre),
        radius: 3.0,
        rim: Vec::new(),
        construction: false,
    });
    let corner = a_point_held_on(&mut document, (3.0, 6.0), Vec::new());
    let foot = a_point_held_on(
        &mut document,
        (1.0, 0.0),
        vec![Support::Axis(SketchAxis::U)],
    );
    for (start, end) in [(PointId(0), corner), (corner, foot)] {
        document.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::Existing(start),
            end: PointRef::Existing(end),
            construction: false,
        });
    }
    landed(
        &mut document,
        Rule::Parallel,
        &the_trait_and_the_axis(SketchAxis::V),
    );
    let sketch = &document.sketches()[0];
    assert!(
        sketch
            .point(sketch.segments()[1].start)
            .distance(sketch.point(centre))
            < 1e-9,
        "the parallel brings the corner onto the centre"
    );
    document
}

/// The tangency the tool lays between `circle` and `segment` lands, is kept
/// with the point where the two touch, and is a step.
fn a_tangency_landed(
    document: &mut PartDocument,
    circle: larissa_sketch::CircleId,
    segment: SegmentId,
) {
    let rule = the_rule(
        document,
        Rule::Tangent,
        &[
            RulePick::Element(Element::Circle(circle)),
            RulePick::Element(Element::Segment(segment)),
        ],
    );
    let recorded = steps(document);

    let outcome = document.apply(Operation::Constrain {
        sketch: 0,
        constraint: rule,
    });

    assert_eq!(outcome, None, "{rule:?} was refused");
    assert!(
        document.sketches()[0].constraints().iter().any(|kept| matches!(
            kept,
            Constraint::Tangent { circle: on, segment: along, .. } if *on == circle && *along == segment
        )),
        "the tangency is kept"
    );
    assert_eq!(steps(document), recorded + 1, "the rule is a step");
}

/// The circle made tangent to `segment`, as the tool lays it: the rule lands,
/// the trait's line lies one radius from the centre, the circle keeps its size
/// and its centre, and the origin stays where it is. Where the trait's own ends
/// go is the solver's to choose.
fn the_trait_moves_away_from_the_circle_s_centre(mut document: PartDocument, segment: SegmentId) {
    let circle = larissa_sketch::CircleId(0);
    let before = document.sketches()[0].clone();
    let drawn = before.circle(circle).radius;
    let centre = before.circle(circle).center;

    a_tangency_landed(&mut document, circle, segment);

    let sketch = &document.sketches()[0];
    let radius = sketch.circle(circle).radius;
    assert!(
        (radius - drawn).abs() < 1e-9,
        "the radius stays {drawn}, got {radius}"
    );
    for point in [centre, PointId(0)] {
        assert!(
            sketch.point(point).distance(before.point(point)) < 1e-9,
            "{point:?} stays at {}, got {}",
            before.point(point),
            sketch.point(point)
        );
    }
    let (start, end) = sketch.endpoints(segment);
    let across = (end - start)
        .normalize()
        .perp_dot(sketch.point(centre) - start)
        .abs();
    assert!(
        (across - radius).abs() < 1e-6,
        "the trait's line lies {across} from the centre, not one radius {radius}"
    );
}

#[test]
fn a_tangency_to_a_trait_merely_ending_at_the_circle_s_centre_moves_the_trait_away() {
    the_trait_moves_away_from_the_circle_s_centre(
        a_trait_merely_ending_at_the_circle_s_centre(),
        SegmentId(1),
    );
}

#[test]
fn a_tangency_to_a_free_trait_from_a_point_on_the_circle_s_centre_moves_the_trait_away() {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::New(DVec2::new(0.0, 6.0)),
        radius: 3.0,
        rim: Vec::new(),
        construction: false,
    });
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(0.0, 6.0)),
        end: PointRef::New(DVec2::new(1.0, 0.0)),
        construction: false,
    });

    the_trait_moves_away_from_the_circle_s_centre(document, SegmentId(0));
}

#[test]
fn a_tangency_between_a_circle_and_the_axis_of_an_ellipse_standing_on_its_centre_lands() {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::New(DVec2::new(20.0, 15.0)),
        radius: 25.0,
        rim: Vec::new(),
        construction: false,
    });
    document.apply(Operation::AddEllipse {
        sketch: 0,
        center: PointRef::New(DVec2::new(20.0, 15.0)),
        first: [
            PointRef::New(DVec2::new(-20.0, 15.0)),
            PointRef::New(DVec2::new(60.0, 15.0)),
        ],
        second: [
            PointRef::New(DVec2::new(20.0, -5.0)),
            PointRef::New(DVec2::new(20.0, 35.0)),
        ],
        construction: false,
        drawn: None,
    });
    let circle = larissa_sketch::CircleId(0);
    let axis = document.sketches()[0].ellipses()[0].first;
    assert_ne!(
        document.sketches()[0].circle(circle).center,
        document.sketches()[0].ellipses()[0].center,
        "the two centres are two points"
    );

    a_tangency_landed(&mut document, circle, axis);

    let sketch = &document.sketches()[0];
    let round = sketch.circle(circle);
    assert!(
        (round.radius - 25.0).abs() < 1e-9,
        "the radius stays 25, got {}",
        round.radius
    );
    let (start, end) = sketch.endpoints(axis);
    let across = (end - start)
        .normalize()
        .perp_dot(sketch.point(round.center) - start)
        .abs();
    assert!(
        (across - round.radius).abs() < 1e-6,
        "the axis lies {across} from the circle's centre, not one radius"
    );
}

#[test]
fn a_tangency_picked_trait_first_to_a_trait_drawn_out_from_the_circle_s_centre_never_shrinks_the_circle()
 {
    let mut document = a_trait_merely_ending_at_the_circle_s_centre();
    let circle = larissa_sketch::CircleId(0);
    let before = document.sketches()[0].clone();
    let drawn = before.circle(circle).radius;
    let recorded = steps(&document);
    let rule = the_rule(
        &document,
        Rule::Tangent,
        &[
            RulePick::Element(Element::Segment(SegmentId(1))),
            RulePick::Element(Element::Circle(circle)),
        ],
    );

    let outcome = document.apply(Operation::Constrain {
        sketch: 0,
        constraint: rule,
    });

    let sketch = &document.sketches()[0];
    let radius = sketch.circle(circle).radius;
    match outcome {
        Some(Outcome::RuleRefused) => {
            assert!(
                sketch
                    .points()
                    .iter()
                    .zip(before.points())
                    .all(|(now, was)| now.distance(*was) < 1e-9),
                "refused, and yet the drawing moved"
            );
            assert_eq!(steps(&document), recorded, "refused, and yet a step");
        }
        None => {
            assert!(
                (radius - drawn).abs() < 1e-9,
                "landed as a step with the radius {drawn} brought to {radius}"
            );
            assert_eq!(steps(&document), recorded + 1, "the rule is a step");
        }
        other => panic!("{rule:?} gave {other:?}"),
    }
}

/// The app's own gestures for seed 30001541's shape: a circle of radius 50
/// whose centre, clicked on V, keeps the cursor's height `75 + gap`; a trait
/// from the origin to (25, 75) and on to (50, 0) held on U, the corner held on
/// nothing; the first trait made parallel to V, which brings the corner onto V
/// at 75, `gap` below the centre.
fn a_trait_ending_a_gap_off_the_circle_s_centre(gap: f64) -> PartDocument {
    let mut document = a_blank_sketch();
    let centre = a_point_held_on(
        &mut document,
        (0.0, 75.0 + gap),
        vec![Support::Axis(SketchAxis::V)],
    );
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::Existing(centre),
        radius: 50.0,
        rim: Vec::new(),
        construction: false,
    });
    let corner = a_point_held_on(&mut document, (25.0, 75.0), Vec::new());
    let foot = a_point_held_on(
        &mut document,
        (50.0, 0.0),
        vec![Support::Axis(SketchAxis::U)],
    );
    for (start, end) in [(PointId(0), corner), (corner, foot)] {
        document.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::Existing(start),
            end: PointRef::Existing(end),
            construction: false,
        });
    }
    landed(
        &mut document,
        Rule::Parallel,
        &the_trait_and_the_axis(SketchAxis::V),
    );
    let sketch = &document.sketches()[0];
    let off = sketch.point(corner).distance(sketch.point(centre));
    assert!(
        (off - gap).abs() < gap * 1e-3,
        "the parallel brings the corner {gap} below the centre, got {off} off it"
    );
    document
}

#[test]
fn a_tangency_to_a_trait_ending_a_hair_off_the_circle_s_centre_moves_the_trait_away() {
    the_trait_moves_away_from_the_circle_s_centre(
        a_trait_ending_a_gap_off_the_circle_s_centre(2.2e-5),
        SegmentId(1),
    );
}

#[test]
fn a_tangency_to_a_trait_ending_a_thousandth_of_the_radius_off_the_circle_s_centre_moves_the_trait_away()
 {
    the_trait_moves_away_from_the_circle_s_centre(
        a_trait_ending_a_gap_off_the_circle_s_centre(50.0 * 1e-3),
        SegmentId(1),
    );
}

#[test]
fn parallel_to_v_brings_a_point_held_on_a_circle_onto_its_rim_without_collapsing_the_circle() {
    let mut document = a_blank_sketch();
    let centre = a_point_held_on(&mut document, (0.0, 6.0), Vec::new());
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::Existing(centre),
        radius: 3.0,
        rim: Vec::new(),
        construction: false,
    });
    let circle = larissa_sketch::CircleId(0);
    let held = a_point_held_on(&mut document, (3.0, 6.0), vec![Support::Circle(circle)]);
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::Existing(PointId(0)),
        end: PointRef::Existing(held),
        construction: false,
    });
    let rule = the_rule(
        &document,
        Rule::Parallel,
        &the_trait_and_the_axis(SketchAxis::V),
    );
    let recorded = steps(&document);

    let mut laid = document.clone();
    let outcome = laid.apply(Operation::Constrain {
        sketch: 0,
        constraint: rule,
    });

    if outcome == Some(Outcome::RuleRefused) {
        refused_with_the_drawing_unchanged(document, rule, Some(Element::Circle(circle)));
        return;
    }
    assert_eq!(outcome, None, "the parallel was neither laid nor refused");
    let sketch = &laid.sketches()[0];
    assert!(sketch.carries(rule), "the rule is kept");
    assert_eq!(steps(&laid), recorded + 1, "the rule is a step");
    let (start, end) = sketch.endpoints(SegmentId(0));
    assert!(
        (start.x - end.x).abs() < 1e-6,
        "the trait stands upright: {start} to {end}"
    );
    let round = sketch.circle(circle);
    let reach = sketch.point(held).distance(sketch.point(round.center));
    let tolerance =
        larissa_sketch::precision::drawing_size(sketch) * larissa_sketch::precision::SOLVED;
    assert!(
        (reach - round.radius).abs() < tolerance,
        "the point held on the circle lies {reach} from its centre, at {}, not one radius {}",
        sketch.point(held),
        round.radius
    );
    assert!(
        round.radius > 1.5,
        "the circle drawn with a radius of 3 collapsed to {}, its centre now at {}",
        round.radius,
        sketch.point(round.center)
    );
}

#[test]
fn a_solve_never_reports_solved_while_a_point_held_on_a_circle_sits_at_its_centre() {
    let mut document = a_blank_sketch();
    let centre = a_point_held_on(&mut document, (0.0, 6.0), Vec::new());
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::Existing(centre),
        radius: 3.0,
        rim: Vec::new(),
        construction: false,
    });
    let circle = larissa_sketch::CircleId(0);
    let held = a_point_held_on(&mut document, (3.0, 6.0), vec![Support::Circle(circle)]);
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::Existing(PointId(0)),
        end: PointRef::Existing(held),
        construction: false,
    });
    let upright = the_rule(
        &document,
        Rule::Parallel,
        &the_trait_and_the_axis(SketchAxis::V),
    );
    let mut sketch = document.sketches()[0].clone();
    sketch.move_point(held, DVec2::new(0.0, 6.0));
    sketch.add_constraint(upright);

    let outcome = sketch.solve(1.0);

    let round = sketch.circle(circle);
    let reach = sketch.point(held).distance(sketch.point(round.center));
    let tolerance =
        larissa_sketch::precision::drawing_size(&sketch) * larissa_sketch::precision::SOLVED;
    assert!(
        outcome != larissa_sketch::SolveOutcome::Solved || (reach - round.radius).abs() < tolerance,
        "the solve reports {outcome:?} with the point held on the circle {reach} from its centre, \
         at {}, not one radius {}",
        sketch.point(held),
        round.radius
    );
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Picked {
    TraitFirst,
    CurveFirst,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Expected {
    Lands,
    Refused,
    LandsOrRefused,
}

fn the_round_curve(sketch: &Sketch, curve: Element) -> (DVec2, f64) {
    match curve {
        Element::Circle(circle) => {
            let round = sketch.circle(circle);
            (sketch.point(round.center), round.radius)
        }
        Element::Arc(arc) => (
            sketch.point(sketch.arcs()[arc.0].center),
            sketch.arc_radius(arc),
        ),
        other => panic!("not a round curve: {other:?}"),
    }
}

fn keeps_a_tangency(sketch: &Sketch, curve: Element, segment: SegmentId) -> bool {
    sketch
        .constraints()
        .iter()
        .any(|held| match (*held, curve) {
            (
                Constraint::Tangent {
                    circle,
                    segment: along,
                    ..
                },
                Element::Circle(round),
            ) => circle == round && along == segment,
            (
                Constraint::ArcTangent {
                    arc,
                    segment: along,
                    ..
                },
                Element::Arc(round),
            ) => arc == round && along == segment,
            _ => false,
        })
}

/// What is wrong once the « Tangente » between `curve` and `segment` is laid,
/// picked in `order`: it lands as a step with the radius as drawn and the
/// trait's line one radius from the centre, or it is refused with the drawing
/// as it was, as `expected`.
fn what_the_tangency_breaks(
    document: &mut PartDocument,
    curve: Element,
    segment: SegmentId,
    order: Picked,
    expected: Expected,
) -> Option<String> {
    let picks = match order {
        Picked::TraitFirst => [
            RulePick::Element(Element::Segment(segment)),
            RulePick::Element(curve),
        ],
        Picked::CurveFirst => [
            RulePick::Element(curve),
            RulePick::Element(Element::Segment(segment)),
        ],
    };
    let rule = the_rule(document, Rule::Tangent, &picks);
    let before = document.sketches()[0].clone();
    let (drawn_at, drawn) = the_round_curve(&before, curve);
    let side_drawn = {
        let (start, end) = before.endpoints(segment);
        (end - start).normalize().perp_dot(drawn_at - start)
    };
    let recorded = steps(document);

    let outcome = document.apply(Operation::Constrain {
        sketch: 0,
        constraint: rule,
    });

    let sketch = &document.sketches()[0];
    let (centre, radius) = the_round_curve(sketch, curve);
    let (start, end) = sketch.endpoints(segment);
    let side = (end - start).normalize().perp_dot(centre - start);
    let across = side.abs();
    let tolerance =
        larissa_sketch::precision::drawing_size(sketch) * larissa_sketch::precision::SOLVED;
    let moved = !sketch
        .points()
        .iter()
        .zip(before.points())
        .all(|(now, was)| now.distance(*was) < 1e-9);
    match outcome {
        None if expected == Expected::Refused => Some(format!(
            "landed, though only the radius or what is fixed could move: the points went from \
             {:?} to {:?}",
            before.points(),
            sketch.points()
        )),
        None if (radius - drawn).abs() >= tolerance => Some(format!(
            "landed with the radius {drawn} brought to {radius}"
        )),
        None if (across - radius).abs() >= tolerance => Some(format!(
            "landed with the trait's line {across} from the centre, not one radius {radius}"
        )),
        None if side_drawn.abs() > drawn * 1e-3 && side.signum() != side_drawn.signum() => {
            Some(format!(
                "landed with the curve gone over to the other side of the trait: its centre \
                 stood {side_drawn} off the trait's line, now {side}"
            ))
        }
        None if !keeps_a_tangency(sketch, curve, segment) => {
            Some("landed without keeping the tangency".to_owned())
        }
        None if steps(document) != recorded + 1 => Some("landed without a step".to_owned()),
        None => None,
        Some(Outcome::RuleRefused) if expected == Expected::Lands => Some(format!(
            "refused, while the trait or the centre could move with the radius {drawn} kept"
        )),
        Some(Outcome::RuleRefused)
            if moved
                || sketch.constraints() != before.constraints()
                || steps(document) != recorded =>
        {
            Some("refused, and yet the drawing changed".to_owned())
        }
        Some(Outcome::RuleRefused) => None,
        Some(other) => Some(format!("gave {other:?}")),
    }
}

/// Every complaint of [`what_the_tangency_breaks`] over both click orders and
/// both directions the trait is drawn in, `drawn(true)` being the first named.
fn complaints_in_every_order(
    drawn: impl Fn(bool) -> (PartDocument, Element, SegmentId),
    directions: [&str; 2],
    expected: Expected,
) -> Vec<String> {
    let mut complaints = Vec::new();
    for (direction, forwards) in directions.into_iter().zip([true, false]) {
        for order in [Picked::TraitFirst, Picked::CurveFirst] {
            let (mut document, curve, segment) = drawn(forwards);
            if let Some(complaint) =
                what_the_tangency_breaks(&mut document, curve, segment, order, expected)
            {
                complaints.push(format!("drawn {direction}, {order:?}: {complaint}"));
            }
        }
    }
    complaints
}

fn a_trait_ending_at_the_circle_s_centre_drawn(corner_to_foot: bool) -> PartDocument {
    let mut document = a_blank_sketch();
    let centre = a_point_held_on(
        &mut document,
        (0.0, 6.0),
        vec![Support::Axis(SketchAxis::V)],
    );
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::Existing(centre),
        radius: 3.0,
        rim: Vec::new(),
        construction: false,
    });
    let corner = a_point_held_on(&mut document, (3.0, 6.0), Vec::new());
    let foot = a_point_held_on(
        &mut document,
        (1.0, 0.0),
        vec![Support::Axis(SketchAxis::U)],
    );
    let second = if corner_to_foot {
        (corner, foot)
    } else {
        (foot, corner)
    };
    for (start, end) in [(PointId(0), corner), second] {
        document.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::Existing(start),
            end: PointRef::Existing(end),
            construction: false,
        });
    }
    landed(
        &mut document,
        Rule::Parallel,
        &the_trait_and_the_axis(SketchAxis::V),
    );
    let sketch = &document.sketches()[0];
    assert!(
        sketch.point(corner).distance(sketch.point(centre)) < 1e-9,
        "the parallel brings the corner onto the centre"
    );
    document
}

#[test]
fn a_tangency_to_a_trait_ending_at_the_circle_s_centre_lands_with_the_radius_kept_in_every_click_order_and_direction()
 {
    let complaints = complaints_in_every_order(
        |corner_to_foot| {
            (
                a_trait_ending_at_the_circle_s_centre_drawn(corner_to_foot),
                Element::Circle(larissa_sketch::CircleId(0)),
                SegmentId(1),
            )
        },
        ["corner to foot", "foot to corner"],
        Expected::Lands,
    );

    assert!(complaints.is_empty(), "{complaints:#?}");
}

fn a_trait_held_on_u_and_a_circle_centred_on_u(
    centre_held: bool,
    rightwards: bool,
) -> (PartDocument, Element, SegmentId) {
    let mut document = a_blank_sketch();
    let on_u = || vec![Support::Axis(SketchAxis::U)];
    let left = a_point_held_on(&mut document, (10.0, 0.0), on_u());
    let right = a_point_held_on(&mut document, (30.0, 0.0), on_u());
    let (start, end) = if rightwards {
        (left, right)
    } else {
        (right, left)
    };
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::Existing(start),
        end: PointRef::Existing(end),
        construction: false,
    });
    let centre = a_point_held_on(
        &mut document,
        (20.0, 0.0),
        if centre_held { on_u() } else { Vec::new() },
    );
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::Existing(centre),
        radius: 5.0,
        rim: Vec::new(),
        construction: false,
    });
    (
        document,
        Element::Circle(larissa_sketch::CircleId(0)),
        SegmentId(0),
    )
}

#[test]
fn a_tangency_between_a_trait_held_on_u_and_a_circle_whose_centre_is_held_on_u_is_refused_in_every_click_order_and_direction()
 {
    let complaints = complaints_in_every_order(
        |rightwards| a_trait_held_on_u_and_a_circle_centred_on_u(true, rightwards),
        ["rightwards", "leftwards"],
        Expected::Refused,
    );

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn a_tangency_between_a_trait_held_on_u_and_a_circle_merely_centred_on_u_lands_with_the_radius_kept_in_every_click_order_and_direction()
 {
    let complaints = complaints_in_every_order(
        |rightwards| a_trait_held_on_u_and_a_circle_centred_on_u(false, rightwards),
        ["rightwards", "leftwards"],
        Expected::Lands,
    );

    assert!(complaints.is_empty(), "{complaints:#?}");
}

fn a_trait_through_the_centre_of(
    mut document: PartDocument,
    curve: Element,
    outwards: bool,
) -> (PartDocument, Element, SegmentId) {
    let (from, to) = (DVec2::new(0.0, 0.0), DVec2::new(40.0, 30.0));
    let (start, end) = if outwards { (from, to) } else { (to, from) };
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(start),
        end: PointRef::New(end),
        construction: false,
    });
    let segment = last_trait(&document.sketches()[0]);
    (document, curve, segment)
}

const BOTH_WAYS_THROUGH: [&str; 2] = ["from (0, 0) to (40, 30)", "from (40, 30) to (0, 0)"];

#[test]
fn a_tangency_to_a_trait_through_a_free_circle_s_centre_lands_with_the_radius_kept_in_every_click_order_and_direction()
 {
    let complaints = complaints_in_every_order(
        |outwards| {
            a_trait_through_the_centre_of(
                a_free_circle(),
                Element::Circle(larissa_sketch::CircleId(0)),
                outwards,
            )
        },
        BOTH_WAYS_THROUGH,
        Expected::Lands,
    );

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn a_tangency_to_a_trait_through_a_fixed_circle_s_centre_lands_with_the_radius_kept_in_every_click_order_and_direction()
 {
    let complaints = complaints_in_every_order(
        |outwards| {
            let circle = Element::Circle(larissa_sketch::CircleId(0));
            let mut document = a_free_circle();
            landed(&mut document, Rule::Fixed, &[RulePick::Element(circle)]);
            a_trait_through_the_centre_of(document, circle, outwards)
        },
        BOTH_WAYS_THROUGH,
        Expected::Lands,
    );

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn a_tangency_to_a_trait_through_an_arc_s_centre_lands_with_the_radius_kept_in_every_click_order_and_direction()
 {
    let complaints = complaints_in_every_order(
        |outwards| {
            a_trait_through_the_centre_of(
                a_free_arc(),
                Element::Arc(larissa_sketch::ArcId(0)),
                outwards,
            )
        },
        BOTH_WAYS_THROUGH,
        Expected::Lands,
    );

    assert!(complaints.is_empty(), "{complaints:#?}");
}

fn an_arc_tied_to_a_trait_of_typed_length_and_a_free_trait(
    free: (DVec2, DVec2),
    forwards: bool,
) -> (PartDocument, SegmentId) {
    let mut document = a_free_arc();
    let start = document.sketches()[0].arcs()[0].start;
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(45.0, -10.0)),
        end: PointRef::Existing(start),
        construction: false,
    });
    let tied = last_trait(&document.sketches()[0]);
    a_value_typed(&mut document, DimensionTarget::Length(tied), 25.0);
    let (from, to) = if forwards { free } else { (free.1, free.0) };
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(from),
        end: PointRef::New(to),
        construction: false,
    });
    (document, tied)
}

#[test]
fn a_tangency_to_an_arc_tied_to_a_trait_of_typed_length_lands_with_the_radius_and_the_length_kept_in_every_click_order_and_direction()
 {
    let arc = Element::Arc(larissa_sketch::ArcId(0));
    let mut complaints = Vec::new();
    for (free, way) in [
        (
            (DVec2::new(0.0, 60.0), DVec2::new(40.0, 60.0)),
            "above the arc",
        ),
        (
            (DVec2::new(0.0, 0.0), DVec2::new(32.0, 24.0)),
            "through its centre",
        ),
    ] {
        for (forwards, direction) in [(true, "forwards"), (false, "backwards")] {
            for order in [Picked::TraitFirst, Picked::CurveFirst] {
                let (mut document, tied) =
                    an_arc_tied_to_a_trait_of_typed_length_and_a_free_trait(free, forwards);
                let segment = last_trait(&document.sketches()[0]);
                let mut complaint =
                    what_the_tangency_breaks(&mut document, arc, segment, order, Expected::Lands);
                let length = document.sketches()[0].segment_length(tied);
                if complaint.is_none() && (length - 25.0).abs() > 1e-6 {
                    complaint = Some(format!("landed with the typed length 25 now {length}"));
                }
                if let Some(complaint) = complaint {
                    complaints.push(format!("{way}, drawn {direction}, {order:?}: {complaint}"));
                }
            }
        }
    }

    assert!(complaints.is_empty(), "{complaints:#?}");
}

fn fixed(document: &mut PartDocument, element: Element) {
    landed(document, Rule::Fixed, &[RulePick::Element(element)]);
}

#[test]
fn a_tangency_between_a_fixed_circle_and_a_fixed_trait_off_its_rim_is_refused_in_every_click_order_and_direction()
 {
    let complaints = complaints_in_every_order(
        |rightwards| {
            let mut document = a_blank_sketch();
            document.apply(Operation::AddCircle {
                sketch: 0,
                center: PointRef::New(DVec2::new(20.0, 20.0)),
                radius: 5.0,
                rim: Vec::new(),
                construction: false,
            });
            let circle = Element::Circle(larissa_sketch::CircleId(0));
            let (left, right) = (DVec2::new(10.0, 38.0), DVec2::new(30.0, 38.0));
            let (start, end) = if rightwards {
                (left, right)
            } else {
                (right, left)
            };
            document.apply(Operation::AddSegment {
                sketch: 0,
                start: PointRef::New(start),
                end: PointRef::New(end),
                construction: false,
            });
            fixed(&mut document, circle);
            fixed(&mut document, Element::Segment(SegmentId(0)));
            (document, circle, SegmentId(0))
        },
        ["rightwards", "leftwards"],
        Expected::Refused,
    );

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn a_tangency_to_a_second_fixed_line_too_far_from_the_first_is_refused_in_every_click_order_and_direction()
 {
    let complaints = complaints_in_every_order(
        |rightwards| {
            let mut document = a_blank_sketch();
            document.apply(Operation::AddCircle {
                sketch: 0,
                center: PointRef::New(DVec2::new(30.0, 20.0)),
                radius: 10.0,
                rim: Vec::new(),
                construction: false,
            });
            let circle = larissa_sketch::CircleId(0);
            for y in [10.0, 40.0] {
                let (left, right) = (DVec2::new(0.0, y), DVec2::new(60.0, y));
                let (start, end) = if rightwards {
                    (left, right)
                } else {
                    (right, left)
                };
                document.apply(Operation::AddSegment {
                    sketch: 0,
                    start: PointRef::New(start),
                    end: PointRef::New(end),
                    construction: false,
                });
            }
            fixed(&mut document, Element::Segment(SegmentId(0)));
            fixed(&mut document, Element::Segment(SegmentId(1)));
            a_tangency_landed(&mut document, circle, SegmentId(0));
            (document, Element::Circle(circle), SegmentId(1))
        },
        ["rightwards", "leftwards"],
        Expected::Refused,
    );

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn a_tangency_the_circle_tool_lays_shares_the_gap_with_the_radius_as_it_always_has() {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::Existing(PointId(0)),
        radius: 9.9,
        rim: Vec::new(),
        construction: false,
    });
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(-20.0, 10.0)),
        end: PointRef::New(DVec2::new(20.0, 10.0)),
        construction: false,
    });
    let circle = larissa_sketch::CircleId(0);
    let (drawn, gap) = (9.9, 0.1);

    let outcome = document.apply(Operation::Constrain {
        sketch: 0,
        constraint: Constraint::Tangent {
            circle,
            segment: SegmentId(0),
            at: None,
            from: larissa_sketch::LaidFrom::Nowhere,
        },
    });

    assert_eq!(outcome, None, "the circle tool's tangency was refused");
    let sketch = &document.sketches()[0];
    let (centre, radius) = the_round_curve(sketch, Element::Circle(circle));
    let (start, end) = sketch.endpoints(SegmentId(0));
    let across = (end - start).normalize().perp_dot(centre - start).abs();
    let tolerance =
        larissa_sketch::precision::drawing_size(sketch) * larissa_sketch::precision::SOLVED;
    assert!(
        (across - radius).abs() < tolerance,
        "the trait's line lies {across} from the centre, not one radius {radius}"
    );
    assert!(
        radius - drawn > gap / 4.0 && radius < drawn + gap + tolerance,
        "the radius {drawn} takes its share of the {gap} gap as it always has, got {radius}, \
         the trait pushed to {across}"
    );
}

/// Two arcs of radius 10 about (20, 20) and (60, 20), joined top and bottom by
/// two traits, `tie` laid to the outside, and a free upright trait at x = −20,
/// the last trait.
fn a_slot_and_a_free_trait(
    far_radius_typed: bool,
    tie: &dyn Fn(&mut PartDocument),
    upwards: bool,
) -> PartDocument {
    let mut document = a_blank_sketch();
    for (centre, start, end) in [
        ((20.0, 20.0), (20.0, 30.0), (20.0, 10.0)),
        ((60.0, 20.0), (60.0, 10.0), (60.0, 30.0)),
    ] {
        document.apply(Operation::AddArc {
            sketch: 0,
            center: PointRef::New(DVec2::from(centre)),
            start: PointRef::New(DVec2::from(start)),
            end: PointRef::New(DVec2::from(end)),
            construction: false,
        });
    }
    let arcs = document.sketches()[0].arcs().to_vec();
    for (start, end) in [(arcs[0].end, arcs[1].start), (arcs[1].end, arcs[0].start)] {
        document.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::Existing(start),
            end: PointRef::Existing(end),
            construction: false,
        });
    }
    if far_radius_typed {
        a_value_typed(
            &mut document,
            DimensionTarget::ArcRadius(larissa_sketch::ArcId(1)),
            10.0,
        );
    }
    tie(&mut document);
    let (low, high) = (DVec2::new(-20.0, 0.0), DVec2::new(-20.0, 40.0));
    let (start, end) = if upwards { (low, high) } else { (high, low) };
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(start),
        end: PointRef::New(end),
        construction: false,
    });
    document
}

fn complaints_about_the_slot(
    far_radius_typed: bool,
    tie: &dyn Fn(&mut PartDocument),
    still_tied: &dyn Fn(&Sketch) -> Option<String>,
) -> Vec<String> {
    let near = Element::Arc(larissa_sketch::ArcId(0));
    let mut complaints = Vec::new();
    for (upwards, direction) in [(true, "upwards"), (false, "downwards")] {
        for order in [Picked::TraitFirst, Picked::CurveFirst] {
            let mut document = a_slot_and_a_free_trait(far_radius_typed, tie, upwards);
            let free = last_trait(&document.sketches()[0]);
            let mut found: Vec<String> =
                what_the_tangency_breaks(&mut document, near, free, order, Expected::Lands)
                    .into_iter()
                    .collect();
            let sketch = &document.sketches()[0];
            let kept_from = sketch.constraints().iter().find_map(|held| match *held {
                Constraint::ArcTangent {
                    arc, segment, from, ..
                } if Element::Arc(arc) == near && segment == free => Some(from),
                _ => None,
            });
            if order == Picked::TraitFirst
                && kept_from.is_some_and(|from| from != larissa_sketch::LaidFrom::Trait)
            {
                found.push(format!(
                    "the tangency picked trait first is kept as laid from {kept_from:?}"
                ));
            }
            let far = sketch.arcs()[1];
            for (end, reach) in [
                (
                    "start",
                    sketch.point(far.start).distance(sketch.point(far.center)),
                ),
                (
                    "end",
                    sketch.point(far.end).distance(sketch.point(far.center)),
                ),
            ] {
                if (reach - 10.0).abs() > 1e-6 {
                    found.push(format!(
                        "the far arc's {end} lies {reach} from its centre, not 10"
                    ));
                }
            }
            for side in [SegmentId(0), SegmentId(1)] {
                let length = sketch.segment_length(side);
                if (length - 40.0).abs() > 1e-6 {
                    found.push(format!("the slot's side {side:?} is {length} long, not 40"));
                }
            }
            found.extend(still_tied(sketch));
            for complaint in found {
                complaints.push(format!("drawn {direction}, {order:?}: {complaint}"));
            }
        }
    }
    complaints
}

#[test]
fn a_tangency_to_one_arc_of_a_slot_lands_with_both_radii_and_both_sides_kept_in_every_click_order_and_direction()
 {
    let complaints = complaints_about_the_slot(false, &|_| {}, &|_| None);

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn a_tangency_to_one_arc_of_a_slot_whose_far_radius_is_typed_lands_with_both_radii_and_both_sides_kept_in_every_click_order_and_direction()
 {
    let complaints = complaints_about_the_slot(true, &|_| {}, &|_| None);

    assert!(complaints.is_empty(), "{complaints:#?}");
}

fn a_fixed_circle_of_typed_diameter(document: &mut PartDocument) -> Element {
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::New(DVec2::new(20.0, 20.0)),
        radius: 5.0,
        rim: Vec::new(),
        construction: false,
    });
    let circle = larissa_sketch::CircleId(0);
    a_value_typed(document, DimensionTarget::Diameter(circle), 10.0);
    fixed(document, Element::Circle(circle));
    Element::Circle(circle)
}

#[test]
fn a_tangency_between_a_fixed_circle_of_typed_diameter_and_a_fixed_trait_off_its_rim_is_refused_in_every_click_order_and_direction()
 {
    let complaints = complaints_in_every_order(
        |rightwards| {
            let mut document = a_blank_sketch();
            let circle = a_fixed_circle_of_typed_diameter(&mut document);
            let (left, right) = (DVec2::new(10.0, 26.0), DVec2::new(30.0, 26.0));
            let (start, end) = if rightwards {
                (left, right)
            } else {
                (right, left)
            };
            document.apply(Operation::AddSegment {
                sketch: 0,
                start: PointRef::New(start),
                end: PointRef::New(end),
                construction: false,
            });
            fixed(&mut document, Element::Segment(SegmentId(0)));
            (document, circle, SegmentId(0))
        },
        ["rightwards", "leftwards"],
        Expected::Refused,
    );

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn a_tangency_between_a_fixed_circle_of_typed_diameter_and_a_level_trait_from_a_fixed_point_is_refused_in_every_click_order_and_direction()
 {
    let complaints = complaints_in_every_order(
        |from_the_fixed_point| {
            let mut document = a_blank_sketch();
            let circle = a_fixed_circle_of_typed_diameter(&mut document);
            let anchor = a_point_held_on(&mut document, (10.0, 30.0), Vec::new());
            fixed(&mut document, Element::Point(anchor));
            let other = PointRef::New(DVec2::new(30.0, 30.0));
            let (start, end) = if from_the_fixed_point {
                (PointRef::Existing(anchor), other)
            } else {
                (other, PointRef::Existing(anchor))
            };
            document.apply(Operation::AddSegment {
                sketch: 0,
                start,
                end,
                construction: false,
            });
            landed(
                &mut document,
                Rule::Parallel,
                &the_trait_and_the_axis(SketchAxis::U),
            );
            let typed = document.apply(Operation::SetDimension {
                sketch: 0,
                target: DimensionTarget::Length(SegmentId(0)),
                value: 20.0.into(),
                placement: None,
            });
            assert_eq!(
                typed,
                Some(Outcome::Dimension(DimensionOutcome::Geometry(
                    LengthOutcome::Exact
                ))),
                "the trait's length does not land"
            );
            (document, circle, SegmentId(0))
        },
        ["from the fixed point", "to the fixed point"],
        Expected::Refused,
    );

    assert!(complaints.is_empty(), "{complaints:#?}");
}

fn the_slot_s_lower_left_corner(document: &PartDocument) -> PointId {
    document.sketches()[0].arcs()[0].end
}

#[test]
fn a_tangency_to_one_arc_of_a_slot_already_tangent_to_a_circle_lands_in_every_click_order_and_direction()
 {
    let circle = larissa_sketch::CircleId(0);
    let complaints = complaints_about_the_slot(
        false,
        &|document| {
            document.apply(Operation::AddCircle {
                sketch: 0,
                center: PointRef::New(DVec2::new(40.0, 0.0)),
                radius: 10.0,
                rim: Vec::new(),
                construction: false,
            });
            a_tangency_landed(document, circle, SegmentId(0));
        },
        &|sketch| {
            let (centre, radius) = the_round_curve(sketch, Element::Circle(circle));
            let (start, end) = sketch.endpoints(SegmentId(0));
            let across = (end - start).normalize().perp_dot(centre - start).abs();
            let tolerance =
                larissa_sketch::precision::drawing_size(sketch) * larissa_sketch::precision::SOLVED;
            ((across - radius).abs() >= tolerance).then(|| {
                format!(
                    "the circle beside the slot lies {across} from its bottom side, \
                     not one radius {radius}"
                )
            })
        },
    );

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn a_tangency_to_one_arc_of_a_slot_held_at_a_typed_distance_from_a_point_lands_in_every_click_order_and_direction()
 {
    let typed = DVec2::new(20.0, 10.0).distance(DVec2::new(40.0, -20.0));
    let complaints = complaints_about_the_slot(
        false,
        &|document| {
            let corner = the_slot_s_lower_left_corner(document);
            let free = a_point_held_on(document, (40.0, -20.0), Vec::new());
            a_distance_typed(document, corner, free, typed);
        },
        &|sketch| {
            let corner = sketch.arcs()[0].end;
            let free = sketch
                .dimensions()
                .iter()
                .find_map(|dimension| match dimension.target {
                    DimensionTarget::Distance { to, .. } => Some(to),
                    _ => None,
                })
                .expect("the typed distance is kept");
            let apart = sketch.point(corner).distance(sketch.point(free));
            ((apart - typed).abs() > 1e-6).then(|| {
                format!("the corner lies {apart} from the free point, not the {typed} typed")
            })
        },
    );

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn a_tangency_to_one_arc_of_a_slot_tied_to_the_origin_by_a_typed_trait_lands_in_every_click_order_and_direction()
 {
    let typed = DVec2::new(20.0, 10.0).length();
    let tie = SegmentId(2);
    let complaints = complaints_about_the_slot(
        false,
        &|document| {
            let corner = the_slot_s_lower_left_corner(document);
            document.apply(Operation::AddSegment {
                sketch: 0,
                start: PointRef::Existing(PointId(0)),
                end: PointRef::Existing(corner),
                construction: false,
            });
            a_value_typed(document, DimensionTarget::Length(tie), typed);
        },
        &|sketch| {
            let (start, end) = sketch.endpoints(tie);
            let length = sketch.segment_length(tie);
            let corner = sketch.point(sketch.arcs()[0].end);
            let off = start.length() + end.distance(corner);
            ((length - typed).abs() > 1e-6 || off > 1e-6).then(|| {
                format!(
                    "the tie runs {start} to {end}, {length} long, the corner at {corner}: \
                     not {typed} from the origin to the corner"
                )
            })
        },
    );

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn a_tangency_picked_trait_first_to_an_ellipse_a_trait_crosses_through_its_centre_lands_with_the_ellipse_as_drawn()
 {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddEllipse {
        sketch: 0,
        center: PointRef::New(DVec2::new(20.0, 15.0)),
        first: [
            PointRef::New(DVec2::new(-20.0, 15.0)),
            PointRef::New(DVec2::new(60.0, 15.0)),
        ],
        second: [
            PointRef::New(DVec2::new(20.0, -5.0)),
            PointRef::New(DVec2::new(20.0, 35.0)),
        ],
        construction: false,
        drawn: None,
    });
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(0.0, 0.0)),
        end: PointRef::New(DVec2::new(40.0, 30.0)),
        construction: false,
    });
    let ellipse = EllipseId(0);
    let segment = last_trait(&document.sketches()[0]);
    let rule = the_rule(
        &document,
        Rule::Tangent,
        &[
            RulePick::Element(Element::Segment(segment)),
            RulePick::Element(Element::Ellipse(ellipse)),
        ],
    );
    let before = document.sketches()[0].clone();
    let shape = before.ellipses()[0];
    let ellipse_points = [shape.center]
        .into_iter()
        .chain([shape.first, shape.second].into_iter().flat_map(|axis| {
            let side = before.segments()[axis.0];
            [side.start, side.end]
        }))
        .collect::<Vec<_>>();
    let recorded = steps(&document);

    let outcome = document.apply(Operation::Constrain {
        sketch: 0,
        constraint: rule,
    });

    assert_eq!(outcome, None, "{rule:?} was refused");
    assert_eq!(steps(&document), recorded + 1, "the rule is a step");
    let sketch = &document.sketches()[0];
    let kept = sketch.constraints().iter().find_map(|held| match *held {
        Constraint::EllipseTangent {
            ellipse: on,
            segment: along,
            from,
            ..
        } if on == ellipse && along == segment => Some(from),
        _ => None,
    });
    assert_eq!(
        kept,
        Some(larissa_sketch::LaidFrom::Trait),
        "the tangency is kept as laid from the trait clicked first"
    );
    for point in ellipse_points {
        assert!(
            sketch.point(point).distance(before.point(point)) < 1e-9,
            "the ellipse's {point:?} moved from {} to {}",
            before.point(point),
            sketch.point(point)
        );
    }
    let half = |axis: SegmentId| {
        let (from, to) = sketch.endpoints(axis);
        (to - from) / 2.0
    };
    let (start, end) = sketch.endpoints(segment);
    let normal = (end - start).normalize().perp();
    let across = normal.dot(sketch.point(shape.center) - start).abs();
    let reach = normal
        .dot(half(shape.first))
        .hypot(normal.dot(half(shape.second)));
    let tolerance =
        larissa_sketch::precision::drawing_size(sketch) * larissa_sketch::precision::SOLVED;
    assert!(
        (across - reach).abs() < tolerance,
        "the trait's line lies {across} from the ellipse's centre, where touching it is {reach}"
    );
}

#[test]
fn a_tangency_to_a_trait_cutting_an_arc_off_its_centre_keeps_the_arc_on_the_side_it_was_drawn_on() {
    let arc = Element::Arc(larissa_sketch::ArcId(0));
    let off = DVec2::new(-3.0, 4.0);
    let mut complaints = Vec::new();
    for arc_fixed in [false, true] {
        complaints.extend(
            complaints_in_every_order(
                |outwards| {
                    let mut document = a_free_arc();
                    if arc_fixed {
                        fixed(&mut document, arc);
                    }
                    let (from, to) = (off, DVec2::new(40.0, 30.0) + off);
                    let (start, end) = if outwards { (from, to) } else { (to, from) };
                    document.apply(Operation::AddSegment {
                        sketch: 0,
                        start: PointRef::New(start),
                        end: PointRef::New(end),
                        construction: false,
                    });
                    let segment = last_trait(&document.sketches()[0]);
                    (document, arc, segment)
                },
                ["outwards", "inwards"],
                Expected::Lands,
            )
            .into_iter()
            .map(|complaint| format!("arc fixed {arc_fixed}, {complaint}")),
        );
    }

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn parallel_to_v_brings_a_point_held_on_an_arc_onto_its_curve_without_collapsing_the_arc() {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddArc {
        sketch: 0,
        center: PointRef::New(DVec2::new(0.0, 6.0)),
        start: PointRef::New(DVec2::new(-3.0, 6.0)),
        end: PointRef::New(DVec2::new(0.0, 9.0)),
        construction: false,
    });
    let arc = larissa_sketch::ArcId(0);
    let held = a_point_held_on(&mut document, (3.0, 6.0), vec![Support::Arc(arc)]);
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::Existing(PointId(0)),
        end: PointRef::Existing(held),
        construction: false,
    });
    let rule = the_rule(
        &document,
        Rule::Parallel,
        &the_trait_and_the_axis(SketchAxis::V),
    );
    let recorded = steps(&document);

    let mut laid = document.clone();
    let outcome = laid.apply(Operation::Constrain {
        sketch: 0,
        constraint: rule,
    });

    if outcome == Some(Outcome::RuleRefused) {
        refused_with_the_drawing_unchanged(document, rule, Some(Element::Arc(arc)));
        return;
    }
    assert_eq!(outcome, None, "the parallel was neither laid nor refused");
    let sketch = &laid.sketches()[0];
    assert!(sketch.carries(rule), "the rule is kept");
    assert_eq!(steps(&laid), recorded + 1, "the rule is a step");
    let (start, end) = sketch.endpoints(SegmentId(0));
    assert!(
        (start.x - end.x).abs() < 1e-6,
        "the trait stands upright: {start} to {end}"
    );
    let centre = sketch.point(sketch.arc(arc).center);
    let radius = sketch.arc_radius(arc);
    let reach = sketch.point(held).distance(centre);
    let tolerance =
        larissa_sketch::precision::drawing_size(sketch) * larissa_sketch::precision::SOLVED;
    assert!(
        (reach - radius).abs() < tolerance,
        "the point held on the arc lies {reach} from its centre, at {}, not one radius {radius}",
        sketch.point(held),
    );
    assert!(
        radius > 1.5,
        "the arc drawn with a radius of 3 collapsed to {radius}, its centre now at {centre}",
    );
}

/// An ellipse 6 across and 4 high whose first axis runs from a corner of its
/// own laid on the origin, along U or along V when `upright`, the origin held
/// on the curve by « Coïncidence ».
fn an_ellipse_whose_first_axis_ends_on_the_origin(upright: bool) -> PartDocument {
    let turned = |x: f64, y: f64| match upright {
        true => DVec2::new(y, x),
        false => DVec2::new(x, y),
    };
    let mut document = a_blank_sketch();
    document.apply(Operation::AddEllipse {
        sketch: 0,
        center: PointRef::New(turned(3.0, 0.0)),
        first: [PointRef::New(DVec2::ZERO), PointRef::New(turned(6.0, 0.0))],
        second: [
            PointRef::New(turned(3.0, -2.0)),
            PointRef::New(turned(3.0, 2.0)),
        ],
        construction: false,
        drawn: None,
    });
    landed(
        &mut document,
        Rule::Coincident,
        &[
            RulePick::Element(Element::Point(PointId(0))),
            RulePick::Element(Element::Ellipse(EllipseId(0))),
        ],
    );
    document
}

#[test]
fn the_centre_of_an_ellipse_through_the_origin_put_on_the_axis_across_is_refused_or_keeps_the_origin_on_it()
 {
    for (upright, axis) in [(false, SketchAxis::V), (true, SketchAxis::U)] {
        let document = an_ellipse_whose_first_axis_ends_on_the_origin(upright);
        let ellipse = EllipseId(0);
        let rule = Constraint::OnAxis {
            point: document.sketches()[0].ellipses()[ellipse.0].center,
            axis,
        };

        let mut laid = document.clone();
        let outcome = laid.apply(Operation::Constrain {
            sketch: 0,
            constraint: rule,
        });

        if outcome == Some(Outcome::RuleRefused) {
            refused_with_the_drawing_unchanged(document, rule, Some(Element::Ellipse(ellipse)));
            continue;
        }
        assert_eq!(
            outcome, None,
            "the centre on {axis:?} was neither laid nor refused"
        );
        let sketch = &laid.sketches()[0];
        assert!(sketch.carries(rule), "the rule is kept");
        let origin = sketch.point(PointId(0));
        let off = sketch.distance_to_ellipse(ellipse, origin);
        let tolerance =
            larissa_sketch::precision::drawing_size(sketch) * larissa_sketch::precision::SOLVED;
        assert!(
            off < tolerance,
            "the centre on {axis:?} lands with the origin at {origin}, {off} off the ellipse about {}",
            sketch.point(sketch.ellipses()[ellipse.0].center),
        );
    }
}

#[derive(Clone, Copy, Debug)]
enum Wall {
    Fixed,
    FixedAslant,
    TypedOnAFixedFoot { upright: bool },
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Outline {
    Free,
    SquaredOnAFixedCorner,
}

/// An outline from (10, 10) to (50, 50), held as `outline` says, its top
/// right corner rounded by an arc r 10 about (40, 40), and a trait from
/// (60, 0) to (60, 60), held as `wall` says — or, aslant, 60 long and
/// turned 30° off the upright, 20 from the arc's centre across its curve.
fn an_outline_rounded_at_a_corner_and_an_upright(
    outline: Outline,
    wall: Wall,
    upwards: bool,
) -> (PartDocument, SegmentId) {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddArc {
        sketch: 0,
        center: PointRef::New(DVec2::new(40.0, 40.0)),
        start: PointRef::New(DVec2::new(50.0, 40.0)),
        end: PointRef::New(DVec2::new(40.0, 50.0)),
        construction: false,
    });
    let arc = document.sketches()[0].arcs()[0];
    let corners: Vec<PointId> = [(10.0, 50.0), (10.0, 10.0), (50.0, 10.0)]
        .into_iter()
        .map(|at| a_point_held_on(&mut document, at, Vec::new()))
        .collect();
    let around = [arc.end, corners[0], corners[1], corners[2], arc.start];
    for side in around.windows(2) {
        document.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::Existing(side[0]),
            end: PointRef::Existing(side[1]),
            construction: false,
        });
    }
    if outline == Outline::SquaredOnAFixedCorner {
        for (side, axis) in [
            (SegmentId(0), SketchAxis::U),
            (SegmentId(1), SketchAxis::V),
            (SegmentId(2), SketchAxis::U),
            (SegmentId(3), SketchAxis::V),
        ] {
            landed(
                &mut document,
                Rule::Parallel,
                &[
                    RulePick::Element(Element::Segment(side)),
                    RulePick::Axis(axis),
                ],
            );
        }
        fixed(&mut document, Element::Point(corners[1]));
    }
    let (foot, head) = match wall {
        Wall::FixedAslant => {
            let across = DVec2::from_angle(30f64.to_radians());
            let middle = DVec2::new(40.0, 40.0) + across * 20.0;
            (middle - across.perp() * 30.0, middle + across.perp() * 30.0)
        }
        _ => (DVec2::new(60.0, 0.0), DVec2::new(60.0, 60.0)),
    };
    let (start, end) = if upwards { (foot, head) } else { (head, foot) };
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(start),
        end: PointRef::New(end),
        construction: false,
    });
    let upright = last_trait(&document.sketches()[0]);
    match wall {
        Wall::Fixed | Wall::FixedAslant => fixed(&mut document, Element::Segment(upright)),
        Wall::TypedOnAFixedFoot { upright: held } => {
            a_value_typed(&mut document, DimensionTarget::Length(upright), 60.0);
            let segment = document.sketches()[0].segments()[upright.0];
            let foot = if upwards { segment.start } else { segment.end };
            fixed(&mut document, Element::Point(foot));
            if held {
                landed(
                    &mut document,
                    Rule::Parallel,
                    &[
                        RulePick::Element(Element::Segment(upright)),
                        RulePick::Axis(SketchAxis::V),
                    ],
                );
            }
        }
    }
    (document, upright)
}

/// What the arc lost once the tangency is laid, against the drawing `before`:
/// its sweep, its `radius` at either end, or the place of a point `held`.
fn what_the_rounded_corner_lost(
    before: &Sketch,
    sketch: &Sketch,
    radius: f64,
    held: &[PointId],
) -> Vec<String> {
    let mut found = Vec::new();
    let arc = sketch.arcs()[0];
    let (drawn, sweep) = (
        before.arc_sweep(larissa_sketch::ArcId(0)),
        sketch.arc_sweep(larissa_sketch::ArcId(0)),
    );
    if (sweep - drawn).abs() > 1e-6 {
        found.push(format!(
            "the arc sweeps {sweep} rad, not the {drawn} drawn, its centre gone from {} to {}",
            before.point(arc.center),
            sketch.point(arc.center)
        ));
    }
    for (end, at) in [("start", arc.start), ("end", arc.end)] {
        let reach = sketch.point(at).distance(sketch.point(arc.center));
        if (reach - radius).abs() > 1e-6 {
            found.push(format!(
                "the arc's {end} lies {reach} from its centre {}, not {radius}",
                sketch.point(arc.center)
            ));
        }
    }
    for &point in held {
        let (now, was) = (sketch.point(point), before.point(point));
        if now.distance(was) > 1e-9 {
            found.push(format!("the fixed {point:?} went from {was} to {now}"));
        }
    }
    found
}

fn complaints_about_the_rounded_corner(outline: Outline, wall: Wall) -> Vec<String> {
    let corner = Element::Arc(larissa_sketch::ArcId(0));
    let mut complaints = Vec::new();
    for (upwards, direction) in [(true, "upwards"), (false, "downwards")] {
        for order in [Picked::TraitFirst, Picked::CurveFirst] {
            let (mut document, upright) =
                an_outline_rounded_at_a_corner_and_an_upright(outline, wall, upwards);
            let before = document.sketches()[0].clone();
            let expected = match outline {
                Outline::Free => Expected::Lands,
                Outline::SquaredOnAFixedCorner => Expected::LandsOrRefused,
            };
            let mut found: Vec<String> =
                what_the_tangency_breaks(&mut document, corner, upright, order, expected)
                    .into_iter()
                    .collect();
            let sketch = &document.sketches()[0];
            let segment = sketch.segments()[upright.0];
            let held: Vec<PointId> = match (wall, upwards) {
                (Wall::Fixed | Wall::FixedAslant, _) => vec![segment.start, segment.end],
                (Wall::TypedOnAFixedFoot { .. }, true) => vec![segment.start],
                (Wall::TypedOnAFixedFoot { .. }, false) => vec![segment.end],
            };
            let held = match outline {
                Outline::Free => held,
                Outline::SquaredOnAFixedCorner => [held, vec![sketch.segments()[1].end]].concat(),
            };
            found.extend(what_the_rounded_corner_lost(&before, sketch, 10.0, &held));
            if matches!(wall, Wall::TypedOnAFixedFoot { upright: true }) {
                let (start, end) = sketch.endpoints(upright);
                if (end.x - start.x).abs() > 1e-6 {
                    found.push(format!("the upright leans, from {start} to {end}"));
                }
            }
            if outline == Outline::SquaredOnAFixedCorner {
                for side in (0..4).map(SegmentId) {
                    let (start, end) = sketch.endpoints(side);
                    if (end.x - start.x).abs().min((end.y - start.y).abs()) > 1e-6 {
                        found.push(format!(
                            "the outline's side {side:?} leans, from {start} to {end}"
                        ));
                    }
                }
            }
            let length = sketch.segment_length(upright);
            if (length - 60.0).abs() > 1e-6 {
                found.push(format!("the upright is {length} long, not 60"));
            }
            for complaint in found {
                complaints.push(format!("drawn {direction}, {order:?}: {complaint}"));
            }
        }
    }
    complaints
}

#[test]
fn a_tangency_to_the_rounded_corner_of_a_free_outline_against_a_fixed_trait_lands_with_the_radius_kept_in_every_click_order_and_direction()
 {
    let complaints = complaints_about_the_rounded_corner(Outline::Free, Wall::Fixed);

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn a_tangency_to_the_rounded_corner_of_a_free_outline_against_an_upright_of_typed_length_on_a_fixed_foot_lands_with_the_radius_kept_in_every_click_order_and_direction()
 {
    let complaints = complaints_about_the_rounded_corner(
        Outline::Free,
        Wall::TypedOnAFixedFoot { upright: true },
    );

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn a_tangency_to_the_rounded_corner_of_a_free_outline_against_a_trait_of_typed_length_free_to_turn_on_a_fixed_foot_lands_with_the_radius_kept_in_every_click_order_and_direction()
 {
    let complaints = complaints_about_the_rounded_corner(
        Outline::Free,
        Wall::TypedOnAFixedFoot { upright: false },
    );

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn a_tangency_to_the_rounded_corner_of_a_squared_outline_on_a_fixed_corner_never_turns_the_arc_s_sweep_in_every_click_order_and_direction()
 {
    let mut complaints = Vec::new();
    for (wall, against) in [
        (Wall::Fixed, "a fixed trait"),
        (
            Wall::TypedOnAFixedFoot { upright: true },
            "an upright of typed length on a fixed foot",
        ),
    ] {
        for complaint in complaints_about_the_rounded_corner(Outline::SquaredOnAFixedCorner, wall) {
            complaints.push(format!("against {against}, {complaint}"));
        }
    }

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn a_tangency_to_the_rounded_corner_of_a_free_outline_against_a_fixed_trait_aslant_lands_with_the_radius_and_the_sweep_kept_in_every_click_order_and_direction()
 {
    let complaints = complaints_about_the_rounded_corner(Outline::Free, Wall::FixedAslant);

    assert!(complaints.is_empty(), "{complaints:#?}");
}

/// The operations the tools record, click for click: « Ligne » from (80, −40)
/// to (80, 80), then « Fixe » on it; « Arc » about (40, 40) from (60, 40) to
/// (40, 60); « Ligne » from the arc's end round (−20, 60), (−20, −20),
/// (60, −20) back onto its start, a « Perpendiculaire » laid at each corner as
/// the tool lays it.
fn the_outline_the_tools_draw_rounded_beside_a_fixed_trait() -> PartDocument {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(80.0, -40.0)),
        end: PointRef::New(DVec2::new(80.0, 80.0)),
        construction: false,
    });
    fixed(&mut document, Element::Segment(SegmentId(0)));
    let (centre, start, end) = (
        DVec2::new(40.0, 40.0),
        DVec2::new(60.0, 40.0),
        DVec2::new(40.0, 60.0),
    );
    document.apply(Operation::AddArc {
        sketch: 0,
        center: PointRef::New(centre),
        start: PointRef::New(start),
        end: PointRef::New(centre + DVec2::from_angle((end - centre).to_angle()) * 20.0),
        construction: false,
    });
    let arc = document.sketches()[0].arcs()[0];
    let mut from = arc.end;
    let mut previous: Option<SegmentId> = None;
    for to in [
        PointRef::New(DVec2::new(-20.0, 60.0)),
        PointRef::New(DVec2::new(-20.0, -20.0)),
        PointRef::New(DVec2::new(60.0, -20.0)),
        PointRef::Existing(arc.start),
    ] {
        document.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::Existing(from),
            end: to,
            construction: false,
        });
        let drawn = last_trait(&document.sketches()[0]);
        from = document.sketches()[0].segments()[drawn.0].end;
        if let Some(first) = previous {
            document.apply(Operation::Constrain {
                sketch: 0,
                constraint: Constraint::Perpendicular {
                    first,
                    second: drawn,
                },
            });
        }
        previous = Some(drawn);
    }
    document
}

#[test]
fn a_tangency_to_the_rounded_corner_of_the_outline_the_tools_draw_against_a_fixed_trait_lands_with_the_radius_the_sides_and_the_right_angles_kept_in_both_click_orders()
 {
    let corner = Element::Arc(larissa_sketch::ArcId(0));
    let wall = SegmentId(0);
    let sides = [
        (SegmentId(1), 60.0),
        (SegmentId(2), 80.0),
        (SegmentId(3), 80.0),
        (SegmentId(4), 60.0),
    ];
    let mut complaints = Vec::new();
    for order in [Picked::TraitFirst, Picked::CurveFirst] {
        let mut document = the_outline_the_tools_draw_rounded_beside_a_fixed_trait();
        let before = document.sketches()[0].clone();
        let mut found: Vec<String> =
            what_the_tangency_breaks(&mut document, corner, wall, order, Expected::Lands)
                .into_iter()
                .collect();
        let sketch = &document.sketches()[0];
        let segment = sketch.segments()[wall.0];
        found.extend(what_the_rounded_corner_lost(
            &before,
            sketch,
            20.0,
            &[segment.start, segment.end],
        ));
        for (side, drawn) in sides {
            let length = sketch.segment_length(side);
            if (length - drawn).abs() > 1e-6 {
                found.push(format!("the side {side:?} is {length} long, not {drawn}"));
            }
        }
        for pair in sides.windows(2) {
            let along = |side: SegmentId| {
                let (start, end) = sketch.endpoints(side);
                (end - start).normalize()
            };
            let skew = along(pair[0].0).dot(along(pair[1].0));
            if skew.abs() > 1e-6 {
                found.push(format!(
                    "the corner between {:?} and {:?} is no longer square: cos {skew}",
                    pair[0].0, pair[1].0
                ));
            }
        }
        for complaint in found {
            complaints.push(format!("{order:?}: {complaint}"));
        }
    }

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn the_centre_of_an_ellipse_through_the_origin_put_on_the_axis_across_lands_with_the_origin_on_it()
{
    let mut astray = Vec::new();
    for (upright, axis) in [(false, SketchAxis::V), (true, SketchAxis::U)] {
        let mut document = an_ellipse_whose_first_axis_ends_on_the_origin(upright);
        let ellipse = EllipseId(0);
        let rule = Constraint::OnAxis {
            point: document.sketches()[0].ellipses()[ellipse.0].center,
            axis,
        };
        let recorded = steps(&document);

        let outcome = document.apply(Operation::Constrain {
            sketch: 0,
            constraint: rule,
        });

        let sketch = &document.sketches()[0];
        let origin = sketch.point(PointId(0));
        let off = sketch.distance_to_ellipse(ellipse, origin);
        let tolerance =
            larissa_sketch::precision::drawing_size(sketch) * larissa_sketch::precision::SOLVED;
        let laid = outcome.is_none() && sketch.carries(rule) && steps(&document) == recorded + 1;
        if !laid || off >= tolerance {
            astray.push(format!(
                "the centre on {axis:?}: {outcome:?}, the rule kept {}, with the origin at \
                 {origin}, {off} off the ellipse about {}",
                sketch.carries(rule),
                sketch.point(sketch.ellipses()[ellipse.0].center),
            ));
        }
        let oval = sketch.ellipses()[ellipse.0];
        for (held, drawn) in [(oval.first, 6.0), (oval.second, 4.0)] {
            let length = sketch.segment_length(held);
            if ((length - drawn) / drawn).abs() > 1e-6 {
                astray.push(format!(
                    "the centre on {axis:?}: the axis drawn {drawn} long comes out {length}",
                ));
            }
        }
    }
    assert!(astray.is_empty(), "{}", astray.join("\n"));
}

fn a_trait_ending_held_on_a_circle_s_rim() -> (PartDocument, PointId, PointId) {
    let mut document = a_blank_sketch();
    document.apply(Operation::AddCircle {
        sketch: 0,
        center: PointRef::New(DVec2::new(50.0, 40.0)),
        radius: 60.0,
        rim: vec![PointRef::New(DVec2::new(50.0, 100.0))],
        construction: false,
    });
    let rim_point = PointId(document.sketches()[0].points().len() - 1);
    document.apply(Operation::AddSegment {
        sketch: 0,
        start: PointRef::New(DVec2::new(-20.0, -15.0)),
        end: PointRef::Held {
            at: DVec2::new(98.0, 76.0),
            on: vec![Support::Circle(larissa_sketch::CircleId(0))],
        },
        construction: false,
    });
    let sketch = &document.sketches()[0];
    let end = sketch.segments()[0].end;
    assert!(
        sketch
            .holds_on(end)
            .contains(&Support::Circle(larissa_sketch::CircleId(0)))
            && sketch
                .holds_on(rim_point)
                .contains(&Support::Circle(larissa_sketch::CircleId(0))),
        "the trait's end and the rim point are held on the circle as the tools lay them"
    );
    (document, end, rim_point)
}

#[test]
fn a_tangency_to_a_trait_whose_end_is_held_on_the_circle_s_rim_lands_touching_at_that_end_in_both_click_orders()
 {
    let circle = Element::Circle(larissa_sketch::CircleId(0));
    let mut complaints = Vec::new();
    for order in [Picked::TraitFirst, Picked::CurveFirst] {
        let (mut document, end, rim_point) = a_trait_ending_held_on_a_circle_s_rim();
        if let Some(complaint) =
            what_the_tangency_breaks(&mut document, circle, SegmentId(0), order, Expected::Lands)
        {
            complaints.push(format!("{order:?}: {complaint}"));
            continue;
        }
        let sketch = &document.sketches()[0];
        let (centre, radius) = the_round_curve(sketch, circle);
        let size = larissa_sketch::precision::drawing_size(sketch);
        let solved = size * larissa_sketch::precision::SOLVED;
        let (start, finish) = sketch.endpoints(SegmentId(0));
        let along = (finish - start).normalize();
        let foot = start + along * along.dot(centre - start);
        let touch = sketch.point(end);
        for (name, point) in [
            ("the trait's end", touch),
            ("the rim point", sketch.point(rim_point)),
        ] {
            let off = (point.distance(centre) - radius).abs();
            if off >= solved {
                complaints.push(format!(
                    "{order:?}: {name} {point} stands {off} off the rim of radius {radius} about {centre}"
                ));
            }
        }
        if foot.distance(touch) >= size * larissa_sketch::precision::USE {
            complaints.push(format!(
                "{order:?}: the trait touches the circle at {foot}, not at its end {touch}"
            ));
        }
        let origin = sketch.point(PointId(0));
        if origin.length() >= solved {
            complaints.push(format!("{order:?}: the fixed origin moved to {origin}"));
        }
    }

    assert!(complaints.is_empty(), "{complaints:#?}");
}

#[test]
fn a_tangency_to_a_fixed_trait_whose_end_is_held_on_the_rim_of_a_fixed_circle_is_refused_in_both_click_orders()
 {
    let circle = Element::Circle(larissa_sketch::CircleId(0));
    let mut complaints = Vec::new();
    for order in [Picked::TraitFirst, Picked::CurveFirst] {
        let (mut document, _, _) = a_trait_ending_held_on_a_circle_s_rim();
        fixed(&mut document, circle);
        fixed(&mut document, Element::Segment(SegmentId(0)));
        if let Some(complaint) = what_the_tangency_breaks(
            &mut document,
            circle,
            SegmentId(0),
            order,
            Expected::Refused,
        ) {
            complaints.push(format!("{order:?}: {complaint}"));
        }
    }

    assert!(complaints.is_empty(), "{complaints:#?}");
}
