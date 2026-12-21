# Test-first, in Rust, here

## The loop

A failing test, the least code that makes it pass, then the next one.

```
RIGHT:  test1 → impl1 → test2 → impl2 → test3 → impl3
WRONG:  test1, test2, test3 → impl1, impl2, impl3
```

Writing every test first and then all the code produces bad tests: in a batch,
one tests an **imagined** behaviour, and ends up checking the *shape* of
things — signatures, structures — rather than what the system does. A test
written just after the matching piece of code knows what actually matters.

A test written **after** all the code is worse still: it validates what exists
instead of what should exist.

**Never refactor while a test is red.** Green first.

**A test that would still pass if every function returned nothing**, or its
default, checks nothing: throw it out. The test calls the code the way its
user does and checks what that user would see.

**When two fixes fail the same way, attack the premise.** If they rest on one
idea, write that idea in one sentence and question it before trying a third
built on it. Two failures sharing a cause are a finding about the idea, not
about the fixes.

## Where to put the test

**Colocated**, at the bottom of the file, is the convention of the repository:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tangent_circle_keeps_touching_after_the_line_moves() {
        // ...
    }
}
```

**Integration**, in `crates/<crate>/tests/`, when the test crosses several
modules or hammers the system. An existing model:
`crates/part/tests/stress_tangent.rs`.

Test names are **complete English sentences** that say the behaviour, not the
function called. That is the established usage:

```
a_crash_is_written_down_with_its_hour_and_its_stack
cutting_a_pocket_takes_matter_away
turning_backwards_still_faces_outwards
```

If the name is not enough to understand the test, rename the test — do not add
a comment. A test is never commented.

## Looping fast

The whole workspace takes minutes. During the red/green loop, aim narrower:

```sh
cargo test -p larissa_sketch                      # one crate
cargo test -p larissa_sketch tangent              # the tests whose name holds "tangent"
cargo test -p larissa_part --test stress_tangent  # one integration file
```

The whole workspace is the CI's job; run it by hand before pushing when the
change reaches beyond one crate.

## `f64`, never with `==`

The core computes in floating point. Two different paths of computation give
two results a hair apart, and `0.1` is not representable in binary.

```rust
// NO
assert_eq!(circle.radius, 12.5);

// YES — with a tolerance chosen, and stated
const TOLERANCE: f64 = 1e-9;
assert!(
    (circle.radius - 12.5).abs() < TOLERANCE,
    "radius expected 12.5, got {}",
    circle.radius,
);
```

Choose the tolerance from what is being measured, do not copy it across: `1e-9`
for a direct geometric comparison, wider after an iterative solver or a run of
boolean operations. A tolerance widened to make a red test pass hides a bug —
that is the moment to stop.

## The places with no net

Part of the repository carries no test of its own — the solver above all, whose
history is four recent fixes deep. `docs/code-map.md` says which places, under
**What has no net**, and `crates/app/tests/architecture.rs` fails the day one of
them grows a `#[test]`.

Do not carry that list in your head. The last copy of it claimed the whole of
`crates/app/` was uncovered, and stayed in three skills saying so after the
tests had landed — which is the shape of mistake that sends you writing a
characterisation test for code that already has one.

Touching them goes in three moves:

1. **Characterise first.** Write a test that describes what the code does
   *today*, however shaky, and watch it pass. That is the net.
2. **Then a red test** for the wanted behaviour.
3. **Then the change.** If the characterisation test breaks, the change has a
   side effect — which is exactly what one wanted to learn.

On the solver, prefer **properties** to hard-coded values: after solving, a
tangency still holds, an equality constraint stays true, an entirely
constrained figure no longer moves. The exact numbers of an iterative solver
change at the slightest adjustment; the properties do not.
`crates/part/tests/stress_tangent.rs` gives the model: a pseudo-random
generator hammers a configuration and checks it never falls apart.

## What is tested, and how

