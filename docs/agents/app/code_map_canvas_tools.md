# larissa_app — the tools on the canvas

Where one click of each tool on the canvas lives: the arc, the division, the numbered steps of a panel, the copies of a mirror or a pattern, the pulled sides, the snaps and the measure.
Back to the [crate page](README.md).

| What one is after | File | Way in |
| --- | --- | --- |
| Canvas: one click of the arc tool, and what it shows in between | `app/src/screens/viewport/input/arcs.rs` | `draw_arc`, `arc_preview` |
| Canvas: the arc tool's fields, its preview and the leg its angle opens from | `app/src/screens/viewport/render/arc.rs` | `live_fields`, `push_preview` |
| Canvas: one click of the ellipse tool, and the dimensions what was typed leaves on its axes | `app/src/screens/viewport/input/ellipses.rs` | `draw_ellipse`, `ellipse_preview` |
| Canvas: the ellipse tool's fields and its preview | `app/src/screens/viewport/render/ellipse.rs` | `live_fields`, `push_preview` |
| Canvas: one click of the circle tool, and the circle the picks so far make | `app/src/screens/viewport/input/circles.rs` | `draw_circle`, `circle_from` |
| Canvas: one click of the trim tool, and what it would take | `app/src/screens/viewport/input/trim.rs` | `trim`, `previewed` |
| Canvas: drawing the stretch a cut would take | `app/src/screens/viewport/render/trim.rs` | `what_would_go`, `push_going` |
| Canvas: one click of the division tool | `app/src/screens/viewport/input/split.rs` | `split` |
| Canvas: the two clicks of the chamfer and the fillet — a corner's point or its two sides — the values typed for every corner taken, and a value too big held back with the largest that fits | `app/src/screens/viewport/input/corner.rs`, `input/corner/laying.rs` | `corner`, `cut`, `corners_taken`, `on_enter`, `held_back`, `offer_the_largest`, `laying` |
| Canvas: what two sides clicked name — where they meet, or the end nearest the click of two sides sharing both — and why a chamfer refuses a corner | `app/src/screens/viewport/input/corner/naming.rs` | `named_by`, `chamfer_refused`, `said_of` |
| Canvas: the cut or the curve the corners taken would take, shown as the value is typed | `app/src/screens/viewport/input/corner/preview.rs` | `previewed` |
| Canvas: what the mirror and the two patterns take hold of — a click or a box filling the panel's active slot — and what `Entrée` does in their panel | `app/src/screens/viewport/input/copying.rs` | `copy`, `gather_in_a_box`, `enter_in_the_panel`, `take_up`, `axis_at`, `turned`, `filled` |
| The panel of the mirror and the two patterns: its slots, which one is active and which one is marked, the elements and the target it holds | `app/src/screens/sketch/copy_panel.rs` | `CopyPanel`, `CopySlot`, `CopyStep`, `StepState`, `Rotation`, `CopyPanel::steps`, `CopyTarget`, `CopyValue`, `SketchEditor::copy_panel`, `SketchEditor::cancel_the_copy` |
| Canvas: that panel drawn over the view, and what was done in it carried out | `app/src/screens/viewport/render/copy_panel.rs` | `paint_copy_panel` |

- Canvas: that panel's numbered steps, each with its dot — the mirror's elements and axis, the
  rectangular pattern's elements, direction, then steps and counts along and across it, the circular
  pattern's elements, centre, number then step, direction — then « Annuler » and « Valider ↵ »; and
  what the message pill says for the step it is on
  File: `app/src/screens/viewport/render/copy_panel/steps.rs`,
  `app/src/screens/viewport/render/copy_panel/values.rs`,
  `app/src/screens/viewport/input/copying/asking.rs`
  Way in: `steps`, `count_and_step`, `activate_in_the_panel`, `say_what_is_asked`

