# The procedures an agent follows

Each procedure is written here as a plain page, for any agent on any tool: the
step, what it reads, what it returns. The skills and the agents of Claude Code
(`.claude/skills/`, `.claude/agents/`) only point at these pages, and add what
is Claude Code's own: its tools and its hooks.

Start with [`open_a_task.md`](open_a_task.md) before reading any code, then
[`resolve_issue.md`](resolve_issue.md) to carry an issue to its pull request.

## The pipeline

- [`resolve_issue.md`](resolve_issue.md): read it when an issue is to be worked
  — "take #n", "fix #n". It orders the steps below, one agent per step, and
  sizes the change.
- [`without_subagents.md`](without_subagents.md): read it when the tool cannot
  start another agent. One agent, the same order, the same checks.
- [`levels.md`](levels.md): read it to know which model a level (strong,
  medium, light) is, in each tool.

## The roles, in the order of the steps

- [`task_opener.md`](task_opener.md): step 1, to open the work on an issue.
- [`code_locator.md`](code_locator.md): step 2, to find where a criterion is
  decided today.
- [`test_writer.md`](test_writer.md): step 3, to write the failing test of a
  criterion.
- [`implementer.md`](implementer.md): step 4, to make that test pass without
  touching it.
- [`mutation_hunter.md`](mutation_hunter.md): step 5, on a diff that reaches
  `larissa_sketch` or `larissa_solid`.
- [`review_architecture_rust.md`](review_architecture_rust.md): step 6, an
  independent read of a diff.
- [`criteria_checker.md`](criteria_checker.md): step 7, the issue read against
  the diff.
- [`pr_writer.md`](pr_writer.md): step 8, to push and open the pull request.
- [`gate_runner.md`](gate_runner.md): step 9, to read the CI's verdict.

## The practices the roles load

- [`open_a_task.md`](open_a_task.md): at the very start, to check the work is
  not under way, to branch, to name commits and the pull request, and to close.
- [`open_an_issue.md`](open_an_issue.md): before writing an issue, to ask and
  argue first.
- [`rust_tdd.md`](rust_tdd.md): to write a test before the code, where it goes
  and how `f64` is compared.
- [`refactor_rust.md`](refactor_rust.md): to move code that already works
  without changing it.
- [`review_rust.md`](review_rust.md): before committing, and to read a diff.
- [`github_cli.md`](github_cli.md): before `gh issue develop`, before rewriting
  the body of an issue, when `gh pr create` fails, and before writing to a
  repository that is not ours.

## The architecture, in five pages

Read the one the work touches before adding a crate, a module, a dependency or
any I/O, and whenever it is unclear where a responsibility lives.

- [`architecture_graph.md`](architecture_graph.md): the rules the test holds,
  the allowed crate graph and what each crate may depend on.
- [`architecture_folders.md`](architecture_folders.md): the role is the folder,
  inside a crate, and the presenter that never draws.
- [`architecture_contexts.md`](architecture_contexts.md): the bounded contexts,
  the three patterns already here and the known gaps.
- [`architecture_ports.md`](architecture_ports.md): the rule of ports, when not
  to add one, and the rule of wording.
- [`architecture_solid.md`](architecture_solid.md): SOLID applied here, how to
  add a crate, a mode, a widget or a dependency, and errors.

To find where to act in the code, the map is not here: it is
[`docs/agents/README.md`](../README.md), the index of the pages per crate.
