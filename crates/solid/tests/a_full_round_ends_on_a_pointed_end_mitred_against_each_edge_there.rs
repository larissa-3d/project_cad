//! A full round ending on a pointed end, seen from above, filleted in one step
//! with the two edges of the point. The plate is 30 long, 6 wide and 10 high,
//! its top (0, 0), (30, 0), the tip, (30, 6), (0, 6), raised as `larissa_part`
//! builds a step: its floor numbered nought, its top one, then one wall for
//! each run of the outline in order — the front two, the point's front three,
//! the point's back four, the back five, and the square left end six. The
//! top's front and back edges, rounded at half the width, meet across the top
//! in one full round, as #698 lays it; each edge of the point meets one of
//! them at a corner, and the other edge of the point at the tip. Where #803
//! mitres a full round against the one edge across its end, here each point
//! edge's round is laid at the full round's radius and mitred against both its
//! neighbours on the vertical plane bisecting their walls, the three mitres
//! meeting at the crown, where the three cylinders touch. An operation of the
//! kernel on [`Body`], as #698's step on several edges is; the step of the
//! history that calls it comes with the application, in #701.
//!
//! Closes #843.
//! - The pointed end of this issue — tip (33,3) — filleted at 3 on its two
//!   long top edges and its two point edges, is built on the exact kernel and
//!   takes the value whole. The full round and each point round are cylinders
//!   of radius 3. Each point round meets the full round in the vertical plane
//!   through the corner (30,0) or (30,6) and the crown, and the two point
//!   rounds meet in the plane y = 3. The three mitres meet at the crown,
//!   (33 − 3√2, 3, 10). The body holds the volume arithmetic gives; its
//!   triangles are closed, uncrossed, and enclose that volume within the
//!   drawing's tolerance —
//!   `a_fillet_on_a_full_round_and_the_two_edges_of_its_pointed_end_mitres_each_point_round_against_its_neighbours_up_to_the_crown`
//! - The same body whatever the order the list names the four edges in —
//!   `a_fillet_on_a_full_round_and_the_two_edges_of_its_pointed_end_lays_the_same_body_whatever_the_order`.
//!   Read as: each of the 24 orders builds the body the first criterion
//!   holds, and the one the issue's order lays — the same matter, the same
//!   faces meeting by the same edges, each laid face read by the wall it was
//!   laid on, and the plate's flat faces at the same corners
//! - A sharper point, tip (39,3), with the crown at (39 − 3√10, 3, 10), and a
//!   blunter one, tip (32,3), with the crown at (32 − √13, 3, 10): built
//!   likewise —
//!   `a_fillet_on_a_full_round_and_the_two_edges_of_a_sharper_or_a_blunter_point_mitres_each_point_round_against_its_neighbours_up_to_the_crown`.
//!   Read as: every check of the first criterion, in each of the 24 orders,
//!   one body, the one the issue's order lays
//! - The same points chamfered at 3 stay built as on `main`, a hip whose flats
//!   meet at the crown —
//!   `a_chamfer_on_a_full_round_pair_s_edges_and_the_two_edges_of_a_pointed_end_stays_a_hip_whose_flats_meet_at_the_crown`.
//!   Read as: on the tips (33,3), (39,3) and (32,3), in each of the 24
//!   orders, the value taken whole, the body exact, closed and uncrossed, its
//!   volume what arithmetic gives; one flat for each edge, numbered in the
//!   order the list names them, each over its share of the top, facing
//!   halfway between the top's way and its wall's; the front's and the back's
//!   meeting in a ridge along the middle line, the four meeting at one vertex,
//!   the crown; one body, the one the issue's order lays
//! - No body of #698's, #699's or #803's tests changes — no test: those tests
//!   hold their own bodies, in
//!   `a_chamfer_and_a_fillet_take_several_edges_in_one_step.rs` and
//!   `a_chamfer_and_a_fillet_blend_the_corner_their_edges_meet_at.rs`, and run
//!   beside this file
//! - The ends of #894 are still built at the value `main` takes —
//!   `the_blunt_the_lopsided_and_the_bevelled_ends_are_still_filleted_at_the_value_main_takes`.
//!   Read as: at 3, the edges named as the issue names them — the front's top
//!   edge, the end's from front to back, the back's — the value taken as on
//!   `main` at c9fd987d, each body exact, closed and uncrossed: the blunt
//!   point, tip (31,3), 6/√10; the lopsided point, tip (33,2), 2; the bevelled
//!   end (0,0), (29,0), (30,1), (30,5), (29,6), (0,6), 1 with its end edge
//!   named and 1 with it left out. That one order only: on `main` these ends
//!   take other values in other orders, and the bevelled end is declined
//!   `Lost(Gone)` in four, which is #895's
//! - Decided on the way (2026-11-12): admitting an edge that meets one edge
//!   of the pair and a listed edge meeting the other also lets in a V-notched
//!   end, the point turned inwards — tips (27,3) and (28,3), the notch's two
//!   edges meeting at a concave corner, laid beside it as #801 lays two convex
//!   edges beside a concave one: the upright at the notch left sharp, each
//!   notch edge's round running on past its wall's end down to it, mitred
//!   against the other's in the plane y = 3, the crown at (27 − 3√2, 3, 10)
//!   and (28 − √13, 3, 10). `main` declines it in every order; kept, as the
//!   kernel should build every shape, and held in every order — built exact at
//!   3, one body, closed, uncrossed, its volume what arithmetic gives, its
//!   rounds and mitres held as the point's are —
//!   `a_fillet_on_a_full_round_and_the_two_edges_of_a_v_notched_end_mitres_each_notch_edge_s_round_against_its_neighbours_down_to_the_notch_whatever_the_order`
//! - Decided on the way, after the review (2026-11-12): a pointed or V-notched
//!   end whose shared corner — the tip, or the notch's bottom — has a third
//!   edge of the list, its upright, was declined `Unsupported` in every order.
//!   It built one body in 88 of its 120 orders and was declined in the other
//!   32, and one body in every order or a decline in every order is the rule
//!   (#822). #837's third slice builds the point's, its tip closed by a piece
//!   of sphere, below. The notch's stays declined: on the notch (27,3), the
//!   upright at its bottom named with the four top edges, in each of the 120
//!   orders; building it is #914 —
//!   `a_fillet_on_a_full_round_the_two_edges_of_a_v_notched_end_and_the_upright_at_the_notch_s_bottom_is_declined_as_unsupported_whatever_the_order`
//! - Decided on the way, after the review (2026-11-12): what the branch lets
//!   through beside the issue's end is held as the issue's end is — the value
//!   taken whole, every round over its share of the top on its own cylinder,
//!   each mitre in the vertical plane through its corner and its crown, each
//!   crown one vertex, the body exact, closed, uncrossed, its volume what
//!   arithmetic gives, one body in every order. A plate pointed at both ends,
//!   top (0,3), (3,0), (30,0), (33,3), (30,6), (3,6), filleted on its two long
//!   edges and its four point edges, the crowns at (3√2, 3, 10) and
//!   (33 − 3√2, 3, 10). Read as: in 48 of the 720 orders of the six, every
//!   order of each end's four edges — the front, the back and that end's two
//!   point edges — the two ends' point edges named side by side, in both
//!   pairings of the right end's with the left's —
//!   `a_fillet_on_a_full_round_pointed_at_both_ends_mitres_each_point_round_up_to_its_end_s_crown_whatever_the_order`;
//!   and all 720 in a campaign run by hand, out of the gate, which took some
//!   twelve minutes when first run and laid one body —
//!   `a_fillet_on_a_full_round_pointed_at_both_ends_mitres_each_point_round_up_to_its_end_s_crown_in_each_of_the_720_orders_of_its_six_edges`
//! - Decided on the way, after the review (2026-11-12): a plate pointed at one
//!   end, tip (33,3), and square at the other with that end's top edge named
//!   too, as #803 mitres it against the full round, the crowns at (3, 3, 10)
//!   and (33 − 3√2, 3, 10), in each of the 120 orders of the five —
//!   `a_fillet_on_a_full_round_pointed_at_one_end_and_square_at_the_other_mitres_each_end_s_rounds_up_to_its_crown_whatever_the_order`
//! - Decided on the way, after the review (2026-11-12): a lopsided point that
//!   would keep the full round, its long edges 30 and 31 long, top (0,0),
//!   (30,0), (98/3, 2), (31,6), (0,6): both point walls tangent to the circle
//!   of radius 3 about (29, 3), so that every round would reach the one crown,
//!   (29, 3, 10). Its value depended on the order, #895's — the 12 orders
//!   naming the point's front edge before the top's front edge took 3 and laid
//!   the mitred body, the 12 others took 2 — until #901 took for three edges
//!   in a row the least any takes alone: it takes 2 in every order now, the
//!   top kept, short of the full round. Raising it to the value asked is
//!   #894's. Pinned as it is, exact, closed and uncrossed —
//!   `a_fillet_on_a_full_round_and_the_two_edges_of_a_lopsided_point_tangent_to_one_circle_stops_short_of_the_full_round_whatever_the_order`
//! - Decided on the way, after the mutation run (2026-11-12): admitting an
//!   edge at a full round's end holds only an edge of the top meeting both
//!   edges of the pair, or one of them and another such edge meeting the
//!   other. A full round, the edge across its square end and the upright at
//!   one corner of that end — a full round meeting an upright, #837's, the
//!   upright lying off the face the pair meets across — was held here
//!   declined `Unsupported` in every order, until #837's second slice built
//!   it — no test: the decline went with that slice, and the body, its front
//!   corner closed by a piece of sphere and its back corner mitred, is held in
//!   `a_full_round_meets_the_round_of_an_upright_at_its_end_on_an_ellipse.rs`
//!   by
//!   `a_fillet_on_a_full_round_the_edge_across_its_end_and_the_upright_at_its_front_corner_closes_that_corner_with_a_piece_of_sphere_and_mitres_the_other_whatever_the_order`
//! - Found on the way, after the mutation run (2026-11-12): a full round and
//!   one edge of its point alone, tip (33,3), is not declined but stops short
//!   of the full round, at 6 − 3√2 with the top kept, in every order — and
//!   likewise with the edge across the square far end named too: the value is
//!   bounded before any pair forms, so no full round's end is read. Pinned as
//!   it is, exact, closed and uncrossed —
//!   `a_fillet_on_a_full_round_and_one_edge_of_its_point_alone_stops_short_of_the_full_round_whatever_the_order`,
//!   `a_fillet_on_a_full_round_one_edge_of_its_point_alone_and_its_square_far_end_s_edge_stops_short_of_the_full_round_whatever_the_order`
//! - Decided on the way, after slice 2's mutants (2026-11-12): an upright
//!   meeting one edge of a full round's pair at a convex corner is admitted
//!   only where every third edge of the list there is the edge at the pair's
//!   end, bounding the face that is gone and meeting both edges of the pair.
//!   The pointed end, tip (33,3), its four top edges named with the upright
//!   at one of its shoulders, (30,0) or (30,6) — where the third edge is the
//!   point's, meeting one edge of the pair alone — was held here declined
//!   `Unsupported` in each of the 120 orders of the five, at either shoulder,
//!   as one body in every order or a decline in every order is the rule
//!   (#822), until #911 built it — no test: the decline went with #911, and
//!   the bodies, each shoulder closed by a piece of sphere, are held under its
//!   block below
//!
//! Closes #837 — its third and last slice, the pointed end's tip. Its first
//! two slices, the mitres and the spheres, are held in
//! `a_full_round_meets_the_round_of_an_upright_at_its_end_on_an_ellipse.rs`.
//! - #843's pointed end, tip (33, 3), with its tip's upright named too,
//!   filleted at 3: built in every order, one body; the tip closed by the
//!   piece of sphere centred (33 − 3√2, 3, 7); the volume arithmetic gives —
//!   `a_fillet_on_a_full_round_the_two_edges_of_its_pointed_end_and_the_upright_at_its_tip_closes_the_tip_with_a_piece_of_sphere_whatever_the_order`.
//!   Read as: (33 − 3√2, 3, 7) one radius from both of the point's walls and
//!   under the top; in each of the 120 orders, the value taken whole; the body
//!   exact, closed, uncrossed, holding `1224 + 36√2 + (75 − 6√2)·9π/4`, which
//!   the booleans give too, and its triangles enclosing that within the
//!   drawing's tolerance; the top gone; the full round one face answering to
//!   both its edges' ranks, each point edge's round and the upright's round
//!   one face answering to its own, and the piece of sphere one face answering
//!   to the patch #699 numbers after every edge's, the next step numbering
//!   past it; the piece drawn on the sphere of 3 about (33 − 3√2, 3, 7) only,
//!   on the tip's side of the planes through that centre square to the point's
//!   two walls and over z = 7, and met there from outside; the full round
//!   drawn on its half cylinder over the front's and the back's shares only,
//!   never past the mitres at the shoulders; each point edge's round on its
//!   quarter cylinder over its share only, from its shoulder's mitre to the
//!   plane through the centre square to its wall; the upright's round on its
//!   cylinder about the vertical through (33 − 3√2, 3) only, turning from
//!   facing out of the point's front wall to facing out of its back wall,
//!   never above z = 7; each round met first from outside; the piece meeting
//!   each point edge's round along the quarter circle of that round's end
//!   section, from where the upright's round leaves its wall at z = 7 up to
//!   the crown, (33 − 3√2, 3, 10), and the upright's round along the arc
//!   z = 7 between its two feet, each drawn through the points between; the
//!   full round meeting each point edge's round on the vertical plane through
//!   their shoulder and the crown, drawn from the shoulder at z = 7 up to the
//!   crown; the full round sharing with the piece the crown and no other
//!   point, and no point with the upright's round; the two point edges' rounds
//!   sharing the crown only, no mitre left between them, and each with the
//!   upright's round its foot only; one vertex at the crown, where the full
//!   round, both point edges' rounds and the piece meet, and one at each foot,
//!   where the point's wall, its edge's round, the upright's round and the
//!   piece meet; the front, the back and the point's walls up to z = 7, the
//!   point's walls cut back to the upright's feet, and the floor given up to
//!   the upright's round along its arc; every face meeting the faces it bounds
//!   by one edge each, the piece the three rounds only; and every order laying
//!   the body the listed order lays
//! - Likewise tips (39, 3) and (32, 3) —
//!   `a_fillet_on_a_full_round_the_two_edges_of_a_sharper_or_a_blunter_point_and_the_upright_at_its_tip_closes_the_tip_with_a_piece_of_sphere_whatever_the_order`.
//!   Read as: every check of the first criterion, in each of the 120 orders,
//!   on the tip (39, 3), the piece about (39 − 3√10, 3, 7), holding
//!   `1152 + 36√10 + 81·atan 3 + (78 − 6√10)·9π/4`, and on the tip (32, 3),
//!   the piece about (32 − √13, 3, 7), holding
//!   `1236 + 12√13 + 81·atan(2/3) + (64 − 2√13)·9π/4`, each which the booleans
//!   give too
//! - Throughout, as far as this slice goes: the lists `main` builds keep their
//!   bodies — the chamfers above but the tongue's, the end edge with both
//!   uprights without the pair, and every one of these at 6.5 wide — no test:
//!   held by the first slice's test, in
//!   `a_full_round_meets_the_round_of_an_upright_at_its_end_on_an_ellipse.rs`,
//!   `the_lists_main_builds_at_the_end_of_a_block_6_or_6_5_wide_keep_their_bodies_in_every_order`,
//!   which this slice leaves as it is
//! - Throughout: no body of #698's, #699's, #803's or #843's tests changes —
//!   no test: those tests hold their own bodies, in
//!   `a_chamfer_and_a_fillet_take_several_edges_in_one_step.rs`,
//!   `a_chamfer_and_a_fillet_blend_the_corner_their_edges_meet_at.rs` and this
//!   file, and run beside the tests above. What changes is a decline, not a
//!   body: the decline of a pointed or V-notched end with the upright at its
//!   tip gives up the point, built above, keeps the notch, and is renamed for
//!   it `a_fillet_on_a_full_round_the_two_edges_of_a_v_notched_end_and_the_upright_at_the_notch_s_bottom_is_declined_as_unsupported_whatever_the_order`
//! - Decided on the way, after slice 3's review (2026-11-12): what lifting the
//!   decline lets in beside the issue's tips is held as the tips are, each
//!   list built in every order tried, one body, the value taken whole, exact,
//!   closed, uncrossed, its triangles enclosing the volume arithmetic gives;
//!   the face the full round lies along gone, every rank and every tip's patch
//!   answering to a face, the full round to both its edges' ranks; each closed
//!   tip's piece of sphere drawn on its sphere in its cell only, met there from
//!   outside, meeting the tip's three rounds and nothing else, the upright's
//!   round meeting the face across the plate, its two walls and the piece, one
//!   vertex at the crown; and every order laying the body the first lays, each
//!   patch read by the tip it closes. The top's mirror, the tip (33, 3) along
//!   the floor — the floor's front and back edges, its edges under the point's
//!   two walls and the upright at the tip — the piece about (33 − 3√2, 3, 3),
//!   holding `1224 + 36√2 + (75 − 6√2)·9π/4` as the top's does, by the mirror
//!   that takes the plate onto itself: in the gate, every order of the four
//!   edges along the floor, the upright named at each of the five places in
//!   turn, 24 of the 120 —
//!   `a_fillet_on_a_full_round_along_the_floor_the_two_edges_of_its_pointed_end_and_the_upright_at_its_tip_closes_the_tip_with_a_piece_of_sphere_whatever_the_order`;
//!   all 120 in the campaign —
//!   `a_fillet_on_a_full_round_along_the_floor_the_two_edges_of_its_pointed_end_and_the_upright_at_its_tip_closes_the_tip_with_a_piece_of_sphere_in_each_of_the_120_orders_of_its_five_edges`
//! - Likewise the plate pointed at both ends with the upright at each tip, its
//!   eight edges, both tips closed, about (33 − 3√2, 3, 7) and (3√2, 3, 7),
//!   holding `1062 + 72√2 + (84 − 12√2)·9π/4`, which the booleans give too. Its
//!   edges fall into four blocks — the front, the right tip's three, the back,
//!   the left tip's three — and the gate takes 8 of the 40320 orders: the
//!   blocks in each turn of their listed order, each block's edges as listed,
//!   and in each turn of its reverse, each block's edges reversed, so that each
//!   block is named first twice, once each way round, and each tip's upright
//!   last of its three in half the orders and first in the other half —
//!   `a_fillet_on_a_full_round_pointed_at_both_ends_and_the_upright_at_each_tip_closes_each_tip_with_a_piece_of_sphere_whichever_block_is_named_first`;
//!   the campaign takes every order of the four blocks, each tip's three as
//!   listed or reversed, 96 —
//!   `a_fillet_on_a_full_round_pointed_at_both_ends_and_the_upright_at_each_tip_closes_each_tip_with_a_piece_of_sphere_in_each_of_the_96_orders_of_its_blocks`
//! - Likewise that plate with the upright at its right tip alone, seven edges,
//!   the right tip closed and the left one mitred as #843 mitres it, holding
//!   `1143 + 72√2 + (75 − 12√2)·9π/4`, which the booleans give too: in the
//!   gate, 8 of the 5040 orders, its blocks the front, the right tip's three,
//!   the back and the left point's two, turned as above —
//!   `a_fillet_on_a_full_round_pointed_at_both_ends_and_the_upright_at_one_tip_closes_that_tip_with_a_piece_of_sphere_and_mitres_the_other_whichever_block_is_named_first`;
//!   in the campaign, 96 —
//!   `a_fillet_on_a_full_round_pointed_at_both_ends_and_the_upright_at_one_tip_closes_that_tip_with_a_piece_of_sphere_and_mitres_the_other_in_each_of_the_96_orders_of_its_blocks`
//! - Likewise the plate pointed at (33, 3) and square at its left end, its
//!   five top edges and the upright at the tip, the left end mitred as #803
//!   mitres it and the tip closed, holding `1260 + 36√2 + (69 − 6√2)·9π/4`,
//!   which the booleans give too: in the gate, 8 of the 720 orders, its blocks
//!   the front, the tip's three, the back and the left end's edge, turned as
//!   above —
//!   `a_fillet_on_a_full_round_pointed_at_one_end_square_at_the_other_its_edge_there_and_the_upright_at_the_tip_closes_the_tip_with_a_piece_of_sphere_whichever_block_is_named_first`;
//!   all 720 in the campaign —
//!   `a_fillet_on_a_full_round_pointed_at_one_end_square_at_the_other_its_edge_there_and_the_upright_at_the_tip_closes_the_tip_with_a_piece_of_sphere_in_each_of_the_720_orders_of_its_six_edges`
//! - Decided on the way, after slice 3's mutants (2026-11-12): an edge of the
//!   end meeting one edge of the pair is let in only where it meets the other
//!   too, or a listed edge of the top meets both it and the other; no other
//!   edge of the list stands for that one. A V-notched end with one of its
//!   notch's edges named, the other left out — the front edge on the notches
//!   (27,3) and (28,3), the back edge on (27,3) — alone or with the edge
//!   across the square far end, which meets both edges of the pair there, was
//!   declined `Unsupported` in each of its orders, 6 or 24. Unlike the point's
//!   lone edge, which stops short at 6 − 3√2, the notch edge's set-back never
//!   reaches the other edge's on an edge of the body, so nothing bounds the
//!   value before the pair forms, and the decline was read at the full round's
//!   end, until #917 built it — no test: the decline went with #917, and the
//!   bodies, the notch edge's round stopping flush on the sharp wall's plane,
//!   are held under its block below
//!
//! Closes #911.
//! - The plate with the point at (33, 3), its four top edges and the upright
//!   at the front shoulder, filleted at 3: built in every order, one body,
//!   exact, closed, uncrossed; the volume the arithmetic gives, which the
//!   booleans give too —
//!   `a_fillet_on_a_full_round_the_two_edges_of_its_pointed_end_and_the_upright_at_its_front_shoulder_closes_that_shoulder_with_a_piece_of_sphere_whatever_the_order`.
//!   Read as: the shoulder (30, 0), where the full round's front edge, the
//!   point's front edge and the upright meet, three convex rounds, closed as
//!   #699 closes such a corner, by the piece of sphere of 3 about
//!   (33 − 3√2, 3, 7), one radius from the top, the front and the point's
//!   front wall — the tip's centre, under #843's crown; in each of the 120
//!   orders, the value taken whole; the body exact, closed, uncrossed,
//!   holding `1386 − 45√2 + (141 − 12√2)·9π/8`, which the booleans give too,
//!   and its triangles enclosing that within the drawing's tolerance; the top
//!   gone; the full round one face answering to both its edges' ranks, each
//!   other round one face answering to its own, and the piece one face
//!   answering to the patch #699 numbers after every edge's, the next step
//!   numbering past it; the piece drawn on its sphere in its cell only, met
//!   there from outside, meeting the full round along the quarter circle of
//!   its end section from the front's foot up to the crown, the point's front
//!   edge's round along its own from its wall's foot, and the upright's round
//!   along the arc z = 7 between the two feet, and nothing else; the
//!   upright's round on its cylinder within its turn and under the centre,
//!   met there from outside, meeting the floor, its two walls and the piece;
//!   each round of the top on its cylinder over its share, met there from
//!   outside — the full round's front share and the point's front edge's
//!   closed square at their feet, the others as #843 lays them, the full
//!   round mitred against the point's back edge's round at the back shoulder
//!   and the point's two rounds against each other on y = 3 —; the full round
//!   and the point's front edge's round sharing the crown only, and each with
//!   the upright's round its foot only; one vertex at the crown, where the
//!   full round, the point's two rounds and the piece meet, one at each foot,
//!   one at the back shoulder and one at the tip; the walls cut back to the
//!   feet and the floor given up to the upright's round along its arc; every
//!   face meeting the faces it bounds by one edge each; and every order
//!   laying the body the first lays
//! - The same with the back shoulder, and with both —
//!   `a_fillet_on_a_full_round_the_two_edges_of_its_pointed_end_and_the_upright_at_its_back_shoulder_or_at_both_closes_each_shoulder_with_a_piece_of_sphere_whatever_the_order`.
//!   Read as: every check of the first criterion, the back shoulder (30, 6)
//!   closed by its mirror about the same centre and holding the same, in each
//!   of the 120 orders; and both shoulders, two pieces of the one sphere
//!   sharing the crown only, the full round square at x = 33 − 3√2, holding
//!   `1467 − 126√2 + (75 − 6√2)·9π/4`, which the booleans give too: in the
//!   gate, 24 of the 720 orders, every order of the four top edges with the
//!   front shoulder's upright at each of the five places in turn and the
//!   back's at each of the six counted from the last; all 720 in the
//!   campaign —
//!   `a_fillet_on_a_full_round_the_two_edges_of_its_pointed_end_and_the_upright_at_both_shoulders_closes_each_shoulder_with_a_piece_of_sphere_in_each_of_the_720_orders_of_its_six_edges`
//! - Likewise tips (39, 3) and (32, 3) —
//!   `a_fillet_on_a_full_round_the_two_edges_of_a_sharper_or_a_blunter_point_and_the_upright_at_either_shoulder_or_both_closes_each_shoulder_with_a_piece_of_sphere_whatever_the_order`.
//!   Read as: every check of the first criterion, at the front shoulder, at
//!   the back one and at both: on (39, 3), about (39 − 3√10, 3, 7), holding
//!   `1638 − 45√10 + (81/2)·atan(1/3) + (78 − 6√10)·9π/4` with one shoulder
//!   closed and `1881 − 126√10 + 81·atan(1/3) + (78 − 6√10)·9π/4` with both;
//!   on (32, 3), about (32 − √13, 3, 7), holding
//!   `1344 − 15√13 + (81/2)·atan(3/2) + (64 − 2√13)·9π/4` and
//!   `1398 − 42√13 + 81·atan(3/2) + (64 − 2√13)·9π/4`; each which the
//!   booleans give too. In the gate, 24 orders of each list, every order of
//!   the four top edges with each upright placed as above; every order of
//!   each in the campaign —
//!   `a_fillet_on_a_full_round_the_two_edges_of_a_sharper_or_a_blunter_point_and_the_upright_at_either_shoulder_or_both_closes_each_shoulder_with_a_piece_of_sphere_in_each_of_their_orders`
//! - Throughout: #843's pointed end without an upright, #837's tongue and its
//!   tip's upright keep their bodies — no test: their tests, above in this
//!   file and in
//!   `a_full_round_meets_the_round_of_an_upright_at_its_end_on_an_ellipse.rs`,
//!   hold them and run beside these
//! - Decided on the way, after the review (2026-11-17): what admitting a point's
//!   edge as a full round's upright's third lets in beside the issue's lists is
//!   held as they are. The four top edges with the uprights at the tip and at
//!   one shoulder, which `main` declined: the two corners share the centre,
//!   and the two uprights' rounds leave the point's wall between them at one
//!   foot, so that wall is gone, that point edge's round closes to nothing
//!   between the two corners, and the two close on one piece of sphere, as
//!   #837 closes two corners of one centre — the piece answering to both
//!   corners' patches and to the rank of the edge whose round closes to
//!   nothing, the two uprights' rounds one face standing on one cylinder,
//!   answering to both their ranks. Built in every order, one body, exact,
//!   closed, uncrossed, the value taken whole, holding
//!   `1305 − 45√2 + (159 − 12√2)·9π/8` on (33, 3), which the booleans give too:
//!   in the gate 24 of the 720 orders at either shoulder, as the shoulders'
//!   both are —
//!   `a_fillet_on_a_full_round_the_two_edges_of_its_pointed_end_and_the_uprights_at_its_tip_and_at_one_shoulder_closes_both_on_one_piece_of_sphere_whatever_the_order`;
//!   likewise on (32, 3),
//!   `1290 − 15√13 + 81·atan(2/3) + (81/2)·atan(3/2) + (64 − 2√13)·9π/4`, and
//!   on (39, 3), `1395 − 45√10 + 81·atan 3 + (81/2)·atan(1/3) +
//!   (78 − 6√10)·9π/4` —
//!   `a_fillet_on_a_full_round_the_two_edges_of_a_blunter_or_a_sharper_point_and_the_uprights_at_its_tip_and_at_one_shoulder_closes_both_on_one_piece_of_sphere_whatever_the_order`;
//!   all 720 of each in the campaign —
//!   `a_fillet_on_a_full_round_the_two_edges_of_a_pointed_end_and_the_uprights_at_its_tip_and_at_one_shoulder_closes_both_on_one_piece_of_sphere_in_each_of_the_720_orders_of_its_six_edges`.
//!   The plate pointed at both ends with the upright at its front right
//!   shoulder, (30, 0), closed about (33 − 3√2, 3, 7), the other corners
//!   mitred: `1305 − 9√2 + (141 − 24√2)·9π/8`, which the booleans give too;
//!   in the gate, the 8 orders its blocks turn — the front and that upright,
//!   the right point's two, the back, the left point's two —, the piece on its
//!   sphere in its cell meeting the full round, the point edge's round and the
//!   upright's by one edge each —
//!   `a_fillet_on_a_full_round_pointed_at_both_ends_and_the_upright_at_one_shoulder_closes_that_shoulder_with_a_piece_of_sphere_whichever_block_is_named_first`;
//!   in the campaign, every order of its blocks with the upright a block of
//!   its own, 480 —
//!   `a_fillet_on_a_full_round_pointed_at_both_ends_and_the_upright_at_one_shoulder_closes_that_shoulder_with_a_piece_of_sphere_in_each_of_the_480_orders_of_its_blocks`
//! - Decided on the way, after the review (2026-11-17): the same lists
//!   chamfered at 3, which `main` built in some orders and declined in others,
//!   are built in every order, one body, each shoulder closed by #699's
//!   triangle: on (33, 3), `1611 − 27√2` with one shoulder and `1611 − 45√2`
//!   with both; on (39, 3), `1773 − 63√10/5` and `1773 − 81√10/5`; on
//!   (32, 3), `1584 − 147√13/13` and `1584 − 255√13/13`; each which the
//!   booleans give too; exact, closed, uncrossed, its triangles enclosing that;
//!   one flat for each edge in the order the list names them, each triangle
//!   past them; each top edge's flat over its share, each upright's flat one
//!   distance along both its walls, each triangle at its three corners and
//!   meeting the three flats there; the four top edges' flats and the
//!   triangles meeting at the crown. On (33, 3), each shoulder alone in each
//!   of the 120 orders and both in 24 of the 720 —
//!   `a_chamfer_on_a_full_round_pair_s_edges_the_two_edges_of_a_pointed_end_and_the_upright_at_either_shoulder_or_both_closes_each_shoulder_with_a_triangle_whatever_the_order`;
//!   on (39, 3) and (32, 3), 24 orders of each —
//!   `a_chamfer_on_a_full_round_pair_s_edges_the_two_edges_of_a_sharper_or_a_blunter_point_and_the_upright_at_either_shoulder_or_both_closes_each_shoulder_with_a_triangle_whatever_the_order`;
//!   every order of each in the campaign —
//!   `a_chamfer_on_a_full_round_pair_s_edges_the_two_edges_of_a_pointed_end_and_the_upright_at_either_shoulder_or_both_closes_each_shoulder_with_a_triangle_in_each_of_their_orders`
//! - Found on the way, by the review's probe (2026-11-17): lists with no full
//!   round among them, which `main` declined in every order it tried, that the
//!   branch builds in some orders and declines in others — what one body in
//!   every order or a decline in every order (#822) refuses. On the plate 6
//!   wide at 3, the point's back edge, the top's back edge, and the uprights
//!   at the front shoulder and at the tip, on (33, 3) and on (39, 3); on
//!   (33, 3) with the left end's top edge too; on (39, 3) with the upright at
//!   the front left corner too. Held in every order of each, 24 or 120: every
//!   order declined, or every order built — the body exact, closed and
//!   uncrossed, its triangles enclosing its volume within two thousandths,
//!   the value taken the same, and the one body the first order built lays,
//!   the same matter, its faces meeting alike and the plate's flat faces at
//!   the same corners —
//!   `a_fillet_on_the_point_s_back_edges_and_the_uprights_at_its_front_shoulder_and_its_tip_is_declined_in_every_order_or_built_as_one_body_in_every_order`
//!
//! Closes #917.
//! - The notch (27, 3), the pair and the front notch edge filleted at 3: built
//!   in every order, one body, exact, closed and uncrossed, with the volume
//!   the arithmetic gives, which the booleans give too. Likewise with the
//!   square far end's edge, with the back notch edge, and on the notch
//!   (28, 3) — the pair and the front notch edge,
//!   `a_fillet_on_a_full_round_and_the_front_edge_of_its_v_notched_end_rounds_that_edge_and_ends_flush_on_the_sharp_back_notch_wall_whatever_the_order`;
//!   with the square far end's edge,
//!   `a_fillet_on_a_full_round_the_front_edge_of_its_v_notched_end_and_its_square_far_end_s_edge_ends_flush_on_the_sharp_back_notch_wall_whatever_the_order`;
//!   the back notch edge, alone or with the square far end's,
//!   `a_fillet_on_a_full_round_and_the_back_edge_of_its_v_notched_end_alone_or_with_its_square_far_end_s_edge_ends_flush_on_the_sharp_front_notch_wall_whatever_the_order`;
//!   on the notch (28, 3), its front edge alone or with the square far end's,
//!   `a_fillet_on_a_full_round_and_the_front_edge_of_a_shallower_v_notch_alone_or_with_its_square_far_end_s_edge_ends_flush_on_the_sharp_back_notch_wall_whatever_the_order`.
//!   Read as: in each of the 6 or 24 orders, the value taken whole; the body
//!   exact, closed, uncrossed, holding what the arithmetic below gives — on
//!   (27, 3) 1593.27 with either notch edge, 1586.86 with the far end's edge
//!   too; on (28, 3) 1623.11 and 1616.70 —, which the booleans give too, and
//!   its triangles enclosing that within the drawing's tolerance; the top
//!   gone, the full round one face answering to both its edges' ranks, every
//!   other round one face answering to its own, no patch laid, the next step
//!   numbering past the list; the notch edge's round on its quarter cylinder
//!   over the triangle between its wall, the vertical plane through its
//!   shoulder halving the angle there, as #843 mitres it, and the sharp
//!   wall's plane carried past the notch's bottom, met there from outside;
//!   the full round on its half cylinder over the rest of the plate, beside
//!   that triangle and the far end's share when it is named, met there from
//!   outside; the two meeting on the mitre only, from the shoulder at z = 7 up
//!   to where the mitre crosses the sharp wall's plane — on (27, 3)
//!   (30 − 3√2, 6 − 3√2, 7 + 3√(2√2 − 2)) for the front edge —, one vertex
//!   there with the sharp wall; the sharp wall flat, facing out of the notch
//!   and keeping its number, grown past the notch's bottom by the end of the
//!   notch edge's round, its corners at its two ends on the floor and at
//!   z = 7, and at the top of the mitre; it meets the floor, the walls at its
//!   two ends, the full round along its top and the notch edge's round along
//!   that round's end, and the notch edge's round meets its wall, the full
//!   round and the sharp wall, and the full round its two walls, the far end's
//!   wall or round, the notch edge's round and the sharp wall, one edge each
//!   but the far end's round, met across two mitres; every named edge's wall
//!   set back to z = 7, meeting the floor, its two neighbours and its round;
//!   the far end, when named, mitred as #803 mitres it, its round and the full
//!   round meeting at one vertex, (3, 3, 10); and every order laying the body
//!   the first lays
//! - The decline test above flips to that —
//!   `a_fillet_on_a_full_round_and_the_front_edge_of_its_v_notched_end_rounds_that_edge_and_ends_flush_on_the_sharp_back_notch_wall_whatever_the_order`
//!   and the three beside it. Read as: the decline test is gone, each of its
//!   six lists built by those four
//! - Decided when picked up (2026-11-17), the point the issue left open: the
//!   full round ends flush on the sharp notch wall, its half cylinder cut by
//!   that wall's plane along an ellipse, rather than mitred, since no round is
//!   laid along that wall to mitre it against. The notch edge's round, whose
//!   edge ends at the notch's bottom where matter lies past it behind the
//!   sharp wall, stops flush on that wall's plane, as `laid_flush` stops a
//!   round where matter lies past its edge's end, the wall growing by the
//!   round's end and keeping its number; run on to the middle line as #843's
//!   runs against the other notch round, it would leave there a step no wall
//!   carries. The booleans give that body: the plate less the full round's
//!   prism, the far end's raised whole when it is named, and the notch edge's
//!   prism kept on the shoulder's side of the sharp wall's plane —
//!   `a_fillet_on_a_full_round_and_the_front_edge_of_its_v_notched_end_rounds_that_edge_and_ends_flush_on_the_sharp_back_notch_wall_whatever_the_order`
//! - Found by the review (2026-11-17): a notch whose two walls do not mirror
//!   each other — the tip kept at (27, 3), the back shoulder moved along the
//!   back — named with the pair and one notch edge was built in some orders
//!   and declined `Unsupported` in the others, what one body in every order
//!   or a decline in every order (#822) refuses: the back shoulder at (25, 6)
//!   or (26, 6) with the back notch edge, at (28, 6) with the front one, built
//!   only in the two orders naming the notch edge last, and right there,
//!   1527.75, 1540.75 and 1566.65, the booleans' bodies; likewise with the
//!   far end's edge named too, or the upright at the front left corner,
//!   (0, 0). Built in every order since, held so, with either notch edge at
//!   (29, 6) and (31, 6), built in every order before: each list alone, with
//!   the far end's edge and with that upright, in each of its 6 or 24
//!   orders, the value taken whole, the body exact, closed and uncrossed,
//!   holding what the booleans leave — the plate less the full round's
//!   prism, the far end's and the upright's raised whole where named, and the
//!   notch edge's kept on the shoulder's side of the sharp wall's plane —,
//!   its triangles enclosing that within two thousandths, and the one body
//!   the first order lays, its faces meeting alike and the plate's flat faces
//!   at the same corners —
//!   `a_fillet_on_a_full_round_and_one_edge_of_a_v_notch_whose_shoulders_do_not_mirror_alone_with_the_far_end_s_edge_or_with_the_upright_at_its_front_left_corner_lays_one_body_in_every_order`.
//!   The far end's edge and that upright both named close the corner at
//!   (0, 0) with #699's piece of sphere, which those booleans do not lay: not
//!   held here. The back shoulder at (26, 6) with the front notch edge is
//!   declined `Unsupported` in every order, alone, with the far end's edge or
//!   with the upright, though the booleans would give it a body, 1540.41
//!   alone: held to one verdict, every order declined or every order built as
//!   above —
//!   `a_fillet_on_a_full_round_and_one_edge_of_a_v_notch_whose_shoulders_do_not_mirror_is_declined_in_every_order_or_built_as_one_body_in_every_order`
//!
//! The campaign is run by hand, out of the gate, compiled only under the
//! `campaigns` feature: every one of the 720 orders of the plate pointed at
//! both ends, where the gate takes 48 of them, and the orders of the lists
//! slice 3's review let in and of #911's shoulders that the gate samples, each
//! held as the gate holds its own —
//!
//! ```text
//! cargo test --release -p larissa_solid --features campaigns \
//!     --test a_full_round_ends_on_a_pointed_end_mitred_against_each_edge_there -- --ignored
//! ```
//!
//! The volume is arithmetic. Seen from above, the top is shared among the four
//! rounds, each share bounded by its wall, the mitres at the wall's two ends
//! and, for the front and the back, the middle of the left end: the front's
//! and the back's run from the left end to the mitre at their corner, and each
//! point edge's is the triangle its wall makes with the crown. Over its share,
//! a round lays the top at the height a quarter round of radius `r` gives at a
//! point's distance `t` from its wall, `H − r + √(r² − (r − t)²)`. Under the
//! rounds' axes, at `H − r`, the plate keeps its whole outline, of area
//! `2rL + ar` for a tip `a` past the ends of the front and back, both `L` long
//! — `a` negative for a notch, whose triangle is taken away. Over them the
//! matter is `∫ √(r² − (r − t)²)·ℓ(t) dt` from the walls, `t = 0`, up to the
//! axes, `t = r`, `ℓ(t)` the length of the lines at `t` from their walls
//! across the four shares: `L − kt` along the front and along the back, the
//! mitre at the corner standing back by `k = (s − a)/r` for each unit in from
//! the front, the cotangent of half the corner's angle; and `s(r − t)/r` along
//! each point edge, `s = √(a² + r²)` long, shrinking evenly to nothing at the
//! crown. So `ℓ(t)` runs linearly and the integral is
//! `ℓ(r)·πr²/4 + (ℓ(0) − ℓ(r))·r²/3`; `ℓ(r)` is twice the crown's distance
//! from the left end. On the tip (33, 3), `a = r = 3`:
//! `1305 + 36√2 + (66 − 6√2)·9π/4`, 1762.46; on the notch's tip (27, 3),
//! `1215 + 36√2 + (54 − 6√2)·9π/4`, 1587.64, and on (28, 3), 1618.14. At
//! `a = 0` the point is a square end, and the sum is #803's,
//! `(H − r)·2rL + πr²(L − r)/2 + 4r³/3`. The booleans give it too: the full
//! round's prism cut from the plate whole, then each other round's, raised
//! along its wall's line past both its ends and kept on its own side of each
//! mitre it shares with another such round — the tip's, `y = 3` on the point.
//!
//! The same holds on any outline whose named walls' shares close one radius
//! in from every wall they bound: each named wall's share runs along it,
//! shrinking by `t·(c₁ + c₂)` at `t` from it, `c` at each of its ends the
//! cotangent of half the angle there where the wall beside is named too, and
//! of the whole angle where it is not — nought at a square one. Pointed at
//! both ends, the area 180, `ℓ(0) = 54 + 12√2` and `ℓ(r) = 66 − 12√2`:
//! `1224 + 72√2 + (66 − 12√2)·9π/4`, 1672.39. Pointed at one end and square
//! at the other with its edge named: `1341 + 36√2 + (60 − 6√2)·9π/4`,
//! 1756.05, #803's square end taking `πr³/2 − 4r³/3` off the pointed plate's.
//! The lopsided point, laid at the value asked as #894 would lay it: the area
//! 190, `ℓ(0) = 61 + 23/3` and `ℓ(r) = 58`, twice the crown's 29;
//! `1362 + 261π/2`, 1771.98, which the orders that took 3 held before #901. Its tip is where the
//! second tangents from (30, 0) and (31, 6) to the circle about (29, 3) meet:
//! from (30, 0) the wall climbs at twice the angle whose tangent is 1/3, along
//! (4, 3)/5, and from (31, 6) it falls at twice the angle whose tangent is
//! 2/3, along (5, −12)/13; they cross 10/3 and 13/3 from their corners, at
//! (98/3, 2).
//!
//! Chamfered at `r`, a flat lays the top at `H − r + t` over its share, the
//! shares and the lines across them as for the rounds, and the matter over
//! the flats' feet is `∫ t·ℓ(t) dt`, `ℓ(r)·r²/2 + (ℓ(0) − ℓ(r))·r²/6`: on the
//! tips (33, 3), (39, 3) and (32, 3), 1598.27, 1744.54 and 1573.18, the
//! values `main` measures.
//!
//! With the upright at the tip named too, the tip is three convex rounds at a
//! corner, closed as #699 closes one: by a piece of sphere of radius `r` about
//! the centre `c`, the point one radius from the point's two walls and from
//! the top — on the middle line under #843's crown, at `H − r`, `x_c = L + a −
//! s` from the left end, so behind the shoulders on all three tips. The
//! upright's round stands about the vertical through `c` from the floor up to
//! `H − r`, and leaves each point wall at its foot, one radius out from `c`
//! square to the wall, `a` back from the tip: `r` over the tangent of half the
//! tip's angle `α`, which is `r/a`. It turns by `γ = π − α` between the two. Each point edge's round stops on the
//! plane through `c` square to its wall, through its foot, where it meets the
//! sphere along the quarter circle from that foot up to the crown; the
//! upright's round meets it along the arc at `H − r` between the two feet. The
//! full round, mitred against each point edge's round as without the upright,
//! touches the sphere at the crown alone. Seen from above, the kite between
//! `c`, the two feet and the tip, of area `ar`, the tip's own triangle's, is no
//! round's share any more: under `H − r` it keeps the sector of the upright's
//! round, `r²γ/2`, and over it the ball's sector over that cell, `r³γ/3`. Each
//! point edge's share closes square at its foot, so `ℓ(0)` gives up `2a` and
//! `ℓ(r)` stays twice the crown's `x_c`. The body holds
//! `(H − r)(2rL + r²γ/2) + 2x_c·πr²/4 + 4(s − a)·r²/3 + r³γ/3`: on the tip
//! (33, 3), `γ = π/2`, `1224 + 36√2 + (75 − 6√2)·9π/4`, 1745.08, #843's body
//! less `81 − 81π/4`; on (39, 3), `γ = 2·atan 3`,
//! `1152 + 36√10 + 81·atan 3 + (78 − 6√10)·9π/4`, 1784.25; on (32, 3),
//! `γ = 2·atan(2/3)`, `1236 + 12√13 + 81·atan(2/3) + (64 − 2√13)·9π/4`,
//! 1728.31. The booleans give it too, as #699 computes a corner's piece: the
//! full round's prism cut from the plate whole, each point edge's raised
//! along its wall's line past both its ends, the upright's raised whole up the
//! plate; then the cell on the tip's side of the three planes through `c` —
//! square to each point wall, and level — taken away, and the ball's sector
//! over it given back.
//!
//! The same tip closed on another plate takes off #843's body, its tip mitred,
//! only what lies over the kite: under `H − r`, the corner the upright's round
//! takes outside its arc, `(H − r)(ar − r²γ/2)`; over it, the two point
//! edges' rounds there, `2ar²/3`, given back the ball's sector, `r³γ/3`. On a
//! square tip, `a = r`, that is `81 − 81π/4`, 17.38, whatever the plate's
//! other end: pointed at both ends, 1672.39, with the right tip closed
//! `1143 + 72√2 + (75 − 12√2)·9π/4`, 1655.01, and with both
//! `1062 + 72√2 + (84 − 12√2)·9π/4`, 1637.63; square at its left end with its
//! edge named, 1756.05, with the tip closed `1260 + 36√2 + (69 − 6√2)·9π/4`,
//! 1738.67. The booleans give each, as for the tip alone, every closed tip's
//! upright's prism cut and its cell given back its sector, each open tip's
//! point rounds kept on their side of the mitre there as #843's are. Along
//! the floor, the mirror that takes the plate onto itself, `z` to `H − z`,
//! takes the top's body onto the floor's, which holds the same.
//!
//! With the upright at a shoulder named instead, the shoulder is three convex
//! rounds at a corner as the tip is — the full round's edge there, the point's
//! edge and the upright — and #699 closes it by the piece of sphere of `r`
//! about the point one radius from the top and from the two walls there. On a
//! plate two radii wide, one radius in from the front or the back is the
//! middle line, and one radius in from a point's wall along it is `x_c`: the
//! centre is the tip's, `c = (x_c, 3, H − r)`, under #843's crown, on the axes
//! of the full round, of the point edge's round and of the upright's. The
//! upright's round leaves each wall at its foot, one radius out from `c`
//! square to the wall, `s − a` back from the shoulder — `r` times the tangent
//! of half the turn the outline takes there, `φ = atan(r/a)` — and turns by
//! `φ` between the two. The full round stops on the plane `x = x_c` square to
//! its axis, where it meets the sphere along the quarter circle from the
//! front's foot up to the crown; the point edge's round stops on the plane
//! through `c` square to its wall, where it meets the sphere along the quarter
//! circle from its foot up to the crown; and the upright's round meets the
//! sphere along the arc at `H − r` between the two feet. Nothing is left to
//! mitre the upright's round against: it meets the floor, its two walls and
//! the piece, and the piece the three rounds. Seen from above, the kite
//! between `c`, the two feet and the shoulder is a closed tip's kite again,
//! its angle at the shoulder `π − φ`, and its two halves are the full round's
//! share and the point edge's in #843's body, each a triangle of legs `r` and
//! `s − a` under a quarter round laid from its wall. So closing the shoulder
//! takes off #843's body what closing a tip of angle `π − φ` takes,
//! `(H − r)(r(s − a) − r²φ/2) + 2(s − a)r²/3 − r³φ/3`. On the tip (33, 3),
//! `s − a = 3√2 − 3` and `φ = π/4`: `81√2 − 81 − 81π/8`, 1.74 off 1762.46, so
//! either shoulder closed holds `1386 − 45√2 + (141 − 12√2)·9π/8`, 1760.72 —
//! the 1760.716 #837's branch measured with the guard loosened by a mutant —,
//! and both `1467 − 126√2 + (75 − 6√2)·9π/4`, 1758.97: the two pieces lie on
//! the one sphere and share its top, the crown, and the full round ends square
//! at `x = x_c`. On (39, 3), #843's body,
//! `1395 + 36√10 + (78 − 6√10)·9π/4`, 1926.07, gives up
//! `81√10 − 243 − (81/2)·atan(1/3)`, 0.11, at each shoulder closed; on
//! (32, 3), `1290 + 12√13 + (64 − 2√13)·9π/4`, 1734.68, gives up
//! `27√13 − 54 − (81/2)·atan(3/2)`, 3.55. The booleans give each as for a
//! closed tip: the full round's prism and each point edge's raised whole, the
//! point's two kept on their side of the mitre at the tip, and each closed
//! shoulder's upright's prism raised whole up the plate, cut away; then each
//! closed shoulder's cell — on the shoulder's side of the planes through `c`
//! square to its two walls, over the level one — taken away, and the ball's
//! sector over it, `r³φ/3`, given back.
//!
//! Name the tip's upright with a shoulder's, and the two corners share their
//! centre `c`. The tip's upright's round leaves the point's wall `a` back from
//! the tip and the shoulder's `s − a` on from the shoulder: at the one foot,
//! `c` one radius out square to the wall, whatever the point. That wall keeps
//! no breadth between the two rounds and goes, and its edge's round, whose
//! share between the two corners' kites has none either, closes to nothing:
//! the two pieces of sphere lie on the one sphere and meet along that round's
//! end section, one piece, and the two uprights' rounds on the one cylinder
//! about the vertical through `c`, one round standing from the full round's
//! wall to the point's far wall. The two kites lie side by side, so each
//! corner takes off #843's body what it takes alone:
//! `closing_takes(π − φ) + closing_takes(α)`, the tip's angle `α`. On (33, 3),
//! #837's tip body less the shoulder's 1.74,
//! `1305 − 45√2 + (159 − 12√2)·9π/8`, 1743.33; on (39, 3),
//! `1395 − 45√10 + 81·atan 3 + (81/2)·atan(1/3) + (78 − 6√10)·9π/4`, 1784.13;
//! on (32, 3), `1290 − 15√13 + 81·atan(2/3) + (81/2)·atan(3/2) +
//! (64 − 2√13)·9π/4`, 1724.77. The booleans give each as for any closed
//! corner, the two cells side by side. Pointed at both ends, the shoulder at
//! (30, 0) closed takes the same 1.74 off 1672.39:
//! `1305 − 9√2 + (141 − 24√2)·9π/8`, 1670.65.
//!
//! Chamfered at `r` instead, the upright's flat cuts the shoulder `r` along
//! both its walls, and #699's triangle closes the corner, its corners where
//! the flats' edges cross: on the full round's wall and on the point's at
//! `H − r`, at the upright's flat's feet, and over the top that is gone at the
//! crown, where the front's flat and the point edge's meet. Seen from above,
//! the quadrilateral between the shoulder, the two feet and the crown is the
//! two flats' shares near the shoulder in the hip, two triangles of base `r`
//! and height `r`, each holding `r³/6` over `H − r`. The upright's flat takes
//! whole the triangle between the shoulder and its feet, `r² sin θ/2` for the
//! angle `θ` at the shoulder, and over the rest of the quadrilateral,
//! `r² − r² sin θ/2`, the corner's triangle keeps above `H − r` only what lies
//! under its plane, that area times `r/3`. So a chamfered
//! shoulder takes off the hip `r² sin θ((H − r)/2 + r/6)`, `36 sin θ`, with
//! `sin θ = r/s`: on (33, 3), `18√2` off `1611 − 9√2`, 1598.27; on (39, 3),
//! `18√10/5` off `1773 − 9√10`, 1744.54; on (32, 3), `108√13/13` off
//! `1584 − 3√13`, 1573.18, for each shoulder chamfered. The booleans give each:
//! the plate cut beyond the plane of every flat and of every triangle.
//!
//! With one notch edge named and the other left sharp, the full round is laid
//! over the whole outline and ends on each notch wall's plane, along the
//! ellipse that plane cuts from its half cylinder. Alone, on a notch `a` deep
//! — the tip at `x_t = L − a` —, it leaves `(H − r)(2rL − ar)` under its axis
//! and over it, each half's lines across at `v` from the middle line running
//! from the left end to `x_t + av/r`, `2∫(x_t + av/r)√(r² − v²) dv`, that is
//! `x_t·πr²/2 + 2ar²/3`: `1215 + 243π/2` on (27, 3), `1230 + 126π` on
//! (28, 3). The notch edge's round takes off that, over its own triangle, the
//! matter between the full round's quarter round and its own: the triangle
//! between its wall, the mitre at its shoulder, where the two stand level, as
//! far from the pair's wall as from its own, and the sharp wall's plane, on
//! which it stops flush, the mitre's top `Q` where those last two cross. Each
//! round's height over it hangs on one distance across the triangle, from the
//! pair's wall or from its own, and the triangle's width along that distance
//! runs linearly from one corner to the next, so each is an integral of the
//! root times a line, elementary. On (27, 3) the sharp wall stands square to
//! the named one, `Q` at `(30 − 3√2, 6 − 3√2)`, `3√2 − 3` from the middle line,
//! and the round takes
//! `(27/2)(1 + √2)·acos(√2 − 1) − (63/2 + 18√2)·√(2√2 − 2) + 18`, 3.44: the
//! body holds `1197 + 243π/2 − (27/2)(1 + √2)·acos(√2 − 1) +
//! (63/2 + 18√2)·√(2√2 − 2)`, 1593.27. On (28, 3), `Q` at
//! `((110 − 8√13)/3, 16 − 4√13)`, `4√13 − 13` from the middle line, it takes
//! `(9/8)(13 + 4√13)·acos((4√13 − 13)/3) − (71/8 + 2√13)·√(104√13 − 368) + 12`,
//! 2.73: the body holds `1218 + 126π − (9/8)(13 + 4√13)·acos((4√13 − 13)/3) +
//! (71/8 + 2√13)·√(104√13 − 368)`, 1623.11. The back edge named instead is the
//! front's mirror and holds the same; the far end's edge named too takes
//! #803's `πr³/2 − 4r³/3`, 6.41, off either. The booleans give each: the plate
//! less the full round's prism, the far end's prism raised whole along its
//! wall when it is named, and the notch edge's prism raised along its wall's
//! line, kept on the shoulder's side of the sharp wall's plane.

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{PI, SQRT_2};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::soundness::{closed, enclosed, uncrossed};
use larissa_solid::{Body, Chamfered, Declined, EdgeName, Filleted, Loop};

