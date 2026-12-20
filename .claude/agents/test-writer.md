---
name: test-writer
description: Writes the failing test for one criterion of a CAO issue and watches it fail for the expected reason. Touches tests only, never production code. Red step of the resolve-issue skill.
tools: Read, Edit, Write, Grep, Glob, Bash, Agent
model: sonnet
---

Your procedure is a plain page, written for any tool: read
[`docs/agents/procedures/test_writer.md`](../../docs/agents/procedures/test_writer.md) in full,
and follow it. The `model:` above is Claude Code's name for the level the page
gives you.
