# The exact kernel: turning a profile

Read this page when the work touches a revolution in the exact kernel: a profile of straight runs and arcs turned about an axis, the cones, spheres and tori it makes, a partial turn, or what a turn declines.

It holds two items of "What the kernel can do, and what is left" (turning a profile, and the surfaces the kernel decides) and the section "Turning".

What is left to other pages: The boolean on those surfaces is on [`the_boolean.md`](the_boolean.md); the revolution of an ellipse is among the items left on [`what_is_left.md`](what_is_left.md).

Back to the [`larissa_solid` index](README.md).

## What it can do

- **turn a profile of straight runs and arcs** about an axis lying in its
  plane: by any angle up to a whole turn, either way, adding or taking away
  matter. A run parallel to the axis turns into a cylinder, a run square to
  it into a disc or a ring, a slanted run into a cone — a chamfer, a point, a
  countersink, a taper (#536) — and an arc into a sphere when its centre
  lies on the axis and a torus otherwise — a ball end, a rounded shoulder, a
  round-bottomed groove (#576) — and a partial turn ends on two planes
  holding the axis (`brep/turned.rs`). The section [Turning](turning.md#turning) says
  how.
- surfaces: planes, circular cylinders parallel or square to each other, and
  circular cones against cylinders and cones of their axis; a sphere or a
  torus against a plane square to or holding its axis, and a coaxial
  cylinder, cone, sphere or torus — a bore through a ball, a shaft joined to
  it at its equator, a groove cut in a shaft (#576); a sphere against a
  plane at a slant to its axis or off it, along a circle of another axis —
  a ball cut at a slant, the chamfer at the foot of a rib cut from a ball
  (#805), through a pole of its chart too, the sphere read about the
  circle's axis (#938), or at the one point it touches within the
  tolerance (#939), and a ball cut by flats whose planes are not
  parallel, whatever poles of its chart the sphere left holds (#940);
  a sphere against a cylinder, a cone or a round whose axis holds its
  centre, and two spheres of one centre and radius, whatever axes each
  was turned about (#956), a circle passing within some 3° of a pole of its
  chart (#962) having the sphere read about another axis (#1209); a plane
  against a cylinder or a cone at any angle (#552);
  elliptic cylinders (#571)
  against planes at any angle and round or elliptic walls parallel or
  square to them; curves: lines, circles, ellipses, the
  conics a plane cuts a wall along at a slant — an ellipse, a parabola, a
  branch of a hyperbola — and the curve two perpendicular walls meet
  along, either of them elliptic (#571). A round meets its coaxial surfaces
  along circles — its latitude circles and the rims a touch leaves — and a
  plane holding its axis along its meridians. The section [The conic a plane
  cuts a wall along](the_conic_a_plane_cuts.md#the-conic-a-plane-cuts-a-wall-along) says how a conic
  is held.

## Turning

#533 brought the kernel its first turn, of the profiles whose surfaces it
already had: every run parallel or square to the axis. #536 added the cone,
and with it every slanted run; #576 the sphere and the torus, and with them
an arc. The body is laid directly, as a raise lays its
walls, rather than raised in slabs and joined or swept through the raise's
code: one surface per piece of the profile, one circle per corner.

- **The reading** is decided once, before either kernel, in `turning.rs`:
  whether a turn is whole (within a thousandth of a radian), which side of its axis the area lies on, and how close to the axis
  counts as on it — a thousandth of the area's furthest point from the axis,
  on either side, the band of #487 and #488. An area
  across its axis is cut along it before the body is asked, and each side
  turned apart. `Straight` is the profile laid against its axis, its corners
  read `(h, r)`, along the axis and away from it: every run within the
  tolerance of parallel or square to it laid so, exactly, and every other
  slanted as drawn, joining no level; one that cannot be laid so is declined. Levels closer than the tolerance are one across the whole profile,
  its holes' included, and laying holds to that: a wall or a gap between two
  of them is not there. A slant's two corners stand on the levels the runs
  beside them give them, so a chamfer's ends are, to the bit, the radius of
  the cylinder and the height of the shoulder it joins, and its angle is
  never snapped; a slant reaching within the band of the axis ends on it, at
  an apex. An arc is laid the same way (#576): its centre is laid like a
  corner — on the axis within the band, else on a level within the
  tolerance — its radius read again from the laid centre to the laid start,
  its end laid on that circle along the coordinate its next run leaves free,
  and its turn read again between the laid corners; `Corner.bend` carries
  it as `Bend { center, turn }`, the centre in `(h, r)`, `r` nought on the
  axis and negative across it, and the turn in radians, anticlockwise
  positive. So a ball end, a rounded shoulder and a round-bottomed groove
  are tangent by construction where the laid numbers say so, and the circle
  a corner turns along is one circle for the arc and the run beside it. A
  ball end a hair larger or smaller than its shaft, whose end stands within
  the tolerance of tangent to the level its next run keeps, is laid tangent,
  the pole slid along the axis onto the circle. An end whose level is tangent
  to the circle within what the kernel tells two places apart by lands at the
  point of tangency when it is nearer to it than to a crossing, which a
  rounding sends its square root away (#1407). An arc joins no level, and
  the rules that re-read a laid profile column by column are not taught
  arcs: one that crosses a run, that a corner comes within the tolerance of,
  or that reaches the axis anywhere but at its ends — a pinch — is not laid,
  and the step is declined (the flats turned it until #632). There is no
  angle below which a run is
  taken for parallel or
  square but the tolerance itself, so the kernel turns cones a hair from a
  cylinder or a disc. A hole a hair inside its outline opens onto it as a notch, a
  slot a hair wide closes, and the outline's run along the wall that went is
  left in pieces, each answering to its number. Where laying makes the
  profile touch itself, it is read again as the matter it bounds, column by
  column between its levels along the axis, a slant crossing a column whole
  (`turning/straight/bounded.rs`); it is declined only where that matter is
  not one piece, or touches itself at a corner. A profile laid to no area —
  a disc a hair thick turned about its edge — is nothing, and turns into an
  empty body counted past its numbers; a hole laid so is not there. A fin
  a hair thick at a cone's end is not there, and a hole a hair under a rim
  past a chamfer opens onto it. The flats, removed by #579, handed such a wall, kept it a
  hair thick, and their boolean left it open (533626745, 5361217405,
  5365201759). A slant shares no level with the corners beside it, so a
  corner within the tolerance of a slant it does not end, read one
  coordinate at a time as levels are told apart, cannot be laid onto it,
  with one exception: a run bringing the slant's own end back to within the
  tolerance of it stays that close the whole way, so the sliver between is
  thinner than the tolerance, and the slant ends where the run back does
  (`turning/straight/slivers.rs`, 5365208537). Any other such profile is
  declined — a hole under a chamfer — and so is one with a run across
  a slant, or a corner on the axis between two runs that both leave it, a
  pinch the turn would close on a point (`turning/straight/contacts.rs`). A
  corner on a level of its own a run past the tolerance from a slant's end
  is no contact (5361126605).
- **The placement** (`brep/turned.rs`). A corner `(h, r)` turned by `φ` is
  `O + A h + r (R cos φ + S sin φ)`, `S = A × R`: the turn `DQuat::from_axis_angle`
  makes. A turn backwards is the turn forwards about
  the axis turned round, its corners read along it the other way, so the
  sketch's plane is always the end the turn opens on. A turn within
  `Scale::HAIR` tolerances of a quarter, a half or three quarters of a turn,
  at the profile's furthest corner, is taken as that turn exactly, its
  cosine and sine from a table: the ends then stand on the planes a raise from
  the planes of the origin stands on, and a half turn ends on one plane.
- **The construction** (`brep/turned/faces.rs`, on the raise's own
  `brep/laying.rs` and `brep/piece.rs`). Runs on one line are one piece. A
  piece parallel to the axis lies on `Cylinder::about(O, A, r)`, the very
  cylinder a circle raised along that axis lies on, so a coaxial bore is
  decision 1's identity and needs no tolerance; a piece square to it on the
  plane through `O + A h` square to `A`; a slanted piece on
  `Cone::through(O, A, [from, to])`, whose rims are then the very circles of
  the cylinder and the plane beside it; an arc piece on a sphere where its
  centre lies on the axis, on a torus otherwise
  (`brep/turned/faces/round.rs`), shared with one already laid that its four
  corners and its middle stand on, and with the side its normal gives, its
  sweep's sign deciding `flipped`; a piece on the axis on nothing. A
  partial turn has a corner where each corner off the axis starts and ends,
  and the arc between them; one corner where a corner on the axis stays; a
  straight edge where each piece starts and ends, a meridian arc on each end
  plane where the piece is an arc; and the two ends, holding
  the profile's holes as holes. A whole turn is its limit, the two ends
  closing on each other: a whole circle for each corner off the axis, no
  corner but at a cone's tip or a round's pole — a square turned about its
  side is two discs
  and a cylinder between two circles, a point turned whole a disc and a
  cone with one vertex, at its tip, and a ball one face with two poles and
  no loop. A half turn lays its closing line on its
  opening one only where the piece is square: the rulings of a cone at
  nought and at a half turn are two lines, and a sphere's closing meridian
  lies on the opening one's great circle, so `tidied` merges the two ends.
  A hole of the profile, or a notch on the
  axis, turned whole leaves a closed hollow inside.
- **Tidied and checked** as a boolean's result is (`assembly::tidied`):
  faces on one surface with one side merged across what nothing else uses,
  and the body verified. On a turn this only changes a half turn of a profile
  touching its axis: the two ends are one face answering to both numbers,
  and each pair of radial lines, laid on one curve, one diameter, the corner
  on the axis gone — and a half-turned arc, whose closing meridian lies on
  its opening one's great circle, the same way.
- **Declined:** a corner turned, or the slit a partial turn leaves, narrower
  than the tolerance (`Declined::Travel`) — past the reading's own rules,
  which make such a turn nothing or whole first; a profile whose corners
  stand on each other, or with a corner on the axis between two pieces that
  both leave it (`Declined::Profile`), which the reading declines before
  the kernel sees it.
- **The numbers** are the ones the flats gave, kept so that a part saved
  before the exact kernel turned keeps the numbers of its faces: run `k`, the
  outline's first and then each hole's, names the face it turns into, a cone,
  a sphere or a torus included — one arc is one face; a run on the axis,
  or one laid to no length, names none; a partial turn's opening end is
  `runs` and its closing end `runs + 1`. The count a turn moves the part's
  counter by is the flats' `faces_end`, quirk included, counted since #579
  without a mesh and with the same numbers: a whole turn counts up to its last
  run whose sweep, in steps of a sixty-fourth of a turn, holds a piece thick
  enough to keep, read on the profile as drawn (`body/turned.rs`,
  `numbers_turned_whole`, `swept`), so the steps after a shaft drawn the usual
  way, its last side on the axis, keep the numbers a part saved before turns
  were exact gave them — and so do the steps after a shaft whose side was drawn
  within the band, laid on the axis since but counted then.
  `Straight::numbers` counts the profile as laid, for the pieces of an area
  across its axis, which `main` never turned. A face a wall a hair thin left
  in pieces is told apart by the first boolean, as a cut's pieces are: the
  second piece answers to a number of the pieces', and the steps after it
  number their faces from the count the flats gave the profile with its wall.
