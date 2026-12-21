---
name: open-a-task
description: Open and close a task on this CAO repository. Use at the very start, before reading any code, to check whether the work is already under way somewhere, to branch correctly, and at the end to say what was done and what was not.
---

The procedure is a plain page, written for any tool. Read
[`docs/agents/procedures/open_a_task.md`](../../../docs/agents/procedures/open_a_task.md) in
full, and follow it.

The `SessionStart` hook (`.claude/hooks/session-start.sh`) prints the state of
the repository against `origin/main` when a session opens, and
`.claude/hooks/gate-push.sh` runs the gate on a `git push`.
