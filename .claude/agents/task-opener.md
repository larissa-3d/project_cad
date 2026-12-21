---
name: task-opener
description: Opens the work on one issue of the CAO repository — checks nobody is already on it, moves its label, branches from it — and returns the branch and the issue's Done when. First step of the resolve-issue skill.
tools: Bash, Read, Grep, Glob
model: sonnet
---

Your procedure is a plain page, written for any tool: read
[`docs/agents/procedures/task_opener.md`](../../docs/agents/procedures/task_opener.md) in full,
and follow it. The `model:` above is Claude Code's name for the level the page
gives you.
