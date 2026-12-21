# Building and shipping

See also: [architecture](ARCHITECTURE.md)

## Running in development

```sh
cargo run -p larissa_app
```

`larissa_sketch` and `larissa_solid` are built optimised even there (`Cargo.toml`,
`[profile.dev.package]`): unoptimised, the solver runs some thirty times
slower, and dragging a shape stutters. A debugger steps through them less
faithfully for it.

## A Windows executable from macOS

The project cross-compiles to Windows without a Windows machine.

Prerequisites, once:

```sh
rustup target add x86_64-pc-windows-gnu
brew install mingw-w64          # Debian/Ubuntu: apt install mingw-w64
```

Then:

```sh
./scripts/build-windows.sh
```

The executable comes out at `target/x86_64-pc-windows-gnu/release/larissa-3d.exe`
(~29 MB). It depends on nothing but the system DLLs of Windows — no mingw DLL
to carry alongside: the `.exe` on its own is enough, copied onto the Windows
machine and double-clicked.

The linker is already set up in `.cargo/config.toml`, so
`cargo build --release -p larissa_app --target x86_64-pc-windows-gnu` works
directly too.

### Details

- In release the executable is marked as a graphical application
  (`windows_subsystem = "windows"`): no black console window on launch. In
  debug the console stays, so panics and logs can be read.
- The target is `gnu` (mingw) rather than `msvc`, because `msvc` wants the
  Microsoft headers and libraries, which are not freely redistributable.
  Rendering goes through DX12 or Vulkan either way.

## When it crashes

A graphical application on Windows opens no console: a panic leaves nothing to
read, and "it crashed" is all one gets. Every panic is therefore appended to a
file:

| System | File |
| --- | --- |
| macOS | `~/Library/Application Support/dev.cao.cao/plantages.log` |
| Windows | `%APPDATA%\cao\cao\data\plantages.log` |
| Linux | `~/.local/share/cao/plantages.log` |

It holds the time, the message and the call stack. The message also goes to the
terminal when there is one.

## Continuous integration

`.github/workflows/ci.yml` runs on **every push, on any branch** — pull request
or not. Four jobs in parallel: formatting (`cargo fmt --all --check`), Clippy
(`--workspace --all-targets`, `-D warnings`), the tests
(`cargo test --workspace`), and the cross-compilation to Windows through the
very same `scripts/build-windows.sh` as above.

That last job **publishes the executable as an artefact** (`larissa-3d-windows`), but
only from `main`: keeping one `.exe` per branch push would serve nobody and
fill the quota.

What is checked is the **tip of the branch**, not its merge with `main`: a
branch that went green last week can still break `main` today, and that is what
the rebase before a merge is for.

Formatting and clippy also run locally before every push
(`scripts/verify.sh`, called by `.githooks/pre-push`); the tests run in the CI
only, since the whole suite takes minutes. A commit runs nothing.
`crates/app/tests/gate.rs` fails if the two lists stop agreeing.

**Every one of them calls nothing but `cargo`.** No network, no secret, no
metered anything.
#388 proposed a fifth job reading each pull request against its issue with a
model, and it was refused for exactly that: an API key in this repository, and
a bill per pull request. The reading it wanted still happens, before the pull
request is opened, by the agent that wrote the branch — `open-a-task` and
`review-rust` ask for it. Anyone proposing a job that calls out to a service
should start from that refusal rather than from scratch.

## Releases

`.github/workflows/release.yml` builds what people download. It is a workflow
of its own: `gate.rs` holds `ci.yml` to `scripts/verify.sh`, and this one
checks nothing.

**Cutting a release is pushing a tag:**

```sh
git tag v0.1.0
git push origin v0.1.0
```

The run builds, on GitHub's own Windows, macOS and Linux machines:

- `larissa-3d-<version>-windows-x86_64.zip` — `larissa-3d.exe`, for the `msvc`
  target, since the Microsoft libraries are there on a Windows machine. The C
  runtime is linked in (`+crt-static`): a clean Windows does not carry the
  Visual C++ one the executable would otherwise ask for.
- `larissa-3d-<version>-macos-universal.zip` — `Larissa 3D.app`, one binary for
  Apple silicon and Intel, joined by `lipo`.
