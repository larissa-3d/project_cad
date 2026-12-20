# Architecture, ports and wording

The architecture is five pages: [`architecture_graph.md`](architecture_graph.md),
[`architecture_folders.md`](architecture_folders.md),
[`architecture_contexts.md`](architecture_contexts.md),
[`architecture_ports.md`](architecture_ports.md) and
[`architecture_solid.md`](architecture_solid.md).

## The rule of ports

**No `std::fs`, `directories`, `chrono::Utc::now()` or network access under a
domain boundary without a trait.**

The test is simple: if a function cannot be tested without touching the disk,
the clock or the network, a port is missing.

The port is a trait, in `ports/` of the layer that needs it — never beside the
implementation:

```rust
// crates/part/src/ports/part_repository.rs
pub trait PartRepository {
    fn load(&self, path: &Path) -> Result<PartDocument, StorageError>;
    fn save(&self, path: &Path, document: &PartDocument) -> Result<(), StorageError>;
}

pub trait Clock {
    fn now(&self) -> DateTime<Utc>;
}
```

The real adapter goes in `adapters/`, named after the technology and the need,
and **it alone** may call `std::fs`:

```rust
// crates/part/src/adapters/zip_part_repository.rs
pub struct ZipPartRepository;

impl PartRepository for ZipPartRepository {
}
```

The test adapter sits next to it, behind `feature = "test-support"` so that
`tests/` can see it — a `#[cfg(test)]` item is invisible to an integration test.
It is a **working** implementation, not an empty stub: it stores in a `HashMap`
and really behaves like a repository.

```rust
// crates/part/src/adapters/in_memory_parts.rs
#[derive(Default)]
struct InMemoryParts(RefCell<HashMap<PathBuf, PartDocument>>);
```

The architecture test exempts `adapters/**` from the disk-and-clock rule:
reaching outside is what an adapter is for, and the rule is that nothing else
does.

Business code takes the trait, never the implementation:

```rust
fn open_part<R: PartRepository>(repo: &R, path: &Path) -> Result<PartState, StorageError>
```

Generic rather than `dyn` while there is one implementation at a time: no
indirection at the call, and the compiler sees everything.

**Two ports exist.** `Files` — `crates/part/src/ports/`, with `DiskFiles` in
the shell and `InMemoryFiles` beside the trait. `FileDialogs` —
`crates/app/src/ports/file_dialogs.rs`, with `NativeFileDialogs` (`rfd`) in
`crates/app/src/adapters/`: the shell holds it as a `Box<dyn FileDialogs>`,
since a test swaps in its own through `CaoApp::with_file_dialogs` after the
application is built. The rest of this section describes the target, not the
state.

### When not to add a port

A port for pure computation buys nothing. `larissa_sketch` and `larissa_solid` do
mathematics: they are already testable as they stand and need no abstraction. An
abstraction that removes neither disk, nor clock, nor network, nor GPU is dead
weight.

## The rule of wording

**No text meant for a reader below `larissa_app`.** A layer underneath returns a
named case — `ExtrusionMode::Cut`, `StorageError::MissingEntry` — and the
interface decides how it is said, and later in which language.

This is what makes i18n a wiring job rather than a rewrite, and it holds: the
architecture test refuses any string literal below `larissa_app` that reads as
something said to a reader. What it goes by is shape, not vocabulary — an
accent, two words side by side, or a single capitalised word. Machine tokens
pass because they have none of those: `part.json`, `cao_scene_pipeline_layout`,
`{wanted} {suffix}`, `mm`.

A sentence aimed at whoever reads the crash is exempt where it sits —
`#[error(…)]`, `expect`, `panic!`, an assertion — because it reaches no user.
An accent fails even there. The rule stops at `#[cfg(test)]`; French assertion
messages inside test modules are #129.
