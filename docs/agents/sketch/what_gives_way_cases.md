# What gives way first: the cases, against the code

Read this page when a case of the order in which rules give way is in doubt: each case, set against the code that decides it.

What is left to other pages: the order itself, in [`what_gives_way_first.md`](what_gives_way_first.md).

Back to the [sketch index](README.md).

## The cases, against the code

Each line is a gesture on a drawing, what the order says gives way, and what
the code did when the order was written. A line that differs is an issue of its
own. A case nobody had thought of is a line added here — and a rank added in
[`what_gives_way_first.md`](what_gives_way_first.md), when none decides it.

| Gesture | Drawing | What gives | The code |
| --- | --- | --- | --- |
| Drag a corner | A rectangle, nothing typed | The two sides meeting there stretch; the opposite corner stays | Same (#422) |
| Drag a corner | A rectangle, every size typed | It turns about what holds it | Same (#422) |
| Drag a point | Tied to a fixed point by a trait of typed length | The point stops at that length and turns round the fixed one | Same |
| Drag a point | An end of a trait of typed length made parallel to a rectangle | The trait travels whole, still parallel and still its length | Same (#473); nothing moved |
| Drag a corner | A rectangle away from the origin, both sizes typed, one side made horizontal | It travels whole | Same (#473); nothing moved, by a test that said so |
| Drag a point | An end of a trait whose length is typed and whose direction a rule holds, its other end fixed | Nothing moves: the point stops short | Same (#1041); the trait travelled whole, its fixed end with it |
| Drag a centre | An arc or an ellipse, nothing pinned | The curve travels whole with its centre | Same |
| Drag a centre | An arc, one end fixed; an ellipse, one end of an axis fixed | The centre follows the hand; the curve gives way around the fixed end. A centre that also ends a trait slides along that trait's line, as rank 6 says; brought onto the fixed end, it stops short rather than shrinking the curve to nothing or turning it inside out (#1065) | Same (#1057); the curve travelled whole, its fixed end with it |
| Drag a centre | Two arcs about one centre, one of them with an end fixed | The free arc travels whole with the centre; the other gives way around its fixed end | Same (#1057) |
| Drag a settled point | — | Nothing: it does not answer the hand | Same |
| Drag a fixed point | A trait, one end fixed | The fixed end follows the hand, and is fixed there | Follows, read off `settle_around`; not yet tried in the application |
| Pull a side, slide a curve | — | As "Pulling a side" and "Sliding a curve" say, in [`previews_and_drags.md`](previews_and_drags.md) | Same (#443) |
| Drag a side already selected | — | Not the order's to say: which gesture the press means is #442 | — |
| Move a selection | A side of a rectangle whose sizes are typed, moved where they forbid | Nothing: the hand stops short | Same (#472); the right angles were left untrue, and every later drag refused |
| Move what holds a point | A point held on a trait, a circle or an arc | It keeps its place along what holds it | Same (#446) |
| Lay a rule | A point held on half an ellipse drawn by its ends, a rule elsewhere moving the curve | The point keeps its place on the half drawn | Same (#531); it slid round to the half not drawn, and seemed to come off the curve until touched again |
| Type a value | A rectangle, its two bottom corners fixed, its width changed | One fixed corner, chosen as rank 4 says | Same (#453): the corner nearest the origin stays |
| Type a value | A rectangle, three corners fixed, its width changed | The one fixed corner that can answer alone, its free neighbour following | Same (#453) |
| Lay a rule | A fixed trait laid along a sketch axis | The trait comes onto the axis and stays fixed there | Same (#453); the rule was kept and left untrue |
| Lay a rule | Two traits of typed lengths made equal | Nothing: the rule is refused, as a value is | Same (#467); the rule was kept and left untrue |
| Type a value | A slot, its width set from an end of one side to the other side | The side nearest the origin stays; the other goes square to it, the two still parallel | Same (#1434); most widths were refused, and one taken left the sides off parallel |
| Type a value | A trait alone, both ends free | The end nearest the origin stays, the other moves | Same (#455); both ends moved by half |
| Type a value | Four traits made square, only the width typed | The side nearest the origin stays, and the height with it | Same (#455); both sides moved, and the height changed |
| Type a value | Four traits from a corner held on V, nothing square, the left side typed, then the right one | The far corner of the right side alone: the held corner, the left side and the bottom stay | Same (#530); the left side grew with the right one and was brought back by sliding the corner along V, the bottom leaning and growing — and before #547, by turning the corner off V while the value answered exact |
| Type a value | An angle between two free traits | The second trait clicked turns, the first stays | Same (#451) |
| Type a value | A free rectangle leaning, an angle against an axis, its sizes typed or not | It turns whole about its corner nearest the origin | Same (#532); it slid, or it grew, past two thousand units at 90° |
| Type a value | A rectangle held by its origin corner and a fixed corner, an angle against an axis, no size typed | It reshapes between the two while it can, square and no larger; past that the fixed corner gives and it turns whole | Same (#532) |
| Type a value | A rectangle and a trait from one of its corners, the angle between them | The trait stays; the rectangle turns whole about the corner | Same (#532); the trait clicked first moved, and the rectangle grew |
| Type a value | A rectangle and a trait apart, the angle between them | The trait stays; the rectangle turns whole about its corner nearest the origin | Same (#532); the rectangle slid, or grew |
| Lay a rule | « Parallèle » or « Perpendiculaire » from a trait to a rectangle | The rectangle turns whole; the trait stays | Same (#532); the rectangle grew, past sixteen hundred units for a square, or the trait clicked first moved |
| Type a value | A side rising from a base held level by « Horizontale », an angle against an axis | The side turns about its foot; the base stays | Same (#532) |
| Lay a rule | A small rectangle standing on a side of a plate drawn from the origin, made parallel to a trait | It turns about its foot on the plate; the plate stays | Same (#532) |
| Type a value | A shape squared by its rules, held by a single fixed point or corner of the part | Nothing turns | Same for a fixed point (#456); a corner of the part waits on #359 |
| Lay a rule | Two free traits made square | The second clicked turns onto the first | Same (#451) |
| Lay a rule | Two traits made equal | The second takes the first's length | Same |
| Lay a rule | A free trait and a free circle made tangent | Whichever was clicked second comes to touch the first | Same (#451) |
| Lay a rule | The same, the circle beside the end of the trait rather than over it | The second clicked also slides along the trait, just far enough for the circle to stand over it | Same (#451); both moved, the circle resizing, whichever came first |
| Lay a rule | The same, the trait fixed or ending on the origin, either clicked first | The trait stays; the curve slides along it and comes to touch it | Same (#1040); clicked curve first, the trait slid along to the curve, or shrank and the rule was refused |
| Lay a rule | The same, the curve fixed and the trait free, either clicked first | The curve stays; the trait slides along it and comes | Same (#1040); clicked trait first, the curve slid along to the trait |
| Lay a rule | « Coïncidence », a circle's centre and a fixed trait, the circle touching a free rectangle, either clicked first | The trait stays; the circle comes onto its line, carrying the rectangle it touches | Same (#1040); the fixed trait turned about its end and stretched |
| Lay a rule | A rectangle drawn from the origin along its axes, made parallel to a free trait | The trait turns; the rectangle keeps lying along the axes, and stays settled | Same (#471); the rectangle turned to the trait when clicked second, and was free again |
| Lay a rule | Two free traits made square, the second fixed | The first gives: the order decides before the clicks | Same (#451) |
| Type a value | A length on the second of two traits made equal | Both take it | Same since #451; it was refused, Equal only ever moving the second |
| Drag a point | An end of the second of two traits made equal | It follows the hand, and the first trait stretches with it | Same since #451; the end stopped short, Equal only ever moving the second |
| Cut a corner | A chamfer or a fillet on a corner carrying an angle | Nothing: the two sides stay whole and the cut is drawn from the corner, so the angle still turns the trait it was typed from | Same (#451); since #617 the cut moves nothing |
| Lay a rule | A free point on a trait | The point comes onto the trait, whichever was clicked first | Same |
| Lay a rule | « Coïncidence », a trait clicked first, then a point placed on an arc the trait does not reach | The arc reshapes to bring the point onto the trait; the trait stays | Same (#548); the rule was refused |
| Lay a rule | The same, the point clicked first | The trait comes to the point; the arc stays | Same (#548); the rule was refused |
| Lay a rule | « Coïncidence », a trait clicked first, then the centre of an arc | The arc travels whole with its centre onto the trait | Same (#548); the arc opened by 118° and the trait moved |
| Lay a rule | « Coïncidence », a trait clicked first, then an end of an arc | The end comes onto the trait and the arc reshapes; the trait stays | Same (#548); the trait moved too |
| Lay a rule | « Coïncidence », the end of a trait clicked first, then a fixed trait | The fixed trait cannot come: the point comes onto it instead | Same (#548) |
| Lay a rule | « Coïncidence », the end of a free trait and another free trait, either clicked first | The first stays; only the second moves, with what it belongs to | Same (#548); both traits travelled several squares and turned |
| Lay a rule | « Coïncidence », a free point and an arc, a circle or an ellipse, either clicked first | The point comes onto what is drawn of the curve; the curve stays | Same (#554); the rule was refused |
| Lay a rule | « Coïncidence », the end of a trait clicked first, then an arc it does not reach | The arc comes whole, its radius kept, until its circle passes through the point, and lengthens a little past it when the point falls beyond its ends; the trait stays | Same (#554); the rule was refused |
| Lay a rule | The same with a circle | The circle comes whole, its radius kept | Same (#554); the rule was refused |
| Lay a rule | The same with half an ellipse a cut left | It comes whole, its axes kept, and lengthens a little past the point | Same (#554); the rule was refused |
| Lay a rule | The same with half an ellipse drawn by its ends | It comes whole until what is drawn reaches the point, a little inside its end; it does not lengthen | Same (#554); the rule was refused |
| Lay a rule | The same with the fillet of two free traits | Nothing: the constraint tool cannot point at a fillet's curve. A point is laid on it with the Point tool, and « Coïncidence » hangs one on its centre or an end — #620 | Not built |
| Lay a rule | « Coïncidence », an arc or half an ellipse clicked first, then the end of a trait | The point comes onto what is drawn, at the nearest place — a little short of an end when the nearest place on the whole curve is past it; the curve stays | Same (#554); the rule was refused |
| Lay a rule | « Coïncidence », the end of a trait clicked first, then a fixed curve | The curve cannot come: the point comes onto it | Same (#554); the rule was refused |
| Lay a rule | A point at the middle of a trait | The point comes to the middle; the trait stays | Same (#479); the trait moved a third of the way to the point |
| Lay a rule | « Coïncidence », a free corner clicked first, then a point held on an arc | The corner stays and keeps the point's rule; the arc moves to pass through it | Same (#539); the point went, its rule stayed on it, and the corner never came onto the curve |
| Lay a rule | « Concentrique », a free circle clicked first, then a circle sharing its centre with an arc | The circle and the arc travel together onto the first circle's centre, each keeping its size, opening and way round | Same (#539); the arc stayed round a centre that no longer existed |
| Change the part | A sketch on a face, a point on a corner | It follows the corner, and lets go only when values from the origin cannot hold | Not built: #359, #372 |
| Move a mirror's original | Its mirrored copy | The copy | Not built: the copy is not tied to its original yet (#320); settled when the mirror tool is taken up again |