- `larissa-3d-<version>-linux-x86_64.AppImage` — the application in one file,
  and `larissa-3d-<version>-linux-x86_64.tar.gz` — the binary with its desktop
  entry and its icon, for whoever installs it by hand. See
  [Linux](#linux) below.
- `SHA256SUMS`, over all of them.

The zips and the tar.gz also hold `LICENSE-MIT`, `LICENSE-APACHE`,
`third_party_licences.txt`, and the licences of the two fonts the binary
embeds; the about box shows the third-party and font licences whatever the
package, the AppImage included. The version is
the tag without its `v`: it names the files, fills the bundle's `Info.plist`,
and the about box reads it from `LARISSA_VERSION`, set at build time. A tag
holding a `-`, such as `v0.0.1-test`, makes a pre-release.

**A push to any branch** runs the same builds and keeps the archives as
artefacts of the run, with no Release: the packaging is tried on every branch
rather than on the day it is needed. Their files are named after the package
version and the commit (`0.1.0-4f22957`), and the about box shows the package
version.

The packaging lives in scripts rather than in the YAML —
`scripts/release-version.sh` names the version, `scripts/package-windows.sh`,
`scripts/package-macos.sh` and `scripts/package-linux.sh` make the archives,
the last from the desktop entry and the icon in `packaging/linux/`. The macOS
one runs on a Mac as it is, with one binary or several:

```sh
cargo build --release -p larissa_app
scripts/package-macos.sh 0.0.0 dist/larissa-3d-test.zip target/release/larissa-3d
```

The only credential is the run's own `github.token`, allowed to write the
repository's contents in the one job that publishes, which runs on a tag only.
No secret is added, in line with the refusal of #388 above.

### Linux

The Linux job runs on `ubuntu-22.04` rather than the latest runner: a binary
asks for the `glibc` it was built against or a newer one, and 22.04's 2.35
lets it start on Ubuntu 22.04, Debian 12 and the Fedora of the day. GitHub
retires its oldest Ubuntu image once a newer one is out, and 26.04 is: the
day 22.04 goes, the job moves into an `ubuntu:22.04` container rather than
onto a newer runner.

What a user needs: x86_64, a `glibc` of 2.35 or newer, X11 or Wayland, and a
graphics driver that speaks Vulkan or OpenGL. The AppImage is made executable
once (`chmod +x`) and run; it mounts itself through FUSE, and where there is
none, `--appimage-extract-and-run` runs it without. Its runtime is linked
statically, so `libfuse2` is not needed.

The AppImage is made by `appimagetool`, with the runtime it embeds, both
downloaded from their GitHub releases at a pinned version and refused unless
they match the hashes written in `scripts/package-linux.sh`. That is the one
download the release makes outside `cargo`: two files that are the same bytes
on every run, not a service called, which is what #388 refused. Moving to a
newer `appimagetool` is changing the version and the hash there together.

**The icon is a stand-in** until the application has a logo:
`packaging/linux/larissa-3d.svg`, the « Pièce » icon of the interface drawn
in amber on the application's background. The job turns it into a 512 px
PNG with `rsvg-convert`, which more desktops read than an SVG.

**Nobody here has a Linux machine, so the run starts the application itself.**
The `linux-start` job takes the built files into bare `ubuntu:22.04` and
`debian:12` containers, installs a virtual screen (Xvfb) and Mesa's software
drivers, and runs both the binary of the tar.gz and the AppImage through
`scripts/check-linux-start.sh`: on Vulkan (lavapipe) first, on OpenGL
(llvmpipe) if that fails. It passes when the application is still running
after a few seconds and printed no panic, and it leaves a screenshot of the
screen as the artefact `linux-start-<distribution>`, to be looked at. That
proves the files carry what they need and that a window opens on a
distribution with nothing added but a screen and a driver. It does not prove
a real desktop, a real GPU or a user's clicks. The release does not wait on
it: a software driver's quirk never holds a release back, but the check shows
red.

### Versions

A version is three numbers, `MAJOR.MINOR.PATCH`, and its tag is `v` before
them: `v0.2.1`. A suffix such as `-test` or `-rc1` marks a pre-release
(`v0.3.0-rc1`), which the workflow publishes as a GitHub pre-release.

**The number is chosen when publishing, not with each fix.** Deciding to
publish, one looks at what changed since the last release and picks the
number; a number that goes up sets those on its right back to 0 (`0.2.1`, then
`0.3.0`).

- `MINOR` — a complete advance the user notices as a new ability: importing,
  exporting and editing STEP, say, or a first version of assembly.
- `PATCH` — fixes and small improvements. In doubt, `PATCH`.

**`0.x` says the application is not stable**, and anything may change; it
stays there while the core is incomplete. `1.0.0` is a promise of reliability,
given when a human decides it can be kept. Until then the roadmap's names — V1
parts, V2 assembly, V3 simulation or drawings — live in the roadmap, not in
the number: assembly may ship as a `0.x` while the part kernel keeps
improving. After `1.0.0`, `MAJOR` counts generations of the application.

**A tag is cut on `main`, once the pull request is merged**, never on a
branch:

```sh
git checkout main
git pull
git tag v0.2.1
git push origin v0.2.1
```

`v0.0.1-test` is the one exception: a test of the release workflow, cut on a
branch. It can be deleted, its Release with it:
`gh release delete v0.0.1-test --cleanup-tag`.

**The tag is the one source of the version.** The release build hands it to
the application as `LARISSA_VERSION`, and that is what the about box shows. The
`version` of the workspace `Cargo.toml` is only what a local build without a
tag falls back on; it is not raised by hand for a release.

**Comparing two versions**, as the update notice of #1187 will, goes number by
number — `MAJOR`, then `MINOR`, then `PATCH` — and a pre-release comes before
its release: `0.3.0-rc1`, then `0.3.0`, then `0.3.1`.

### The third-party licences

`crates/app/assets/third_party_licences.txt` is generated by `cargo about` from
`about.toml` — the licences accepted and the targets shipped — and the template
`about.hbs`. The about box embeds it, and every archive carries it. It is never
edited by hand; after a dependency changes, it is regenerated:

```sh
cargo install cargo-about --version 0.9.3 --locked --features cli
cargo about generate --locked --fail -c about.toml -m crates/app/Cargo.toml about.hbs \
    -o crates/app/assets/third_party_licences.txt
```

The release workflow runs that same command before it builds, so a release
never ships a stale list. On a branch it then holds the result against the
committed file, and **the run fails when they differ**: every other build, a
developer's included, embeds the committed one. The fix is the command above,
and a commit of the file it writes. `about.toml` asks for no file from a
crate's git host, so whether the command runs offline changes nothing in what
it writes. `--fail` stops on a licence nobody accepted: it goes
into `about.toml` once someone has read it, for the one crate that needs it
where it can — as `epaint_default_fonts`, egui's own fonts, has `OFL-1.1` and
`Ubuntu-font-1.0`. The two fonts in `crates/app/assets/fonts/` are files rather
than crates, so `cargo about` does not see them; their licences sit beside them.

### What is not there

- **Signing and notarisation**, #1189. The macOS bundle carries an ad-hoc
  signature, with no identity and no certificate: the linker signs the binary
  alone, a bundle around it then fails `codesign --verify`, and a downloaded
  copy is called damaged rather than offered to open anyway. Both systems warn
  of an unidentified developer on the first launch, and the warning is
  accepted once.
- **Linux packages** (`.deb`, `.rpm`, Flatpak), and Linux on ARM: the
  AppImage and the tar.gz are x86_64 only.
- **An installer** (`.msi`, `.dmg`): an archive is unzipped, and the
  application runs from where it lands.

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
`cargo clean` is part of the merge, see [`merging.md`](merging.md). If it comes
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

## The licence

The source and the binaries of the first version are `MIT OR Apache-2.0`
(#1191, closed on 2026-12-14: the open-source choice is kept). The question is
not reopened before the first version. The third-party licences that go with it
are described in *The third-party licences*, above.

## Other platforms

Linux and macOS compile natively with `cargo build --release -p larissa_app`.
The release workflow ships Windows and macOS as zip archives and Linux x86_64
as an AppImage and a tar.gz (see [Releases](#releases)); there is no installer
(`.msi`, `.dmg`) and no Linux package (`.deb`, `.rpm`, Flatpak).
