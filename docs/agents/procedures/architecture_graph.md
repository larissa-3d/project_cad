# Architecture

The architecture is five pages: [`architecture_graph.md`](architecture_graph.md),
[`architecture_folders.md`](architecture_folders.md),
[`architecture_contexts.md`](architecture_contexts.md),
[`architecture_ports.md`](architecture_ports.md) and
[`architecture_solid.md`](architecture_solid.md).

## The rules are a test

`crates/app/tests/architecture.rs` runs in the gate and enforces what follows:
the crate graph, the purity of the two geometry crates, no interface crate below
the shell, no disk or clock under a domain boundary, no user-facing wording
below `larissa_app`, where each file goes and what it may import, no file past its
budget, and no name that hides what is inside.

Read it before arguing with this file. Where the two disagree, the test is
right — it is the one that has been run.

[`docs/code-layout.md`](../../code-layout.md) holds the folder rules in
full; what follows is what you need before writing.

## The allowed graph

```
larissa_app  ──►  larissa_part   ──►  larissa_sketch
   │                 └─────────────►  larissa_solid
   ├──────────►  larissa_mcp    ──►  larissa_part, larissa_sketch, larissa_solid
   ├──────────►  larissa_prefs
   └──────────►  larissa_render
```

An arrow to the left is forbidden. `larissa_sketch` will never know `larissa_part`,
`larissa_render` will never know `larissa_app`.

| Crate | Dependencies | Forbidden |
| --- | --- | --- |
| `larissa_sketch` | `glam`, `serde` — nothing else | everything else |
| `larissa_solid` | `glam`, `serde` — nothing else | everything else |
| `larissa_render` | `wgpu`, `glam`, `bytemuck`, `pollster` | any interface framework |
| `larissa_part` | `larissa_sketch`, `larissa_solid`, `glam`, `zip`, `serde`, `serde_json`, `chrono`, `uuid`, `thiserror` | **any UI crate**, `wgpu` |
| `larissa_prefs` | `serde`, `serde_json`, `chrono`, `thiserror` | **any UI crate**, `wgpu`, the geometry |
| `larissa_migrate` | `serde_json` — nothing else | any `larissa_*` crate, any interface crate, any I/O |
| `larissa_mcp` | `larissa_part`, `larissa_sketch`, `larissa_solid`, `glam`, `chrono`, `rmcp`, `schemars`, `serde`, `serde_json`, `thiserror`, `tokio` | **any UI crate**, `wgpu`, `larissa_app`, `larissa_render`, any I/O but stdin and stdout |
| `larissa_app` | everything above, `egui`, `eframe`, `egui-wgpu`, `egui_extras`, `wgpu`, `glam`, `chrono`, `directories`, `rfd` | — |

`larissa_app` is the only crate that names `directories`, since #44: the shell asks
the platform once, at startup, and hands the answer down as a `Locations`.

**A dependency for the tests counts.** `crates/app/tests/architecture.rs` reads
every table that declares an edge — `[dev-dependencies]` and
`[target.'cfg(…)'.dependencies]` alongside `[dependencies]` — so `egui` under
`[dev-dependencies]` of a crate below the shell fails the same way it would
above the line. A crate naming **itself** there is the one exception, and it is
not a dependency: `larissa_solid` does it to switch its `test-support` rules on for
its own integration tests (#448), and the test leaves a crate's own name out of
what it reaches for. `larissa_part` names `larissa_solid` again there for the same
feature, an edge it already had.

**No crate below `larissa_app` depends on a UI crate, and that is not
negotiable**: it is the condition for a future tablet or web front-end to reuse
them as they stand.

**`larissa_app` is meant to stay a thin shell**: window and routing between modes.
An aim rather than a reading — it is the largest crate in the repository. As
soon as a mode carries non-trivial business logic it becomes its own crate
(`larissa_assembly`, …) rather than swelling `screens/`.
