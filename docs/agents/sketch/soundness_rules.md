# Soundness of a drawing: the rules every area keeps

Read this page to know what a random drawing is held to: the rules every area keeps, the promises, and what the rules cannot see.

What is left to other pages: the drawings generated, in [`soundness_drawings.md`](soundness_drawings.md); running a campaign and what the first ones found, in [`soundness_campaigns.md`](soundness_campaigns.md).

Back to the [sketch index](README.md).

## The rules

They live in `crates/sketch/tests/random_sketches/rules.rs`, and are checked
after **every** gesture of a drawing.

| Rule | Function | What breaks it |
| --- | --- | --- |
| Tint is measure | `tint_is_measure` | the triangles an area is tinted with cover more or less than its outline encloses |
| Matter is measure | `matter_is_measure` | the triangles an area raises cover more or less than its outline encloses with its holes taken out |
| Nothing missing | `nothing_missing` | a place something closes around lies in no area |
| Nothing extra | `nothing_extra` | a place lies in two areas, or in one while nothing closes around it |
| Matter tiles | `matter_tiles` | a place something closes around lies in the matter of no area or of two, or one nothing closes around lies in some |
| As many as closed | `as_many_as_closed` | the drawing is given more or fewer areas than it closes |
| Order does not matter | `laid_alike` | the same drawing laid again — in another order, moved, turned, mirrored — gives another count of areas, or puts a place in an area of another size |
| Answers | `answer` | finding the areas panics, or does not come back within the patience given |

The rules read **plain data** — outlines, holes, triangles, places — and never
a `Sketch`, so that each is caught out by a list of areas broken on purpose in
`every_sketch_keeps_its_areas.rs`. A few decisions are worth knowing before
reading a report.

**The tint covers the holes, on purpose.** A shape drawn inside another is
tinted twice ([`closed_surfaces.md`](closed_surfaces.md)), so an area's
triangles are held against what its **outline** encloses: `Region::area()`
with the holes added back, each hole being the outline of an area one level
deeper. A place lies *in* an area when it lies in its triangles and in none of
its holes.

**The matter is something else, and is held apart.** What an extrusion raises
is `Region::face_triangles`, the outline with its holes cut out through
corridors (`crates/sketch/src/regions.rs`). It is held to `Region::area()`,
the outline with the holes taken out — with the same sampling allowance as the
tint, the holes' curves included, since they too are cut out as straight
steps — and the matter of all the areas must *tile* what the drawing closes:
a place something closes around lies in the matter of exactly one area, one
level of nesting answering for each place. The tiling is what sees a rod where
a tube is drawn, which comparing surfaces alone would not: #503's ring was
given no hole, so `Region::area()` was wrong in the same way as its matter and
the two agreed. A corridor is two sides laid on top of each other and has no
surface: a seam is not matter missing, and the rules read it as none.

**The measure is read on the curves, the tint on their steps.** A circle is
tinted as the straight steps it was sampled into, a forty-eighth of a turn
each at most, while `Region::area()` is exact on the curve. A step `c` long
across a stretch of circle turning by `θ` leaves out
`c² (θ − sin θ) / (8 sin²(θ/2))`, which grows with `θ`; across an ellipse, at
most that times how much longer the ellipse is than it is wide. The tint may
stand from the measure by that much for every curved step the outline
actually walks — read off the outline, not off the curves it names, so that a
small piece cut from a big circle is allowed only its own few steps — plus a
little for the ends a weld moved off the curve. That allowance is written in
`random_sketches/areas.rs`; a straight outline gets none.

**Whether a place is enclosed is never read from the walk under test.** A rule
checked by the code it checks would agree with every bug. It comes from a
reckoning of its own, `random_sketches/enclosing.rs`: the curves are cut
wherever they cross, touch or end on one another into a graph with no order
round a vertex and no faces, and a place is enclosed when one of the graph's
fundamental loops winds round it. That is enough, and needs no walk: a place
shut in is wound round once by the boundary of the piece of plane it sits in,
which is a sum of fundamental loops. The winding is read exactly — a straight
step turns by the angle it is seen under, a curved one by that angle plus a
whole turn when the place lies between the curve and its chord.
`what_closes_around_a_place.rs` holds the reckoning to drawings whose answer is
known.

**An area is closed, or it is no area.** Two places nearer than twice the
drawing's own `THE_SAME_PLACE` (`crates/sketch/src/edges.rs`) are one place for
the reckoning; two farther apart than five times it are two. A shape missing
its last stretch by a hair encloses nothing, and an area there is extra.

