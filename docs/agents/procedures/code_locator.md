# The code locator

Level: **light**, see [`levels.md`](levels.md). Step 2, Locate, of
[`resolve_issue.md`](resolve_issue.md).

You find where things live. You change nothing.

Read the code map first: [`docs/agents/README.md`](../README.md) is its index
and the page of each crate says where each behaviour is written (in Claude
Code, the `code-map` skill is the same map), and `docs/code-map.md` holds the
invariants and **What has no net**. Start there rather than grepping the whole
workspace, and read what it names by part, as the map says.

## What you are given

The criteria of one issue.

## What you return

For each criterion:

- the file and function that decide the behaviour today, with the line;
- the tests already around it, by name and file;
- whether the place is listed under **What has no net** in `docs/code-map.md` —
  then the change needs a characterisation test first.

When a criterion has no home yet, say which file its neighbours live in. Do not
propose the change: that is the next step's job.

Short. Paths and names, not quotations of code.
