# The exact kernel: a coaxial surface or a plane a hair from touching, and what else is derived

Read this page when the work touches a coaxial surface a hair from touching a round (#626), a plane a hair from an edge (#644), or what the kernel derives from the decisions rather than deciding again.

It holds decisions 12 and 13 of the section "Deciding once", and its closing paragraphs on what is derived and on determinism.

What is left to other pages: The decisions before are on [`deciding_once.md`](deciding_once.md) and the pages that follow it.

Back to the [`larissa_solid` index](README.md).

## Deciding once, decisions 12 and 13

12. **A coaxial surface a hair from touching a round** (#626). A plane
    square to a sphere's or a torus's axis, a cylinder or a cone about it,
    one of each operand, standing further than rounding from touching the
    round and within `G` — the cylinder's radius against the round's
    equator or its tube's inner or outer one, the plane against a pole or a
    crest — is moved onto the touch. Left a hair `δ` off, the two cross
    along two circles `√(2rδ)` apart, a few ten-thousandths: real geometry,
    but thinner than any triangle laid between them, and the triangles of
    the two faces crossed (5576800624, 5576800706, 5576800899). Moved, the
    pair is decided once as a touch and built as the one circle, as a ball
    end on a shaft of its radius already is. So is such a surface standing
    within `G` of a rim the other operand drew on its round, where the round
    meets another of its own surfaces: a rounded zone cut by its own section
    moved 5e-8 along the axis crossed the zone's sphere a hair under its rim
    and left a ring 1.7e-8 wide on the zone's end, which no ray tells the
    side of (5576809934). A sphere is read about the axis of the cylinder,
    the cone or the rim where that axis holds its centre, whatever its
    chart's (#956): a shaft through a ball turned about another axis, a
    hair under its radius, is laid onto its equator about the shaft's axis.
    A rim is read the same way: a sphere is read about the axis of any
    circle on it, every circle on a sphere having its axis through the
    centre, so a plane a hair off a slanted section or a meridian face is
    laid onto its rim as it is onto a latitude's (`off_the_rim`,
    `relation/round/gap.rs`).

    The second operand moves, with what it built on the surface, as decision
    8 moves it: along the axis for a plane or a cone, whichever operand
    carries the round, and away from it for a cylinder — its radius grown or
    shrunk by the hair, every point of what moves with it taken square to
    the axis by as much (`canonical/carried/across.rs`): a cylinder, a torus
    or a cone of the axis stays one, a plane square to the axis or holding
    it slides along itself, a circle of the axis keeps its centre. A torus
    the second operand carries grows its ring onto a cylinder of the first
    the same way. A sphere the second carries, against a cylinder of the
    first, is no such move — its poles stand on the axis — and is left a
    hair off; so is a move longer than `G`, a cone's along the axis being
    the hair over the share of its slope it moves the line by; and so is
    one decision 8's checks refuse. Nothing the user can see or measure
    moves.

    A hair is closed only where faces of the two surfaces come within `G` of
    the circle: a bar a hair narrower than the rim of a cap far along the axis
    from it was grown onto the rim for nothing (5576873713, shrunk). And a
    move is not made where it would undo what the second operand held exactly,
    each found by the first measure of the decision on the rounded draw, where
    `main` had built the case right: a circle of a round — a rim, or where it
    touches a surface of the other operand — taken off a surface it stood on
    exactly, a ball's equator off the floor of the disc whose wall it touched,
    raised onto the disc's top (5576859311); a surface of the second parted
    from one of the first it was one with, a tool's wall one with a disc's
    shrunk onto a ball a hair inside both (5577024047); or a round of the
    second made to stand otherwise with a round of the first — a cap cut by
    its copy 1e-7 along the axis, laid onto it, lost the lens between the two,
    which a line through it at a slant still saw (5577028782), and a ring
    whose tube is a hair thinner than another's about the same circle, raised
    onto a crest, came to touch it inside along a circle it stands within the
    tolerance of all round (5576883559). Two rounds a hair apart are not this
    decision's. A move refused on its shortest gap is not tried on a longer
    one.

    Snapped, as decision 8 snaps two walls of one radius and #552 lays a
    lean below the tolerance exactly, rather than built both ways and warned
    of as #552 does above its band: the triangles would still have to keep
    two rims a ten-thousandth apart, which is what failed. Nor left to exact
    predicates (#585): the decisions would be exact, the geometry would stay
    thinner than the triangles.

    A plane touching a sphere within `EPS` at a point off its poles (#939)
    is not this decision's, and is not snapped: decision 2 reads it as a
    touch at the foot of the centre, the plane is left where it stands, and
    the drawing lays the sphere's samples there on the plane instead
    (`tessellation/sampling/planes.rs`, `Samples::on_a_touching_plane`).
    Moving the plane would move that face alone, its operand's other faces
    staying, and thin a slab by up to `EPS`/2: 1600 × 1.56e-8 ≈ 2.5e-5 for
    a face 40 by 40, past the billionth of the matter a join of such a slab
    and a ball is held to, 1.65e-5. The two are kept apart on purpose: a
    pole's touch snapped here, an off-pole touch drawn on the plane — taking
    the second into this decision would leave the samples' rule with
    nothing to do.

13. **A plane a hair from an edge** (#644, `canonical/edged.rs`). A plane of
    the second operand parallel to a straight edge of the first that no two
    of its walls bound, within rounding over the edge's length, standing
    past rounding from it and within `G`, over a face of the plane at the
    edge's ends or middle, is moved along its normal onto the edge, with
    what its operand built on it, as decision 10 moves a plane onto another
    (`carried.rs`). A cut at 45° drawn through a point 2e-7 off a block's
    top edge passes the edge by a third of the tolerance: the block's top
    and side cross the cut along two lines that far from the edge and from
    each other, three planes nearly sharing one line, and the kernel read
    the edge on the cut and the lines across it — an edge of the result run
    more times one way than the other, declined `Unverified` (5585500692,
    5585502204). Laid through the edge, the three share it exactly.

    The move is a hair only where the plane crosses every plane along the
    edge within `G` of it, at the gap over the sine of their lean; where it
    does not, the plane is left. A cut 1e-5 degrees off parallel to a
    block's side and 1e-7 off its edge crosses the side half a millimetre
    from the edge, and laid through the edge it takes that strip off: moved,
    blocks that held were refused (5585505134, 5585501810). A wall along
    the edge is not asked: a cut a hair from tangent to a cone along the
    ruling the edge is, laid through it, touches the cone there
    (5585502064). A plane is left too where two such edges stand at gaps
    more than rounding apart, a step a hair high under the cut: laid
    through one, it would pass the other within the tolerance and off it
    (5585505818). Of the thirty shrunk cases of #585's
    tilted draw still declined `Unverified` once decision 11 lays two planes
    parallel, it holds ten; the others are a plane a hair from a turn's rim,
    which cuts a conic, and leans of 1e-5 degrees, in #552's warning band.
    The line two walls touch along is no such edge either: a pin
    touching a disc, the band decisions lay that line, and a block's face a
    hair from it moved onto it was refused (90016363). Nor is a plane moved
    where a wall it carries would part from one of the first's at the node
    their curve crosses itself at, as decision 8 keeps it: a point edge's
    round, its plane square to the point's wall a rounding off the full
    round's edge along the front, was carried down off the node its axis
    crossed the full round's at, and the line where it touches the top
    crossed the full round twice, microns either side of the crown (#837).

Everything else is derived. A vertex lies on a curve when the curve's
support is among the surfaces the vertex lies on and it stands within `EPS`
of the curve: two surfaces crossing at a grazing angle stand within `EPS` of
each other microns from the curve they meet along, and so may a corner on
both, or a corner merged from a chain of places each within `EPS` of the
next; cut there, the curve would end microns from its vertex. Two surfaces
decided tangent are the extreme case: they stand within `EPS` of each other
over a band far wider than it, so a corner on both lies on the line they
touch along only within `EPS` of it and of both. A line or a circle lying on a surface that does not carry it,
only because an arc of it was taken for an arc of the surface (decision 6), is
seen there as the segment between where its ends stand — a circle square to a
cylinder's axis or leaning on a plane only where its stretch stands within
`EPS` of that chord. A circle square to a cylinder's axis that bulges off
its chord there, a rim passing a hair from a ruling it crosses twice, is
seen instead as the curve its own wall meets that cylinder along, between
where its ends stand on it, where its middle stands within `EPS` of it: it
was taken for an arc of that curve, and the cylinder carries the curve.
A circle whose axis runs along an elliptic wall's, and whose stretch
bulges off its chord — the rim of a circular wall in the band where it
touches an ellipse a hair from round — is seen on the elliptic wall as
that wall's own rim at the circle's height, between the angles its ends
stand at, as a cylinder sees a circle off its axis (#574). So is the curve
two perpendicular cylinders meet along, on a wall parallel
to one of them and further than `EPS` from it — two walls of one radius a
hair apart, a crescent: it is seen as the curve that wall meets the other
cylinder along, where its middle stands within `EPS` of it, and in that
wall's own angles otherwise — never in its own wall's, which part from them
by the angle the two axes part by. Which wall is beside is read once, off
the curve's own two cylinders (`Meet::own`). Any other stretch of a circle,
or of the curve two walls meet along, that bulges off its chord on a wall
carrying neither — between the two corners where it passes a hair through
that wall, whatever the angle between them — is seen as the curve that wall
was decided to meet one of the curve's own walls along, a circle's being the
cylinder about its axis, where its ends, its quarters and its middle stand
within `EPS` of it: of several such curves, the one it stands nearest (#853),
the curve of a cone as any other (#1301).
A corner whose support holds three planes spanning space, and no
cylinder but one decided to touch one of its surfaces, stands where the
planes meet — each plane taken for another within `EPS`, the place they fix
moves by more, and the line a cylinder touches a plane along, taken for
the line two of the planes share, is fixed by them: corners found along it,
some on the planes and some on the touch, would lean its edge a hair
across both. A corner on two planes across each other, and on no third
spanning space with them, stands on the line they share, nearest where it
was found, whatever cylinders it lies on: a wall touching one plane a hair
from the other's line puts its corners on that line where it touches, and
the strip of the wall beside an edge leaning between them was drawn
through the plane (8010303); an operand's corner on its own plane, taken
for the body's a hair off by decision 1, stayed a hair off the plane it
lies on, and three samples of that plane's face in a row but for rounding
made a triangle standing upright on the hair (8531226, 80511824). The line
itself is laid by its corners where the two planes are too near parallel to
fix it, under a sine of a thousandth (#707, `combine/cut.rs`, `relaid`):
computed off the planes, it stands off by rounding over that sine, past
`EPS` between two caps 1e-5 degrees apart, and no arc was cut between the
corners on both (352000000003714, 93075255850138). Before any arc is cut it
is laid again through the two corners furthest apart on both planes, where
one of them stands further than `EPS` from it — unless a third surface
carries it, or they stand under a thousand `EPS` apart. A corner that far off
is on the line where both planes pass within a millionth of `EPS` of it
(`Planes::meet_at`), the rule by which two corners on them are one. A triple
of surfaces is
solved from the most degenerate of its three pairs: a tangent line first, then
any line against the third surface, then a circle, then the perpendicular
curve — which is crossed with a surface through the lines that surface makes
with one of its two cylinders wherever it makes any, rather than by scanning
it, since two cylinders crossing at a grazing angle stand within `EPS` of
each other over millimetres of it. What remains are signs of exact evaluations with no tolerance at all —
point in a face, order along a curve, order around a vertex — and the
decisions (from [`deciding_once.md`](deciding_once.md) on) are what keep every point they are asked about away from a
boundary.

No `HashMap` is iterated, no thread is used, sums run in a fixed order: the
same input gives the same bits.
