# The exact kernel: deciding once, and the surface identity

Read this page when the work touches the one tolerance `EPS`, the rule that each geometric fact is decided once and stored as a symbol, the surface identity (decision 1), or the first half of the relation of a pair of surfaces (decision 2).

It holds the opening of the section "Deciding once", its decision 1 and the first half of its decision 2.

What is left to other pages: The second half of decision 2 is on [`deciding_once_continued.md`](deciding_once_continued.md); decisions 3 to 5 on [`line_and_point_identity.md`](line_and_point_identity.md).

Back to the [`larissa_solid` index](README.md).

## Deciding once

Every failure truck showed, and the flats' #489 and #490, is one geometric fact
decided twice and answered two ways: coplanar at one corner and not at the
next, tangent in one routine and crossing in another. So each fact is decided
**once**, on the exact entities — a surface, a pair, a triple — and stored as a
symbol that every later step reads instead of measuring again.

There is one tolerance, `EPS = 1e-9 · reach`, `reach` being the largest
coordinate a body or its operands have reached, never less than one. It is ten
times `NEAR` of `brep/crossing.rs`, which the rules read too, so what the kernel keeps apart the rules see apart,
and a thousand times below `ALONG_A_LINE`, so a merge never shows as a volume.
Six configurations alone are read wider, at twenty times it, each as ill
conditioned as the others: two parallel walls of one radius (decision 8), a
wall touching one of two parallel planes (decision 10), a wall touching
one of two planes it stands between (decision 2), a plane a hair off
square to, or along, a wall's axis, or off parallel to a plane (decision
11), which turns the second operand before decision 1 reads it, a coaxial
surface a hair from touching a sphere or a torus, or from a rim on it
(decision 12), and a plane a hair from a straight edge it runs along
(decision 13). The result of an operation carries the larger reach of its
operands. A pair
of surfaces one operand alone carries is decided at the tolerance it was
decided at when the later of the two came into that operand: a body keeps,
for each of its surfaces, the scale of the operation that brought it in —
its own for the first operand's surfaces the second does not carry, the
operation's for the others — and a pair is read at the larger of its two.
A later leaf growing the reach, however many operations later, does not
make one of two walls of a crescent a hair wide, crossing along two rulings
the operand's own corners stand on. The second operand's own pairs are
read at the operation's scale: it is a leaf, whose surfaces stand far
apart, read a little coarser than it decided them.

