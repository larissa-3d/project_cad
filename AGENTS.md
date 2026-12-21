# Rules for this project

Read [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the whole picture before
any structural change, [`docs/contexts.md`](docs/contexts.md) for where the
seams are and where they are going, [`docs/code-layout.md`](docs/code-layout.md)
for where a new file goes and what it may import,
[`docs/glossary.md`](docs/glossary.md) for the words, and
[`docs/agents/README.md`](docs/agents/README.md) to find which page to read.

This page holds what is true for every action; the rest is one link away. Each
rule is written in one place, and linked from the others.

## How to work

**An issue is worked through `resolve-issue`.** It is written as a plain page
for any tool: [`resolve_issue.md`](docs/agents/procedures/resolve_issue.md). The
session that takes it is the orchestrator: it hands each step to its own
subagent, each at the level its step needs, and keeps only their summaries. The
agent that writes the code never writes the test it has to pass. A tool with no
subagents follows the same steps as one agent:
[`without_subagents.md`](docs/agents/procedures/without_subagents.md).

**Before reading any code**, `open-a-task` says how to check that nobody is
already on the issue, how to branch and how to close:
[`open_a_task.md`](docs/agents/procedures/open_a_task.md). The other procedures,
and the model each level maps to, are indexed in
[`docs/agents/procedures/README.md`](docs/agents/procedures/README.md).

A command long enough to be waited for announces its own end, and is never
watched with `pgrep`:
[`long_commands_and_worktrees.md`](docs/agents/long_commands_and_worktrees.md).

**An archive is not read unless asked.** What sits under `docs/archive/` is
history — the journals and failure logs, what was tried and what failed — kept
so that nothing is lost, and not searched by default: open one when a human
asks, or to learn why a thing was tried. What it says of the code is in the
pages of [`docs/agents/README.md`](docs/agents/README.md).

For an API question on `egui`, `wgpu` or `glam`, use `context7` rather than
memory: this project is on `egui 0.36`, `wgpu 30` and `glam 0.33`, crates whose
API breaks on every minor release.

## Language — not negotiable

`crates/app/tests/language.rs` enforces what follows, in the gate. It is the
authority; this section is the summary.

**Everything a developer reads is in English.** Documentation, comments,
assertion messages, test names, commit messages, branch names — and **file and
folder names**: `docs/render.md`, not `docs/rendu.md`; `scripts/verify.sh`, not
`scripts/verifier.sh`. There is no "when it is touched anyway" clause: that
clause is what kept half of this repository French, because a document nobody
has a reason to open never gets touched.

**The one exception is the interface.** Text the user reads is in **French**,
and lives only in `larissa_app`. Layers below return a named case —
`ExtrusionMode::Cut`, not "Enlèvement de matière" — and the interface decides
how it is said. That is what will make translation a wiring job rather than a
rewrite; the i18n system itself is still to come. A separate rule, in
`architecture.rs`, keeps those sentences from sinking any lower.

A document quoting such a string word for word keeps it quoted: writing that a
button reads "Nouvelle esquisse" is not writing in French, and the test skips
what sits between quotes or backticks.

Git history is not rewritten: the commits that predate the rule stay as they
are.

## Modularity — not negotiable

`crates/app/tests/architecture.rs` enforces what follows, in the gate. It is the
authority; this section is the summary.

- `larissa_part` never depends on a UI crate (`egui`, `eframe`, …). That is the only
  way to keep it reusable by a future tablet or web front-end.
- `larissa_sketch` and `larissa_solid` take nothing but `glam` and `serde`. They are the
  real domains; a geometry rule goes in one of them.
- No `std::fs`, `directories` or `Utc::now()` below a domain boundary without a
  trait. The list of files that predate the rule is empty since #44, and the
  test fails on the first one added back.
- A new mode (sketching, assembly, …) is a new `Screen` variant
  (`crates/app/src/screens/mod.rs`) plus its own module in `screens/`. Never
  several modes piled into one file or one match.
- Once a mode outgrows a single screen, it becomes its own crate (`larissa_sketch`,
  `larissa_assembly`, …) rather than swelling `larissa_app`.
- `larissa_app` stays a thin shell: window and routing between modes, no business
  logic.

## Where a file goes

Which folder, what it may import, how a file and a folder are named, the
shell's colours, and the budget of lines per file, which does not count the
module documentation (the `//!` lines): written in one place,
[`docs/code-layout.md`](docs/code-layout.md), and held by the gate. Read it
before creating a file.

## Delivering

One issue, one branch, one pull request. Nothing lands on `main` any other way.

The branch, the conventional commit names, the pull request body and its
`Visible to the user` line, the labels and stacking:
[`open_a_task.md`](docs/agents/procedures/open_a_task.md). Merging a
pull request or a stack, and what a human's word covers:
[`docs/merging.md`](docs/merging.md).

**No pull request is merged without a human's word.** An agent opens the pull
request and stops there; it runs `gh pr merge` once a human has said so — "c'est
bon tu peux merge" — and never on a green gate alone. Merging is the human's
call, as `CAO_SKIP_GATE` is.

## Rules that do not apply here

`~/.claude/*.md` describes a TypeScript stack — Effect, Redux, hexagonal in
`.port.ts` / `.adapter.ts`, kebab-case files, React presenter hooks. **None of
it governs this repository.** The ideas survive the translation; the notation
does not. Where the two disagree, this file and the architecture test win.

## Scope

- Do not anticipate real-time collaboration or the final file format (a function
  tree) while the need is not concrete — those are explicitly deferred
  decisions, see ARCHITECTURE.md.
- Do not add a feature, a crate or an abstraction nobody asked for. This project
  grows by small steps the user asked for explicitly.

## Style

- No comments except for a non-obvious reason (a hidden constraint, a
  workaround). The code should stand on its own.
- Commit and branch freely, to be able to step back if something goes wrong;
  pushing to the remote is fine.
- Keep the documentation spread over several files rather than one, so that
  finding the part that covers a given file stays easy.
- **No line count in prose.** A figure written in a document is exact at the
  commit that writes it and false at the next one — a `cargo fmt` was enough.
  Say the order of magnitude, or name the largest. The only lengths that carry a
  rule live in `crates/app/tests/architecture.rs`, which fails when they drift —
  and that includes how many files are over the budget. The budget itself is a
  decision rather than an observation: it is written out where it is needed
  (`docs/code-layout.md`), and moves only when someone moves the constant.
- Ask, at any point, when something is unclear, when the request is ambiguous,
  or when information is missing — before acting.
- Before starting a task, pull, and check whether an existing branch already
  covers the request: several people work on this project.
  [`open_a_task.md`](docs/agents/procedures/open_a_task.md) says how.

## What holds the rules

The tests in `crates/app/tests/` that enforce them. They run in the CI, and
`cargo test --workspace` runs them by hand.

- `architecture.rs`: the architecture rules in a form that fails the build —
  what a crate may import, where I/O may live, and the budget of lines per file.
- `language.rs`: everything a developer reads is in English, the interface in
  `larissa_app` being the one exception.
- `criteria.rs`: what an issue asked for, held against the tests that answer it.
- `gate.rs`: the local gate and the CI agree on what "the repository is fine"
  means.
- `the_rules_for_any_tool.rs`: `AGENTS.md` holds the rules, and nothing else
  carries a rule that it does not.

## Before a push

The pre-push hook, enabled once on a fresh clone by
`git config core.hooksPath .githooks`, runs `scripts/verify.sh`, which runs these
two:

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets -- -D warnings`

The tests are not in the push gate; run them first by hand when you want them:

- `cargo test --workspace`

`CAO_SKIP_GATE` belongs to the human: an agent never reaches for it on its own,
not even after several failures, and explains why the gate is red instead. The
rest of the gate is in [`open_a_task.md`](docs/agents/procedures/open_a_task.md),
*The gate*.