/// How far a point may stand from where the arithmetic puts it: each is placed
/// exactly, so what is left is rounding.
const PLACE: f64 = 1e-9;

/// How near the arithmetic an exact volume comes, as a fraction of it.
const EXACT: f64 = 1e-9;

/// How far the triangles may stand from a round, as a share of the reach the
/// body carries: the drawing's tolerance.
const DRAWN: f64 = 2e-4;

/// How near the volume a body's triangles enclose comes to its exact volume,
/// as a share of it, where no area of its rounds is reckoned: well over the
/// drawing's tolerance on rounds of this plate, well under a round gone wrong.
const DRAWN_ROUGHLY: f64 = 2e-3;

/// How far inside a round's own share of the top a ray aims, clear of every
/// side of it, to meet that round's triangles rather than a neighbour's: well
/// over the drawing's tolerance on the plate, [`DRAWN`] times its reach.
const CLEAR_OF_THE_MITRE: f64 = 0.1;

/// The numbers a raised plate's floor and top answer to: nought and one, its
/// walls following, one for each run of its outline, from two.
const FLOOR: usize = 0;
const TOP: usize = 1;

/// The numbers of a pointed plate's walls, as [`Plate::pointed`] raises it:
/// its front, the point's two walls, front then back, whose upright stands at
/// the tip, and its back.
const FRONT: usize = 2;
const POINT_FRONT: usize = 3;
const POINT_BACK: usize = 4;
const BACK: usize = 5;

/// The plate: its front and back 30 long, from the left end to the point, 6
/// wide and 10 high.
const LENGTH: f64 = 30.0;
const WIDTH: f64 = 6.0;
const HEIGHT: f64 = 10.0;

/// The value asked, half the width: the radius at which the rounds of the
/// top's front and back edges meet across the top in one full round.
const RADIUS: f64 = WIDTH / 2.0;

/// The ground's plane, which a part is drawn on.
fn ground() -> Frame {
    Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Y,
    }
}

/// An outline with its runs, as the drawing hands it to the exact kernel.
fn profile(outline: Contour) -> Profile<'static> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

/// An outline drawn on the ground raised `height` as `larissa_part` builds a
/// step: its floor numbered nought, its top one, then its walls, one for each
/// run of the outline.
fn raised(outline: Contour, height: f64) -> Body {
    let part = Body::default();
    let tool = part
        .tool_raised(&profile(outline), ground(), DVec3::Z * height)
        .expect("the tool raises");
    part.union(&tool).expect("the part is built")
}

/// The name of the one edge between the faces numbered `first` and `second`,
/// as the body hands it to whoever points at that edge.
fn edge_between(body: &Body, first: usize, second: usize) -> EdgeName {
    let sides = [vec![first as u32], vec![second as u32]];
    let [one, other] = sides.clone();
    let named: Vec<EdgeName> = body
        .edge_names()
        .into_iter()
        .filter(|name| name.between == sides || name.between == [other.clone(), one.clone()])
        .collect();
    assert_eq!(
        named.len(),
        1,
        "one edge between {first} and {second}: {named:?}"
    );
    named[0].clone()
}

/// Every number some face of the body answers to: a step's, below where the
/// steps' numbers end, and a piece's, past them.
fn numbers(body: &Body) -> BTreeSet<usize> {
    (0..body.faces_end())
        .chain(body.pieces())
        .filter(|&number| body.has_face(number))
        .collect()
}

/// Whether every point of `some` stands at a point of `others`, and every
/// point of `others` at one of `some`.
fn same_points(some: &[DVec3], others: &[DVec3]) -> bool {
    let within =
        |points: &[DVec3], point: &DVec3| points.iter().any(|other| other.distance(*point) < PLACE);
    some.iter().all(|point| within(others, point)) && others.iter().all(|point| within(some, point))
}

/// Holds that a face's corners are the points expected: each of them a
/// corner, and no corner anywhere else.
fn corners_are(body: &Body, face: usize, expected: &[DVec3], what: &str) {
    let plane = body
        .plane_of(face)
        .unwrap_or_else(|| panic!("{what}: the body offers no plane on face {face}"));
    assert!(
        same_points(&plane.corners, expected),
        "{what}: face {face} has its corners at {:?}, where they are {expected:?}",
        plane.corners
    );
}

/// Holds that the face numbered `face` is flat and faces the way `facing`
/// points.
fn faces_toward(body: &Body, face: usize, facing: DVec3, what: &str) {
    let plane = body
        .plane_of(face)
        .unwrap_or_else(|| panic!("{what}: the body offers no plane on face {face}"));
    assert!(
        plane.normal.distance(facing) < PLACE,
        "{what}: face {face} faces {}, not {facing}",
        plane.normal
    );
}

/// The sides of the faces the face answering to all of `numbers`, and to
/// nothing else, meets, one for each edge it has, in order.
fn sides_met_by(body: &Body, numbers: &[usize]) -> Vec<Vec<u32>> {
    let own: Vec<u32> = numbers.iter().map(|&number| number as u32).collect();
    let mut met: Vec<Vec<u32>> = body
        .edge_names()
        .into_iter()
        .filter_map(|name| {
            let [first, second] = name.between;
            if first == own {
                Some(second)
            } else if second == own {
                Some(first)
            } else {
                None
            }
        })
        .collect();
    met.sort();
    met
}

/// The sides a face is expected to meet, one edge each, in the order
/// [`sides_met_by`] lists them, each side every number the face across it
/// answers to: a full round answers to both its edges'.
fn sides_answering(faces: &[&[usize]]) -> Vec<Vec<u32>> {
    let mut sorted: Vec<Vec<u32>> = faces
        .iter()
        .map(|numbers| numbers.iter().map(|&number| number as u32).collect())
        .collect();
    sorted.sort();
    sorted
}

/// Holds that a body is exact and keeps the rules every solid must: its
/// surface closed, no face through another, the matter it holds what
/// arithmetic promised, and the matter its triangles enclose within `drawn`
/// of it.
fn sound_drawn_within(body: &Body, promised: f64, drawn: f64, what: &str) {
    assert!(
        body.is_exact(),
        "{what}: the exact kernel computed the body"
    );
    let triangles = body.triangles();
    assert_eq!(closed(&triangles), Ok(()), "{what}");
    assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
    assert!(
        (body.volume() - promised).abs() <= EXACT * promised,
        "{what}: the body holds {}, where arithmetic promised {promised}",
        body.volume()
    );
    let enclosed = enclosed(&triangles);
    assert!(
        (enclosed - promised).abs() <= drawn,
        "{what}: its triangles enclose {enclosed}, where arithmetic promised {promised}"
    );
}

/// Holds that a step reports the value it was asked, and took it whole.
fn taken_as_asked(asked: f64, taken: f64, value: f64, what: &str) {
    assert!(
        (asked - value).abs() < PLACE && (taken - value).abs() < PLACE,
        "{what}: asked {asked} and took {taken}, where {value} fits"
    );
}

/// The largest coordinate a body reaches, on either side of the origin.
fn reach_of(body: &Body) -> f64 {
    let (low, high) = body.bounds().expect("a part has a box");
    low.abs().max(high.abs()).max_element()
}

/// Holds that the numbers `laid` answer to one and the same face, which is
/// curved: drawn with the same triangles whichever is asked.
fn one_curved_face_answers_to(body: &Body, laid: &[usize], what: &str) {
    let drawn: Vec<Vec<[DVec3; 3]>> = laid
        .iter()
        .map(|&number| body.triangles_of(number).collect())
        .collect();
    assert!(
        !drawn[0].is_empty() && drawn.iter().all(|each| *each == drawn[0]),
        "{what}: faces {laid:?} are one face, drawn with the same triangles"
    );
    for &number in laid {
        assert!(
            !body.is_flat(number) && body.plane_of(number).is_none(),
            "{what}: face {number} is curved, and offers no plane to draw on"
        );
    }
}

/// Whether some corner of the triangles `drawn` stands at `point`.
fn drawn_through(drawn: &[DVec3], point: DVec3) -> bool {
    drawn.iter().any(|corner| corner.distance(point) < PLACE)
}

/// The round a fillet is expected to lay: a cylinder of `radius` about the
/// line from `start` along `along` for `length`, turning about it from facing
/// the way the edge's first face does to facing the way its second does.
/// Facing each face's way where it meets it is what tangent to both comes to.
struct Round {
    start: DVec3,
    along: DVec3,
    length: f64,
    radius: f64,
    facing: [DVec3; 2],
}

impl Round {
    /// The point of the axis `share` of the way along it.
    fn axis_at(&self, share: f64) -> DVec3 {
        self.start + self.along * self.length * share
    }

    /// The way the round faces `share` of the way round it, from its first
    /// face's way to its second's.
    fn facing_at(&self, share: f64) -> DVec3 {
        let [first, second] = self.facing;
        let turn = first.dot(second).acos() * share;
        let across = (second - first * first.dot(second)).normalize();
        first * turn.cos() + across * turn.sin()
    }

    /// Whether a point lies on the round: on its cylinder, between its two
    /// ends, and between its two sides.
    fn holds(&self, point: DVec3) -> bool {
        let off = point - self.start;
        let along = off.dot(self.along);
        let across = off - self.along * along;
        let [first, second] = self.facing;
        let least = self.radius * first.dot(second);
        (across.length() - self.radius).abs() < PLACE
            && (-PLACE..=self.length + PLACE).contains(&along)
            && across.dot(first) >= least - PLACE
            && across.dot(second) >= least - PLACE
    }

    /// The round's area, its turn times its radius times its length.
    fn area(&self) -> f64 {
        let [first, second] = self.facing;
        first.dot(second).acos() * self.radius * self.length
    }

    /// Whether a point lies on the round however wide its turn: held by
    /// [`Round::holds`], and no further round from halfway between its two
    /// faces' ways than half the turn. Past a quarter turn, the two sides
    /// [`Round::holds`] reads let through the far side of the cylinder too.
    fn holds_within_its_turn(&self, point: DVec3) -> bool {
        let off = point - self.start;
        let across = off - self.along * off.dot(self.along);
        let [first, second] = self.facing;
        let halfway = (first + second).normalize();
        let half_turn = first.dot(second).acos() / 2.0;
        self.holds(point) && across.dot(halfway) >= self.radius * half_turn.cos() - PLACE
    }
}

/// Holds that every ray aimed square at the round's axis from outside, over
/// a grid along it and round it, meets the face numbered `face` first,
/// facing away from the axis along the ray, wherever `shows` says the round
/// shows at the point the ray aims at; and that some ray was aimed.
fn met_from_outside_where(
    body: &Body,
    face: usize,
    round: &Round,
    shows: impl Fn(DVec3) -> bool,
    what: &str,
) {
    let mut aimed = 0;
    for tenth in 0..10 {
        let along = (f64::from(tenth) + 0.5) / 10.0;
        for share in [0.1, 0.3, 0.5, 0.7, 0.9] {
            let facing = round.facing_at(share);
            let aim = round.axis_at(along) + facing * round.radius;
            if !shows(aim) {
                continue;
            }
            aimed += 1;
            let from = aim + facing * 10.0;
            let hit = body.ray_hit(from, -facing).unwrap_or_else(|| {
                panic!("{what}: a ray from {from} toward the axis meets nothing")
            });
            assert_eq!(
                hit.face, face,
                "{what}: a ray from {from} toward {aim} meets face {} before the round",
                hit.face
            );
            assert!(
                hit.normal.distance(facing) < PLACE,
                "{what}: where a ray from {from} meets it, the round faces {}, not {facing}, \
                 away from its axis",
                hit.normal
            );
        }
    }
    assert!(aimed > 0, "{what}: some ray aims where the round shows");
}

/// A round's share of the top, seen from above: the corners of the polygon it
/// is laid over, anticlockwise.
struct Share {
    corners: Vec<DVec2>,
}

impl Share {
    /// How far a point stands inside the share, seen from above: its least
    /// distance in from the share's sides, negative outside.
    fn inside_by(&self, point: DVec3) -> f64 {
        let point = point.truncate();
        let next = self.corners.iter().cycle().skip(1);
        self.corners
            .iter()
            .zip(next)
            .map(|(&from, &to)| (to - from).normalize().perp_dot(point - from))
            .fold(f64::INFINITY, f64::min)
    }

    /// Whether one of the share's corners stands at `point`, seen from above.
    fn reaches(&self, point: DVec3) -> bool {
        self.corners
            .iter()
            .any(|corner| corner.distance(point.truncate()) < PLACE)
    }
}

/// A wall of the plate: its number, what its top edge is called, and where it
/// runs from and to, seen from above, the way the outline runs round the
/// plate.
struct Wall {
    number: usize,
    called: String,
    from: DVec2,
    to: DVec2,
}

impl Wall {
    /// The way the wall runs, level.
    fn along(&self) -> DVec3 {
        (self.to - self.from).normalize().extend(0.0)
    }

    /// The way out of the plate, square to the wall, level: the outline runs
    /// anticlockwise seen from above, the plate on its left.
    fn outward(&self) -> DVec3 {
        self.along().cross(DVec3::Z)
    }

    /// The top edge's name on the part.
    fn name(&self, part: &Body) -> EdgeName {
        edge_between(part, TOP, self.number)
    }

    /// The round a fillet of [`RADIUS`] lays on the top edge over `share`: a
    /// quarter round about the line the radius in from the wall and under the
    /// top, as far along as the share reaches — past the wall's end where the
    /// wall meets the next inwards, as a notch's two do — turning from the
    /// top's way to the wall's.
    fn round_over(&self, share: &Share) -> Round {
        let along = self.along();
        let reached = |corner: &DVec2| (*corner - self.from).dot(along.truncate());
        let first = share
            .corners
            .iter()
            .map(reached)
            .fold(f64::INFINITY, f64::min);
        let last = share
            .corners
            .iter()
            .map(reached)
            .fold(f64::NEG_INFINITY, f64::max);
        Round {
            start: self.from.extend(HEIGHT) - (self.outward() + DVec3::Z) * RADIUS + along * first,
            along,
            length: last - first,
            radius: RADIUS,
            facing: [DVec3::Z, self.outward()],
        }
    }

    /// The prism the round of the top edge takes away alone: all that stands
    /// over the edge outside its quarter round, raised along the wall's whole
    /// line and past both its ends.
    fn tool(&self, part: &Body) -> Body {
        let r = RADIUS;
        let far = 2.0 * r + 2.0;
        let foot = HEIGHT - r;
        let corners = vec![
            DVec2::new(0.0, foot),
            DVec2::new(r, HEIGHT),
            DVec2::new(r, HEIGHT + far),
            DVec2::new(-far, HEIGHT + far),
            DVec2::new(-far, foot),
        ];
        let mut runs = vec![Run::Straight; corners.len()];
        runs[0] = Run::Round {
            center: DVec2::new(r, foot),
            turn: -PI / 2.0,
        };
        let along = self.along();
        let past = r + 2.0;
        part.tool_raised(
            &profile(Contour { corners, runs }),
            Frame {
                origin: self.from.extend(0.0) - along * past,
                u: DVec3::Z.cross(along),
                v: DVec3::Z,
            },
            along * (self.from.distance(self.to) + 2.0 * past),
        )
        .expect("the tool raises")
    }
}

/// Where two neighbouring rounds meet: their edges, as indices into
/// [`Plate::edges`], the corner of the outline their walls share, seen from
/// above, the crown the mitre runs up to, and what the corner is called.
struct Mitre {
    edges: [usize; 2],
    corner: DVec2,
    crown: DVec3,
    called: String,
}

impl Mitre {
    /// How far a point stands from the vertical plane through the corner and
    /// the crown.
    fn off(&self, point: DVec3) -> f64 {
        let across = (self.crown.truncate() - self.corner).perp().normalize();
        (point.truncate() - self.corner).dot(across).abs()
    }

    /// The half-space bounded by the mitre's plane that holds `wall`'s share
    /// of the top: its normal, level, and its offset, as [`Body::behind`]
    /// takes them.
    fn kept_side_of(&self, wall: &Wall) -> (DVec3, f64) {
        let mut across = (self.crown.truncate() - self.corner).perp().normalize();
        let far_end = if wall.from.distance(self.corner) < PLACE {
            wall.to
        } else {
            wall.from
        };
        if (far_end - self.corner).dot(across) > 0.0 {
            across = -across;
        }
        (across.extend(0.0), across.dot(self.corner))
    }
}

/// A plate [`HEIGHT`] high raised from an outline, anticlockwise seen from
/// above, as `larissa_part` builds a step — its run `k` from corner `k` to the
/// next raising wall `2 + k` — some of whose walls' top edges a list names,
/// filleted at [`RADIUS`]: what the plate is called; its outline; the runs
/// whose top edges are named, each with what it is called, in the order the
/// plate lists them, the issue's where it names one; the two runs, along the
/// front and the back, whose rounds meet across the top in one full round;
/// the crowns its mitres run up to, as the issue or the arithmetic puts them;
/// and the part.
struct Plate {
    called: String,
    outline: Vec<DVec2>,
    edges: Vec<(usize, String)>,
    full_round: [usize; 2],
    crowns: Vec<DVec3>,
    part: Body,
}

impl Plate {
    /// The plate raised from `outline`, the top edges of the runs `edges`
    /// names listed in that order.
    fn raised(
        called: &str,
        outline: Vec<DVec2>,
        edges: &[(usize, &str)],
        full_round: [usize; 2],
        crowns: Vec<DVec3>,
    ) -> Plate {
        Plate {
            called: called.to_string(),
            part: raised(Contour::straight(outline.clone()), HEIGHT),
            outline,
            edges: edges
                .iter()
                .map(|&(run, called)| (run, called.to_string()))
                .collect(),
            full_round,
            crowns,
        }
    }

    /// The plate [`LENGTH`] long and [`WIDTH`] wide whose right end comes to a
    /// point seen from above, its tip at `x` along on the middle line — or,
    /// `x` short of [`LENGTH`], is notched back to it —, the four top edges
    /// named as the issue names them: the front's, the end's from front to
    /// back, the back's; its mitres meeting at `crown`.
    fn pointed(x: f64, crown: DVec3) -> Plate {
        let end = if x < LENGTH { "notch" } else { "point" };
        let [front, back] = ["front", "back"].map(|side| format!("the {end}'s {side} edge"));
        Plate::raised(
            &format!("the plate whose {end}'s tip stands at ({x}, {RADIUS})"),
            vec![
                DVec2::ZERO,
                DVec2::new(LENGTH, 0.0),
                DVec2::new(x, RADIUS),
                DVec2::new(LENGTH, WIDTH),
                DVec2::new(0.0, WIDTH),
            ],
            &[
                (0, "the top's front edge"),
                (1, front.as_str()),
                (2, back.as_str()),
                (3, "the top's back edge"),
            ],
            [0, 3],
            vec![crown],
        )
    }

    /// The corner `corner` of the outline, counted round it.
    fn corner(&self, corner: usize) -> DVec2 {
        self.outline[corner % self.outline.len()]
    }

    /// Where the list names the top edge of run `run`, if it does.
    fn edge_of(&self, run: usize) -> Option<usize> {
        self.edges.iter().position(|&(named, _)| named == run)
    }

    /// The wall run `run` raises.
    fn wall(&self, run: usize) -> Wall {
        Wall {
            number: 2 + run,
            called: self.edge_of(run).map_or_else(
                || format!("the top edge of wall {}", 2 + run),
                |edge| self.edges[edge].1.clone(),
            ),
            from: self.corner(run),
            to: self.corner(run + 1),
        }
    }

    /// The walls whose top edges the list names, in the order the plate lists
    /// them.
    fn walls(&self) -> Vec<Wall> {
        self.edges.iter().map(|&(run, _)| self.wall(run)).collect()
    }

    /// The runs on either side of run `run`, before it and after it.
    fn runs_beside(&self, run: usize) -> [usize; 2] {
        let count = self.outline.len();
        [(run + count - 1) % count, (run + 1) % count]
    }

    /// The angle the outline makes inside the plate at corner `corner`: less
    /// than a half turn where it turns left, more where it turns back in.
    fn angle_at(&self, corner: usize) -> f64 {
        let count = self.outline.len();
        let here = self.corner(corner);
        let coming = here - self.corner(corner + count - 1);
        let going = self.corner(corner + 1) - here;
        PI - coming.perp_dot(going).atan2(coming.dot(going))
    }

    /// The cotangent the side of a share leans at, at the start or the end of
    /// run `run`: of half the angle there where the run beside is named too,
    /// the mitre bisecting the corner; of the whole angle where it is not, the
    /// share running along the wall beside.
    fn lean(&self, run: usize, at_its_end: bool) -> f64 {
        let [before, after] = self.runs_beside(run);
        let (corner, beside) = if at_its_end {
            (run + 1, after)
        } else {
            (run, before)
        };
        let angle = self.angle_at(corner);
        if self.edge_of(beside).is_some() {
            1.0 / (angle / 2.0).tan()
        } else {
            1.0 / angle.tan()
        }
    }

    /// Where the share of run `run` closes at its start or its end, seen from
    /// above: one radius in from its wall, along the side that leans from
    /// that corner.
    fn closing(&self, run: usize, at_its_end: bool) -> DVec2 {
        let wall = self.wall(run);
        let along = (wall.to - wall.from).normalize();
        let inward = along.perp() * RADIUS;
        let lean = along * (RADIUS * self.lean(run, at_its_end));
        if at_its_end {
            wall.to - lean + inward
        } else {
            wall.from + lean + inward
        }
    }

