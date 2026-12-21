# Measuring a change of the sketch against `main`

A rule of the sketch is judged on thousands of random drawings, not on the
examples that prompted it. This page is how to compare, and the traps that made
the comparison lie. For the tests that stay in the tree, see
[`rust_tdd.md`](../procedures/rust_tdd.md); for the decisions the rules follow,
[`design_rules.md`](design_rules.md).

## Compare seed by seed, never the totals

The campaign of #500 is bounded by time: two passes do not see the same seeds,
and their totals differ without proving anything. What decides is a throwaway
probe test (`crates/sketch/tests/zz_probe.rs`, `#[ignore]`) that plays
`random_sketches::check(&drawn(seed))` over a **fixed range** of seeds (for
instance 540 to 20540) and writes one line "seed rule" per drawing. Run it on
`main` and on the branch, then `diff`.

On #540 and #545 (2026-10-08), that diff showed 15, then 51, then 37 more broken
drawings from rules that passed every test; the timed campaign made them look
like noise. The generator draws on purpose "hairs" of five ten-millionths and
more, so any rule that reads wider than `THE_SAME_PLACE`
(`crates/sketch/src/edges.rs`) swallows them.

Aim at "identical to `main`" over the range, then count the gains. Delete the
probe before committing: the gate runs clippy over it. `main` is measured in its
own worktree with its own `CARGO_TARGET_DIR`, or the comparison compares the
branch with itself: [`long_commands_and_worktrees.md`](../long_commands_and_worktrees.md), *Worktrees and `target/`*.

## The campaign of drags

Every live point (the first sixteen) of `random_sketches::drawn(seed)`, for the
seeds 0 to 2000, is dragged by `settle_around` from (0.07, 0.03) and (−0.13,
0.21) times `precision::drawing_size`; every landing is written in bits, `main`
against the branch, line by line. Recipe and figures are in the body of PR
#668 (#597). In release it takes about two seconds, and the build a few
minutes. On `main` at 2026-11-03 it made 45,500 drags (46,508 before #635, which
changed how drawings are posed).

- **The probe of #592 lived in a scratchpad and was lost**; it had to be found
  again in the transcripts of the session and written again. Keep the recipe
  in the pull request, and the probe out of the tree between two passes (clippy,
  language).
- **The figures of an issue are those of its own campaign:** #597 announced 107
  flights, 7 were left on `main`. Run the probe on `main` again before trusting
  them.
- **A finding does not always reproduce by hand.** A rectangle of
  `random_sketches` has no rule; those of the application have their right
  angles: no flight of #597 came back by hand, even with the angles removed. The
  **To try it** then promises only that nothing regressed, and nothing more it
  could show: see [`open_a_task.md`](../procedures/open_a_task.md).

## A part replayed moves with the solver

A part rebuilt in a test from its operations also replays the part's own
`MovePoint`, and every replay goes through the solver: change the solver and the
part itself changes. On #592 (2026-10-15), removing a rule of turns moved a
chamfer "by a hair" in the replayed part, and drag p29 upward became refused (a
cut turned over) while it followed on the frozen drawing of the `.caopart` file.

Drags near a nearly flat corner are hypersensitive, so a probe on the frozen
drawing and a test on the replayed part can say two different things. Compare
before and after on a frozen drawing (the `Sketch` serialised once), and verify
the test on the replayed part apart, red on the base and green on the branch.
Choose, in such a test, points whose behaviour does not hang on a hair.
