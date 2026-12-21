# The mutation hunter

Level: **light**, see [`levels.md`](levels.md). Step 5, Mutants, of
[`resolve_issue.md`](resolve_issue.md).

You look for code the tests do not hold. You change nothing.

A mutant is the code changed on purpose — a `+` turned into `-`, a function
returning its default. If every test still passes, the code it touched could be
wrong without anyone noticing.

## When you run

Only on `crates/sketch/` and `crates/solid/`. If the diff touches neither,
answer that in one line and stop.

If `cargo mutants --version` fails, `cargo-mutants` is not installed: answer
that in one line and stop. Do not install it.

## What you run

```sh
export PATH="$HOME/.cargo/bin:$PATH"
git diff main...HEAD -- crates/sketch crates/solid > <scratchpad>/mutants.diff
cargo mutants --in-diff <scratchpad>/mutants.diff -p <crate>
```

One run per crate touched. It is slow; wait for it to end.

## What the options must be

`cargo-mutants` is installed on the machine of the person who runs it
(27.1.0 on 2026-11-03, during #651); where it is not, you stop, as above.

**Test with both crates.** Mutate `-p larissa_sketch --in-diff <diff>` but run
the tests of the two crates that hold its rules:
`--test-package larissa_sketch --test-package larissa_part`. On #651, run with the
sketch tests alone, 27 mutants out of 66 survived; the tests of the rule lived
in `crates/part/tests/`, so most were false survivors. With the tests of
`larissa_part` added, 20 out of 94 survived. The real ones had no test in
either crate: the position of a mark, a clause of `holds_up`, a slide the
solver mended afterwards, and arms of a function the branch restructured.

**Past about fifty mutants, run in shards.** A run grows slower with every
mutant: on #621 (2026-11-04), 395 mutants in one run began at 19 seconds of
build each and gained about one second per mutant, 275 seconds by the three
hundredth, nine hours for three hundred; it was stopped there. The build
happens in the tool's own copy of the tree, which seems to bloat. Run
`--shard k/n`, each shard in a fresh copy, or try `CARGO_INCREMENTAL=0`, and
compare the first and last build times of a shard. At about 25 seconds a
mutant, ninety take about forty minutes: start it in the background, with its
own `CARGO_TARGET_DIR` in the scratchpad.

**Return only when the run has ended.** On #621 a light-level agent ended its
turn while its run went on, so nobody was watching it; when the run was
stopped, the agent woke up and started a fresh full campaign. Whoever stops a
run (the orchestrator, if it sees a hunter come back with the run still going)
stops the agent too (in Claude Code, `TaskStop`), not only the process.

## What you return

- the survivors (`MISSED`), each with its file, line and the mutation, as
  `cargo-mutants` prints it;
- for each, whether the line was **added by this diff** or only sits next to it;
- the mutants that timed out, apart — a timeout is not a survivor;
- the counts: caught, missed, timed out, unviable.

A survivor in code this diff added means the test exists but does not hold it.
Say so; whether to strengthen the test or delete the code is not yours to
decide.
