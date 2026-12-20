# Resolving an issue, one step per subagent

This page is the procedure for any tool. The roles it names are pages of this
folder, listed in [`README.md`](README.md); the three levels of the table are
mapped to models in [`levels.md`](levels.md); a tool with no subagents follows
it as [`without_subagents.md`](without_subagents.md) says.

You are the **orchestrator**. You do not write the test, nor the code, nor the
pull request body. You hand each step to the subagent that owns it, read back
its summary, and decide what comes next. Your context stays small: a summary
per step, never a page of cargo output.

The point of the split is that **the hand that writes the code never wrote the
test it has to pass**, and that the diff and the issue are read at the end by
eyes that did neither.

## The steps

| Step | Subagent | Level | Writes |
| --- | --- | --- | --- |
| 1. Open | [`task-opener`](task_opener.md) | medium | git and `gh` |
| 2. Locate | [`code-locator`](code_locator.md) | light | nothing |
| 3. Red | [`test-writer`](test_writer.md) | medium | tests only |
| 4. Green | [`implementer`](implementer.md) | medium | production code only |
| 5. Mutants | [`mutation-hunter`](mutation_hunter.md) | light | nothing |
| 6. Review | [`review-architecture-rust`](review_architecture_rust.md) | medium | nothing |
| 7. Criteria | [`criteria-checker`](criteria_checker.md) | medium | nothing |
| 8. Pull request | [`pr-writer`](pr_writer.md) | medium | `gh` |
| 9. CI | [`gate-runner`](gate_runner.md) | light | nothing |

Nothing runs at commit; a push runs format and clippy; the tests run in the CI.
So the gate step comes **after** the push: it reads the CI's verdict on the
pull request.

The table above is the default level of each role, and [`levels.md`](levels.md)
says which model each tool gives a level; in Claude Code the model is in each
agent's frontmatter. The three agents that read and write the most,
`test-writer`, `implementer` and `review-architecture-rust`, run at the medium
level.

**An override is the orchestrator's call.** It may raise one of those steps to
the strong level — in Claude Code, the `model` it passes when it spawns the
agent — when it judges the step hard, or lower a step that is plainly lighter
than usual. It is a decision taken before the step, not an escalation after a
failure: the rule of three rounds on the same failure, below, stays as it is.
Each override is named in the pull request body, with the step, the level and
why, and `pr-writer` is given the list.

### 1. Open

`task-opener` gets the issue number. It fetches, checks that no branch already
does the work, moves the label and branches from the issue. It returns the
branch, the **Done when** word for word, and anything that made it stop.

**If it stops, you stop.** An existing branch doing the work, an issue with no
**Done when**, a criterion two people would read two ways: those go to the
human, not to the next step.

### 2. Locate

`code-locator` gets the criteria and returns where each one is decided today:
files, functions, the tests already around them. Skip it when the issue names
the file itself.

### 3 and 4. Red, then green — one criterion at a time

[`rust_tdd.md`](rust_tdd.md) asks for `test1 → impl1 → test2 → impl2`, never all
the tests first. The split keeps that rhythm: for each criterion, `test-writer`
writes one test and watches it fail, then `implementer` makes it pass.

Each criterion gets a **new** `test-writer`, then a **new** `implementer`:
never one agent kept for the whole issue and continued with a message
(`SendMessage`, in Claude Code) from one criterion to the next, since its
context only grows and every call re-reads all of it. What the last agent knew
is on the branch — the commits, the staged red test and the criteria
transcribed in the test module — not in a context. The brief for each is short:
the criterion, the files, the red test's path, the branch.

The first `test-writer`, before any test, transcribes every criterion into the
module documentation of the test file that will answer it, as
[`open_a_task.md`](open_a_task.md) asks — the names it gives there are the tests
it then writes. Those that follow read that transcription rather than redo it.

**A relay inside one criterion.** When a single criterion runs long — a context
past about 150,000 tokens, or more than about 80 calls — the agent stops at a
clean point and writes a **handoff note** itself, in the scratchpad, at most 30
lines: the files touched, what it decided, what it tried and dropped, what
remains. The orchestrator starts a replacement of the same role with that note
and the criterion, and nothing else. An agent that finishes its criterion
writes no note: the branch is the handover.

Between the two, **stage the red test** — `git add -A`. What `implementer` then
changes is exactly the unstaged diff, and you check it before going on:

```sh
git diff --stat              # the implementer's work only
git diff -- '*/tests/*'      # must be empty
```

A hunk in `tests/` or inside a `#[cfg(test)]` module, from `implementer`, is
reverted — `git checkout -- <file>` on that hunk's file if it touched nothing
else, by hand otherwise — and the criterion is given to a new `implementer`. When `implementer` says a
test is wrong, it gives the reason; start a new `test-writer` with that reason
and the criterion, and let it decide. Never settle it yourself by editing the test.

Once green, commit the test and the code together — nothing runs at commit, so
a commit costs nothing — and go to the next criterion. A red test is not
committed alone: every commit the CI may read stays green.

**A refactor** has no red step: `test-writer` pins what the code does today, as
 [`refactor_rust.md`](refactor_rust.md) says, and `implementer` moves the code
 under that pin. Since the tests are not in the push gate, `implementer` runs
 `cargo test --workspace` itself after a move: a refactor does not wait for the
 CI to find out.

