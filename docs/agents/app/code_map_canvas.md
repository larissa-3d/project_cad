# larissa_app — the canvas

Where the canvas lives: what it knows between frames, its gestures, what it draws, and the arrow and the matter it shows.
Back to the [crate page](README.md).

| What one is after | File | Way in |
| --- | --- | --- |
| Canvas: what it knows between frames, and who a gesture is for | `app/src/screens/viewport/state.rs` | `ViewportState`, `ViewMode`, `ViewScale`, `gesture_goes_to` |
| « Recadrer » (F): in a sketch, square onto its plane around its drawing; anywhere else, the whole part framed from the angle it is seen at, every body of a part of several, or the view a new part opens with when there is no volume | `app/src/commands.rs`, `app/src/screens/viewport/state.rs`, `app/src/screens/viewport/boxed.rs` | `Command::Reframe`, `sketch_framing`; `look_at_plane`, `ViewportState::frame_the_part`, `Boxed` |
| « Vue d'origine »: the angles a part opens with, the whole part framed, the view left on no plane; with no volume, the camera a new part opens with | `app/src/commands.rs`, `app/src/screens/viewport/opening_view.rs` | `Command::OriginView`; `ViewportState::turn_to_the_opening_view` |
| A part imported from a STEP or an STL file opens framed on every body it holds (#1216) | `app/src/app/opening.rs` | `open_imported` |

- Undo and redo of a sketch started on a face: the view turned back to the one `Nouvelle esquisse`
  was pressed in, then swung onto its plane again, unless another sketch stays open; any other
  step's undo or redo leaves the camera where it is
  File: `app/src/commands.rs`, `app/src/screens/viewport/swings.rs`,
  `app/src/screens/viewport/input/planes.rs`
  Way in: `Command::NewSketch`, `Command::Undo`, `Command::Redo`;
  `ViewportState::keep_the_view_before_a_sketch`, `ViewportState::history_moved`, `Swings`;
  `choose_a_plane`

| What one is after | File | Way in |
| --- | --- | --- |
| The cube's face a sketch looks at, lit amber while it is open | `app/src/screens/viewport/render.rs`, `render/src/cube.rs` | `lit_cube_face`; `push_faces` |
| The names on the cube's faces, lying on them and turning with them, a face too edge-on left bare | `app/src/screens/viewport/cube_labels.rs`, `app/src/screens/viewport/render/overlays.rs` | `face_label`, `reading_axes`, `fitting_font_size`; `paint_face_labels` |
| The X/Y/Z triad on the cube's edges from one corner, an axis behind the cube not drawn | `app/src/screens/viewport/render/triad.rs` | `paint` |
| Canvas: where the scale bar and the cube stand in their corners, one set to the bottom right lifted above the view bar | `app/src/screens/viewport/state.rs`, `app/src/ui/floating_bar.rs` | `corner_origin`, `cube_rect`; `TOP_ABOVE_THE_EDGE` |
| Canvas: the frame loop and the entry point | `app/src/screens/viewport/view.rs` | `show(...)` |
| Canvas: gestures turned into calls on `larissa_sketch` | `app/src/screens/viewport/input/mod.rs` | `pick`, `drag_point`, `constrain`, `aim`, `measure` |
| Canvas: gathering one frame of everything drawn | `app/src/screens/viewport/render.rs` | `frame_of` |
| Canvas: the matter a frame draws, worked out once a frame for the painting and for the point of the part under the pointer, which the view bar reads; a part of several bodies drawn body by body, the section cutting each once (#1216) | `app/src/screens/viewport/matter.rs`, `app/src/screens/viewport/view.rs` | `shown`, `seen`, `Drawn::of_each_body`, `Drawn::beside`, `drawn_under`, `Sections::make_room_for`, `ViewportState::point_of_the_part_at`; `Shown::on_the_part`, `Shown::unit` |
| Canvas: the grid and the drawing's axes, on the plane a sketch is open on | `app/src/screens/viewport/render/grid.rs` | `push` |
| Canvas: the drawing itself — contour, areas, points — whole, or only what the tree lit when its eye is out | `app/src/screens/viewport/render/drawing.rs` | `Seen::draw`, `what_would_be_laid` |
| Canvas: the fillets and chamfers of the drawing — what is left of each side, the stretch hidden up to the sharp corner, the curve of every cut and its value | `app/src/screens/viewport/render/cuts.rs` | `CutCanvas`, `CutCanvas::push_side`, `CutCanvas::push_cuts`, `lit_corners`, `paint_cut_labels`, `cut_label_under` |
| Canvas: an arc or an ellipse beside a cut — solid where it shows, in thin dashes over the stretch a fitting cut hides up to its sharp corner | `app/src/screens/viewport/render/cuts/curve_sides.rs` | `CutCanvas::push_arc`, `CutCanvas::push_ellipse` |
| Canvas: the stretch of any side a cut hides up to its sharp corner — thin, faint, dashed, lit with its cut | `app/src/screens/viewport/render/cuts/hidden.rs` | `CutCanvas::hidden_at`, `faint` |

- Canvas: a cut changed from the selection — its values opened again on a double-click or from
  « Cote de rayon », taken off by `Suppr`, switched by « Construction », a chamfer's sides swapped
  from « Inverser les côtés » in a small panel at the top left of the view
  File: `app/src/screens/viewport/input/cut_changes.rs`,
  `app/src/screens/viewport/render/chamfer_sides_panel.rs`
  Way in: `open_cut_values`, `switch_held_cuts`, `chamfer_to_swap`, `swap_held_chamfer`,
  `paint_chamfer_sides_panel`

| What one is after | File | Way in |
| --- | --- | --- |
| Canvas: a point's square, a midpoint's triangle, a right angle's corner | `app/src/screens/viewport/render/marks.rs` | `push_point_markers`, `push_midpoint_mark`, `push_square_mark` |
| Canvas: what a click right now would lay down | `app/src/screens/viewport/render/preview.rs` | `push_preview`, `push_preview_line`, `pending_annotation` |
| Canvas: the tool in progress in its own colour — a ring round the place a snap pulled the cursor onto, named beside it, and the arc a line in progress turns at its start, its angle written beside it (#742) | `app/src/screens/viewport/render/tool_in_progress.rs` | `push_tool_in_progress`, `paint_tool_in_progress` |

- Canvas: the planes and the face a sketch can be started on, the face drawn under the cursor lit as
  it is drawn — its triangles kept by the hover in `SketchEditor::hovered_face_drawn` — in the
  refused colour when it is curved
  File: `app/src/screens/viewport/render/planes.rs`, `app/src/screens/viewport/input/planes.rs`
  Way in: `push_choosable_planes`, `push_under_the_cursor`, `plane_under`

| What one is after | File | Way in |
| --- | --- | --- |
| Canvas: the areas an extrusion would turn into matter, and its axis | `app/src/screens/viewport/render/extrusion.rs` | `push_chosen_areas` |

- Canvas: the edge of the part under the hand while the edge panel is open — the nearest in sight
  within `EDGE_REACH` points of the cursor, lit along the points the kernel draws it through, taken
  by a click — and the part's edges kept for each body (#920), every body of a part of several
  asked for at once (#1216)
  File: `app/src/screens/viewport/edges.rs`, `app/src/screens/viewport/input/edges.rs`,
  `app/src/screens/viewport/render/edges.rs`
  Way in: `EDGE_REACH`, `DrawnEdges`, `DrawnEdges::of_each`, `ViewportState::edge_under_the_hand`, `edge_points`,
  `pick_an_edge`, `push_edge_under_the_hand`

| What one is after | File | Way in |
| --- | --- | --- |
| Canvas: what egui draws over the scene — cube labels, rule marks, band, scale bar | `app/src/screens/viewport/render/overlays.rs` | `paint_face_labels`, `paint_rule_marks`, `paint_band`, `paint_ruler` |
| Canvas: where each rule's mark stands — in its box, clear of the traits and the corner it marks, set aside where two would overlap — read by the painter and the pick | `app/src/screens/viewport/render/mark_places.rs` | `placed_marks`, `mark_under` |
| Canvas: the value a dimension carries, and the field that edits it | `app/src/screens/viewport/render/dimensions.rs` | `paint_dimension_labels`, `paint_dimension_field` |
| Canvas: the values a shape is drawn to, typed beside the cursor | `app/src/screens/viewport/render/live_fields.rs` | `paint_live_input`, `live_field` |
| Canvas: a circle, an arc or a dashed line as straight steps | `app/src/screens/viewport/render/curves.rs` | `push_line`, `push_circle_at`, `push_arc_at` |
| Canvas: what the selection, the cursor or a rule already holds, drawn apart | `app/src/screens/viewport/render/emphasis.rs` | `mark`, `push_picked_axes` |

- Canvas: the extrusion's amber arrow — along the normal for a depth, round an arc for a
  revolution's angle — taken and pulled, the panel's field following, the direction turned round
  past the plane (#741); its lines and its pill; what « Annuler » gives back after a drag
  File: `app/src/screens/viewport/extrusion_handle.rs`,
  `app/src/screens/viewport/input/extrusion_arrow.rs`,
  `app/src/screens/viewport/render/extrusion.rs`,
  `app/src/screens/extrusion/state/before_the_drag.rs`
  Way in: `ExtrusionHandle`, `DrawnArrow`, `point_the_extrusion_arrow`, `push_extrusion_arrow`,
  `paint_extrusion_pill`, `ExtrusionState::drag_to`, `ExtrusionState::cancel`

| What one is after | File | Way in |
| --- | --- | --- |
| Canvas: what a ray meets of the part as drawn, read on the part by where it meets it — a see-through face the part has nothing of lets the ray go on, an opaque one stops it on nothing, a curved one stops it | `app/src/screens/viewport/matter/on_the_part.rs` | `met_on_the_part`, `Met`, `nearness` |

- Canvas: which sketches are drawn — one an extrusion or a revolution was made from only with its
  eye lit, the eyes kept by the number of the operation that created their sketch and put back to
  their defaults by a compaction — the row lit from the tree, and each volume opaque, see-through or
  invisible, by the number of its operation; the part those states show, replayed by `larissa_part`
  only when the history or a state changes, drawn and picked with the ghosts of the volumes shown
  see-through
  File: `app/src/screens/viewport/visibility.rs`, `app/src/screens/viewport/visibility/shown.rs`,
  `app/src/screens/viewport/matter.rs`, `app/src/commands/compaction.rs`
  Way in: `eye_lit`, `toggle_eye`, `light`, `volume_mode`, `next_volume_mode`, `all_opaque`,
  `make_all_opaque`, `part_shown`, `seen`, `drawn_under`, `sketches_seen`; `compact_history`

| What one is after | File | Way in |
| --- | --- | --- |
| Canvas: the part's matter in a frame: what the sketch's cut or the section leaves of the part shown, drawn opaque, and of the ghosts of the volumes shown see-through, drawn see-through | `app/src/screens/viewport/render/body.rs` | `push_matter` |
