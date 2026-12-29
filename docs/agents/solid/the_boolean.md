# The exact kernel: the boolean

Read this page when the work touches the boolean of two bodies in the exact kernel: the overlay of faces on one surface, the regions kept, the numbered steps of the combine, the lean read unstably, the body kept only where its drawing holds.

It holds the section "The boolean".

What is left to other pages: The decisions it reads are on [`deciding_once.md`](deciding_once.md); the curves it meets along are on [`the_conic_a_plane_cuts.md`](the_conic_a_plane_cuts.md) and [`the_curve_two_walls_meet.md`](the_curve_two_walls_meet.md).

Back to the [`larissa_solid` index](README.md).

## The boolean

A classic boolean splits faces against faces. This one splits **surfaces**: all
the faces of both operands lying on one surface, and every curve where another
surface crosses them, go into a single overlay in that surface's parameters.
Flush, touching and coincident faces are then the ordinary path rather than a
special one: a coincident face is a region covered twice, a shared wall a region
covered once from each side.

1. **Identity** of surfaces (decision 1), once the second operand is turned
   square to, or along, a wall's axis, or parallel to a plane, it leans a
   hair off (decision 11),
   moved onto a wall of its radius a hair off (decision 8), and onto a round
   it stands a hair from touching, or a rim on it (decision 12). Before
   them, a sphere the two operands share, read about two axes, is read
   about one (#956, `combine/charted.rs`). A boolean
   declined unsupported is asked once more with either operand's sphere
   that a plane of the other cuts through a pole of its chart read about
   that circle's axis (#938, `combine/charted.rs`), and once more with a
   sphere a bore or a knob through its centre rims near a pole of its chart
   read about that bore's axis, or the one clearest of every circle on it
   (#1209). Declined unsupported still, it is asked a last time with two walls
   too near each other to build, or a hole in the flank of a pointed cone, let
   through, and answers only where the body's drawing holds (11).
2. **Relations** of pairs whose faces' boxes overlap (2, 3).
3. **Corners.** Every edge curve of one operand against every surface of the
   other, and the special points of the relations (4, 5). A curve can only
   leave a face through the other operand's edge, and two crossings can only
   meet where the other operand's faces do, so these are all the corners —
   but for those each band laid out adds, with its lines (9).
4. **Arcs.** Every curve is cut at the corners lying on it, by support, a
   line two planes too near parallel to fix it share laid through its corners
   first ([what is derived](a_round_or_an_edge_a_hair_away.md), #707). An arc
   is kept if it is part of an input edge, or lies inside a face of each
   operand on two of its surfaces, or inside faces of either on two surfaces
   decided to touch (9); kept arcs that are one are one (6).
5. **Overlay** per surface. At each vertex the arcs are ordered by tangent
   angle, ties broken by signed curvature, then by where each stands
   halfway along the shorter, which neither crosses the other before, then
   by the chord a tenth along: a curve two cylinders meet along leaves a
   rim it touches to the fourth power of the way run, and its chord a
   tenth along stood 8e-10 off the rim's (5543224272); two such curves of
   different lengths, a tenth along each, were read at places at different
   distances, the shorter one's below the longer though it runs above
   (5544515442) — a last tie declines. Where each stands comes before the
   curvatures where these turn the two apart by no more than a billionth of
   a radian over that way: the curve two walls meet along bends 3e-10
   towards a rim at a corner between two places it touches it at, and runs
   away from it (122431270514532, #707). Where each stands is read once it
   has run the same length: along a conic, whose parameter does not run at
   one speed, by measuring it, for read as a share of the parameter an
   ellipse leaving the end of its major axis stood further along than its
   osculating circle, which bends more, and the two were ordered backwards
   (5585700934, #574).
   Cycles are traced, then grouped into regions by a ray up the second
   parameter from each cycle's top. Each region gets an interior point. On
   a cone each arc ending at the apex ends at a vertex of its own, at the
   angle it arrives at, since the apex's own angle is rounding; the floor
   joins them, and closes below a face holding the apex within it, so that
   the region at the tip is bounded. A sphere's or a torus's pole is laid the
   same way (#576). No region keeps a stretch of the
   floor.
6. **Winding.** For each operand, a region is covered with the surface's
   normal, against it, or not at all. Covered gives the winding on each side
   of it; not covered gives the same winding on both, from an exact ray cast
   through that operand's faces, retried along another direction when it
   grazes or lands near an edge. Twin regions of two surfaces are wound
   once, together (6). A region standing within `EPS` of a face of that
   operand all across is wound as the pair was decided, not by a ray (7).
   A region is read at another point of its chord where
   its own stands on a corner of its surface: a corner inside a region is
   where another surface touches it at a point, and a ray from there is
   taken on whichever side of that surface rounding leaves it. The points
   within `EPS` of a surface that is neither the region's nor one it stands
   beside are read last (#707): a post dips 7e-10 into a bore's wall at the
   very point the wall was read at, and the join lost the whole wall
   (354000000004266).
7. **Selection.** A region is kept when the operation — or, or and-not — says
   something different on its two sides; its outside is the side where the
   operation is false. One rule gives coincident faces once, drops a shared
   wall, and leaves a non-manifold edge its four uses. A plane holding a
   cone's axis is read against the cone on either lobe the two rulings part
   it into, the axis side all round; a place at the very angle of a ruling
   is on neither. A face on a surface of a round's axis is read against the
   round on the side of each rim its pair was decided along — along a rim
   the two only touch along, the one whose meridian bends more towards the
   other's normal there (`selection/wrapped/above/round.rs`).

   **A sphere or a torus in the overlay** (#576). Its pairs with the
   surfaces of its axis give `Relation::Rims` — one or two circles, a touch
   decided once — and `Relation::Meridians` for a plane holding the axis;
   both are laid as a cone's circles and rulings are, each circle built
   from the frame so that it is the very circle the cylinder or the plane
   beside it shares. A rim two surfaces only touch along is built as that
   one circle, with no band and no move. `clear` may pass a face beside a
   round apart where no conic is asked — a block beside a ball knob or
   standing in a ring's hole (`combine/clear/round.rs`). A ring's chart is a
   window one turn wide along the meridian, cut at the antipode of its seam,
   and a piece of surface the cut runs through is read as a region against
   the window's bottom and another against its top, or as one region
   bounded by both: the regions using the two floors along one stretch are
   one region, and its loops are walked again through the cut, the two arcs
   of an edge the cut parts one use of it (#623,
   `selection/parted/glued.rs`). `combine/seamed.rs` still moves the cut,
   before the regions are read, into a band the operation keeps no face of
   where it can, and off a latitude circle or a vertex lying on it always,
   to the middle of the widest band between them and their antipodes: on
   the cut, a circle would be read along the window's top, over the floor,
   and the antipodes keep the seam off them too, the window's middle where a
   whole ring's face is sampled — on the crest a slab rests on, the sample
   would read inside the slab. A rim along which another surface only
   touches a whole ring parts nothing (#576), but where a cylinder holding
   the ring within it touches its outer equator (#644,
   `selection/parted.rs`): the ring's triangles stand a hair inside the
   circle for some way on either side of it, and so do the bore's chords
   between two of their steps, and the two crossed unless they share the
   circle (5585606247). A post in the ring's hole parts nothing: the ring
   stands outside the post's chords along its inner equator.
8. **Assembly.** Kept regions become faces and their arcs edges. Faces on one
   surface with one side are merged across an arc nothing else uses; two edges
   on one curve meeting at a vertex nothing else uses become one; a circle
   that loses its last vertex becomes a ring. A vertex lying on the surface of
   another face is used by it: there the curve touches that face's wall, a
   pocket's rim a lying wall it reaches at one point, and the wall's triangles
   take a sample. A step that covered the faces round a corner may name it
   cleared (`Body::rejoined_at`): there a flat face counts only where the box
   its boundary spans holds the corner, so a rib's side that a fill at its
   foot covers up to above the rib's end corner (#778) no longer keeps the
   plate's top meeting the rib's end along two edges. A boolean names no
   corner cleared, and joins as it did. No seam is left for a later operation
   to read again: an operand's edge inside a face of the other, a hair off
   whatever a later, larger tolerance takes the face's surface for.
9. **Verification.** The listing is checked before the body is handed back.
   What the kernel cannot verify it does not answer: a face of a sphere or a
   torus whose loops its surface cannot trace is declined, since the poles
   it holds, and its volume, are read off them (#945).
10. **A lean read unstably** (#552, `combine/unstable.rs`). Once decision 11
    has turned the second operand, a plane of one operand and a cylinder, a
    cone, an elliptic wall (#571), a sphere or a torus (#576) of the other,
    their faces near enough to meet and not standing
    clear, may still lean off square to the wall's axis, or off along it,
    by more than the relations read as none and by a sine under a thousandth.
    So may two walls, one of each operand, off square or off parallel to
    each other (#577): the `Lean` is then `Across` or `Abreast`, and the
    panel names the two axes nearly square, or nearly parallel
    (`extrusion.unstable_across`, `extrusion.unstable_abreast`).
    The conic it cuts divides by that lean, so the step's rounding is
    magnified up to a thousand times: built, it may change for a change too
    small to see. The step is built as drawn and the body carries the least
    such lean, `Unstable` with its `Lean` and its degrees, which the
    interface says to the user (Tom's decision of 2026-10-10: never
    blocked). A decline stays a decline, with its own reason. Only pairs
    across the two operands are read, so a later step never notes an
    earlier one's lean, and a body handed back whole, where nothing was
    combined, carries no note.

    A lean the relations read as none is not noted (#1422): `parallel` and
    `square` (`relation.rs`) take two directions for exactly so while twice
    the sine times the reach is within the tolerance, a sine of 5e-10 or some
    3e-8°. The pair is then cut along a circle or lines, and nothing divides
    by the lean; nor does the hyperbola of a plane along a cone's axis and off
    it, nor the curve of two walls crossed (`meet/pair.rs`), which divides by
    the sine of the angle between them, close to one. A sketch settled leaves
    leans of 1e-12, on one face while the opposite one stands exact, so that
    no one turn of decision 11 lays both. The bound is read by
    `reads_as_none`, at the scale the pair is related at.

    Two limits. On a body read from a file with a slack, and on all that is
    made from it, the bound widens to the slack over twice the reach: with the
    widest slack taken, 5e-3 mm, 0.003° at a reach of 50 mm. A lean drawn
    under it is silent too; the volume follows it all the same. And a surface
    a hair from touching another, or a plane a hair off a ring's axis, may be
    built otherwise for a lean under the bound: the offset is what is
    delicate there, and it is as silent on a square part.

    Why a thousandth of a radian, some 0.057°: it is where the kernel already
    stops trusting a near-parallel pair — two planes stop fixing the line
    they share (`canonical/planes.rs`), a surface stops parting a band across
    (`combine/band.rs`) — and past it rounding is magnified less than a
    thousand times, a ten-thousandth of the tolerance. Every hair the tilted
    draw makes, 1e-3° at most, is inside. On 20 000 fresh tilted seeds with
    decision 11, one case in eleven kept a lean in the band, and those
    failed at 1.4 %, against 0.18 % for the others; a bound of 1e-4 would
    miss the wedges of a hundredth of a degree, which are among the
    failures. A draft drawn under 0.057° gets the notice, and nothing else.
11. **A body in doubt** (#706, #720, #711, `combine/doubt.rs`). Two walls
    nearly parallel and too near each other to build (`too_near_to_build`),
    a cone grazing a wall without meeting it (`grazing`), or a hole in the
    flank of a pointed cone, at whatever angle (`on_a_pointed_face`), are
    declined where they are related, as `Near::Declined` says. Where the
    whole boolean is declined unsupported so, it is asked again with
    `Near::Built`, which lets such a pair through, two cylinders or one with
    an elliptic wall or a cone in it; a boolean with no such pair stops
    there, at the end of its relations, since it would answer as before. No
    other decline is lifted: not a relation the kernel does not build.

    The body made that way is drawn at the coarsest tolerance a consumer is
    expected to draw at and at the view's, and is kept only where every face
    is cut, and the triangles are closed and do not cross, at both. It then
    carries `Body::doubt`, which is saved with it and stays with it when a
    step lays it again without a boolean (`Body::told_as`). Any later boolean
    with an operand in doubt is looked at the same way, whether or not it
    lets a pair through: a step reaching further is drawn coarser, and may
    cross the pair without touching it. What is not kept is declined
    unsupported, whatever the boolean said, since the pair let through is why.

    It is looked at rather than predicted because no cheap rule tells which
    pairs cross. The price is paid by those steps alone: a boolean that
    answers at the first asking, on operands not in doubt, is never drawn.
