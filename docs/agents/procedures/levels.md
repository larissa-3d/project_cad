# Levels, and the model each tool gives them

A procedure never names a model. It names a **level**, and this page is the
only one that says which model a level is, tool by tool. A new model, or a tool
that changes its names, is a line here and no procedure changes.

## The three levels

| Level | What it is for | Roles at this level by default |
| --- | --- | --- |
| **strong** | A step that needs long reasoning across many files, or whose mistake costs a whole round. No role runs there by default: the orchestrator raises a step to it when it judges the step hard, before the step starts. | none |
| **medium** | A step that reads and writes a lot and must hold the rules of the repository: tests, code, a diff read for architecture, criteria read against a diff, the body of a pull request. | `task-opener`, `test-writer`, `implementer`, `review-architecture-rust`, `criteria-checker`, `pr-writer` |
| **light** | A step that runs a command, or looks a place up, and reports in a few lines. | `code-locator`, `mutation-hunter`, `gate-runner` |

The level of each role is the table of
[`resolve_issue.md`](resolve_issue.md), and the first line of the page of each
role says it again.

## Which model, in which tool

| Tool | Strong | Medium | Light | Where the model is set |
| --- | --- | --- | --- | --- |
| Claude Code | Opus (`opus`) | Sonnet (`sonnet`) | Haiku (`haiku`) | the `model:` line in the frontmatter of each `.claude/agents/*.md`; the `model` the orchestrator passes when it starts an agent, to override it |
| Codex, Cursor, Copilot, any other tool | the largest reasoning model the tool offers | its mid-sized model | its smallest and fastest model | the tool's own model picker or configuration, per session |
| A bare terminal or an API client | the largest model, by the id the client sends | a mid-sized model, by its id | the smallest model, by its id | the model id in the request |

The names of the models of the other tools are not written here: they change
faster than this repository, and a name written without a person using the tool
is a guess. Whoever works with a tool and knows its names adds them to its row,
and changes nothing else.

## Rules

- A role runs at its default level unless the orchestrator overrides it. An
  override is decided **before** the step, never as an escalation after a
  failure, and it is named in the pull request body with the step, the level,
  the model and why.
- A tool with no choice of model runs every role at the one it has; the pull
  request body says so, as [`without_subagents.md`](without_subagents.md) asks.
- Raising a level is for the step that is hard. A step is not hard because it is
  long: the rule of three rounds on the same failure, in
  [`resolve_issue.md`](resolve_issue.md), stays as it is.
