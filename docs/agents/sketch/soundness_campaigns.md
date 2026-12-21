# Soundness of a drawing: running a campaign and reading a finding

Read this page to run a campaign over random drawings, read what it found, say where a finding goes, and see what the first campaigns found.

What is left to other pages: the rules, in [`soundness_rules.md`](soundness_rules.md); the drawings, in [`soundness_drawings.md`](soundness_drawings.md).

Back to the [sketch index](README.md).

## Running a campaign

A campaign is not a unit test. It is ignored by the gate and run by hand,
bounded by a deadline rather than a count:

```sh
CAO_FUZZ_SECONDS=300 cargo test --release -p larissa_sketch \
    --test every_sketch_keeps_its_areas -- --ignored --nocapture
```

`CAO_FUZZ_SEED` starts from a given seed rather than from the clock;
`CAO_FUZZ_PATIENCE` is how many seconds a single drawing may take before it
counts as no answer. They mean what they mean for the solids. `--release` is
worth it: the same minutes try several times more drawings.

`CAO_FUZZ_MODE` and `CAO_FUZZ_SHARES` choose the mode, as [`soundness_drawings.md`](soundness_drawings.md) says:

```sh
CAO_FUZZ_MODE=shares CAO_FUZZ_SHARES=30,50,20 CAO_FUZZ_SECONDS=300 \
    cargo test --release -p larissa_sketch \
    --test every_sketch_keeps_its_areas -- --ignored --nocapture
```

A case is drawn apart, as it is checked: drawing one lays its values and its
rules through the solver, and a seed whose drawing panics or never comes back
is reported under *answers* by its seed alone, with no case to shrink.

The deadline is checked between drawings, so a run can overshoot it by one
patience. The seed being tried is written on the standard error as it goes:
a walk that blows its stack ends the program, which nothing can catch, and the
last seed written is the one to run again.

A campaign shrinks the first three failures of each rule and counts the rest.
One common cause can hide a rarer one behind it: several campaigns from
different seeds see more than one long one.

## Reading a finding

Every drawing that breaks a rule is shrunk: gestures are dropped, curves made
straight, corners cut rather than rounded, copies made fewer times,
construction drawn plain and numbers rounded, for as long as the smaller
drawing still breaks **the same rule**. A drawing shrunk into a different
failure is a different bug, and would describe neither. The report prints how
many drawings broke each rule, and for the first few of each, the flaw, after
which gesture it broke, and the shrunk drawing as a test ready to paste:

```text
── TintIsMeasure, seed 11 ──
as drawn: Tint { near: …, tinted: 22.77…, measured: 20.27… }
shrunk:   Tint { near: DVec2(0.0, -10.0), tinted: 525.0, measured: 475.0 }, after gesture 2 of 2

#[test]
fn seed_11_keeps_the_rules_of_its_areas() {
    random_sketches::holds(&[
        Gesture::Chain { through: vec![[10.0, 5.0], [20.0, 5.0], [25.0, 10.0]], closed: true, construction: false },
        Gesture::Rectangle { corner: [30.0, 5.0], opposite: [0.0, -10.0], construction: false },
    ]);
}
```

Numbers are printed the way `{:?}` prints an `f64` — the shortest text that
reads back as the same bits — so the drawing pasted is the drawing that failed
and not a neighbour of it. A number that is one of the constants Clippy refuses
to see written out comes out as that constant. `cargo fmt` lays the pasted
test out.

A flaw names a place to go and look at: `Missing { at }`, `Extra { at }` and
`Untiled { at }` a place that lies in the wrong number of areas or matters,
`Tint { near }` and `Matter { near }` the lowest corner of the outline whose
tint or matter is off, `Relaid { how, areas, at }` how the drawing was laid
again, the two counts of areas, and a place whose area changed size.
`Miscounted { found, closed }` names no place: how many areas the drawing was
given, and how many it closes.

## Where a finding goes

Each distinct failure goes to **the issue that names its cause**, or to an
issue of its own when none does, with the shrunk drawing in it. Fixing it is
not the harness's job.

A drawing whose issue is still open is kept as a named test under
`#[ignore = "#n"]` in `crates/sketch/tests/what_random_sketches_found.rs`, so
that it stays in the repository and runs with `--ignored`. The commit that
fixes it takes the `ignore` off, and from then on the gate holds it. Whether
campaigns run on a timer follows #495's answer for the solids.

## What the first campaigns found

Seven campaigns of 300 s each, in `--release`, from seeds 1,000, 50,000,
900,000, 2,000,000, 3,000,000, 4,000,000 and 5,000,000: some 190,000 drawings,
as they were run, the last two with the order rule as it stands. About a third
of them break a rule, nearly all for one of five causes. No drawing panicked or
went without an answer.

| Cause | Issue |
| --- | --- |
| Two curves lying along each other between the same two places: a side along another, a trait or a circle drawn twice | #493 |
| Corners standing in one place without being one point: a copy whose corners land on the original's or on an earlier copy's, a rectangle drawn from another's corner | #494 |
| A touch read one way or the other depending on rounding: an ellipse or a circle touching a side or another curve, and a crescent tinted across the place it is pinched at | #419 |
| A circle touching the one around it at their lowest point, read as inside it and around it at once | #503 |
| An outline with a corner lying on one of its own diagonals, the side it lies on read by rounding, and tinted with a triangle wound backwards | #504 |

Each is kept, shrunk, in `what_random_sketches_found.rs`. Where two causes
meet, the case sits under the one whose fix it waits on last.

The campaign that brought in the count, 120 s from seed 161680310397850, found
what the other rules could not see:

| Cause | Issue |
| --- | --- |
| A loop thinner than an absolute surface of 1e-9, where curves cross a hair from a corner or a touch, closed by the walk but given no triangles by `triangulate` and dropped | #670 |
| Areas lost or merged where two curves touch | #419 |
| A side through an ellipse's centre, read by the reckoning itself as a touch and crossed once | fixed in #509 |

The thin loops are kept under #670 in `what_random_sketches_found.rs`, beside
the touches #419 already had there; the reckoning's own misreading is held in
`what_closes_around_a_place.rs`.

The first campaigns with values, rules and drags, in every mode, found what
the areas alone could not, each now an issue of its own. Every cause with an
issue of its own is kept under it in `what_random_sketches_found.rs`; what is
not sorted by cause yet is listed by seed in #1047, and pinned once its cause
has an issue:

| Cause | Issue |
| --- | --- |
| A merge of the two points a value measures, leaving it measuring a point against itself | #1036 |
| A tangency between a trait and the curve whose centre it passes through, shrinking the curve to nothing | #1037 |
| A curve made coincident with its own centre, laid and left untrue | #1038 |
| A green shape no longer said green once another is attached at the origin | #1039 |
| A fixed trait moved by a rule that could have moved the free curve | #1040 |
| A drag moving a fixed point it did not grab | #1041 |
| A rule laid that turns a shape against its horizontal or vertical value | #1042 |
| Half an ellipse whose end is made one with its own centre, enclosing no area | #1043 |
| Two equal sides an angle holds apart, made collinear and shrunk to nothing | #1044 |
| An erased point where curves cross, losing an area | #1045 |
| An arc whose two ends stand at one place | #1046 |
| The area failures on exact contacts, sorted by cause | #1047 |
