# Driving the real window on a Mac

The windowless driver ([`the_driver.md`](the_driver.md)) does not see layout,
hover or feel, and a feature announced without being exercised is often
broken: a text replacement with no effect, a drag never tried, a mirrored top
view, dimensions laid on the shapes. Looking at the real window found each of
them at once. This page is how to drive it from a terminal, and what to
distrust. It is written for macOS, where the application is developed.

A change the user sees is looked at this way before it is handed over, as
[`open_a_task.md`](../procedures/open_a_task.md), *Closing*, asks.

## What it needs

The terminal that runs the session needs the macOS permissions **Screen
Recording** and **Accessibility**. Without the second, `osascript` answers
`-25211` ("not allowed assistive access"); it can also be refused for a few
minutes at the start of a session and then work, so retry in a loop before
concluding that it is missing.

## How

1. Build and start the application in the background: `./target/debug/cao &`.
   **Never `open ./target/debug/cao`**, which opens a Terminal.
2. Read the window's bounds with `osascript … position/size of window 1`, and
   capture only those with `screencapture -x -R "x,y,w,h"`. A Retina screen
   gives an image of twice the points. Compare two captures with
   `md5 -q before.png after.png`; crop as [`docs/render.md`](../../render.md)
   says.
3. Post mouse and keyboard events with a small Swift program over CoreGraphics,
   compiled in the scratchpad each time (`swiftc -O robot.swift -o robot`, a few
   seconds): `CGEventCreateMouseEvent` with **one shared `CGEventSource`**, or
   drags are not followed. For text, `CGEvent(keyboardEventSource:virtualKey:
   keyDown:)` with `keyboardSetUnicodeString` types the literal text whatever the
   keyboard layout.
4. Start the robot from the **real cursor position** (2026-11-04) (`CGEvent(source:
   nil)?.location`): otherwise an `up` sent in a new call releases at (0,0) and
   a selection box stays drawn.

## What does not work, and what looks broken but is not

- **`osascript` "System Events click at {x, y}" never reaches the egui canvas**,
  and it *looks* as if it did: it returns the name of an accessibility element
  (`group 1 of window CAO`) while the application received nothing. Only real
  CGEvents get through (several round trips lost on 2026-09-18). Its `keystroke`
  does work for the keyboard.
- **A click outside the window's bounds** (a `y` past `position.y + size.y`)
  gives the focus to the window below, once the terminal itself, whose content
  then showed in the next capture. Check every clicked point is strictly inside
  `{position, size}`.
- **The keyboard layout counts** (found on 2026-11-04, trying a contributor's pull
  requests). `CGEvent(virtualKey:)` sends a physical key
  position: on an AZERTY keyboard Cmd+Z is code 13 (6 is W), A is 12, Q is 0, W
  is 6, M is 41. A shortcut that "does nothing" under the robot is this first.
- **A field that does not take the keyboard under the robot is not necessarily
  a bug.** On #423 (2026-09-25) the cursor fields of the **rectangle** did not
  take simulated keystrokes (no focus ring, Tab went to "Accueil"), on the branch
  as on `main`, though the line's did; tried by hand, the rectangle takes the
  keyboard. Before announcing a focus bug seen only under CGEvent, present it as
  a possible artefact and ask for a manual check.
- **The ribbon fields (Height, Depth, variables) do not take the robot's
  unicode text**; `osascript … keystroke "40"` does, after Cmd+A (2026-11-05).
- **Reopening a recent part from the home screen shows its last state but does not
  edit it**: the tool buttons stay inert until "Modifier" is clicked under the
  sketch step in the History panel. In the same way, the "Ajout de matière (E)"
  button of the Extrusion tab stays greyed until the "Extruder l'esquisse : N"
  pastille under the tab bar is clicked; then `e` opens the panel. An inert
  button is a missing step, not a missed click.
- **Enter is "Terminer"** (2026-11-04): one Enter too many (a field left open, a field not yet
  shown) closes the sketch. Reopen it with "Modifier" in the history, then the
  Sketch tab.
- **In the isometric view, "Nouvelle esquisse" catches a base plane before the top
  face**: orbit first (Alt-drag downward) until the top is seen face on, hover,
  see the blue highlight, then click.
- Learned on 2026-11-05, showing #682 side by side on a branch and on `main`:
  the isometric trap above, the ribbon fields above, and the rest of this item.
  Mouse wheel pans, Cmd-wheel zooms (**one line at a time**: three lines is ×4),
  Alt-drag orbits. A cut sketched on a face leaves the matter by default: tick
  "Sens inverse". The height of an extrusion already made is not rewritten: a
  variable must exist before the extrusion that uses it.