| What one is after | File | Way in |
| --- | --- | --- |
| Canvas: the circular pattern in the view — its copies dashed in amber, the circle through them, the radius, the centre marked, the arrowed arc and its step | `app/src/screens/viewport/render/pattern.rs` | `turning_guides`, `step_arc`, `arrow_wings`, `middle`, `dashes_its_copies` |
| Canvas: the section view — its plane, its two tilts about a pivot chosen with the plane (`WorkPlane::tilted`), its distance along the tilted normal, each side's state, which way « Inverser » turns its arrow, its handle pulled along the normal | `app/src/screens/viewport/section.rs` | `Section`, `Section::tilted`, `Section::facing`, `closest_along`, `to_the_middle` |
| Canvas: the section view's panel, its handle drawn over the view, and its plane drawn as a see-through square with an arrow, the same size on screen at any zoom (#693); « Enregistrer la coupe » keeps it in the part | `app/src/screens/viewport/render/section_panel.rs` | `paint_section_panel`, `paint_section_handle`, `push_section_plane` |

- Canvas: the section view's four numbered steps — face, distance, the two tilts, the sides with
  « Inverser » — which is current, where `Entrée` goes, and what the message pill says; their
  drawing
  File: `app/src/screens/viewport/section/steps.rs`,
  `app/src/screens/viewport/render/section_panel/steps.rs`
  Way in: `SectionStep`, `SectionField`, `Section::steps`, `Section::enter_where_read`,
  `Section::said`, `steps`

| What one is after | File | Way in |
| --- | --- | --- |
| Canvas: a kept section taken up by the section view and handed back to the part, each side's drawing mapped between the part's words and the renderer's | `app/src/screens/viewport/section/kept.rs` | `Section::reopened`, `asked`, `keep_where_read` |

- Canvas: which kept section is cut with, worked out from the hand's choices the part keeps (#1108)
  — the one opened by hand among those read, else the last saved one the part is read through unless
  shut by hand or a sketch read through is laid on it, which hands its cut to no other; the one
  under a drawing open while it is open; an eye clicked shutting or opening by hand and a row
  clicked opening; one opened at a time is the part's
  File: `app/src/screens/viewport/kept_sections.rs`, `app/src/screens/viewport/reading.rs`,
  `app/src/panels.rs`, `app/src/screens/part_tree/view.rs`
  Way in: `KeptSections`, `keep_up_with`, `leave_unread`, `clicked`, `ViewportState::section_shown`,
  `TreeAction::SwitchSectionOn`

| What one is after | File | Way in |
| --- | --- | --- |
| Canvas: a face clicked to cut along, the handle taken and pulled, the section's cut picked to start a sketch on | `app/src/screens/viewport/input/planes.rs` | `choose_a_cutting_face`, `point_the_section`, `choose_a_plane` |
| Canvas: the copies a mirror or a pattern would lay, shown once its panel holds enough to lay them | `app/src/screens/viewport/input/copying/preview.rs` | `previewed` |
| Canvas: the values a pattern's fields open on | `app/src/screens/viewport/input/copying/opening.rs` | `fields_open_on` |
| Canvas: a circular pattern laid already taken up again in its panel, on its values in effect; the angle read back from a written step, the direction carrying the sign | `app/src/screens/viewport/input/copying/reopening.rs`, `app/src/screens/sketch/copy_panel/reopened.rs` | `reopen_pattern`, `Rotation::read_back`, `open_pattern_panel` |
| Canvas: which closed areas an extrusion is offered, and which one a click takes | `app/src/screens/viewport/input/areas.rs` | `pick_areas` |
| Canvas: drawing a circle, an arc or an ellipse to another size by its curve, or turning it | `app/src/screens/viewport/input/resizing.rs` | `drag_curve` |
| Canvas: a side pulled across or slid along, and the step it writes — a curve slid round's too | `app/src/screens/viewport/input/sides.rs` | `drag_side`, `side_operation`, `turn_operation`, `curve_turn_operation`, `resize_operation` |
| Canvas: what a drag takes hold of and moves | `app/src/screens/viewport/input/dragging.rs` | `drag_point`, `letting_go`, `reshaped` |
| Canvas: a selection pressed on and moved as one block | `app/src/screens/viewport/input/selection_drag.rs` | `grabbed_group`, `drag_group` |
| Canvas: moving an annotation, finding the one under the cursor | `app/src/screens/viewport/input/annotation_drag.rs` | `drag_annotation`, `nearest_annotation`, `annotation_position` |
| Canvas: what a point laid down by a tool lands on, read by `part/src/landing.rs`, and what a dragged one is held by once dropped | `app/src/screens/viewport/input/landing.rs` | `held_at_drop`, `point_ref_at` |
| Canvas: the camera's own gestures — orbit, pan, wheel, trackpad | `app/src/screens/viewport/navigation.rs` | `handle_navigation`, `advance_transition`, `ScrollInput` |
| Canvas: what a box catches, and what deleting takes with it | `app/src/screens/viewport/input/selecting.rs` | `band_select`, `erase` |
| Canvas: one click of the smart dimension tool | `app/src/screens/viewport/input/measure.rs` | `measure`, `place_dimension`, `measure_preview` |
| Canvas: one click of the measure tool, which records nothing | `app/src/screens/viewport/input/reading.rs` | `read`, `showing` |

