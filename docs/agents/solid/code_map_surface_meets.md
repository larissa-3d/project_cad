# larissa_solid — where two surfaces meet

Where two walls meeting along their curve, the conic a plane cuts, and the cases declined live.
Back to the [crate page](README.md).

- Two walls at any angle meeting along their curve, read in an oblique frame (#577), and the nearly
  parallel pairs declined rather than built — a sliver past decision 11, within the tolerance along
  a stretch, closer than a chord's sag — then let through once the boolean is declined, and kept
  only where the body's drawing holds, in doubt from then on (#706, #720, `combine/doubt.rs`). The
  tessellation lays two cylinders that close on one shared order: their rays in
  `tessellation/contact/leaning.rs`, the line they cross along in
  `tessellation/sampling/crossing.rs`, the wedge beside it in `sampling/wedge.rs`, the faces either
  side cut alike in `folds/lines.rs`, a third wall's two loops in `sampling/meet/twin.rs`
  File: `solid/src/brep/meet/pair.rs`, `brep/relation/at_any_angle.rs`,
  `brep/relation/nearly_parallel.rs`, `brep/combine/related.rs`, `brep/combine/doubt.rs`
  Way in: `Slant`, `walls`, `too_near_to_build`, `closer_than_a_sag`, `Near`,
  `kept_where_drawn`, `Body::doubt`

| What one is after | File | Way in |
| --- | --- | --- |
| A meet's two walls as the body holds them, told by the faces its edge bounds: a wall `Meeting::of` snapped a few ulps onto a touch is still its own wall to every filter of the tessellation (#754) | `solid/src/brep/tessellation/contact.rs` | `contact::held` |

- A cone against a cylinder, an elliptic wall or a cone of another axis, met along the curve read
  along its rulings: the other wall as a quadric, the zeros of `D` sorted into loops, nodes and a
  contact, the curve seen on either wall, the snap onto a touch (#577)
  File: `solid/src/brep/meet/ruled.rs`, `brep/meet/kept.rs`, `brep/meet/ruled/configured.rs`,
  `ruled/local.rs`, `ruled/quadric.rs`, `ruled/seen.rs`, `ruled/met.rs`,
  `ruled/base.rs`, `ruled/node.rs`, `brep/relation/conical.rs`
  Way in: `Ruled`, `Ruled::steadiness`, `Ruled::configured`,
  `Ruled::local_base`, `Ruled::straight_through`, `Quadric`, `Lap`, `nearest_approaches`,
  `Meet::winds_round`
- A cone pair declined rather than built: a ruling along the other wall's axis, a hair off coaxial,
  an apex within the box on the other wall; and, built where the body's drawing holds, a hole in the flank of a
  pointed face (#711) and two walls grazing within a chord's sag (#577) at a place on a face of each
  operand (#907, #720)
  File: `solid/src/brep/relation/conical.rs`, `brep/combine/related.rs`,
  `brep/relation/nearly_parallel.rs`
  Way in: `ruled`, `on_the_apex`, `on_a_pointed_face`, `grazing`, `grazed`

| What one is after | File | Way in |
| --- | --- | --- |
| A face of a cone away from its apex cut in columns between the rulings of its grid, and a turn cut open at an angle no loop only touches (#577) | `solid/src/brep/tessellation/outline/columns.rs`, `brep/tessellation/outline/cone.rs`, `brep/tessellation/outline/cylinder.rs` | `Outline::columned`, `Outline::conical`, `Opened::at` |
| A plane at a slant to a cylinder or a cone, decided into its conic, the rulings through the apex, the ruling it touches along or the apex alone | `solid/src/brep/relation/sliced.rs`, `brep/relation.rs` | `at_a_slant`, `plane_and_cylinder`, `plane_and_cone` |
| The conic a plane cuts a wall along: one formula from an anchor, built from the wall's ruled form, seen on its plane and its wall ([`the_conic_a_plane_cuts.md`](the_conic_a_plane_cuts.md#the-conic-a-plane-cuts-a-wall-along)) | `solid/src/brep/conic.rs`, `brep/conic/built.rs`, `brep/conic/seen.rs` | `Conic`, `Conic::cut`, `Round`, `Arm`, `parameter`, `bounds`, `turning` |

- Two parallel walls, an elliptic one among them, met along the rulings their sections cross or
  touch at, found from the feet of the normals they share; the side one stands on between two
  rulings; the move onto a touch; their triangles on rays from a point inside every wall of a group
  (#571)
  File: `solid/src/brep/relation/walls.rs`, `brep/relation/walls/met.rs`,
  `brep/relation/walls/normals.rs`, `brep/selection/wrapped/above/walls.rs`,
  `brep/canonical/touches/walls.rs`, `brep/tessellation/sampling/abreast.rs`,
  `sampling/abreast/groups.rs`
  Way in: `round_and_elliptic`, `round_beside_elliptic`, `elliptic_pair`, `Relation::Parallel`,
  `Ruled`, `feet_of_touches`, `standing_above`, `onto_a_touch`, `Abreast::of`

| What one is after | File | Way in |
| --- | --- | --- |
| Where a conic crosses a third surface, by the call the other curve of the corner makes | `solid/src/brep/relation/crossing/conic.rs` | `conic_and_surface`, reached from `crossings_given` |
| An edge along a conic sampled for the triangles | `solid/src/brep/tessellation/sampling/conic.rs` | `on_conic` |
| Two edges between the same two vertices, a hair apart, sampled alike (#853) | `solid/src/brep/tessellation/sampling/slit.rs` | `slit::closed` |

- A plane a hair from a straight edge of the other operand it runs along, moved onto the edge with
  its operand (decision 13, #644), but where a wall it carries would part from a wall of the other
  it touches at a point — the node of the curve two perpendicular walls meet along, or the one point
  they share (#837)
  File: `solid/src/brep/canonical/edged.rs`, `brep/canonical/carried/kept.rs`
  Way in: `edged`, `carried_along`, `kept`
- Two faces at a slant — two walls at a skew angle, a wall off a cone's axis — decided clear of each
  other on the faces themselves before the kernel declines; a plane at a slant to a wall asked
  first, so its conic is registered only where faces may meet along it; a band of a torus bounded by
  circles about its axis let through against a plane along that axis or a cylinder of a parallel one
  it only touches where one of its circles does (#700)
  File: `solid/src/brep/combine/clear.rs`, `combine/clear/walls.rs`, `combine/clear/hollow.rs`,
  `combine/clear/round.rs`
  Way in: `clear`, `touching`, reached from `combine/related.rs`; `Wall`, `in_the_hollow`, `beyond`