| Target | Where | Dependencies |
| --- | --- | --- |
| Pure geometry (`plane`, `construct`, `regions`) | colocated | none |
| Solver, constraints | colocated + properties | none |
| The exact kernel, booleans | colocated, and `crates/solid/tests/` | none |
| `PartState::apply`, history | colocated | none |
| Persistence (`document`, `settings`, `recents`) | colocated | writes to disk — see below |
| Camera, cube, rendering geometry | colocated | pure arithmetic, no GPU |
| wgpu pipelines | not unit tested | visual check through the `offscreen` example |
| The presenter of a screen (`state.rs`) | colocated | none — that is the point |
| The drawing of a screen (`view.rs`), `ui/` primitives | colocated, where a value comes back | a window for the rest — see below |

**Driving the whole application, with no window:** `crates/app/tests/driver/`
builds `CaoApp` through `egui_kittest`, with no render state and no GPU. It
clicks a tool by the label the user reads, clicks at a coordinate inside the
canvas, and reads what the interface says back out of the accessibility tree.
`crates/app/tests/drawing.rs` draws a segment on a plane that way in a fifth of
a second. Two limits are worth knowing before writing against it: the tree
carries **buttons and fields, not prose**, so a sentence at the top of the
screen is not assertable; and a panel that is closed is not on screen, which
reads exactly like a behaviour that did not happen. An image of the frame wants
a GPU and a renderer of ours, and is #258; a capture taken some other way is
cropped, as [`open_a_task.md`](open_a_task.md) says. The code around a test is
read by part, as the code map says.

**On screens:** a screen splits into a presenter (`state.rs`) and a view
(`view.rs`). The presenter never takes `&mut egui::Ui` — the architecture test
refuses it — and that is precisely what makes it testable with no window and no
GPU. When adding a behaviour in `crates/app/`, the question is not "is this
testable", it is "what decides here, and why is it in the file that draws". See
`docs/code-layout.md`.

**On persistence:** those tests write into `std::env::temp_dir()` today and
clean up with `remove_dir_all`. It is slow, and two tests that pick the same
folder tread on each other. If a test is added there, give it a folder with a
unique name. The real answer — a port for the file system — is described in
[`architecture_ports.md`](architecture_ports.md), and is a separate piece of work.

## A bound holds a measured margin

**A time bound is set at three or four times the local measure at least.** The
CI (`ubuntu-24.04`) is about twice as slow as a developer's Mac: on #592
(2026-10-15), a budget test measured at 447 ms on a Mac took 945 ms in the CI,
test profile with `larissa_sketch` at optimisation level 2, and a bound of
900 ms (twice the measure) broke it. The bound must still fail on the code
before the change. When the gap between before and after is under about four
times, look for the subset where the change acts rather than widening the
bound: there, the drags where the solver crawled, 65 ms against 486.

**A bound that says "clearly more", "lighter" or "faster" holds a margin, not a
bare comparison.** On #656 (2026-11-03), a colour offered as "clearly lighter"
than the resting marks was at a contrast of 1.16:1, barely visible, and a bare
"brighter" test would have let it through. Compute the figure, and hold a
minimum (a contrast ratio, a factor of time) in the test.

## A heuristic rule: gather the cases first

A rule with no single right answer, such as the pivot of a dragged side on
#422, is not corrected case by case. On #422 (2026-09-26) the pivot changed
rule at every round of review (the half, the three quarters, stroke by stroke,
the half with a margin), and each version broke a shape the one before held
(hexagon, trapezoid, U, arched door, rounded rectangle, concave L). Five rounds
went by, and the rule held only once every case was written first.

At the **second return** to the same heuristic, stop. Gather the cases met in
all the reviews (shapes, orders of drawing) as tests, then design a rule that
holds them together. Say to the human that a heuristic is judged by hand, and
end the loop of reviews. On #530 (2026-10-10) it worked so: two probes against
`main`, thousands of variants compared line by line and not in totals, judged
several candidate rules side by side, and the simplest won — the far point
alone, kept only if it leaves nothing to repair. Aim at zero regression against
`main`, then count the gains. A rule that changes nothing where the old one
breaks nothing limits what it can break. How to compare, in
[`docs/agents/sketch/campaigns.md`](../sketch/campaigns.md).

## Before committing

Nothing runs at commit. A push runs `scripts/verify.sh` — `cargo fmt --all
--check` then `clippy -D warnings` — and the CI runs the tests. Commit the red
test and the code that turns it green as you go; what has to be green is the
branch the CI reads.