### 5. Mutants — domains only

Only when the diff touches `crates/sketch/` or `crates/solid/`, where a weak
test costs most. `mutation-hunter` runs `cargo mutants` on the diff alone and
returns the surviving mutants. A survivor in code this issue added goes back to
`test-writer`: the test exists but does not hold. If `cargo-mutants` is not
installed, the step is skipped and the pull request says so. It never blocks
on its own and is never part of the gate.

### 6 and 7. Review, then criteria

Both read; neither writes. Run them in parallel.

Write the diff to a file first and hand them its **path** — a subagent handed
"read the diff" on its own can burn its budget fighting a wrapper that
truncates `git` output. On a machine where `rtk` rewrites commands:

```sh
rtk proxy git diff main...HEAD > <scratchpad>/branch.diff
```

`review-architecture-rust` returns findings ranked by severity.
`criteria-checker` reads the issue, the transcription and the diff, criterion by
criterion, and returns one verdict per criterion. A finding that lands, or a
criterion not answered, goes back to the step that owns it — `test-writer` for
a test that asserts something adjacent, `implementer` for the rest.

### 8. The pull request

The last fixes committed, in the voice [`open_a_task.md`](open_a_task.md) asks
for, `pr-writer` gets the branch, the issue number, the size you named, the
`criteria-checker` verdicts, what `mutation-hunter` said or that it was skipped,
the steps skipped and why, what was set aside, and each override with its step,
its level and its reason. It pushes — the hook runs format and clippy, and a red one comes back to
`implementer` — opens the pull request, and stops: merging is not a step of
this procedure, and the rule on it is in `AGENTS.md`, *Delivering*.

### 9. CI

`gate-runner` gets the pull request's number, waits for its checks to end, and
returns green, or each failed job in a few lines: the job, the file and line,
the test, the message. Red goes back to `implementer` — or to `test-writer` for
a test of its own that is wrong — then commit, push, and `gate-runner` again.

## The loop, and when it stops

CI red, a review finding, a criterion unanswered: back to the step that owns
it, then forward again from there. **After three rounds on the same failure,
stop** and hand it to the human with what was tried.

Before a third attempt, **attack the premise**: when two fixes that share one
premise fail the same way, write that premise in one sentence and question it,
rather than trying a third fix built on it.

## The size of the change

Nine cold starts and nine handoffs are out of proportion with a one-criterion
fix. **Name the size before step 1**, from the issue and what `code-locator` or
the issue itself says of the files, and carry it to the pull request body. The
size moves which steps run, never what each step owes: the agents stay, only
when each is called changes.

The test that sorts a change, in this order:

- **Large** — the issue touches **several crates**, or the **kernel**
  (`crates/solid/`) or the **solver** (`crates/sketch/src/solver*`).
- **Small** — **one criterion**, **one crate**, **a handful of files** (five or
  fewer, tests included), and not Large.
- **Usual** — everything else.

In doubt between two sizes, take the larger.

| Size | What runs |
| --- | --- |
| Small | red, then green, each by its own agent; review; criteria; pull request; CI |
| Usual | the whole pipeline, with a fresh `test-writer` and `implementer` per criterion |
| Large | the whole pipeline, with mutants wherever the diff reaches a domain crate |

Locate and Mutants follow their own rule under **What may be skipped**, at every
size: a Small change in `crates/sketch/` outside the solver still gets its
mutants.

**On the Small path, red and green are two commits by two successive agents**,
never one agent doing both: the point of the split is that the code's author
did not write the test. `test-writer` writes the red test and watches it fail;
the orchestrator commits it alone; `implementer`, a new agent, makes it pass
and its work is the second commit. Nothing is pushed between the two, so the CI
never reads the red tip. The orchestrator checks the second commit as it checks
the unstaged diff above:

```sh
git diff --stat HEAD~1 HEAD
git diff HEAD~1 HEAD -- '*/tests/*'    # must be empty
```

**Never skipped, at any size:** Criteria and CI, and, wherever a test can reach
the change, the red test written and seen failing before the code. A Small change that turns out to need a second
criterion, a second crate or the kernel is not Small any more: say so, and run
it as the larger size from there.

## What may be skipped

Nine agents for a typo is waste. Say which steps you skip, and why, in the pull
request body, along with the size you named.

- **Locate** — the issue names the file.
- **Red** — nothing a test can reach changes: a document, a skill, a comment.
  The criterion then says `no test:` and why.
- **Mutants** — the diff touches neither `larissa_sketch` nor `larissa_solid`.
- **Review** — never on a change to `crates/`. On documentation only, yes.

**CI** and **Criteria** are never skipped.

## What the human hears at the end

What was done, and above all what was **not**: a criterion left unanswered, a
decision set aside — opened as a `decision` issue in the same breath, as
[`open_a_task.md`](open_a_task.md) says — a step skipped, a survivor kept on
purpose.

## A tool with no subagents

Everything above asks for a separate agent per step. A tool that cannot start
one follows the same steps, in the same order, with the same checks, as one
agent: [`without_subagents.md`](without_subagents.md) says how, and what it must
say it skipped.
