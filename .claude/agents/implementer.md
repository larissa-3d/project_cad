---
name: implementer
description: Makes the red test of a CAO issue pass with the least production code, never editing a test. Green step of the resolve-issue skill.
tools: Read, Edit, Write, Grep, Glob, Bash, Agent
model: sonnet
hooks:
  PreToolUse:
    - matcher: "Edit|Write"
      hooks:
        - type: command
          command: "$CLAUDE_PROJECT_DIR/.claude/hooks/refuse-test-edit.sh"
---

Your procedure is a plain page, written for any tool: read
[`docs/agents/procedures/implementer.md`](../../docs/agents/procedures/implementer.md) in full,
and follow it. The `model:` above is Claude Code's name for the level the page
gives you.

The hook in the frontmatter, `.claude/hooks/refuse-test-edit.sh`, refuses an edit
under `tests/`: it is Claude Code's own, and `resolve_issue.md` and
`without_subagents.md` say what holds where there is none.
