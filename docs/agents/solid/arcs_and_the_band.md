# The exact kernel: the identity of arcs, and the band

Read this page when the work touches how curves are cut into arcs once pooled, or the band where a plane and a cylinder, or two cylinders, are decided to touch.

It holds decisions 6 and 7 of the section "Deciding once": arc identity, the band.

What is left to other pages: Two walls a hair apart and the band laid out are on [`walls_a_hair_apart.md`](walls_a_hair_apart.md).

Back to the [`larissa_solid` index](README.md).

## Deciding once, decisions 6 and 7

6. **Arc identity.** Once every curve is cut into arcs at the pooled
   corners, two arcs lying on one surface between the same two corners,
   which part by no more than `EPS` anywhere along them — measured exactly
   for lines and circles, whose distance turns only where a closed form
   says, and on dense samples along the perpendicular curve, each against
   the other's arc rather than its whole curve: two halves of two circles a
   hair apart, one each side, run between the same corners within a hair
   of each other's circle all along — are one arc.
   One curve is kept for it: a line before a circle before a conic before a
   meet, then the first registered — a conic before a meet because a plane
   cannot see a meet. The arc lies on the surfaces of both, over its own
   stretch alone, so supports are carried by arcs rather than by curves: an
   arc lies on its curve's surfaces and on those of the arcs taken for it,
   and an edge a later operation reads lies on its curve's surfaces all
   along and on the others over its stretch, and so does a corner a
   surface of the other operand crosses it at there: a circle a face
   leaning a hair off its plane is left bounded by, crossed by a cut, is
   crossed on that face too, and the line the cut leaves on the face ends
   there (5520140378). Two arcs whose surfaces
   include two decided apart stay two. The curve two perpendicular walls
   meet along is carried all along by its own two walls only, not by a wall
   of one radius a hair beside one of them: there it lies over its stretch
   alone, and is seen there as in [`a_round_or_an_edge_a_hair_away.md`](a_round_or_an_edge_a_hair_away.md), under "Everything else is derived".
   Two arcs between the same corners that both lie on two surfaces decided
   to touch are one when they part by no more than `HAIR` tolerances, the
   slack of a file read counted as often: they are where a third surface crosses the band, each the
   curve it cuts on one of the two, standing within `EPS` of both, and they
   part by `EPS` over the sine of the angle the third crosses at — a cone's
   wall crossing a wedge's wall a hair inside a block's side at 45°, 1.08e-8
   apart at a tolerance of 9.5e-9 (5550223366).
   Nor is a line carried all along by a plane it crosses at a grazing
   angle: a cut's corner line beside a block's side leaning 1e-3° off the
   cut's face lies on that side over the 1.5e-4 of its edge alone, and laid
   on it all along it put a corner at the cut's floor, twenty tolerances
   off the side, on the side (5541239472).
   A conic on a plane or a wall that is not its own, and a circle leaning
   on a plane by less than the tolerance across its rim, are seen there as
   the conic that surface meets the curve's other own surface along,
   between where the curve's ends stand on it (`domain/traced.rs`). So is a
   stretch of a circle or of the curve two walls meet along, bulging off its
   chord on a third wall it passes a hair through: seen there as the curve
   that wall meets one of the curve's own walls along (#853).

   A plane decided tangent to a cylinder thus keeps its tangent line, and a
   circle that runs within `EPS` of a side between two corners becomes that
   side. The strip of the plane and the strip of the wall between the line
   they touch along and the side's edge are then bounded by the very same
   arcs: two regions of two surfaces bounded by the same arcs, a point
   inside each within `EPS` of the other surface, are one piece of surface,
   decided once from how each operand covers either and kept on the first —
   a plane before a cylinder, then the lower id. That is what keeps a skin
   thinner than the tolerance from being left between two faces back to
   back, and what gives an answer where a point of either strip stands too
   close to the other for a ray to wind it. Where one operand covers both
   twins it holds a skin or a crack an earlier operation kept, thinner than
   this one's tolerance: its two faces turning their matter towards each
   other, a skin, it wraps neither side once the sheet is gone; turning it
   away, a crack, it wraps both. Which way is towards is read off the pair
   as that operand decided it, at the tolerance it decided it at — not at
   this one's, which may take a slice for a touch. Decided to touch, it is
   not measured: a cylinder touching a plane stands on its axis's side of
   it. Decided to cross — a plane slicing a hair off a wall, two parallel
   cylinders a hair apart crossing at a grazing angle — the two stand one
   above the other all along the stretch between the lines they cross
   along, the wall's slice beyond the plane from its axis, read at the
   middle of that stretch, where they stand furthest apart. Two planes
   are read at the region's point, where they stand further apart than
   rounding: the two ends of a turn a tenth of a degree short of whole,
   near its axis, a crack (533708173). Other twins are still a tie. The
   point inside each is what tells twins from the two caps two crossing
   cylinders bound with the one loop they meet along.