**The count is read off the reckoning's graph.** Two areas given as one, tinted
and measured right, leave every place in exactly one area: only how many there
are tells them apart. The graph of `enclosing.rs` closes one area for each of
its fundamental loops — its edges, less its vertices, plus the pieces it falls
into. Two edges between the same two vertices through the same middle are one
stretch drawn twice and count once, so the loop they would close, which has no
surface, closes no area (#493): a curve drawn twice, a trait laid along a side,
an arc along its circle. When the reckoning is doubtful, a near touch the walk
may read either way, the count is not held.

**The places looked at** are a grid across the drawing, the middle of every
triangle of tint, and a few places either side of every curve — none of them
nearer a curve than its tint could stray from it, nor than the rounding a weld
works with. A tolerance on a place grows with how far out the place stands;
the drawing has no one size they are all read against yet, which is what #514
is giving it.

**Laid again** means the same points and curves added to a fresh sketch in the
reverse order, each trait drawn from its other end; or moved by a step of the
drawing's own size, chosen so that the fresh sketch's origin lands clear of
everything; or turned a quarter turn, which is exact, and by thirty degrees,
which is not; or mirrored across the vertical axis, which is exact, every arc
and every stretch of ellipse laid from its end to its start so it still bulges
the way the mirror image does. Rules and values are left behind: no area reads
them.

The walk welds a place onto a curve within a distance that grows with how far
out the place stands, so laying a drawing again moves what it welds. An area
laid again may differ in size by that distance, read where its own corners
land, times how far round it is, and by the rounding of the sums it is
measured with — all of it read on that area alone, so that a small area
cannot change by a fifth unseen beside a large one, however far the drawing
reaches. And a drawing is not moved or turned a given way when one of its
near misses lies between the distance the walk welds at where the miss
stands and the distance it welds at where the miss lands: welded in one
laying and not in the other, that miss changes the drawing itself, not the
walk's answer to it. A quarter turn lands every place exactly as far out as it
stood, and is never set aside.

## The promises

Checked after every gesture of a case, on top of the rules of the areas, by
`random_sketches/settling.rs`; what each reads is gathered as the case is
played by `random_sketches/promising.rs`.

| Rule | Function | What breaks it |
| --- | --- | --- |
| A dimension tells the truth | `tells_the_truth` | once the drawing settles, a value it took measures something else, or a rule it took does not hold; or one it refused leaves the drawing other than it was, a point moved, or one more or one fewer |
| Green is fixed | `green_is_fixed` | a point of a piece made entirely constrained is not said settled; the whole drawing, every piece of it made so, is not said fully constrained; or a piece is still green with one of its values taken away |
| The areas hold | `areas_hold` | any rule of the areas breaks once a value, a rule or a drag has moved the drawing |

The half of *tells the truth* that holds a refusal cannot fail in a campaign
on a value or a rule: one the drawing refuses is put back by construction, in
`larissa_part` as in `holding.rs`. Only a refused merge of two points can break
it there; the rest of that half is caught out on data broken by hand.

A value and a rule are read again on the drawing as it stands after each
gesture, followed onto the point that stays when two are joined, and dropped
once they are off it. How far a rule stands from holding is worked out in the
harness from the drawing's places, never asked of the sketch. A length may
stand off by a tenth of a micron on a metre — `HELD`, a hundred times what the
solver settles to — against how far the drawing reaches; an angle by what
moves the end of its arm that far, `HELD` times the reach over the arm, in
radians; an angle whose arm has shrunk under that length may not stray at all,
since nothing is left to read it on, and one whose arm has gone to nothing,
which the sketch measures as no angle, is untrue — it is reported measuring
not a number rather than dropped. A value the drawing already measured
moves nothing, and a flaw of the areas found before anything has moved is
still the rule's own; after, it comes back as `Moved`.

**A mirror promises its symmetry**, in every mode, the free one included: each
point and its image held either side of the axis, each circle and its image
held to one radius. These are rules the sketch must hold like any other, and
they are kept and read again the same way, so a mirror pulled out of symmetry
by what comes after it is caught. A mirror moves nothing by itself, and
promises nothing else.

## What the rules cannot see

- **A merge and a split in the same drawing**: the count compares totals, so
  two areas given as one beside one given as two along no curve leave it whole,
  and pass when the tint and the matter stay right.
- **A fixed element** promises nothing. It holds its place while the drawing
  settles, but [`what_gives_way_first.md`](what_gives_way_first.md) ranks it last among what may give, and
  lets it go when nothing else can; a point grabbed by the hand follows the
  hand. Where it gives wrongly is #1040's and #1041's to say.
- **Green, read by the sketch alone.** A piece is made green by what takes
  freedom away as the sketch counts it, and held to the points it says
  settled and the circle sizes it says held: worked around its rank, not
  independent of it. A value the rank wrongly takes for one that adds nothing
  is left out and replaced, unseen; only *still green without one of its
  values* catches the other way, a value the rank counts that green does not
  need.
- **Magnets and the grid.** A drag goes where its places say, with no magnet
  and no grid pulling it, and holds nothing selected.
- **A rectangle as the application draws it.** The harness lays four bare
  traits, where the application's rectangle arrives dimensioned.
- **The solid** and undo: #448.