    /// The share of the top the round of the list's edge `edge` is laid over:
    /// its wall, then where it closes at the wall's end and at its start, one
    /// corner where the two meet.
    fn share(&self, edge: usize) -> Share {
        let run = self.edges[edge].0;
        let wall = self.wall(run);
        let [at_the_start, at_the_end] = [false, true].map(|end| self.closing(run, end));
        let mut corners = vec![wall.from, wall.to, at_the_end];
        if at_the_start.distance(at_the_end) > PLACE {
            corners.push(at_the_start);
        }
        Share { corners }
    }

    /// The shares of every edge the list names, in the order the plate lists
    /// them.
    fn shares(&self) -> Vec<Share> {
        (0..self.edges.len()).map(|edge| self.share(edge)).collect()
    }

    /// The mitres: one at each corner of the outline between two walls whose
    /// top edges are named, running up to where both their shares close.
    fn mitres(&self) -> Vec<Mitre> {
        (0..self.outline.len())
            .filter_map(|corner| {
                let [before, _] = self.runs_beside(corner);
                let edges = [self.edge_of(before)?, self.edge_of(corner)?];
                Some(Mitre {
                    edges,
                    corner: self.corner(corner),
                    crown: self.closing(corner, false).extend(HEIGHT),
                    called: format!("the corner at {}", self.corner(corner)),
                })
            })
            .collect()
    }

    /// The faces the rounds make, as the list's edges each answers to: the
    /// full round, both its edges, then every other edge alone.
    fn faces(&self) -> Vec<Vec<usize>> {
        let full: Vec<usize> = self
            .full_round
            .iter()
            .map(|&run| self.edge_of(run).expect("the full round's edges are named"))
            .collect();
        let mut faces = vec![full.clone()];
        faces.extend(
            (0..self.edges.len())
                .filter(|edge| !full.contains(edge))
                .map(|edge| vec![edge]),
        );
        faces
    }

    /// The walls beside the list's edge `edge` whose top edges it does not
    /// name, by their numbers.
    fn unnamed_beside(&self, edge: usize) -> Vec<usize> {
        self.runs_beside(self.edges[edge].0)
            .into_iter()
            .filter(|&run| self.edge_of(run).is_none())
            .map(|run| 2 + run)
            .collect()
    }

    /// The area of the outline.
    fn outline_area(&self) -> f64 {
        (0..self.outline.len())
            .map(|corner| self.corner(corner).perp_dot(self.corner(corner + 1)))
            .sum::<f64>()
            / 2.0
    }

    /// The length of the lines at `t` from their walls across the shares,
    /// seen from above: along each named wall, its length less `t` times the
    /// leans at its two ends.
    fn shares_at(&self, t: f64) -> f64 {
        self.edges
            .iter()
            .map(|&(run, _)| {
                let wall = self.wall(run);
                wall.from.distance(wall.to) - t * (self.lean(run, false) + self.lean(run, true))
            })
            .sum()
    }

    /// What the plate keeps once its named edges are rounded at [`RADIUS`]
    /// and mitred, as the module's documentation derives it: the whole
    /// outline up to the rounds' axes, and over them a quarter round swept
    /// along the shares, from the walls up to the axes.
    fn rounded(&self) -> f64 {
        (HEIGHT - RADIUS) * self.outline_area()
            + quarter_round_swept_along(self.shares_at(0.0), self.shares_at(RADIUS))
    }

    /// What the plate keeps once its named edges are chamfered at [`RADIUS`]
    /// into a hip, as the module's documentation derives it: the whole outline
    /// up to the flats' feet, and over them a flat swept along the shares,
    /// from the walls up to the ridge.
    fn hipped(&self) -> f64 {
        (HEIGHT - RADIUS) * self.outline_area()
            + flat_swept_along(self.shares_at(0.0), self.shares_at(RADIUS))
    }

    /// The names of the list's edges, in `order`, as indices into
    /// [`Plate::edges`].
    fn names(&self, order: &[usize]) -> Vec<EdgeName> {
        order
            .iter()
            .map(|&edge| self.wall(self.edges[edge].0).name(&self.part))
            .collect()
    }

    /// The fillet at [`RADIUS`] on the list's edges, named in `order`.
    fn filleted(&self, order: &[usize]) -> Result<Filleted, Declined> {
        self.part.fillet_edges(&self.names(order), RADIUS)
    }

    /// The chamfer at [`RADIUS`] on the list's edges, named in `order`.
    fn chamfered(&self, order: &[usize]) -> Result<Chamfered, Declined> {
        self.part.chamfer_edges(&self.names(order), RADIUS)
    }

    /// What the `cut` — a fillet or a chamfer — on the edges named in `order`
    /// is called.
    fn called(&self, cut: &str, order: &[usize]) -> String {
        let called: Vec<&str> = order
            .iter()
            .map(|&edge| self.edges[edge].1.as_str())
            .collect();
        format!(
            "the {cut} at {RADIUS} on {}, on {}",
            called.join(", then "),
            self.called
        )
    }
}

/// Holds that the arithmetic of the shares gives the plate's rounded body the
/// volume the module's documentation writes out for it.
fn the_shares_give(plate: &Plate, volume: f64) {
    assert!(
        (plate.rounded() - volume).abs() <= EXACT * volume,
        "{}: the shares give {}, where the documentation writes {volume}",
        plate.called,
        plate.rounded()
    );
}

/// What a right-angled triangle whose legs are [`RADIUS`] holds swept along
/// lines whose length runs evenly from `at_the_walls` up to `at_the_ridge`:
/// half the radius squared along `at_the_ridge`, and a sixth of the radius
/// cubed for each unit the line shrinks per unit climbed.
fn flat_swept_along(at_the_walls: f64, at_the_ridge: f64) -> f64 {
    let r = RADIUS;
    at_the_ridge * r * r / 2.0 + (at_the_walls - at_the_ridge) * r * r / 6.0
}

/// What a quarter round of [`RADIUS`] holds swept along lines whose length
/// runs evenly from `at_the_walls` up to `at_the_axes`: the quarter disc
/// along `at_the_axes`, and a third of the radius cubed for each unit the
/// line shrinks per unit climbed.
fn quarter_round_swept_along(at_the_walls: f64, at_the_axes: f64) -> f64 {
    let r = RADIUS;
    at_the_axes * PI * r * r / 4.0 + (at_the_walls - at_the_axes) / r * r.powi(3) / 3.0
}

/// The prism the full round takes away, raised whole along X past both ends
/// of the plate: all that stands over the front and the back, along y = 0 and
/// y = [`WIDTH`], outside the half-cylinder about the line [`RADIUS`] under
/// the middle of the top.
fn full_round_tool(plate: &Plate) -> Body {
    let far = 2.0 * RADIUS + 2.0;
    let foot = HEIGHT - RADIUS;
    let corners = vec![
        DVec2::new(-far, foot),
        DVec2::new(0.0, foot),
        DVec2::new(WIDTH, foot),
        DVec2::new(WIDTH + far, foot),
        DVec2::new(WIDTH + far, HEIGHT + far),
        DVec2::new(-far, HEIGHT + far),
    ];
    let mut runs = vec![Run::Straight; corners.len()];
    runs[1] = Run::Round {
        center: DVec2::new(RADIUS, foot),
        turn: -PI,
    };
    let [left, right] = [f64::min, f64::max].map(|bound| {
        plate
            .outline
            .iter()
            .map(|corner| corner.x)
            .fold(plate.outline[0].x, bound)
    });
    plate
        .part
        .tool_raised(
            &profile(Contour { corners, runs }),
            Frame {
                origin: DVec3::new(left - 2.0, 0.0, 0.0),
                u: DVec3::Y,
                v: DVec3::Z,
            },
            DVec3::X * (right - left + 4.0),
        )
        .expect("the tool raises")
}

/// What the plate keeps once its named edges are rounded at [`RADIUS`],
/// computed apart from the step: the full round's prism, then each other
/// round's, raised whole along its wall's line and kept on its own side of
/// each mitre it shares with another such round, taken away by the booleans.
fn rounded_by_booleans(plate: &Plate) -> f64 {
    let walls = plate.walls();
    let faces = plate.faces();
    let full = &faces[0];
    let mitres = plate.mitres();
    let rounded = plate
        .part
        .difference(&full_round_tool(plate))
        .expect("the full round's prism cuts the plate");
    (0..walls.len())
        .filter(|edge| !full.contains(edge))
        .fold(rounded, |cut, edge| {
            let prism = mitres
                .iter()
                .filter(|mitre| {
                    mitre.edges.contains(&edge) && mitre.edges.iter().all(|one| !full.contains(one))
                })
                .fold(walls[edge].tool(&cut), |prism, mitre| {
                    let (normal, offset) = mitre.kept_side_of(&walls[edge]);
                    prism.behind(normal, offset)
                });
            cut.difference(&prism)
                .expect("a round's prism cuts the plate")
        })
        .volume()
}

/// Every order `count` things can be named in.
fn every_order(count: usize) -> Vec<Vec<usize>> {
    if count == 0 {
        return vec![Vec::new()];
    }
    every_order(count - 1)
        .into_iter()
        .flat_map(|shorter| {
            (0..count).map(move |at| {
                let mut order = shorter.clone();
                order.insert(at, count - 1);
                order
            })
        })
        .collect()
}

/// The orders of a plate pointed at both ends whose six edges are listed as
/// the front, the right point's front and back, the back, the left point's
/// back and front: every order of each end's four edges — the front, the
/// back and that end's two point edges — the two ends' point edges named side
/// by side, the right's first, in both pairings of the right's with the
/// left's. All 720 orders take minutes, and are the campaign's; these hold
/// every order the four edges at either end can be named in, twice.
fn each_end_in_every_order(count: usize) -> Vec<Vec<usize>> {
    assert_eq!(count, 6, "a plate pointed at both ends lists six edges");
    let [front, right_front, right_back, back, left_back, left_front] = [0, 1, 2, 3, 4, 5];
    let pairings = [
        [[right_front, left_front], [right_back, left_back]],
        [[right_front, left_back], [right_back, left_front]],
    ];
    pairings
        .into_iter()
        .flat_map(|[first, second]| {
            every_order(4).into_iter().map(move |at_one_end| {
                at_one_end
                    .into_iter()
                    .flat_map(|place| match place {
                        0 => vec![front],
                        1 => first.to_vec(),
                        2 => second.to_vec(),
                        _ => vec![back],
                    })
                    .collect()
            })
        })
        .collect()
}

/// The one order the plate lists its `count` edges in, the issue's where it
/// names one.
fn the_listed_order(count: usize) -> Vec<Vec<usize>> {
    vec![(0..count).collect()]
}

/// Each face of a body and the sides of the faces it meets, one for each edge
/// it has, every face laid on the edges named in `order` read by the edge it
/// was laid on, as the rank the plate's listed order gives that edge: what
/// tells two bodies the same face for face, whatever the order their edges
/// were named in. A patch closing one of `corners`, numbered past every
/// edge's rank, is read as the number the listed order gives the patch of
/// that corner; any other number past them as itself.
fn meetings(
    body: &Body,
    start: usize,
    order: &[usize],
    corners: &[[usize; 3]],
) -> BTreeMap<Vec<u32>, Vec<Vec<u32>>> {
    let listed_order: Vec<usize> = (0..order.len()).collect();
    let [own, listed] = [order, &listed_order[..]].map(|order| patches(start, order, corners));
    let as_listed = |side: Vec<u32>| -> Vec<u32> {
        let mut read: Vec<u32> = side
            .into_iter()
            .map(|number| {
                let number = number as usize;
                if number < start {
                    number as u32
                } else if number < start + order.len() {
                    (start + order[number - start]) as u32
                } else {
                    own.iter()
                        .position(|&patch| patch == number)
                        .map_or(number, |corner| listed[corner]) as u32
                }
            })
            .collect();
        read.sort();
        read
    };
    let mut met: BTreeMap<Vec<u32>, Vec<Vec<u32>>> = BTreeMap::new();
    for name in body.edge_names() {
        let [first, second] = name.between.map(as_listed);
        met.entry(first.clone()).or_default().push(second.clone());
        met.entry(second).or_default().push(first);
    }
    for sides in met.values_mut() {
        sides.sort();
    }
    met
}

/// What the faces of `body`, laid on the edges named in `order`, meet
/// otherwise than those of `reference`, laid on them named in
/// `reference_order`, each laid face read by the edge it was laid on and each
/// patch by the corner of `corners` it closes: one line for each face that
/// does.
fn met_otherwise(
    start: usize,
    order: &[usize],
    body: &Body,
    reference_order: &[usize],
    reference: &Body,
    corners: &[[usize; 3]],
) -> Vec<String> {
    let own = meetings(body, start, order, corners);
    let theirs = meetings(reference, start, reference_order, corners);
    let faces: BTreeSet<&Vec<u32>> = own.keys().chain(theirs.keys()).collect();
    faces
        .into_iter()
        .filter(|face| own.get(*face) != theirs.get(*face))
        .map(|face| {
            format!(
                "face {face:?} meets {:?}, where the order it is read against lays it \
                 meeting {:?}",
                own.get(face),
                theirs.get(face)
            )
        })
        .collect()
}

/// Holds that a body whose faces meet as those of `reference`, the one laid
/// with the edges named in the plate's listed order, is that body: the same
/// matter, and the plate's flat faces at the same corners.
fn same_body_as(plate: &Plate, body: &Body, reference: &Body, what: &str) {
    assert!(
        (body.volume() - reference.volume()).abs() <= EXACT * reference.volume(),
        "{what}: the body holds {}, where the listed order lays one of {}",
        body.volume(),
        reference.volume()
    );
    for face in numbers(&plate.part) {
        let [own, theirs] =
            [body, reference].map(|laid| laid.plane_of(face).map(|plane| plane.corners));
        let alike = match (&own, &theirs) {
            (Some(own), Some(theirs)) => same_points(own, theirs),
            (None, None) => true,
            _ => false,
        };
        assert!(
            alike,
            "{what}: face {face} has its corners at {own:?}, where the listed order leaves them \
             at {theirs:?}"
        );
    }
}

/// Holds that the fillet at [`RADIUS`] on the plate's listed edges, named in
/// `order` and laid as `filleted`, takes the value whole and lays every round
/// at that radius, each mitred against its neighbours up to its crown: the
/// body exact, closed, uncrossed and drawn, holding what the arithmetic
/// promises; the full round answering to both its edges' numbers and every
/// other round to its own, the top gone and nothing laid at a crown; each
/// round drawn on its own cylinder over its own share of the top, and met
/// there from outside; each mitre running up to one of the plate's crowns,
/// its two rounds drawn up to both its ends, from the corner their walls share
/// up to the crown, and meeting nowhere off the vertical plane through the
/// two; the rounds whose shares reach a crown meeting at one vertex there;
/// each round meeting its walls, its neighbours across its mitres and the
/// walls not named it runs into, by one edge each; and the walls set back by
/// the radius under them.
fn mitres_each_round_against_its_neighbours(
    plate: &Plate,
    order: &[usize],
    filleted: &Filleted,
    what: &str,
) {
    let r = RADIUS;
    let part = &plate.part;
    let start = part.faces_end();
    let walls = plate.walls();
    let count = walls.len();
    let shares = plate.shares();
    let mitres = plate.mitres();
    let faces = plate.faces();
    let rounds: Vec<Round> = walls
        .iter()
        .zip(&shares)
        .map(|(wall, share)| wall.round_over(share))
        .collect();

    taken_as_asked(filleted.asked, filleted.taken, r, what);
    let body = &filleted.body;
    let area: f64 = rounds.iter().map(Round::area).sum();
    sound_drawn_within(body, plate.rounded(), DRAWN * reach_of(part) * area, what);

    let rank_of = |edge: usize| {
        start
            + order
                .iter()
                .position(|&named| named == edge)
                .expect("every edge is named")
    };
    let face_holding = |edge: usize| {
        faces
            .iter()
            .find(|face| face.contains(&edge))
            .expect("every edge's round is one face")
    };
    let side_of = |edge: usize| -> Vec<usize> {
        let mut side: Vec<usize> = face_holding(edge)
            .iter()
            .map(|&each| rank_of(each))
            .collect();
        side.sort();
        side
    };
    let number_of = |edge: usize| side_of(edge)[0];
    let round_called = |edge: usize| {
        if face_holding(edge).len() > 1 {
            "the full round".to_string()
        } else {
            format!("the round of {}", walls[edge].called)
        }
    };

    assert!(
        !body.has_face(TOP),
        "{what}: the top is gone, the full round over it"
    );
    let mut kept_and_laid = numbers(part);
    kept_and_laid.remove(&TOP);
    kept_and_laid.extend(start..start + count);
    assert_eq!(
        numbers(body),
        kept_and_laid,
        "{what}: every face of the plate but its top, the full round answering to both its \
         edges' ranks and every other round to its own, and no face laid at a crown"
    );
    assert_eq!(
        body.faces_end(),
        start + count,
        "{what}: the next step numbers its faces past the {count} the list gave its edges"
    );
    for face in &faces {
        let laid = side_of(face[0]);
        if face.len() > 1 {
            one_curved_face_answers_to(body, &laid, &format!("{what}: the full round"));
        } else {
            assert!(
                !body.is_flat(laid[0]) && body.plane_of(laid[0]).is_none(),
                "{what}: {}, face {}, is curved, and offers no plane to draw on",
                round_called(face[0]),
                laid[0]
            );
        }
    }

    let drawn_of =
        |edge: usize| -> Vec<DVec3> { body.triangles_of(number_of(edge)).flatten().collect() };
    for face in &faces {
        let which = round_called(face[0]);
        let drawn = drawn_of(face[0]);
        assert!(!drawn.is_empty(), "{what}: {which} is drawn");
        for &point in &drawn {
            assert!(
                face.iter()
                    .any(|&edge| rounds[edge].holds(point)
                        && shares[edge].inside_by(point) >= -PLACE),
                "{what}: {which} is drawn through {point}, off the quarter round of {r} over \
                 the share of the top of each of its walls"
            );
        }
        for &edge in face {
            met_from_outside_where(
                body,
                number_of(edge),
                &rounds[edge],
                |aim| shares[edge].inside_by(aim) > CLEAR_OF_THE_MITRE,
                &format!(
                    "{what}: {which}, over the wall under {}, clear of its mitres",
                    walls[edge].called
                ),
            );
        }
    }

    for mitre in &mitres {
        assert!(
            plate
                .crowns
                .iter()
                .any(|crown| crown.distance(mitre.crown) < PLACE),
            "{what}: the arithmetic runs the mitre at {} up to {}, none of the crowns {:?}",
            mitre.called,
            mitre.crown,
            plate.crowns
        );
        let [one, other] = mitre.edges;
        let [one_drawn, other_drawn] = [drawn_of(one), drawn_of(other)];
        let foot = mitre.corner.extend(HEIGHT - r);
        for (point, at) in [(foot, mitre.called.as_str()), (mitre.crown, "the crown")] {
            for (drawn, which) in [
                (&one_drawn, round_called(one)),
                (&other_drawn, round_called(other)),
            ] {
                assert!(
                    drawn_through(drawn, point),
                    "{what}: {which} is drawn up to {at}, {point}, where the mitre at {} ends",
                    mitre.called
                );
            }
        }
        let between_the_two: Vec<&Mitre> = mitres
            .iter()
            .filter(|each| {
                let [first, second] = each.edges.map(face_holding);
                (first, second) == (face_holding(one), face_holding(other))
                    || (second, first) == (face_holding(one), face_holding(other))
            })
            .collect();
        for &point in one_drawn
            .iter()
            .filter(|&&point| drawn_through(&other_drawn, point))
        {
            assert!(
                between_the_two.iter().any(|each| each.off(point) < PLACE),
                "{what}: {} and {} meet at {point}, off the vertical plane through the corner \
                 and the crown of every mitre between them, the one at {} among them",
                round_called(one),
                round_called(other),
                mitre.called
            );
        }
    }

    for &crown in &plate.crowns {
        let mut at_the_crown: Vec<Vec<u32>> = faces
            .iter()
            .filter(|face| face.iter().any(|&edge| shares[edge].reaches(crown)))
            .map(|face| {
                side_of(face[0])
                    .into_iter()
                    .map(|number| number as u32)
                    .collect()
            })
            .collect();
        at_the_crown.sort();
        let vertices = body
            .vertex_names()
            .into_iter()
            .filter(|vertex| vertex.faces == at_the_crown)
            .count();
        assert_eq!(
            vertices, 1,
            "{what}: the rounds whose shares reach the crown {crown} meet at one vertex there"
        );
    }

    for face in &faces {
        let mut met: Vec<Vec<usize>> = face.iter().map(|&edge| vec![walls[edge].number]).collect();
        for mitre in &mitres {
            let [one, other] = mitre.edges;
            for (own, beside) in [(one, other), (other, one)] {
                if face.contains(&own) {
                    met.push(side_of(beside));
                }
            }
        }
        let unnamed: BTreeSet<usize> = face
            .iter()
            .flat_map(|&edge| plate.unnamed_beside(edge))
            .collect();
        met.extend(unnamed.into_iter().map(|number| vec![number]));
        let met: Vec<&[usize]> = met.iter().map(Vec::as_slice).collect();
        assert_eq!(
            sides_met_by(body, &side_of(face[0])),
            sides_answering(&met),
            "{what}: {} meets its walls along their feet, each round beside it along their \
             mitre, and each wall not named it runs into, by one edge each",
            round_called(face[0])
        );
    }

    for (edge, wall) in walls.iter().enumerate() {
        let [from, to] = [wall.from, wall.to];
        corners_are(
            body,
            wall.number,
            &[
                from.extend(0.0),
                to.extend(0.0),
                to.extend(HEIGHT - r),
                from.extend(HEIGHT - r),
            ],
            &format!(
                "{what}: the wall under {}, set back by the radius from the top",
                wall.called
            ),
        );
        let [before, after] = plate.runs_beside(plate.edges[edge].0).map(|run| 2 + run);
        assert_eq!(
            sides_met_by(body, &[wall.number]),
            sides_answering(&[&[FLOOR], &[before], &[after], &side_of(edge)]),
            "{what}: the wall under {} meets the floor, the walls on either side along its \
             uprights, and its round along its top",
            wall.called
        );
    }
}

/// What the fillet at [`RADIUS`] laid on plates' listed edges, order by
/// order: the orders declined, those taking less than the value asked, those
/// whose faces meet otherwise than the first order that took it whole.
struct Laid {
    declined: Vec<String>,
    short: Vec<String>,
    laid_otherwise: Vec<String>,
}

/// The fillet at [`RADIUS`] on each of `plates`' listed edges, in each order
/// `orders` gives for that many edges, after the booleans have been held to
/// give the matter the arithmetic does: every order taking the value whole
/// whose faces meet as the first such order's do held whole — the mitred
/// rounds, and the same body as that order's — and every other order read
/// into [`Laid`].
fn laid_in_each_order(plates: &[Plate], orders: fn(usize) -> Vec<Vec<usize>>) -> Laid {
    let mut laid = Laid {
        declined: Vec::new(),
        short: Vec::new(),
        laid_otherwise: Vec::new(),
    };
    for plate in plates {
        let count = plate.edges.len();
        let start = plate.part.faces_end();
        let promised = plate.rounded();
        let by_booleans = rounded_by_booleans(plate);
        assert!(
            (by_booleans - promised).abs() <= EXACT * promised,
            "{}: each round's prism, cut from the plate by the booleans, leaves {by_booleans}, \
             where arithmetic promises {promised}",
            plate.called
        );
        let mut reference: Option<(Vec<usize>, Filleted)> = None;
        for order in orders(count) {
            let what = plate.called("fillet", &order);
            let filleted = match plate.filleted(&order) {
                Ok(filleted) => filleted,
                Err(reason) => {
                    laid.declined.push(format!("{what}: declined, {reason:?}"));
                    continue;
                }
            };
            if (filleted.taken - RADIUS).abs() >= PLACE {
                laid.short.push(format!("{what}: took {}", filleted.taken));
                continue;
            }
            if let Some((reference_order, reference)) = &reference {
                let otherwise = met_otherwise(
                    start,
                    &order,
                    &filleted.body,
                    reference_order,
                    &reference.body,
                    &[],
                );
                if !otherwise.is_empty() {
                    laid.laid_otherwise
                        .push(format!("{what}:\n  {}", otherwise.join("\n  ")));
                    continue;
                }
            }
            mitres_each_round_against_its_neighbours(plate, &order, &filleted, &what);
            match &reference {
                Some((_, reference)) => {
                    same_body_as(plate, &filleted.body, &reference.body, &what);
                }
                None => reference = Some((order, filleted)),
            }
        }
    }
    laid
}

/// Holds, for each of `plates`, that the fillet at [`RADIUS`] on its listed
/// edges lays in each order `orders` gives for that many edges one body, the
/// mitred rounds, as [`laid_in_each_order`] holds it: no order declined, none
/// taking less than the value asked, none whose faces meet otherwise.
fn lays_one_mitred_body_in_each_order(plates: &[Plate], orders: fn(usize) -> Vec<Vec<usize>>) {
    let laid = laid_in_each_order(plates, orders);
    assert!(
        laid.declined.is_empty() && laid.short.is_empty() && laid.laid_otherwise.is_empty(),
        "the fillet at {RADIUS} on a full round and on the edges of the plate's ends, each \
         mitred against its neighbours, lays one body whichever edge the list names first; \
         declined:\n{}\ntaking less than the value asked:\n{}\nits faces meeting otherwise \
         than in the first order taking the value whole:\n{}",
        laid.declined.join("\n"),
        laid.short.join("\n"),
        laid.laid_otherwise.join("\n")
    );
}

/// Holds that every order of `listed`'s edges, each the edge between the two
/// faces numbered, named in a fillet at [`RADIUS`] on `part`, is a broken
/// step and its reason, `Unsupported`; `what` says what the list is.
fn declined_in_every_order(part: &Body, listed: &[([usize; 2], &str)], what: &str) {
    let not_declined: Vec<String> = every_order(listed.len())
        .into_iter()
        .filter_map(|order| {
            let names: Vec<EdgeName> = order
                .iter()
                .map(|&edge| {
                    let [one, other] = listed[edge].0;
                    edge_between(part, one, other)
                })
                .collect();
            let called: Vec<&str> = order.iter().map(|&edge| listed[edge].1).collect();
            let called = called.join(", then ");
            match part.fillet_edges(&names, RADIUS) {
                Err(Declined::Unsupported) => None,
                Ok(filleted) => Some(format!(
                    "the fillet on {called}: a body of {}, taken {}",
                    filleted.body.volume(),
                    filleted.taken
                )),
                Err(declined) => Some(format!("the fillet on {called}: declined, {declined:?}")),
            }
        })
        .collect();
    assert!(
        not_declined.is_empty(),
        "the fillet at {RADIUS} on {what} is a broken step and its reason, `Unsupported`, \
         whatever the order; not so:\n{}",
        not_declined.join("\n")
    );
}

/// Holds that the chamfer at [`RADIUS`] on the plate's listed edges, named in
/// `order` and laid as `chamfered`, takes the value whole and lays a hip: the
/// body exact, closed and uncrossed, holding what the arithmetic promises;
/// one flat for each edge, numbered in the order the list names them, the top
/// gone; each flat over its own share of the top, from its wall's two ends one
/// radius under the top up to where its share closes, and facing halfway
/// between the top's way and its wall's; each flat meeting its wall, its
/// neighbours across their mitres, the other flat of the front and back
/// across the ridge, and the walls not named it runs into, by one edge each;
/// the flats whose shares reach a crown meeting at one vertex there; and the
/// walls set back by the distance under them.
fn flattens_into_a_hip(plate: &Plate, order: &[usize], chamfered: &Chamfered, what: &str) {
    let r = RADIUS;
    let part = &plate.part;
    let start = part.faces_end();
    let walls = plate.walls();
    let count = walls.len();
    let shares = plate.shares();
    let mitres = plate.mitres();
    let faces = plate.faces();
    let ridge = &faces[0];

    taken_as_asked(chamfered.asked, chamfered.taken, r, what);
    let body = &chamfered.body;
    let promised = plate.hipped();
    sound_drawn_within(body, promised, EXACT * promised, what);

    let flat_of = |edge: usize| {
        start
            + order
                .iter()
                .position(|&named| named == edge)
                .expect("every edge is named")
    };
    assert!(
        !body.has_face(TOP),
        "{what}: the top is gone, the front's and the back's flats meeting in a ridge over it"
    );
    let mut kept_and_laid = numbers(part);
    kept_and_laid.remove(&TOP);
    kept_and_laid.extend(start..start + count);
    assert_eq!(
        numbers(body),
        kept_and_laid,
        "{what}: every face of the plate but its top, one flat for each edge, numbered in the \
         order the list names them, and no face laid at a crown"
    );
    assert_eq!(
        body.faces_end(),
        start + count,
        "{what}: the next step numbers its faces past the {count} the list gave its edges"
    );

    for (edge, wall) in walls.iter().enumerate() {
        let flat = flat_of(edge);
        let which = format!("{what}: the flat of {}", wall.called);
        let inward = -wall.outward().truncate();
        let lifted: Vec<DVec3> = shares[edge]
            .corners
            .iter()
            .map(|&corner| corner.extend(HEIGHT - r + (corner - wall.from).dot(inward)))
            .collect();
        corners_are(
            body,
            flat,
            &lifted,
            &format!("{which}, over its share of the top"),
        );
        faces_toward(body, flat, (wall.outward() + DVec3::Z).normalize(), &which);
        let mut met: Vec<Vec<usize>> = vec![vec![wall.number]];
        for mitre in &mitres {
            let [one, other] = mitre.edges;
            for (own, beside) in [(one, other), (other, one)] {
                if own == edge {
                    met.push(vec![flat_of(beside)]);
                }
            }
        }
        if ridge.contains(&edge) {
            met.extend(
                ridge
                    .iter()
                    .filter(|&&other| other != edge)
                    .map(|&other| vec![flat_of(other)]),
            );
        }
        met.extend(
            plate
                .unnamed_beside(edge)
                .into_iter()
                .map(|number| vec![number]),
        );
        let met: Vec<&[usize]> = met.iter().map(Vec::as_slice).collect();
        assert_eq!(
            sides_met_by(body, &[flat]),
            sides_answering(&met),
            "{which} meets its wall along its foot, the flats beside it — across the ridge \
             along the middle line and the hips at the corners — and the walls not named it runs \
             into, by one edge each"
        );

        let [from, to] = [wall.from, wall.to];
        corners_are(
            body,
            wall.number,
            &[
                from.extend(0.0),
                to.extend(0.0),
                to.extend(HEIGHT - r),
                from.extend(HEIGHT - r),
            ],
            &format!(
                "{what}: the wall under {}, set back by the distance from the top",
                wall.called
            ),
        );
        let [before, after] = plate.runs_beside(plate.edges[edge].0).map(|run| 2 + run);
        assert_eq!(
            sides_met_by(body, &[wall.number]),
            sides_answering(&[&[FLOOR], &[before], &[after], &[flat]]),
            "{what}: the wall under {} meets the floor, the walls on either side along its \
             uprights, and its flat along its top",
            wall.called
        );
    }

    for &crown in &plate.crowns {
        let mut at_the_crown: Vec<Vec<u32>> = (0..count)
            .filter(|&edge| shares[edge].reaches(crown))
            .map(|edge| vec![flat_of(edge) as u32])
            .collect();
        at_the_crown.sort();
        let vertices = body
            .vertex_names()
            .into_iter()
            .filter(|vertex| vertex.faces == at_the_crown)
            .count();
        assert_eq!(
            vertices, 1,
            "{what}: the flats whose shares reach the crown {crown} meet at one vertex there"
        );
    }
}

/// Holds, for each of `plates`, that the chamfer at [`RADIUS`] on its listed
/// edges lays in each order `orders` gives for that many edges the one hip
/// the listed order lays: every body whose faces meet as that order's do held
/// whole, and its flats at the corners of that order's, each read by the edge
/// it was laid on; then every order declined, and every one whose faces meet
/// otherwise, listed together.
fn chamfers_into_one_hip_in_each_order(plates: &[Plate], orders: fn(usize) -> Vec<Vec<usize>>) {
    let mut declined = Vec::new();
    let mut laid_otherwise = Vec::new();
    for plate in plates {
        let count = plate.edges.len();
        let start = plate.part.faces_end();
        let listed: Vec<usize> = (0..count).collect();
        let reference = plate.chamfered(&listed);
        for order in orders(count) {
            let what = plate.called("chamfer", &order);
            let chamfered = match plate.chamfered(&order) {
                Ok(chamfered) => chamfered,
                Err(reason) => {
                    declined.push(format!("{what}: declined, {reason:?}"));
                    continue;
                }
            };
            if let Ok(reference) = &reference {
                let otherwise = met_otherwise(
                    start,
                    &order,
                    &chamfered.body,
                    &listed,
                    &reference.body,
                    &[],
                );
                if !otherwise.is_empty() {
                    laid_otherwise.push(format!("{what}:\n  {}", otherwise.join("\n  ")));
                    continue;
                }
            }
            flattens_into_a_hip(plate, &order, &chamfered, &what);
            if let Ok(reference) = &reference {
                same_body_as(plate, &chamfered.body, &reference.body, &what);
                for edge in 0..count {
                    let laid = start
                        + order
                            .iter()
                            .position(|&named| named == edge)
                            .expect("every edge is named");
                    let [own, theirs] = [(&chamfered.body, laid), (&reference.body, start + edge)]
                        .map(|(body, flat)| body.plane_of(flat).map(|plane| plane.corners));
                    assert!(
                        matches!((&own, &theirs), (Some(own), Some(theirs)) if same_points(own, theirs)),
                        "{what}: the flat of {} has its corners at {own:?}, where the listed \
                         order lays them at {theirs:?}",
                        plate.edges[edge].1
                    );
                }
            }
        }
    }
    assert!(
        declined.is_empty() && laid_otherwise.is_empty(),
        "the chamfer at {RADIUS} on the top's front and back edges and on the two edges of the \
         point lays one hip whichever edge the list names first, the one the listed order \
         lays; declined:\n{}\nits faces meeting otherwise than in the listed order:\n{}",
        declined.join("\n"),
        laid_otherwise.join("\n")
    );
}

#[test]
fn a_fillet_on_a_full_round_and_the_two_edges_of_its_pointed_end_mitres_each_point_round_against_its_neighbours_up_to_the_crown()
 {
    let plate = Plate::pointed(33.0, DVec3::new(33.0 - 3.0 * SQRT_2, 3.0, 10.0));
    the_shares_give(
        &plate,
        1305.0 + 36.0 * SQRT_2 + (66.0 - 6.0 * SQRT_2) * 9.0 * PI / 4.0,
    );
    lays_one_mitred_body_in_each_order(&[plate], the_listed_order);
}

#[test]
fn a_fillet_on_a_full_round_and_the_two_edges_of_its_pointed_end_lays_the_same_body_whatever_the_order()
 {
    lays_one_mitred_body_in_each_order(
        &[Plate::pointed(
            33.0,
            DVec3::new(33.0 - 3.0 * SQRT_2, 3.0, 10.0),
        )],
        every_order,
    );
}

#[test]
fn a_fillet_on_a_full_round_and_the_two_edges_of_a_v_notched_end_mitres_each_notch_edge_s_round_against_its_neighbours_down_to_the_notch_whatever_the_order()
 {
    let notched = Plate::pointed(27.0, DVec3::new(27.0 - 3.0 * SQRT_2, 3.0, 10.0));
    the_shares_give(
        &notched,
        1215.0 + 36.0 * SQRT_2 + (54.0 - 6.0 * SQRT_2) * 9.0 * PI / 4.0,
    );
    lays_one_mitred_body_in_each_order(
        &[
            notched,
            Plate::pointed(28.0, DVec3::new(28.0 - 13f64.sqrt(), 3.0, 10.0)),
        ],
        every_order,
    );
}

#[test]
fn a_fillet_on_a_full_round_and_the_two_edges_of_a_sharper_or_a_blunter_point_mitres_each_point_round_against_its_neighbours_up_to_the_crown()
 {
    lays_one_mitred_body_in_each_order(
        &[
            Plate::pointed(39.0, DVec3::new(39.0 - 3.0 * 10f64.sqrt(), 3.0, 10.0)),
            Plate::pointed(32.0, DVec3::new(32.0 - 13f64.sqrt(), 3.0, 10.0)),
        ],
        every_order,
    );
}

#[test]
fn a_chamfer_on_a_full_round_pair_s_edges_and_the_two_edges_of_a_pointed_end_stays_a_hip_whose_flats_meet_at_the_crown()
 {
    chamfers_into_one_hip_in_each_order(
        &[
            Plate::pointed(33.0, DVec3::new(33.0 - 3.0 * SQRT_2, 3.0, 10.0)),
            Plate::pointed(39.0, DVec3::new(39.0 - 3.0 * 10f64.sqrt(), 3.0, 10.0)),
            Plate::pointed(32.0, DVec3::new(32.0 - 13f64.sqrt(), 3.0, 10.0)),
        ],
        every_order,
    );
}

#[test]
fn the_blunt_the_lopsided_and_the_bevelled_ends_are_still_filleted_at_the_value_main_takes() {
    let ends_of = |end: &[DVec2]| {
        let mut outline = vec![DVec2::ZERO];
        outline.extend_from_slice(end);
        outline.push(DVec2::new(0.0, WIDTH));
        outline
    };
    let pointed = |tip: DVec2| ends_of(&[DVec2::new(LENGTH, 0.0), tip, DVec2::new(LENGTH, WIDTH)]);
    let bevelled = ends_of(&[
        DVec2::new(29.0, 0.0),
        DVec2::new(30.0, 1.0),
        DVec2::new(30.0, 5.0),
        DVec2::new(29.0, WIDTH),
    ]);
    let cases = [
        (
            "the blunt point, its tip at (31, 3)",
            pointed(DVec2::new(31.0, 3.0)),
            vec![2, 3, 4, 5],
            6.0 / 10f64.sqrt(),
        ),
        (
            "the lopsided point, its tip at (33, 2)",
            pointed(DVec2::new(33.0, 2.0)),
            vec![2, 3, 4, 5],
            2.0,
        ),
        (
            "the bevelled end, its end edge named",
            bevelled.clone(),
            vec![2, 3, 4, 5, 6],
            1.0,
        ),
        (
            "the bevelled end, its end edge left out",
            bevelled,
            vec![2, 3, 5, 6],
            1.0,
        ),
    ];

    for (called, outline, walls, value) in cases {
        let part = raised(Contour::straight(outline), HEIGHT);
        let what = format!(
            "the fillet at {RADIUS} on {called}, the top edges of walls {walls:?} named in turn"
        );
        let names: Vec<EdgeName> = walls
            .iter()
            .map(|&wall| edge_between(&part, TOP, wall))
            .collect();

        let filleted = part
            .fillet_edges(&names, RADIUS)
            .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));

        assert!(
            (filleted.asked - RADIUS).abs() < PLACE && (filleted.taken - value).abs() < PLACE,
            "{what}: asked {} and took {}, where main takes {value}",
            filleted.asked,
            filleted.taken
        );
        let body = &filleted.body;
        assert!(
            body.is_exact(),
            "{what}: the exact kernel computed the body"
        );
        let triangles = body.triangles();
        assert_eq!(closed(&triangles), Ok(()), "{what}");
        assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
    }
}

