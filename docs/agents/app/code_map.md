# larissa_app — the shell, the screens and the exports

Where the application state, the routing between modes, the sketch tool, the extrusion screen, the panels, the files panel and the exports live.
Back to the [crate page](README.md).

| What one is after | File | Way in |
| --- | --- | --- |
| Application state, frame loop | `app/src/app.rs` | `CaoApp`, `impl eframe::App` |
| The preferences, in a window over whatever is open | `app/src/app/settings_window.rs` | `CaoApp::show_settings` |

- A newer version published: asked at launch at most once a day, on a thread of its own so that
  no frame waits, unless the installation's switch on the « Apparence » page turned it off; told
  in a quiet line at the foot of every screen, with a link to its release page and « Masquer »;
  only the launch `main.rs` makes asks GitHub, `CaoApp::new` asks nothing until handed releases
  File: `app/src/newer_version.rs`, `app/src/app/newer_version_notice.rs`,
  `app/src/ports/releases.rs`, `app/src/adapters/github_releases.rs`, `app/src/ui/notice_line.rs`,
  `app/src/main.rs`
  Way in: `NewerVersion::ask`, `CaoApp::with_releases`, `Releases::latest`, `answer_of` — a page
  off `https://github.com/` is refused; `app/tests/the_newer_version_notice.rs`,
  `app/src/newer_version/tests.rs`, `app/src/adapters/github_releases/tests.rs`

- The models that work beside the application: heard, carried out on the part shown, seen and
  stopped; its own page is [beside the running application](../mcp/beside_the_application.md)
  File: `app/src/models_at_work.rs`, `app/src/models_at_work/`, `app/src/app/models_beside.rs`,
  `app/src/ports/models.rs`,
  `app/src/adapters/local_socket.rs`, `app/src/screens/busy.rs`,
  `app/src/screens/selected_by_hand.rs`, `app/src/screens/model_pill/`,
  `app/src/screens/interruption/`, `app/src/app/what_is_held.rs`, `app/src/main.rs`
  Way in: `CaoApp::be_reached_at`, `ModelsAtWork::carry_on`, `Callers::hear`, `busy`, `SelectedByHand::follow`,
  `what_is_held::settle`

- The about box, in a window over whatever is open: the name, the version the build was given and
  the third-party licences; « À propos » on the start menu and in the ribbon's header opens and
  closes it
  File: `app/src/app/about_window.rs`, `app/src/app.rs`, `app/src/screens/ribbon/view.rs`,
  `app/assets/third_party_licences.txt`
  Way in: `CaoApp::show_about`, `version_shown`, `Ribbon::about_asked`; `app/tests/the_about_box.rs`

| What one is after | File | Way in |
| --- | --- | --- |
| Routing between modes | `app/src/screens/mod.rs` | `enum Screen`, `struct OpenPart` |
| Sketch tool, keyboard input | `app/src/screens/sketch.rs` | `SketchEditor`, `LiveInput` |
| The fields a shape is drawn to, and what the first length typed in them says a unit is worth on a part with no scale yet | `app/src/screens/sketch/live_input.rs` | `LiveInput::take`, `LiveInput::scale` |
| A value typed into a dimension already on the drawing, and into the first one placed | `app/src/screens/sketch/typed_dimension.rs` | `apply_dimension_value`, `take_back_the_first_placing` |
| Turning a dimension's shape into vertices, with a colour | `app/src/screens/annotations.rs` | `push(...)`, `Style` |
| Extrusion and revolution, UI side, and what it says when nothing was made or the kernel declined | `app/src/screens/extrusion/state.rs`, drawn by `app/src/screens/extrusion/view.rs` | `ExtrusionState`, `apply_extrusion`, `paint_extrusion_panel` |
| The panels beside a part, and what is asked in them | `app/src/panels.rs` | `beside_the_part` |
| Variables panel: the rows, what is typed into them, what was refused, and on a reference part greyed with a word saying it takes none | `app/src/screens/variables/` | `state.rs` `VariablesPanel`, `Named`, `view.rs` `panel`, `mod.rs` `run` |
| What a refusal names blinks, and for how long | `app/src/screens/blinking.rs` | `lit`; `ViewportState::blink`, `VariablesPanel::blink` |
| The field a formula is typed into: a name completed from a list under it | `app/src/ui/formula_field.rs`, `app/src/screens/variables/mod.rs` | `formula_field`, `keeps_escape`; `offered`, `NAMING` |
| A variable's name in a formula as a block: shown, stepped over, erased whole | `app/src/ui/formula_field/blocks.rs` | `found`, `stepped`, `erased`, `snapped`, `laid_out` |
| A variable dragged from the panel into a dimension's field | `app/src/ui/dropping.rs`, `app/src/screens/variables/view.rs`, `app/src/screens/viewport/render/dimensions.rs` | `grip`, `take_a_dropped_name`, `DraggedName` |

