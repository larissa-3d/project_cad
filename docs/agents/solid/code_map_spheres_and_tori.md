# larissa_solid — spheres, tori and the faces that round

Where a sphere and a torus, how they meet other surfaces, their triangles and the distance between two names live.
Back to the [crate page](README.md).

| What one is after | File | Way in |
| --- | --- | --- |
| A sphere and a torus: their placement, the chart `(θ, φ)` the two share, the poles, the meridian circle read against a coaxial line or circle (#576); how near a sphere, a torus or a cone a line's root stands to be on it (#1328) | `solid/src/brep/surface/sphere.rs`, `brep/surface/torus.rs`, `brep/surface/round.rs` | `Sphere`, `Sphere::through`, `Torus`, `Torus::through`, `round`, `Round`, `poles`, `meridian`, `windowed`, `rounding` |

- How a sphere or a torus meets a plane square to or holding its axis, and a coaxial cylinder, cone,
  sphere or torus: rims with a touch decided once, meridians and their poles; a sphere and a plane
  at a slant along a circle, and a sphere and a cylinder of another axis along the loops its rulings
  pierce it in (#805); a ring and a cylinder square to its axis through its tube, or a plane through
  its centre leaning past the planes that cut it along two circles, along two loops (#624); and the
  pairs it declines — any other plane at a slant to a torus, any other wall of another axis against
  a torus, a cone or a round of another axis off a sphere's centre, an elliptic wall (#576)
  File: `solid/src/brep/relation/round.rs`, `brep/relation/revolved/arc.rs`,
  `brep/relation/crossing/round.rs`
  Way in: `round`, `pierced`, `read_through`, `Meridian::Arc`, `Relation::Rims`,
  `Relation::Meridians`, `line_and_sphere`, `line_and_torus`, `circle_and_sphere`,
  `circle_and_torus`
- The curve a cylinder of another axis meets a sphere along, read as a pair of walls with the sphere
  second, and seen in the sphere's `(θ, φ)`, its angle unwrapped once along each loop (#805)
  File: `solid/src/brep/meet/pierced.rs`, `brep/meet/seen/ball.rs`, `brep/domain/traced/round.rs`
  Way in: `Pair::pierced`, `Section::Ball`, `Wall::Sphere`, `Meet::charted_on_the_ball`,
  `seen_on_the_ball`
- The curve a cylinder square to a ring's axis meets it along through its tube, read along the
  cylinder's rulings as two loops and seen in the cylinder's `(θ, h)` and the ring's `(θ, φ)`; the
  ring's chart cut off every angle a loop spans, and a face bounded by such loops alone holding the
  whole cut where each is a hole (#624)
  File: `solid/src/brep/meet/tube.rs`, `brep/meet/reading.rs`, `brep/meet/meeting.rs`,
  `brep/combine/seamed.rs`, `brep/chart.rs`, `brep/domain/traced/round.rs`,
  `brep/domain/floor/round/ring.rs`
  Way in: `Tube`, `Reading`, `Meet::reading`, `Wall::Torus`, `reseamed`, `holds_the_cut`
- The two ovals a plane through a ring's centre cuts it along at a slant, past the planes that cut
  it along two circles, read along the ring's meridian from the bottom of its chart's window and
  seen on the plane and in the ring's `(θ, φ)`; each read in the overlay from floor to floor as a
  whole meridian is, the band between them closed along the cut — the other way round on a flipped
  face — its flux read in the ring's window and cut where the oval runs most steeply (#624)
  File: `solid/src/brep/meet/spiric.rs`, `brep/selection/parted.rs`,
  `brep/domain/floor/round/ring.rs`, `brep/volume/round.rs`, `brep/volume.rs`, `brep/meet/alike.rs`
  Way in: `Spiric`, `sectioned`, `Spiric::steep`, `Wall::Plane`, `floor_to_floor`, `wraps`,
  `closing`, `Meridian::density`, `panels`, `Meet::own`
- A coaxial plane, cylinder or cone a hair from touching a sphere or a torus, or from a rim on it,
  moved onto it with its operand — along the axis, or grown away from it (decision 12, #626)
  File: `solid/src/brep/canonical/tangent.rs`, `brep/canonical/carried/across.rs`,
  `brep/relation/round/gap.rs`
  Way in: `tangent`, `unbroken`, `standing`, `Move::Across`, `Across`, `carried_by`, `untouched`,
  `off_the_rim`, `Gap`
- A face of a sphere or a torus cut into triangles: the round's grid of angles and rows, a meridian
  arc sampled on the rows, the face laid out square to its chart with its poles as floors, and cut
  in strips between the rows on a lattice added inside it (#576), a row within a hundredth of a step
  of a rim left out unless a wall running beside the face from that rim ends on it and every sample
  of the rim stands at one of the face's angles (#956, #1127)
  File: `solid/src/brep/tessellation/sampling/round.rs`, `brep/tessellation/outline/round.rs`,
  `outline/round/floors.rs`, `outline/strips.rs`, `outline/knife.rs`
  Way in: `Rounded`, `on_meridian`, `rows`, `rows_keeping`, `knife::ends`,
  `knife::ends_on_the_grid`, `Outline::rounded`, `Floors`, `Lattice`, `Outline::stripped`
- The rim a bend shares with a straight pipe, a cone, a ball or a second bend, a meridian of one or
  more rounds, sampled at the places of every face it bounds (#1311)
  File: `solid/src/brep/tessellation/sampling/rim.rs`
  Way in: `rim::of_edge`, `merged`, `levels_along`, `on_circle_by`
- A face of a sphere that no other chart cuts, bounded by the curve a cylinder meets it along or by
  circles of several axes — a ball bored or notched off its axis, or cut by flats whose planes are
  not parallel, a band such a curve or two such circles wind round — laid out in the sphere's
  `(θ, φ)` with its poles as floors and its walls split at the rows, then swept and refined as the
  central chart is (#805, #940); a circle of another axis sampled where it crosses each angle of the
  sphere's grid, so that a band is cut open at one (#940), the first no other sample stands beside
  (#1110), and, where its wall stands close to another, every circle of both there too, so that a
  ring a hair wide between it and a rim is drawn (#1109)
  File: `solid/src/brep/tessellation/outline/pierced.rs`, `brep/tessellation/sampling/axis.rs`,
  `brep/tessellation/contact.rs`, `outline/round/floors.rs`, `outline/cylinder.rs`
  Way in: `Outline::pierced`, `pierces`, `walls_split`, `Axes::widened`, `Axes::crossed`,
  `contact::paired`, `crossings`, `Floors::openings`, `clear_first`
- A face of a ring bounded by the loops a cylinder bores its tube along alone — a ring with holes in
  its tube — laid out in the ring's `(θ, φ)` as the whole window, opened at an angle of the grid no
  hole comes near and closed along the cut on lattice points; or the band between two ovals a plane
  cuts it along, each a wall from the cut to the cut; swept, then refined as the central chart is,
  each triangle read against the ring by its own measures (#624). Any other face on a ring with such
  a curve — a disc of the ring inside a bore, a band holding holes besides two ovals — is left
  uncut, and the step declined `Undrawn`
  File: `solid/src/brep/tessellation/outline/tunnelled.rs`,
  `outline/central/refinement/measured.rs`, `brep/tessellation/sampling/meet.rs`
  Way in: `Outline::tunnelled`, `Outline::holed`, `Outline::banded`, `Measured`, `Lifted::measured`
- The strip of such a face, or of one `charted.rs` lays in the sphere's `(θ, φ)`, between an equator
  a cylinder's face touches it along and the next row of the grid inside it, laid on the row's
  lattice points as the strips lay it, the row's chords and the strip's two ends boundaries the
  refinement never cuts, so that its triangles lean inside the wall's chords (#1112)
  File: `solid/src/brep/tessellation/outline/touched.rs`
  Way in: `touched`, `Outline::along_touched_latitudes`
- A face of a sphere its `(θ, φ)` chart cannot lay out, for whatever reason — a great circle tilted
  across the axis among them — cut on its central projection about the axis of the narrowest cap
  holding its samples: the polygon of its edges' samples swept, then refined inside, each point
  added lifted onto the sphere, until every triangle stands within the tolerance; left open past
  some 87° from that axis or where its region on the chart is not bounded; given to the next chart
  where a point it adds stands inside a wall the face meets along the wall's circle but outside that
  circle's chords, as beside a knife-edge rim, where the strips about the wall's axis keep their
  rows out of that band too (#1138); and a circle lying on a sphere about another line read as the
  sphere's own where its ends are sampled (#800)
  File: `solid/src/brep/tessellation/outline/central.rs`, `outline/central/cap.rs`,
  `outline/central/refinement.rs`, `outline/knife.rs`, `brep/tessellation/sampling/ends.rs`
  Way in: `Outline::cut_of`, `Outline::central`, `Chart`, `bounded`, `cap::axis`, `refined`,
  `knife::within_the_walls`, `knife::Band`, `Sphere::carries`

| What one is after | File | Way in |
| --- | --- | --- |
| The floors of a round: its pole lines, a whole ring's seam, a round face closed without a loop, and a circle seen in the chart's parameters (#576) | `solid/src/brep/domain/floor/round.rs`, `brep/domain/traced/round.rs` | `Pole`, `poles_of`, `closed_round`, `seam`, `floors_round`, `holds` |
| The poles a face holds, at most two, the cone's apex among them, and the merge they refuse (#576) | `solid/src/brep/topology/poles.rs` | `poles_held`, `hold_poles`, `poles_within` |
| Where a face on a sphere or a torus bulges past its edges along a direction, kept where the face holds it: what its box, the body's bounds and reach, the ray's boxes and a slanted pair's clearance read off it, never the whole surface (#576, #625) | `solid/src/brep/topology/bulges.rs` | `bulges`, `bulges_held` |
| The exact volume of a round face: the flux of the position through it, anchored at a pole or an edge's start and read from the anchor, with the far pole's floor (#576, #1316) | `solid/src/brep/volume/round.rs` | `round_anchor`, `round_floors`, `Meridian` |

- The exact area of a face, read on its true surface along the same loops, anchors and floors as its
  flux, of the 1-form whose derivative is the area element — never off its triangles; none for a
  mesh or a drawing clipped behind a plane (#1197); negative on a flat, a wall or a cone
  turned over in its loops, which a STEP file is refused by before it is drawn, past what rounding
  takes off it so far from the origin (#1346)
  File: `solid/src/brep/volume/area.rs`, `brep/volume.rs`, `solid/src/body.rs`
  Way in: `brep::Body::area`, `turned_over`, `Integrand`, `Meridian::integrating`, `Body::area_of`
- What closes the boundary the volume and the areas are read over, where an edge ends short of its
  vertex or stands off a face that uses it: the stretch run on to the vertex, on every surface, and
  the strip from the edge to its foot on the face, along which such an edge is read; nothing where
  both stand within the rounding of the reach (#1317). It reads how fast a place moves on a surface
  as its parameters do, and how fast the parameters move as the place does
  File: `solid/src/brep/volume/closing.rs`, `solid/src/brep/volume/quadrature.rs`, `brep/surface/speeds.rs`
  Way in: `Body::closing`, `Reading`, `ROUNDINGS`, `Surface::tangents`, `Surface::pace`
- The surface a face is integrated on: its own, but for a plane whose face stands far from the
  origin of the plane's parameters against its own size, read from the face, so that what gap the
  rounding leaves in its loops costs no more than the face's size (#1316)
  File: `solid/src/brep/volume/plane.rs`
  Way in: `Body::read_on`, `FAR`
- The shortest distance between two vertices or edges of an exact body, by their names, whichever
  comes first, and the length of an edge between its own ends, on the true points and curves, never
  on the points they are drawn through: a line's and a circle's length, nearest point and two lines'
  nearness in closed form; an ellipse's and a meet of walls' length by the volume's quadrature and
  panels; any other nearness sampled then closed in on by golden sections, along the stretch whose
  nearest point costs most, two edges in their names' order so that either order reads the same; a
  face's perimeter, the length of every edge its loops use once, a seam or the edge between two of
  its pieces left out, none round a whole ball; none for a mesh, a drawing clipped behind a plane or
  a name the body no longer finds (#1197); the same between an element of one body and one of
  another (#1216)
  File: `solid/src/body/distance.rs`, `solid/src/brep/stretch.rs`, `brep/volume.rs`
  Way in: `Element`, `Body::distance_between`, `Body::nearest_points_between`,
  `Body::nearest_points_to`, `Body::length_of`,
  `Body::middle_of`, `Body::perimeter_of`, `brep::Body::perimeter`, `brep::Body::stretch`,
  `Stretch::nearest`, `Stretch::nearest_to`, `Stretch::middle`, `Stretch::length`, `gauss`, `panels`

| What one is after | File | Way in |
| --- | --- | --- |
| A ray through a sphere by its quadratic, through a torus by the quartic bracketed between the critical points of its level, four hits at most and a graze doubtful (#576) | `solid/src/brep/ray/hits.rs` | `Hits::At` |

- How far a round face stands from a line read off its surface, a face beyond a round or in the
  hollow a torus's face leaves about its axis (#1402) passed apart, and which side of a coaxial pair a face stands on read from the rims — the
  surface whose meridian bends more towards the other's normal along a touching rim (#576)
  File: `solid/src/brep/combine/clear/round.rs`, `brep/selection/wrapped/above/round.rs`
  Way in: `all_round`, `beyond`, `in_the_hollow`, `nearest`, `across_the_rims`, `rounded`, `bending_more`

| What one is after | File | Way in |
| --- | --- | --- |
| A boolean keeping what it keeps of a whole ring from straddling the chart's cut: the cut moved into a band no face is kept of before the regions are read (#576) | `solid/src/brep/combine/seamed.rs` | `seamed` |

- A boolean declined unsupported asked again with a sphere a plane of the other operand cuts at a
  slant through a pole of its chart read about that circle's axis, where every other circle on it
  stays clear of the new poles (#938), a bore, a knob or a ring whose axis holds its centre meeting
  it all the same (#1107); and once more, where such a bore or knob is refused for a rim near a pole
  of the chart (#962), with the sphere read about the axis of that bore, or the one clearest of
  every circle on it (#1209)
  File: `solid/src/brep/combine.rs`, `combine/charted.rs`, `brep/relation/round.rs`,
  `brep/surface/sphere.rs`
  Way in: `combine`, `charted`, `cleared`, `whatever_its_chart`, `Sphere::about`
- Where the chart of a ring may be cut and a ball have its poles clear of the edges on it, asked by a
  boolean of what it lays and by a body read from a file of what is written there: the widest band
  the edges leave free, the curves a cylinder bores the tube along following the cut, the axis whose
  poles stand furthest from every circle, and the axis a ball read from a file keeps, a cylinder
  standing on it and two arcs of its rim joining at its pole (#1209)
  File: `solid/src/brep/chart.rs`, `brep/combine/seamed.rs`, `brep/combine/charted.rs`,
  `brep/listed/charted.rs`
  Way in: `cut_at`, `bands`, `widest`, `followed`, `off_the_poles`, `clearest`, `gap_to_a_pole`,
  `cut_off_the_edges`, `turned_off_the_poles`, `walled_about`

| What one is after | File | Way in |
| --- | --- | --- |
| Two spheres of one centre and radius one surface whatever axes they were turned about: a sphere met by a surface whose axis holds its centre as the sphere read about that axis, and a sphere both operands hold read about one axis before the boolean (#956) | `solid/src/brep/relation/round.rs`, `brep/combine/charted.rs` | `against`, `read_about`, `about_its_centre`, `aligned` |
| The listing of a round held to its own meridian circle, its poles and its chart's cut (#576) | `solid/src/soundness/listed/round.rs` | `Tube`, `of_sphere`, `of_torus`, `rise`, `poles` |
