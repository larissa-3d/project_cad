# larissa_sketch — the model, the solver and the tools

Where the sketch model, its rules, the solver, the work plane, the dimensions and what a drawing tool remembers live.
Back to the [crate page](README.md).

| What one is after | File | Way in |
| --- | --- | --- |
| Sketch model: points, traits | `sketch/src/sketch.rs` | `Sketch`, `live_points`, `live_segments` |
| Erasing an element and what leans on it | `sketch/src/sketch.rs` | `Sketch::erase` |
| Two points made one — a drop, « Coïncidence », « Concentrique » — and everything that named the one that goes handed to the one that stays | `sketch/src/sketch/merging.rs` | `Sketch::join_points`, `merge_points` |
| Whether a rule still speaks of a drawing that has it | `sketch/src/sketch/holds_up.rs` | `Sketch::holds_up` |
| Laying a second copy of part of the drawing down, under any transform, its corner cuts with it whatever their sides | `sketch/src/duplicating.rs`, the cuts in `duplicating/cuts.rs` | `Sketch::duplicate` → `Duplicated` |
| Running a change against a copy of the drawing, to show it before it is made | `sketch/src/preview.rs` | `Sketch::preview` → `Preview`, `Laid` |
| The straight line a click names, and the direction it runs in | `sketch/src/axis.rs` | `ChosenAxis`, `Sketch::axis_line` |
| Copying a selection across an axis | `sketch/src/mirroring.rs` | `Sketch::mirror` |
| Repeating a selection round a centre, or in rows | `sketch/src/patterning.rs` | `Sketch::pattern_around`, `Sketch::pattern_along`, `Repeats` |
| What a circular pattern laid, original beside copy at each rank round, and changing it afterwards | `sketch/src/patterning/laid.rs` | `Sketch::lay_pattern` → `LaidPattern`, `Sketch::change_pattern` → `PatternChanged` |
| What a trait taken to be copied brings with it, its two ends, and what is left of it once something is erased | `sketch/src/taking.rs` | `Sketch::taken_with`, `ends_brought_by`, `still_taken` |
| How wide a held selection stands, whichever way it is measured | `sketch/src/patterning/span.rs` | `Sketch::widest_span` |
| Placing or removing a constraint | `sketch/src/sketch.rs` | `add_constraint`, `erase_constraint` |
| A rule or a value landing, the first thing clicked held while it does | `sketch/src/sketch/settling/landing.rs` | `Sketch::lay_rule`, `land_value` |
| The shape an angle typed or a rule of direction turns, turned whole before the solver sees it, and what it turns about | `sketch/src/sketch/settling/turned_whole.rs` | `turned`, `turn_whole`, `land_turned`, `Landing`, `Turned` |
| A point and a trait, or a curve, under « Coïncidence », in the order of the clicks: the second placed each way it can come, the first held | `sketch/src/sketch/settling/point_on_trait.rs` | `meet_in_order`, `Placing` |
| A point and a curve: where the point lands on what is drawn, clear of the ends, and the curve brought whole to a point clicked first, lengthened past it | `sketch/src/sketch/settling/point_on_curve.rs` | `landing_on`, `bring_curve`, `CLEAR_OF_AN_END` |
| Fixed points giving when only they stand in the way of a value or a rule | `sketch/src/sketch/settling/fixed_gives.rs` | `landing_or_giving`, `what_fixed_can_give` |
| The order a pair was clicked in, kept and compared without | `sketch/src/laid_from.rs` | `LaidFrom`, `normalised`, `Sketch::carries` |
| Setting a value on the drawing, moving where it is written, taking it away | `sketch/src/sketch/dimensions.rs` | `Sketch::set_dimension`, `dimension_of`, `offset_dimension`, `nearest_dimension`, `erase_dimension` |
| What holds a point where it was laid, and what that still lets it do | `sketch/src/holding.rs` | `Support`, `Sketch::supports_at`, `supports_for`, `holds_on`, `slide`, `let_go` |
| What a rule holding a point asks of the solver, and which of the two gives | `sketch/src/solver/hold_solver.rs` | `hold_equations`, `held_alone`, `pulled_elsewhere` |
| What being an ellipse asks of the solver: axes square and halved by the centre | `sketch/src/solver/ellipse_solver.rs` | `ellipse_equations` |
| What a circle or an ellipse brushing a line asks of the solver | `sketch/src/solver/tangent_solver.rs` | `circle_tangent_equations`, `ellipse_tangent_equations` |
| A point dropped and the drawing settled around it; a handful dropped at once | `sketch/src/sketch/settling.rs` | `Sketch::settle_around`, `settle_around_all` |
| What a drag of one point may do: stretch, follow one way, pivot, or nothing | `sketch/src/sketch/settling/pull.rs` | `PointPull`, `Sketch::pull`, `lay_pulled` |
| One frame of a drag laid down, and how far it may throw a point, the dragged one included | `sketch/src/sketch/settling/pull/throw.rs` | `Sketch::settle_pulled`, `throws_a_point`, `Throw` |
| Where a pulled point is taken at each frame, and what it lands on | `sketch/src/sketch/settling/pull/landing.rs` | `PointPull::landing`, `onto_grid`, `arrived`, `joined_to`, `joins` |
| The shape a dragged point belongs to, and the point of it that stays | `sketch/src/sketch/settling/shape.rs` | `shape_of`, `stay_point`, `centres_under`, `turned_about` |
| The pairs of points the drawing joins, and how a rule ties them | `sketch/src/sketch/settling/joins.rs` | `joined_pairs`, `tied_pairs`, `drawn_pairs`, `Tie` |
| The traits a drag keeps pointing the way they did | `sketch/src/sketch/settling/kept.rs` | `Kept`, `tied_by_direction`, `lines_kept_in` |
| Where a dragged point can go without its shape turning | `sketch/src/sketch/settling/give.rs` | `Give`, `give_of` |
| The kept lines as rows of the solver | `sketch/src/solver/kept_solver.rs` | `kept_equations`, `kept_row` |
| The way-up guard of a drawing that settles, and the turn back that breaks nothing the settle made true | `sketch/src/solver/orientation.rs`, `orientation/turning_back.rs` | `orientations`, `rotation_gauges`, `hold_orientations` |
| When a sweep of the solver has stopped getting anywhere | `sketch/src/solver/stall.rs` | `Stall::stalled` |
| A point held keeping its place along what holds it through a gesture | `sketch/src/sketch/settling/share.rs` | `Sketch::shares`, `keep_shares` |
| A side or a curve pulled: across or along, what a press takes hold of | `sketch/src/pulling.rs` | `Sketch::pulled_at`, `side_drag`, `curve_drag`, `SideDrag`, `CurveDrag` |
| A side moved across, the shape stretching after it | `sketch/src/pulling/travel.rs` | `Sketch::move_side` |
| A shape turned by hand, and the grid pulling its end | `sketch/src/turning.rs` | `Turn`, `Sketch::turn_shape`, `angle_onto_grid` |
| Kinds of constraint and dimension | `sketch/src/constraints.rs` | `Constraint`, `Dimension`, `DimensionTarget` |
| What the constraint tool is pointed at, and what it means once shown enough | `sketch/src/rule_intent.rs` | `rule_intent`, `Rule`, `RuleIntent`, `RulePick` |
| Where a rule's mark is written, and the nearest one to a cursor | `sketch/src/rule_marks.rs` | `Sketch::rule_marks`, `Sketch::nearest_rule` |
| The solver | `sketch/src/solver.rs` | `solve(millimeters_per_unit)` → `SolveOutcome` |
| Laying a tangency with the point where the two touch, and taking both away | `sketch/src/sketch/tangency.rs` | `add_tangency`, `add_ellipse_tangency`, `laid_as_a_tangency`, `erased_as_a_tangency` |
| Whether a tangency's contact has slid off its segment | `sketch/src/sketch/tangency.rs` | `Sketch::has_a_flipped_tangent` |
| One equation of the system, linearised around the drawing's current shape | `sketch/src/equation.rs` | `Equation` |
| The blocks that keep their shape while the rest of the drawing settles | `sketch/src/rigid.rs` | `Block`, `rigidify`, `ownership` |
| What a set of equations holds, and what it leaves free | `sketch/src/independence.rs` | `rank`, `null_space`, `is_dependent` |
| How much of a drawing is already decided, each answer read once per state of the drawing | `sketch/src/settled.rs`, `sketch/src/sketch/settled_cache.rs` | `Freedom`, `freedom`, `grips_left_free`, `holds_a_drawing`, `is_fully_constrained`, `settled_points`; `print_of_what_is_read` |
| Work plane, going 2D ↔ 3D | `sketch/src/plane.rs` | `WorkPlane::to_world`, `to_local`, `ray_intersection`, `kind`, `near_side`, `from_face`, `up_facing` |
| Closed areas, to extrude, and the crossings, walked once per state of the drawing | `sketch/src/regions.rs`, `sketch/src/sketch/walked.rs` | `Sketch::regions()`, `shared_regions`, `crossings`; `print_of_what_is_walked` |
| How deep an area lies and what it is hollow of: the areas directly inside it, or the outside several of them make where they touch (#540) | `sketch/src/regions/hollow.rs`, `sketch/src/arc_regions.rs` | `nest`, `Walked::outsides`, `apart_at_bridges` |
| How much surface an area holds and how far it is round, the curve honoured rather than the steps it was sampled into | `sketch/src/regions/measure.rs` | `Region::area`, `Region::perimeter`, `Outline::area`, `Outline::perimeter` |
| An area's outline and holes as runs — straight, round about a centre with how far it turns, or along an ellipse — which is how the exact kernel is handed an area | `sketch/src/regions/runs.rs` | `Outline::runs`, `Leg` |
| An area cut along a line into its sides, arcs cut as arcs, for a turn about an axis running through it | `sketch/src/regions/across.rs` | `Sketch::pieces_across` |
| How finely the drawing holds its rules: the distance below which it cannot tell two places apart | `sketch/src/resolution.rs` | `Sketch::resolution` |
| Which side of a line a corner lies on, read exactly, for cutting an area into triangles | `sketch/src/regions/side.rs` | `side`, `Side` |
| What a rule, a value or an area names of a drawing, each name said another way in one walk | `sketch/src/named.rs` | `Named::renamed`, `RankOf` |
| How many places a drawing took, and whether what has one was erased | `sketch/src/places.rs` | `Sketch::places`, `is_erased` |
| Naming an area by the curves that bound it, and finding it again | `sketch/src/naming.rs` | `CurveId`, `Area`, `Standing`, `Became`, `area_under` |
| Whether an area lies on the same side of its curves as another did, which tells the two areas across a curve apart | `sketch/src/regions/beside.rs` | `Region::lies_beside_as` |
| Which of the four angles of two lines, or of a line and an axis, measures a value | `sketch/src/quarters.rs` | `Sketch::angle_drawn_at` |
| Random drawings held to the rules every area keeps, a campaign over them, and what it found ([`sketch-soundness.md`](../../sketch-soundness.md)) | `sketch/tests/random_sketches/`, `sketch/tests/every_sketch_keeps_its_areas.rs`, `sketch/tests/what_random_sketches_found.rs` | `holds`, `drawn`, `a_campaign_of_random_drawings_keeps_every_rule` |
| Which reading of a leaning trait the cursor asks for | `sketch/src/dimensioning.rs` | `Sketch::oriented`, `Sketch::is_slanted`, `Sketch::segment_touches`, `axis_under` |
| What pulls the cursor, and which magnet wins | `sketch/src/snap.rs` | `Sketch::magnetise`, `SnapSettings`, `Snap` |
| What a click takes hold of, and what a selection carries | `sketch/src/picking.rs` | `Sketch::pick`, `Sketch::points_of`, `points_stood_on`, `Selection` |
| What a box dragged across the drawing catches | `sketch/src/banding.rs` | `Sketch::inside_band` |
| Where a dimension's annotation is drawn, and where its value belongs | `sketch/src/annotation.rs` | `Sketch::place`, `AnnotationMetrics`, `Placement` |
| Where a dimension writes its value, said without a view, and the offset that writes it at a place | `sketch/src/annotation/written.rs` | `Sketch::written_at`, `Sketch::offset_to_write_at` |
| The arc an angle is drawn as, and the arm it opens from when nothing else draws one | `sketch/src/annotation/angle.rs` | `angular`, `Arm` |
| Where a trait being drawn ends, and the four-degree square snap | `sketch/src/aim.rs` | `Sketch::aim`, `rectangle_corner`, `LockedInput`, `ChainAnchor` |
| One click of the line tool | `sketch/src/chain.rs` | `chain_click`, `ChainClick` |
| Which circle the clicks gathered so far mean | `sketch/src/circling.rs` | `circle_from`, `rim_of`, `Found` |
| What one click of the smart dimension tool measures | `sketch/src/measuring.rs` | `measure_pick`, `two_traits`, `point_and_trait`, `DimensionMode`, `DimensionPick` |
| The gap between two parallel lines, which only a measure reads | `sketch/src/measuring.rs` | `Sketch::gap_between_parallels` |
| What the measure tool reads off a target or off the area under a place, and the run it draws its triangle on | `sketch/src/reading.rs` | `Sketch::read`, `Sketch::read_inside`, `Sketch::run_of`, `Reading` |
| The dimensions a freshly-drawn rectangle or line earns on its own | `sketch/src/shape_dimensions.rs` | `rectangle_corners`, `rectangle_dimensions`, `line_dimensions` |
| What each tool remembers between one click and the next | `sketch/src/tool.rs` | `ToolState`, `SelectState` |

What it does: [`sketch.md`](../../sketch.md).
