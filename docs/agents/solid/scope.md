# The exact kernel: scope

Read this page for the surfaces, the curves and the operations the exact kernel holds, and nothing else.

It holds the section "Scope".

What is left to other pages: Why a fact is decided once is on [`deciding_once.md`](deciding_once.md).

Back to the [`larissa_solid` index](README.md).

## Scope

- **Surfaces:** planes, circular cylinders, elliptic cylinders (#571),
  circular cones, spheres and tori (#576), nothing else. A B-spline surface or
  curve is held too, and no operation is taken on it (#1406,
  [`free_forms.md`](free_forms.md)).
- **Curves:** lines, circles, the conics a plane cuts a cylinder or a cone
  along at a slant (#552), and the curve where two cylinders meet, square to
  each other (#498) or at any other angle (#577), either of them elliptic
  (#571). An elliptic wall meets a plane
  square to its axis along an ellipse, a plane along it along the rulings
  it cuts or touches, any other plane along an ellipse, and a round or
  elliptic wall parallel to it along up to four rulings. A cone meets a
  plane square to its axis, a cylinder or a cone of its
  axis along circles or at its apex, a plane holding its axis along two
  rulings, and any other plane along an ellipse, a parabola, a branch of a
  hyperbola, two rulings through its apex, the ruling it touches along, or
  its apex alone. A sphere or a torus meets a plane square to its axis
  along latitude circles, a touch at a crest or a root, or its pole; a
  plane holding its axis along its meridians; and a coaxial cylinder, cone,
  sphere or torus along one or two rims. A sphere meets any other plane
  along a circle of another axis (#805), one through a pole of its chart
  read about the circle's own axis (#938), or at the point it touches
  within the tolerance (#939), and a face bounded by circles of several
  such axes is drawn whatever poles of its chart it holds (#940). A bore, a
  knob or a ring through a sphere's centre whose rim passes within some 3° of
  a pole of its chart (#962) is built with the sphere read about an axis
  clear of every circle on it (#1209); a face a plane's circle leaves that
  near a pole, short of running through it, is still declined. A plane a hair `δ` inside a sphere, whose
  small circle, `√(2rδ)` across, crosses an edge of either face, is joined
  and cut as the touch a hair further out (#960): the rim's arc and the
  line the plane cuts the rim's plane along, within the tolerance of each
  other, are kept as the circle (decision 6), which no sphere has to trace
  as a line. A cone within the
  tolerance of a plane or a cylinder of its axis all across the box, two
  walls nearly parallel that stand within the tolerance or a chord's sag
  of each other, a cone pair of the few kinds "A cone against another
  wall" names (#577), a plane at a slant
  through a torus, a wall of another axis against a torus, a cone or a
  round of another axis against a round, off a sphere's centre, and an
  elliptic wall against a round, are declined where
  their faces may cross: the operation gives no answer, which
  the harness counts as such rather than as a wrong solid. Where the faces stand clear of each other — a
  bore square into one side of a hexagonal prism, beside the next side, or
  drilled right through it past the far side's slanted neighbours — the pair
  is passed over, decided on the faces themselves rather than on the boxes
  round them (`combine/clear.rs`), along the directions the two surfaces and
  their straight edges offer; beside a cone, also where the other face
  stands inside the hollow the cone's face leaves about its axis, or beyond
  a plane touching the cone along a ruling — a hex socket in a chamfered
  head, a pocket beside a countersink, a block beside a point's slope; and
  beside a torus, where it stands inside the hollow the torus's face leaves
  about its axis — a hole or a post anywhere in the flat top of a rounded
  shaft (#1402).
  Every leaf of the sixteen cases and
  of the campaign stands on a plane of the origin, so neither is needed to
  hold them.
- **Operations:** raise a profile of straight runs, arcs and ellipses along
  its plane's normal; turn a profile of straight runs and arcs, each
  parallel, square or slanted to the axis, an arc about its own centre;
  join, cut; chamfer one straight edge between two flat faces (#696); chamfer
  or fillet a closed run of tangent lines and arcs round a flat face (#1403). A
  turn of an ellipse is a broken step (#632). A turn about a
  line that is no axis of the planes the rest
  of the part stands on brings cylinders at a skew angle to those, built
  since #577 where #533 left a broken step.
