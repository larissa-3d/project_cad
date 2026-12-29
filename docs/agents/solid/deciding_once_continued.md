# The exact kernel: the relation of a pair of surfaces, continued

Read this page when the work touches how a pair of surfaces is decided apart, touching, tangent or crossing: cones, spheres and tori against surfaces of their axis, a plane at a slant to a wall, two conics.

It holds the second half of decision 2 of the section "Deciding once", which [`deciding_once.md`](deciding_once.md) begins.

What is left to other pages: Decisions 3 to 13 are on the pages that follow, from [`line_and_point_identity.md`](line_and_point_identity.md).

Back to the [`larissa_solid` index](README.md).

## Deciding once, decision 2 continued

   A cone (#536) and a surface of its axis — a plane square to it, a
   cylinder or a cone about it — are two lines of the meridian half-plane
   `(h, ρ)`, each kept at `ρ ≥ 0`, decided once where they cross
   (`relation/revolved.rs`): a circle where they cross off the axis, the
   apex alone where they meet on it (`Relation::Apex`), apart where they
   cross on the other nappe or not at all. A plane holding the axis cuts the
   two rulings (`Relation::Rulings`), each built through its meridian line's
   foot, never through the apex, which a cone a hair from a cylinder holds a
   hundred million reaches away; the apex goes with them where it stands in
   the box. A cylinder, an elliptic wall or a cone off its axis meets it
   along the curve read along its rulings (#577, "A cone against another
   wall"), and declines in the cases named there unless `clear` stands the
   two faces apart. No coaxial pair with a cone grazes and
   none is moved onto a touch: a cone a hair from a cylinder of its axis meets it
   along one exact circle, whatever the band the two stand within `EPS` of
   each other over; nor is a cylinder about a cone's axis moved off it onto
   a touch with a third surface. Two surfaces meeting at the apex alone
   carry no line together: two cones of one apex, each the other's mirror,
   share their rulings as whole lines, one half on each, and a ruling one of
   them shares with a plane holding the axis is never laid on the other's
   (decision 3). A circle lies on a cone's own nappe or nowhere, and one
   within `EPS` of two such cones lies on both: two cones of one apex a hair
   apart in slope stand within it of each other all along their faces.
   A cone whose axis stands a hair off the other's is taken about one axis
   by decision 8.
   A sphere or a torus (#576) is read by its meridian circle, about
   `(h_c, R)` in the half-plane `(h, ρ)` and of radius `r`, against the
   line of that half-plane a coaxial plane, cylinder or cone gives, or the
   circle another sphere or torus gives (`relation/round.rs`,
   `relation/revolved/arc.rs`). A crossing off the axis is a circle about
   the axis — `Relation::Rims`, one or two, each carrying whether the pair
   only touches along it, and a touch decided against `EPS` before any root
   and built as that one circle, so no pair with a round grazes, nor is
   moved onto a touch by this decision: decision 12 moves one standing
   further off, within `G`, before. A crossing or a touch on the axis is `Relation::Apex`. A
   plane holding the axis cuts the round along its meridians —
   `Relation::Meridians`, one great circle for a sphere, two tube circles
   for a torus — with the poles it crosses at as corners, as a cone's apex
   is. Two rounds within `EPS` all round are `Same`, and unsupported where
   no meridian tells them apart. A sphere is round about every line through
   its centre: against a cylinder, a cone or a round whose axis holds its
   centre within `EPS` it is read about that axis, and a round against a
   sphere whose centre its axis holds reads the sphere about its own
   (#956), so that the two meet along circles of that axis, a circle of
   another axis on a sphere turned about another, and two spheres of one
   centre and radius are `Same` whatever axes they were turned about. Such
   a pair is unsupported where one of its circles comes nearer a pole of
   the sphere's own chart than the drawing lays a circle of another axis
   (#962): a shaft of a ball's radius through its centre square to its
   axis touches it along a great circle through both poles, which no trace
   reads. The boolean so declined is asked again with the sphere read about
   the shaft's own axis or, where a circle on it, its own or one the other
   operand meets it along, runs by the poles of that axis, the one whose
   poles stand furthest from them all, its latitudes there aside
   (#1209, `cleared` in `combine/charted.rs`), so that it stays declined
   only where the sphere carries a curve that is no circle or where no axis
   tried stands clear of them all. Any other plane cuts a sphere (#805) along
   the circle about the foot of its centre on the plane, square to the
   plane, of radius `√(r² − d²)`, `d` the centre's distance from the plane,
   written as a product — `Relation::Circle`, a circle of another axis than
   the sphere's — and misses it further than `EPS` off; within `EPS` of
   touching, the plane touches the sphere at that foot alone (#939),
   `Relation::Apex` as at a pole, a corner candidate no edge reaches, so
   that the join holds both and the cuts leave either whole, as a hair
   apart. The circle is a line of no
   chart of the sphere's, and is seen in its `(θ, φ)` as itself
   (`Trace::Tilted`, `surface/sphere/seen.rs`): its angle about the axis
   unwrapped by where the axis pierces the circle's disc, once round a turn
   where it does and back within half a turn of the centre's angle where it
   does not; a circle within `EPS` of a pole has no angle there and is not
   read so. The chart's axis is the one the sphere was turned about, an
   artefact of how it was made: a boolean declined unsupported is asked
   again (#938, `combine/charted.rs`) with a sphere a plane of the other
   operand cuts through a pole of its chart, their faces near enough to
   meet, read about that circle's own axis, where the circle is a latitude,
   and the operand laid again on it, each face holding the poles of the new
   chart it holds. A step that builds is never read so: a plane through a
   pole whose arcs on the sphere are all left out — a wedge beside a ball's
   top — leaves the ball's axis to the bore along it. It is read so only
   where every circle on its faces and every circle the other operand's
   planes cut it along stands clear of the new poles, and no surface but a
   plane, in either operand, is related to it but one whose axis holds its
   centre, a bore, a knob or a ring along its chart's axis or another, which
   meets it along the same circles whatever axis the sphere is read about
   (#956, #1107); the result carries the sphere so read, and a later
   bore or knob along the old axis meets it along circles of that axis, a
   circle of another axis on the sphere so read (#956). Two spheres of one
   centre and radius are one surface whatever axes they were turned about
   (#956): before the boolean, the second operand's sphere is read about
   the first's axis and laid again, or the first's about the second's
   where a circle on the second's faces runs through a pole of the first's
   chart, so that the two share one chart. A face of a sphere or
   a torus whose loops cannot be traced is declined when the body is
   verified rather than read as holding no pole, which lost the cap of the
   pole it held from its volume (#945, `assembly.rs`). A sphere carries
   every circle lying on it, whatever its axis, and any other circle
   crosses it where it crosses the circle its own plane cuts the sphere
   along, the two in one plane (decision 4); the flux through a face
   bounded by such a circle is integrated over panels halving towards
   where it passes nearest each pole, round which its angle about the axis
   turns fastest. A cylinder whose axis does not hold a
   sphere's centre (#805) meets it along the loops its rulings pierce it in,
   one where it takes in part of the ball, two where it passes right through
   it — `Relation::Meet`, read as a pair of walls is with the sphere second
   (`meet/pierced.rs`): on the cylinder `(z − e)² = 2d (y − y₀)`, a root
   vanishing at the low end of the span alone; apart where it misses the
   ball or holds it inside; within `EPS` of a touch from outside or inside,
   or of a figure of eight, unsupported. On
   the sphere the curve is seen in its `(θ, φ)`, its angle about the axis
   unwrapped once along each loop (`meet/seen/ball.rs`), and a loop that
   passes too near a pole to be read so is declined. A cylinder whose axis
   runs square to a ring's and that passes right through its tube (#624)
   meets it along two loops, read along the cylinder's rulings
   (`meet/tube.rs`): each ruling keeps one height over the ring's middle
   plane and one distance from its axis, and meets the outer wall where
   `h = e ± √((ρ − δ)(ρ + δ))`; read only where every ruling stays within
   the tube's height, meets the outer wall twice and passes the inner one
   by, each by more than `EPS`. On the ring a loop is seen in its
   `(θ, φ)`, the chart's cut moved off every angle along the meridian a
   loop spans (`combine/seamed.rs`), a face bounded by such loops alone
   holding the whole cut where each is a hole, and drawn swept and refined
   on the ring's own chart (`tessellation/outline/tunnelled.rs`). A plane
   through a ring's centre whose normal leans from its axis by `β`, past
   the planes that cut it along two circles, `sin β > r / R`, cuts it along
   two ovals (#624), read along the ring's meridian (`meet/spiric.rs`):
   `cos(θ − θ_w) = (g − r cos β sin φ) / (sin β (R + r cos φ))`, a ratio
   within `(−1, 1)` all round, each oval `θ = θ_w ∓ acos` winding once
   round the tube; read only where the plane holds the centre and the two
   ovals stand apart, each by more than `EPS`. The parameter is the angle
   along the meridian from the bottom of the chart's window, so a whole
   oval runs it from its bottom to its top, as a whole meridian does: the
   overlay reads it so (`selection/parted.rs`), the floors close the band
   between two such ovals along the cut (`domain/floor/round/ring.rs`),
   the flux reads its 1-form in the ring's own window (`volume/round.rs`),
   and the band is drawn swept and refined on the ring's chart, closed
   along the cut on lattice points, and closed along the cut the other way
   round on a flipped face, as the face's own loops run — a block under the
   plane less the ring was closed anticlockwise and held one whole ring
   more than the arithmetic. The flux along an oval is cut where it runs
   most steeply, `g sin φ = cos β (R cos φ + r)`: a hair past the two
   circles' planes it swings about the axis within a sliver of the
   meridian, and leaning 17.47° the ring less the block was two hundredths
   off half the ring over panels cut at multiples of π alone. A loop no
   wall's grid marks is sampled halfway round as well as at its start.
   Built, the volume and the drawing checked on a ring of 5 and 1.5: the
   ring less or joined to a cylinder bored through its tube; the ring less
   a block under a slant plane through its centre, leaning anywhere from
   17.47° to 80°; at 30°, the ring joined to such a block, the block less
   the ring, and a part reaching 40 out beside the ring less the block.
   Declined `Undrawn`, a face on the ring none of the drawing's layouts
   takes: the cylinder less the ring, which keeps two discs of the ring
   inside the cylinder, and the bored ring less the block, whose band holds
   the bore's two holes besides the two ovals. Any other plane at a slant
   to a torus or off its axis, any other wall or a round of another axis
   against a torus, a cone or a round of another axis off a sphere's
   centre against it, and an elliptic wall are unsupported, and decline
   unless `clear` stands the two faces apart; none of them asks for a
   conic, so `at_a_slant` answers false. A face nearer a torus's axis than
   the torus's own face stands, by more than `clear`'s room, stands apart
   (`combine/clear/round.rs`, #1402): that face is nearest the axis on an
   edge, at a pole, or on the inner equator where it holds a point of it,
   and is never read further out than it stands. So a hole in the flat top
   a round leaves is built, and one that reaches the round's face, or comes
   within that room of it, is declined.
   A plane at a slant to a wall (#552) — neither square to a cylinder's
   axis nor along it, neither square to a cone's axis nor holding it — is
   decided by `relation/sliced.rs` alone, once the rows above have passed
   it over (`at_a_slant`). Against a cylinder it cuts one ellipse, never
   apart and never touching: a plane along a ruling is square to the axis,
   and reads as before. Against a cone the rows are read in order, space
   before angle, as a cylinder is decided by its gap first: with the apex in
   the box and within `EPS` of the plane, the plane holds the two rulings
   where it runs along the cone (`Relation::Rulings`) when it is steeper
   than the slope by more than the angle `parallel` reads, touches the cone
   along one ruling (`Relation::Ruling`, its apex with it) when it is within
   that angle of the slope, and meets it at its apex alone when flatter;
   with the apex beyond the box, within that angle of the slope, and no
   conic cut, the ruling of touch, with no apex, where it stands within
   `EPS` of the plane at its foot and runs along it across the box — cut as
   a conic, a doubled ruling is nothing, and a face touching a cone along a
   ruling at exactly its slope was refused (5543214149, 5543216778). Where
   a conic is cut, or the plane is steeper, the conic is kept: the rulings
   held there instead broke three bodies the hyperbola held (5543114315,
   5543213205, 5543216548); a
   cut within `EPS` of the axis all round is the point of the axis on the
   plane, as a circle within `EPS` of it is; otherwise the conic on the
   cone's own nappe — an ellipse, a parabola, a branch of a hyperbola, the
   flat on a chamfer among them — or nothing where the plane meets only the
   other nappe (`Relation::Conic`). The conic is built from the wall's own
   ruled form and never forms the apex. Where its vertices stand further
   than ten thousand reaches from the origin it is split at them into the
   arms that cross the box, decided once at the pair's scale. A plane at a
   slant whose faces `clear` stands apart is passed over before any of this,
   so the bodies built before #552 register no new curve. A ruling of touch
   lays no band (decisions 7 and 9 are not extended to it), and no surface
   is moved onto a touch with a cone or onto a conic.