- To make saving fail and see the error, `chmod a-w ~/Documents/CAO` did not
  work (cause not found); replacing the folder with a file did (`mv CAO CAO.away
  && touch CAO`, put back by a `trap … EXIT`).

## No window, or a window that does not come

- **The window takes seconds to appear in debug.** A loop of `osascript` calls
  with no pause returns `-1719` ("invalid index") and gives up too early (#726,
  2026-11-08). Wait, half a second between tries, and check through CoreGraphics
  rather than System Events: a small Swift program calling
  `CGWindowListCopyWindowInfo([.optionAll], …)` filtered on
  `kCGWindowOwnerName == "cao"` shows the window "CAO", its bounds and
  `isOnscreen`. Conclude it is absent only after that.
- **Launched from an agent's shell, the binary may run with no window**: on
  2026-09-23 a `./target/release/cao` (with and without `nohup`) ran, with no
  error output, while System Events answered `count of windows` = 0 and the next
  call fell to `-25211`. Together those two symptoms mean "I cannot drive or
  capture", not "the application is broken". On 2026-09-25 (#422), at night, with
  the session locked, neither a direct launch nor `open -a Terminal
  target/release/cao` gave a window, and the second leaves a Terminal window on the
  desktop: do not repeat it. On 2026-10-10 the window came on the first launch,
  not on the three after `pkill -x cao`, then again on the fifth an hour later;
  the cause is not the `pkill`. Do not insist beyond two or three tries: ask the
  human to start the application themselves (`cargo run -p larissa_app
  --release`), which puts it in their own graphical session.
- **Do not fall back on a full-screen `screencapture`**: without the window's bounds
  the capture takes the whole desktop, mail and notes included, instead of the
  application alone. Unless a human asked for the screen, which is then given
  ([`open_a_task.md`](../procedures/open_a_task.md)).
- **The session can lock between two bursts of clicks.** Test
  `CGSSessionScreenIsLocked` in `CGSessionCopyCurrentDictionary()`; when it is 1,
  `screencapture` answers "could not create image from rect". On 2026-11-08
  (#727), a burst sent while locked clicked blind: "Nouvelle esquisse" landed on
  the Files list and opened a part (its contents intact, only its "recent" date
  moved). Check the lock **before each burst**, capture before clicking on
  anything, and when locked, stop and wait for the human.
- **Quit** (#780, 2026-11-08) by `click menu item "Quit cao" of menu 1 of menu bar item 2 of menu bar
  1`, which works every time; `keystroke "q" using command down` sometimes fails
  and `quit app "cao"` does not close it (the process stays: `pkill -x cao`). Wait
  for the process to end (`pgrep -x cao`) before starting again: with two `cao`
  alive, System Events reads the window of the first.
- Also from #780: the green button is `AXFullScreenButton` (a click is full screen, Option-click
  zooms); `set position` and `set size of window 1` really move the native window.
  The configuration is in `~/Library/Application Support/dev.cao.cao/`
  (`settings.json`, `recents.json`, `window.json`).

## A before and after against `main`

A worktree of `main` with its own `CARGO_TARGET_DIR` ([`long_commands_and_worktrees.md`](../long_commands_and_worktrees.md),
*Worktrees and `target/`*), the same part redone click for click, then one image
side by side (a cropped CGImage, a small Swift program).

## Parts prepared for trying a pull request

To try kernel pull requests in the real window with no drawing by mouse
(#1105 to #1119, 2026-11-24): a throwaway worktree with `git merge` of the
branches, `cargo build -p larissa_app`, then a throwaway test in
`crates/app/tests/` that builds `PartDocument`s and `save`s them with
`DiskFiles` (models: `crates/part/tests/the_exact_kernel_turns_an_arc.rs`,
`crates/app/tests/a_reopened_blend_step_is_drawn_rebuilt.rs`). Copy the `.caopart` files into
`~/Documents/CAO`, refresh the list (the ↻ button), scroll, **double-click** (one
click only selects), "Recadrer" (F), orbit with Alt-drag.

- The robot's double-click must fit in about 300 ms: a CGEvent with
  `mouseEventClickState` 1 then 2, 30 ms between presses.
- In zsh `$(cd .. && pwd)` prints two lines, a path with a newline.
- **The list of recent files is capped at ten**: opening eleven parts pushes out
  the ones of the person whose list it is. Save
  `~/Library/Application Support/dev.cao.cao/recents.json` first and put it back
  after, then remove the prepared parts from `~/Documents/CAO`.
