# Following resolve_issue with no subagents

[`resolve_issue.md`](resolve_issue.md) hands each step to its own agent. A tool
that cannot start one — or a session that is not allowed to — follows the same
procedure as **one agent**: the same steps, in the same order, with the same
checks. What the split bought, an author who never wrote the test and a read
by eyes that wrote nothing, is then held by the checks below rather than by
the walls between agents.

The agent plays each role in turn, by reading the page of the role at its step:
[`task_opener.md`](task_opener.md), [`test_writer.md`](test_writer.md),
[`implementer.md`](implementer.md), and so on, as the table of
[`resolve_issue.md`](resolve_issue.md) lists them. Every rule those pages hold
about what a role reads, writes and returns stays.

## The steps, as one agent

| Step | What the agent does | What replaces the wall between agents |
| --- | --- | --- |
| 1. Open | Plays [`task_opener.md`](task_opener.md): fetch, check nobody is on the issue, branch from it. | Nothing: it stops where the page says stop. |
| 2. Locate | Looks each criterion up by the code map ([`docs/agents/README.md`](../README.md)), or skips when the issue names the file. | Nothing. |
| 3. Red | Plays [`test_writer.md`](test_writer.md): one criterion, one test, seen failing for the expected reason. Then `git add -A`. | The red test is staged before any production code, or committed alone on the smallest changes, and then not pushed. |
| 4. Green | Plays [`implementer.md`](implementer.md): the least code that turns that test green. | `git diff -- '*/tests/*'` is empty, and so is every hunk of a `#[cfg(test)]` module. A test that looks wrong goes back to step 3 with the reason written down, never edited in place. |
| 5. Mutants | Runs [`mutation_hunter.md`](mutation_hunter.md) on a diff that touches `larissa_sketch` or `larissa_solid`. | Nothing. |
| 6. Review | Reads the diff as [`review_architecture_rust.md`](review_architecture_rust.md) says. | The diff is written to a file and read by parts, as if it were someone else's, after the last fix. |
| 7. Criteria | Reads the issue against the diff as [`criteria_checker.md`](criteria_checker.md) says. | The criteria are read from the issue again, not from memory, with `gh issue view`. |
| 8. Pull request | Plays [`pr_writer.md`](pr_writer.md). | The body says the steps ran as one agent. |
| 9. CI | Waits for the checks as [`gate_runner.md`](gate_runner.md) says. | Nothing. |

## What changes in the rhythm

- **One criterion at a time**, red then green, as in the pipeline. On the
  smallest changes that is two commits in a row, the first of the test alone:
  the check on the second is `git diff HEAD~1 HEAD -- '*/tests/*'`, empty.
- **A fresh context per criterion**, where the tool lets the agent start a new
  session or clear its own. What the last criterion knew is on the branch — the
  commits, the staged red test and the transcription in the test module. A
  criterion that runs long ends in a handoff note of at most thirty lines, as
  [`resolve_issue.md`](resolve_issue.md) says, and the next session starts from
  it and from nothing else.
- **Review and criteria after a pause**, in a new session if the tool has one,
  handed the issue number and the path of the diff file. They are the two steps
  where the author is worst placed: a tool with no way to start another session
  does them as a separate pass, and says so.

## What the agent says

Skipping is allowed where [`resolve_issue.md`](resolve_issue.md), *What may be
skipped*, allows it, and nowhere else: Criteria and CI are never skipped.
The pull request body names, besides what the pipeline asks for:

- that the steps ran as **one agent**, with no subagent;
- each step it skipped, and why;
- whether review and criteria were read in a new session or by the author, so
  that a human knows how independent they were;
- the model it ran on, as [`levels.md`](levels.md) asks.

Merging is no step of this procedure for an agent of any kind: the rule is in
`AGENTS.md`, *Delivering*.