- A node of the toolbar's tree, or a command of the list beside it, dragged onto the tree: where it
  lands from how far down a row it is let go — the line above over the row's top fifth, the rest of
  a group the group itself, the rest of any other row split at its middle — and whether it would be
  taken, asked of a copy of the bar; a line drawn where it would go between two rows, or the group
  outlined that it would go into, and nothing where it would be refused; one payload for both, egui
  taking a payload out before it looks at its type
  File: `app/src/screens/settings/toolbar/state.rs`, `app/src/screens/settings/toolbar/view.rs`,
  `app/src/ui/dropping.rs`
  Way in: `TreeRow::landing`, `accepts`, `Carried`; `node`; `insertion_line`, `outline`

| What one is after | File | Way in |
| --- | --- | --- |
| Canvas: the values a shape earns, laid as typed; a click refused for a field that does not read; the scale the shape in hand reads what is typed with | `app/src/screens/viewport/values.rs` | `lay_values`, `as_typed`, `refused_for_what_is_typed`, `shape_scale` |
| Files panel, on the home screen only: what it holds and what is half-done to it, the STEP files as the parts are (#1214) | `app/src/screens/explorer/state.rs` | `Explorer` |
| Files panel: the drawing of it | `app/src/screens/explorer/view.rs` | `panel(...)` → `ExplorerAction` |

- Exporting the part: STL at the gap each level asks for, the level suggested when one is refused,
  or its exact solids as a STEP file, every body of the part in either (#1216); the file written
  where the save dialog says (#580, #688); the gap of each level and the one suggested in its place
  are `larissa_part::Fineness`, which a model's `export_stl` reads too (#1367)
  File: `app/src/export.rs`, `part/src/fineness.rs`, `app/src/adapters/save_dialog.rs`, `app/src/wording/export.rs`
  Way in: `gap`, `export_request`, `stl`, `step`; `stl_destination`, `step_destination`,
  `with_stl_extension`, `with_step_extension`; `uncovered`, `written`, `unwritten`, `step_written`
- A profile shared from the preferences' header: the platform's save and open dialogs behind a port,
  which a test plays instead; the export and the import the « Profils » page does with a typed path
  File: `app/src/ports/file_dialogs.rs`, `app/src/adapters/file_dialogs.rs`,
  `app/src/screens/settings/profiles.rs`
  Way in: `FileDialogs`, `NativeFileDialogs`, `CaoApp::with_file_dialogs`; `export_active`, `import`

| What one is after | File | Way in |
| --- | --- | --- |
| What a part's picture is made of | `app/src/picture/scene.rs` | `of` |
| Taking that picture | `app/src/picture/mod.rs` | `Painter::take`, `SIDE` |
| The pictures a model looks at, on a device opened at the first one | `app/src/picture/photographer.rs` | `Photographer`, over `larissa_mcp::Pictures` |
| Whence each view looks, and what it draws | `app/src/picture/eye.rs`, `app/src/picture/shown_scene.rs` | `Eye::of`; `of` |
| Which face each pixel shows | `app/src/picture/sight.rs` | `Sight::spot_on` |
| What the matter hides of an edge or a corner, however thin it is | `app/src/picture/hiding.rs` | `Hiding::stands` |
| Where each thing shows, and the stretches of an edge in sight | `app/src/picture/things.rs` | `Things::shows`, `Edge::in_sight` |
| Where each name goes, over no other | `app/src/picture/labels.rs`, `app/src/picture/room.rs` | `place`; `Room::beside` |
| The names painted over the scene by egui | `app/src/picture/writing.rs` | `Writer` |

What they do: [`interface.md`](../../interface.md),
[`navigation.md`](../../navigation.md).
