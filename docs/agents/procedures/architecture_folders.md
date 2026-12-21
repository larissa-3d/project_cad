# Architecture, inside a crate

The architecture is five pages: [`architecture_graph.md`](architecture_graph.md),
[`architecture_folders.md`](architecture_folders.md),
[`architecture_contexts.md`](architecture_contexts.md),
[`architecture_ports.md`](architecture_ports.md) and
[`architecture_solid.md`](architecture_solid.md).

## Inside a crate, the role is the folder

The naming — never a suffix, snake_case, the path carries the job — is written
in [`docs/code-layout.md`](../../code-layout.md), *The role is the
folder* and *Names*.

There are three topologies, and a folder appears only where its role exists.

**A pure domain** — `larissa_sketch`, `larissa_solid` — stays flat. No `ports/`, no
`adapters/`, no `services/`. It does mathematics; the abstraction would remove
no disk, no clock, no network.

**A context that coordinates** — `larissa_part`, `larissa_prefs`:

```
model/       what the context is about: Operation, History, PartState
ports/       the traits it needs from outside — one need per trait
adapters/    the implementations. The only place std::fs, chrono,
             directories and zip may appear
services/    what coordinates a model and its ports
```

**The shell** — `larissa_app`:

```
ui/                  primitives: egui, and nothing of the workspace
ports/               what the shell asks of the platform: its file dialogs
adapters/            the disk, the clock, the window's place, the dialogs
screens/<mode>/
├── state.rs         the presenter — holds, decides, never draws
└── view.rs          the drawing, through ui/ primitives
```

| A file under | may reach for | never |
| --- | --- | --- |
| `ui/**` | `egui`, `std` | any `larissa_*` crate, `crate::screens` |
| `screens/**/view.rs` | `crate::ui`, `egui`, its presenter | dressing a widget by hand |
| `screens/**/state.rs` | the business crates | `egui::Ui` — **it does not draw** |
| `model/**` | `std`, the pure domains | `crate::ports`, `crate::adapters` |
| `ports/**` | `crate::model` | `crate::adapters`, `crate::services` |
| `adapters/**` | its port, and the technology | being named by `services/` |
| `services/**` | `model`, `ports` | `crate::adapters`, `crate::screens` |

The last line is dependency inversion entire: a service names the trait, and
something above it decides what goes in. That is what lets a test hand it a
`HashMap` where production hands it a zip file.

The names a file may not carry are listed in
[`docs/code-layout.md`](../../code-layout.md), *Names*. Name what is in
it, or put it with the thing it serves.

## The presenter, which is what a hook would have been

`egui` is immediate mode: there is no hook, and inventing one would be a dead
abstraction. But what a hook *does* — hold the state, work out what the view
shows, take back what the user did — is a struct worth separating, for the
reason hooks exist.

**A presenter never takes `&mut egui::Ui`.** That one rule is what makes it
testable with no window and no GPU.

```rust
// screens/sketch/state.rs — no egui in sight
impl SketchEditor {
    pub fn clicked_at(&mut self, point: Vec2, snap: Snap) -> Option<Operation> { }
}

// screens/sketch/view.rs — draws, and decides nothing
pub fn show(ui: &mut egui::Ui, editor: &mut SketchEditor) -> Vec<Command> { }
```

`SketchEditor`, `ViewportState` and `Ribbon` are already presenters that were
never separated from their views. `viewport.rs` is the price — the largest file
in the repository, where the camera, hit-testing, the keyboard, gestures and
annotation drawing share one file, none of it reachable without opening a
window.

A primitive in `ui/` is the same inversion applied to the interface. It takes a
`&str`, an `f32`, a `bool`, and hands back what the user did; it knows no part
and no sketch. `settings/viewport.rs` used to dress 22 `egui::Slider` and 4
`egui::TextEdit` by hand across the settings screen — each re-deciding the same
width, step and unit. `ui/slider.rs` and `ui/text_edit.rs` ended that; the test
holds what is left so it can only fall. Layout containers (`Frame`, `Area`,
`ScrollArea`, the panels) are not primitives: arranging a screen is the
screen's own business.