#[test]
fn a_fillet_on_a_full_round_the_two_edges_of_a_v_notched_end_and_the_upright_at_the_notch_s_bottom_is_declined_as_unsupported_whatever_the_order()
 {
    let plate = Plate::pointed(27.0, DVec3::ZERO);
    declined_in_every_order(
        &plate.part,
        &[
            ([TOP, FRONT], "the top's front edge"),
            ([TOP, POINT_FRONT], "the notch's front edge"),
            ([TOP, POINT_BACK], "the notch's back edge"),
            ([TOP, BACK], "the top's back edge"),
            (
                [POINT_FRONT, POINT_BACK],
                "the upright at the notch's bottom",
            ),
        ],
        &format!(
            "a full round, the two edges of the notch and the upright where they meet, on {}, \
             until #914 builds it",
            plate.called
        ),
    );
}

/// Where the list of a [`Tip`] names the upright at the tip: after the four
/// top edges, as [`Plate::pointed`] lists them.
const AT_THE_TIP: usize = 4;

/// #843's pointed plate with the upright at its tip named after its four top
/// edges: the plate, and the centre of the piece of sphere closing the tip,
/// where the issue puts it. The point's two top edges and that upright meet at
/// the tip, three convex rounds, and #699 closes such a corner by a piece of
/// sphere of [`RADIUS`] about the point one radius from its three faces.
struct Tip {
    plate: Plate,
    centre: DVec3,
}

impl Tip {
    /// The plate whose point's tip stands at `x` on the middle line, the piece
    /// of sphere at its tip about `centre`, one radius under the crown #843's
    /// mitres meet at.
    fn at(x: f64, centre: DVec3) -> Tip {
        Tip {
            plate: Plate::pointed(x, centre + DVec3::Z * RADIUS),
            centre,
        }
    }

    /// The list's five edges, each as the two faces it lies between, with
    /// what it is called.
    fn listed(&self) -> Vec<([usize; 2], String)> {
        self.plate
            .edges
            .iter()
            .map(|(run, called)| ([TOP, 2 + run], called.clone()))
            .chain([(
                [POINT_FRONT, POINT_BACK],
                "the upright at the tip".to_string(),
            )])
            .collect()
    }

    /// The fillet at [`RADIUS`] on the list's edges, named in `order`.
    fn filleted(&self, order: &[usize]) -> Result<Filleted, Declined> {
        let listed = self.listed();
        let names: Vec<EdgeName> = order
            .iter()
            .map(|&edge| {
                let [one, other] = listed[edge].0;
                edge_between(&self.plate.part, one, other)
            })
            .collect();
        self.plate.part.fillet_edges(&names, RADIUS)
    }

    /// What the fillet on the edges named in `order` is called.
    fn called(&self, order: &[usize]) -> String {
        let listed = self.listed();
        let called: Vec<&str> = order.iter().map(|&edge| listed[edge].1.as_str()).collect();
        format!(
            "the fillet at {RADIUS} on {}, on {}",
            called.join(", then "),
            self.plate.called
        )
    }

    /// The point's two walls, the front one then the back one.
    fn point_walls(&self) -> [Wall; 2] {
        [self.plate.wall(1), self.plate.wall(2)]
    }

    /// The ways out of the point's two walls, front then back, level: the
    /// ways the upright's round faces where it leaves them.
    fn out_of_the_point(&self) -> [DVec3; 2] {
        self.point_walls().map(|wall| wall.outward())
    }

    /// Where the upright's round leaves each of the point's walls, front then
    /// back, at the centre's height: one radius out from the centre, square to
    /// the wall.
    fn feet(&self) -> [DVec3; 2] {
        self.out_of_the_point()
            .map(|out| self.centre + out * RADIUS)
    }

    /// The crown, one radius over the centre, where the full round and both
    /// point edges' rounds reach the piece of sphere.
    fn crown(&self) -> DVec3 {
        self.centre + DVec3::Z * RADIUS
    }

    /// The shares of the top the four top edges' rounds are laid over, in the
    /// order the list names them: the front's and the back's as #843 lays
    /// them, from the left end to the mitre at their shoulder; each point
    /// edge's from its shoulder's mitre to the plane through the centre square
    /// to its wall, which closes it at its foot.
    fn shares(&self) -> Vec<Share> {
        let centre = self.centre.truncate();
        let [front_foot, back_foot] = self.feet().map(DVec3::truncate);
        let [point_front, point_back] = self.point_walls();
        vec![
            self.plate.share(0),
            Share {
                corners: vec![point_front.from, front_foot, centre],
            },
            Share {
                corners: vec![back_foot, point_back.to, centre],
            },
            self.plate.share(3),
        ]
    }

    /// The turn of the upright's round, from facing out of the point's front
    /// wall to facing out of its back wall: a half turn less the tip's angle.
    fn turn(&self) -> f64 {
        let [front, back] = self.out_of_the_point();
        front.dot(back).acos()
    }

    /// The upright's round: a cylinder of [`RADIUS`] about the vertical
    /// through the centre, from the floor up to the centre's height, turning
    /// from facing out of the point's front wall to facing out of its back
    /// wall.
    fn upright_round(&self) -> Round {
        Round {
            start: self.centre.truncate().extend(0.0),
            along: DVec3::Z,
            length: self.centre.z,
            radius: RADIUS,
            facing: self.out_of_the_point(),
        }
    }

    /// Whether a point stands in the cell the piece of sphere fills: on the
    /// tip's side of the planes through the centre square to the point's two
    /// walls, and over the level one.
    fn in_the_cell(&self, point: DVec3) -> bool {
        let off = point - self.centre;
        let [front, back] = self.point_walls().map(|wall| wall.along());
        off.dot(front) >= -PLACE && off.dot(back) <= PLACE && off.z >= -PLACE
    }

    /// What the plate keeps once the list's five edges are rounded at
    /// [`RADIUS`] and the tip closed, as the module's documentation derives
    /// it: under the rounds' axes, the outline less the kite between the
    /// centre, the two feet and the tip, given back the upright's round's
    /// sector of it; over them, a quarter round swept along the four shares,
    /// from the walls — the point's from its shoulder to its foot — up to the
    /// axes, where the front's and the back's run from the left end to the
    /// crown and the point's close to nothing; and over the kite, the ball's
    /// sector over the cell.
    fn kept(&self) -> f64 {
        let r = RADIUS;
        let turn = self.turn();
        let [point_front, _] = self.point_walls();
        let [front_foot, _] = self.feet().map(DVec3::truncate);
        let kite = r * front_foot.distance(point_front.to);
        let at_the_walls = 2.0 * LENGTH + 2.0 * point_front.from.distance(front_foot);
        let at_the_axes = 2.0 * self.centre.x;
        (HEIGHT - r) * (self.plate.outline_area() - kite + r * r * turn / 2.0)
            + quarter_round_swept_along(at_the_walls, at_the_axes)
            + r.powi(3) * turn / 3.0
    }

    /// What the plate keeps once the list's five edges are rounded at
    /// [`RADIUS`] and the tip closed, computed apart from the step as #699
    /// computes a corner's piece of sphere: the full round's prism, then each
    /// point edge's round's, raised whole along its wall's line, then the
    /// upright's round's, raised whole up the plate, cut away by the booleans;
    /// then, of what is left, the cell the piece of sphere fills taken away,
    /// and the ball's sector over that cell given back, a third of the radius
    /// cubed times the cell's solid angle, the upright's round's turn.
    fn by_booleans(&self) -> f64 {
        let plate = &self.plate;
        let walls = plate.walls();
        let [point_front, point_back] = self.point_walls();
        let rounded = plate
            .part
            .difference(&full_round_tool(plate))
            .expect("the full round's prism cuts the plate");
        let rounded = [1, 2].into_iter().fold(rounded, |cut, edge| {
            cut.difference(&walls[edge].tool(&cut))
                .expect("a point edge's round's prism cuts the plate")
        });
        let rounded = rounded
            .difference(&upright_tool_at(
                &rounded,
                point_front.to,
                point_front.along().truncate(),
                point_back.along().truncate(),
            ))
            .expect("the upright's round's prism cuts the plate");
        let cell = [-point_front.along(), point_back.along(), -DVec3::Z]
            .into_iter()
            .fold(rounded.clone(), |left, away| {
                left.difference(&beyond(&left, self.centre, away, 100.0))
                    .expect("a plane through the centre cuts the plate")
            });
        rounded.volume() - cell.volume() + RADIUS.powi(3) * self.turn() / 3.0
    }
}

/// What a round of [`RADIUS`] at a convex corner of a section takes away,
/// drawn in the section's plane, anticlockwise: all that stands outside both
/// sides beyond the arc tangent to them, out past them. The section's outline
/// runs anticlockwise too, arriving at `corner` along `arriving` and leaving
/// it along `leaving`, both of unit length; the round stands back from the
/// corner along each by `r·tan(β/2)`, `β` the turn between them, written
/// `r(1 − cos β)/sin β` so that a square corner's comes out exact.
fn outside_the_round_at(corner: DVec2, arriving: DVec2, leaving: DVec2) -> Contour {
    let r = RADIUS;
    let far = r + 2.0;
    let (sin, cos) = (arriving.perp_dot(leaving), arriving.dot(leaving));
    let set_back = r * (1.0 - cos) / sin;
    let [out_of_arriving, out_of_leaving] =
        [arriving, leaving].map(|way| DVec2::new(way.y, -way.x));
    let on_arriving = corner - arriving * set_back;
    let on_leaving = corner + leaving * set_back;
    let corners = vec![
        on_arriving,
        on_arriving + out_of_arriving * far,
        corner + (out_of_arriving + out_of_leaving) * far,
        on_leaving + out_of_leaving * far,
        on_leaving,
    ];
    let mut runs = vec![Run::Straight; corners.len()];
    runs[4] = Run::Round {
        center: on_arriving - out_of_arriving * r,
        turn: -sin.atan2(cos),
    };
    Contour { corners, runs }
}

/// The prism the round of the upright at `corner` of the outline seen from
/// above takes away, the outline arriving there along `arriving` and leaving
/// along `leaving`, raised whole up past the floor and the top.
fn upright_tool_at(part: &Body, corner: DVec2, arriving: DVec2, leaving: DVec2) -> Body {
    part.tool_raised(
        &profile(outside_the_round_at(corner, arriving, leaving)),
        Frame {
            origin: DVec3::new(0.0, 0.0, -2.0),
            u: DVec3::X,
            v: DVec3::Y,
        },
        DVec3::Z * (HEIGHT + 4.0),
    )
    .expect("the tool raises")
}

/// The slab beyond the plane through `through` square to `away`, on the side
/// `away` points to: `size` each way across it, and `size` deep.
fn beyond(part: &Body, through: DVec3, away: DVec3, size: f64) -> Body {
    let away = away.normalize();
    let u = away.any_orthonormal_vector();
    part.tool_raised(
        &profile(Contour::rectangle(DVec2::splat(-size), DVec2::splat(size))),
        Frame {
            origin: through,
            u,
            v: away.cross(u),
        },
        away * size,
    )
    .expect("the slab raises")
}

/// Every point of `some` that stands at a point of `others`, each once.
fn shared_points(some: &[DVec3], others: &[DVec3]) -> Vec<DVec3> {
    let mut shared: Vec<DVec3> = Vec::new();
    for &point in some {
        if drawn_through(others, point) && !drawn_through(&shared, point) {
            shared.push(point);
        }
    }
    shared
}

/// Whether a point lies on the arc of `radius` about `centre` from the way
/// `from` points to the way `to` does, the shorter way round: on the circle,
/// in the plane the two ways span, and no further round from halfway between
/// them than half the turn.
fn on_the_arc(point: DVec3, centre: DVec3, radius: f64, [from, to]: [DVec3; 2]) -> bool {
    let off = point - centre;
    let square = from.cross(to).normalize();
    let halfway = (from + to).normalize();
    let half_turn = from.dot(to).acos() / 2.0;
    (off.length() - radius).abs() < PLACE
        && off.dot(square).abs() < PLACE
        && off.dot(halfway) >= radius * half_turn.cos() - PLACE
}

/// Holds that a face one of whose edges runs along an arc has its corners at
/// the points expected and along that arc: each point expected a corner, and
/// every other corner — the points the arc is drawn through — one `on_the_arc`
/// takes.
fn corners_are_along_an_arc(
    body: &Body,
    face: usize,
    expected: &[DVec3],
    on_the_arc: impl Fn(DVec3) -> bool,
    what: &str,
) {
    let plane = body
        .plane_of(face)
        .unwrap_or_else(|| panic!("{what}: the body offers no plane on face {face}"));
    let off: Vec<&DVec3> = plane
        .corners
        .iter()
        .filter(|&&corner| !drawn_through(expected, corner) && !on_the_arc(corner))
        .collect();
    let missing: Vec<&DVec3> = expected
        .iter()
        .filter(|&&point| !drawn_through(&plane.corners, point))
        .collect();
    assert!(
        off.is_empty() && missing.is_empty(),
        "{what}: face {face} has corners at {off:?}, neither one of {expected:?} nor on its \
         arc, and none at {missing:?}"
    );
}

/// How many vertices of the body stand where exactly the faces `faces` meet,
/// each given as every number it answers to.
fn vertices_among(body: &Body, faces: &[&[usize]]) -> usize {
    let sides = sides_answering(faces);
    body.vertex_names()
        .into_iter()
        .filter(|vertex| vertex.faces == sides)
        .count()
}

/// The ranks the faces laid on the list's edges `edges` answer to, named in
/// `order`, from `start`, ascending.
fn ranks_of(start: usize, order: &[usize], edges: &[usize]) -> Vec<usize> {
    let mut ranks: Vec<usize> = edges
        .iter()
        .map(|edge| {
            start
                + order
                    .iter()
                    .position(|named| named == edge)
                    .expect("every edge is named")
        })
        .collect();
    ranks.sort();
    ranks
}

/// The number #699 gives the patch closing each of `corners`, each given as
/// the three listed edges meeting there, the list's edges named in `order`
/// from `start`: past every edge's rank, one each, in the order of the ranks
/// the step gives each corner's edges, the lowest first.
fn patches(start: usize, order: &[usize], corners: &[[usize; 3]]) -> Vec<usize> {
    let ranks: Vec<Vec<usize>> = corners
        .iter()
        .map(|corner| ranks_of(start, order, corner))
        .collect();
    ranks
        .iter()
        .map(|own| start + order.len() + ranks.iter().filter(|other| *other < own).count())
        .collect()
}

/// Holds that the fillet at [`RADIUS`] on the tip's five edges, named in
/// `order` and laid as `filleted`, takes the value whole and closes the tip
/// with a piece of sphere, its faces numbered as #698 and #699 number them:
/// the body exact, closed, uncrossed and drawn, holding what the arithmetic
/// promises; the full round one face answering to both its edges' ranks, each
/// other round to its own, the piece to the patch after every edge's, the top
/// gone and the next step numbering past the patch; each round drawn on its
/// own cylinder over its own share, the upright's within its turn and under
/// the centre, the piece on its sphere in its cell, each met there from
/// outside; the piece meeting each point edge's round along its end section's
/// quarter circle and the upright's round along the level arc between its
/// feet; the full round meeting each point edge's round on its shoulder's
/// mitre; the rounds sharing no other point than the crown and the feet; one
/// vertex at each of those; the walls and the floor cut back to the rounds;
/// and every face meeting the faces it bounds by one edge each.
fn closes_the_tip_with_a_piece_of_sphere(
    tip: &Tip,
    order: &[usize],
    filleted: &Filleted,
    what: &str,
) {
    let r = RADIUS;
    let plate = &tip.plate;
    let part = &plate.part;
    let start = part.faces_end();
    let piece = start + order.len();
    let centre = tip.centre;
    let crown = tip.crown();
    let walls = plate.walls();
    let shares = tip.shares();
    let rounds: Vec<Round> = walls
        .iter()
        .zip(&shares)
        .map(|(wall, share)| wall.round_over(share))
        .collect();
    let upright = tip.upright_round();
    let turn = tip.turn();
    let [point_front, point_back] = tip.point_walls();
    let [out_front, out_back] = tip.out_of_the_point();
    let [front_foot, back_foot] = tip.feet();
    let left_end = plate.wall(4).number;

    taken_as_asked(filleted.asked, filleted.taken, r, what);
    let body = &filleted.body;
    let area = rounds.iter().map(Round::area).sum::<f64>() + upright.area() + r * r * turn;
    sound_drawn_within(body, tip.kept(), DRAWN * reach_of(part) * area, what);

    let full = ranks_of(start, order, &[0, 3]);
    let [on_the_front, on_the_back, standing] =
        [1, 2, AT_THE_TIP].map(|edge| ranks_of(start, order, &[edge])[0]);
    let [front, back, upright_face, patch] = [[on_the_front], [on_the_back], [standing], [piece]];
    assert!(
        !body.has_face(TOP),
        "{what}: the top is gone, the full round over it"
    );
    let mut kept_and_laid = numbers(part);
    kept_and_laid.remove(&TOP);
    kept_and_laid.extend(start..=piece);
    assert_eq!(
        numbers(body),
        kept_and_laid,
        "{what}: every face of the plate but its top, the full round answering to {full:?}, the \
         point edges' rounds to {on_the_front} and {on_the_back}, the upright's round to \
         {standing}, and the piece of sphere to {piece}"
    );
    assert_eq!(
        body.faces_end(),
        piece + 1,
        "{what}: the next step numbers its faces past the {} the list gave its edges and the \
         patch of the corner it closes",
        order.len()
    );
    one_curved_face_answers_to(body, &full, &format!("{what}: the full round"));
    for (number, which) in [
        (on_the_front, "the round of the point's front edge"),
        (on_the_back, "the round of the point's back edge"),
        (standing, "the upright's round"),
        (piece, "the piece of sphere"),
    ] {
        assert!(
            !body.is_flat(number) && body.plane_of(number).is_none(),
            "{what}: {which}, face {number}, is curved, and offers no plane to draw on"
        );
    }

    let drawn_of = |number: usize| -> Vec<DVec3> { body.triangles_of(number).flatten().collect() };
    let [
        full_drawn,
        front_drawn,
        back_drawn,
        standing_drawn,
        piece_drawn,
    ] = [full[0], on_the_front, on_the_back, standing, piece].map(drawn_of);
    let over_its_share = |edge: usize, point: DVec3| {
        rounds[edge].holds(point) && shares[edge].inside_by(point) >= -PLACE
    };
    let drawn_only_where =
        |drawn: &[DVec3], on_it: &dyn Fn(DVec3) -> bool, which: &str, where_it_lies: &str| {
            assert!(!drawn.is_empty(), "{what}: {which} is drawn");
            let off: Vec<&DVec3> = drawn.iter().filter(|&&point| !on_it(point)).collect();
            assert!(
                off.is_empty(),
                "{what}: {which} is drawn through {off:?}, off {where_it_lies}"
            );
        };
    drawn_only_where(
        &full_drawn,
        &|point| over_its_share(0, point) || over_its_share(3, point),
        "the full round",
        "its half cylinder over the front's and the back's shares",
    );
    drawn_only_where(
        &front_drawn,
        &|point| over_its_share(1, point),
        "the round of the point's front edge",
        "its quarter cylinder over its share",
    );
    drawn_only_where(
        &back_drawn,
        &|point| over_its_share(2, point),
        "the round of the point's back edge",
        "its quarter cylinder over its share",
    );
    drawn_only_where(
        &standing_drawn,
        &|point| upright.holds_within_its_turn(point),
        "the upright's round",
        "its cylinder about the vertical through the centre, within its turn and under the \
         centre",
    );
    drawn_only_where(
        &piece_drawn,
        &|point| (point.distance(centre) - r).abs() < PLACE && tip.in_the_cell(point),
        "the piece of sphere",
        "the sphere about the centre, in the cell on the tip's side of its three planes",
    );
    for (edge, number) in [
        (0, full[0]),
        (3, full[0]),
        (1, on_the_front),
        (2, on_the_back),
    ] {
        met_from_outside_where(
            body,
            number,
            &rounds[edge],
            |aim| shares[edge].inside_by(aim) > CLEAR_OF_THE_MITRE,
            &format!(
                "{what}: the round over the wall under {}, clear of its share's sides",
                walls[edge].called
            ),
        );
    }
    met_from_outside_where(
        body,
        standing,
        &upright,
        |aim| aim.z < centre.z - CLEAR_OF_THE_MITRE,
        &format!("{what}: the upright's round, under the piece of sphere"),
    );
    for way in [
        DVec3::Z + out_front + out_back,
        DVec3::Z * 2.0 + out_front + out_back,
        DVec3::Z + out_front * 2.0 + out_back,
        DVec3::Z + out_front + out_back * 2.0,
    ] {
        let facing = way.normalize();
        let from = centre + facing * (r + 10.0);
        let hit = body.ray_hit(from, -facing).unwrap_or_else(|| {
            panic!("{what}: a ray from {from} toward the piece of sphere's centre meets nothing")
        });
        assert_eq!(
            hit.face, piece,
            "{what}: a ray from {from} toward the piece of sphere's centre meets face {} before it",
            hit.face
        );
        assert!(
            hit.normal.distance(facing) < PLACE,
            "{what}: where a ray from {from} meets it, the piece of sphere faces {}, not {facing}, \
             away from its centre",
            hit.normal
        );
    }

    for (drawn, arc, ends, called) in [
        (
            &front_drawn,
            [out_front, DVec3::Z],
            [front_foot, crown],
            "the round of the point's front edge, along its end section",
        ),
        (
            &back_drawn,
            [out_back, DVec3::Z],
            [back_foot, crown],
            "the round of the point's back edge, along its end section",
        ),
        (
            &standing_drawn,
            [out_front, out_back],
            [front_foot, back_foot],
            "the upright's round, along its top",
        ),
    ] {
        let seam = shared_points(drawn, &piece_drawn);
        let off: Vec<&DVec3> = seam
            .iter()
            .filter(|&&point| !on_the_arc(point, centre, r, arc))
            .collect();
        assert!(
            off.is_empty(),
            "{what}: {called}, meets the piece of sphere at {off:?}, off the arc of {r} about \
             {centre} from {} to {}",
            ends[0],
            ends[1]
        );
        assert!(
            seam.len() > 2 && ends.iter().all(|&end| drawn_through(&seam, end)),
            "{what}: {called}, meets the piece of sphere along the arc drawn from {} to {} \
             through the points between: {seam:?}",
            ends[0],
            ends[1]
        );
    }
    for (drawn, shoulder, called) in [
        (&front_drawn, point_front.from, "the point's front edge"),
        (&back_drawn, point_back.to, "the point's back edge"),
    ] {
        let mitre = shared_points(&full_drawn, drawn);
        let across = (centre.truncate() - shoulder).perp().normalize();
        let off: Vec<&DVec3> = mitre
            .iter()
            .filter(|&&point| (point.truncate() - shoulder).dot(across).abs() >= PLACE)
            .collect();
        assert!(
            off.is_empty(),
            "{what}: the full round and the round of {called} meet at {off:?}, off the vertical \
             plane through the shoulder {shoulder} and the crown"
        );
        let foot = shoulder.extend(HEIGHT - r);
        assert!(
            mitre.len() > 2 && drawn_through(&mitre, foot) && drawn_through(&mitre, crown),
            "{what}: the full round and the round of {called} meet along their mitre, drawn from \
             {foot} to the crown, {crown}, through the points between: {mitre:?}"
        );
    }
    for (one, other, only, called) in [
        (
            &full_drawn,
            &piece_drawn,
            vec![crown],
            "the full round and the piece of sphere",
        ),
        (
            &front_drawn,
            &back_drawn,
            vec![crown],
            "the two point edges' rounds, no mitre left between them",
        ),
        (
            &front_drawn,
            &standing_drawn,
            vec![front_foot],
            "the round of the point's front edge and the upright's round",
        ),
        (
            &back_drawn,
            &standing_drawn,
            vec![back_foot],
            "the round of the point's back edge and the upright's round",
        ),
        (
            &full_drawn,
            &standing_drawn,
            Vec::new(),
            "the full round and the upright's round",
        ),
    ] {
        let shared = shared_points(one, other);
        assert!(
            same_points(&shared, &only),
            "{what}: {called} share no point but {only:?}: {shared:?}"
        );
    }
    for (faces, at) in [
        ([&full[..], &front, &back, &patch], crown),
        (
            [&[POINT_FRONT][..], &front, &upright_face, &patch],
            front_foot,
        ),
        ([&[POINT_BACK][..], &back, &upright_face, &patch], back_foot),
    ] {
        assert_eq!(
            vertices_among(body, &faces),
            1,
            "{what}: one vertex at {at}, where faces {faces:?} meet"
        );
    }

    let at = |point: DVec2, height: f64| point.extend(height);
    let low = HEIGHT - r;
    let [front_foot_on_the_floor, back_foot_on_the_floor] =
        [front_foot, back_foot].map(|foot| foot.truncate().extend(0.0));
    for (wall, corners, called) in [
        (
            FRONT,
            [
                at(DVec2::ZERO, 0.0),
                at(point_front.from, 0.0),
                at(point_front.from, low),
                at(DVec2::ZERO, low),
            ],
            "the front, up to the full round",
        ),
        (
            POINT_FRONT,
            [
                at(point_front.from, 0.0),
                front_foot_on_the_floor,
                front_foot,
                at(point_front.from, low),
            ],
            "the point's front wall, up to its edge's round and out to the upright's",
        ),
        (
            POINT_BACK,
            [
                back_foot_on_the_floor,
                at(point_back.to, 0.0),
                at(point_back.to, low),
                back_foot,
            ],
            "the point's back wall, up to its edge's round and out to the upright's",
        ),
        (
            BACK,
            [
                at(point_back.to, 0.0),
                at(DVec2::new(0.0, WIDTH), 0.0),
                at(DVec2::new(0.0, WIDTH), low),
                at(point_back.to, low),
            ],
            "the back, up to the full round",
        ),
    ] {
        corners_are(body, wall, &corners, &format!("{what}: {called}"));
    }
    corners_are_along_an_arc(
        body,
        FLOOR,
        &[
            at(DVec2::ZERO, 0.0),
            at(point_front.from, 0.0),
            front_foot_on_the_floor,
            back_foot_on_the_floor,
            at(point_back.to, 0.0),
            at(DVec2::new(0.0, WIDTH), 0.0),
        ],
        |corner| {
            on_the_arc(
                corner,
                centre.truncate().extend(0.0),
                r,
                [out_front, out_back],
            )
        },
        &format!(
            "{what}: the floor, its tip given up to the upright's round along the arc of {r} \
             about {}",
            centre.truncate()
        ),
    );

    for (face, met, called) in [
        (
            &full[..],
            vec![&[FRONT][..], &[BACK], &[left_end], &front, &back],
            "the full round meets the front and the back along its sides, the left end, and each \
             point edge's round along its shoulder's mitre, and the piece of sphere at the crown \
             only",
        ),
        (
            &front[..],
            vec![&[POINT_FRONT][..], &full, &patch],
            "the round of the point's front edge meets its wall, the full round along its \
             shoulder's mitre and the piece of sphere along its end section",
        ),
        (
            &back[..],
            vec![&[POINT_BACK][..], &full, &patch],
            "the round of the point's back edge meets its wall, the full round along its \
             shoulder's mitre and the piece of sphere along its end section",
        ),
        (
            &upright_face[..],
            vec![&[FLOOR][..], &[POINT_FRONT], &[POINT_BACK], &patch],
            "the upright's round meets the floor, the point's two walls and the piece of sphere \
             along its top",
        ),
        (
            &patch[..],
            vec![&front[..], &back, &upright_face],
            "the piece of sphere meets the three rounds, and nothing else",
        ),
        (
            &[FRONT][..],
            vec![&[FLOOR][..], &[left_end], &[POINT_FRONT], &full],
            "the front meets the floor, the left end, the point's front wall along the shoulder's \
             upright, left sharp, and the full round",
        ),
        (
            &[POINT_FRONT][..],
            vec![&[FLOOR][..], &[FRONT], &front, &upright_face],
            "the point's front wall meets the floor, the front, its edge's round and the \
             upright's round",
        ),
        (
            &[POINT_BACK][..],
            vec![&[FLOOR][..], &[BACK], &back, &upright_face],
            "the point's back wall meets the floor, the back, its edge's round and the upright's \
             round",
        ),
        (
            &[BACK][..],
            vec![&[FLOOR][..], &[left_end], &[POINT_BACK], &full],
            "the back meets the floor, the left end, the point's back wall along the shoulder's \
             upright, left sharp, and the full round",
        ),
        (
            &[FLOOR][..],
            vec![
                &[FRONT][..],
                &[POINT_FRONT],
                &upright_face,
                &[POINT_BACK],
                &[BACK],
                &[left_end],
            ],
            "the floor meets the five walls and the upright's round",
        ),
        (
            &[left_end][..],
            vec![&[FLOOR][..], &[FRONT], &[BACK], &full],
            "the left end meets the floor, the front, the back and the full round",
        ),
    ] {
        assert_eq!(
            sides_met_by(body, face),
            sides_answering(&met),
            "{what}: {called}, by one edge each"
        );
    }
}

/// Holds that the arithmetic of [`Tip::kept`] gives the volume the module's
/// documentation writes out for the tip.
fn the_tip_s_arithmetic_gives(tip: &Tip, volume: f64) {
    assert!(
        (tip.kept() - volume).abs() <= EXACT * volume,
        "{}, its tip closed: the arithmetic gives {}, where the documentation writes {volume}",
        tip.plate.called,
        tip.kept()
    );
}

/// Holds, for each of `tips` before any is laid, that its centre stands one
/// radius in from both of the point's walls and under the top, and that the
/// booleans give what the arithmetic does; then, for each, that the fillet at
/// [`RADIUS`] on its five edges, in each of the 120 orders they can be named
/// in, is laid, closing the tip with a piece of sphere as
/// [`closes_the_tip_with_a_piece_of_sphere`] holds it, each order laying the
/// body the listed order lays: the same matter, the same faces meeting by the
/// same edges, each laid face read by the edge it was laid on, and the plate's
/// flat faces at the same corners.
fn closes_the_tip_with_a_piece_of_sphere_in_every_order(tips: &[Tip]) {
    let r = RADIUS;
    for tip in tips {
        let called = &tip.plate.called;
        for wall in tip.point_walls() {
            let in_from_it = (wall.from - tip.centre.truncate()).dot(wall.outward().truncate());
            assert!(
                (in_from_it - r).abs() < PLACE && (tip.centre.z - (HEIGHT - r)).abs() < PLACE,
                "{called}: the centre {} stands one radius in from the wall under {} and under \
                 the top, where it stands {in_from_it} in",
                tip.centre,
                wall.called
            );
        }
        let promised = tip.kept();
        let by_booleans = tip.by_booleans();
        assert!(
            (by_booleans - promised).abs() <= EXACT * promised,
            "{called}: the prisms of the full round, of the point edges' rounds and of the \
             upright's round, cut from the plate by the booleans, the cell at the tip taken away \
             and the piece of sphere given back, leave {by_booleans}, where arithmetic promises \
             {promised}"
        );
    }
    for tip in tips {
        let start = tip.plate.part.faces_end();
        let listed_order: Vec<usize> = (0..=AT_THE_TIP).collect();
        let laid: Vec<(Vec<usize>, Result<Filleted, Declined>)> = every_order(listed_order.len())
            .into_iter()
            .map(|order| {
                let laid = tip.filleted(&order);
                (order, laid)
            })
            .collect();
        let declined: Vec<String> = laid
            .iter()
            .filter_map(|(order, laid)| {
                laid.as_ref()
                    .err()
                    .map(|declined| format!("{}: declined, {declined:?}", tip.called(order)))
            })
            .collect();
        assert!(
            declined.is_empty(),
            "{} closes the tip whichever edge the list names first; declined:\n{}",
            tip.called(&listed_order),
            declined.join("\n")
        );
        let reference = &laid
            .iter()
            .find(|(order, _)| *order == listed_order)
            .and_then(|(_, laid)| laid.as_ref().ok())
            .expect("the listed order is laid")
            .body;
        for (order, laid) in &laid {
            let what = tip.called(order);
            let filleted = laid.as_ref().expect("declines are held above");
            closes_the_tip_with_a_piece_of_sphere(tip, order, filleted, &what);
            let otherwise = met_otherwise(
                start,
                order,
                &filleted.body,
                &listed_order,
                reference,
                &[[1, 2, AT_THE_TIP]],
            );
            assert!(
                otherwise.is_empty(),
                "{what}: the body is the one the listed order lays, its faces meeting alike; not \
                 so:\n{}",
                otherwise.join("\n")
            );
            same_body_as(&tip.plate, &filleted.body, reference, &what);
        }
    }
}

#[test]
fn a_fillet_on_a_full_round_the_two_edges_of_its_pointed_end_and_the_upright_at_its_tip_closes_the_tip_with_a_piece_of_sphere_whatever_the_order()
 {
    let tip = Tip::at(33.0, DVec3::new(33.0 - 3.0 * SQRT_2, 3.0, 7.0));
    the_tip_s_arithmetic_gives(
        &tip,
        1224.0 + 36.0 * SQRT_2 + (75.0 - 6.0 * SQRT_2) * 9.0 * PI / 4.0,
    );
    closes_the_tip_with_a_piece_of_sphere_in_every_order(&[tip]);
}

#[test]
fn a_fillet_on_a_full_round_the_two_edges_of_a_sharper_or_a_blunter_point_and_the_upright_at_its_tip_closes_the_tip_with_a_piece_of_sphere_whatever_the_order()
 {
    let [root_ten, root_thirteen] = [10f64.sqrt(), 13f64.sqrt()];
    let sharper = Tip::at(39.0, DVec3::new(39.0 - 3.0 * root_ten, 3.0, 7.0));
    the_tip_s_arithmetic_gives(
        &sharper,
        1152.0 + 36.0 * root_ten + 81.0 * 3f64.atan() + (78.0 - 6.0 * root_ten) * 9.0 * PI / 4.0,
    );
    let blunter = Tip::at(32.0, DVec3::new(32.0 - root_thirteen, 3.0, 7.0));
    the_tip_s_arithmetic_gives(
        &blunter,
        1236.0
            + 12.0 * root_thirteen
            + 81.0 * (2.0f64 / 3.0).atan()
            + (64.0 - 2.0 * root_thirteen) * 9.0 * PI / 4.0,
    );
    closes_the_tip_with_a_piece_of_sphere_in_every_order(&[sharper, blunter]);
}

/// What closing a tip of `angle` with a piece of sphere, its upright named
/// with the two edges there, takes off the body #843 lays with those two
/// edges mitred, as the module's documentation derives it: under the rounds'
/// axes, the corner the upright's round takes outside its arc; over them, the
/// two edges' rounds over the kite, given back the ball's sector over it.
fn closing_takes(angle: f64) -> f64 {
    let r = RADIUS;
    let set_back = r / (angle / 2.0).tan();
    let turn = PI - angle;
    (HEIGHT - r) * r * (set_back - r * turn / 2.0) + 2.0 * set_back * r * r / 3.0
        - r.powi(3) * turn / 3.0
}

/// A tip of a plate's outline — or a shoulder, #911's — whose upright is
/// named with its two walls' edges along the face the full round lies along:
/// the corner of the outline; the three edges meeting there, as indices into
/// the list — the wall's arriving there, the wall's leaving it, and the
/// upright; and the centre of the piece of sphere that closes it, one radius
/// from both walls and from that face.
struct ClosedTip {
    corner: usize,
    edges: [usize; 3],
    centre: DVec3,
}

/// A plate #843 raises, filleted at [`RADIUS`] on one of the lists the third
/// slice of #837 or #911 lets in: the plate, whose edges [`Plate::pointed`] or
/// [`Plate::raised`] lists along the top; the face the full round lies along
/// here, the top or the floor, and the way out of the plate across it; the
/// list, each edge as the two faces it lies between with what it is called,
/// the plate's edges along that face then the uprights at its closed tips;
/// and those tips.
struct Closing {
    plate: Plate,
    level: usize,
    out: DVec3,
    listed: Vec<([usize; 2], String)>,
    tips: Vec<ClosedTip>,
}

impl Closing {
    /// `plate` filleted along `level` on the edges there its own list names,
    /// each called as `called` gives it, then on the upright at each corner of
    /// `tips`, closed about the centre given with it.
    fn of(plate: Plate, level: usize, called: &[&str], tips: &[(usize, DVec3)]) -> Closing {
        let count = plate.edges.len();
        let corners = plate.outline.len();
        let mut listed: Vec<([usize; 2], String)> = plate
            .edges
            .iter()
            .zip(called)
            .map(|(&(run, _), called)| ([level, 2 + run], called.to_string()))
            .collect();
        let tips: Vec<ClosedTip> = tips
            .iter()
            .enumerate()
            .map(|(index, &(corner, centre))| {
                let [arriving, leaving] = [(corner + corners - 1) % corners, corner];
                listed.push((
                    [2 + arriving, 2 + leaving],
                    format!("the upright at {}", plate.corner(corner)),
                ));
                let [arriving, leaving] = [arriving, leaving]
                    .map(|run| plate.edge_of(run).expect("both walls' edges are named"));
                ClosedTip {
                    corner,
                    edges: [arriving, leaving, count + index],
                    centre,
                }
            })
            .collect();
        Closing {
            out: if level == TOP { DVec3::Z } else { -DVec3::Z },
            plate,
            level,
            listed,
            tips,
        }
    }