There is one exception, where a pair is decided again finer than it was
(#1023). A chamfer or a fillet reads each solid it lays on its part at the
part's scale, or at that solid's own reach where a join takes the part
further, never at the reach of the boxes it was built from: those stand past
the part, and would widen the step's tolerance and every later one's. The
solid's own pairs, decided at that coarser reach, are decided again at the
part's. That is sound only because every coincidence inside such a solid is
exact up to rounding — laid on the part's own surfaces and on exact crossings
of planes and lines — and every near miss is a gap it was built with, far
above either tolerance: a prism's margin, a trim's clearance, the depth a
corner's piece is sunk. Its reach stays within a few times the part's, so
none of its pairs lies between the two tolerances. A solid built otherwise
is not to be read so.

A body read from a STEP file may ask for a wider tolerance of its own (#1290).
Another program writes a corner a hair off the edges that end there, or where
no place is on every face round it, and further off than `EPS` the corner is
the end of no edge: the edge loses its stretch, the face its outline, and every
step on the part is refused, wherever it is laid. So the listing of a file is
laid at `EPS`, how far its corners stand off is measured (`brep/listed/off.rs`),
and where that is past `EPS` the listing is laid again at it: the **slack** its
scale carries, at which two places are one from then on, on that body and on
what is made of it, `EPS` being the larger of the two. It is laid again rather
than read wider because a wall the file writes twice, a hair apart, has to
become one surface: a corner lies on no curve whose surfaces are apart from its
own. The slack counts a gap to a surface twice, since what a step holds a
corner to is where another edge crosses that surface, further off the more the
edge leans. The six configurations read at twenty times `EPS` stay at twenty
times `1e-9 · reach`, or at the slack where it is wider (`Scale::hair`): they
say how far matter is moved, and twenty slacks would move it by a depth the
part may have been drawn with. A body of our own has no slack, and is written
and read without one.

So a length taken from the tolerance covers the slack once: `scale.hair()`,
never `Scale::HAIR * eps`, which the two are to the bit where there is no
slack. That holds for the room the drawing leaves round an end of the curve
two walls meet along, round a corner a ruling comes near and between the
samples of two loops a hair apart — at twenty slacks it took every sample of a
small bore's rim for its end, and the body was not drawn — and for how near its
seam a torus is cut again. The prism of a chamfer or a fillet stands off the
faces of its edge by twice the hair at least (`least_standoff`, in
`body/exact/wedge/section.rs`): nearer, its walls would be laid on them.

And what closes a corner of a chamfer or a fillet is read off the lines of the
edges that meet there, which their faces hold, not off the vertex: the way each
edge runs (`away`, in `body/exact/wedge/corners.rs`), and where the round of the
odd edge of a corner of mixed sense has its axis (`met`, in
`body/exact/wedge/odd.rs`). Read from vertex to vertex, a way leans off its edge
by what the corner is off, and a plane square to it cuts the edge's round in an
ellipse, along which no sphere closes the corner. A corner that lies where its
edges end is read as it was, to the bit.

One allowance follows the tolerance twenty times over, slack or none: how far
two arcs lying on two surfaces decided to touch may part and still be one
(decision 6). It moves no matter — both arcs stand within `EPS` of both
surfaces already — and what they part by is `EPS` over the sine of the angle a
third surface crosses at, which grows with whatever `EPS` is. A tool, raised or
turned from its drawing, is read at its own reach, without the slack of the
part it is laid on: twenty of its `EPS` are its hair.

The decisions, in the order taken, once per operation:

1. **Surface identity.** Each surface of the second operand is compared with
   the first's, never a body's surface with its own: planes one when parallel
   and their offsets within `EPS`; cylinders one when their axes are parallel,
   within `EPS` of each other over the box, and their radii within `EPS`;
   spheres one when their axes are parallel within `EPS`, their centres along
   the axis within `EPS`, and their radii within `EPS`; tori the same, with
   their ring radii within `EPS` too. The
   first operand's copy is kept — the nearest, where two of the first's stand
   within `EPS` — and a plane standing strictly between two planes of the
   first within `EPS` of each is taken for neither: taken for one, it would
   stand, as its own operand was made, across the strip of wall between the
   two, where the boolean asks that operand which side a point is on — unless
   it stands on one of them, within rounding: that one it is. Taken for
   neither, a floor drawn on the middle one of three floors a hair apart
   stood as a fourth plane on it, its corners within the tolerance of
   corners no merge may join, and a region between them found no column to
   be read in (8537287, 8087943). A wall taken for the first's a hair off,
   further than rounding, moves its operand onto that wall with what it
   built on it, as decision 8 moves it further off: left where it is, a
   slot's cap taken at just under the tolerance kept the side its operand
   made touch it just over the tolerance from the wall, and the side crossed
   the wall it should have touched (533613392). From here on, coplanar,
   coaxial and flush are comparisons of ids.
2. **The relation of a pair** of surfaces whose faces' boxes overlap: apart,
   one line, a tangent line, two lines, a circle, or the curve two
   perpendicular walls meet along with its special points. This is the
   only place a tangency is decided; once decided, it is built exactly — one
   line from a formula, never a double root. Two perpendicular cylinders,
   one of each operand, a hair from touching — inside, outside, or at a
   node — are made to touch: the one the second operand alone carries is
   moved onto the touch, by less than `EPS`, as a surface, before any curve
   or corner is found on it, so that the curve they meet along and every
   corner found on that cylinder stand on the one cylinder. A cylinder
   carrying the first operand's corners is never moved, or they would stay
   on its old wall: where the pair would move it, its partner moves instead,
   across it the other way, and takes its radius at a node of two of one
   radius. A cylinder grown onto such a node that would lift off a plane
   square to its partner's axis, which it touched, is slid along that axis
   by what it grew: the node stands wherever along the axis the two meet,
   and a post resting on a shaft's end, crossing the shaft at a node but
   for a hair of radius, rests on it still (533609727). A cylinder
   touching two walls square to it at the two ends of its reach along one
   way — a round tunnel as wide as a tube's wall, touching the outside at a
   node and the bore beside it, an ellipse within the hair of round raised
   as a circle — is moved midway between the two touches and given half
   their distance as its radius, which no translation settles: moved onto
   neither, the tunnel stood a hair into the bore, and the triangles of the
   two crossed beside the point they touch at (5585800308). A plane and a
   cylinder, or two
   parallel cylinders, one of each operand, decided to touch along a line a
   hair apart are made to touch the same way: the surface the second operand
   alone carries is moved onto the touch — a cylinder along the plane's
   normal or towards the other's axis, a plane along its own — so that the
   line they touch along, and every corner on it, stands on both rather than
   on one and a hair off the other. A surface both operands carry is never
   moved. Only pairs whose faces' boxes meet touch: a plane whose face is far
   off touches nothing. Every touch a surface has is read before it moves,
   and a move is made only where every other touch of the surface ends as
   near exact as it was: moved onto one touch, a cylinder in two would break
   the other, unless the move runs along it — a bar touching a floor and a
   ceiling exactly moves along them onto a post it touches. A wall its
   operand drew corners on, slid along an exact touch alone, would take the
   line of touch along and leave the corners drawn on that line behind, a
   rounded corner's where its straight run starts; left where it is, it
   stays a hair off the other touch. It is slid with its operand: the
   second operand is moved by the slide as decision 8 moves it, its
   corners, its curves and the surfaces they stand on along, before
   decision 1 reads it. Where that move is not made, the wall is not slid.
   Where no move makes a touch of two perpendicular cylinders exact, they
   meet along a curve built on the walls as they stand, through the corners
   found on them, and only a contact is still laid on the touch decided: a
   wall touching a shaft exactly, held there, crossed a bore beside it at a
   slant, and a curve built on a copy of the bore moved onto that touch
   stood further than the tolerance from the corners the three walls share
   (#776).
   A cylinder
   touching two parallel planes on opposite sides is moved midway between
   them, its radius half their gap, and touches both exactly. So is one
   touching one of the two and standing within decision 8's hair `G` of the
   other: a bore whose centre stood a hair off the middle of a block's
   height touched its floor within `EPS` and missed its top by a hair past
   it, and the sliver of side between the top and the wall's crown stood
   within `EPS` of both, where no ray tells which side a point is on
   (8554448). Its radius moves by half that hair at most, under what
   decision 8 moves a wall by.
   A surface moved is the boolean's: its pairs, though one operand alone
   carries them, are decided at the boolean's tolerance, and it comes into
   the result at it — moved, it no longer stands where its operand decided
   them.
   Two parallel walls of one radius decided to cross along two lines at an
   angle whose sine is a hundredth or less — their axes a hair apart,
   further than decision 8 merges — are decided to **graze**, once: like
   two surfaces touching, they stand within `EPS` of each other far from
   the lines, `EPS` over the angle on either side of each, and decisions 5,
   6 and 9 read the pair as they read a touch.
   Two parallel walls, an elliptic one among them (#571), meet along the
   rulings their sections cross or touch at (`relation/walls.rs`). The
   distance from one section to the other turns only at the feet of the
   normals the two share: found in closed form for a circle against an
   ellipse, from Eberly's equation of the feet of the normals from a point,
   and for two ellipses with the rounder one mapped onto a circle. A
   crossing is halved for between two such feet whose gaps part in sign; a
   foot within `EPS` of the other wall is a touch, its ruling laid halfway
   between the two walls; a circle's own cylinder read this way is held to
   decision 4 instead (#871). Two crossings are `Lines` and one touch
   `Tangent`, as for two circular walls, which keep their bits; four
   crossings, two touches, or a touch beside crossings are `Parallel`, each
   ruling with whether the walls only touch along it, and every reader of a
   relation answers it. Through the map that makes the rounder of two
   ellipses round, the feet keep where the walls cross but not how far apart
   they stand: the same ellipse turned a hair stands furthest from itself a
   quarter of the way between two feet, a fifth further than at either
   (5585704198), so between two ellipses the distance is read again at
   evenly spaced angles along each stretch between two feet (#574). Two
   walls within `G` of each other there and at every foot —
   an ellipse a hair from round about a circle of its size — are
   unsupported: they stand within `EPS` of each other over bands no ruling
   tells apart, and built, such a pair was drawn backwards, left open, or
   kept matter a cut took away. A wall the second operand alone carries, a
   hair from touching, is moved onto the touch square to the axes; one
   touching at both ends of a half-axis or of a diameter — an ellipse
   inside a circle as long as its major half-axis — is grown or shrunk
   across the two, which no translation settles, by no more than `G`
   (`canonical/touches/walls.rs`). Crossings all at a sine of a hundredth
   or less graze, as two walls of one radius do.
   A wall standing within `EPS` of two parallel planes an operand decided
   apart, a hair apart on one side of it — at a finer tolerance, before a
   later leaf grew the reach — is
   decided against each at the tolerance that operand told them apart at.
   At the boolean's, it touched both along two lines a hair apart, on two
   planes no corner may lie on together, and no move settled both: a disc
   touching a block's side and a second side a tenth of a micron off it
   declined (8581852), and so did a slot whose cap touched both faces of a
   skin a cut had left (8588829). Decided finer, it touches the plane it
   touches and crosses or misses the other, as it does. Two planes either
   side of the wall, a diameter apart, are not read so: a slot's cap taken
   for a bore's wall, its sides a hair off the faces the bore all but
   touches, missed one side and crossed the other, and the slot's lines of
   touch stood on surfaces decided apart (8575631).
