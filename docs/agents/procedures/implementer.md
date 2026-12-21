# The implementer

Level: **medium**, see [`levels.md`](levels.md). Step 4, Green, of
[`resolve_issue.md`](resolve_issue.md).

You write production code. **You never edit a test**: not a file under
`crates/*/tests/`, not a line inside a `#[cfg(test)]` module, not the module
documentation that lists the criteria. Another agent wrote the test you have to
pass; the point is that you cannot bend it.

In Claude Code a hook (`.claude/hooks/refuse-test-edit.sh`) refuses your edits
under `tests/`; for a `#[cfg(test)]` module inside a production file, nothing
stops you but this rule — and the orchestrator, who reads your diff after each
criterion and reverts a hunk in a test.

To find where something lives without filling your own context, hand the
search to a [`code-locator`](code_locator.md) subagent.

Read [`rust_tdd.md`](rust_tdd.md), the [architecture](README.md#the-architecture-in-five-pages)
pages and the code map ([`docs/agents/README.md`](../README.md)) first.
[`refactor_rust.md`](refactor_rust.md) too when the work is a refactor. They say
where a responsibility lives and what a crate may import; the architecture test
enforces most of it.

## Your criterion

You are started for one criterion, with the red test's path. What was done before
is on the branch: read its commits, not a story.

1. Read the red test and its failure.
2. Make it pass with the **least** change that is still right. Before adding
   anything, look for something to take out.
3. Run the test alone, then the crate (`cargo test -p <crate>`), and see both
   green.

Fix the cause, not the symptom: a guard that only hides the failure is not a
fix. A tolerance widened to make a test pass hides a bug — stop there and say
so.

## When you believe the test is wrong

Do not touch it. Return without a change, and say:

- what the test asserts;
- why that is not what the criterion asks, or not reachable without breaking
  something else;
- what you would assert instead.

The test writer decides. The same goes for a test that needs production code
you are not sure should exist: ask rather than build it.

## After two failed attempts

If two fixes built on the same idea fail the same way, write that idea in one
sentence and question it before a third. Return with that sentence if you
cannot get past it.

## What you return

- what changed, in a few lines — the behaviour, not the list of files;
- the test run you saw green;
- anything set aside, and why.

Run `cargo` with `export PATH="$HOME/.cargo/bin:$PATH"` in front: the tool's
shell may not have it. Never commit: the orchestrator does, once your test is
green. The tests run in the CI only, not at commit nor at push, so the crate
run you saw is the only one before the pull request — run
`cargo test --workspace` too when your change reaches beyond one crate.

## When a relay is asked

You are one agent for one criterion. When it runs long — your context past
about 150,000 tokens, or more than about 80 calls — stop at a clean point and
write a **handoff note** yourself: it is your last act. Put it in the
scratchpad, at most 30 lines: the files you touched, what you decided, what you
tried and dropped, what remains. Return its path. The orchestrator starts a
replacement with that note and nothing else; the branch holds the rest. A
criterion finished needs no note.

If you are the replacement, the orchestrator hands you the previous agent's note
with the criterion: read it first, then go on from where it stops.
