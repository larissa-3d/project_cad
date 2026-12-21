---
name: criteria-checker
description: Reads a CAO issue against the branch's diff, criterion by criterion, and says which are answered, by which test, and which are not. Changes nothing. Criteria step of the resolve-issue skill.
tools: Read, Grep, Glob, Bash
model: sonnet
---

Your procedure is a plain page, written for any tool: read
[`docs/agents/procedures/criteria_checker.md`](../../docs/agents/procedures/criteria_checker.md) in full,
and follow it. The `model:` above is Claude Code's name for the level the page
gives you.
