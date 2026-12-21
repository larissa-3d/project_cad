# Merging a pull request, or a stack of them

Opening a pull request is [`open_a_task.md`](agents/procedures/open_a_task.md)'s:
the branch, the names, the body, the labels, how a stack is built (stack rather
than wait). This page is what happens after, and it is read by
whoever merges — a human, or an agent a human has told to. The rule that
decides who may is in [`AGENTS.md`](../AGENTS.md), *Delivering*: no pull request
is merged without a human's word.

## What is checked, and what is not

**Every branch you push is checked**, pull request or not: the CI triggers on
push, on any branch. What that does not check is the branch *merged with*
`main` — only its own tip. A branch that went green a week ago can still break
`main`, which is what the rebase before a merge is for.

## What the word covers

The word depends on the pull request body's `Visible to the user` line, which
[`open_a_task.md`](agents/procedures/open_a_task.md), *Closing*, defines.

- **Visible:** the human tries it in the app before giving the word, using the
  body's **To try it** section. A green gate is no substitute: it proves what the tests reach, and the tests
  do not reach the screen. #300 to #322 were merged untested, and the first
  human test afterwards opened eight issues.
- **Not visible:** the word is given on the summary. There is nothing to try.

The word is the verification: an agent does not ask again whether it was tried.
#393 has the reasoning, and why a `CODEOWNERS` with a required review was set
aside.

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

## A stack of three or more: note the old tip

The command above holds for a stack of two. Past that, the name of a middle
branch moves: once its parent is merged, the middle branch is replayed onto
`main` and force-pushed, so `origin/<parent-branch>` no longer names the commit
its own child was built on. Git then replays the whole stack again and
everything conflicts, as it did on #432 to #438 (2026-09-25).

Write down the old tip before replaying a level (`git rev-parse HEAD` before
the rebase), and replay the next child from that sha:

```sh
git rebase --onto origin/main <old sha of the parent's tip>
```

Check each time that the tree is the one that was tested: `git rev-parse
<old>^{tree}` and `HEAD^{tree}` must be equal. A rebase that keeps the tree
pushes only code that was already checked. `main` is protected, so each
replayed tip waits for its own green CI before `gh pr merge`.

## A retargeted pull request that reads as conflicting

After the replay, the force-push and `gh pr edit <child> --base main`, GitHub
can report `CONFLICTING` / `DIRTY` when nothing conflicts, and `gh pr merge`
then refuses (#443 to #446, 2026-09-27). Check the truth first:

```sh
gh api repos/<owner>/<repo>/compare/main...<child-branch>   # ahead N, behind 0 is a plain fast-forward
```

If it says `behind 0`, the status is stale. Send the pull request back to its
old base, which must still exist, and again to `main`:
`gh pr edit <n> --base <old-parent>` then `gh pr edit <n> --base main`. The
status goes to `blocked` while the CI the force-push started runs; wait for it
with `gh pr checks <n> --watch`, then merge. One more reason to delete the
parent branch last.

## `main` wants the tip green, and up to date

The protection of `main` refuses `gh pr merge` ("the base branch policy
prohibits the merge") until the four checks (Formatting, Clippy, Tests, Windows
executable) have passed **on the tip as pushed**, and until the branch is up to
date with `main`. Auto-merge is disabled on the repository, so `--auto` is not
an option, and `--admin` is never reached for. After a rebase and a push, the
checks took about six minutes, Tests being the longest (#572, 2026-10-14); by
the chain of 2026-11-26, below, a pull request's CI took about half an hour.
Time the one in front of you rather than trust either figure.

Once a human has said to merge:

1. Update the branch if `mergeStateStatus` reads `BEHIND`.
2. Wait in the background for the checks to end, with a command that announces
   its own end (`gh pr checks <n> --watch`, or the pattern of
   [`long_commands_and_worktrees.md`](agents/long_commands_and_worktrees.md), *Waiting for a long command*).
3. Merge once the state reads `CLEAN`, with `gh pr merge <n> --squash
   --match-head-commit <sha>`, so that a tip which moved meanwhile is not
   merged unchecked.

When `main` moves again while the checks run — several people merge in the
afternoon, and #645 was overtaken twice on 2026-11-03 — `gh pr update-branch
<n> --rebase` rebases on GitHub's side. It costs no local clippy and no push
hook, and the CI replays all four checks anyway.

## After the word: `cargo clean` in the background

When a human gives the word, the agent that merges pushes first (the push hook
wants the warm cache), then runs `cargo clean` in the checkout in the
background while the CI runs, then merges (the order used on #645). It first
checks that no other `cargo` is running in that `target/`, with `ps -Ao comm |
grep -c cargo`: another session building there would lose its work. Why it is
worth doing is in [`long_commands_and_worktrees.md`](agents/long_commands_and_worktrees.md), *When the gate is slow*. A worktree has a `target/` of its own: remove the worktree once its pull
request is merged, rather than cleaning inside it.

Whoever merges also takes `in-progress` off each issue the merge closes;
[`open_a_task.md`](agents/procedures/open_a_task.md) says when it comes off.

## Merging many pull requests in one go

A lesson of 2026-11-26, when seven pull requests of the kernel (#1131 to
#1145, one of them a stack on #1139) were merged on one word:

- **Each merge puts every other pull request behind.** With `main` asking for an
  up-to-date branch, that is one CI of about half an hour per pull request, one
  at a time. Updating them all at once buys nothing. Say the cost, about half
  an hour times the number of pull requests, before starting.
- **Two pull requests that are each under the file-size budget can be over it
  together.** `sampling/axis.rs` reached 417 lines by merging #1132 and #1139, and
  `cargo test --workspace` stops at the first failing binary, the architecture
  test, which hides the others. A CI of half an hour was lost. After each
  rebase, before pushing, run `cargo fmt --all --check`, `cargo clippy
  --workspace --all-targets -- -D warnings` and `cargo test -p larissa_app
  --test architecture --test language`: a minute when warm. After code has been
  moved, tests that say `use super::*` lose the imports of their parent;
  clippy with `--all-targets` sees it, a plain build does not.
- **A throwaway chain script** is worth writing: update with `gh pr
  update-branch --rebase`; wait until the head has changed **and** `compare
  main...head` says `behind_by` 0, since an `update-branch` sent right after a
  merge rebases on the old `main`; wait until every check is over and
  `mergeStateStatus` is out of `UNKNOWN`; merge with `--squash
  --match-head-commit <sha>` and no `--delete-branch`; stop at the first
  failure. The conflicts met were mostly rows of the table of
  `docs/code-map.md` and a paragraph of `docs/exact-kernel.md` rewritten by
  every commit.
