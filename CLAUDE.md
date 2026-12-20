@AGENTS.md

# Claude Code

The skills are in `.claude/skills/`, and each says in its description when to
use it: `resolve-issue`, `open-an-issue`, `open-a-task` (at the very start,
before reading any code), `code-map`, `rust-tdd`, `refactor-rust`,
`architecture-rust`, `review-rust`. Each skill and each agent holds only its
frontmatter and a pointer to its page in `docs/agents/procedures/`, where the
procedure is written for any tool. `review-architecture-rust` reads a diff in a
separate context, inside the pipeline or on its own.

Three hooks are registered:

- `.claude/hooks/session-start.sh`, on `SessionStart` (`.claude/settings.json`):
  prints the state of the repository against `origin/main`.
- `.claude/hooks/gate-push.sh`, on `PreToolUse` for `Bash`
  (`.claude/settings.json`): runs the gate when the command is a `git push`.
- `.claude/hooks/refuse-test-edit.sh`, on `PreToolUse` for `Edit` and `Write`,
  in the frontmatter of `.claude/agents/implementer.md`: refuses an edit under
  `tests/` by the implementer.

`CLAUDE.local.md`, which is not checked in, holds one person's private
instructions.