- Canvas: the measure tool on a 3D body while no sketch is open, imported or of one's own, which
  records nothing, read on the body drawn — the part as its history is read back or its volumes
  hidden or shown, `part_shown` when there is one — for what is lit, its numbers and every figure:
  under the hand a vertex in sight within reach on screen, else an edge, both offered on the
  section's opaque side and hidden by it as an edge is to the edge panel, else the face of what is
  drawn the ray meets, the see-through side letting it through, taken back to the part's own through
  `parted_from`, lit each frame; a click writes in the view, on a pill, a face's area where it was
  clicked, an edge's length at its middle, and after a first vertex or edge the shortest distance at
  the middle of a dashed line between their nearest points, read on the part's whole body, a
  distance with its components along X, Y and Z on dashed sides in the axes' colours unless they are
  switched off; a palette floating while the tool is in hand on an exact body shows the reading made
  now in four rows of one height — a length, or a distance with its reaches along X, Y and Z in the
  axes' colours, « — » where nothing is read, or a face's area and perimeter — and its « Fermer »
  leaves the tool; it stands beside the section's panel while that is open; whether the view draws a
  distance's components is « Composantes d'une distance » in the preferences; a face's pill reads
  its area and its perimeter; a mesh writes nothing and says it has no faces; the top bar keeps the
  prompt; the first pick, the pill and the reading held in the viewport, out of the sketch, dropped
  by a command that changes the tool or the part but not by one that only moves or shows the view;
  « Échap » drops a waiting first pick, then puts the tool down; « Chanfrein » or « Congé » taken
  puts it down too. The section's panel says its step over nothing but its own word (#1197). Of a
  part read with several bodies, what is under the hand is the nearest on any body, each body's
  matter hiding the others', lit and measured on the body it is of, whose rank `lit_on` and the
  first pick keep, a distance running from one body to another (#1216)
  File: `app/src/screens/viewport/part_measure.rs`, `input/reading/the_part.rs`,
  `input/reading/the_part/under_the_hand.rs`, `input/edges.rs`, `render/part_measure.rs`,
  `render/measure_palette.rs`, `render/edges.rs`, `render/section_panel.rs`,
  `app/src/ui/measure_row.rs`, `app/src/screens/settings/viewport.rs`, `app/src/wording/measure.rs`,
  `solid/src/body.rs`, `solid/src/body/distance.rs`
  Way in: `PartMeasure`, `Under`, `Written`, `read_the_part`, `measured`, `under_the_hand`, `Sight`,
  `edge_under`, `vertex_under`, `DrawnEdges::of_each`, `PartMeasure::light`,
  `PartMeasure::lit_body`, `Body::nearest_points_to`, `push_part_measure`,
  `paint_part_measure`, `paint_measure_palette`, `Reading`, `PartMeasure::rows`, `offered`,
  `Written::sides`, `Written::components`, `push_pulled`, `OfThePart`, `of_the_part`,
  `Body::is_mesh`

| What one is after | File | Way in |
| --- | --- | --- |
| Canvas: the dashed triangle a measure is drawn as, and a number on each side | `app/src/screens/viewport/render/reading.rs` | `push_measure`, `paint_measure` |
