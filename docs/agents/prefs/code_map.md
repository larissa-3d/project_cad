# larissa_prefs — settings, profiles and recents

Where the recent parts, what the installation remembers, the settings, the profiles and the toolbar tree live.
Back to the [crate page](README.md).

| What one is after | File | Way in |
| --- | --- | --- |
| The ten recent parts | `prefs/src/recents.rs` | `RecentList` |
| Where the window opens — the remembered place, or maximised over the default size on the main screen — and the place written to `window.json` on close, the rect to go back to being the last one that stood for a second, in the desktop's units | `prefs/src/window_place.rs` | `WindowPlace`, `Monitor`, `where_the_window_opens`, `FollowedWindow`, `WindowSeen`, `SETTLE` |
| The real window put where it opens, followed each frame and written down on close, what winit reports turned into the desktop's units on the way | `app/src/adapters/window_place.rs` | `WindowKeeper` |
| Where the platform keeps things | `prefs/src/locations.rs` | `Locations`, `default_projects_dir` |
| Asking the platform where that is | `app/src/adapters/locations.rs` | `discover` |
| Which clock a moment is read on | `app/src/adapters/clock.rs` | `reader_zone` |
| What the installation remembers, and where | `app/src/remembered.rs` | `Remembered` |
| The crash log | `app/src/crash.rs` | `record_panics` |
| What can go wrong with the settings | `prefs/src/storage.rs` | `StorageError` |
| What the preferences ask of a filesystem | `prefs/src/ports/files.rs` | `Files`, `FileError` |
| A filesystem for tests | `prefs/src/adapters/in_memory_files.rs` | `InMemoryFiles`, behind `test-support` |
| Commands of the interface | `prefs/src/command.rs` | `Command`, `CommandFamily` |
| What one profile is | `prefs/src/settings.rs` | `Settings`, `Profile`, `DEFAULT_PROFILE` — what it is *called* is in `app/src/wording/settings.rs` |
| The set of profiles, read and written | `prefs/src/profiles.rs` | `Profiles` |
| Whether a newer version is looked for: the installation's switch, beside the profiles, which choosing, resetting or importing one leaves be | `prefs/src/profiles.rs` | `Profiles::check_for_newer_version`; `prefs/src/profiles/tests.rs` |
| The last answer to that question, so that a launch asks at most once a day | `prefs/src/version_check.rs` | `VersionCheck`, `VersionCheck::is_due`, `LatestRelease`; `prefs/src/version_check/tests.rs` |
| Viewport and navigation settings | `prefs/src/config.rs` | `ViewportConfig`, `Binding`, `NavigationPreset` |
| Colours and gradients of the viewport | `prefs/src/theme.rs` | `Theme`, `Background`, `Rgba`, `Stop` — the chrome's own colours are `app/src/ui/theme.rs` |
| Keyboard shortcuts | `prefs/src/shortcuts.rs` | `Shortcuts`, `Chord`, `Key`, `Modifier` |
| Toolbar | `prefs/src/toolbar.rs` | `ToolbarLayout`, `Item`, `Edge`, `GroupSize` |
| Where a toolbar entry may go: moved between two siblings or onto a group, never within itself, only a group at the root — out of its group too, so a command held by a tab stays there; where « Ajouter » puts a command; the commands the bar does not hold | `prefs/src/toolbar.rs` | `Landing`, `ToolbarLayout::move_to`, `insert`, `add`, `unnest`, `commands_outside`, `resize` |
| Which buttons a fresh installation shows | `prefs/src/toolbar/standard.rs` | `impl Default for ToolbarLayout` |

What they do: [`history.md`](../../history.md),
[`configuration.md`](../../configuration.md).
