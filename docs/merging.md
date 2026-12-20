# Merging a pull request, or a stack of them

Opening a pull request is `open-a-task`'s: the branch, the names, the body, the
labels, how a stack is built. This page is what happens after, and it is read by
whoever merges — a human, or an agent a human has told to. The rule that
decides who may is in [`CLAUDE.md`](../CLAUDE.md), *Delivering*: no pull request
is merged without a human's word.

## What is checked, and what is not

**Every branch you push is checked**, pull request or not: the CI triggers on
push, on any branch. What that does not check is the branch *merged with*
`main` — only its own tip. A branch that went green a week ago can still break
`main`, which is what the rebase before a merge is for.

## What the word covers

The word depends on what the user sees, as the pull request body says in its
`Visible to the user` line (see `open-a-task`, *Closing*) — not on the type of
commit nor on the paths touched: a `fix` or a `refactor` can leave the screen
exactly as it was.

- **Visible:** the human tries it in the app before giving the word, and the
  body carries a **To try it** section — the gestures, and what should be seen.
  A green gate is no substitute: it proves what the tests reach, and the tests
  do not reach the screen. #300 to #322 were merged untested, and the first
  human test afterwards opened eight issues.
- **Not visible:** the word is given on the summary. There is nothing to try.

The word is the verification: an agent does not ask again whether it was tried.
#393 has the reasoning, and why a `CODEOWNERS` with a required review was set
aside.

## Stacking

**Stack rather than wait.** An issue whose dependency is still in review
branches off *that* branch and targets it as base, instead of blocking on a
merge; `open-a-task`, *Stacking*, has the commands. The body names what it sits
on.

## Merge a stack from the bottom, and delete nothing on the way

Deleting the branch a pull request is based on does not retarget that pull
request — GitHub **closes** it, and a closed pull request can be neither
retargeted nor reopened. The branch and its commits survive; the body and the
review thread do not. That is how #74 had to come back as #78. The order that
works:

```sh
gh pr merge <parent> --squash                 # no --delete-branch
git checkout <child>
git rebase --onto main <parent-branch>        # replay the child's commits only
git push --force-with-lease
gh pr edit <child> --base main
git push origin --delete <parent-branch>      # only now, then repeat one level up
```

**Plain `git rebase main` is the wrong command on a stacked child**, and it is
the one that looks right. The squash gave `main` a commit that shares no hash
with the parent's, so the merge base stays where the *parent* branched: git
replays the parent's commits a second time onto a `main` that already holds
their content, and every one of them conflicts. That is what #96 hit behind
#94. `--onto main <parent-branch>` starts above the parent's old tip instead —
a second reason not to delete that branch yet, since its name is the reference
point.

Retargeting every child to `main` before merging anything works just as well. A
merge commit or a rebase merge skips the replay step altogether, which is an
argument for not squashing a stack.

**On a solo branch it is the other way round**, and
`git rebase --onto main $(git merge-base HEAD @{u})` is the trap there: level
with its upstream, the merge base is `HEAD`, so nothing is replayed and the
branch ends up on `main` with its own commit gone from the tip. The reflog gets
it back. Plain `git rebase main` is what is wanted, on that branch and not on a
stacked one.
