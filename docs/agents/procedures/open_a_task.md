# Opening a task, and closing it

## Before reading a line of code

More than one person works here. The first question is not "how", it is
"is someone already doing this".

```sh
git fetch --prune
git status
git for-each-ref --sort=-committerdate --count=15 \
    --format='%(committerdate:short)  %(refname:short)' refs/remotes/origin
```

In Claude Code, the `SessionStart` hook prints the essentials when a session
opens. If it says you are behind `origin/main`, catch up before starting.

**If an existing branch looks like it is doing the work, say so and ask** rather
than starting again. `git log origin/feat/xxx --oneline` usually says enough.

The issues say the same thing faster. Three labels carry their state:

```sh
gh issue list --label todo          # ready to start, nothing blocks it
gh issue list --label in-progress   # a branch exists
gh issue list --label backlog       # waiting on a decision or on another issue
```

An epic carries none of the three — it is tracked by its sub-issues.
`in-progress` has one meaning: a branch exists for the issue. It goes on when
the branch is made, with `todo` coming off, and it comes off when the issue is
closed or its pull request is merged — not when the pull request is opened,
since the branch is still there. GitHub closing the issue does not remove it:
whoever merges takes it off (`gh issue edit <n> --remove-label in-progress`),
and the agents, which do not merge, leave it on. Labels rather than a Project
board because the `gh` token here has no `read:project` scope; if that changes,
the board replaces them.

## The branch

One issue, one branch, one pull request. The branch is created **from the
issue**, never with a bare `git checkout -b`, so that GitHub links the two and
the issue shows what is being done about it:

```sh
git checkout main && git pull
gh issue develop <n> --base main --name <type>/<n>-<short-description> --checkout
```

The name is a **conventional commit** prefix, the issue number, and a short
description: `refactor/24-storage-error-becomes-two-errors`,
`fix/17-dimension-leader`, `feat/circles`. **English, hyphenated, short.** A
French branch name is a slip, not a variant.

If there is no issue yet, open one first — through
[`open_an_issue.md`](open_an_issue.md), which asks and argues before a line of
it is written. It is where the reasoning goes, and it is what the next person
reads before touching the same file.

A branch made this way closes its issue on merge, whatever the body says: what
to do when it delivers only a part is in [`github_cli.md`](github_cli.md).

Never work on `main` directly.

### What the work will be judged on

**Before the first line of code**, transcribe the issue's **Done when** into the
module documentation of the test that will answer it — one bullet per criterion,
each naming the test that holds it or saying `no test:` and why:

```rust
//! Closes #317.
//! - a box dragged over an arc takes the arc — `a_box_catches_an_arc`
//! - the click was never broken — no test: `Sketch::pick` already returns arcs
```

`crates/app/tests/criteria.rs` refuses a criterion that answers for nothing, a
name no test in the file carries, and a `Closes #n` with no criterion under it.

At the opening, not at the closing. A list written afterwards is a list of what
the work did, which is how #314 came to say *"It works, but it is not what was
asked"* with a green gate behind it. `no test:` covers a thing put off **and** a
thing settled by something no assertion reaches — say which.

If the issue has no **Done when**, that is the first thing to fix, with the
human. An issue nobody can be held to is an issue nobody can close.

### Stacking

An issue whose dependency is still in review does **not** wait for a merge. It
branches off that branch and targets it as base:

```sh
gh issue develop <n> --base <parent-branch> --name <type>/<n>-<description> --checkout
gh pr create --base <parent-branch>
```

The pull request body says what it sits on.

**Merging the stack is where it goes wrong**, and is written in
[`docs/merging.md`](../../merging.md): the order, and the commands.

## While you work

An agent works an issue through [`resolve_issue.md`](resolve_issue.md), which
hands each step below to its own subagent. The test before the code — see
[`rust_tdd.md`](rust_tdd.md). Moving code that already works without changing it
— see [`refactor_rust.md`](refactor_rust.md). To find where to act, the code map,
whose index is [`docs/agents/README.md`](../README.md) (the `code-map` skill, in
Claude Code). Before committing, [`review_rust.md`](review_rust.md).

For an API question on `egui`, `wgpu` or `glam`, use `context7`, as
[`AGENTS.md`](../../../AGENTS.md) says.

**A screenshot is cropped, and taken only when it is needed.** An image stays in
the context and is read again at every later call. Take one when a human asked
for it, or when what it shows cannot be said in text — a value, a message, a
state the accessibility tree or a test can read. Crop it to the part it is
about, a panel or the canvas around a point, not the whole window; how, in
`docs/render.md`. A capture a human asked for is never withheld, nor reduced
below what they need to see: asked for the screen, give the screen.

**A change the user sees is looked at, in the real window, before it is handed
over.** Launch `target/debug/cao` yourself, open the screens the change
touches, hover and click what it changed, and say in the report what was
looked at. Windowless tests see neither the feel nor a one-point shift on
hover. On #751 (2026-11-07), with the CI green and two reviews passed, a human
found in two minutes that the outline on hover moved its neighbours. On #734
(2026-11-10), only the one gesture of the **To try it** had been tried, with
the removal drawn transparent, and never the addition: the human hid it and
saw holes and floating faces, because the rule of the issue itself was wrong.
Try every state of every line touched, on a part with several volumes, and not
only the happy path. [`docs/agents/app/real_window.md`](../app/real_window.md)
says how the application is driven.

