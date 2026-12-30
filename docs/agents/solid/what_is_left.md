# The exact kernel: what is left, and what is known and still open

Read this page to know where the next step of the exact kernel starts: what is left in the order #497 set, and the failures known and still open.

It holds the end of the section "What the kernel can do, and what is left": the list "Left, in the order #497 set" and the list "Known and still open".

What is left to other pages: What the kernel does now is on the pages of the same section, from [`the_body.md`](the_body.md) on.

Back to the [`larissa_solid` index](README.md).

## What is left

Left, in the order #497 set:

- revolutions of ellipses: the exact kernel has no surface an ellipse turns
  into. Those of straight runs and arcs are done: parallel or square to the
  axis (#533), slanted (#536), and an arc into a sphere or a torus (#576);
- a torus against a plane at a slant or off its axis, a torus against a
  wall or a round of another axis, a sphere against a cone or a round of
  another axis off its centre, either against an elliptic wall: declined as unsupported
  where the faces may cross, as where a hole in a rounded shaft's flat top
  reaches the round (#1314), one clear of it being built (#1402) — a sphere and a cylinder of another axis meet
  along the loops its rulings pierce it in, and are built (#805); a ring
  and a cylinder whose axis runs square to the ring's and right through its
  tube, and a ring and a plane through its centre leaning past the planes
  that cut it along two circles, meet along two loops (#624), built where
  every face on the ring is one the drawing lays (see [`deciding_once_continued.md`](deciding_once_continued.md) and [`triangles_on_rounds.md`](triangles_on_rounds.md)) and declined
  `Undrawn` otherwise;
- a few pairs of walls at any angle that the kernel still declines (see
  "Two walls at any angle" in [`the_curve_two_walls_meet.md`](the_curve_two_walls_meet.md)): two walls nearly parallel, a
  cone and a wall closer than a chord's sag without meeting, at a place on
  both their faces (#907), and a hole in the flank of a pointed cone, where
  the body they make is not drawn whole, closed and uncrossed (#706, #720,
  #711), and a cone whose rulings run along the other wall's axis or whose
  apex stands within the box on it (#1283). The holes
  in a pointed cone that draw crossed would need its face laid out with the
  apex as one point, on the cone's flat development, which is not built (#1296). A
  plane crossing a cylinder or a cone at a slant
  is done (#552), the elliptic cylinder against planes and walls parallel
  or square to it (#571), and two cylinders, elliptic walls or cones at any
  angle (#577);
- an exact STEP;
- a chamfer and a fillet on a curved edge: a closed run of tangent lines and
  arcs cut off round a flat face is done (#1403,
  [`blend_a_tangent_run.md`](blend_a_tangent_run.md)), at the least radius of its
  round corners where it is asked more (#1417), or down to the flat foot of
  its walls (#1423); a key at half its width, its flat top
  gone (#1431); a run whose uneven walls, neck or a hole in the flat face gives
  less, and one to fill in are left (#1204). A run may end at one sharp corner
  between two of its lines (#1467); one that ends on a wall at each end is left
  (#1479). On straight edges both are done
  — one edge (#696, #697), one ending alone at a convex corner of four or
  more edges (#943), and some of those ending there (#942), several at once
  (#698), edges meeting at a convex corner (#699), stopping at the wall of a
  concave corner (#801), and the three at a corner of mixed sense, gone round
  the odd edge (#829): a fillet closes the corner by a piece of torus about
  an upright's round, and where the odd edge leans on the face the two
  others share past the sketch's noise, a sine of a millionth — a pyramid's
  hip above its two feet on a plate — lays the two others first, each
  stopping flush on a flat end of its own on the plane through the round's
  axis square to its slope, the round then running on down to the plate
  between them, which it meets along one sharp edge
  (`wedge/odd/leaning.rs`, #944). An upright a hair off plumb, within that
  noise, reads as upright, and the torus declines it (#1095); a step mixing
  leaning corners with upright ones (#1096), or a leaning corner with a
  foot left sharp (#1093), is declined;
- draft, shell, loft.

Known and still open:

- the tangency band, where a third surface crosses two that touch a hair from
  the touch: a few failures in ten thousand random parts, all of them declines
  or triangles drawing a right body badly. The crescent's tip, two walls of
  one radius crossing a hair apart under a plane, has its band since #528;
  what it leaves is listed in `archive/exact-kernel-failures.md`;
- a cone's own (#536): partial turns about a cone's axis, coaxial turns
  with a cone and a cone beside prisms, under one failure in a thousand
  random parts; `archive/exact-kernel-failures.md` counts them by family;
- the rounds' own (#576, #623, #628, #626): about 5.6 rounded cases in a
  thousand still break a rule on the exact kernel, 6 to 7 through the
  application's body, far above the bar of one in a thousand —
  `Uncrossed` and `Answers` first. Half the drawn cases carry a hair, a
  number a few units of 1e-7 off a round one or an axis leaning 1e-5, and
  fail about three times as often; on the cases a user types, every number
  a multiple of a thousandth, it is under 3 in a thousand.
  `archive/exact-kernel-failures.md` counts them by family. A ball joined with a
  quarter shaft over its pole is left too;
- a face bounded by the curve two perpendicular cylinders meet is never
  decided clear of a face at a slant, so such a pair still declines;
- the conics (#552): a plane a hair off square to, or along, a wall's
  axis is laid exactly so where that moves the tool by no more than `G`
  (decision 11); past that, up to a sine of a thousandth, it is built as drawn
  and the user is told the step is unstable (step 10 of the boolean), unless
  the relations read the lean as none, some 3e-8° (#1422). A lean in that
  band, a lean of a hair between two walls, which decision 11 leaves (two
  planes it lays parallel since #644), and a plane or a conic a hair from
  tangent by an offset, held by no band, decline or draw crossing about twice
  in a thousand random parts of the tilted draws, a draw weighted towards such
  hairs; a handful with no hair are left too, a turn of 359.9° whose slit
  opens at a line of touch and cone bands of a wedge of 0.01° among them.
  `archive/exact-kernel-failures.md` names them, with the rates of every
  round. Two planes at a few times the angle read as parallel graze, and hold,
  where their corners allow it. The slanted and turned draws are under one in
  a thousand;
- a face standing inside a cylinder's hollow is not decided clear of a
  cylinder at a skew angle to it: a boss raised, or a hole cut, square to
  the elliptic face a slanted cut leaves on a shaft declines, though the
  tool never reaches the shaft's wall;
- two walls at a skew angle (#577, lane 2): a body is still drawn with its
  triangles crossing where a bore a hair wider than two crossing posts cuts
  them (20261498, #1274); the two drawn open, one of them where two bores
  cross an elliptic bar, are cut again, #786 (20261306, 20261581). A tie
  where a skew wall passes a pair standing a few tolerances from a touch or
  a node, which decision 2 does not reach, stays a decline by the owner's
  decision of 2026-11-06 (86751972220241). Two walls
  nearly parallel and closer than a chord's sag are built where their drawing
  holds, two cylinders (#706), an elliptic wall or a cone (#720); the pairs it
  does not hold for are declined. Of the twenty draws of #756, five are: two
  whose body the boolean does not verify (352000000015043, 354000000005984),
  three whose drawing leaves a face uncut (352000000005489, 354000000002444,
  354000000006300); and a square bore across such a pair is a tie
  (354000000011715, shrunk).
  `archive/exact-kernel-failures.md`, "#577: two walls at any angle" and
  "#756: two cylinders a hair from coincident, what each draw answers";
- a bore a hair off another of its radius, both touching two faces of a block
  (353000000013233, shrunk): their two crossings of the line of touch and the
  node the bores meet at are one point of three walls, read as three corners,
  and the step is declined `Unverified` on both kernels, never drawn wrong
  (#1272). It is the one left of #755's nineteen cases, two walls a hair apart
  beside a third. `archive/exact-kernel-failures.md`, "#755: walls exactly
  parallel, or a hair apart, beside a third";
- a cone at a skew angle (#577, lane 3): triangles crossing on a cone face
  away from its apex, whose `(θ, l)` chart bends chords (#710), are cured:
  twenty of its twenty-two seeds by work landed since #577, and the two
  others by a body being cut again where its triangles cross, 93075255850400
  finer (#786) and 93075255850694 with its touches joined (#872).
  Three walls seeds still cross on one, each beside a cylinder a hair from it:
  352000000001075, 354000000001980 and 354000000005188 (#1281).
  A bore whose floor touches a shaft of its radius leaning a hair is built
  at 0.001° (122431270514532), and the same part is refused a little past
  that (#1273): at every lean tried from 0.0016° to 0.004°, and built at those
  tried up to 0.0015° and from 0.0045° to 1°. What refuses it is the order of
  the arcs at the touch, whose bends grow as the square of the lean past what
  `overlay/star.rs` reads as faint.
  `archive/exact-kernel-failures.md`, "#577: two walls at any angle" and
  "#710: triangles crossing on a cone face away from its apex";
- the walls at any angle (#577), once every fix of #1261 is in: the walls
  draws still name five families, each in an issue of its own. An edge's
  curve ends 8e-8 to 2.2e-7 off its vertex where two walls lie almost along
  each other (352000000000003, 353000000000006, #1278). The triangles of two
  round walls touching along a stretch cross there (352000000001075,
  352000000001901, 354000000001980, 354000000005188, #1281). A cut between
  two walls of nearly one radius, or a hair off parallel, is refused or left
  open (352000000002599, 353000000003480, 353000000004193, 354000000001862,
  #1282). A cone is declined where its point stands, within the box, on the
  wall that bores it (352000000004150, #1283). A bore a few millionths beside
  an elliptic post, across two posts laid almost on each other, is refused
  (353000000017533, #1275).
  `archive/exact-kernel-failures.md`, "#577: a loop between two rulings";
- the elliptic walls (#571): a plane in the warning band through a wall's
  tangent line, the same ellipse turned a hair beside a block's planes, two
  touches at the ends of a half-axis beside a third wall, a third surface
  through a node of a meet, and a round bar touching an elliptic hole at a
  point, named in `archive/exact-kernel-failures.md`, "#571: elliptic walls";
- a part whose sphere a plane cuts through a pole of its chart is
  declined where another non-plane surface of the part, whose axis misses
  the sphere's centre, is related to the sphere, even apart: it is read
  about no other axis then (#938). A bore, a knob or a ring whose axis
  holds the centre, the chart's or another, no longer keeps it so: a ball
  bored or knobbed along its axis and then cut at a slant through its pole
  is built, the body the other order leaves (#1107) — but at the tilts
  where the bore's or the knob's rim passes within `FRONT`, some 3°, of a
  pole of the chart the cut reads the sphere in: there the cut first is
  built, the bore having the sphere read again (#1209), and the bore first
  with the rest kept is left undrawn (#1133). A ball also carrying a curve
  that is no circle, the mouth of a hole bored off its centre, is read about
  no other axis, and a bore through its centre whose rim passes that near a
  pole of its chart is still declined;
- a cut at a slant a few tolerances off a pole, past where the sphere is
  read again, is built along the tilted circle, its volume off by up to a
  few units of 1e-7 there, held to 1e-6, where elsewhere it is good to a
  billionth of what it holds: the flux the angle about the axis sweeps
  round the pole is large, and cancels (#958).
