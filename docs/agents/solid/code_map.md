# larissa_solid — the body, the exact kernel and what holds it

Where the body, the exact kernel, the profile it is handed, the numbers of faces and edges, how surfaces meet, join and cut live, and the tests held on them.
Back to the [crate page](README.md).

- The matter as every crate above sees it: raised, turned, joined, cut, drawn, pointed at, all that
  leaves `larissa_solid`. It holds the exact kernel's body or, behind a plane the kernel
  declines to cut along, a `Clipped` drawing of it that no step takes (`solid/src/body/section.rs`),
  and a step the kernel cannot make is declined (#579, #632)
  File: `solid/src/body.rs`
  Way in: `Body`, `Body::tool_raised`, `tool_turned`, `union`, `difference` → `Result<_, Declined>`,
  `behind`, `in_front`, `parted`, `triangles`, `ray_hit` → `FaceHit`, `triangles_of`, `is_flat`,
  `plane_of` → `FacePlane`, `has_face`, `count_past`, `count_past_turned`, `bounds`, `volume`,
  `area_of`
- An exact body behind `Body`: the brep, the face counter, emptied and a panic in the kernel caught
  as a decline, a face left in pieces given numbers of their own, counted apart from the steps' in a
  range above them (#682), and the number each replaced kept as its root, the names of its edges and
  vertices worked out once as it is made, by the edge's and the vertex's rank
  File: `solid/src/body/exact.rs`
  Way in: `Exact`, `Declined::Panicked`, `PIECES`, `roots`, `root`, `parted`, `pieces`, `emptied`

| What one is after | File | Way in |
| --- | --- | --- |
| The triangles an exact body is drawn with, made once and kept, each knowing its face, their tolerance a share of the body's size wherever it stands, never of a wider tool's reach (#1347); a ray against them answering with the true surface's normal | `solid/src/body/drawn.rs` | `Drawn`, `DRAWN`, `Body::reach_of_its_own`, `ray_hit`, `ray_triangle` |

- The way a body faces at each corner of its triangles, for the light: the facets meeting there
  within one face, weighed by their angle, corners within the scale's eps taken as one, so that a
  curved face is lit smooth and an edge between two faces stays sharp; each facet of a mesh read
  from STL lit flat by its own normal, with no smoothing, behind a section plane too (#1186); worked
  out once and shared by every copy of the body
  File: `solid/src/body/drawn/corner_normals.rs`
  Way in: `Body::triangles_with_normals`, `CornerNormals`, `smoothed`, `flat`
- What is left of a body behind a plane, to look inside rather than to cut: an exact body cut by the
  kernel and closed by a true face on the plane, or, where the kernel declines, its triangles
  clipped there as a `Clipped` drawing, not saved, which no step takes, open or, for a free form,
  filled; a face is looked up in the solid it was clipped from
  File: `solid/src/body/section.rs`, `body/drawn/caps.rs`
  Way in: `Body::behind`, `in_front`, `parted`, `on_a_plane`, `Clipped`, `Cap`

| What one is after | File | Way in |
| --- | --- | --- |
| A section of an exact part, filled by the kernel with a true face on the cutting plane, its outline held to the part's surfaces, and clipped as a drawing only where the kernel declines | `solid/tests/the_section_of_an_exact_part_is_filled.rs`, `solid/src/body/tests/section.rs` | `an_exact_body_stays_exact_behind_a_plane`, `a_block_s_section_is_a_filled_face_on_the_plane` |

- How a profile is read before it is turned, once for both kernels: whether the turn is whole, which
  side of the axis the area lies on, how close counts as on the axis, and the profile laid straight,
  its arcs laid by centre and radius, a ball end a hair off its shaft made tangent
  File: `solid/src/turning.rs`, `turning/straight.rs`, `turning/straight/bends.rs`
  Way in: `Turn::of`, `Turn::lie` → `Lie`, `Turn::on_axis`, `is_whole`, `ON_THE_AXIS`,
  `Straight::of`, `Straight::numbers`, `Bend`, `Corner.bend`, `Drawn`

| What one is after | File | Way in |
| --- | --- | --- |
| Every face and every edge of a body, one by one: the kind of a face, a place on it with its normal out of the matter, an edge's ends, length and two faces | `solid/src/body/listed_whole.rs` | `Body::faces`, `kind_of`, `point_on`, `edges` |
| The numbers a whole turn names, counted without a mesh on the points the profile was sampled into, as they were counted when the flats did, so a part saved then keeps the numbers of its faces; and the count for a step the exact kernel declines | `solid/src/body/turned.rs` | `numbers_turned_whole`, `numbers_turned`, `swept` |

- A profile of straight runs and arcs turned by the exact kernel: cylinders, cones, spheres, tori,
  discs, rings and the two ends of a partial turn
  ([`turning.md`](turning.md#turning))
  File: `solid/src/brep/turned.rs`, `brep/turned/faces.rs`, `brep/turned/faces/partial.rs`,
  `brep/turned/faces/round.rs`, `brep/laying.rs`, `brep/piece.rs`, `brep/piece/read.rs`
  Way in: `brep::Body::turned`, `Laying`, `pieces_numbered`, `read`, `joined`, `Round`, `swept`,
  `meridian`
- The exact kernel of #498: a body of planes, cylinders, elliptic walls, cones, spheres and tori,
  raised from a profile of straight runs and arcs and turned from one of straight runs and arcs,
  joined and cut exactly — behind `Body` since #526, and refused above `larissa_solid` by
  `the_exact_kernel_stays_behind_the_body` and `the_insides_of_the_matter_stay_in_larissa_solid`
  ([`exact-kernel.md`](../../exact-kernel.md))
  File: `solid/src/brep.rs` and `brep/`
  Way in: `brep::Body::raised`, `joined`, `cut_by` → `Result<_, Declined>`, `triangles`, `volume`,
  `listing` → `Listing`, `crossings_along`, `winding`

| What one is after | File | Way in |
| --- | --- | --- |
| The profile a kernel is handed: loops of straight runs and arcs, and the frame they stand in,  | `solid/src/profile.rs` | `Profile`, `Contour`, `Run`, `Frame`, `Loop` |

- Where a raised profile touches itself — a whole circle touching another loop, two corners in one
  place — laid as one corner every loop through it shares; a stretch run both ways, the corridor a
  trait joining two loops leaves, and a corner whose walls leave it nearly along each other,
  declined
  File: `solid/src/brep/prism/touch.rs`, `brep/prism/corridor.rs`
  Way in: `parted`, `corners_met`, `run_both_ways`, `needle`

| What one is after | File | Way in |
| --- | --- | --- |
| The numbers a face of the exact kernel answers to, carried through a raise, a boolean and a merge | `solid/src/brep/topology/numbers.rs`, `brep/selection/numbers.rs`, `brep/prism/walls.rs` | `Body::numbers`, `renumbered`, `renumbered_by`, `pieces_of`, `rename` |

- The names an edge and a vertex of an exact body answer to, read off its faces' numbers, the faces
  at its ends and the way its loops run, and where it lies only where nothing else tells two apart;
  a name found as a face is, by a number its sides share and on one end kept, or reported split or
  gone (#582)
  File: `solid/src/brep/names.rs`, `brep/names/found.rs`, `solid/src/body/names.rs`
  Way in: `EdgeName`, `VertexName`, `Lost`, `brep::Body::edge_names`, `vertex_names`,
  `names_rooted`, `find`, `find_rooted`, `Body::edge_names`, `vertex_names`, `lost`
- Every edge of an exact body handed out under its name with the points it is drawn through: the
  very samples its triangles stand on, cut the way they were, a closed edge ending where it starts —
  what the view lights and picks an edge of the part by (#920)
  File: `solid/src/body/names/drawn_edges.rs`, `solid/src/brep/tessellation.rs`,
  `solid/src/body/drawn.rs`
  Way in: `Body::drawn_edges`, `DrawnEdge`, `brep::Body::edge_lines`, `Cut::cutting`
- How finely a round part is drawn far from the origin: a rounded knob and a disc 3 m away drawn as
  they are with a corner of their box there, and a part whose box holds the origin with the
  triangles it had before (#1347)
  File: `solid/tests/a_round_part_far_from_the_origin_is_drawn_as_finely_as_one_beside_it.rs`,
  `solid/src/brep/combine/tests/doubt.rs`
  Way in: `Body::triangles`, `Body::reach_of_its_own`

| What one is after | File | Way in |
| --- | --- | --- |
| How two surfaces of the exact kernel meet, decided once | `solid/src/brep/relation.rs`, `brep/meet.rs`, `brep/canonical/` | `relation`, `crossings`, `Meeting` |
| A B-spline surface or curve, its pieces, its nearest place, and the body no step is taken on | `solid/src/brep/knots.rs`, `brep/surface/spline.rs`, `brep/curve/spline.rs`, `brep/analytic.rs` | `SplineSurface`, `SplineCurve`, `Broken`, `Analytic` |
| An edge on a free-form face, how far one reaches, what it weighs | `solid/src/brep/domain/traced/cast.rs`, `brep/trace/cast.rs`, `brep/knots/furthest.rs`, `brep/volume/spline.rs` | `Cast`, `furthest`, `settled` |
| A line met with a free form; its triangles | `brep/ray/hits/spline.rs`; `brep/tessellation/bends.rs`, `outline/spline.rs` | `on_spline`, `Bends` |
| Join and cut on the exact kernel | `solid/src/brep/combine.rs` and `combine/` | `Body::joined`, `Body::cut_by` |
| The exact kernel's triangles, every edge sampled once | `solid/src/brep/tessellation.rs` and `tessellation/` | `Body::triangles(tolerance)` |

- A body built from a listing rather than laid by an operation: its faces and edges answering to
  their rank in the listing, a ring with an edge ending on the cut of its chart cut elsewhere and a
  ball whose rim runs through a pole of its own read about another axis before it is laid, but where
  two arcs only join there and a cylinder stands on its axis (#1209),
  its surfaces shared where a raise or a turn would share them, each curve two walls meet along
  read from the reference of the wall its face is laid on (#1209), its scale
  read from its own reach and each corner made to lie on the surfaces of the faces round it, tidied
  and verified as an operation's result is; laid again at a slack of its own where its corners stand
  off the edges that end there or the faces round them by more than its tolerance, so that a later
  step takes it (#1290), and refused by the edge furthest off where that slack is past the widest
  asked for or would take two places of the body for one; declined when the listing bounds no solid
  or the kernel cannot draw it whole (#1185), and held by its reader, each face apart and all of them
  together, to the volume it is drawn at, as near as its triangles tell it (#1209)
  File: `solid/src/brep/listed.rs`, `solid/src/brep/listed/charted.rs`,
  `solid/src/brep/listed/rewalled.rs`, `solid/src/brep/listed/off.rs`,
  `solid/src/brep/listed/room.rs`, `solid/src/brep/scale.rs`, `solid/src/body/exact/listed.rs`,
  `solid/src/brep/volume/shares.rs`
  Way in: `brep::Body::listed`, `Body::listed`, `Unlaid`, `charted`, `rewalled`, `slack_wanted`, `furthest`,
  `crowded`, `Stretch::approaches`, `Scale::slack`, `Scale::hair`, `tidied`, `Laying`,
  `measures_what_it_draws`, `Body::shares`, `Drawn::shares`, `brep::Body::folded`

| What one is after | File | Way in |
| --- | --- | --- |
| Which side of a line or of an edge a point stands on, and which way a loop turns, decided exactly: the triangles' sweep and folds, the laid profile of a turn (#585) | `solid/src/orientation.rs`, `orientation/expansion.rs` | `turn`, `rotation`, `beside`, `Expansion` |
| The rules every solid must keep, for the tests | `solid/src/soundness.rs` and `soundness/` | `closed`, `uncrossed`, `Lines`, `repeatable`, `campaign`, `listed` (an exact body's listing held to its geometry) |
| Whether two triangles cross or lie on each other: the one definition the tessellation's folds refuse a flip by and `uncrossed` reads, with `NEAR` and `reach` (#762) | `solid/src/brep/crossing.rs` | `crossing`, `Facet`, `NEAR`, `reach` |
| Whether a whole surface passes through itself, every two of its triangles near each other weighed: what a drawing is cut again by, and `uncrossed` reads (#786) | `solid/src/brep/crossing/whole.rs` and `whole/` | `first_crossing` |
| The ways a body cut wrong is cut again, finer, with the relays of a third wall dropped or with the places two edges touch at joined, in the order they are tried (#755, #786, #866, #872) | `solid/src/brep/tessellation.rs`, `tessellation/contact/own.rs`, `tessellation/sampling/touches.rs` | `Cutting`, `AGAIN`, `contact::relays`, `Samples::join_touches` |
| How many triangles may be looked at for the folds of a body that stay before a cut is given up, and the one way tried then (#1335) | `solid/src/brep/tessellation.rs` | `LOOKED_AT`, `LOOKED_AT_EACH`, `ONCE_GIVEN_UP` |
| The triangles near one, and along its sides, without trying them all, as the folds are undone (#1335) | `solid/src/brep/tessellation/folds/nearby.rs`, `folds/sides.rs` | `Nearby::near`, `Sides::beyond`, `Folds::given_up` |
| Whether a surface passes through itself along a line of edges, which no two triangles show alone: the one rule `uncrossed` reads and the folds' clear flips are held to (#768) | `solid/src/brep/crossing/lines.rs` | `Lines`, `passes_along` |
| Solids drawn at random, shrunk and printed as Rust | `solid/tests/random_solids/` | `Case::drawn`, `Case::smaller`, `check` |
| A campaign over random solids | `solid/tests/every_solid_keeps_its_rules.rs` | `a_campaign_of_random_solids_keeps_every_rule` |
| A campaign over random parts, every gesture undone | `part/tests/an_undo_gives_back_the_part.rs` | `undoes` |
| What the campaigns found, waiting on their issues | `solid/tests/what_random_solids_found.rs` | `#[ignore = "#n"]` |
| #498's eighteen rows, the exact kernel held to the arithmetic, beside OpenCascade as #447 quoted it | `solid/tests/a_bored_cylinder_on_two_kernels.rs` | `a_bored_cylinder_on_two_kernels` |
| The sixteen cases on the exact kernel, each counted by hand, and the cuts along a conic held to their arithmetic | `solid/tests/the_exact_kernel_joins_and_cuts.rs` | |
| Bores and slanted faces, cut in parts laid at a slant, along an ellipse where they meet (#552); two bores crossing at a skew angle, built since #577 | `solid/tests/a_slant_far_from_a_bore.rs` | `keeps_every_rule` |
| Every face of the exact kernel keeps its number through raises, joins and cuts, and when a size changes | `solid/tests/faces_keep_their_numbers.rs` | |
| Random solids on the exact kernel, held to the arithmetic along every line | `solid/tests/random_exact_solids.rs`, `solid/tests/random_solids/{along,arithmetic,kernels,outlines}.rs` | `Kernel`, `Exact`, `Application`, `held_to_arithmetic`; the campaigns under `--ignored` |
| Turns of straight profiles on the exact kernel, slanted runs included, held to Pappus's volume and to the same profile raised in slabs | `solid/tests/the_exact_kernel_turns.rs` | its smoke campaign under `--ignored` |

- Random turns among prisms, on the exact kernel and through `Body`, held to the arithmetic;
  profiles holding arcs drawn in a draw of their own, a ball, a ring, a groove, a rounded shoulder
  and the hair cases beside them (#576)
  File: `solid/tests/random_turned_solids.rs`, `random_solids/rounds.rs`,
  `random_solids/drawing/rounds.rs`
  Way in: `Case::drawn_turned`, `drawn_turned_off_the_lattice`, `drawn_slanted`,
  `drawn_slanted_off_the_lattice`, `drawn_tilted`, `drawn_tilted_off_the_lattice`, `drawn_rounded`,
  `drawn_rounded_off_the_lattice`, `Bow`, `tube`, `asks_beyond_the_conics`,
  `asks_a_round_beyond_its_circles`; the campaigns under `--ignored`, `CAO_TRIAGE_DRAW=rounded`
- What the exact campaigns found, in the kernel and in its triangles, and the band where a third
  surface crosses two that touch
  File: `solid/tests/what_the_exact_campaigns_found_in_the_kernel.rs`,
  `what_the_exact_campaigns_found_in_the_triangles.rs`, `the_tangency_band.rs`; the 5 October
  campaigns' seeds by family: `a_crescent_s_tip_under_a_plane.rs`, `a_plane_a_hair_from_a_face.rs`,
  `a_surface_a_hair_from_a_line_of_touch.rs`, `a_rim_grazing_a_ruling_of_touch.rs`
  Way in: `#[ignore = "…"]` for what still fails, its reason starting with the family

What it does: [`extrusion.md`](../../extrusion.md), for the rules and the
campaigns [`soundness.md`](../../soundness.md), and for the exact kernel
[`exact-kernel.md`](../../exact-kernel.md), with its journal
[`archive/exact-kernel-journal.md`](../../archive/exact-kernel-journal.md) and what its campaigns
found [`archive/exact-kernel-failures.md`](../../archive/exact-kernel-failures.md).
