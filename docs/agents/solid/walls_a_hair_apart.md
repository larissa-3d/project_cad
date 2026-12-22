# The exact kernel: walls a hair apart, and the band laid out

Read this page when the work touches two walls of one radius a hair apart, how the band is laid out, or a wall touching one of two planes a hair apart.

It holds decisions 8, 9 and 10 of the section "Deciding once".

What is left to other pages: A plane a hair off a wall is on [`a_plane_a_hair_off_a_wall.md`](a_plane_a_hair_off_a_wall.md).

Back to the [`larissa_solid` index](README.md).

## Deciding once, decisions 8 to 10

8. **Two walls of one radius a hair apart.** Two parallel cylinders, one
   of each operand, their radii within `EPS` and their axes within
   `G = 20 · EPS` of each other — two hundred-millionths of the reach —
   are one surface, the second operand's taken for the first's as decision
   1 takes
   one within `EPS`. This is the kernel's one tolerance wider than `EPS`,
   and it is kept to the configurations whose crossing is ill conditioned.
   Two parallel planes a hair apart never cross: the skin between them is
   well defined and kept, and case 8 keeps its floor of a ten-millionth —
   unless a wall touches one of them (decision 10). Two
   cylinders of one radius `d` apart cross along two rulings at an angle
   `d / r`, and a band a thousand tolerances wide surrounds the crossing,
   where every corner a third surface makes is ill conditioned. The
   crescent merged away is at most `G` thick and is almost always what was
   meant: a slot's cap, a rounded corner or a bore drawn on a hole of its
   radius, a hair off.

   Two elliptic walls (#571), one of each operand, are one surface where
   their axes, their half-axes and the turn of their major half-axes stand
   within `G` of each other: the turn measured by how far it moves the wall
   square to itself, its sine times the difference of the half-axes, so
   that a section a hair from round, turned any way, is still itself. The
   second's rims are cut again on the first's wall
   (`canonical/crescent/oval.rs`), and its arcs read again at their
   corners, where every corner its operand drew on it already stands on
   the first's wall: half an ellipse cut along its major axis, joined to
   the same ellipse a hair wider across, whose ends both walls share
   (seed 6 of the ellipses' draw). A wall carrying a corner off the
   first's is left two, and declined. A whole circular wall and a whole
   elliptic one about one axis, within `G` of each other all round — an
   ellipse a hair from round raised at a finer tolerance than the
   boolean's, against a circle of its size — are one surface too (#574,
   `canonical/crescent/other_kind.rs`): the second's wall is put for the
   first's where it carries no corner, and its rims cut again on it. One
   carrying a corner is left two, and declined.

   A cone (#536) is decided against a cylinder or a cone about one axis
   only: a cone and a wall or a cone, one of each operand, whose axes are
   parallel and stand within `G` of each other, whatever their radii, are
   taken about the first's axis, the second operand moved square to it with
   what it built, as two walls of one radius are. Left two, the pair met
   along a curve the kernel does not build, or, within `EPS`, along a circle
   read about the cone's axis while the lines and circles of the wall were
   read about its own: a ring cut by a quarter turn of a cone `3e-7` off its
   axis found the corner where the cone leaves the ring's wall twice, a hair
   apart along the slope (5361108529), and a point on a disc a hair off a
   ring's axis declined (5361110937). Nor is any move made, by this
   decision or decision 2, that would take a cone off a surface of the
   first it was decided with about one axis: a ring's bore moved onto a
   pocket of its radius a hair off the wall its cone widens onto took the
   cone off that wall (5361127255).

   A sphere or a torus (#576), one of each operand, whose axis stands
   within `G` of the other's is taken about the first's axis, the second
   operand moved square to it with what it built on it, as a cone is: a
   torus by its own axis and origin, a sphere by the axis it carries. A
   round's axis is read once and is never moved off it, by this decision or
   decision 2, as a cone's is.

   Twenty, bounded rather than measured alone. A line crossing the moved
   wall at a slant sees it moved by the offset over the cosine, at each of
   its two crossings, and the harness holds lines down to a cosine of a
   twentieth: a move of `G` is seen as forty `G` at worst, under the
   thousand tolerances a line resolves only while `G` stays under
   twenty-five, and twenty keeps a fifth of that room for the curve of the
   wall. The hundred first set was seen by a campaign of profiles, a disc
   moved onto a slot's cap at a slant of a sixth (80 502 201); the fifty
   round 5's kernel lane chose next went unseen over some forty-eight
   thousand random cases, but a block bored twice forty-eight tolerances
   apart is seen at a slant of a nineteenth, a line holding half again its
   room (the review of round 5). A merge the rules can see is a wrong
   answer; two walls left two decline, at worst, in the band of 1-9. Two
   elliptic walls further apart than `G`, up to some ten thousand
   tolerances — the same ellipse drawn again turned or moved by a hair —
   are left two as well: their two nearly tangent crossings are what the
   ellipses draw fails most after #574, and #677 decided not to widen the
   merge for them, which would build wrong the parts refused today.

   What the lower hair costs, on five-minute campaigns of profiles, counted
   over the seeds both runs reached: from seed 80 500 000, against the 85
   failures of the kernel before decision 8, `G` of ten tolerances fixed 47,
   twenty 57, twenty-five 61, fifty 65, a hundred 65 while making one, a
   thousand 65 while making 104, the merge seen along lines wherever it was
   made; from 82 500 000, against 104, twenty fixed 71, twenty-five 74 and
   fifty 78. What twenty leaves of what fifty fixed is two walls of one
   radius between twenty and fifty tolerances apart, crossing at a grazing
   angle. At fifty, the crescents merged were at most `5e-8` of the reach
   thick and `1.3e-7` of its cube in volume, half of them under `1e-9`.

   What the second operand built on the wall goes with it, as it does
   after decision 1: the second operand is moved square to the axis, by
   the offset, over every surface a corner or an edge of a moving surface
   lies on — a slot's sides with its cap, its other cap with its sides —
   and over the corners and the curves on them, so that its own decisions
   hold exactly as it took them and nothing of it is left a hair off the
   merged wall. A surface the move slides along itself, a cap square to the
   axis or a side along the offset, stays. The move is made on the second
   operand before decision 1 reads it, so that identity, the moves onto a
   touch, the lines and the corners are all decided on the moved operand.
   It is not made where it would part a surface it carries from one of the
   first operand's it was one with or touched — a slot's side flush with
   the body's, the body's wall a hair across from its cap, a wall at the
   node of the curve it meets another wall, not parallel to it, along or at the one
   point the two share — nor where it
   would move the curve two perpendicular cylinders meet along, nor where
   it would lay a surface it carries on one of the second operand's own it
   leaves behind, which that operand built apart — a rounded rectangle a
   hair taller than its two corners, its top laid on a face by decision 10,
   took its upper corners' walls onto its lower ones (8528992): the two
   walls are then left two, as before. The wall itself parts from what it
   touched freely: it is the first's now, and stands with every surface as
   the first operand decided.
9. **The band laid out.** Decision 7 winds a region of the band lying
   along the other surface all across; but a third surface's line or
   corner inside the band parts one of the two surfaces into strips and
   not the other, or ends inside the band, and then no region is a strip:
   decision 6 takes none for twins, and two faces back to back are drawn
   with the very same triangles. So the band of two surfaces decided to
   touch — a plane and a cylinder, or two parallel cylinders — is laid out
   once, the same on both, wherever the operation brings something into
   it — and so is the band of two walls decided to graze, about each of
   the two lines they cross along as about a line of touch, a corner nearer
   the other line standing in that line's band: the crescent's tip:

   - a corner standing within `EPS` of both surfaces, on a face of each,
     and off the line of touch where faces of both operands meet it, is a
     corner of the band;
   - the line through each corner of the band along the line of touch is
     drawn on both surfaces;
   - a surface through a corner of the band, or through a corner on the
     line of touch, standing square enough to the line of touch to part
     the band across — a cap, a side, not a wall turning off a plane it
     continues, which crosses a line of the band a hair either side of
     where it stands — puts a corner on both surfaces and on itself
     wherever it crosses one of the band's lines, between the band's
     farthest corners along it — at every place it crosses the line, not
     the nearest alone: a bore at 75° touching the line of touch crosses a
     line beside it twice, a fortieth apart, and with one corner the line
     ran on through the bore's wall and the step was refused
     (106731298824406, #707);
   - along that stretch, a corner within `EPS` of the other surface, where
     faces of both surfaces stand, lies on it too, and so does an arc whose
     two corners do, standing within `EPS` of it all along, seen by it as
     a curve it can carry, and where faces of both stand at its middle —
     a slot cut by a second starting a hair past its end leaves the plane
     of their runs with no face between them, and the run's line laid
     across that gap onto the two ends' walls passed the corner where
     those walls cross without being cut there (92530408);
   - an arc on two surfaces decided to touch, or to graze, is kept between
     faces of either operand: where one operand alone carries both, it
     holds a skin or a crack there — the cusp a bore leaves under a top it
     touches inside, the crescent a disc cut by its twin a hair aside leaves
     — which this operation's band parts, and whose parts decision 6
     decides with the rest.

   Every strip of the band is then parted on both surfaces where the
   others are, by arcs both carry, and the strips of the two are twins,
   decided once. The skin between a plane and a wall resting on it is
   closed up to the band's line farthest from the line of touch, rather
   than left a hair thick between two faces drawn alike; a cusp a third
   surface's line ends inside is closed across at its end.

   A band is laid out only where it is the operation's. A face of each
   surface stands at its corners: laid wherever a face reached within the
   band's width, a band put a slot's run plane on a bar's line past the
   run's end, where the plane holds no face, and crossed the end's line
   there with no corner (90509248). Faces of both operands meet at its
   corners off the line of touch: an operand alone holds its own bands as
   it decided them, and a rounded rectangle joined a hair beside a block
   tied when a block cut far off, sharing the block's side, made its bands
   the boolean's (90504120). But once laid, a band is laid along its whole
   stretch, an operand's own skin included: laid only along the other
   operand's corners, the corner where the other's line ends stood alone on
   both surfaces beyond, and the bar and the bore touching its top inside
   were drawn with the same triangle there (3192987). And no band is laid
   at a corner on a third surface lying along the band, touching neither
   of its surfaces: a pin dipping a hair into a post and the block resting
   on it stands within `EPS` of both over strips of its own, its matter
   above them, which twins of the two leave out (90016363).

   A band laid on a plane touching both walls of a crescent's tip makes
   twins of three: the plane's strip first, then the tip's two walls, one
   operand's skin. Decision 6 reads which way that skin turns its matter
   off the pair as the operand decided it, by the normal of the first of
   the two, so their coverings are read in that wall's frame, not in the
   plane's, which is turned from both: read in the plane's, the skin was
   taken for a crack, the strip dropped, and the plane's face left open
   along it (92510427).

10. **A wall touching one of two planes a hair apart.** Two parallel
    planes, one of each operand, further apart than `EPS` and within `G`,
    are one surface where a wall of either operand runs along them touching
    one within `EPS`: the second operand's taken for the first's, the
    second operand moved along the normal by the hair with what it built
    on it, as decision 8 moves it, before decision 1 reads it. A wall
    touching a plane crosses a parallel one a hair across at a grazing
    angle, along two rulings a band apart, or misses it by the hair it was
    meant to touch: a rounded rectangle drawn a hair and a half beside a
    block touched its own sides with its corners' walls and crossed the
    block's, and declined (8540801, 8510444). An elliptic wall (#571)
    touches one as far across its axis as its support reaches: a slot with
    elliptic ends drawn a hair beside a block. Without the wall the skin is
    well defined, and the planes are left two. Where the move is not made,
    as decision 8's, they are left two too.