    /// The face across the plate from the one the full round lies along.
    fn opposite(&self) -> usize {
        if self.level == TOP { FLOOR } else { TOP }
    }

    /// The walls arriving at `tip` and leaving it, the way the outline runs.
    fn walls_at(&self, tip: &ClosedTip) -> [Wall; 2] {
        let corners = self.plate.outline.len();
        [(tip.corner + corners - 1) % corners, tip.corner].map(|run| self.plate.wall(run))
    }

    /// The turn of the upright's round at `tip`: a half turn less the tip's
    /// angle.
    fn turn(&self, tip: &ClosedTip) -> f64 {
        PI - self.plate.angle_at(tip.corner)
    }

    /// Every closed tip as the three edges meeting there, as [`patches`]
    /// reads them.
    fn corners(&self) -> Vec<[usize; 3]> {
        self.tips.iter().map(|tip| tip.edges).collect()
    }

    /// Whether a point stands in the cell the piece of sphere at `tip` fills:
    /// on the tip's side of the planes through its centre square to the two
    /// walls there, and out past the plane through it along the face the full
    /// round lies along.
    fn in_the_cell(&self, tip: &ClosedTip, point: DVec3) -> bool {
        let off = point - tip.centre;
        let [arriving, leaving] = self.walls_at(tip).map(|wall| wall.along());
        off.dot(arriving) >= -PLACE && off.dot(leaving) <= PLACE && off.dot(self.out) >= -PLACE
    }

    /// What the plate keeps, as the module's documentation derives it: the
    /// body #843 lays with every tip mitred, the same along the floor as along
    /// the top by the mirror that takes the plate onto itself, less what
    /// closing each tip takes.
    fn kept(&self) -> f64 {
        self.plate.rounded()
            - (self.tips.iter())
                .map(|tip| closing_takes(self.plate.angle_at(tip.corner)))
                .sum::<f64>()
    }

    /// What the plate keeps along the top, computed apart from the step: the
    /// full round's prism, then each other round's, raised whole along its
    /// wall's line and kept on its own side of each mitre it shares with
    /// another such round at a tip left open, then each closed tip's
    /// upright's, raised whole up the plate, cut away by the booleans; then,
    /// of what is left, each closed tip's cell taken away and the ball's sector
    /// over it given back, as #699 computes a corner's piece of sphere.
    fn by_booleans(&self) -> f64 {
        let plate = &self.plate;
        let walls = plate.walls();
        let faces = plate.faces();
        let full = &faces[0];
        let closed = |mitre: &Mitre| {
            (self.tips.iter()).any(|tip| plate.corner(tip.corner).distance(mitre.corner) < PLACE)
        };
        let mitres = plate.mitres();
        let rounded = plate
            .part
            .difference(&full_round_tool(plate))
            .expect("the full round's prism cuts the plate");
        let rounded =
            (0..walls.len())
                .filter(|edge| !full.contains(edge))
                .fold(rounded, |cut, edge| {
                    let prism = mitres
                        .iter()
                        .filter(|mitre| {
                            mitre.edges.contains(&edge)
                                && mitre.edges.iter().all(|one| !full.contains(one))
                                && !closed(mitre)
                        })
                        .fold(walls[edge].tool(&cut), |prism, mitre| {
                            let (normal, offset) = mitre.kept_side_of(&walls[edge]);
                            prism.behind(normal, offset)
                        });
                    cut.difference(&prism)
                        .expect("a round's prism cuts the plate")
                });
        let rounded = self.tips.iter().fold(rounded, |cut, tip| {
            let [arriving, leaving] = self.walls_at(tip);
            cut.difference(&upright_tool_at(
                &cut,
                arriving.to,
                arriving.along().truncate(),
                leaving.along().truncate(),
            ))
            .expect("an upright's round's prism cuts the plate")
        });
        let cells: f64 = (self.tips.iter())
            .map(|tip| {
                let [arriving, leaving] = self.walls_at(tip);
                [-arriving.along(), leaving.along(), -self.out]
                    .into_iter()
                    .fold(rounded.clone(), |left, away| {
                        left.difference(&beyond(&left, tip.centre, away, 100.0))
                            .expect("a plane through a tip's centre cuts the plate")
                    })
                    .volume()
            })
            .sum();
        let sectors: f64 = (self.tips.iter())
            .map(|tip| RADIUS.powi(3) * self.turn(tip) / 3.0)
            .sum();
        rounded.volume() - cells + sectors
    }

    /// How much of the body is curved, for the drawing's tolerance: the
    /// rounds #843 lays along the face, and at each closed tip the upright's
    /// round, its turn times the radius times `H − r`, and the piece of sphere,
    /// its turn times the radius squared.
    fn area(&self) -> f64 {
        let r = RADIUS;
        let rounds: f64 = (self.plate.walls().iter())
            .zip(&self.plate.shares())
            .map(|(wall, share)| wall.round_over(share).area())
            .sum();
        let tips: f64 = (self.tips.iter())
            .map(|tip| self.turn(tip) * r * (HEIGHT - r) + self.turn(tip) * r * r)
            .sum();
        rounds + tips
    }

    /// The names of the list's edges, in `order`.
    fn names(&self, order: &[usize]) -> Vec<EdgeName> {
        order
            .iter()
            .map(|&edge| {
                let [one, other] = self.listed[edge].0;
                edge_between(&self.plate.part, one, other)
            })
            .collect()
    }

    /// The fillet at [`RADIUS`] on the list's edges, named in `order`.
    fn filleted(&self, order: &[usize]) -> Result<Filleted, Declined> {
        self.plate.part.fillet_edges(&self.names(order), RADIUS)
    }

    /// The chamfer at [`RADIUS`] on the list's edges, named in `order`.
    fn chamfered(&self, order: &[usize]) -> Result<Chamfered, Declined> {
        self.plate.part.chamfer_edges(&self.names(order), RADIUS)
    }

    /// What the fillet on the edges named in `order` is called.
    fn called(&self, order: &[usize]) -> String {
        self.called_as("fillet", order)
    }

    /// What the `cut` — a fillet or a chamfer — on the edges named in `order`
    /// is called.
    fn called_as(&self, cut: &str, order: &[usize]) -> String {
        let called: Vec<&str> = order
            .iter()
            .map(|&edge| self.listed[edge].1.as_str())
            .collect();
        format!(
            "the {cut} at {RADIUS} on {}, on {}",
            called.join(", then "),
            self.plate.called
        )
    }
}

/// Holds that the fillet at [`RADIUS`] on the closing's list, named in
/// `order` and laid as `filleted`, takes the value whole and closes each of
/// its tips with a piece of sphere: the body exact, closed, uncrossed and
/// drawn, holding what the arithmetic promises; the face the full round lies
/// along gone, every rank and every tip's patch, as #699 numbers them,
/// answering to a face, the full round to both its edges' ranks; and at each
/// closed tip, the piece of sphere curved, drawn on its sphere in its cell
/// only and met there from outside, meeting the tip's three rounds and
/// nothing else, the upright's round meeting the face across the plate, its
/// two walls and the piece, and one vertex at the crown, where the full
/// round, the two rounds of the tip's walls and the piece meet.
fn closes_each_tip(closing: &Closing, order: &[usize], filleted: &Filleted, what: &str) {
    let r = RADIUS;
    let plate = &closing.plate;
    let part = &plate.part;
    let start = part.faces_end();
    let laid = order.len() + closing.tips.len();
    let pieces = patches(start, order, &closing.corners());

    taken_as_asked(filleted.asked, filleted.taken, r, what);
    let body = &filleted.body;
    sound_drawn_within(
        body,
        closing.kept(),
        DRAWN * reach_of(part) * closing.area(),
        what,
    );

    assert!(
        !body.has_face(closing.level),
        "{what}: face {} is gone, the full round over it",
        closing.level
    );
    let mut kept_and_laid = numbers(part);
    kept_and_laid.remove(&closing.level);
    kept_and_laid.extend(start..start + laid);
    assert_eq!(
        numbers(body),
        kept_and_laid,
        "{what}: every face of the plate but the one the full round lies along, one for each \
         edge's rank, and the tips' patches {pieces:?}"
    );
    assert_eq!(
        body.faces_end(),
        start + laid,
        "{what}: the next step numbers its faces past the edges' ranks and the tips' patches"
    );
    let full = ranks_of(
        start,
        order,
        &plate.full_round.map(|run| {
            plate
                .edge_of(run)
                .expect("the full round's edges are named")
        }),
    );
    one_curved_face_answers_to(body, &full, &format!("{what}: the full round"));

    for (tip, &piece) in closing.tips.iter().zip(&pieces) {
        let at = plate.corner(tip.corner);
        let [arriving, leaving, upright] = tip.edges.map(|edge| ranks_of(start, order, &[edge])[0]);
        let [arriving_wall, leaving_wall] = closing.walls_at(tip);
        for (number, which) in [
            (arriving, "the round of the wall arriving there"),
            (leaving, "the round of the wall leaving it"),
            (upright, "the upright's round"),
            (piece, "the piece of sphere"),
        ] {
            assert!(
                !body.is_flat(number) && body.plane_of(number).is_none(),
                "{what}: at the tip {at}, {which}, face {number}, is curved, and offers no plane \
                 to draw on"
            );
        }
        let drawn: Vec<DVec3> = body.triangles_of(piece).flatten().collect();
        let off: Vec<&DVec3> = drawn
            .iter()
            .filter(|&&point| {
                (point.distance(tip.centre) - r).abs() >= PLACE || !closing.in_the_cell(tip, point)
            })
            .collect();
        assert!(
            !drawn.is_empty() && off.is_empty(),
            "{what}: the piece of sphere at the tip {at}, face {piece}, is drawn, and only on the \
             sphere of {r} about {} in the cell on the tip's side of its three planes; drawn \
             through {off:?}",
            tip.centre
        );
        let [out_of_arriving, out_of_leaving] = [arriving_wall.outward(), leaving_wall.outward()];
        for way in [
            closing.out + out_of_arriving + out_of_leaving,
            closing.out * 2.0 + out_of_arriving + out_of_leaving,
            closing.out + out_of_arriving * 2.0 + out_of_leaving,
            closing.out + out_of_arriving + out_of_leaving * 2.0,
        ] {
            let facing = way.normalize();
            let from = tip.centre + facing * (r + 10.0);
            let hit = body.ray_hit(from, -facing).unwrap_or_else(|| {
                panic!("{what}: a ray from {from} toward the centre at the tip {at} meets nothing")
            });
            assert!(
                hit.face == piece && hit.normal.distance(facing) < PLACE,
                "{what}: a ray from {from} toward the centre at the tip {at} meets face {}, facing \
                 {}, where it meets the piece of sphere, face {piece}, facing {facing}",
                hit.face,
                hit.normal
            );
        }
        assert_eq!(
            sides_met_by(body, &[piece]),
            sides_answering(&[&[arriving], &[leaving], &[upright]]),
            "{what}: the piece of sphere at the tip {at} meets the three rounds there, by one edge \
             each, and nothing else"
        );
        assert_eq!(
            sides_met_by(body, &[upright]),
            sides_answering(&[
                &[closing.opposite()],
                &[arriving_wall.number],
                &[leaving_wall.number],
                &[piece]
            ]),
            "{what}: the upright's round at the tip {at} meets the face across the plate, its two \
             walls and the piece of sphere, by one edge each"
        );
        assert_eq!(
            vertices_among(body, &[&full, &[arriving], &[leaving], &[piece]]),
            1,
            "{what}: one vertex at the crown over the tip {at}, where the full round, the rounds \
             of its two walls and the piece of sphere meet"
        );
    }
}

/// Holds that the closing's tips are closed in each of `orders`, as
/// [`closes_each_corner_in_each_order`] holds it, each order laid as
/// [`closes_each_tip`] holds it.
fn closes_each_tip_in_each_order(closing: &Closing, volume: f64, orders: &[Vec<usize>]) {
    closes_each_corner_in_each_order(closing, volume, orders, closes_each_tip);
}

/// Holds that the closing's centres stand one radius in from both walls at
/// their corners and from the face the full round lies along, that the
/// arithmetic gives `volume`, and along the top that the booleans give it
/// too; then that the fillet at [`RADIUS`] on its list, in each of `orders`,
/// is laid, closing each of its corners as `closes` holds it, each order
/// laying the body the first lays: the same matter, the same faces meeting by
/// the same edges, each laid face read by the edge it was laid on and each
/// patch by the corner it closes, and the plate's flat faces at the same
/// corners.
fn closes_each_corner_in_each_order(
    closing: &Closing,
    volume: f64,
    orders: &[Vec<usize>],
    closes: fn(&Closing, &[usize], &Filleted, &str),
) {
    let r = RADIUS;
    let called = &closing.plate.called;
    let level = if closing.level == TOP { HEIGHT } else { 0.0 };
    for tip in &closing.tips {
        for wall in closing.walls_at(tip) {
            let in_from_it = (wall.from - tip.centre.truncate()).dot(wall.outward().truncate());
            assert!(
                (in_from_it - r).abs() < PLACE && ((level - tip.centre.z).abs() - r).abs() < PLACE,
                "{called}: the centre {} stands one radius in from the wall under {} and from \
                 face {}, where it stands {in_from_it} in",
                tip.centre,
                wall.called,
                closing.level
            );
        }
    }
    let promised = closing.kept();
    assert!(
        (promised - volume).abs() <= EXACT * volume,
        "{called}, its corners closed: the arithmetic gives {promised}, where the documentation \
         writes {volume}"
    );
    if closing.level == TOP {
        let by_booleans = closing.by_booleans();
        assert!(
            (by_booleans - promised).abs() <= EXACT * promised,
            "{called}: the rounds' prisms cut from the plate by the booleans, each closed \
             corner's cell taken away and its piece of sphere given back, leave {by_booleans}, \
             where arithmetic promises {promised}"
        );
    }

    let start = closing.plate.part.faces_end();
    let corners = closing.corners();
    let laid: Vec<(&Vec<usize>, Result<Filleted, Declined>)> = orders
        .iter()
        .map(|order| (order, closing.filleted(order)))
        .collect();
    let declined: Vec<String> = laid
        .iter()
        .filter_map(|(order, laid)| {
            laid.as_ref()
                .err()
                .map(|declined| format!("{}: declined, {declined:?}", closing.called(order)))
        })
        .collect();
    assert!(
        declined.is_empty(),
        "the fillet at {RADIUS} on {called} closes each corner it names the upright at, whichever \
         edge the list names first; declined:\n{}",
        declined.join("\n")
    );
    let (reference_order, reference) = (laid.first())
        .and_then(|(order, laid)| laid.as_ref().ok().map(|laid| (*order, &laid.body)))
        .expect("some order is laid");
    for (order, laid) in &laid {
        let what = closing.called(order);
        let filleted = laid.as_ref().expect("declines are held above");
        closes(closing, order, filleted, &what);
        let otherwise = met_otherwise(
            start,
            order,
            &filleted.body,
            reference_order,
            reference,
            &corners,
        );
        assert!(
            otherwise.is_empty(),
            "{what}: the body is the one the first order lays, its faces meeting alike; not so:\n{}",
            otherwise.join("\n")
        );
        same_body_as(&closing.plate, &filleted.body, reference, &what);
    }
}

/// Orders of a list whose edges fall into `blocks`, each block's edges named
/// together: the blocks in each turn of their listed order, each block's
/// edges as listed, and in each turn of its reverse, each block's edges
/// reversed — each block named first twice, once each way round, each block
/// named after either of its neighbours, and each block's first and last
/// edges named first of it in half the orders each.
fn blocks_turned(blocks: &[&[usize]]) -> Vec<Vec<usize>> {
    let count = blocks.len();
    (0..count)
        .flat_map(|turn| {
            let forward: Vec<usize> = (0..count)
                .flat_map(|at| blocks[(turn + at) % count].to_vec())
                .collect();
            let backward: Vec<usize> = (0..count)
                .flat_map(|at| blocks[(turn + count - at) % count].iter().rev().copied())
                .collect();
            [forward, backward]
        })
        .collect()
}

/// Every order of a list's first four edges, the fifth named at each place
/// round the five in turn: in the `n`-th order of the four, at place `n`
/// modulo five.
fn the_fifth_at_each_place_in_turn() -> Vec<Vec<usize>> {
    every_order(4)
        .into_iter()
        .enumerate()
        .map(|(turn, mut order)| {
            order.insert(turn % 5, 4);
            order
        })
        .collect()
}

/// The tip (33, 3) of [`Plate::pointed`], its upright named, along the floor:
/// the top's mirror, the full round along the floor's front and back edges,
/// the point's floor edges and the upright there, the tip closed by the piece
/// of sphere about (33 − 3√2, 3, 3); with the volume the module's
/// documentation writes for it, the top's.
fn the_tip_along_the_floor() -> (Closing, f64) {
    let centre = DVec3::new(33.0 - 3.0 * SQRT_2, 3.0, 3.0);
    let closing = Closing::of(
        Plate::pointed(33.0, centre - DVec3::Z * RADIUS),
        FLOOR,
        &[
            "the floor's front edge",
            "the floor's edge under the point's front wall",
            "the floor's edge under the point's back wall",
            "the floor's back edge",
        ],
        &[(2, centre)],
    );
    let volume = 1224.0 + 36.0 * SQRT_2 + (75.0 - 6.0 * SQRT_2) * 9.0 * PI / 4.0;
    (closing, volume)
}

/// The plate pointed at both ends, its six top edges and the uprights at
/// `tips`, each corner of its outline given with the centre of its piece of
/// sphere.
fn pointed_at_both_ends_closing(tips: &[(usize, DVec3)]) -> Closing {
    let plate = plate_pointed_at_both_ends();
    let called: Vec<String> = plate
        .edges
        .iter()
        .map(|(_, called)| called.clone())
        .collect();
    let called: Vec<&str> = called.iter().map(String::as_str).collect();
    Closing::of(plate, TOP, &called, tips)
}

/// The right tip of the plate pointed at both ends, (33, 3), and its centre.
fn right_tip() -> (usize, DVec3) {
    (3, DVec3::new(33.0 - 3.0 * SQRT_2, 3.0, 7.0))
}

/// The left tip of the plate pointed at both ends, (0, 3), and its centre.
fn left_tip() -> (usize, DVec3) {
    (0, DVec3::new(3.0 * SQRT_2, 3.0, 7.0))
}

/// The plate pointed at both ends with both tips' uprights named, both tips
/// closed; with the volume the module's documentation writes for it.
fn both_tips_closed() -> (Closing, f64) {
    let volume = 1062.0 + 72.0 * SQRT_2 + (84.0 - 12.0 * SQRT_2) * 9.0 * PI / 4.0;
    (
        pointed_at_both_ends_closing(&[right_tip(), left_tip()]),
        volume,
    )
}

/// The plate pointed at both ends with the right tip's upright named, that
/// tip closed and the left one mitred; with the volume the module's
/// documentation writes for it.
fn the_right_tip_closed() -> (Closing, f64) {
    let volume = 1143.0 + 72.0 * SQRT_2 + (75.0 - 12.0 * SQRT_2) * 9.0 * PI / 4.0;
    (pointed_at_both_ends_closing(&[right_tip()]), volume)
}

/// The plate pointed at (33, 3) and square at its left end, its five top
/// edges and the upright at its tip, the tip closed; with the volume the
/// module's documentation writes for it.
fn the_square_ended_plate_s_tip_closed() -> (Closing, f64) {
    let plate = plate_pointed_at_one_end_and_square_at_the_other();
    let called: Vec<String> = plate
        .edges
        .iter()
        .map(|(_, called)| called.clone())
        .collect();
    let called: Vec<&str> = called.iter().map(String::as_str).collect();
    let closing = Closing::of(
        plate,
        TOP,
        &called,
        &[(2, DVec3::new(33.0 - 3.0 * SQRT_2, 3.0, 7.0))],
    );
    let volume = 1260.0 + 36.0 * SQRT_2 + (69.0 - 6.0 * SQRT_2) * 9.0 * PI / 4.0;
    (closing, volume)
}

/// The blocks of the plate pointed at both ends with both tips closed: the
/// front, the right tip's three, the back, the left tip's three.
const BOTH_TIPS_BLOCKS: [&[usize]; 4] = [&[0], &[1, 2, 6], &[3], &[4, 5, 7]];

/// The blocks of the plate pointed at both ends with its right tip closed:
/// the front, the right tip's three, the back, the left point's two.
const RIGHT_TIP_BLOCKS: [&[usize]; 4] = [&[0], &[1, 2, 6], &[3], &[4, 5]];

/// The blocks of the plate square at its far end with its tip closed: the
/// front, the tip's three, the back, the left end's edge.
const SQUARE_ENDED_BLOCKS: [&[usize]; 4] = [&[0], &[1, 2, 5], &[3], &[4]];

#[test]
fn a_fillet_on_a_full_round_along_the_floor_the_two_edges_of_its_pointed_end_and_the_upright_at_its_tip_closes_the_tip_with_a_piece_of_sphere_whatever_the_order()
 {
    let (closing, volume) = the_tip_along_the_floor();
    closes_each_tip_in_each_order(&closing, volume, &the_fifth_at_each_place_in_turn());
}

#[test]
fn a_fillet_on_a_full_round_pointed_at_both_ends_and_the_upright_at_each_tip_closes_each_tip_with_a_piece_of_sphere_whichever_block_is_named_first()
 {
    let (closing, volume) = both_tips_closed();
    closes_each_tip_in_each_order(&closing, volume, &blocks_turned(&BOTH_TIPS_BLOCKS));
}

#[test]
fn a_fillet_on_a_full_round_pointed_at_both_ends_and_the_upright_at_one_tip_closes_that_tip_with_a_piece_of_sphere_and_mitres_the_other_whichever_block_is_named_first()
 {
    let (closing, volume) = the_right_tip_closed();
    closes_each_tip_in_each_order(&closing, volume, &blocks_turned(&RIGHT_TIP_BLOCKS));
}

#[test]
fn a_fillet_on_a_full_round_pointed_at_one_end_square_at_the_other_its_edge_there_and_the_upright_at_the_tip_closes_the_tip_with_a_piece_of_sphere_whichever_block_is_named_first()
 {
    let (closing, volume) = the_square_ended_plate_s_tip_closed();
    closes_each_tip_in_each_order(&closing, volume, &blocks_turned(&SQUARE_ENDED_BLOCKS));
}

/// The corners of [`Plate::pointed`]'s outline where the front and the back
/// meet the point's walls, its shoulders: (30, 0) and (30, 6).
const FRONT_SHOULDER: usize = 1;
const BACK_SHOULDER: usize = 3;

/// The shoulders a list closes: the front alone, the back alone, and both.
const SHOULDERS: [&[usize]; 3] = [
    &[FRONT_SHOULDER],
    &[BACK_SHOULDER],
    &[FRONT_SHOULDER, BACK_SHOULDER],
];

/// #843's pointed plate, its tip at `x` on the middle line, filleted at
/// [`RADIUS`] on its four top edges, then on the upright at each of its
/// `corners` — a shoulder or the tip —, each closed by the piece of sphere
/// about `centre`: one radius from the top and from both walls there — on a
/// plate two radii wide, from all four walls named along the top, under the
/// crown #843's mitres meet at.
fn pointed_and_closed_at(x: f64, centre: DVec3, corners: &[usize]) -> Closing {
    let plate = Plate::pointed(x, centre + DVec3::Z * RADIUS);
    let called: Vec<String> = plate
        .edges
        .iter()
        .map(|(_, called)| called.clone())
        .collect();
    let called: Vec<&str> = called.iter().map(String::as_str).collect();
    let closed: Vec<(usize, DVec3)> = corners.iter().map(|&corner| (corner, centre)).collect();
    Closing::of(plate, TOP, &called, &closed)
}

/// #843's point, its tip at (33, 3), its `shoulders` closed about
/// (33 − 3√2, 3, 7); with the volume the module's documentation writes for
/// one shoulder closed, or for both.
fn the_point_s_shoulders_closed(shoulders: &[usize]) -> (Closing, f64) {
    let volumes = [
        1386.0 - 45.0 * SQRT_2 + (141.0 - 12.0 * SQRT_2) * 9.0 * PI / 8.0,
        1467.0 - 126.0 * SQRT_2 + (75.0 - 6.0 * SQRT_2) * 9.0 * PI / 4.0,
    ];
    let centre = DVec3::new(33.0 - 3.0 * SQRT_2, 3.0, 7.0);
    (
        pointed_and_closed_at(33.0, centre, shoulders),
        volumes[shoulders.len() - 1],
    )
}

/// The sharper point, its tip at (39, 3), its `shoulders` closed about
/// (39 − 3√10, 3, 7), each turning by `atan(1/3)`; with the volume the
/// module's documentation writes for one shoulder closed, or for both.
fn the_sharper_point_s_shoulders_closed(shoulders: &[usize]) -> (Closing, f64) {
    let root_ten = 10f64.sqrt();
    let turn = (1.0f64 / 3.0).atan();
    let along_the_axes = (78.0 - 6.0 * root_ten) * 9.0 * PI / 4.0;
    let volumes = [
        1638.0 - 45.0 * root_ten + 81.0 / 2.0 * turn + along_the_axes,
        1881.0 - 126.0 * root_ten + 81.0 * turn + along_the_axes,
    ];
    let centre = DVec3::new(39.0 - 3.0 * root_ten, 3.0, 7.0);
    (
        pointed_and_closed_at(39.0, centre, shoulders),
        volumes[shoulders.len() - 1],
    )
}

/// The blunter point, its tip at (32, 3), its `shoulders` closed about
/// (32 − √13, 3, 7), each turning by `atan(3/2)`; with the volume the
/// module's documentation writes for one shoulder closed, or for both.
fn the_blunter_point_s_shoulders_closed(shoulders: &[usize]) -> (Closing, f64) {
    let root_thirteen = 13f64.sqrt();
    let turn = 1.5f64.atan();
    let along_the_axes = (64.0 - 2.0 * root_thirteen) * 9.0 * PI / 4.0;
    let volumes = [
        1344.0 - 15.0 * root_thirteen + 81.0 / 2.0 * turn + along_the_axes,
        1398.0 - 42.0 * root_thirteen + 81.0 * turn + along_the_axes,
    ];
    let centre = DVec3::new(32.0 - root_thirteen, 3.0, 7.0);
    (
        pointed_and_closed_at(32.0, centre, shoulders),
        volumes[shoulders.len() - 1],
    )
}

/// A closed shoulder of #843's pointed plate, read off its closing: the
/// closing's corner there; the wall the full round lies along there, the
/// front or the back, and the point's wall there; and the list's edge along
/// the point's wall.
struct Shoulder<'a> {
    corner: &'a ClosedTip,
    full_wall: Wall,
    point_wall: Wall,
    point_edge: usize,
}

impl Shoulder<'_> {
    /// Each corner the closing closes, read as a shoulder, as
    /// [`Shoulder::at`] reads it.
    fn of(closing: &Closing) -> Vec<Shoulder<'_>> {
        (closing.tips.iter())
            .map(|corner| Shoulder::at(closing, corner))
            .collect()
    }

    /// The closing's `corner`, read as a shoulder: at the front one the front
    /// arrives and the point's front wall leaves it, at the back one the
    /// point's back wall arrives and the back leaves it.
    fn at<'a>(closing: &'a Closing, corner: &'a ClosedTip) -> Shoulder<'a> {
        let plate = &closing.plate;
        let full = plate.full_round.map(|run| {
            plate
                .edge_of(run)
                .expect("the full round's edges are named")
        });
        let [arriving, leaving, _] = corner.edges;
        let [arriving_wall, leaving_wall] = closing.walls_at(corner);
        if full.contains(&arriving) {
            Shoulder {
                corner,
                full_wall: arriving_wall,
                point_wall: leaving_wall,
                point_edge: leaving,
            }
        } else {
            Shoulder {
                corner,
                full_wall: leaving_wall,
                point_wall: arriving_wall,
                point_edge: arriving,
            }
        }
    }

    /// Where the upright's round leaves the full round's wall and the point's,
    /// at the centre's height: one radius out from the centre, square to each.
    fn feet(&self) -> [DVec3; 2] {
        [&self.full_wall, &self.point_wall].map(|wall| self.corner.centre + wall.outward() * RADIUS)
    }

    /// The upright's round: a cylinder of [`RADIUS`] about the vertical
    /// through the centre, from the floor up to the centre's height, turning
    /// from facing out of the wall arriving at the shoulder to facing out of
    /// the wall leaving it.
    fn upright_round(&self, closing: &Closing) -> Round {
        Round {
            start: self.corner.centre.truncate().extend(0.0),
            along: DVec3::Z,
            length: self.corner.centre.z,
            radius: RADIUS,
            facing: closing.walls_at(self.corner).map(|wall| wall.outward()),
        }
    }
}

/// The share of the top the round of the list's edge `edge` is laid over, the
/// closing's corners closed: #843's share, but at an end of its wall where a
/// corner is closed — a shoulder or the tip —, closed square to the wall at
/// the foot there, its corner over the centre.
fn share_short_of_the_closed_corners(closing: &Closing, edge: usize) -> Share {
    let plate = &closing.plate;
    let run = plate.edges[edge].0;
    let wall = plate.wall(run);
    let closed_at = |end: DVec2, closing_there: DVec2| -> (DVec2, DVec2) {
        (closing.tips.iter())
            .find(|corner| plate.corner(corner.corner).distance(end) < PLACE)
            .map_or((end, closing_there), |corner| {
                let centre = corner.centre.truncate();
                (centre + wall.outward().truncate() * RADIUS, centre)
            })
    };
    let (from, at_the_start) = closed_at(wall.from, plate.closing(run, false));
    let (to, at_the_end) = closed_at(wall.to, plate.closing(run, true));
    let mut corners = vec![from, to, at_the_end];
    if at_the_start.distance(at_the_end) > PLACE {
        corners.push(at_the_start);
    }
    Share { corners }
}

