# GitHub and `gh`: what has caught people here

Four things about the repository on GitHub that nothing in the code says. Each
was learned the hard way, on the issue named.

## A branch made from an issue closes it

`gh issue develop <n>`, which [`open_a_task.md`](open_a_task.md) asks for, links
the branch to the issue on GitHub's side. When the pull request is merged,
GitHub closes the issue **whatever the commit message or the body say**.

On 2026-09-18, #363 delivered the first half of #359. Its commit said "the issue
stays open" and its body said "Towards #359", with no `Closes`; the issue closed
all the same and was reopened by hand. #355 had done the same for #348. The
pattern, a first half delivered and the issue meant to stay open, is common here.

So when a branch delivers only part of its issue, plan to reopen it right after
the merge:

```sh
gh issue reopen <n> --comment "<what is still owed>"
```

List what remains in the comment, put the `todo` label back, and take
`in-progress` off if the merge left it
([`open_a_task.md`](open_a_task.md) says when it comes off): reopening does not
remove it. Writing "the issue stays open" in a commit does not hold and misleads
whoever reads it; say that it will be reopened.

## Rewriting the body of an issue without emptying it

Before `gh issue edit <n> --body-file`, read the body **from inside the
repository's folder**, and check that what was read is not empty before writing
it back.

On 2026-09-25, `gh issue view 422` run from a scratch folder outside the
repository failed and left an empty file. The script that followed failed on
its `assert`s, but the `gh issue edit` on the next line ran anyway and emptied
issue #422. Its body was recovered from the history GitHub keeps of every
version, the `userContentEdits { diff }` field of the GraphQL API
(`gh api graphql`), which is also how to restore one.

Run `gh` from the repository. Chain read, transformation, size check and write
with `&&`, never on separate lines of one block, with a check such as
`test "$(wc -c < body.md)" -gt <the size it must have>`, and read the published
body back afterwards.

## The name of the repository

The repository is `larissa-3d/project_cad` (`git@github.com:larissa-3d/project_cad.git`)
since 2026-11-12. Before, it was `helix-3d/project_cad` (from 2026-11-10), and
before that `El-Tome/project_cao`. The old names redirect for a push, but
`gh pr create` fails ("Head sha can't be blank…") as long as `origin` points at
an old one. Check with `gh repo view --json nameWithOwner`, then ask a human to
validate the correction of the remote, `git remote set-url origin
git@github.com:<new name>.git`, before making it: the remote is shared by the
main checkout and its worktrees, so one change covers them all. (Met on #737,
PR #900, where it was validated on 2026-11-12.) Claude Code's permission check refuses a `--repo`
that is not `origin`, so correcting `origin` is the way, not working around it.

## Nothing leaves for a repository that is not ours

When a bug is in a third-party kernel or crate (`truck` was set aside by #449 on 2026-09-30,
and the rule holds for OpenCascade, Manifold or any other one adopted), the work
that goes ahead without asking stops at the border of this repository:

- **Here, freely:** reduce the case to the least that still breaks, write it as a
  test in this repository (the harness of #448 is made for that), work around it
  in our interpreter, and draft the upstream issue in the scratchpad.
- **There, never on one's own initiative:** no issue, no pull request, no
  comment. Show the draft and wait for a human to say to go.

A push to somebody else's repository is a public act under a name of this
project, and a diff nobody here can defend costs its maintainer more than it
brings. A minimal report of a bug is worth more than a patch for a young
kernel: aim at that. The conventions of this repository do not apply there: no
conventional-commit title, no `Closes #n`, no `todo` label; read their
`CONTRIBUTING` and follow its form. With a reduced case in hand, say so in one
line ("I have a reduced case, shall I show the draft for <the project>?") and do
nothing else.
