# Long commands, the slow gate and worktrees

Back to the [index](README.md).

## Waiting for a long command

**A command that is waited for announces its own end.** Run it in the
background and read what it leaves behind:

```sh
( cargo test --workspace > /tmp/ws.log 2>&1; echo $? > /tmp/ws.done ) &
until [ -e /tmp/ws.done ]; do sleep 5; done
```

It always ends, it hands back the exit code, and no pattern can recognise
itself.

**Never watch for a process by name.** `pgrep -f 'cargo test --workspace'`
reads whole command lines, and the shell running the loop has that very string
in its own: the pattern finds itself and the count never falls to zero. An
agent lost hours to that here, on a run that had finished in its first minute.
`pgrep -c` makes it worse, since the flag is GNU-only — on macOS and the BSDs
it prints a usage message and nothing at all on stdout, so the comparison never
matches and the loop is immortal.

Which is the wider rule: **a flag that is not in POSIX is checked before it is
written down.** `pgrep -c`, `sed -i`, `date -d` and `readlink -f` all differ
between GNU and BSD. This repository is written on macOS, and read by people
who are not.

## When the gate is slow

The push gate is format and clippy. When it takes far longer than a warm
build, look at the machine before waiting it out or running it again. Run every gate in the background, as above: a foreground
clippy blocks the session for minutes (seen on 2026-11-03, seven).

**macOS: Gatekeeper assesses each freshly linked binary.** Until 2026-09-22 the
gate took 20 to 35 minutes on a Mac whenever `larissa_sketch` or `larissa_part`
changed, because `syspolicyd` assesses every test binary on its first run and a
real change relinks some three hundred of them. A relinked test binary waited
35 to 39 seconds of wall time at zero CPU of its own, and the same binary run
again took none. The cure is to exempt the terminal, which a human
does and an agent does not: `spctl developer-mode enable-terminal`, then tick the terminal under System Settings,
Privacy & Security, Developer Tools, and relaunch it. The exemption is **per
application**: a session started from another terminal, an editor or a desktop
app is not covered, and the slowness comes back.

To tell, write a throwaway integration test with a unique string in it, build
it with `cargo test --no-run`, and time the binary's first launch. Tens of
seconds at zero CPU means the exemption does not reach that process: say which
application runs the session and point a human at the setting, rather than
waiting it out. Never
judge the cure by running the gate again on unchanged sources: identical
sources link identical bytes, already assessed and cached.

**`target/` grew too big.** On 2026-11-03 a gate took more than forty minutes
with the exemption holding: `target/` had reached 219 GiB in 2.26 million files
(`du` took minutes and under-read it, which is itself the sign). After a
`cargo clean` and an update of macOS, a cold `cargo test --workspace --no-run`
took 96 seconds, a rebuild after touching `crates/sketch/src/lib.rs` six, and
the whole run 27 seconds over 154 binaries; the CI took 3 minutes 43 to
compile and 104 seconds to run. The cause was the size of `target/` or the
uptime of the old system; the two changed together, so which is not known.
`cargo clean` is part of the merge, see [`merging.md`](../merging.md). If it comes
back: `du -sh target` first, then the probe above, then `ps -Ao pcpu,comm -r`.

**Spotlight.** On that day Spotlight had indexed a fresh `target/` and ran at
about 200 % CPU after a build. A `.metadata_never_index` file in `target/` is
**ignored** on macOS 27.2: a file beside it was found by `mdfind` within six
seconds. What works is the privacy list, by hand: System Settings, Spotlight,
Search Privacy, add `target/`. The exclusion is by path and survives a
`cargo clean`. To check it, write a file with a unique name in `target/` and
one in a control folder outside the repository, wait until `mdfind -name` finds
the control, and see that the other is absent.

**Never two `cargo` commands at once in one `target/`:** the second blocks on
the lock and looks like a hang. A workspace with no doctest still spends about
143 seconds of the full test run reading six crates with rustdoc to find none
(measured 2026-09-22 with `cargo test --workspace --doc`); `doctest = false`
would remove it, and nobody has asked for that yet.

**The hook of Claude Code runs the gate before the command.**
`.claude/hooks/gate-push.sh` reads the text of a Bash command, and runs
`scripts/verify.sh` when it holds `git push`, before anything in that command
has run. It follows that:

- a refusal cancels the whole command, including what came before the push in
  it: on #422 (2026-09-25), an `rm probe.rs` placed before the commit in one
  command never ran, and on #448 (2026-09-30) a script that edited two
  documents, placed before the refused command, never ran either and its changes
  had to be replayed. A change goes in a command of its
  own, checked with `git diff --stat`, then the push alone; after a refusal,
  read `git status` before trying again;
- the hook reads the text, not the intent: `push --delete` runs it, and so
  would a wait such as `until ! pgrep -f "git push"`. On #592 (2026-10-15), with
  the hook then on `git commit`, a wait of that form started a full gate
  alongside the real one, and two simultaneous `cargo test`
  made driver tests fail which pass alone. Never write the words `git push` in
  a command that is not a push; wait for the output file of the task instead
  (`grep -q green`);
- it judges the checkout the session started in (`$CLAUDE_PROJECT_DIR`), not
  the worktree one is pushing from: on #541 (2026-10-08) a worktree was
  refused for a broken test in the main checkout. Do not edit the tree while a
  push is being judged, as the gate reads the working tree and not the index.

(Until #661, on 2026-11-03, the hook was `gate-commit.sh` and ran at commit:
every incident above was met then, with the commit where the push now stands,
and the rule is the same at push.)

## Worktrees and `target/`

**Two worktrees do not share a `target/`.** A worktree of `main` started with
`CARGO_TARGET_DIR` set to the repository's own `target/` is **not** rebuilt:
same package name, same fingerprint, and cargo answers "Finished" in 0.04
seconds and runs the binary of the branch. On #540 (2026-10-08) a before and
after comparison of the sketch campaign read "identical to main" while the
branch broke fifteen more drawings. To measure `main` beside a branch, give
that worktree its own `CARGO_TARGET_DIR` (in the scratchpad), and check the
`Running … (path)` line: the path must be in that `target/`.

**The checkout someone runs the application from is the branch they try.**
After #781 was merged (2026-11-08), `gh issue develop 783 --checkout` was run in
the checkout the application is launched from; the branch started from the
`main` of before the merge, and the application tried next lacked #780. A task
begun while someone is trying something goes in a worktree (`git worktree
add`, with its own `CARGO_TARGET_DIR`), not in that checkout. After a merge,
put the checkout back on an up-to-date `main` (`git checkout main && git pull
--ff-only`) before handing back, and when "it no longer works" is reported,
read `git branch --show-current` there first. A merged worktree is removed.