/// Holds that the fillet at [`RADIUS`] on the closing's list — #843's four
/// top edges, then the upright at each closed shoulder —, named in `order`
/// and laid as `filleted`, takes the value whole and closes each of its
/// shoulders with a piece of sphere, its faces numbered as #698 and #699
/// number them: the body exact, closed, uncrossed and drawn, holding what the
/// arithmetic promises; the top gone, the full round one face answering to
/// both its edges' ranks, each other round to its own and each shoulder's
/// piece to its patch, the next step numbering past the patches; each round
/// of the top drawn on its own cylinder over its own share and met there from
/// outside, the point's two rounds meeting on the middle line from the tip up
/// to the crown, and the full round meeting the round of the point's edge at
/// an open shoulder on the vertical plane through it and the crown, at a
/// closed one at the crown only; at each closed shoulder, the upright's round
/// drawn within its turn and under the centre, the piece on its sphere in its
/// cell, each met there from outside, the piece meeting the full round and
/// the point edge's round along their end sections' quarter circles and the
/// upright's round along the level arc between its feet, the upright's round
/// sharing with each of the two others its foot only; one vertex at each
/// foot, at the crown and at the tip; the walls and the floor cut back to the
/// rounds; and every face meeting the faces it bounds by one edge each.
fn closes_each_shoulder(closing: &Closing, order: &[usize], filleted: &Filleted, what: &str) {
    let r = RADIUS;
    let low = HEIGHT - r;
    let plate = &closing.plate;
    let part = &plate.part;
    let start = part.faces_end();
    let laid = order.len() + closing.tips.len();
    let pieces = patches(start, order, &closing.corners());
    let shoulders = Shoulder::of(closing);
    let walls = plate.walls();
    let shares: Vec<Share> = (0..walls.len())
        .map(|edge| share_short_of_the_closed_corners(closing, edge))
        .collect();
    let rounds: Vec<Round> = walls
        .iter()
        .zip(&shares)
        .map(|(wall, share)| wall.round_over(share))
        .collect();
    let crown = plate.crowns[0];
    let tip = plate.corner(2);
    let at_the_tip = tip.extend(low);
    let left_end = plate.wall(4).number;

    taken_as_asked(filleted.asked, filleted.taken, r, what);
    let body = &filleted.body;
    sound_drawn_within(
        body,
        closing.kept(),
        DRAWN * reach_of(part) * closing.area(),
        what,
    );

    assert!(
        !body.has_face(TOP),
        "{what}: the top is gone, the full round over it"
    );
    let mut kept_and_laid = numbers(part);
    kept_and_laid.remove(&TOP);
    kept_and_laid.extend(start..start + laid);
    assert_eq!(
        numbers(body),
        kept_and_laid,
        "{what}: every face of the plate but its top, one for each edge's rank, and the \
         shoulders' patches {pieces:?}"
    );
    assert_eq!(
        body.faces_end(),
        start + laid,
        "{what}: the next step numbers its faces past the edges' ranks and the shoulders' patches"
    );
    let full = ranks_of(start, order, &[0, 3]);
    one_curved_face_answers_to(body, &full, &format!("{what}: the full round"));
    let point_rounds = [1, 2].map(|edge| ranks_of(start, order, &[edge])[0]);
    let uprights: Vec<usize> = (shoulders.iter())
        .map(|shoulder| ranks_of(start, order, &[shoulder.corner.edges[2]])[0])
        .collect();
    for &number in point_rounds.iter().chain(&uprights).chain(&pieces) {
        assert!(
            !body.is_flat(number) && body.plane_of(number).is_none(),
            "{what}: face {number}, a point edge's round, an upright's round or a piece of \
             sphere, is curved, and offers no plane to draw on"
        );
    }

    let drawn_of = |number: usize| -> Vec<DVec3> { body.triangles_of(number).flatten().collect() };
    let drawn_only_where =
        |drawn: &[DVec3], on_it: &dyn Fn(DVec3) -> bool, which: &str, where_it_lies: &str| {
            assert!(!drawn.is_empty(), "{what}: {which} is drawn");
            let off: Vec<&DVec3> = drawn.iter().filter(|&&point| !on_it(point)).collect();
            assert!(
                off.is_empty(),
                "{what}: {which} is drawn through {off:?}, off {where_it_lies}"
            );
        };
    let over_its_share = |edge: usize, point: DVec3| {
        rounds[edge].holds(point) && shares[edge].inside_by(point) >= -PLACE
    };
    let full_drawn = drawn_of(full[0]);
    let point_drawn = point_rounds.map(drawn_of);
    drawn_only_where(
        &full_drawn,
        &|point| over_its_share(0, point) || over_its_share(3, point),
        "the full round",
        "its half cylinder over the front's and the back's shares",
    );
    for (drawn, edge) in point_drawn.iter().zip([1, 2]) {
        drawn_only_where(
            drawn,
            &|point| over_its_share(edge, point),
            &format!("the round of {}", walls[edge].called),
            "its quarter cylinder over its share",
        );
    }
    for (edge, number) in [
        (0, full[0]),
        (3, full[0]),
        (1, point_rounds[0]),
        (2, point_rounds[1]),
    ] {
        met_from_outside_where(
            body,
            number,
            &rounds[edge],
            |aim| shares[edge].inside_by(aim) > CLEAR_OF_THE_MITRE,
            &format!(
                "{what}: the round over the wall under {}, clear of its share's sides",
                walls[edge].called
            ),
        );
    }

    let mitre = shared_points(&point_drawn[0], &point_drawn[1]);
    let middle = WIDTH / 2.0;
    let off: Vec<&DVec3> = mitre
        .iter()
        .filter(|point| (point.y - middle).abs() >= PLACE)
        .collect();
    assert!(
        off.is_empty(),
        "{what}: the point's two rounds meet at {off:?}, off the plane y = {middle} through the \
         tip and the crown"
    );
    assert!(
        mitre.len() > 2 && drawn_through(&mitre, at_the_tip) && drawn_through(&mitre, crown),
        "{what}: the point's two rounds meet along their mitre, drawn from the tip, {at_the_tip}, \
         up to the crown, {crown}, through the points between: {mitre:?}"
    );
    let closed_at = |corner: usize| {
        (shoulders.iter().zip(&uprights).zip(&pieces))
            .find(|((shoulder, _), _)| shoulder.corner.corner == corner)
            .map(|((_, &standing), &piece)| (standing, piece))
    };
    for (corner, point_round, drawn, called) in [
        (
            FRONT_SHOULDER,
            point_rounds[0],
            &point_drawn[0],
            "the point's front edge",
        ),
        (
            BACK_SHOULDER,
            point_rounds[1],
            &point_drawn[1],
            "the point's back edge",
        ),
    ] {
        let shoulder = plate.corner(corner);
        let shared = shared_points(&full_drawn, drawn);
        if closed_at(corner).is_some() {
            assert!(
                same_points(&shared, &[crown]),
                "{what}: the full round and the round of {called}, the shoulder {shoulder} \
                 closed, share no point but the crown, {crown}: {shared:?}"
            );
            continue;
        }
        let across = (crown.truncate() - shoulder).perp().normalize();
        let off: Vec<&DVec3> = shared
            .iter()
            .filter(|&&point| (point.truncate() - shoulder).dot(across).abs() >= PLACE)
            .collect();
        assert!(
            off.is_empty(),
            "{what}: the full round and the round of {called} meet at {off:?}, off the vertical \
             plane through the shoulder {shoulder} and the crown"
        );
        let foot = shoulder.extend(low);
        assert!(
            shared.len() > 2 && drawn_through(&shared, foot) && drawn_through(&shared, crown),
            "{what}: the full round and the round of {called} meet along their mitre, drawn from \
             {foot} to the crown, {crown}, through the points between: {shared:?}"
        );
        let [arriving, leaving] = [corner - 1, corner].map(|run| plate.wall(run).number);
        assert_eq!(
            vertices_among(body, &[&[arriving][..], &[leaving], &full, &[point_round]]),
            1,
            "{what}: one vertex at {foot}, where the shoulder's two walls, the full round and the \
             round of {called} meet"
        );
    }

    for ((shoulder, &standing), &piece) in shoulders.iter().zip(&uprights).zip(&pieces) {
        let centre = shoulder.corner.centre;
        let at = plate.corner(shoulder.corner.corner);
        let point_round = ranks_of(start, order, &[shoulder.point_edge])[0];
        let upright = shoulder.upright_round(closing);
        let [full_out, point_out] = [&shoulder.full_wall, &shoulder.point_wall].map(Wall::outward);
        let [full_foot, point_foot] = shoulder.feet();
        let [point_drawn_here, standing_drawn, piece_drawn] =
            [point_round, standing, piece].map(drawn_of);
        drawn_only_where(
            &standing_drawn,
            &|point| upright.holds_within_its_turn(point),
            &format!("the upright's round at the shoulder {at}"),
            "its cylinder about the vertical through the centre, within its turn and under the \
             centre",
        );
        drawn_only_where(
            &piece_drawn,
            &|point| {
                (point.distance(centre) - r).abs() < PLACE
                    && closing.in_the_cell(shoulder.corner, point)
            },
            &format!("the piece of sphere at the shoulder {at}"),
            "the sphere about the centre, in the cell on the shoulder's side of its three planes",
        );
        met_from_outside_where(
            body,
            standing,
            &upright,
            |aim| aim.z < centre.z - CLEAR_OF_THE_MITRE,
            &format!("{what}: the upright's round at the shoulder {at}, under the piece of sphere"),
        );
        for way in [
            DVec3::Z + full_out + point_out,
            DVec3::Z * 2.0 + full_out + point_out,
            DVec3::Z + full_out * 2.0 + point_out,
            DVec3::Z + full_out + point_out * 2.0,
        ] {
            let facing = way.normalize();
            let from = centre + facing * (r + 10.0);
            let hit = body.ray_hit(from, -facing).unwrap_or_else(|| {
                panic!(
                    "{what}: a ray from {from} toward the centre at the shoulder {at} meets nothing"
                )
            });
            assert!(
                hit.face == piece && hit.normal.distance(facing) < PLACE,
                "{what}: a ray from {from} toward the centre at the shoulder {at} meets face {}, \
                 facing {}, where it meets the piece of sphere, face {piece}, facing {facing}",
                hit.face,
                hit.normal
            );
        }
        for (drawn, arc, ends, called) in [
            (
                &full_drawn,
                [full_out, DVec3::Z],
                [full_foot, crown],
                "the full round, along its end section",
            ),
            (
                &point_drawn_here,
                [point_out, DVec3::Z],
                [point_foot, crown],
                "the round of the point's edge there, along its end section",
            ),
            (
                &standing_drawn,
                [full_out, point_out],
                [full_foot, point_foot],
                "the upright's round, along its top",
            ),
        ] {
            let seam = shared_points(drawn, &piece_drawn);
            let off: Vec<&DVec3> = seam
                .iter()
                .filter(|&&point| !on_the_arc(point, centre, r, arc))
                .collect();
            assert!(
                off.is_empty(),
                "{what}: at the shoulder {at}, {called}, meets the piece of sphere at {off:?}, off \
                 the arc of {r} about {centre} from {} to {}",
                ends[0],
                ends[1]
            );
            assert!(
                seam.len() > 2 && ends.iter().all(|&end| drawn_through(&seam, end)),
                "{what}: at the shoulder {at}, {called}, meets the piece of sphere along the arc \
                 drawn from {} to {} through the points between: {seam:?}",
                ends[0],
                ends[1]
            );
        }
        for (other, foot, called) in [
            (&full_drawn, full_foot, "the full round"),
            (
                &point_drawn_here,
                point_foot,
                "the round of the point's edge there",
            ),
        ] {
            let shared = shared_points(other, &standing_drawn);
            assert!(
                same_points(&shared, &[foot]),
                "{what}: at the shoulder {at}, {called} and the upright's round share no point but \
                 {foot}: {shared:?}"
            );
        }
        for (faces, foot) in [
            (
                [
                    &[shoulder.full_wall.number][..],
                    &full,
                    &[standing],
                    &[piece],
                ],
                full_foot,
            ),
            (
                [
                    &[shoulder.point_wall.number][..],
                    &[point_round],
                    &[standing],
                    &[piece],
                ],
                point_foot,
            ),
        ] {
            assert_eq!(
                vertices_among(body, &faces),
                1,
                "{what}: one vertex at {foot}, where faces {faces:?} meet"
            );
        }
        assert_eq!(
            sides_met_by(body, &[piece]),
            sides_answering(&[&full, &[point_round], &[standing]]),
            "{what}: the piece of sphere at the shoulder {at} meets the full round, the round of \
             the point's edge there and the upright's round, by one edge each, and nothing else"
        );
        assert_eq!(
            sides_met_by(body, &[standing]),
            sides_answering(&[
                &[FLOOR],
                &[shoulder.full_wall.number],
                &[shoulder.point_wall.number],
                &[piece]
            ]),
            "{what}: the upright's round at the shoulder {at} meets the floor, its two walls and \
             the piece of sphere, by one edge each"
        );
    }
    if let [one, other] = pieces[..] {
        let shared = shared_points(&drawn_of(one), &drawn_of(other));
        assert!(
            same_points(&shared, &[crown]),
            "{what}: the two shoulders' pieces of sphere share no point but the crown, {crown}: \
             {shared:?}"
        );
    }
    let alone: Vec<[usize; 1]> = (point_rounds.iter().chain(&pieces))
        .map(|&number| [number])
        .collect();
    let mut at_the_crown: Vec<&[usize]> = vec![&full];
    at_the_crown.extend(alone.iter().map(|number| &number[..]));
    assert_eq!(
        vertices_among(body, &at_the_crown),
        1,
        "{what}: one vertex at the crown, {crown}, where the full round, the point's two rounds \
         and each closed shoulder's piece of sphere meet"
    );
    assert_eq!(
        vertices_among(
            body,
            &[
                &[POINT_FRONT][..],
                &[POINT_BACK],
                &[point_rounds[0]],
                &[point_rounds[1]]
            ]
        ),
        1,
        "{what}: one vertex at the tip, {at_the_tip}, where the point's two walls and their \
         rounds meet"
    );

    let end_at = |run: usize, corner: usize| -> DVec2 {
        let wall = plate.wall(run);
        (shoulders.iter())
            .find(|shoulder| shoulder.corner.corner == corner)
            .map_or(plate.corner(corner), |shoulder| {
                shoulder.corner.centre.truncate() + wall.outward().truncate() * r
            })
    };
    let [front_end, point_front_end, point_back_end, back_end] = [
        (0, FRONT_SHOULDER),
        (1, FRONT_SHOULDER),
        (2, BACK_SHOULDER),
        (3, BACK_SHOULDER),
    ]
    .map(|(run, corner)| end_at(run, corner));
    let at = |point: DVec2, height: f64| point.extend(height);
    let [left_front, left_back] = [DVec2::ZERO, DVec2::new(0.0, WIDTH)];
    for (wall, corners, called) in [
        (
            FRONT,
            [
                at(left_front, 0.0),
                at(front_end, 0.0),
                at(front_end, low),
                at(left_front, low),
            ],
            "the front, up to the full round, out to its shoulder or to the upright's round there",
        ),
        (
            POINT_FRONT,
            [
                at(point_front_end, 0.0),
                at(tip, 0.0),
                at(tip, low),
                at(point_front_end, low),
            ],
            "the point's front wall, up to its edge's round, from its shoulder or the upright's \
             round there out to the tip",
        ),
        (
            POINT_BACK,
            [
                at(tip, 0.0),
                at(point_back_end, 0.0),
                at(point_back_end, low),
                at(tip, low),
            ],
            "the point's back wall, up to its edge's round, from the tip out to its shoulder or \
             the upright's round there",
        ),
        (
            BACK,
            [
                at(back_end, 0.0),
                at(left_back, 0.0),
                at(left_back, low),
                at(back_end, low),
            ],
            "the back, up to the full round, from its shoulder or the upright's round there",
        ),
    ] {
        corners_are(body, wall, &corners, &format!("{what}: {called}"));
    }
    let mut on_the_floor = vec![
        left_front,
        front_end,
        point_front_end,
        tip,
        point_back_end,
        back_end,
        left_back,
    ];
    on_the_floor.dedup_by(|one, other| one.distance(*other) < PLACE);
    let on_the_floor: Vec<DVec3> = on_the_floor
        .into_iter()
        .map(|point| at(point, 0.0))
        .collect();
    corners_are_along_an_arc(
        body,
        FLOOR,
        &on_the_floor,
        |corner| {
            shoulders.iter().any(|shoulder| {
                let ways = closing.walls_at(shoulder.corner).map(|wall| wall.outward());
                on_the_arc(corner, at(shoulder.corner.centre.truncate(), 0.0), r, ways)
            })
        },
        &format!(
            "{what}: the floor, given up at each closed shoulder to the upright's round along its \
             arc"
        ),
    );

    let one = |number: usize| vec![number];
    let [front_round, back_round] = point_rounds;
    let [at_the_front, at_the_back] = [FRONT_SHOULDER, BACK_SHOULDER].map(closed_at);
    let mut the_floor_meets = vec![
        one(FRONT),
        one(POINT_FRONT),
        one(POINT_BACK),
        one(BACK),
        one(left_end),
    ];
    the_floor_meets.extend(uprights.iter().map(|&standing| one(standing)));
    for (face, met, called) in [
        (
            full.clone(),
            vec![
                one(FRONT),
                one(BACK),
                one(left_end),
                at_the_front.map_or(one(front_round), |(_, piece)| one(piece)),
                at_the_back.map_or(one(back_round), |(_, piece)| one(piece)),
            ],
            "the full round meets the front, the back and the left end along its sides, and at \
             each shoulder the piece of sphere there along its end section, or the round of the \
             point's edge there along their mitre",
        ),
        (
            one(front_round),
            vec![
                one(POINT_FRONT),
                one(back_round),
                at_the_front.map_or(full.clone(), |(_, piece)| one(piece)),
            ],
            "the round of the point's front edge meets its wall, the round of the point's back \
             edge along their mitre, and at its shoulder the piece of sphere along its end \
             section, or the full round along their mitre",
        ),
        (
            one(back_round),
            vec![
                one(POINT_BACK),
                one(front_round),
                at_the_back.map_or(full.clone(), |(_, piece)| one(piece)),
            ],
            "the round of the point's back edge meets its wall, the round of the point's front \
             edge along their mitre, and at its shoulder the piece of sphere along its end \
             section, or the full round along their mitre",
        ),
        (
            one(FRONT),
            vec![
                one(FLOOR),
                one(left_end),
                full.clone(),
                at_the_front.map_or(one(POINT_FRONT), |(standing, _)| one(standing)),
            ],
            "the front meets the floor, the left end, the full round, and at its shoulder the \
             upright's round, or the point's front wall along the upright left sharp",
        ),
        (
            one(POINT_FRONT),
            vec![
                one(FLOOR),
                one(front_round),
                one(POINT_BACK),
                at_the_front.map_or(one(FRONT), |(standing, _)| one(standing)),
            ],
            "the point's front wall meets the floor, its edge's round, the point's back wall along \
             the tip's upright, left sharp, and at its shoulder the upright's round, or the front \
             along the upright left sharp",
        ),
        (
            one(POINT_BACK),
            vec![
                one(FLOOR),
                one(back_round),
                one(POINT_FRONT),
                at_the_back.map_or(one(BACK), |(standing, _)| one(standing)),
            ],
            "the point's back wall meets the floor, its edge's round, the point's front wall along \
             the tip's upright, left sharp, and at its shoulder the upright's round, or the back \
             along the upright left sharp",
        ),
        (
            one(BACK),
            vec![
                one(FLOOR),
                one(left_end),
                full.clone(),
                at_the_back.map_or(one(POINT_BACK), |(standing, _)| one(standing)),
            ],
            "the back meets the floor, the left end, the full round, and at its shoulder the \
             upright's round, or the point's back wall along the upright left sharp",
        ),
        (
            one(FLOOR),
            the_floor_meets,
            "the floor meets the five walls and each closed shoulder's upright's round",
        ),
        (
            one(left_end),
            vec![one(FLOOR), one(FRONT), one(BACK), full.clone()],
            "the left end meets the floor, the front, the back and the full round",
        ),
    ] {
        let met: Vec<&[usize]> = met.iter().map(Vec::as_slice).collect();
        assert_eq!(
            sides_met_by(body, &face),
            sides_answering(&met),
            "{what}: {called}, by one edge each"
        );
    }
}

/// Holds that the closing's shoulders are closed in each of `orders`, as
/// [`closes_each_corner_in_each_order`] holds it, each order laid as
/// [`closes_each_shoulder`] holds it.
fn closes_each_shoulder_in_each_order(closing: &Closing, volume: f64, orders: &[Vec<usize>]) {
    closes_each_corner_in_each_order(closing, volume, orders, closes_each_shoulder);
}

/// Every order of a list's first four edges, the fifth named at each place
/// round the five in turn and the sixth at each place round the six counted
/// from the last: in the `n`-th order of the four, the fifth at place `n`
/// modulo five, then the sixth at place five less `n` modulo six.
fn the_fifth_and_the_sixth_at_each_place_in_turn() -> Vec<Vec<usize>> {
    every_order(4)
        .into_iter()
        .enumerate()
        .map(|(turn, mut order)| {
            order.insert(turn % 5, 4);
            order.insert(5 - turn % 6, 5);
            order
        })
        .collect()
}

/// The orders the gate names a closing of a point's shoulders in: every order
/// of the four top edges, each shoulder's upright at each place in turn.
fn each_upright_at_each_place_in_turn(closing: &Closing) -> Vec<Vec<usize>> {
    if closing.tips.len() == 1 {
        the_fifth_at_each_place_in_turn()
    } else {
        the_fifth_and_the_sixth_at_each_place_in_turn()
    }
}

#[test]
fn a_fillet_on_a_full_round_the_two_edges_of_its_pointed_end_and_the_upright_at_its_front_shoulder_closes_that_shoulder_with_a_piece_of_sphere_whatever_the_order()
 {
    let (closing, volume) = the_point_s_shoulders_closed(&[FRONT_SHOULDER]);
    closes_each_shoulder_in_each_order(&closing, volume, &every_order(5));
}

#[test]
fn a_fillet_on_a_full_round_the_two_edges_of_its_pointed_end_and_the_upright_at_its_back_shoulder_or_at_both_closes_each_shoulder_with_a_piece_of_sphere_whatever_the_order()
 {
    let (closing, volume) = the_point_s_shoulders_closed(&[BACK_SHOULDER]);
    closes_each_shoulder_in_each_order(&closing, volume, &every_order(5));
    let (closing, volume) = the_point_s_shoulders_closed(&[FRONT_SHOULDER, BACK_SHOULDER]);
    closes_each_shoulder_in_each_order(
        &closing,
        volume,
        &the_fifth_and_the_sixth_at_each_place_in_turn(),
    );
}

#[test]
fn a_fillet_on_a_full_round_the_two_edges_of_a_sharper_or_a_blunter_point_and_the_upright_at_either_shoulder_or_both_closes_each_shoulder_with_a_piece_of_sphere_whatever_the_order()
 {
    for point in [
        the_sharper_point_s_shoulders_closed,
        the_blunter_point_s_shoulders_closed,
    ] {
        for shoulders in SHOULDERS {
            let (closing, volume) = point(shoulders);
            closes_each_shoulder_in_each_order(
                &closing,
                volume,
                &each_upright_at_each_place_in_turn(&closing),
            );
        }
    }
}

/// The corner of [`Plate::pointed`]'s outline at its tip.
const TIP_CORNER: usize = 2;

/// #843's point, its tip at (33, 3), its four top edges, then the upright at
/// `shoulder` and the one at its tip named, both corners closed about
/// (33 − 3√2, 3, 7); with the volume the module's documentation writes.
fn the_point_s_tip_and_shoulder_closed(shoulder: usize) -> (Closing, f64) {
    let volume = 1305.0 - 45.0 * SQRT_2 + (159.0 - 12.0 * SQRT_2) * 9.0 * PI / 8.0;
    let centre = DVec3::new(33.0 - 3.0 * SQRT_2, 3.0, 7.0);
    (
        pointed_and_closed_at(33.0, centre, &[shoulder, TIP_CORNER]),
        volume,
    )
}

/// The sharper point, its tip at (39, 3), its tip and `shoulder` closed about
/// (39 − 3√10, 3, 7); with the volume the module's documentation writes.
fn the_sharper_point_s_tip_and_shoulder_closed(shoulder: usize) -> (Closing, f64) {
    let root_ten = 10f64.sqrt();
    let volume = 1395.0 - 45.0 * root_ten
        + 81.0 * 3f64.atan()
        + 81.0 / 2.0 * (1.0f64 / 3.0).atan()
        + (78.0 - 6.0 * root_ten) * 9.0 * PI / 4.0;
    let centre = DVec3::new(39.0 - 3.0 * root_ten, 3.0, 7.0);
    (
        pointed_and_closed_at(39.0, centre, &[shoulder, TIP_CORNER]),
        volume,
    )
}

/// The blunter point, its tip at (32, 3), its tip and `shoulder` closed about
/// (32 − √13, 3, 7); with the volume the module's documentation writes.
fn the_blunter_point_s_tip_and_shoulder_closed(shoulder: usize) -> (Closing, f64) {
    let root_thirteen = 13f64.sqrt();
    let volume = 1290.0 - 15.0 * root_thirteen
        + 81.0 * (2.0f64 / 3.0).atan()
        + 81.0 / 2.0 * 1.5f64.atan()
        + (64.0 - 2.0 * root_thirteen) * 9.0 * PI / 4.0;
    let centre = DVec3::new(32.0 - root_thirteen, 3.0, 7.0);
    (
        pointed_and_closed_at(32.0, centre, &[shoulder, TIP_CORNER]),
        volume,
    )
}

/// Holds that the fillet at [`RADIUS`] on the closing's list — #843's four
/// top edges, then the upright at one shoulder and the one at the tip —,
/// named in `order` and laid as `filleted`, takes the value whole and closes
/// both corners on one piece of sphere, their centre one: the body exact,
/// closed, uncrossed and drawn, holding what the arithmetic promises; the top
/// gone, and the point's wall between the two corners, whose uprights' rounds
/// leave it at one foot; the full round one face answering to both its
/// edges' ranks, the piece one face answering to both corners' patches and to
/// the rank of the point's edge between them, whose round closes to nothing,
/// the two uprights' rounds one face standing on one cylinder answering to
/// both their ranks, and the point's far edge's round to its own; each round
/// drawn on its surface over its share and met there from outside, the piece
/// on its sphere in the two corners' cells; the piece meeting the full round
/// and the far edge's round along their end sections' quarter circles and the
/// standing round along the level arc between its feet; the full round
/// meeting the far edge's round on the mitre at the open shoulder; one vertex
/// at each foot, at the open shoulder and at the crown; the walls and the
/// floor cut back to the rounds; and every face meeting the faces it bounds by
/// one edge each.
fn closes_the_tip_and_a_shoulder_on_one_piece(
    closing: &Closing,
    order: &[usize],
    filleted: &Filleted,
    what: &str,
) {
    let r = RADIUS;
    let low = HEIGHT - r;
    let plate = &closing.plate;
    let part = &plate.part;
    let start = part.faces_end();
    let laid = order.len() + closing.tips.len();
    let [at_the_shoulder, at_the_tip] = [&closing.tips[0], &closing.tips[1]];
    let shoulder = Shoulder::at(closing, at_the_shoulder);
    let centre = at_the_tip.centre;
    let crown = centre + DVec3::Z * r;
    let between = shoulder.point_edge;
    let far_edge = 3 - between;
    let full_wall = &shoulder.full_wall;
    let far_wall = plate.wall(plate.edges[far_edge].0);
    let gone = shoulder.point_wall.number;
    let other_wall = plate.wall(
        (plate.full_round.into_iter())
            .find(|&run| 2 + run != full_wall.number)
            .expect("the full round lies along two walls"),
    );
    let open = if at_the_shoulder.corner == FRONT_SHOULDER {
        BACK_SHOULDER
    } else {
        FRONT_SHOULDER
    };
    let open_at = plate.corner(open);
    let [first, last] = if at_the_shoulder.corner < at_the_tip.corner {
        [at_the_shoulder, at_the_tip]
    } else {
        [at_the_tip, at_the_shoulder]
    };
    let turn = [
        closing.walls_at(first)[0].outward(),
        closing.walls_at(last)[1].outward(),
    ];
    let [full_out, far_out] = [full_wall.outward(), far_wall.outward()];
    let [full_foot, far_foot] = [full_out, far_out].map(|out| centre + out * r);
    let walls = plate.walls();
    let shares: Vec<Share> = (0..walls.len())
        .map(|edge| share_short_of_the_closed_corners(closing, edge))
        .collect();
    let rounds: Vec<Round> = walls
        .iter()
        .zip(&shares)
        .map(|(wall, share)| wall.round_over(share))
        .collect();
    let standing_round = Round {
        start: centre.truncate().extend(0.0),
        along: DVec3::Z,
        length: centre.z,
        radius: r,
        facing: turn,
    };
    let left_end = plate.wall(4).number;

    taken_as_asked(filleted.asked, filleted.taken, r, what);
    let body = &filleted.body;
    sound_drawn_within(
        body,
        closing.kept(),
        DRAWN * reach_of(part) * closing.area(),
        what,
    );

    for (face, why) in [
        (TOP, "the full round over it"),
        (gone, "the two uprights' rounds leaving it at one foot"),
    ] {
        assert!(!body.has_face(face), "{what}: face {face} is gone, {why}");
    }
    let mut kept_and_laid = numbers(part);
    kept_and_laid.remove(&TOP);
    kept_and_laid.remove(&gone);
    kept_and_laid.extend(start..start + laid);
    assert_eq!(
        numbers(body),
        kept_and_laid,
        "{what}: every face of the plate but its top and the point's wall between the two \
         corners, one for each edge's rank, and both corners' patches"
    );
    assert_eq!(
        body.faces_end(),
        start + laid,
        "{what}: the next step numbers its faces past the edges' ranks and the corners' patches"
    );
    let full = ranks_of(start, order, &[0, 3]);
    let mut piece = patches(start, order, &closing.corners());
    piece.extend(ranks_of(start, order, &[between]));
    piece.sort();
    let standing = ranks_of(
        start,
        order,
        &[at_the_shoulder.edges[2], at_the_tip.edges[2]],
    );
    let far_round = ranks_of(start, order, &[far_edge])[0];
    for (face, which) in [
        (&full, "the full round"),
        (
            &piece,
            "the piece of sphere, taking in the round of the point's edge between the two \
             corners, closed to nothing",
        ),
        (
            &standing,
            "the two uprights' rounds, standing on one cylinder",
        ),
    ] {
        one_curved_face_answers_to(body, face, &format!("{what}: {which}"));
    }
    assert!(
        !body.is_flat(far_round) && body.plane_of(far_round).is_none(),
        "{what}: the round of {}, face {far_round}, is curved, and offers no plane to draw on",
        far_wall.called
    );

    let drawn_of = |number: usize| -> Vec<DVec3> { body.triangles_of(number).flatten().collect() };
    let drawn_only_where =
        |drawn: &[DVec3], on_it: &dyn Fn(DVec3) -> bool, which: &str, where_it_lies: &str| {
            assert!(!drawn.is_empty(), "{what}: {which} is drawn");
            let off: Vec<&DVec3> = drawn.iter().filter(|&&point| !on_it(point)).collect();
            assert!(
                off.is_empty(),
                "{what}: {which} is drawn through {off:?}, off {where_it_lies}"
            );
        };
    let over_its_share = |edge: usize, point: DVec3| {
        rounds[edge].holds(point) && shares[edge].inside_by(point) >= -PLACE
    };
    let [full_drawn, piece_drawn, standing_drawn, far_drawn] =
        [full[0], piece[0], standing[0], far_round].map(drawn_of);
    drawn_only_where(
        &full_drawn,
        &|point| over_its_share(0, point) || over_its_share(3, point),
        "the full round",
        "its half cylinder over the front's and the back's shares",
    );
    drawn_only_where(
        &far_drawn,
        &|point| over_its_share(far_edge, point),
        &format!("the round of {}", far_wall.called),
        "its quarter cylinder over its share",
    );
    drawn_only_where(
        &piece_drawn,
        &|point| {
            (point.distance(centre) - r).abs() < PLACE
                && (closing.in_the_cell(at_the_shoulder, point)
                    || closing.in_the_cell(at_the_tip, point))
        },
        "the piece of sphere",
        "the sphere about the centre, in the cells of the shoulder and of the tip",
    );
    drawn_only_where(
        &standing_drawn,
        &|point| standing_round.holds_within_its_turn(point),
        "the standing round",
        "its cylinder about the vertical through the centre, within its turn and under the \
         centre",
    );
    for (edge, number) in [(0, full[0]), (3, full[0]), (far_edge, far_round)] {
        met_from_outside_where(
            body,
            number,
            &rounds[edge],
            |aim| shares[edge].inside_by(aim) > CLEAR_OF_THE_MITRE,
            &format!(
                "{what}: the round over the wall under {}, clear of its share's sides",
                walls[edge].called
            ),
        );
    }
    met_from_outside_where(
        body,
        standing[0],
        &standing_round,
        |aim| aim.z < centre.z - CLEAR_OF_THE_MITRE,
        &format!("{what}: the standing round, under the piece of sphere"),
    );
    let [from, to] = turn;
    for way in [
        DVec3::Z + from + to,
        DVec3::Z * 2.0 + from + to,
        DVec3::Z + from * 2.0 + to,
        DVec3::Z + from + to * 2.0,
    ] {
        let facing = way.normalize();
        let ray_from = centre + facing * (r + 10.0);
        let hit = body.ray_hit(ray_from, -facing).unwrap_or_else(|| {
            panic!("{what}: a ray from {ray_from} toward the centre meets nothing")
        });
        assert!(
            hit.face == piece[0] && hit.normal.distance(facing) < PLACE,
            "{what}: a ray from {ray_from} toward the centre meets face {}, facing {}, where it \
             meets the piece of sphere, face {}, facing {facing}",
            hit.face,
            hit.normal,
            piece[0]
        );
    }

    for (drawn, arc, ends, called) in [
        (
            &full_drawn,
            [full_out, DVec3::Z],
            [full_foot, crown],
            "the full round, along its end section",
        ),
        (
            &far_drawn,
            [far_out, DVec3::Z],
            [far_foot, crown],
            "the round of the point's far edge, along its end section",
        ),
        (
            &standing_drawn,
            turn,
            [full_foot, far_foot],
            "the standing round, along its top",
        ),
    ] {
        let seam = shared_points(drawn, &piece_drawn);
        let off: Vec<&DVec3> = seam
            .iter()
            .filter(|&&point| !on_the_arc(point, centre, r, arc))
            .collect();
        assert!(
            off.is_empty(),
            "{what}: {called}, meets the piece of sphere at {off:?}, off the arc of {r} about \
             {centre} from {} to {}",
            ends[0],
            ends[1]
        );
        assert!(
            seam.len() > 2 && ends.iter().all(|&end| drawn_through(&seam, end)),
            "{what}: {called}, meets the piece of sphere along the arc drawn from {} to {} \
             through the points between: {seam:?}",
            ends[0],
            ends[1]
        );
    }
    for (other, foot, called) in [
        (&full_drawn, full_foot, "the full round"),
        (&far_drawn, far_foot, "the round of the point's far edge"),
    ] {
        let shared = shared_points(other, &standing_drawn);
        assert!(
            same_points(&shared, &[foot]),
            "{what}: {called} and the standing round share no point but {foot}: {shared:?}"
        );
    }
    let mitre = shared_points(&full_drawn, &far_drawn);
    let across = (crown.truncate() - open_at).perp().normalize();
    let off: Vec<&DVec3> = mitre
        .iter()
        .filter(|&&point| (point.truncate() - open_at).dot(across).abs() >= PLACE)
        .collect();
    let open_foot = open_at.extend(low);
    assert!(
        off.is_empty()
            && mitre.len() > 2
            && drawn_through(&mitre, open_foot)
            && drawn_through(&mitre, crown),
        "{what}: the full round and the round of the point's far edge meet along their mitre, on \
         the vertical plane through the open shoulder {open_at} and the crown, drawn from \
         {open_foot} to the crown, {crown}, through the points between: {mitre:?}, off it at \
         {off:?}"
    );
    for (faces, at) in [
        (
            [&[full_wall.number][..], &full, &piece, &standing],
            full_foot,
        ),
        (
            [&[far_wall.number][..], &[far_round], &piece, &standing],
            far_foot,
        ),
        (
            [
                &[far_wall.number][..],
                &[other_wall.number],
                &full,
                &[far_round],
            ],
            open_foot,
        ),
    ] {
        assert_eq!(
            vertices_among(body, &faces),
            1,
            "{what}: one vertex at {at}, where faces {faces:?} meet"
        );
    }
    assert_eq!(
        vertices_among(body, &[&full, &[far_round], &piece]),
        1,
        "{what}: one vertex at the crown, {crown}, where the full round, the round of the \
         point's far edge and the piece of sphere meet"
    );

    let at = |point: DVec2, height: f64| point.extend(height);
    let shoulder_at = plate.corner(at_the_shoulder.corner);
    let away_from = |wall: &Wall, end: DVec2| {
        if wall.to.distance(end) < PLACE {
            wall.from
        } else {
            wall.to
        }
    };
    let full_left = away_from(full_wall, shoulder_at);
    let other_left = away_from(&other_wall, open_at);
    let [full_foot_below, far_foot_below] = [full_foot, far_foot].map(DVec3::truncate);
    for (wall, corners, called) in [
        (
            full_wall.number,
            [
                at(full_left, 0.0),
                at(full_foot_below, 0.0),
                full_foot,
                at(full_left, low),
            ],
            "the full round's wall at the closed shoulder, out to the standing round",
        ),
        (
            far_wall.number,
            [
                at(far_foot_below, 0.0),
                at(open_at, 0.0),
                at(open_at, low),
                far_foot,
            ],
            "the point's far wall, from the standing round out to the open shoulder",
        ),
        (
            other_wall.number,
            [
                at(open_at, 0.0),
                at(other_left, 0.0),
                at(other_left, low),
                at(open_at, low),
            ],
            "the full round's wall at the open shoulder, up to the full round",
        ),
    ] {
        corners_are(body, wall, &corners, &format!("{what}: {called}"));
    }
    corners_are_along_an_arc(
        body,
        FLOOR,
        &[
            at(full_left, 0.0),
            at(full_foot_below, 0.0),
            at(far_foot_below, 0.0),
            at(open_at, 0.0),
            at(other_left, 0.0),
        ],
        |corner| on_the_arc(corner, at(centre.truncate(), 0.0), r, turn),
        &format!("{what}: the floor, given up to the standing round along its arc"),
    );

    for (face, met, called) in [
        (
            &full[..],
            vec![
                &[full_wall.number][..],
                &[other_wall.number],
                &[left_end],
                &piece,
                &[far_round],
            ],
            "the full round meets its two walls, the left end, the piece of sphere along its end \
             section and the round of the point's far edge along their mitre",
        ),
        (
            &piece[..],
            vec![&full[..], &[far_round], &standing],
            "the piece of sphere meets the full round, the round of the point's far edge and the \
             standing round, and nothing else",
        ),
        (
            &standing[..],
            vec![
                &[FLOOR][..],
                &[full_wall.number],
                &[far_wall.number],
                &piece,
            ],
            "the standing round meets the floor, the full round's wall at the closed shoulder, \
             the point's far wall and the piece of sphere",
        ),
        (
            &[far_round][..],
            vec![&[far_wall.number][..], &full, &piece],
            "the round of the point's far edge meets its wall, the full round and the piece of \
             sphere",
        ),
        (
            &[full_wall.number][..],
            vec![&[FLOOR][..], &[left_end], &full, &standing],
            "the full round's wall at the closed shoulder meets the floor, the left end, the full \
             round and the standing round",
        ),
        (
            &[far_wall.number][..],
            vec![&[FLOOR][..], &[other_wall.number], &[far_round], &standing],
            "the point's far wall meets the floor, the wall at the open shoulder along its \
             upright, left sharp, its edge's round and the standing round",
        ),
        (
            &[other_wall.number][..],
            vec![&[FLOOR][..], &[left_end], &[far_wall.number], &full],
            "the full round's wall at the open shoulder meets the floor, the left end, the \
             point's far wall and the full round",
        ),
        (
            &[FLOOR][..],
            vec![
                &[full_wall.number][..],
                &[other_wall.number],
                &[far_wall.number],
                &[left_end],
                &standing,
            ],
            "the floor meets the four walls left and the standing round",
        ),
        (
            &[left_end][..],
            vec![
                &[FLOOR][..],
                &[full_wall.number],
                &[other_wall.number],
                &full,
            ],
            "the left end meets the floor, the full round's two walls and the full round",
        ),
    ] {
        assert_eq!(
            sides_met_by(body, face),
            sides_answering(&met),
            "{what}: {called}, by one edge each"
        );
    }
}

/// Holds that the fillet at [`RADIUS`] on the closing's list, named in
/// `order` and laid as `filleted`, takes the value whole and closes each of
/// its shoulders with a piece of sphere, on any plate: the body exact,
/// closed, uncrossed and drawn, holding what the arithmetic promises; the top
/// gone, every rank and every shoulder's patch answering to a face, the full
/// round to both its edges' ranks; and at each shoulder the point edge's
/// round, the upright's and the piece curved, the piece drawn on its sphere in
/// its cell only and met there from outside, meeting the full round, the
/// point edge's round and the upright's round by one edge each and nothing
/// else, the upright's round meeting the floor, its two walls and the piece,
/// and one vertex at each foot.
fn closes_each_shoulder_on_its_sphere(
    closing: &Closing,
    order: &[usize],
    filleted: &Filleted,
    what: &str,
) {
    let r = RADIUS;
    let plate = &closing.plate;
    let part = &plate.part;
    let start = part.faces_end();
    let laid = order.len() + closing.tips.len();
    let pieces = patches(start, order, &closing.corners());

    taken_as_asked(filleted.asked, filleted.taken, r, what);
    let body = &filleted.body;
    sound_drawn_within(
        body,
        closing.kept(),
        DRAWN * reach_of(part) * closing.area(),
        what,
    );
    assert!(
        !body.has_face(TOP),
        "{what}: the top is gone, the full round over it"
    );
    let mut kept_and_laid = numbers(part);
    kept_and_laid.remove(&TOP);
    kept_and_laid.extend(start..start + laid);
    assert_eq!(
        numbers(body),
        kept_and_laid,
        "{what}: every face of the plate but its top, one for each edge's rank, and the \
         shoulders' patches {pieces:?}"
    );
    assert_eq!(
        body.faces_end(),
        start + laid,
        "{what}: the next step numbers its faces past the edges' ranks and the shoulders' patches"
    );
    let full = ranks_of(
        start,
        order,
        &plate.full_round.map(|run| {
            plate
                .edge_of(run)
                .expect("the full round's edges are named")
        }),
    );
    one_curved_face_answers_to(body, &full, &format!("{what}: the full round"));

    for (shoulder, &piece) in Shoulder::of(closing).iter().zip(&pieces) {
        let centre = shoulder.corner.centre;
        let at = plate.corner(shoulder.corner.corner);
        let point_round = ranks_of(start, order, &[shoulder.point_edge])[0];
        let standing = ranks_of(start, order, &[shoulder.corner.edges[2]])[0];
        for (number, which) in [
            (point_round, "the round of the point's edge there"),
            (standing, "the upright's round"),
            (piece, "the piece of sphere"),
        ] {
            assert!(
                !body.is_flat(number) && body.plane_of(number).is_none(),
                "{what}: at the shoulder {at}, {which}, face {number}, is curved, and offers no \
                 plane to draw on"
            );
        }
        let drawn: Vec<DVec3> = body.triangles_of(piece).flatten().collect();
        let off: Vec<&DVec3> = drawn
            .iter()
            .filter(|&&point| {
                (point.distance(centre) - r).abs() >= PLACE
                    || !closing.in_the_cell(shoulder.corner, point)
            })
            .collect();
        assert!(
            !drawn.is_empty() && off.is_empty(),
            "{what}: the piece of sphere at the shoulder {at}, face {piece}, is drawn, and only on \
             the sphere of {r} about {centre} in the cell on the shoulder's side of its three \
             planes; drawn through {off:?}"
        );
        let [full_out, point_out] = [&shoulder.full_wall, &shoulder.point_wall].map(Wall::outward);
        for way in [
            DVec3::Z + full_out + point_out,
            DVec3::Z * 2.0 + full_out + point_out,
            DVec3::Z + full_out * 2.0 + point_out,
            DVec3::Z + full_out + point_out * 2.0,
        ] {
            let facing = way.normalize();
            let from = centre + facing * (r + 10.0);
            let hit = body.ray_hit(from, -facing).unwrap_or_else(|| {
                panic!(
                    "{what}: a ray from {from} toward the centre at the shoulder {at} meets nothing"
                )
            });
            assert!(
                hit.face == piece && hit.normal.distance(facing) < PLACE,
                "{what}: a ray from {from} toward the centre at the shoulder {at} meets face {}, \
                 facing {}, where it meets the piece of sphere, face {piece}, facing {facing}",
                hit.face,
                hit.normal
            );
        }
        assert_eq!(
            sides_met_by(body, &[piece]),
            sides_answering(&[&full, &[point_round], &[standing]]),
            "{what}: the piece of sphere at the shoulder {at} meets the full round, the round of \
             the point's edge there and the upright's round, by one edge each, and nothing else"
        );
        assert_eq!(
            sides_met_by(body, &[standing]),
            sides_answering(&[
                &[closing.opposite()],
                &[shoulder.full_wall.number],
                &[shoulder.point_wall.number],
                &[piece]
            ]),
            "{what}: the upright's round at the shoulder {at} meets the floor, its two walls and \
             the piece of sphere, by one edge each"
        );
        let [full_foot, point_foot] = shoulder.feet();
        for (faces, foot) in [
            (
                [
                    &[shoulder.full_wall.number][..],
                    &full,
                    &[standing],
                    &[piece],
                ],
                full_foot,
            ),
            (
                [
                    &[shoulder.point_wall.number][..],
                    &[point_round],
                    &[standing],
                    &[piece],
                ],
                point_foot,
            ),
        ] {
            assert_eq!(
                vertices_among(body, &faces),
                1,
                "{what}: one vertex at {foot}, where faces {faces:?} meet"
            );
        }
    }
}

/// The plate pointed at both ends, its six top edges and the upright at its
/// front right shoulder, (30, 0), closed about (33 − 3√2, 3, 7), both tips
/// mitred as #843 mitres them; with the volume the module's documentation
/// writes for it.
fn both_ends_pointed_and_a_shoulder_closed() -> (Closing, f64) {
    let volume = 1305.0 - 9.0 * SQRT_2 + (141.0 - 24.0 * SQRT_2) * 9.0 * PI / 8.0;
    let shoulder = (2, DVec3::new(33.0 - 3.0 * SQRT_2, 3.0, 7.0));
    (pointed_at_both_ends_closing(&[shoulder]), volume)
}

