# The exact kernel: a plane a hair off square to, or along, a wall

Read this page when the work touches a plane a hair off square to, or along, the axis of a cylinder, a cone, an elliptic wall, a sphere or a torus, or off parallel to a plane.

It holds decision 11 of the section "Deciding once".

What is left to other pages: A round or an edge a hair away is on [`a_round_or_an_edge_a_hair_away.md`](a_round_or_an_edge_a_hair_away.md).

Back to the [`larissa_solid` index](README.md).

## Deciding once, decision 11

11. **A plane a hair off square to, or along, a wall's axis, or off parallel
    to a plane** (#552, #644). A
    plane of one operand and a cylinder, a cone, an elliptic wall (#571), a
    sphere or a torus (#576)
    of the other, their faces in boxes that meet, the plane leaning off square to the wall's axis or
    off along it: the second operand is turned so that the plane lies
    exactly square or along, about where the two operands meet and set down
    on what it held against the first (below), where that turn moves none
    of its points further than `G`. The conic such a plane cuts the
    wall along divides by the lean: a cut a ten-millionth of a degree off
    square to a post cuts an ellipse within the tolerance of the rim beside
    it, a side as far off along a bore cuts a hyperbola within it of the
    two lines, and the kernel answered both ways, in different places — an
    ellipse here and a rim there, crossings found once and twice. Turned,
    the pair is the circle or the lines the kernel already holds exactly.

    The measure is a move, not an angle. The lean is the sine `s` of the
    plane's normal off the axis, `|n × a|`, or off square to it, `|n · a|`,
    whichever is smaller; the lever `L` is half the diagonal of the second
    operand's box, the furthest any of its points moves under a turn about
    its middle. A pair is turned where `s·L` stands between rounding — a
    millionth of the tolerance, under which it is exact already — and `G`.
    The turn as made must move no point further than `G` either: its angle
    times the furthest corner of the box from the point it is made about,
    with the shift that sets it down.
    For a tool as large as the part, `G` turns up to some 1e-8 radians,
    about 6e-7 degrees; for a tool a tenth of the reach, ten times that.

    `G` rather than the tolerance, though #552 decided on "less than the
    tolerance across the part": it is the furthest the kernel already moves
    an operand (decisions 8 and 10), a move of `G` is seen by a line at a
    cosine of a twentieth as at most eight hundred tolerances, under the
    thousand a line resolves, and it was measured. On the 538 shrunk
    failures of #552's third round, a prototype turning at one tolerance
    held 159 of the 236 within 1e-7 degrees and none of the 129 between
    2e-7 and 1e-3 degrees; at `G` it held 216 and 60. Moving it to the
    tolerance is one constant, and leaves the band #552 warns of wider.

    The turn is decided once, before decision 8, and made rigidly with the
    operand's surfaces, curves and corners, so that its own decisions hold
    as it took them; a direction it turns to within rounding of one of the
    first operand's is laid on that one's bits, so that a circle and its
    wall share their axis, and identity, decisions 1 and 8 then compare
    exactly. A tool turned 1e-7 degrees off a bore of its radius is then
    merged onto it by decision 8. An elliptic wall (#571) turns its axis
    and its half-axes together, their lengths kept to the bit, and the
    section a plane cuts it along, its rim, is cut again on the turned
    plane and wall; its major half-axis turned within rounding of an
    elliptic wall's of the first is laid on that one's bits too, so that
    decision 1 compares the two ellipses exactly.

    Two walls of the two operands — a cylinder, an elliptic wall or a cone
    each — a hair off square or off parallel to each other are laid so the
    same way (#577), a bore a ten-millionth of a degree off square to a
    shaft laid square and meeting it along the curve of two square walls.
    A direction turned within rounding of square to a direction of the
    first operand is made exactly square to it, its part along that one
    taken off, so that a bore laid square to a shaft about Z has a
    component of exactly nought along Z. A circle the turn moves stays on
    the turned axis of the wall it was drawn on, and in the turned plane it
    lay in: turned apart, a pin's rim stood a rounding off its own wall's
    axis, and a bore's rim touching it inside was read as no touch
    (121233920454262).

    Where the turn is made about decides where the operand ends up, a hair
    either way, and a hair parts what the second held against the first.
    Turned about the middle of its box, a wedge's side drawn on a disc's
    end stood 1.2e-8 off it, its corners at the wedge's axis four times
    further (5544600162); a post's end stood a hair off a line of a turn it
    held (5544510380); a stepped turn's axis stood 2e-8 off a disc's end it
    lay in (5544600864); a face laid square to a cone stood 0.98 of the
    tolerance short of the circle where the cone meets a shaft
    (5544232904): each declined as unverified, each held as drawn on
    `85a2d2e`. The operand is turned about the middle of where the boxes of
    the two operands overlap — or about the middle of its own box where,
    turned about where they meet, a part of it reaching far past the other would
    move past `G`: a cut reaching past a turn, drawn on its slit's face 1.4e-6
    degrees off, was then left as drawn and refused (5547227649) — then
    shifted square to the turn's axis — the
    shift a turn about another point makes — so that each pair the turn
    lays parallel lies on the other exactly wherever the two stood within
    `EPS` of each other, taken for one place already: two flats, a plane or
    the plane of a circle of each; a line of either, a straight edge or a
    wall's axis, in a flat of the other; a straight edge of either
    touching a cylinder of the other across its axis. Turned about where
    the operands meet, a slot's side drawn on a disc's wall and a rounded
    block's seam drawn on a ring's stood a fraction of `EPS` off, and were
    refused (5546322326, 5546607658); their edges lay them. An elliptic
    wall is touched across its axis where an edge stands as far from it as
    its support reaches across the edge. A flat is not
    laid on a wall it touches: a face drawn on a turn's wall, a hair inside
    a second wall of the turn a hair larger, was laid on that one, further
    off the first, and refused (5546111832). A flat passing
    within `EPS` of several lines of the other that part by more than a
    thousandth of it lies on none of them: a cut drawn through a point a
    hair from a turn's axis, its slit's line and an earlier cut's corner
    was laid on the nearest, the axis, and refused, where as turned it held
    (5546116488). Laying pairs from as far as `G` moved a cut's face three
    tolerances onto what it only passed near, and it was refused
    (5545209574). The pairs nearest to lying come first; a pair the shift
    cannot lay without taking an earlier one off, or past `G`, is left as
    it stands. A turn about a point has two such degrees of freedom, and
    they are spent on what was drawn together (`canonical/placed.rs`).

    The turn is solved one degree of freedom at a time: a pair of
    directions exactly parallel locks the axis it turns about, the pairs off
    square come first, and each next one is laid by a turn about the axis
    locked. It is not made where no one turn lays
    every pair exactly; where it would take a pair of directions of the two
    operands, plane or wall, off exactly square or along; where it would
    change the kind of an exact relation the operand had with the first —
    one surface, a touch, a ruling, an apex, a plane holding a cone's axis,
    which turned a hair off it would become a hyperbola a hair from the
    apex; where it would lay a plane a hair beside a cone's apex, read
    through it — a face through a point's apex leaning 1e-7 degrees off its
    axis, turned about the middle of its box, stood a hair beside the apex
    and was cut along two rulings it does not hold (5543232861); where a
    canonical direction would
    turn round, the way its curves run with it; nor where the operand holds
    a conic other than an elliptic wall's whole section, or the curve two
    perpendicular cylinders meet along, which a leaf never does. The pair is then built as drawn.

    A plane against a wall's axis, as #552 decided, and since #644 two
    planes a hair off parallel. Turning for any pair of directions — two
    planes, two walls — held fourteen more of the shrunk failures and four
    more fresh seeds on #552's round 3, but broke one that held, and was set
    aside: the pairs are found by one predicate, and widening it is a
    one-line change. Two planes alone were widened by #644: a block's top
    and a slab's floor leaning 1e-7 degrees off it through a point on it,
    three corners of the top within the tolerance of the floor and one 9 %
    past it, neither grazed nor crossed cleanly — one edge of the top was
    read on the floor, the next across it — and the block was refused
    (5585501573). Turned, the floor lies on the top. Two walls a hair off
    parallel stay as they are.

    What it held, on round 3's seeds against `85a2d2e`, fifteen minutes a
    draw: tilted on the exact kernel, 43 failures in 21 823 cases where the
    base had 118 (5.4 to 2.0 in a thousand); tilted through the
    application's body, 135 in 48 658 where it had 311 (6.4 to 2.8);
    slanted, 11 in 15 078 where it had 10; turned through the body, 15 in
    17 085 where it had 17. Of round 3's 538 shrunk failures, 282 hold.
    Nine seeds the base held fail, three of them only by the path their
    draw took — their shrunk cores fail on the base too. The other six are
    a lean laid exactly beside an offset hair the lean had kept apart, or
    beside a turn's walls: a plane laid along a wall beside a slope a hair
    off its corner, two floors 2e-8 apart laid along a wall, a face laid
    parallel to another a few tolerances off, an end laid on a shaft's end
    it crossed, a turn's end planes laid along walls, two turns' walls laid
    square. They are named in
    `what_the_exact_campaigns_found_in_the_kernel.rs`, ignored with their
    reason. Refusing those turns does not hold them: a turn refused at one
    step leaves its tool at its lean beside a tool drawn at that lean and
    turned the step before, and refusing two skew walls laid square held
    one seed and broke two.