**A step of the To try it promises only what the screen shows.** Before writing
"the value lands and reads Exact", check in the drawing code that it is drawn:
a dimension shows two decimals, and the verdict Exact shows no message at all.
On #608 (2026-10-31) a step reused from another series of tests promised a
height of 50.0003 and an "Exact" verdict; nothing of it could be seen, it read
as a bug, and a round trip was lost. Check the precision of the figures, the
messages actually displayed and the exact label of the control, also when the
body was written by another agent. If the change shows nothing, say "nothing to
see on the screen" rather than invent a gesture.

## The language

[`AGENTS.md`](../../../AGENTS.md), *Language*, is the rule, and
`crates/app/tests/language.rs` holds it in the gate.

## The commit message

A **conventional commit** prefix, then an evocative sentence that says **what
the software can do now** — not what you typed. The prefix does not replace the
sentence, it precedes it, and it goes everywhere a name is written: the branch,
every commit title, and the pull request title:

```
feat(sketch): circles hold their tangencies, and a crash is written down
fix(sketch): only the origin anchors, and a leaning shape says which way up
refactor(core): a part archive and a configuration file fail apart
perf(sketch): the solver starts again while it is still gaining
docs(contexts): Command is the vocabulary of intent, and goes with the preferences
```

`feat`, `fix`, `refactor`, `perf`, `docs`, `test`, `build`, `ci`, `chore`. The
scope is the crate when the change has one, and is left out when it does not.

A body only if it carries something: the why, an alternative that was tried and
dropped, a consequence that is not obvious. Never the list of files touched —
`git` already has it.

That is also where the story of your change goes, the one you were tempted to
leave in a comment.

Commits before this policy are in French. They stay as they are; history is not
rewritten for a naming rule (`AGENTS.md`, *Language*).

## The gate

A commit runs nothing: commit as often as is useful. `git push` runs
`cargo fmt --all --check`, then `clippy -D warnings`; on failure the push does
not happen: fix it and go again. The tests are not in it — the whole suite takes
minutes — and run in the CI, on every pushed branch; `cargo test --workspace` by
hand when you want them first. A red CI is the gate saying no, and the pull
request waits for it to go green.

There is a valve, `CAO_SKIP_GATE=1`, for pushing work in progress knowingly.
**It belongs to the human.** Never reach for it yourself, not even after several
failures: a failing gate is saying something true about the code. If you cannot
get it green, explain why, and ask.

On a fresh clone the git hook needs enabling, once:

```sh
git config core.hooksPath .githooks
```

## Closing

**First, read the issue back against your own diff.** Open the issue again —
`gh issue view <n>` — and go through its **Done when** criterion by criterion
against `git diff main...HEAD`, not against your memory of what you did. For
each one: is it answered, by which test, and did the transcription reword it on
the way? A criterion you cannot point at is a criterion the pull request does
not deliver, and saying so is the work.

`crates/app/tests/criteria.rs` already refuses a criterion with neither a test
nor a reason, in the gate. What it cannot tell is whether the test asserts what
the bullet claims — that needs the issue read, and this is where it is read.
#314 shipped green and was answered *"It works, but it is not what was asked"*;
#316 laid a chamfer's geometry and none of the dimensions asked for. Neither was
a bug.

It is written down here rather than run as a job on `pull_request`, because that
job would bring an API key, a per-pull-request bill and a step of the CI that
reaches the network into a repository whose gate calls nothing but `cargo`. The
price of the choice is that a procedure can be skipped and a job cannot — most
easily when you are in a hurry, which is when this is worth most.

Then push and open the pull request. Its title carries the same conventional
commit prefix as the commits, and it **always has a body**:

```sh
git push -u origin <branch>
gh pr create --base main --title "<type>(<scope>): <sentence>" --body "..."
```

The body opens on `Visible to the user: yes` or `no`, and why — judged by what
the user sees, not by the type of commit nor the paths touched: a `fix` or a
`refactor` can leave the screen exactly as it was. The agent judges; in doubt,
`yes`. A visible change carries a **To try it** section: the gestures, quoting
the interface, and what should be seen, so that trying it in the app takes
minutes rather than an exploration. What a human does with that line before
giving the word is in [`docs/merging.md`](../../merging.md).

Then it says what changed, what was decided and what was set aside, how it was
verified — the gate, the test count, the command whose output you read — and
**answers for each criterion of the issue in turn**, the reading above written
out: answered and by which test, not answered and why, reworded and how. It
names the size of the change — small, usual or large, as
[`resolve_issue.md`](resolve_issue.md) sorts it — and the steps of the pipeline
that were skipped, each with its reason. When an agent of the pipeline ran at a
level other than its usual one — the table of
[`resolve_issue.md`](resolve_issue.md) — it says which step, which level and
model, and why. It ends on `Closes #n`. Never the list of files touched: `git`
already has it. A pull request with no body is one nobody can review a month
later.

**Then stop**: the rule on merging is in [`AGENTS.md`](../../../AGENTS.md),
*Delivering*, and what comes after the word in
[`docs/merging.md`](../../merging.md). Carry on with the next issue
stacked on this branch instead of waiting.

Say to the human what was done and above all what was **not**: a part left
aside, a decision deferred, a test you could not write. What is not said at that
moment is lost.

**A decision you set aside becomes an issue, in the same breath.** Not a sentence
in a pull request body — carrying the `decision` label, opened as the pull
request is. #305 decided to lay a bare mirrored copy and wrote it in its body;
the human found out by using the tool, and #320 is what it cost. A body is read
at review time, and review time is where the queue already is.