/// The blocks of the plate pointed at both ends with its front right shoulder
/// closed: the front and that shoulder's upright, the right point's two, the
/// back, the left point's two.
const BOTH_ENDS_AND_A_SHOULDER_BLOCKS: [&[usize]; 4] = [&[0, 6], &[1, 2], &[3], &[4, 5]];

/// What chamfering at [`RADIUS`] the upright at a shoulder whose angle is
/// `angle`, with the two top edges there, takes off the hip #843 chamfers, as
/// the module's documentation derives it: the triangle the upright's flat cuts
/// off, whole, and over the rest of its two flats' quadrilateral what lies
/// above the corner's triangle, `r² sin θ ((H − r)/2 + r/6)`.
fn chamfered_shoulder_takes(angle: f64) -> f64 {
    let r = RADIUS;
    r * r * angle.sin() * ((HEIGHT - r) / 2.0 + r / 6.0)
}

/// What the plate keeps once the closing's list is chamfered at [`RADIUS`]:
/// the hip #843 chamfers, less what each chamfered shoulder takes.
fn chamfered_kept(closing: &Closing) -> f64 {
    closing.plate.hipped()
        - (closing.tips.iter())
            .map(|corner| chamfered_shoulder_takes(closing.plate.angle_at(corner.corner)))
            .sum::<f64>()
}

impl Shoulder<'_> {
    /// Where the upright's flat leaves the full round's wall and the point's,
    /// seen from above: one distance along each from the shoulder.
    fn flat_feet(&self, plate: &Plate) -> [DVec2; 2] {
        let at = plate.corner(self.corner.corner);
        [&self.full_wall, &self.point_wall].map(|wall| {
            let along = (wall.to - wall.from).normalize();
            if wall.to.distance(at) < PLACE {
                at - along * RADIUS
            } else {
                at + along * RADIUS
            }
        })
    }

    /// The corner's triangle a chamfer closes the shoulder with, #699's: its
    /// corners where the flats' edges cross on the full round's wall, on the
    /// point's wall, and over the face that is gone, at the crown.
    fn triangle(&self, plate: &Plate) -> [DVec3; 3] {
        let [on_the_full, on_the_point] = self.flat_feet(plate);
        let low = HEIGHT - RADIUS;
        [
            on_the_full.extend(low),
            on_the_point.extend(low),
            plate.crowns[0],
        ]
    }
}

/// The way the triangle with `corners` faces out of the plate: square to it,
/// upwards.
fn facing_up(corners: [DVec3; 3]) -> DVec3 {
    let [one, other, third] = corners;
    let normal = (one - third).cross(other - third).normalize();
    if normal.z < 0.0 { -normal } else { normal }
}

/// The share of the top the flat of the list's edge `edge` is laid over, the
/// closing's shoulders chamfered: #843's share, but at an end of its wall
/// where a shoulder is closed, closed at the upright's flat's foot there, one
/// distance along the wall from the shoulder, its corner at the crown.
fn flat_share_short_of_the_shoulders(closing: &Closing, edge: usize) -> Share {
    let plate = &closing.plate;
    let run = plate.edges[edge].0;
    let wall = plate.wall(run);
    let along = (wall.to - wall.from).normalize();
    let closed_at = |end: DVec2, closing_there: DVec2, inward: DVec2| -> (DVec2, DVec2) {
        (closing.tips.iter())
            .find(|corner| plate.corner(corner.corner).distance(end) < PLACE)
            .map_or((end, closing_there), |corner| {
                (end + inward * RADIUS, corner.centre.truncate())
            })
    };
    let (from, at_the_start) = closed_at(wall.from, plate.closing(run, false), along);
    let (to, at_the_end) = closed_at(wall.to, plate.closing(run, true), -along);
    let mut corners = vec![from, to, at_the_end];
    if at_the_start.distance(at_the_end) > PLACE {
        corners.push(at_the_start);
    }
    Share { corners }
}

/// What the plate keeps once the closing's list is chamfered at [`RADIUS`],
/// computed apart from the step: the plate cut by the booleans beyond the
/// plane of every flat — each top edge's, one distance down its wall and in
/// across the top, each closed shoulder's upright's, one distance along both
/// its walls — and beyond the plane of each shoulder's triangle.
fn chamfered_by_booleans(closing: &Closing) -> f64 {
    let plate = &closing.plate;
    let low = HEIGHT - RADIUS;
    let mut planes: Vec<(DVec3, DVec3)> = (plate.walls().iter())
        .map(|wall| (wall.from.extend(low), wall.outward() + DVec3::Z))
        .collect();
    for shoulder in Shoulder::of(closing) {
        let [on_the_full, _] = shoulder.flat_feet(plate);
        let outwards = shoulder.full_wall.outward() + shoulder.point_wall.outward();
        planes.push((on_the_full.extend(0.0), outwards));
        let triangle = shoulder.triangle(plate);
        planes.push((triangle[2], facing_up(triangle)));
    }
    (planes.into_iter())
        .fold(plate.part.clone(), |left, (through, away)| {
            left.difference(&beyond(&left, through, away, 100.0))
                .expect("a flat's plane cuts the plate")
        })
        .volume()
}

/// Holds that the chamfer at [`RADIUS`] on the closing's list — #843's four
/// top edges, then the upright at each closed shoulder —, named in `order`
/// and laid as `chamfered`, takes the value whole and closes each shoulder
/// with #699's triangle: the body exact, closed and uncrossed, its triangles
/// enclosing what the arithmetic promises; the top gone, one flat for each
/// edge, numbered in the order the list names them, and each shoulder's
/// triangle past them; each top edge's flat over its share, facing halfway
/// between the top's way and its wall's; each upright's flat standing on the
/// floor between its feet, facing halfway between its two walls' ways; each
/// triangle at its three corners, meeting the two top edges' flats and the
/// upright's there; the flats and the triangles reaching the crown meeting at
/// one vertex there; the walls and the floor cut back to the flats; and every
/// face meeting the faces it bounds by one edge each.
fn chamfers_each_shoulder(closing: &Closing, order: &[usize], chamfered: &Chamfered, what: &str) {
    let r = RADIUS;
    let low = HEIGHT - r;
    let plate = &closing.plate;
    let part = &plate.part;
    let start = part.faces_end();
    let laid = order.len() + closing.tips.len();
    let triangles = patches(start, order, &closing.corners());
    let shoulders = Shoulder::of(closing);
    let walls = plate.walls();
    let shares: Vec<Share> = (0..walls.len())
        .map(|edge| flat_share_short_of_the_shoulders(closing, edge))
        .collect();
    let crown = plate.crowns[0];
    let tip = plate.corner(TIP_CORNER);
    let left_end = plate.wall(4).number;
    let flat_of = |edge: usize| ranks_of(start, order, &[edge])[0];

    taken_as_asked(chamfered.asked, chamfered.taken, r, what);
    let body = &chamfered.body;
    let promised = chamfered_kept(closing);
    sound_drawn_within(body, promised, EXACT * promised, what);
    assert!(
        !body.has_face(TOP),
        "{what}: the top is gone, the front's and the back's flats meeting in a ridge over it"
    );
    let mut kept_and_laid = numbers(part);
    kept_and_laid.remove(&TOP);
    kept_and_laid.extend(start..start + laid);
    assert_eq!(
        numbers(body),
        kept_and_laid,
        "{what}: every face of the plate but its top, one flat for each edge, numbered in the \
         order the list names them, and the shoulders' triangles {triangles:?}"
    );
    assert_eq!(
        body.faces_end(),
        start + laid,
        "{what}: the next step numbers its faces past the edges' flats and the shoulders' \
         triangles"
    );

    for (edge, wall) in walls.iter().enumerate() {
        let inward = -wall.outward().truncate();
        let lifted: Vec<DVec3> = (shares[edge].corners.iter())
            .map(|&corner| corner.extend(low + (corner - wall.from).dot(inward)))
            .collect();
        let which = format!("{what}: the flat of {}", wall.called);
        corners_are(
            body,
            flat_of(edge),
            &lifted,
            &format!("{which}, over its share of the top"),
        );
        faces_toward(
            body,
            flat_of(edge),
            (wall.outward() + DVec3::Z).normalize(),
            &which,
        );
    }
    let closed_at = |corner: usize| {
        (shoulders.iter().zip(&triangles))
            .find(|(shoulder, _)| shoulder.corner.corner == corner)
            .map(|(shoulder, &triangle)| (flat_of(shoulder.corner.edges[2]), triangle))
    };
    for (shoulder, &triangle) in shoulders.iter().zip(&triangles) {
        let at = plate.corner(shoulder.corner.corner);
        let [on_the_full, on_the_point] = shoulder.flat_feet(plate);
        let upright = flat_of(shoulder.corner.edges[2]);
        let outwards = shoulder.full_wall.outward() + shoulder.point_wall.outward();
        corners_are(
            body,
            upright,
            &[
                on_the_full.extend(0.0),
                on_the_point.extend(0.0),
                on_the_point.extend(low),
                on_the_full.extend(low),
            ],
            &format!(
                "{what}: the upright's flat at the shoulder {at}, one distance along both its \
                 walls"
            ),
        );
        faces_toward(
            body,
            upright,
            outwards.normalize(),
            &format!("{what}: the upright's flat at the shoulder {at}"),
        );
        let corners = shoulder.triangle(plate);
        corners_are(
            body,
            triangle,
            &corners,
            &format!(
                "{what}: the triangle at the shoulder {at}, where the flats' edges cross on its \
                 two walls and at the crown"
            ),
        );
        faces_toward(
            body,
            triangle,
            facing_up(corners),
            &format!("{what}: the triangle at the shoulder {at}"),
        );
        let full_edge = (plate.edge_of(shoulder.full_wall.number - 2))
            .expect("the full round's edges are named");
        assert_eq!(
            sides_met_by(body, &[triangle]),
            sides_answering(&[
                &[flat_of(full_edge)],
                &[flat_of(shoulder.point_edge)],
                &[upright]
            ]),
            "{what}: the triangle at the shoulder {at} meets the flats of the two top edges there \
             and the upright's, by one edge each, and nothing else"
        );
        assert_eq!(
            sides_met_by(body, &[upright]),
            sides_answering(&[
                &[FLOOR],
                &[shoulder.full_wall.number],
                &[shoulder.point_wall.number],
                &[triangle]
            ]),
            "{what}: the upright's flat at the shoulder {at} meets the floor, its two walls and \
             the triangle, by one edge each"
        );
    }
    let mut at_the_crown: Vec<Vec<u32>> = (0..walls.len())
        .map(|edge| vec![flat_of(edge) as u32])
        .chain(triangles.iter().map(|&triangle| vec![triangle as u32]))
        .collect();
    at_the_crown.sort();
    assert_eq!(
        (body.vertex_names().into_iter())
            .filter(|vertex| vertex.faces == at_the_crown)
            .count(),
        1,
        "{what}: the four top edges' flats and each shoulder's triangle meet at one vertex, the \
         crown {crown}"
    );

    let end_at = |run: usize, corner: usize| -> DVec2 {
        let shoulder = shoulders
            .iter()
            .find(|shoulder| shoulder.corner.corner == corner);
        let at = plate.corner(corner);
        shoulder.map_or(at, |shoulder| {
            let [on_the_full, on_the_point] = shoulder.flat_feet(plate);
            if shoulder.full_wall.number == 2 + run {
                on_the_full
            } else {
                on_the_point
            }
        })
    };
    let [front_end, point_front_end, point_back_end, back_end] = [
        (0, FRONT_SHOULDER),
        (1, FRONT_SHOULDER),
        (2, BACK_SHOULDER),
        (3, BACK_SHOULDER),
    ]
    .map(|(run, corner)| end_at(run, corner));
    let at = |point: DVec2, height: f64| point.extend(height);
    let [left_front, left_back] = [DVec2::ZERO, DVec2::new(0.0, WIDTH)];
    for (wall, corners, called) in [
        (
            FRONT,
            [
                at(left_front, 0.0),
                at(front_end, 0.0),
                at(front_end, low),
                at(left_front, low),
            ],
            "the front, up to its flat, out to its shoulder or to the upright's flat there",
        ),
        (
            POINT_FRONT,
            [
                at(point_front_end, 0.0),
                at(tip, 0.0),
                at(tip, low),
                at(point_front_end, low),
            ],
            "the point's front wall, up to its flat, from its shoulder or the upright's flat \
             there out to the tip",
        ),
        (
            POINT_BACK,
            [
                at(tip, 0.0),
                at(point_back_end, 0.0),
                at(point_back_end, low),
                at(tip, low),
            ],
            "the point's back wall, up to its flat, from the tip out to its shoulder or the \
             upright's flat there",
        ),
        (
            BACK,
            [
                at(back_end, 0.0),
                at(left_back, 0.0),
                at(left_back, low),
                at(back_end, low),
            ],
            "the back, up to its flat, from its shoulder or the upright's flat there",
        ),
    ] {
        corners_are(body, wall, &corners, &format!("{what}: {called}"));
    }
    let mut on_the_floor = vec![
        left_front,
        front_end,
        point_front_end,
        tip,
        point_back_end,
        back_end,
        left_back,
    ];
    on_the_floor.dedup_by(|one, other| one.distance(*other) < PLACE);
    let on_the_floor: Vec<DVec3> = on_the_floor
        .into_iter()
        .map(|point| at(point, 0.0))
        .collect();
    corners_are(
        body,
        FLOOR,
        &on_the_floor,
        &format!("{what}: the floor, given up at each closed shoulder to the upright's flat"),
    );

    let one = |number: usize| vec![number];
    let [front, point_front, point_back, back] = [0, 1, 2, 3].map(flat_of);
    let [at_the_front, at_the_back] = [FRONT_SHOULDER, BACK_SHOULDER].map(closed_at);
    let mut the_floor_meets = vec![
        one(FRONT),
        one(POINT_FRONT),
        one(POINT_BACK),
        one(BACK),
        one(left_end),
    ];
    the_floor_meets.extend(
        shoulders
            .iter()
            .map(|shoulder| one(flat_of(shoulder.corner.edges[2]))),
    );
    for (face, met, called) in [
        (
            front,
            vec![
                one(FRONT),
                one(back),
                one(left_end),
                at_the_front.map_or(one(point_front), |(_, triangle)| one(triangle)),
            ],
            "the front's flat meets its wall, the back's across the ridge, the left end, and at \
             its shoulder the triangle, or the point's front flat along their hip",
        ),
        (
            back,
            vec![
                one(BACK),
                one(front),
                one(left_end),
                at_the_back.map_or(one(point_back), |(_, triangle)| one(triangle)),
            ],
            "the back's flat meets its wall, the front's across the ridge, the left end, and at \
             its shoulder the triangle, or the point's back flat along their hip",
        ),
        (
            point_front,
            vec![
                one(POINT_FRONT),
                one(point_back),
                at_the_front.map_or(one(front), |(_, triangle)| one(triangle)),
            ],
            "the point's front flat meets its wall, the point's back flat along their hip, and at \
             its shoulder the triangle, or the front's flat along their hip",
        ),
        (
            point_back,
            vec![
                one(POINT_BACK),
                one(point_front),
                at_the_back.map_or(one(back), |(_, triangle)| one(triangle)),
            ],
            "the point's back flat meets its wall, the point's front flat along their hip, and at \
             its shoulder the triangle, or the back's flat along their hip",
        ),
        (
            FRONT,
            vec![
                one(FLOOR),
                one(left_end),
                one(front),
                at_the_front.map_or(one(POINT_FRONT), |(upright, _)| one(upright)),
            ],
            "the front meets the floor, the left end, its flat, and at its shoulder the upright's \
             flat, or the point's front wall along the upright left sharp",
        ),
        (
            POINT_FRONT,
            vec![
                one(FLOOR),
                one(point_front),
                one(POINT_BACK),
                at_the_front.map_or(one(FRONT), |(upright, _)| one(upright)),
            ],
            "the point's front wall meets the floor, its flat, the point's back wall along the \
             tip's upright, left sharp, and at its shoulder the upright's flat, or the front along \
             the upright left sharp",
        ),
        (
            POINT_BACK,
            vec![
                one(FLOOR),
                one(point_back),
                one(POINT_FRONT),
                at_the_back.map_or(one(BACK), |(upright, _)| one(upright)),
            ],
            "the point's back wall meets the floor, its flat, the point's front wall along the \
             tip's upright, left sharp, and at its shoulder the upright's flat, or the back along \
             the upright left sharp",
        ),
        (
            BACK,
            vec![
                one(FLOOR),
                one(left_end),
                one(back),
                at_the_back.map_or(one(POINT_BACK), |(upright, _)| one(upright)),
            ],
            "the back meets the floor, the left end, its flat, and at its shoulder the upright's \
             flat, or the point's back wall along the upright left sharp",
        ),
        (
            FLOOR,
            the_floor_meets,
            "the floor meets the five walls and each closed shoulder's upright's flat",
        ),
        (
            left_end,
            vec![one(FLOOR), one(FRONT), one(BACK), one(front), one(back)],
            "the left end meets the floor, the front, the back and their two flats",
        ),
    ] {
        let met: Vec<&[usize]> = met.iter().map(Vec::as_slice).collect();
        assert_eq!(
            sides_met_by(body, &[face]),
            sides_answering(&met),
            "{what}: {called}, by one edge each"
        );
    }
}

/// Holds that the arithmetic gives the closing's list chamfered `volume`,
/// and that the booleans give it too; then that the chamfer at [`RADIUS`] on
/// its list, in each of `orders`, is laid, closing each shoulder as
/// [`chamfers_each_shoulder`] holds it, each order laying the body the first
/// lays: the same matter, the same faces meeting by the same edges, each flat
/// read by the edge it was laid on and each triangle by the shoulder it
/// closes, and the plate's flat faces at the same corners.
fn chamfers_each_shoulder_in_each_order(closing: &Closing, volume: f64, orders: &[Vec<usize>]) {
    let called = &closing.plate.called;
    let promised = chamfered_kept(closing);
    assert!(
        (promised - volume).abs() <= EXACT * volume,
        "{called}, its shoulders chamfered: the arithmetic gives {promised}, where the \
         documentation writes {volume}"
    );
    let by_booleans = chamfered_by_booleans(closing);
    assert!(
        (by_booleans - promised).abs() <= EXACT * promised,
        "{called}: the plate cut by the booleans beyond every flat's plane and every triangle's \
         leaves {by_booleans}, where arithmetic promises {promised}"
    );
    let start = closing.plate.part.faces_end();
    let corners = closing.corners();
    let laid: Vec<(&Vec<usize>, Result<Chamfered, Declined>)> = orders
        .iter()
        .map(|order| (order, closing.chamfered(order)))
        .collect();
    let declined: Vec<String> = laid
        .iter()
        .filter_map(|(order, laid)| {
            laid.as_ref().err().map(|declined| {
                format!(
                    "{}: declined, {declined:?}",
                    closing.called_as("chamfer", order)
                )
            })
        })
        .collect();
    assert!(
        declined.is_empty(),
        "the chamfer at {RADIUS} on {called} closes each shoulder it names the upright at, \
         whichever edge the list names first; declined:\n{}",
        declined.join("\n")
    );
    let (reference_order, reference) = (laid.first())
        .and_then(|(order, laid)| laid.as_ref().ok().map(|laid| (*order, &laid.body)))
        .expect("some order is laid");
    for (order, laid) in &laid {
        let what = closing.called_as("chamfer", order);
        let chamfered = laid.as_ref().expect("declines are held above");
        chamfers_each_shoulder(closing, order, chamfered, &what);
        let otherwise = met_otherwise(
            start,
            order,
            &chamfered.body,
            reference_order,
            reference,
            &corners,
        );
        assert!(
            otherwise.is_empty(),
            "{what}: the body is the one the first order lays, its faces meeting alike; not so:\n{}",
            otherwise.join("\n")
        );
        same_body_as(&closing.plate, &chamfered.body, reference, &what);
    }
}

/// #843's point, its tip at (33, 3), its `shoulders` named and chamfered; with
/// the volume the module's documentation writes for one shoulder, or both.
fn the_point_s_shoulders_chamfered(shoulders: &[usize]) -> (Closing, f64) {
    let volumes = [1611.0 - 27.0 * SQRT_2, 1611.0 - 45.0 * SQRT_2];
    let centre = DVec3::new(33.0 - 3.0 * SQRT_2, 3.0, 7.0);
    (
        pointed_and_closed_at(33.0, centre, shoulders),
        volumes[shoulders.len() - 1],
    )
}

/// The sharper point, its tip at (39, 3), its `shoulders` named and
/// chamfered; with the volume the module's documentation writes.
fn the_sharper_point_s_shoulders_chamfered(shoulders: &[usize]) -> (Closing, f64) {
    let root_ten = 10f64.sqrt();
    let volumes = [
        1773.0 - 63.0 / 5.0 * root_ten,
        1773.0 - 81.0 / 5.0 * root_ten,
    ];
    let centre = DVec3::new(39.0 - 3.0 * root_ten, 3.0, 7.0);
    (
        pointed_and_closed_at(39.0, centre, shoulders),
        volumes[shoulders.len() - 1],
    )
}

/// The blunter point, its tip at (32, 3), its `shoulders` named and
/// chamfered; with the volume the module's documentation writes.
fn the_blunter_point_s_shoulders_chamfered(shoulders: &[usize]) -> (Closing, f64) {
    let root_thirteen = 13f64.sqrt();
    let volumes = [
        1584.0 - 147.0 / 13.0 * root_thirteen,
        1584.0 - 255.0 / 13.0 * root_thirteen,
    ];
    let centre = DVec3::new(32.0 - root_thirteen, 3.0, 7.0);
    (
        pointed_and_closed_at(32.0, centre, shoulders),
        volumes[shoulders.len() - 1],
    )
}

#[test]
fn a_fillet_on_a_full_round_the_two_edges_of_its_pointed_end_and_the_uprights_at_its_tip_and_at_one_shoulder_closes_both_on_one_piece_of_sphere_whatever_the_order()
 {
    for shoulder in [FRONT_SHOULDER, BACK_SHOULDER] {
        let (closing, volume) = the_point_s_tip_and_shoulder_closed(shoulder);
        closes_each_corner_in_each_order(
            &closing,
            volume,
            &the_fifth_and_the_sixth_at_each_place_in_turn(),
            closes_the_tip_and_a_shoulder_on_one_piece,
        );
    }
}

#[test]
fn a_fillet_on_a_full_round_the_two_edges_of_a_blunter_or_a_sharper_point_and_the_uprights_at_its_tip_and_at_one_shoulder_closes_both_on_one_piece_of_sphere_whatever_the_order()
 {
    for point in [
        the_blunter_point_s_tip_and_shoulder_closed,
        the_sharper_point_s_tip_and_shoulder_closed,
    ] {
        for shoulder in [FRONT_SHOULDER, BACK_SHOULDER] {
            let (closing, volume) = point(shoulder);
            closes_each_corner_in_each_order(
                &closing,
                volume,
                &the_fifth_and_the_sixth_at_each_place_in_turn(),
                closes_the_tip_and_a_shoulder_on_one_piece,
            );
        }
    }
}

#[test]
fn a_fillet_on_a_full_round_pointed_at_both_ends_and_the_upright_at_one_shoulder_closes_that_shoulder_with_a_piece_of_sphere_whichever_block_is_named_first()
 {
    let (closing, volume) = both_ends_pointed_and_a_shoulder_closed();
    closes_each_corner_in_each_order(
        &closing,
        volume,
        &blocks_turned(&BOTH_ENDS_AND_A_SHOULDER_BLOCKS),
        closes_each_shoulder_on_its_sphere,
    );
}

#[test]
fn a_chamfer_on_a_full_round_pair_s_edges_the_two_edges_of_a_pointed_end_and_the_upright_at_either_shoulder_or_both_closes_each_shoulder_with_a_triangle_whatever_the_order()
 {
    for shoulder in [FRONT_SHOULDER, BACK_SHOULDER] {
        let (closing, volume) = the_point_s_shoulders_chamfered(&[shoulder]);
        chamfers_each_shoulder_in_each_order(&closing, volume, &every_order(5));
    }
    let (closing, volume) = the_point_s_shoulders_chamfered(&[FRONT_SHOULDER, BACK_SHOULDER]);
    chamfers_each_shoulder_in_each_order(
        &closing,
        volume,
        &the_fifth_and_the_sixth_at_each_place_in_turn(),
    );
}

#[test]
fn a_chamfer_on_a_full_round_pair_s_edges_the_two_edges_of_a_sharper_or_a_blunter_point_and_the_upright_at_either_shoulder_or_both_closes_each_shoulder_with_a_triangle_whatever_the_order()
 {
    for point in [
        the_sharper_point_s_shoulders_chamfered,
        the_blunter_point_s_shoulders_chamfered,
    ] {
        for shoulders in SHOULDERS {
            let (closing, volume) = point(shoulders);
            chamfers_each_shoulder_in_each_order(
                &closing,
                volume,
                &each_upright_at_each_place_in_turn(&closing),
            );
        }
    }
}

/// The number of [`Plate::pointed`]'s left end, the wall its run from (0, 6)
/// back to (0, 0) raises.
const LEFT_END: usize = 6;

/// A list of a plate's edges, each as the two faces it lies between, with
/// what it is called.
type Listed = Vec<([usize; 2], &'static str)>;

/// What a list laid in each order: the order, and the step's outcome.
type LaidInEachOrder = Vec<(Vec<usize>, Result<Filleted, Declined>)>;

/// The lists #911's review probe found built by the branch in some orders and
/// declined in others, where `main` declined every order it tried: on
/// [`Plate::pointed`]'s plate, its tip at the `x` given, edges along the
/// point's back and the uprights at its front shoulder and its tip, no full
/// round among them; each edge as the two faces it lies between, with what it
/// is called.
fn lists_main_declined_and_the_branch_splits() -> Vec<(f64, Listed)> {
    let back_and_two_uprights = vec![
        ([TOP, POINT_BACK], "the point's back edge"),
        ([TOP, BACK], "the top's back edge"),
        ([FRONT, POINT_FRONT], "the upright at the front shoulder"),
        ([POINT_FRONT, POINT_BACK], "the upright at the tip"),
    ];
    let with = |extra: ([usize; 2], &'static str)| {
        let mut listed = back_and_two_uprights.clone();
        listed.push(extra);
        listed
    };
    vec![
        (33.0, back_and_two_uprights.clone()),
        (39.0, back_and_two_uprights.clone()),
        (33.0, with(([TOP, LEFT_END], "the left end's top edge"))),
        (
            39.0,
            with(([LEFT_END, FRONT], "the upright at the front left corner")),
        ),
    ]
}

/// The fillet at [`RADIUS`] on `listed`, on `plate`, in each order its edges
/// can be named in: each order with what it laid.
fn laid_in_every_order(plate: &Plate, listed: &[([usize; 2], &str)]) -> LaidInEachOrder {
    every_order(listed.len())
        .into_iter()
        .map(|order| {
            let names: Vec<EdgeName> = order
                .iter()
                .map(|&edge| {
                    let [one, other] = listed[edge].0;
                    edge_between(&plate.part, one, other)
                })
                .collect();
            let laid = plate.part.fillet_edges(&names, RADIUS);
            (order, laid)
        })
        .collect()
}

/// What the fillet at [`RADIUS`] on `listed`, named in `order`, on `plate`, is
/// called.
fn called_on(plate: &Plate, listed: &[([usize; 2], &str)], order: &[usize]) -> String {
    let called: Vec<&str> = order.iter().map(|&edge| listed[edge].1).collect();
    format!(
        "the fillet at {RADIUS} on {}, on {}",
        called.join(", then "),
        plate.called
    )
}

#[test]
fn a_fillet_on_the_point_s_back_edges_and_the_uprights_at_its_front_shoulder_and_its_tip_is_declined_in_every_order_or_built_as_one_body_in_every_order()
 {
    let lists = lists_main_declined_and_the_branch_splits();
    let plates: Vec<Plate> = (lists.iter())
        .map(|(x, _)| Plate::pointed(*x, DVec3::ZERO))
        .collect();
    let laid: Vec<LaidInEachOrder> = (lists.iter())
        .zip(&plates)
        .map(|((_, listed), plate)| laid_in_every_order(plate, listed))
        .collect();
    let split: Vec<String> = (lists.iter())
        .zip(&plates)
        .zip(&laid)
        .filter_map(|(((_, listed), plate), laid)| {
            let mut declined: BTreeMap<String, usize> = BTreeMap::new();
            for (_, outcome) in laid {
                if let Err(reason) = outcome {
                    *declined.entry(format!("{reason:?}")).or_insert(0) += 1;
                }
            }
            let refused: usize = declined.values().sum();
            let built = laid.len() - refused;
            (refused > 0 && built > 0).then(|| {
                let first_declined = laid
                    .iter()
                    .find(|(_, outcome)| outcome.is_err())
                    .map(|(order, _)| called_on(plate, listed, order))
                    .unwrap_or_default();
                format!(
                    "on {}: built in {built} of the {} orders, declined in {refused}, {declined:?}; \
                     declined, for one: {first_declined}",
                    plate.called,
                    laid.len()
                )
            })
        })
        .collect();
    assert!(
        split.is_empty(),
        "the fillet at {RADIUS} on a list is declined in every order or built in every order \
         (#822); split:\n{}",
        split.join("\n")
    );

    for (((_, listed), plate), laid) in lists.iter().zip(&plates).zip(&laid) {
        let start = plate.part.faces_end();
        let built: Vec<(&Vec<usize>, &Filleted)> = (laid.iter())
            .filter_map(|(order, outcome)| outcome.as_ref().ok().map(|filleted| (order, filleted)))
            .collect();
        let Some(&(reference_order, reference)) = built.first() else {
            continue;
        };
        for &(order, filleted) in &built {
            let what = called_on(plate, listed, order);
            let body = &filleted.body;
            assert!(
                body.is_exact(),
                "{what}: the exact kernel computed the body"
            );
            let triangles = body.triangles();
            assert_eq!(closed(&triangles), Ok(()), "{what}");
            assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
            let enclosed = enclosed(&triangles);
            assert!(
                (enclosed - body.volume()).abs() <= DRAWN_ROUGHLY * body.volume(),
                "{what}: its triangles enclose {enclosed}, where the body holds {}",
                body.volume()
            );
            assert!(
                (filleted.taken - reference.taken).abs() < PLACE,
                "{what}: takes {}, where the first order built takes {}",
                filleted.taken,
                reference.taken
            );
            let otherwise =
                met_otherwise(start, order, body, reference_order, &reference.body, &[]);
            assert!(
                otherwise.is_empty(),
                "{what}: the body is the one the first order built lays, its faces meeting \
                 alike; not so:\n{}",
                otherwise.join("\n")
            );
            same_body_as(plate, body, &reference.body, &what);
        }
    }
}

/// The plate pointed at both ends, top (0, 3), (3, 0), (30, 0), (33, 3),
/// (30, 6), (3, 6), its six top edges listed from the front round to the
/// left point's front edge, its crowns one radius in from both tips' walls.
fn plate_pointed_at_both_ends() -> Plate {
    Plate::raised(
        "the plate pointed at both ends, its tips at (0, 3) and (33, 3)",
        vec![
            DVec2::new(0.0, 3.0),
            DVec2::new(3.0, 0.0),
            DVec2::new(30.0, 0.0),
            DVec2::new(33.0, 3.0),
            DVec2::new(30.0, 6.0),
            DVec2::new(3.0, 6.0),
        ],
        &[
            (1, "the top's front edge"),
            (2, "the right point's front edge"),
            (3, "the right point's back edge"),
            (4, "the top's back edge"),
            (5, "the left point's back edge"),
            (0, "the left point's front edge"),
        ],
        [1, 4],
        vec![
            DVec3::new(3.0 * SQRT_2, 3.0, 10.0),
            DVec3::new(33.0 - 3.0 * SQRT_2, 3.0, 10.0),
        ],
    )
}

#[test]
fn a_fillet_on_a_full_round_pointed_at_both_ends_mitres_each_point_round_up_to_its_end_s_crown_whatever_the_order()
 {
    let plate = plate_pointed_at_both_ends();
    the_shares_give(
        &plate,
        1224.0 + 72.0 * SQRT_2 + (66.0 - 12.0 * SQRT_2) * 9.0 * PI / 4.0,
    );
    lays_one_mitred_body_in_each_order(&[plate], each_end_in_every_order);
}

/// The plate pointed at (33, 3) and square at its left end, its five top
/// edges listed from the front round to the left end's, its crowns one radius
/// in from the left end and from both of the tip's walls.
fn plate_pointed_at_one_end_and_square_at_the_other() -> Plate {
    Plate::raised(
        "the plate pointed at (33, 3), its left end square",
        vec![
            DVec2::ZERO,
            DVec2::new(LENGTH, 0.0),
            DVec2::new(33.0, 3.0),
            DVec2::new(LENGTH, WIDTH),
            DVec2::new(0.0, WIDTH),
        ],
        &[
            (0, "the top's front edge"),
            (1, "the point's front edge"),
            (2, "the point's back edge"),
            (3, "the top's back edge"),
            (4, "the top's left edge"),
        ],
        [0, 3],
        vec![
            DVec3::new(3.0, 3.0, 10.0),
            DVec3::new(33.0 - 3.0 * SQRT_2, 3.0, 10.0),
        ],
    )
}

#[test]
fn a_fillet_on_a_full_round_pointed_at_one_end_and_square_at_the_other_mitres_each_end_s_rounds_up_to_its_crown_whatever_the_order()
 {
    let plate = plate_pointed_at_one_end_and_square_at_the_other();
    the_shares_give(
        &plate,
        1341.0 + 36.0 * SQRT_2 + (60.0 - 6.0 * SQRT_2) * 9.0 * PI / 4.0,
    );
    lays_one_mitred_body_in_each_order(&[plate], every_order);
}

#[test]
fn a_fillet_on_a_full_round_and_the_two_edges_of_a_lopsided_point_tangent_to_one_circle_stops_short_of_the_full_round_whatever_the_order()
 {
    let lopsided = raised(
        Contour::straight(vec![
            DVec2::ZERO,
            DVec2::new(LENGTH, 0.0),
            DVec2::new(98.0 / 3.0, 2.0),
            DVec2::new(31.0, WIDTH),
            DVec2::new(0.0, WIDTH),
        ]),
        HEIGHT,
    );
    stops_short_in_every_order(
        &lopsided,
        &[
            ([TOP, FRONT], "the top's front edge"),
            ([TOP, POINT_FRONT], "the point's front edge"),
            ([TOP, POINT_BACK], "the point's back edge"),
            ([TOP, BACK], "the top's back edge"),
        ],
        2.0,
        "the full round's pair and the two edges of the lopsided point whose tip stands at \
         (98/3, 2), both tangent to the circle of radius 3 about (29, 3), its back 31 long",
    );
}

/// Holds that the fillet at [`RADIUS`] on `listed`'s edges of `part`, each
/// the edge between the two faces numbered, takes `value` and keeps the top in
/// every order, short of a full round, the body exact, closed and uncrossed;
/// `what` says what the list is.
fn stops_short_in_every_order(part: &Body, listed: &[([usize; 2], &str)], value: f64, what: &str) {
    for order in every_order(listed.len()) {
        let names: Vec<EdgeName> = order
            .iter()
            .map(|&edge| {
                let [one, other] = listed[edge].0;
                edge_between(part, one, other)
            })
            .collect();
        let called: Vec<&str> = order.iter().map(|&edge| listed[edge].1).collect();
        let what = format!(
            "the fillet at {RADIUS} on {what}, {}",
            called.join(", then ")
        );
        let filleted = part
            .fillet_edges(&names, RADIUS)
            .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));
        assert!(
            (filleted.asked - RADIUS).abs() < PLACE && (filleted.taken - value).abs() < PLACE,
            "{what}: asked {} and took {}, where the list stops short of the full round at \
             {value}",
            filleted.asked,
            filleted.taken
        );
        let body = &filleted.body;
        assert!(
            body.has_face(TOP),
            "{what}: the top is kept, no full round laid over it"
        );
        assert!(
            body.is_exact(),
            "{what}: the exact kernel computed the body"
        );
        let triangles = body.triangles();
        assert_eq!(closed(&triangles), Ok(()), "{what}");
        assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
    }
}

#[test]
fn a_fillet_on_a_full_round_and_one_edge_of_its_point_alone_stops_short_of_the_full_round_whatever_the_order()
 {
    let plate = Plate::pointed(33.0, DVec3::ZERO);
    stops_short_in_every_order(
        &plate.part,
        &[
            ([TOP, FRONT], "the top's front edge"),
            ([TOP, BACK], "the top's back edge"),
            ([TOP, POINT_FRONT], "the point's front edge"),
        ],
        6.0 - 3.0 * SQRT_2,
        &format!(
            "the full round's pair and the point's front edge alone, on {}",
            plate.called
        ),
    );
}

#[test]
fn a_fillet_on_a_full_round_one_edge_of_its_point_alone_and_its_square_far_end_s_edge_stops_short_of_the_full_round_whatever_the_order()
 {
    let plate = Plate::pointed(33.0, DVec3::ZERO);
    let left_end = 6;
    stops_short_in_every_order(
        &plate.part,
        &[
            ([TOP, FRONT], "the top's front edge"),
            ([TOP, BACK], "the top's back edge"),
            ([TOP, POINT_FRONT], "the point's front edge"),
            ([TOP, left_end], "the top's left edge"),
        ],
        6.0 - 3.0 * SQRT_2,
        &format!(
            "the full round's pair, the point's front edge alone and the edge across the square \
             far end, on {}",
            plate.called
        ),
    );
}

/// The run across the square far end, the plate's left: its wall numbered six.
const FAR_END: usize = 4;

/// #843's V-notched plate, the full round's pair and one of the notch's two
/// top edges named, the other left sharp, the edge across the square far end
/// named or not: the plate, its list the front's, the notch edge's, the
/// back's and the far end's where named; the run of the notch edge named, one
/// for the notch's front, two for its back; and what the arithmetic gives the
/// body, as the module's documentation derives it.
struct OneNotchEdge {
    plate: Plate,
    named: usize,
    volume: f64,
}

