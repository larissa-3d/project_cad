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
or not. Jobs in parallel: formatting (`cargo fmt --all --check`), Clippy
(`--workspace --all-targets`, `-D warnings`), the tests
(`cargo nextest run --workspace`, then `cargo test --doc --workspace` for the
doc tests, which nextest does not run), and the cross-compilation to Windows
through the very same `scripts/build-windows.sh` as above.

**The tests are split across runners.** Each part builds the suite and runs its
slice of it (`--partition`); the doc tests run in the first. The job named
`Tests` only folds their results, and is the one the ruleset asks for. When the
slowest part passes 15 minutes, add a number to the matrix in `ci.yml` (#1298).

**Why the tests run under nextest, and without debug info.** The job is
CPU-bound on the four cores of the runner: the time of the test run is the sum
of the durations of the tests, over four. `cargo test` runs one binary at a
time, so a binary of a few long tests leaves cores idle; nextest runs the
tests of all binaries side by side. `CARGO_PROFILE_TEST_DEBUG: "0"` on the job
halves the build, which is mostly the compiling and linking of the test
binaries. It is in the CI only: a developer's build keeps its debug info. The
variable is part of the cache key of `Swatinem/rust-cache`, so changing it
makes the first run cold.
The measurements are in #1251.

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

## Waiting, the slow gate and worktrees

How to wait for a long command, what to look at when the gate is slow and how
worktrees share a `target/` are written for an agent, and sit in the tree it
reads:
[`long_commands_and_worktrees.md`](agents/long_commands_and_worktrees.md).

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
