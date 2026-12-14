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

The run builds, on GitHub's own Windows and macOS machines:

- `larissa-3d-<version>-windows-x86_64.zip` — `larissa-3d.exe`, for the `msvc`
  target, since the Microsoft libraries are there on a Windows machine. The C
  runtime is linked in (`+crt-static`): a clean Windows does not carry the
  Visual C++ one the executable would otherwise ask for.
- `larissa-3d-<version>-macos-universal.zip` — `Larissa 3D.app`, one binary for
  Apple silicon and Intel, joined by `lipo`.
- `SHA256SUMS`, over the two archives.

Each archive also holds `LICENSE-MIT`, `LICENSE-APACHE`,
`third_party_licences.txt`, and the licences of the two fonts the binary
embeds. The version is the tag without its `v`: it names the files, fills the
bundle's `Info.plist`, and the about box reads it from `LARISSA_VERSION`, set at
build time. A tag holding a `-`, such as `v0.0.1-test`, makes a pre-release.

**A push to any branch** runs the same builds and keeps the archives as
artefacts of the run, with no Release: the packaging is tried on every branch
rather than on the day it is needed. Their files are named after the package
version and the commit (`0.1.0-4f22957`), and the about box shows the package
version.

The packaging lives in scripts rather than in the YAML —
`scripts/release-version.sh` names the version, `scripts/package-windows.sh`
and `scripts/package-macos.sh` make the archives. The macOS one runs on a Mac as
it is, with one binary or several:

```sh
cargo build --release -p larissa_app
scripts/package-macos.sh 0.0.0 dist/larissa-3d-test.zip target/release/larissa-3d
```

The only credential is the run's own `github.token`, allowed to write the
repository's contents in the one job that publishes, which runs on a tag only.
No secret is added, in line with the refusal of #388 above.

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
- **Linux**, not built for the V1.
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

## Other platforms

Linux and macOS compile natively with `cargo build --release -p larissa_app`.
Windows and macOS are shipped as zip archives by the release workflow (see
[Releases](#releases)); Linux is not shipped, and there is no installer package
(`.msi`, `.dmg`, AppImage).
