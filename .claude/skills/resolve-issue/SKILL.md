---
name: resolve-issue
description: Carry an issue of this CAO repository from its branch to its pull request, one subagent per step. Use as soon as an issue is to be worked — "take #n", "fix #n", "do the next todo" — and follow it as the orchestrator, rather than writing the tests and the code yourself.
---

The procedure is a plain page, written for any tool. Read
[`docs/agents/procedures/resolve_issue.md`](../../../docs/agents/procedures/resolve_issue.md) in
full, and follow it.

The orchestrator starts each step as a subagent from `.claude/agents/`, one per
step and one per criterion. Each agent's `model:` line is Claude Code's name for
the level its page gives it, mapped in
[`levels.md`](../../../docs/agents/procedures/levels.md); `SendMessage` is how an
agent is continued when a relay is asked. A tool with no subagents follows
[`without_subagents.md`](../../../docs/agents/procedures/without_subagents.md).
