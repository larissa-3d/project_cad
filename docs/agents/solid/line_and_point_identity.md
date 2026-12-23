# The exact kernel: the identity of lines and points

Read this page when the work touches how the same line coming out of several pairs, a line meeting a cylinder at a double root, or corners within `EPS` are made one.

It holds decisions 3, 4 and 5 of the section "Deciding once": line identity, a line meeting a cylinder at a double root, point identity.

What is left to other pages: Arcs and the band are on [`arcs_and_the_band.md`](arcs_and_the_band.md).

Back to the [`larissa_solid` index](README.md).

## Deciding once, decisions 3 to 5

3. **Line identity.** The same line comes out of several pairs; lines within
   `EPS` over the box are one, and their supports are joined — never across
   two surfaces decided apart, nor, for lines, decided to meet at a cone's
   apex alone, and
   never two curves of one operand, which
   the operation that made it kept apart. A line a pair's line was taken for is that
   pair's alone: another within `EPS` of it, on a surface apart from the
   first's, does not lie on the pair's surfaces for that. An operand's edge
   beside a face whose surface was taken for another or moved onto a touch
   is laid on the curve its surfaces now share, the nearest within twice
   `EPS`: each of the two may stand up to `EPS` from where the operand drew
   it, and a bore's rim moved onto a side, its floor taken for one a hair
   off, stands √2 hairs from the circle they share. Which of those surfaces
   carry the edge all along is read off the operand as it was built. The
   corner such an edge ends at goes with it: it is laid where a line of the
   edges ending there now crosses a plane it lies on, square enough to it
   to fix the place. Left where its operand drew it, a slot's corner on a
   top taken for the block's a hair above stood that hair under the top,
   and the next operation found the lines it ends crossing the top that far
   from it (8511092, 8505208).
   Two conics (#552) are one when their planes are one, their walls are
   one — alike cylinders, or cones of parallel axes whose meridian lines
   are one across the box — and they are the same stretch of the cut: the
   whole of it, or the arm on the same side of its plane of symmetry. A
   conic is never one with a line, a circle or a meet. A conic is carried
   by a plane alike to its plane and a wall alike to its wall, nothing else;
   moved with its operand, it is cut again on the moved surfaces.
   A rim of a round (#576) is a circle, and is one with another circle as
   any line is, over the box and never across two surfaces decided apart: a
   latitude circle laid once at a crest or a root, a meridian shared by two
   rounds meeting on a point. A pole is a vertex of its own, not a corner
   the rims fix.
4. **A line meeting a cylinder at a double root**, once per pair. A line
   passing within `EPS` outside a wall touches it once, where it passes
   closest. A line passing within `EPS` inside it crosses it twice, its
   roots tolerances apart however thin the hair — unless a surface it lies
   on was decided to touch the wall there (decision 2): along a line, a
   plane or a parallel wall touching it, or at a point, the node or the
   contact of two perpendicular cylinders, which the line passes within
   `EPS` of. A corner between the two roots would stand tolerances off every
   other curve through either; a ruling through a node only touches the
   other cylinder, whatever rounding leaves of the touch. A circle against a
   plane or a perpendicular wall is read the same way, through the lines
   their planes share. So are the curve two walls meet along, crossed with a
   third surface (`relation/crossing/scan.rs`), and a circle against a
   cylinder or a cone of parallel axis (`relation/crossing/circle.rs`)
   (#853). That the circle's own cylinder stands within `EPS` of touching
   the other decides nothing where no surface the circle lies on is that
   cylinder: the rim two cones share passes 3e-7 into a bore, and crosses it
   3.7e-3 either side (354000000000088). The two cylinders, as surfaces of a
   body, are still decided to touch by decision 2, and a circle on one of
   them then touches the other once. Walls touching at one point alone, from
   outside, touch wherever they stand within `EPS`: the loop they overlap
   within is not there (#1301). A circle against an elliptic wall of parallel
   axis is held to the same rule at each foot of a normal the two share
   within `EPS`, up to four round the wall (`relation/walls/met.rs`,
   #871): a touch where the surfaces were decided to touch there, where the
   circle crosses the wall on neither side of it, or where its crossings on
   either side stand within twice `EPS` of each other. Any other foot is no
   touch, and the crossings beside it are kept, one on one side alone as
   well as two. A side is read on over the next feet as long as they stand
   within `EPS` too, the whole passage being one: a circle a hair from the
   ellipse's own circle of curvature passes up to three feet within `EPS` at
   that vertex, and its two crossings can stand on either side of all three,
   or both on one side of one of them. A frustum's cap rim, beside an
   elliptic shaft as long as the cap is wide and 1e-4 off across, passes
   3e-9 to 6e-9 beyond the shaft at either end of its length and crosses it
   twice there, 7e-5 to 3e-4 apart. One more touch
   (`relation/crossing/section.rs`): the
   line a plane square to a wall's axis shares with a plane crossing that
   axis steeply, at a cosine of a tenth or more, standing inside the wall's
   section by rounding alone, a millionth of `EPS`, only touches the wall,
   where it passes nearest the axis — the line, the circle the square plane
   cuts and the conic the steep one cuts each reach that touch, the circle
   only as an edge on the square plane: a rim where a wall gives way to a
   cone, crossed by a plane through the cone's apex a hair off its slope,
   keeps crossing twice, where that plane's hairpin on the cone does
   (5545108465). A cut at
   60° through a bore's lowest line at a tube's end shares a line with the
   end found 3e-14 inside the bore, which crossed it twice 3.2e-6 apart
   where the cut's ellipse touches the end once, a sliver between them no
   face agreed on (5544100660). An elliptic wall's section is held the same
   way (#571), its rim, a conic, reaching the touch through the line its
   plane shares with the steep one: two cuts at 45° and 75° through one
   point of an elliptic post's rim (5571628398). A plane leaning along the
   axis is left to
   cross twice: its hairpin's vertex stands where rounding over its lean
   puts it, and its arms pass the square plane where the line's two roots
   do (5549116996). A line found on its own keeps crossing twice however
   thin the hair, as real walls rely on. A line meets a cone (#536) along
   a ruling; square to the axis, where it crosses the cylinder of the
   cone's section at its height, the corner the circle of that plane gives
   — a line inside that cylinder by rounding alone touches it, where it
   passes nearest the axis: the line a plane square to the axis shares with
   a plane touching the cone exactly where it crosses it, found a femtometre
   inside, crossed it twice four tolerances apart (5543231406); through the
   apex, once, or touching there where it stays outside on both sides; and
   otherwise at the roots of the cone's quadric kept on its own nappe,
   touching it once where it passes within `EPS` of it at its closest, as
   a wall. A circle in a plane holding the axis crosses the two rulings
   that plane cuts; any other circle off the axis is unsupported, as the
   pair it lies on is (`relation/crossing/cone.rs`). A line through a round
   (#576) is a wall's quadratic through a sphere, and through a torus a
   quartic met only where the line lies in a plane holding the axis: there
   the section is two circles of the tube's radius about `(h_c, ±R)`, and
   the line crosses each as it crosses a wall
   (`relation/crossing/round.rs`). A circle about the axis lies on the
   round where the round holds it; a circle in a plane holding the axis is
   read in that plane's `(h, ρ)` and crosses the round where it crosses the
   round's own meridian circle there. A conic, its plane `P` cut by its wall
   `Q`, meets a third surface `S` where the other curve of that corner does,
   by the very same call (`relation/crossing/conic.rs`): against a plane,
   the line `P` and `S` share crossing `Q`; against a wall, the lines, the
   circle or the curve `Q` and `S` meet along crossing `P`. Each corner is
   computed once, with the same double-root decision and the same bits
   whichever curve reaches it, and no quartic is solved. Where `Q` and `S`
   meet in a way the kernel does not build, so does the conic; and a
   crossing left unsolved on a pair the kernel builds declines rather than
   being passed over. A plane leaning off a wall's axis by less than the
   angle read as along it, by more than rounding, is cut along lines drawn
   through the foot of the wall's origin, and stands a fraction of the
   tolerance off them where a corner is: a hair inside the wall's ruling,
   the line it shares with an end crossed the wall microns aside of them,
   and every corner of the sliver it cuts off was found twice (5520135751).
   So a line or a circle lying on two surfaces, one of them so decided to
   cut or touch the other along lines — a plane and a wall, two walls read
   parallel — crosses it where those lines cross the curve's other plane,
   by the call those lines make themselves (`relation/crossing/lying.rs`) —
   a circle lying on no plane, the rim a cone and a cylinder of one axis
   share, by the plane it is drawn in (28743870518015, #707) —
   and a conic crosses such a plane the same way, on an elliptic wall too
   (#571): an elliptic hole reaching a hair past a cut laid along it
   (5571636439). Only where the lines
   cross that plane steeply, at a cosine of a tenth or more: shallower, a
   hair moves the place along them by far more than the other pairs of the
   triple do (5524010446). A curve lying on a third surface, taken for one
   that surface carries, is left to its own crossings: two planes crossing
   at a grazing angle near a wall's axis put the rulings and the conic a
   fraction of the tolerance apart, and the corner found through the
   rulings stood that far off the conic's (5523010597).
5. **Point identity.** Corners within `EPS` are merged, in a fixed order —
   the operands' own corners, the relations' special points, the crossings
   three planes fix, then the others, so that the crossings a curve makes
   near a place three planes fix are merged into it rather than into each
   other — and their supports joined — unless the merge would put one point on two
   surfaces decided apart, or on two surfaces, one from each, crossing along
   lines that all stand further than `EPS` from it, which is refused —
   unless the two touch or graze (decision 2): within `EPS` of both far
   from their lines, a corner one of two grazing walls carries near their
   crossing and the node a band puts on the other there are one corner.
   A corner at a pole of a sphere or a torus (#576) is one vertex wherever
   the meridians reach it: it stands on the axis, and two edges meeting
   there stay two, as the fan a pole closes by its floor needs.
   A corner found along a ruling through a cone's apex is on that cone
   only where it stands on its own nappe: past the apex, the ruling the
   cone shares with a plane holding its axis is that plane's line alone,
   and a plane apart from the cone, square to its axis over the other
   nappe, may cross it there. Counted on the cone, the corner was kept
   apart from the one the other curves through that place found, and the
   step was refused (5543226572: a slant through the apex of a cone
   joined to two quarter turns, touching it along the ruling one of their
   end planes holds).
   A corner standing within `EPS` of a point where two walls were decided
   to touch (decision 2) — the node or the contact of two perpendicular
   cylinders — lies on both, and so on every curve of either it stands
   on. Two walls of one operand touching at a
   point leave no edge there, and the curves a third surface cuts each of
   them along meet there with no edge to find the corner through: a rod
   joined to a post it touches, cut by a pin of the rod's radius whose
   axis meets the rod's at the touch, put the node of the pin and the rod
   on neither the post nor the line the pin touches it along, and that
   line was not cut there (5544320693). Not at a cone's apex: a plane at
   the cone's slope a hair off it, taken onto every surface through the
   apex, had corners within `EPS` of it cut curves that pass it by
   (5545235515). Nor onto a wall decided apart from one the corner is on:
   a post across two rods of one axis a hair apart in radius has a node
   with each, and the two stay two (5545618519).
   Where two walls of one operand touch at a point that a surface of the
   other passes through, reaching it with a face, that point is a corner
   candidate on the three, merged after the special points: the curves
   the surface cuts the two walls along each touch the other wall there,
   and with no edge of the operand there, no crossing finds it — a rod and
   a post side by side joined to a disc whose floor passes through the
   touch (5550316656), a slot's round end touching a turn cut by a block
   whose face holds the touch (5550230611).
   No corner lies on a curve on a surface apart from one of its own. Each
   corner is measured where it stands (below, where planes fix it): one
   whose three planes fix a place stands there, though an operand put it
   up to three hairs off, each plane taken for another, and a curve
   crossing a fourth surface at that place finds that corner rather than a
   second one beside it (8520500). An operand's own corner, on the
   surfaces its operand built it on, none taken for another nor moved onto
   a touch, and on no plane of the other operand, stands where its operand
   built it, on the line two of its planes share: that operand decided it.
   A cut a hair from a block's edge leaves the edge's corners on the cut's
   plane within the tolerance, though that plane, the floor and a side
   meet twice the tolerance beyond, and the end face they were decided on
   is gone; moved there by the next operation, they left the edge they end
   that far off, and the floor lost its last edge (5520107844). A plane of
   the other operand through the corner fixes its place anew, where the
   boolean finds its other crossings with that plane (5523006542). A plane
   and a wall crossing along a conic at a grazing angle stand within `EPS`
   of each other far from it, so the refusal reads their conic as it reads
   their lines (#552). Two planes
   too near parallel to fix the line they share (below) are decided, once,
   to graze where they stand within `EPS` of each other across every box
   faces of both may meet in, every corner candidate on either in such a
   box stands within `EPS` of both, and every curve crossing both
   there crosses them within `EPS` of one place: they stand within `EPS` of
   each other far from that line too, and the refusal does not hold
   between them — the corner a rim, a side and a top meet at and the one an
   ellipse, that side and a floor leaning a hair off the top meet at are
   one, and the rim and the ellipse between them one arc (5520121880).
   Where one candidate stands further, the two cross, and no corner is one
   on both: one pair of corners merged and the next a hair too far apart
   would make one arc of two at one end and leave them two at the other
   (5520267036), and a cone's ruling crossing the two 1.2e-8 apart would
   leave one of its corners two (5520167649). Nor do two whose faces may
   meet further out, past every corner: a disc's rim has none at its far
   side, three hundred units from the line, where the two part 5.2e-7 at a
   tolerance of 5.1e-7 (5527004090).
