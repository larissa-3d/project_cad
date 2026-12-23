# The exact kernel: a cone against another wall

Read this page when the work touches a cone meeting a cylinder, an elliptic wall or a cone of another axis: the curve they meet along, what is declined, and how a cone's face is cut into triangles for it.

It holds the section "A cone against another wall".

What is left to other pages: The curve two cylinders or elliptic walls meet along is on [`the_curve_two_walls_meet.md`](the_curve_two_walls_meet.md).

Back to the [`larissa_solid` index](README.md).

## A cone against another wall

A cone meets a cylinder, an elliptic wall or a cone of another axis along
a curve read along the cone's rulings (`meet/ruled.rs`). The ruling at the
angle `θ` about the cone's axis is the line `F(θ) + l·d(θ)`; it meets the
other wall's quadric where

    A l² + B l + C = 0,

`A`, `B`, `C` trigonometric in `θ`, and the discriminant `D = B² − 4AC` is
a trigonometric polynomial of degree four. The curve is seen on the cone
in its own `(θ, l)`, which is why the cone gives the rulings: no second
parameter to solve for, and the nappe is a bound, `l` past the apex's
`l_a`. Each span of `θ` where `D ≥ 0` and the roots stand on the nappe is
one closed loop, its two roots joining at the span's ends, run as
`θ = m − h cos t` and read there by half-angle forms, Taylor roots within
a hundred-millionth of a radian of a simple zero; a double zero of `D`
inside a span is a node, one alone a contact; `D` positive all round makes
two loops winding round the cone, or one where the other wall holds the
apex.

The zeros of `D` are looked for between angles half a degree apart: one
where `D` changes sign from an angle to the next, and two where it has one
sign at both and the other where it turns between them, one either side of
the turn. A stretch of rulings narrower than that step shows at neither
angle. A bore along a cone's axis whose wall passes 2e-7 beside the cone's
apex is missed by two such stretches, each 0.075° wide; with neither seen,
its one loop was read as two or as none, depending on the side the bore
stands, and the step was refused (354000000003214, #577).

A root `l` is read in the form free of cancellation, except by the
cone's foot, where `l`, `B` and `C` are all nought: there it is always
`(−B ± √D) / 2A`, the other form being one rounding over another (#707).
The angle on the other wall is unwrapped along each loop from a table of
its values, halved where it leaps — near the other wall's axis a small step
sweeps a wide angle — and capped, since a loop all but a point leaps
everywhere.

A cylinder or an elliptic wall grows away from its axis, so `A ≥ 0`. A
cone's quadric does not: two cones are read along the rulings of the one
whose least `A` round the turn, as a share of its greatest, is the larger,
and a root counts on the other cone's own nappe only. Decision 2 snaps a
touch within the tolerance as for two walls: the other wall moves along
the direction square to both axes until the ruling nearest it touches; two
cones are not moved.

Declined as unsupported, where the faces may meet and do not stand clear —
the last two, a hole in a pointed face and grazing, only where the body they
make does not draw right:

- **A ruling along the other wall's axis.** `A` falling under a millionth
  of its greatest round the cone — the other wall's axis at the cone's own
  slope to its axis — where the far root runs off to infinity.
- **A hair off coaxial**, where the curve is all but a circle of each and
  the boolean reads the two faces as too near to part (5361127255).
- **An apex within the box on the other wall** (`on_the_apex`): every ruling
  meets it at once, and the curve has a point no ruling crosses alone
  (#1283). Out of the box no ruling the bodies hold reaches that point, and
  the pair is built. A shaft tapering to a point far past its end, bored
  beside its axis, was declined for the bore's rim alone: that circle is read
  as its own cylinder, which passed through the point (352000000000590,
  #577). The apex is then a double zero of `D` where the loop runs from the
  cone's nappe onto the other, so a loop is kept where it stands on the nappe
  between any two of its nodes (`ruled/configured.rs`); read at one angle, it
  was kept or dropped according to the side of the axis the bore stood on.
- **A hole in a pointed face** (`on_a_pointed_face`, #711): a component of
  the curve that does not go round a cone's axis while a face of that cone
  holds its apex, as a pole or a corner. In `(θ, l)` the apex is a line
  standing for one point, and a fan from it beside such a hole may lay two
  edges along one ruling, its triangles crossing: the pair is let through
  as the nearly parallel walls of
  [`the_curve_two_walls_meet.md`](the_curve_two_walls_meet.md) are, and the
  body, in doubt but not noted unstable, kept only where its drawing holds. A component going
  round the axis parts the apex from the rest, and is built at once.

  The cone's flat development, on which the apex is one point, is not
  built: a hole looked at and found uncrossed needs no other chart, and
  those that draw crossed, which alone would gain by it, stay declined.
- **Grazing** (`grazing`, #720): a cone and a wall that come closer than
  the coarsest drawn chord's sag without meeting within the tolerance, at
  a nearest approach of the cone's rulings standing on a face of each
  operand — the gap over `EPS`, under the larger of the two walls' sags
  there, each cut by `divisions_in` at `COARSEST_DRAWN`. Their triangles,
  each wall's on its own grid, may cross there, so the pair is let through
  as the nearly parallel walls are, once the boolean is declined, and
  the body kept only where its drawing holds. The place is read on the
  faces themselves, its foot on each surface within that sag of a face
  lying there
  (`combine/related.rs`), the boxes round the faces only sparing what
  cannot be on them (#907): a slot's drafted round end leaves its front a
  few degrees short of the ruling that comes nearest a fillet's round
  tangent to that front, a ruling the cone's face never reaches though the
  round's box holds it, and the fillet was declined there.

The declines of two walls nearly parallel, on
[`the_curve_two_walls_meet.md`](the_curve_two_walls_meet.md),
reach a cone only by the sag: a cone
in #552's band is checked by `closer_than_a_sag`, its size read along
the ruling at each height, since the sliver and the stretch assume one
section all along.

On the cone's side the tessellation follows. A curve on a cone is sampled
at the cone's own grid, read for the widest the curve reaches, with the
angles of the cone's vertices as rays, so that the face's edges stand on
the same rulings. A cone face away from its apex is cut in columns between
the rulings of its grid (`tessellation/outline/columns.rs`): a sample on a
ruling is laid on it to the bit, each interval of a ruling is decided in
or out of the face by the winding of its outline, and each column is
swept alone, no point added; where a segment crosses a ruling the face is
swept whole. A face going round its axis is cut open at a grid angle no
loop only touches: a loop touching the angle at one sample, a rounding off
it on one side, gave one edge of the opened turn a vertex the other lacked
(`Opened::at`, 93075255850165). A face holding its apex counts a curve
going round it as a circle about the axis, for its pole.

In `(θ, l)` a segment running along `l` across `θ` is no chord of a cone
whose radius changes along it — the chord's angle runs as the inverse of
the radius — so a sliver beside a hole, though inside one column, can cross
the wall the hole is cut by. The columns are still cut that way; what
answers the seeds that showed it (#710) is elsewhere. Twenty of the
twenty-two, 93075255850034 among them, hold by work landed since #577, and
93075255850400 because a body whose triangles cross is cut again finer
([`triangles.md`](triangles.md), "Cut again where triangles cross"). The
last, 93075255850694, is not the chart's: a post touches the cone's rim from
outside, and one triangle of the cone's wall there stands on the same three
corners however finely the body is cut. It is gone where the body is cut
again with the samples of edges that all but touch made one place (#872). Laying the face on its development,
or on `(θ·r(l), l)`, mended 93075255850034 and broke some forty others;
cutting the columns in rows too mended four of the seeds and broke one
`main` holds. None was kept.