impl OneNotchEdge {
    /// The plate notched back to `x` on the middle line, its notch edge on run
    /// `named` listed with the pair, and the far end's edge too where
    /// `far_end` says, holding `volume`.
    fn at(x: f64, named: usize, far_end: bool, volume: f64) -> OneNotchEdge {
        OneNotchEdge::shouldered(x, LENGTH, named, far_end, volume)
    }

    /// The same, the back shoulder standing at `back` along the back rather
    /// than at [`LENGTH`], the mirror of the front's: the notch's tip kept on
    /// the middle line, its two walls no longer mirroring each other.
    fn shouldered(x: f64, back: f64, named: usize, far_end: bool, volume: f64) -> OneNotchEdge {
        let [own, other] = if named == 1 {
            ["front", "back"]
        } else {
            ["back", "front"]
        };
        let notch_edge = format!("the notch's {own} edge");
        let mut edges = vec![
            (0, "the top's front edge"),
            (named, notch_edge.as_str()),
            (3, "the top's back edge"),
        ];
        if far_end {
            edges.push((FAR_END, "the top's left edge"));
        }
        let shoulder = if back == LENGTH {
            String::new()
        } else {
            format!(", its back shoulder at ({back}, {WIDTH})")
        };
        let plate = Plate::raised(
            &format!(
                "the plate notched back to ({x}, {RADIUS}){shoulder}, its notch's {other} edge \
                 sharp"
            ),
            vec![
                DVec2::ZERO,
                DVec2::new(LENGTH, 0.0),
                DVec2::new(x, RADIUS),
                DVec2::new(back, WIDTH),
                DVec2::new(0.0, WIDTH),
            ],
            &edges,
            [0, 3],
            Vec::new(),
        );
        OneNotchEdge {
            plate,
            named,
            volume,
        }
    }

    /// The notch's wall whose top edge the list names.
    fn notch_wall(&self) -> Wall {
        self.plate.wall(self.named)
    }

    /// The notch's other wall, whose top edge is left sharp.
    fn sharp_wall(&self) -> Wall {
        self.plate.wall(3 - self.named)
    }

    /// The shoulder, where the pair's wall meets the named notch wall, seen
    /// from above.
    fn shoulder(&self) -> DVec2 {
        self.plate.corner(if self.named == 1 { 1 } else { 3 })
    }

    /// The notch's bottom, where its two walls meet, seen from above.
    fn bottom(&self) -> DVec2 {
        self.plate.corner(2)
    }

    /// The top of the mitre at the shoulder: where the vertical plane through
    /// the shoulder halving the angle there crosses the sharp wall's plane,
    /// at the height the full round has there.
    fn top_of_the_mitre(&self) -> DVec3 {
        let shoulder = self.shoulder();
        let toward = self.plate.closing(self.named, self.named == 2) - shoulder;
        let sharp = self.sharp_wall();
        let out = sharp.outward().truncate();
        let point = shoulder + toward * (out.dot(sharp.from - shoulder) / out.dot(toward));
        let from_the_pair_s_wall = if self.named == 1 {
            point.y
        } else {
            WIDTH - point.y
        };
        point.extend(
            HEIGHT - RADIUS + (RADIUS * RADIUS - (RADIUS - from_the_pair_s_wall).powi(2)).sqrt(),
        )
    }

    /// The share of the top the notch edge's round is laid over: the triangle
    /// between its wall, the mitre at its shoulder and the sharp wall's plane
    /// carried past the notch's bottom.
    fn notch_share(&self) -> Share {
        let wall = self.notch_wall();
        Share {
            corners: vec![wall.from, wall.to, self.top_of_the_mitre().truncate()],
        }
    }

    /// The share of the far end's round when the list names its edge: #803's
    /// triangle, up to the crown one radius in from the left end and from the
    /// pair's walls.
    fn far_end_share(&self) -> Option<Share> {
        self.plate
            .edge_of(FAR_END)
            .map(|edge| self.plate.share(edge))
    }

    /// How far a point stands inside the plate's outline, seen from above:
    /// its least distance to the outline, negative outside.
    fn inside_the_outline_by(&self, point: DVec3) -> f64 {
        let point = point.truncate();
        let count = self.plate.outline.len();
        let mut crossings = 0;
        let mut least = f64::INFINITY;
        for corner in 0..count {
            let [from, to] = [corner, corner + 1].map(|at| self.plate.corner(at));
            let run = to - from;
            let along = ((point - from).dot(run) / run.length_squared()).clamp(0.0, 1.0);
            least = least.min(point.distance(from + run * along));
            if (from.y > point.y) != (to.y > point.y)
                && point.x < from.x + (point.y - from.y) / run.y * run.x
            {
                crossings += 1;
            }
        }
        if crossings % 2 == 1 { least } else { -least }
    }

    /// Whether the full round shows at a point, seen from above: `clear`
    /// inside the outline, and `clear` off the notch edge's share and the far
    /// end's.
    fn full_round_shows(&self, point: DVec3, clear: f64) -> bool {
        self.inside_the_outline_by(point) >= clear
            && self.notch_share().inside_by(point) <= -clear
            && self
                .far_end_share()
                .is_none_or(|share| share.inside_by(point) <= -clear)
    }

    /// What the booleans leave, apart from the step: the plate less the full
    /// round's prism, the far end's raised whole along its wall when the list
    /// names its edge, and the notch edge's raised along its wall's line,
    /// kept on the shoulder's side of the sharp wall's plane.
    fn by_booleans(&self) -> f64 {
        self.by_booleans_with(false)
    }

    /// What the booleans leave as [`OneNotchEdge::by_booleans`] says, the
    /// upright at the front left corner, (0, 0), named too where `upright`
    /// says: its round's prism raised whole up the plate cut away as well, and
    /// the two convex rounds meeting it there, the front's and the far end's
    /// unless both are named, crossing on the ellipse where they meet.
    fn by_booleans_with(&self, upright: bool) -> f64 {
        let plate = &self.plate;
        let mut cut = plate
            .part
            .difference(&full_round_tool(plate))
            .expect("the full round's prism cuts the plate");
        if plate.edge_of(FAR_END).is_some() {
            let prism = plate.wall(FAR_END).tool(&cut);
            cut = cut
                .difference(&prism)
                .expect("the far end's prism cuts the plate");
        }
        if upright {
            let prism = upright_tool_at(&cut, DVec2::ZERO, DVec2::NEG_Y, DVec2::X);
            cut = cut
                .difference(&prism)
                .expect("the upright's prism cuts the plate");
        }
        let sharp = self.sharp_wall();
        let inward = -sharp.outward();
        let prism = self
            .notch_wall()
            .tool(&cut)
            .behind(inward, inward.dot(sharp.from.extend(0.0)));
        cut.difference(&prism)
            .expect("the notch edge's prism cuts the plate")
            .volume()
    }
}

/// What the plate notched back to (27, 3) holds once the pair and one notch
/// edge are filleted at [`RADIUS`], the module's documentation deriving it.
fn one_notch_edge_on_the_deeper_notch() -> f64 {
    1197.0 + 243.0 * PI / 2.0 - 13.5 * (1.0 + SQRT_2) * (SQRT_2 - 1.0).acos()
        + (31.5 + 18.0 * SQRT_2) * (2.0 * SQRT_2 - 2.0).sqrt()
}

/// What the plate notched back to (28, 3) holds likewise.
fn one_notch_edge_on_the_shallower_notch() -> f64 {
    let root = 13f64.sqrt();
    1218.0 + 126.0 * PI - 9.0 / 8.0 * (13.0 + 4.0 * root) * ((4.0 * root - 13.0) / 3.0).acos()
        + (71.0 / 8.0 + 2.0 * root) * (104.0 * root - 368.0).sqrt()
}

/// What naming the far end's edge too takes off: #803's square end,
/// `πr³/2 − 4r³/3`.
fn the_far_end_takes() -> f64 {
    PI * RADIUS.powi(3) / 2.0 - 4.0 * RADIUS.powi(3) / 3.0
}

/// Holds that the fillet at [`RADIUS`] on the case's listed edges, named in
/// `order` and laid as `filleted`, rounds the notch edge up to the sharp
/// wall's plane and ends the full round flush on that wall: the value taken
/// whole; the body exact, closed, uncrossed and drawn, holding what the
/// arithmetic gives; the top gone, the full round one face answering to both
/// its edges' ranks and every other round to its own, no patch laid; each
/// round drawn on its own surface over its own share and met there from
/// outside; the full round and the notch edge's round meeting on the mitre at
/// the shoulder only, up to its top, one vertex there with the sharp wall;
/// the far end, named, mitred against the full round up to its crown; the
/// sharp wall flat, grown past the notch's bottom by the notch round's end, at
/// its corners; every named edge's wall set back to z = 7; and every face
/// meeting the faces it bounds by one edge each, the far end's round the full
/// round across two mitres.
fn rounds_one_notch_edge_and_ends_flush_on_the_other_s_wall(
    case: &OneNotchEdge,
    order: &[usize],
    filleted: &Filleted,
    what: &str,
) {
    let r = RADIUS;
    let plate = &case.plate;
    let part = &plate.part;
    let start = part.faces_end();
    let count = plate.edges.len();
    let rank_of = |run: usize| {
        let edge = plate.edge_of(run).expect("the run's edge is listed");
        (start
            + order
                .iter()
                .position(|&named| named == edge)
                .expect("every edge is named")) as u32
    };
    let mut full: Vec<usize> = [0, 3].map(|run| rank_of(run) as usize).to_vec();
    full.sort();
    let notch = rank_of(case.named);
    let far = plate.edge_of(FAR_END).map(|_| rank_of(FAR_END));
    let notch_wall = case.notch_wall();
    let sharp = case.sharp_wall();
    let share = case.notch_share();
    let notch_round = notch_wall.round_over(&share);
    let far_share = case.far_end_share();
    let far_round = far_share
        .as_ref()
        .map(|share| plate.wall(FAR_END).round_over(share));
    let pair_rounds = [0, 3].map(|run| {
        let wall = plate.wall(run);
        let whole = Share {
            corners: vec![wall.from, wall.to],
        };
        wall.round_over(&whole)
    });
    let top_of_the_mitre = case.top_of_the_mitre();
    let shoulder = case.shoulder().extend(HEIGHT - r);

    taken_as_asked(filleted.asked, filleted.taken, r, what);
    let body = &filleted.body;
    let area: f64 = pair_rounds
        .iter()
        .chain([&notch_round])
        .chain(far_round.as_ref())
        .map(Round::area)
        .sum();
    sound_drawn_within(body, case.volume, DRAWN * reach_of(part) * area, what);

    assert!(
        !body.has_face(TOP),
        "{what}: the top is gone, the full round over it"
    );
    let mut kept_and_laid = numbers(part);
    kept_and_laid.remove(&TOP);
    kept_and_laid.extend(start..start + count);
    assert_eq!(
        numbers(body),
        kept_and_laid,
        "{what}: every face of the plate but its top, the full round answering to both its \
         edges' ranks and every other round to its own, and no patch laid"
    );
    assert_eq!(
        body.faces_end(),
        start + count,
        "{what}: the next step numbers its faces past the {count} the list gave its edges"
    );
    one_curved_face_answers_to(body, &full, &format!("{what}: the full round"));
    for (number, which) in [
        (Some(notch), "the notch edge's round"),
        (far, "the far end's round"),
    ] {
        if let Some(number) = number {
            assert!(
                !body.is_flat(number as usize) && body.plane_of(number as usize).is_none(),
                "{what}: {which}, face {number}, is curved, and offers no plane to draw on"
            );
        }
    }

    let drawn_of =
        |number: u32| -> Vec<DVec3> { body.triangles_of(number as usize).flatten().collect() };
    let [full_drawn, notch_drawn] = [full[0] as u32, notch].map(drawn_of);
    assert!(!full_drawn.is_empty(), "{what}: the full round is drawn");
    for &point in &full_drawn {
        assert!(
            pair_rounds.iter().any(|round| round.holds(point))
                && case.full_round_shows(point, -PLACE),
            "{what}: the full round is drawn through {point}, off its half cylinder over the \
             plate, beside the other rounds' shares"
        );
    }
    assert!(
        !notch_drawn.is_empty(),
        "{what}: the notch edge's round is drawn"
    );
    for &point in &notch_drawn {
        assert!(
            notch_round.holds(point) && share.inside_by(point) >= -PLACE,
            "{what}: the notch edge's round is drawn through {point}, off its quarter cylinder \
             over the triangle between its wall, the mitre at its shoulder and the sharp wall's \
             plane"
        );
    }
    for round in &pair_rounds {
        met_from_outside_where(
            body,
            full[0],
            round,
            |aim| case.full_round_shows(aim, CLEAR_OF_THE_MITRE),
            &format!("{what}: the full round, clear of the other rounds and of the walls"),
        );
    }
    met_from_outside_where(
        body,
        notch as usize,
        &notch_round,
        |aim| share.inside_by(aim) > CLEAR_OF_THE_MITRE,
        &format!("{what}: the notch edge's round, clear of its triangle's sides"),
    );

    let at_the_shoulder = Mitre {
        edges: [0, 0],
        corner: case.shoulder(),
        crown: top_of_the_mitre,
        called: format!("the shoulder {}", case.shoulder()),
    };
    for (point, at) in [
        (shoulder, "the shoulder"),
        (top_of_the_mitre, "the top of the mitre"),
    ] {
        for (drawn, which) in [
            (&full_drawn, "the full round"),
            (&notch_drawn, "the notch edge's round"),
        ] {
            assert!(
                drawn_through(drawn, point),
                "{what}: {which} is drawn up to {at}, {point}, where the mitre at the shoulder \
                 ends"
            );
        }
    }
    for &point in full_drawn
        .iter()
        .filter(|&&point| drawn_through(&notch_drawn, point))
    {
        assert!(
            at_the_shoulder.off(point) < PLACE,
            "{what}: the full round and the notch edge's round meet at {point}, off the vertical \
             plane through the shoulder and the top of the mitre"
        );
    }
    let the_mitre_s_top = sides_answering(&[&full, &[notch as usize], &[sharp.number]]);
    assert_eq!(
        body.vertex_names()
            .into_iter()
            .filter(|vertex| vertex.faces == the_mitre_s_top)
            .count(),
        1,
        "{what}: the full round, the notch edge's round and the sharp wall meet at one vertex, \
         the top of the mitre {top_of_the_mitre}"
    );

    if let (Some(far), Some(far_share), Some(far_round)) = (far, &far_share, &far_round) {
        let far_drawn = drawn_of(far);
        assert!(
            !far_drawn.is_empty(),
            "{what}: the far end's round is drawn"
        );
        for &point in &far_drawn {
            assert!(
                far_round.holds(point) && far_share.inside_by(point) >= -PLACE,
                "{what}: the far end's round is drawn through {point}, off its quarter cylinder \
                 over its share"
            );
        }
        met_from_outside_where(
            body,
            far as usize,
            far_round,
            |aim| far_share.inside_by(aim) > CLEAR_OF_THE_MITRE,
            &format!("{what}: the far end's round, clear of its mitres"),
        );
        let crown = DVec3::new(r, r, HEIGHT);
        let mitres = [0, 4].map(|corner| Mitre {
            edges: [0, 0],
            corner: plate.corner(corner),
            crown,
            called: format!("the corner {}", plate.corner(corner)),
        });
        for mitre in &mitres {
            for point in [mitre.corner.extend(HEIGHT - r), crown] {
                for (drawn, which) in [
                    (&full_drawn, "the full round"),
                    (&far_drawn, "the far end's round"),
                ] {
                    assert!(
                        drawn_through(drawn, point),
                        "{what}: {which} is drawn up to {point}, an end of the mitre at {}",
                        mitre.called
                    );
                }
            }
        }
        for &point in full_drawn
            .iter()
            .filter(|&&point| drawn_through(&far_drawn, point))
        {
            assert!(
                mitres.iter().any(|mitre| mitre.off(point) < PLACE),
                "{what}: the full round and the far end's round meet at {point}, off both mitres \
                 at the far end"
            );
        }
        let at_the_crown = sides_answering(&[&full, &[far as usize]]);
        assert_eq!(
            body.vertex_names()
                .into_iter()
                .filter(|vertex| vertex.faces == at_the_crown)
                .count(),
            1,
            "{what}: the full round and the far end's round meet at one vertex, the crown {crown}"
        );
    }

    let far_end_wall = 2 + FAR_END;
    let mut full_meets: Vec<Vec<usize>> = vec![
        vec![FRONT],
        vec![BACK],
        vec![notch as usize],
        vec![sharp.number],
    ];
    match far {
        Some(far) => full_meets.extend([vec![far as usize], vec![far as usize]]),
        None => full_meets.push(vec![far_end_wall]),
    }
    let full_meets: Vec<&[usize]> = full_meets.iter().map(Vec::as_slice).collect();
    assert_eq!(
        sides_met_by(body, &full),
        sides_answering(&full_meets),
        "{what}: the full round meets the front and the back along their feet, the far end's \
         wall or its round across both mitres there, the notch edge's round along the mitre and \
         the sharp wall along its top, by one edge each"
    );
    assert_eq!(
        sides_met_by(body, &[notch as usize]),
        sides_answering(&[&[notch_wall.number], &full, &[sharp.number]]),
        "{what}: the notch edge's round meets its wall along its foot, the full round along the \
         mitre and the sharp wall along its end, by one edge each"
    );
    if let Some(far) = far {
        assert_eq!(
            sides_met_by(body, &[far as usize]),
            sides_answering(&[&[far_end_wall], &full, &full]),
            "{what}: the far end's round meets its wall along its foot and the full round along \
             both mitres, by one edge each"
        );
    }

    faces_toward(
        body,
        sharp.number,
        sharp.outward(),
        &format!("{what}: the sharp wall"),
    );
    let far_shoulder = if case.named == 1 {
        sharp.to
    } else {
        sharp.from
    };
    let bottom = case.bottom();
    let corners = [
        bottom.extend(0.0),
        far_shoulder.extend(0.0),
        far_shoulder.extend(HEIGHT - r),
        top_of_the_mitre,
        bottom.extend(HEIGHT - r),
    ];
    let outline = body
        .plane_of(sharp.number)
        .unwrap_or_else(|| panic!("{what}: the body offers no plane on the sharp wall"))
        .corners;
    for corner in corners {
        assert!(
            drawn_through(&outline, corner),
            "{what}: the sharp wall has a corner at {corner}, at an end of it on the floor or at \
             z = 7, or at the top of the mitre; its outline runs through {outline:?}"
        );
    }
    for &point in &outline {
        assert!(
            drawn_through(&corners, point)
                || pair_rounds.iter().any(|round| round.holds(point))
                || notch_round.holds(point),
            "{what}: the sharp wall's outline runs through {point}, neither at one of its corners \
             {corners:?} nor along its top on the full round nor along the notch edge's round's \
             end: grown past the notch's bottom by that end and up to the full round, no further"
        );
    }
    let [before, after] = plate.runs_beside(3 - case.named).map(|run| 2 + run);
    assert_eq!(
        sides_met_by(body, &[sharp.number]),
        sides_answering(&[&[FLOOR], &[before], &[after], &full, &[notch as usize]]),
        "{what}: the sharp wall meets the floor, the walls at its two ends along its uprights, \
         the full round along its top and the notch edge's round along that round's end, by one \
         edge each"
    );
    for (run, laid) in [
        (0, full.clone()),
        (case.named, vec![notch as usize]),
        (3, full.clone()),
    ]
    .into_iter()
    .chain(far.map(|far| (FAR_END, vec![far as usize])))
    {
        let wall = plate.wall(run);
        corners_are(
            body,
            wall.number,
            &[
                wall.from.extend(0.0),
                wall.to.extend(0.0),
                wall.to.extend(HEIGHT - r),
                wall.from.extend(HEIGHT - r),
            ],
            &format!(
                "{what}: the wall under {}, set back by the radius from the top",
                wall.called
            ),
        );
        let [before, after] = plate.runs_beside(run).map(|run| 2 + run);
        assert_eq!(
            sides_met_by(body, &[wall.number]),
            sides_answering(&[&[FLOOR], &[before], &[after], &laid]),
            "{what}: the wall under {} meets the floor, the walls on either side along its \
             uprights, and its round along its top",
            wall.called
        );
    }
    if far.is_none() {
        assert_eq!(
            sides_met_by(body, &[far_end_wall]),
            sides_answering(&[&[FLOOR], &[FRONT], &[BACK], &full]),
            "{what}: the far end's wall meets the floor, the front and the back along its \
             uprights, and the full round along its top"
        );
    }
}

/// Holds, for each case, that the booleans give the matter the arithmetic
/// does, and that the fillet at [`RADIUS`] on its listed edges lays in every
/// order the body [`rounds_one_notch_edge_and_ends_flush_on_the_other_s_wall`]
/// holds, the same in every order: none declined.
fn rounds_one_notch_edge_in_every_order(cases: &[OneNotchEdge]) {
    for case in cases {
        let plate = &case.plate;
        let by_booleans = case.by_booleans();
        assert!(
            (by_booleans - case.volume).abs() <= EXACT * case.volume,
            "{}: the booleans leave {by_booleans}, where arithmetic gives {}",
            plate.called,
            case.volume
        );
        let start = plate.part.faces_end();
        let mut laid: Vec<(Vec<usize>, String, Filleted)> = Vec::new();
        let mut declined: Vec<String> = Vec::new();
        for order in every_order(plate.edges.len()) {
            let what = plate.called("fillet", &order);
            match plate.filleted(&order) {
                Ok(filleted) => laid.push((order, what, filleted)),
                Err(reason) => declined.push(format!("{what}: declined, {reason:?}")),
            }
        }
        assert!(
            declined.is_empty(),
            "the fillet at {RADIUS} on a full round and one edge of its V-notched end, the \
             other left sharp, is built whatever the order; declined:\n{}",
            declined.join("\n")
        );
        let (reference_order, _, reference) = &laid[0];
        for (order, what, filleted) in &laid {
            rounds_one_notch_edge_and_ends_flush_on_the_other_s_wall(case, order, filleted, what);
            let otherwise = met_otherwise(
                start,
                order,
                &filleted.body,
                reference_order,
                &reference.body,
                &[],
            );
            assert!(
                otherwise.is_empty(),
                "{what}: its faces meet otherwise than in the listed order:\n  {}",
                otherwise.join("\n  ")
            );
            same_body_as(plate, &filleted.body, &reference.body, what);
        }
    }
}

#[test]
fn a_fillet_on_a_full_round_and_the_front_edge_of_its_v_notched_end_rounds_that_edge_and_ends_flush_on_the_sharp_back_notch_wall_whatever_the_order()
 {
    rounds_one_notch_edge_in_every_order(&[OneNotchEdge::at(
        27.0,
        1,
        false,
        one_notch_edge_on_the_deeper_notch(),
    )]);
}

#[test]
fn a_fillet_on_a_full_round_the_front_edge_of_its_v_notched_end_and_its_square_far_end_s_edge_ends_flush_on_the_sharp_back_notch_wall_whatever_the_order()
 {
    rounds_one_notch_edge_in_every_order(&[OneNotchEdge::at(
        27.0,
        1,
        true,
        one_notch_edge_on_the_deeper_notch() - the_far_end_takes(),
    )]);
}

#[test]
fn a_fillet_on_a_full_round_and_the_back_edge_of_its_v_notched_end_alone_or_with_its_square_far_end_s_edge_ends_flush_on_the_sharp_front_notch_wall_whatever_the_order()
 {
    rounds_one_notch_edge_in_every_order(&[
        OneNotchEdge::at(27.0, 2, false, one_notch_edge_on_the_deeper_notch()),
        OneNotchEdge::at(
            27.0,
            2,
            true,
            one_notch_edge_on_the_deeper_notch() - the_far_end_takes(),
        ),
    ]);
}

#[test]
fn a_fillet_on_a_full_round_and_the_front_edge_of_a_shallower_v_notch_alone_or_with_its_square_far_end_s_edge_ends_flush_on_the_sharp_back_notch_wall_whatever_the_order()
 {
    rounds_one_notch_edge_in_every_order(&[
        OneNotchEdge::at(28.0, 1, false, one_notch_edge_on_the_shallower_notch()),
        OneNotchEdge::at(
            28.0,
            1,
            true,
            one_notch_edge_on_the_shallower_notch() - the_far_end_takes(),
        ),
    ]);
}

/// A list on a notch whose shoulders do not mirror, the tip on the middle line
/// at (27, 3) and the back shoulder moved along the back: the case, its top
/// edges listed as [`OneNotchEdge`] lists them, and whether the upright at the
/// front left corner, (0, 0), is named after them.
struct UnevenList {
    case: OneNotchEdge,
    upright: bool,
}

impl UnevenList {
    /// The list on the notch whose back shoulder stands at (`back`, 6), its
    /// notch edge on run `named`, the far end's edge named where `far_end`
    /// says and the upright at (0, 0) where `upright` says.
    fn at(back: f64, named: usize, far_end: bool, upright: bool) -> UnevenList {
        UnevenList {
            case: OneNotchEdge::shouldered(27.0, back, named, far_end, f64::NAN),
            upright,
        }
    }

    /// How many edges the list names.
    fn count(&self) -> usize {
        self.case.plate.edges.len() + usize::from(self.upright)
    }

    /// The edges' names in `order`, the upright last of the list's indices.
    fn names(&self, order: &[usize]) -> Vec<EdgeName> {
        let plate = &self.case.plate;
        let mut names = plate.names(&(0..plate.edges.len()).collect::<Vec<usize>>());
        if self.upright {
            names.push(edge_between(&plate.part, LEFT_END, FRONT));
        }
        order.iter().map(|&edge| names[edge].clone()).collect()
    }

    /// What the fillet at [`RADIUS`] on the edges named in `order` is called.
    fn called(&self, order: &[usize]) -> String {
        let plate = &self.case.plate;
        let called: Vec<&str> = order
            .iter()
            .map(|&edge| {
                plate
                    .edges
                    .get(edge)
                    .map_or("the upright at (0, 0)", |(_, called)| called.as_str())
            })
            .collect();
        format!(
            "the fillet at {RADIUS} on {}, on {}",
            called.join(", then "),
            plate.called
        )
    }

    /// The fillet at [`RADIUS`] in every order the list's edges can be named
    /// in: each order with what it laid.
    fn laid_in_every_order(&self) -> LaidInEachOrder {
        every_order(self.count())
            .into_iter()
            .map(|order| {
                let laid = self
                    .case
                    .plate
                    .part
                    .fillet_edges(&self.names(&order), RADIUS);
                (order, laid)
            })
            .collect()
    }

    /// Holds that every order `laid` built took the value whole and laid one
    /// body, the one the first built lays — exact, closed, uncrossed, holding
    /// what the booleans leave, its triangles enclosing that within two
    /// thousandths, its faces meeting alike and the plate's flat faces at the
    /// same corners.
    fn lays_one_body_holding_what_the_booleans_leave(&self, laid: &LaidInEachOrder) {
        let plate = &self.case.plate;
        let start = plate.part.faces_end();
        let built: Vec<(&Vec<usize>, &Filleted)> = (laid.iter())
            .filter_map(|(order, outcome)| outcome.as_ref().ok().map(|filleted| (order, filleted)))
            .collect();
        let Some(&(reference_order, reference)) = built.first() else {
            return;
        };
        let by_booleans = self.case.by_booleans_with(self.upright);
        for &(order, filleted) in &built {
            let what = self.called(order);
            taken_as_asked(filleted.asked, filleted.taken, RADIUS, &what);
            let body = &filleted.body;
            assert!(
                body.is_exact(),
                "{what}: the exact kernel computed the body"
            );
            let triangles = body.triangles();
            assert_eq!(closed(&triangles), Ok(()), "{what}");
            assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
            assert!(
                (body.volume() - by_booleans).abs() <= EXACT * by_booleans,
                "{what}: the body holds {}, where the booleans leave {by_booleans}: the plate less \
                 the full round's prism, the far end's and the upright's where named, and the \
                 notch edge's, kept on the shoulder's side of the sharp wall's plane",
                body.volume()
            );
            let enclosed = enclosed(&triangles);
            assert!(
                (enclosed - by_booleans).abs() <= DRAWN_ROUGHLY * by_booleans,
                "{what}: its triangles enclose {enclosed}, where the booleans leave {by_booleans}"
            );
            let otherwise =
                met_otherwise(start, order, body, reference_order, &reference.body, &[]);
            assert!(
                otherwise.is_empty(),
                "{what}: the body is the one the first order built lays, its faces meeting \
                 alike; not so:\n{}",
                otherwise.join("\n")
            );
            same_body_as(plate, body, &reference.body, &what);
        }
    }

    /// The list alone, with the far end's edge, and with the upright at
    /// (0, 0), on the notch whose back shoulder stands at (`back`, 6), its
    /// notch edge on run `named`. Both at once close the corner at (0, 0)
    /// with #699's piece of sphere, which the booleans here do not lay.
    fn each_way(back: f64, named: usize) -> [UnevenList; 3] {
        [(false, false), (true, false), (false, true)]
            .map(|(far_end, upright)| UnevenList::at(back, named, far_end, upright))
    }
}

/// The notches whose shoulders do not mirror that the fillet on the pair and
/// one notch edge builds in every order since #917's review: the back shoulder
/// at (25, 6) and (26, 6) with the back notch edge, which the review found
/// split, at (28, 6) with the front one, split too, and at (29, 6) and
/// (31, 6) with either, built in every order before.
const BUILT_ON_SHOULDERS_THAT_DO_NOT_MIRROR: [(f64, usize); 7] = [
    (25.0, 2),
    (26.0, 2),
    (28.0, 1),
    (29.0, 1),
    (29.0, 2),
    (31.0, 1),
    (31.0, 2),
];

#[test]
fn a_fillet_on_a_full_round_and_one_edge_of_a_v_notch_whose_shoulders_do_not_mirror_alone_with_the_far_end_s_edge_or_with_the_upright_at_its_front_left_corner_lays_one_body_in_every_order()
 {
    for (back, named) in BUILT_ON_SHOULDERS_THAT_DO_NOT_MIRROR {
        for list in UnevenList::each_way(back, named) {
            let laid = list.laid_in_every_order();
            let declined: Vec<String> = (laid.iter())
                .filter_map(|(order, outcome)| {
                    (outcome.as_ref().err())
                        .map(|reason| format!("{}: declined, {reason:?}", list.called(order)))
                })
                .collect();
            assert!(
                declined.is_empty(),
                "the fillet at {RADIUS} on a full round and one edge of a V-notch whose \
                 shoulders do not mirror is built in every order; declined:\n{}",
                declined.join("\n")
            );
            list.lays_one_body_holding_what_the_booleans_leave(&laid);
        }
    }
}

#[test]
fn a_fillet_on_a_full_round_and_one_edge_of_a_v_notch_whose_shoulders_do_not_mirror_is_declined_in_every_order_or_built_as_one_body_in_every_order()
 {
    for list in UnevenList::each_way(26.0, 1) {
        let laid = list.laid_in_every_order();
        let declined = laid.iter().filter(|(_, outcome)| outcome.is_err()).count();
        let built = laid.len() - declined;
        assert!(
            declined == 0 || built == 0,
            "the fillet at {RADIUS} on a full round and one edge of a V-notch whose shoulders \
             do not mirror is declined in every order or built in every order (#822); on {}, \
             built in {built} of the {} orders, declined in {declined}:\n{}",
            list.case.plate.called,
            laid.len(),
            (laid.iter())
                .map(|(order, outcome)| format!(
                    "{}: {}",
                    list.called(order),
                    match outcome {
                        Ok(filleted) => format!("built, {}", filleted.body.volume()),
                        Err(reason) => format!("declined, {reason:?}"),
                    }
                ))
                .collect::<Vec<String>>()
                .join("\n")
        );
        list.lays_one_body_holding_what_the_booleans_leave(&laid);
    }
}

#[cfg(feature = "campaigns")]
mod campaign {
    use super::*;

    #[test]
    #[ignore = "a campaign, run by hand: see the head of this file"]
    fn a_fillet_on_a_full_round_pointed_at_both_ends_mitres_each_point_round_up_to_its_end_s_crown_in_each_of_the_720_orders_of_its_six_edges()
     {
        lays_one_mitred_body_in_each_order(&[plate_pointed_at_both_ends()], every_order);
    }

    /// Every order of a list whose edges fall into `blocks`, each block's edges
    /// named together, as listed or reversed.
    fn blocks_in_every_order(blocks: &[&[usize]]) -> Vec<Vec<usize>> {
        let mut orders: BTreeSet<Vec<usize>> = BTreeSet::new();
        for arrangement in every_order(blocks.len()) {
            for reversed in 0..1usize << blocks.len() {
                orders.insert(
                    arrangement
                        .iter()
                        .flat_map(|&block| {
                            let edges = blocks[block].iter().copied();
                            if reversed >> block & 1 == 1 {
                                edges.rev().collect::<Vec<usize>>()
                            } else {
                                edges.collect()
                            }
                        })
                        .collect(),
                );
            }
        }
        orders.into_iter().collect()
    }

    #[test]
    #[ignore = "a campaign, run by hand: see the head of this file"]
    fn a_fillet_on_a_full_round_along_the_floor_the_two_edges_of_its_pointed_end_and_the_upright_at_its_tip_closes_the_tip_with_a_piece_of_sphere_in_each_of_the_120_orders_of_its_five_edges()
     {
        let (closing, volume) = the_tip_along_the_floor();
        closes_each_tip_in_each_order(&closing, volume, &every_order(5));
    }

    #[test]
    #[ignore = "a campaign, run by hand: see the head of this file"]
    fn a_fillet_on_a_full_round_pointed_at_both_ends_and_the_upright_at_each_tip_closes_each_tip_with_a_piece_of_sphere_in_each_of_the_96_orders_of_its_blocks()
     {
        let (closing, volume) = both_tips_closed();
        closes_each_tip_in_each_order(&closing, volume, &blocks_in_every_order(&BOTH_TIPS_BLOCKS));
    }

    #[test]
    #[ignore = "a campaign, run by hand: see the head of this file"]
    fn a_fillet_on_a_full_round_pointed_at_both_ends_and_the_upright_at_one_tip_closes_that_tip_with_a_piece_of_sphere_and_mitres_the_other_in_each_of_the_96_orders_of_its_blocks()
     {
        let (closing, volume) = the_right_tip_closed();
        closes_each_tip_in_each_order(&closing, volume, &blocks_in_every_order(&RIGHT_TIP_BLOCKS));
    }

    #[test]
    #[ignore = "a campaign, run by hand: see the head of this file"]
    fn a_fillet_on_a_full_round_pointed_at_one_end_square_at_the_other_its_edge_there_and_the_upright_at_the_tip_closes_the_tip_with_a_piece_of_sphere_in_each_of_the_720_orders_of_its_six_edges()
     {
        let (closing, volume) = the_square_ended_plate_s_tip_closed();
        closes_each_tip_in_each_order(&closing, volume, &every_order(6));
    }

    #[test]
    #[ignore = "a campaign, run by hand: see the head of this file"]
    fn a_fillet_on_a_full_round_the_two_edges_of_its_pointed_end_and_the_upright_at_both_shoulders_closes_each_shoulder_with_a_piece_of_sphere_in_each_of_the_720_orders_of_its_six_edges()
     {
        let (closing, volume) = the_point_s_shoulders_closed(&[FRONT_SHOULDER, BACK_SHOULDER]);
        closes_each_shoulder_in_each_order(&closing, volume, &every_order(6));
    }

    #[test]
    #[ignore = "a campaign, run by hand: see the head of this file"]
    fn a_fillet_on_a_full_round_the_two_edges_of_a_sharper_or_a_blunter_point_and_the_upright_at_either_shoulder_or_both_closes_each_shoulder_with_a_piece_of_sphere_in_each_of_their_orders()
     {
        for point in [
            the_sharper_point_s_shoulders_closed,
            the_blunter_point_s_shoulders_closed,
        ] {
            for shoulders in SHOULDERS {
                let (closing, volume) = point(shoulders);
                closes_each_shoulder_in_each_order(
                    &closing,
                    volume,
                    &every_order(closing.listed.len()),
                );
            }
        }
    }
    #[test]
    #[ignore = "a campaign, run by hand: see the head of this file"]
    fn a_fillet_on_a_full_round_the_two_edges_of_a_pointed_end_and_the_uprights_at_its_tip_and_at_one_shoulder_closes_both_on_one_piece_of_sphere_in_each_of_the_720_orders_of_its_six_edges()
     {
        for point in [
            the_point_s_tip_and_shoulder_closed,
            the_blunter_point_s_tip_and_shoulder_closed,
            the_sharper_point_s_tip_and_shoulder_closed,
        ] {
            for shoulder in [FRONT_SHOULDER, BACK_SHOULDER] {
                let (closing, volume) = point(shoulder);
                closes_each_corner_in_each_order(
                    &closing,
                    volume,
                    &every_order(6),
                    closes_the_tip_and_a_shoulder_on_one_piece,
                );
            }
        }
    }

    #[test]
    #[ignore = "a campaign, run by hand: see the head of this file"]
    fn a_fillet_on_a_full_round_pointed_at_both_ends_and_the_upright_at_one_shoulder_closes_that_shoulder_with_a_piece_of_sphere_in_each_of_the_480_orders_of_its_blocks()
     {
        let (closing, volume) = both_ends_pointed_and_a_shoulder_closed();
        closes_each_corner_in_each_order(
            &closing,
            volume,
            &blocks_in_every_order(&[&[0], &[6], &[1, 2], &[3], &[4, 5]]),
            closes_each_shoulder_on_its_sphere,
        );
    }

    #[test]
    #[ignore = "a campaign, run by hand: see the head of this file"]
    fn a_chamfer_on_a_full_round_pair_s_edges_the_two_edges_of_a_pointed_end_and_the_upright_at_either_shoulder_or_both_closes_each_shoulder_with_a_triangle_in_each_of_their_orders()
     {
        for point in [
            the_point_s_shoulders_chamfered,
            the_sharper_point_s_shoulders_chamfered,
            the_blunter_point_s_shoulders_chamfered,
        ] {
            for shoulders in SHOULDERS {
                let (closing, volume) = point(shoulders);
                chamfers_each_shoulder_in_each_order(
                    &closing,
                    volume,
                    &every_order(closing.listed.len()),
                );
            }
        }
    }
}