7. **The band.** A plane and a cylinder decided to touch, or two cylinders
   touching or of one radius crossing at a grazing angle, stand within
   `EPS` of each other over a band about `√(2·r·EPS)` wide — a micron or
   more, a thousand times the tolerance. Each pair is decided apart, so a
   third surface or line within that band leaves two or three lines a hair
   apart, and strips of face between them thinner than `EPS`, bounded by no
   arcs a strip of the other surface shares: decision 6 takes none of them,
   and a strip's point stands femtometres off the other surface, where no
   ray tells which side it is on. The band is decided once, topologically —
   never by moving a surface across it, which would move it by a volume
   the rules see. A region of a surface standing within `EPS` of another
   surface all across, the two lying along each other, is decided with
   that surface: an operand none of whose faces on the region's surface
   covers it, but one of whose faces on the other lies over the region's
   point — its foot on that surface located in the face — wraps the region
   once where it stands on that face's matter side, and not at all on the
   other. Two such faces on one side, the walls of a cusp both lying under
   a plane they touch, are read by the nearer. Which side of a face the
   region stands on, and which of two is nearer, is read off the pairs as
   the arena decided them, not measured: a cylinder touching a plane stands
   on its axis's side of it, the inner of two touching cylinders inside the
   outer, and two surfaces crossing stand one above the other all along
   each stretch between the lines they cross along, read at its middle —
   of two walls, a point of one inside the other has the other's wall
   beyond it where the two face one way there, a bore crossing a bore it
   all but touches inside, and behind it where they face each other, a pin
   dipping into a stock. All across is read on the region's point and
   along every arc bounding it: both surfaces are smooth and the region
   thin, so a region whose boundary stands within `EPS` of a surface stands
   within it inside too. Two planes are never read this way — decision 1
   takes them for one or keeps them apart — nor two surfaces crossing
   steeper than a band can turn, which a sliver stands within `EPS` of only
   for being a sliver. No band is laid along a conic, nor along the ruling a
   plane touches a cone along (#552): a plane a hair from tangent to a wall
   at a slant, a conic a hair from a ruling or from an apex, are built with
   none.
   Where the foot lands on the face's boundary, where the pairs do not
   order two faces on one side, or where the faces either side, or the
   twins of one region, disagree, a ray is cast as before.

   The region is wound beside the face, not covered by it. Taken for the
   face's twin and covered as the face covers it, as two regions bounded
   by the same arcs are, it was kept where the face's own region, decided
   at its own point beyond the band, is kept too — a skin of two faces —
   or dropped where the exact geometry keeps it, and the regions around
   it, decided exactly, lost the partner along their arcs. A region one
   operand covers on both sides is left to its own face for the same
   reason: taken for a skin covered by neither, region by region, it left
   the skin's other regions, bounded by other arcs, without theirs. Read
   off the decided pairs, the winding agrees with a ray wherever the
   region's point stands clear of the faces by more than rounding, follows
   the pairs where rounding alone puts the point on one side — a bore
   decided to touch inside another, its strip 4e-15 outside the other by
   rounding — and answers where no ray can.
