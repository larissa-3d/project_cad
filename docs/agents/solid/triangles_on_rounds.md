# The exact kernel: the triangles of a sphere or a torus

Read this page when the work touches the triangles of a sphere or a torus, the rounds: their sampling, outlines and strips.

It holds one item of the section "Triangles": the rounds (#576).

What is left to other pages: The rest of the section is on [`triangles.md`](triangles.md) and the pages that follow it.

Back to the [`larissa_solid` index](README.md).

## Triangles, continued: the rounds

- **Rounds** (#576, `tessellation/sampling/round.rs`, `tessellation/outline/
  round.rs`, `outline/strips.rs`). A sphere or a torus is doubly curved: a
  chord of a latitude circle sags towards the axis and a chord of a meridian
  towards the tube's centre, and a triangle reaching from one latitude
  circle to the next would leave the surface by far more than the tolerance
  however fine the grid of angles. So a round carries two grids, one of
  angles about the axis, cut for the widest circle any face on it reaches —
  a zone across the equator reaches `r`, a ring `R + r`, read off the surface
  and the face's extent along the meridian, not off its edges alone, and made
  a multiple of the grid of every cylinder of the body on the round's axis
  touching it, its radius an equator's, wherever it stands along the axis;
  standing within twice the sag of its own chords of an equator — as two
  walls are told close — where one of its faces comes within the band the
  round stays that close to it over, √(2 r h) either side of the equators'
  plane for a reach `h` and a tube `r`; or sharing a rim with it within
  that of the circle of a row of the round's grid about that rim; whose
  grid starts the same way round (#644, #1123): a ring round a post of
  its inner radius is touched
  along a circle that parts neither face, and its chords along it, on its
  own grid, cut across the post's between two of its steps (5576855166) —
  and one of rows along the meridian, cut for the tube's radius; each takes
  a little under half the tolerance, since the two sags add up along the
  hypotenuse of a triangle of the lattice. A wall crossing a round a hair
  from a row — a half ball cut by a shaft from a few tenths of a micron to
  a few thousandths under its radius, its rim a hair under the equator or
  the row below — leaves between them, along the strip from the rim to that
  row, a ring thinner than either face's chords sag: on columns of its own
  the strip reached across from a step of the wall's to the next, through
  the wall's chords (#1123); on a multiple of the wall's grid each of its
  columns stands where the rim has a sample, and the strip stays outside
  the wall's chords. A wall a hair off an equator — a bore a hair narrower
  than a ring's inner one, a shaft a hair wider than a ball — shares no
  rim with the round, and the chords of either sag through the hair between
  them (956002773, 956002803, 956000000, 956006352); a wall of an
  equator's or a row's radius far along the axis from it — a rod a hair
  outside a ring's inner equator standing above its tube, a rod on the end
  of a post a ring touches — is not counted. The walls are taken one at a
  time, those touching the round first, then the nearest, and one whose
  multiple with those taken would pass the most a turn is cut into is left
  out alone: leaving them all out gave a ring round its post back its own
  steps for a rod clear of it, and a half ball cut by a shaft a hair under
  its radius for a pin bored beside another row, and both crossed again at
  the wall they had lined up with. A post touching a ring's inner equator
  but stopping a hair short of it is still counted, as #644 counts it: read
  off its faces' extent, it was left out, and the ring crossed it. A wall of
  exactly an equator's radius none of whose faces comes within that band of
  the equators' plane is still counted, but taken after every other: a rod
  of a ring's inner radius standing above it, taken first, left out the
  shaft a hair inside its outer equator, whose rim crossed (#1130). Each
  face is read alone, since coaxial walls of one radius are one surface: a
  rod above the ring and another below it, read together, stood across the
  plane. A round's
  rims join a group of walls closer than twice a chord's sag about its axis
  (`sampling/axis.rs`) only where each stands close to one of them itself,
  each in that wall's group alone with the round's rays, not joined to each
  other as a cone's are: a round's strips stand on its own columns between
  its rows, not from rim to rim, and a shaft's rim a hair under a ring's
  outer equator, given the rays of a rod close to its inner one, had the
  strip from it reach across them (#1123). Every latitude circle is sampled on the
  round's angles as a cone's rim is on the cone's, and every meridian arc on
  the round's rows, the opening and the closing meridian of a turn on the
  same rows whatever circle each lies on, none within the round's room of a
  latitude circle or a pole of the face it bounds. A meridian arc whose other
  face is laid out along it too — the rim a bend of a pipe shares with a
  straight stretch, a cone, a ball or a flare it is no meridian of, or a
  second bend — is sampled at the places of every face it bounds (#1311,
  `tessellation/sampling/rim.rs`): the rows, the levels and the cut of each
  round it is a meridian of, and those the circle takes on its own wall as any
  other does, merged along the arc, two within the kernel's tolerance being
  one and the round's kept. On the first ring's rows alone, a pipe turned in
  space was declined `Undrawn`: its straight stretch had no angle of its grid
  both its rims pass at a sample to be cut open at, nor had a ball in the
  chart read about its rim, nor a second ring its own rows. An arc between one
  round and planes stands on the round's rows alone. A face is cut at no row
  within a hundredth of a step of an end or a level of it, where the strip
  left beside it would be a sliver, its triangles nearer a face across a
  sharp edge than that face's chords sag (#956) — but where a wall runs
  from a rim beside the face, the two side by side, their outward normals
  there opposed, with matter or a void between them, and ends on that row
  a hair inside the round, and every sample of the rim stands at one of
  the face's angles (#1127, `outline/knife.rs`): a half ball less a shaft
  a hair under its radius up to its centre, the rim within a hundredth of
  a step under the equator, the wall from it up to the shaft's top, which
  stands there a hair under the sphere; the same rim on a whole ball, a
  ball less half the shaft, the mirror from the centre up, a ring less a
  coaxial shaft of a hair under its outer equator, a shell joined with
  such a shaft in its cavity. With the row left out, the strip ran from
  the rim to the next row, its chords leaning inside the wall and through
  that top, and the folds churned over the crossing for some seventeen
  seconds a cut; kept, each sample of the rim has a point of the row on
  its ray, and the sliver between them stands outside the wall's chords,
  whose meridian is straight. A rim sampled between the face's angles —
  the ball turned at a slant less the shaft, its face read about the
  shaft's axis on a grid of its own, all but a few of its rim's samples
  between that grid's angles — keeps the row out, and is drawn as before,
  crossed (#1151): kept, the sliver joined a point of the row to a sample
  of the rim a part of a step aside, as #956 found it, and the cut took
  seven times as long. A wall running from
  the rim away from the face, the shaft joined with the ball, leaves the
  row out as before. A meridian arc keeps
  every row: where one of its samples stands on a row a face leaves out, the
  face's column runs on through that point rather than the face being cut
  there, so the faces either side still share every sample of the arc; an
  arc that left the row out too opened the drawing where a face turned a
  corner a hair from it. A face is laid out in `(θ, φ)`, each
  sample on the line of its edge — a latitude circle's at the circle's own
  angle along the meridian, a meridian's at the arc's own angle about the
  axis — so that its boundaries are exactly square to the chart;
  the poles are laid as a cone's apex is, a loop passing through one running
  along its floor the way that pole's floor runs, the low one up the angle
  and the high one down, and a face holding a pole within it taking the
  whole floor as a loop of its own. It is then cut in strips between the
  rows, each strip a row of columns between a boundary running down and the
  next running up, and a column's bottom and top are its boundaries where
  one runs there and the row itself where none does: there the face
  continues across the row, and the lattice points of the grid along it are
  added inside the face — the one exception to "no point is added inside a
  face", on no edge, so that every edge's samples are still shared with the
  face beyond it; shared by the strip below and the strip above, and by the
  two walls of a face cut open at an angle, which stand for the same points
  a turn apart. Each strip is swept alone, so that no triangle reaches from
  one row past the next, and a triangle with two corners on a pole's floor
  is the pole twice and is dropped: what is left is a fan from the pole. A
  whole ball, one face with no loop, is laid out from its two floors and the
  walls at the angle nought; a whole ring, with no loop and no vertex, from
  the walls alone, closed along the cut of its chart at the top and the
  bottom of the window, which stand for one circle; a ring turned part of
  the way, winding round the tube between two whole meridians, from those
  two meridians, closed along the cut the same way. A face of a ring a
  boolean leaves reaching across the cut (#623, `outline/round/crossed.rs`)
  is laid the same way: each loop is broken where a meridian of it crosses
  the cut and laid to the window's top and bottom, and a face running round
  the axis — a ring with holes cut in its tube, a band the cut runs
  through — is walled as a whole ring is, at an angle of the grid no
  meridian stands at, the walls standing only where the face does and a
  latitude circle running round the axis laid from wall to wall. The angle
  the face is laid from is read off the samples of its loops but those
  running round the axis, which sample every angle of the grid; where no
  angle of the grid stands clear inside the widest gap between them, it is
  the middle of the one gap between neighbouring samples both of whose
  sides are meridians of the face, and only then the widest gap between its
  meridians (#644). Read off every sample, a ring notched by a coaxial turn
  of 270° between two whole latitude circles was laid from the middle of the
  notch, and a ring turned 359.9° slit along a crest a post's end rests on
  from half a turn round, through the face (5585617453, 5585602707). For its
  strips to end where the face's rims stand, a meridian arc of a round is
  sampled at every level of its faces it runs across — on a ring the cut
  among them (#623), on a sphere and a spindle beside a coaxial turn of
  another extent (#628) — each such sample laid at its level bit for bit
  rather than where its point reads back; a point the boundary only passes
  through along a meridian, a vertex where an edge of another face parts
  it, is no level of the strips; a face's meridians within `CLEAR` of each
  other stand at one angle, as do its latitude circles where the kernel's
  tolerance at the round's radius makes them one too — a file writes a rim in
  several arcs, each on a circle of its own (#1209), while two rims of a
  shallow dome that near in angle may be two — and a loop laid through a
  pole's floor is moved back onto the bits it was read at before the face is
  cut open at an angle (`outline/strips.rs`, `outline/round.rs`,
  `outline/round/floors.rs`);
  and a face winding round the tube is gridded for the crest even where all
  its rims stand at the inner equator, beside a shaft touching it there. A
  round's latitude
  circle whose radius is a coaxial cylinder's — the equator a shaft ends in
  a ball at — lies on both and is sampled once, on the shaft's grid and the
  round's. A face of a ball and a face of a coaxial wall bounded by the same
  circles of the wall, the sphere standing no further off the wall anywhere
  between them than `Scale::HAIR` hairs — four hundred of the kernel's
  tolerances — nor than a hundredth of the tolerance the body is drawn at, are
  a ring neither face of which is drawn (`skins.rs`, #1137), as neither face
  of a skin of no thickness is. A ball less a shaft through its centre leaves
  one where the shaft stands past decision 12's hair and that close under the
  ball's radius: between the two circles its wall meets the sphere along,
  where the shaft goes through the ball and no face is left to draw, only
  those two circles as its edges; or between one of them and the shaft's end
  plane, standing inside the band so near that circle that the circle it cuts
  from the sphere and the shaft's rim are one, where the end plane's disc and
  the ball's cap beyond close against each other along the rim. Drawn, the
  ball's face was cut at the row of its grid inside the band, its triangles
  fanned from that row's points onto samples of its rims the row has not — the
  wall's grid's among them — and leaned off the sphere by as far as a chord
  sags, far further than the ring is thick: they crossed the wall, and the
  folds they left took tens of seconds to go through, most never undone. The
  kernel's tolerances are the body's scale's, which keeps the reach of the
  widest tool that ever cut it (#824): a shaft standing out twenty times as
  far as the ball it bores brings a tolerance twenty times as coarse, and the
  ring forty of those under the ball's radius leaves is dropped as the issue's
  is. The hundredth caps it: a shaft ten thousand times as far would bring
  four hundred tolerances twenty times what the view draws, and its rings past
  a hundredth of the view's tolerance are drawn. Off the tolerance asked
  alone, the view dropped rings thousands of times as thick as the issue's, an
  export rings as thick as its gap, and a part joined to flats their matter. A
  thicker ring is drawn as before: at the view's tolerance, crossed up to two
  or three ten-thousandths thick in a ball of 5 — about a third of that
  tolerance — and sound past it. So is the ring an end plane further into the
  band leaves on itself, its rim off the sphere by more than the kernel's
  tolerance: its faces are bounded by other edges, and it is crossed far
  thicker. A coaxial wall a hair inside a ball otherwise, whose rim stands
  further than twice the sag of its chords from the circles of the rows
  about it, or whose grid has no multiple with those taken under the most a
  turn is cut into, is not drawn in common with it: a family the campaign
  measures.
