# A step held, and the version of the part

Back to [larissa_mcp](README.md).

`hold` keeps a step, or the whole part, for one model until `release`: nobody
else changes it nor what it rests on, and the work goes on right after it, on the
part as it stands there. What holds the hand off is in `larissa_part`, and why is
in [`history.md`](../../history.md).

| What one is after | File | Way in |
| --- | --- | --- |
| A step held and given back | `mcp/src/command/holding.rs` | `Hold`, `Release` |
| What a model holds: the step asked and those it put in since, what that rests on, where the work goes on | `mcp/src/held.rs` | `Held::of`, `laid_on`, `works_after`, `where_it_works` |
| Why nothing is held, or what a hold refuses, a sentence for each case | `mcp/src/not_held.rs` | `Unheld` |
| The part given to what only looks: whole, and as it stands where the model works | `mcp/src/part_read.rs` | `PartRead` |
| The part as the model was last told of it, one entry for each thing done, and what changed since | `mcp/src/part_told.rs` | `PartTold::of`, `since`, `with_what_changed` |
| What the session knows and says with every command: what is held, whether a screen had it, what was told, of each part it worked on; the releases no window heard | `mcp/src/session/known.rs` | `Known::hears`, `ended`, `since`, `as_it_opens`; `Session::goes_to`, `news_of_the_screen`, `gives_back_what_it_owes` |

## Between the session and the application

The session alone keeps what the model knows, `Known`, and says it with every
command, in `Question::Do`: what is held, `laid`, whether a window had that hold
already, and `told`, the part as the model was last told of it. Whoever carries
the command out, the window or the session itself in a file, holds that against
the part as it is. The answer brings what is known from then on, and the session
takes it only as it hears the answer: one that is lost leaves it as it was, and
what changed is told by the next.

### What changed

`PartTold` has one entry for each thing done: its number, its line, a digest of
all it holds, and whether it is undone. The number, the digest and the undone
mark are compared, never the line, which only names the step and may change with
a later one. `here` is a digest of the part through where the model works, the
variables and the scale included: when it is the same, what changed is further
on. An import and the file of another program have a digest of their body, kept
once worked out.

- A change asked after someone else's is refused once, `ChangedSince`, with a
  hold or without. What is after the step held is only noted, once it is done,
  `changed_further_on`.
- What only looks is done, with the same in a note on the screen, `changed_since`,
  and with `read_again` in a file.
- A release is never refused and tells nothing: it hands back the list it came
  with, and the next command is held against it.
- What the user took back is told `undone:`, and when some of that task was kept,
  each step left of it `kept:`, once, after the rest.
- A drawing made then undone is a change. A file written again with the same
  steps is none. A change of the model's own whose answer was lost is told once.
- What was told is kept for each part for as long as the session lasts, by its
  file and, for an STL, its unit. `open_part` on one it knew carries the change
  in a note, `changed_since`, in a file too, and that counts as told. For the
  part on the screen the window alone knows: the session has it look, and only
  when something was told before. A window that does not answer keeps nobody from
  opening the part, and the next command tells it.

### What is held

A hold is on the part shown, by the number of the server as its `Holder`: the
guard of `larissa_part` keeps the hand and the other models off it. It lives with
the part on that screen, and is never laid twice nor taken to the file.
`WhatTheyHold::hears` holds what the session says against the part shown:

- not laid before, it was taken in the file: it is laid. It counts as laid as
  soon as the window took the command, whatever the answer; one called off before
  that is answered `NotOpen` with `laid: false`;
- laid before and not there any more, it was taken back, or went with the part it
  was on, closed since or in an application closed since.

It ends with `release`, with the step held, with « Reprendre », with « Arrêter »,
with a third refusal in a row, with the part closed and with the server. The model is refused once with the
reason, a command that only looks too, and may hold again: `TakenBack` when the
user took it back, `HoldLost` otherwise. After « Reprendre » alone, what only
looks is done with a note, `taken_back`. `open_part` on the same part is done, and
its note `hold_ended` says the same as the refusal would. The refusal says also what changed since
the model was told, `UnheldAndChanged`, so that the next command is not refused
for that. The window remembers only what was taken back, until the session says no
more that it holds it, since the answer to a command called off may be lost.

What « Arrêter » refuses, `Refusal::Stopped`, does not say that the hold is over
and does not count as telling it: the first command let through after it does.
The window refuses that one, in `WhatTheyHold::hears`; for a hold taken in a file,
which no window has, the session keeps that it was stopped and refuses it itself.

A session that goes to another part releases what it held on the screen. When no
window hears the release, under a dialog of the system's for instance, it is
owed: the session gives it again with each command, whatever the part, until it
is heard or the part has left the screen. While it is owed on the open part, a
command there is refused as the release is.

A part that leaves the screen is worked on in its file: the session is refused
once if it held something there, and is told what the user did last like any other
change.

## What the window does of it

- The pills are laid from the top down, each at the first place clear of the
  orientation cube and of what floats over the view: a panel, a bar or a pill that
  is to be avoided says where it is by `over_the_view::stands` as it is drawn.
- Buttons are never cut: a sentence too long for the view is, the whole of it on
  hover. In a view too low, the pills after the last that finds room are not
  drawn, what is held coming first and what was broken last.
- A pill for each model that holds something names the step it asked for, those
  it put in since left out, with « Reprendre ». The lines and the rows held, or
  rested on, read « réservé »: `KeptOff` is read once for all of them.
- A sketch open on the screen, or what rests on it, is not held: refused at once,
  `Busy::ReopeningAStep`, with no wait, since a sketch stays open for long. A new
  step that would join what is held and rests on it is refused by
  `Refusal::the_user_is_in`, which names the sketch.
- What opens a step to change it goes through `panels::carry_out`, which asks
  `PartDocument::may_be_opened` first. Everything else is refused by the part as
  it is recorded.
- A refusal is said in one place, `app/what_is_held.rs`, from `take_held_off`, at
  the end of each frame; the panel of the variables says its own and takes it.
  The code that asked for a change reads `was_held_off` to keep its panel open and
  to take nothing for recorded, a new sketch above all.
- Undoing, redoing and going back ask « Interrompre le modèle ? ». The question
  is on the `Ribbon`, and commands wait under it. When two models stand in the
  way, it is asked for each in turn; when the model lets go meanwhile, it goes
  away and nothing is done.
- A step of the user's that a command leaves broken is said over the view, « Le
  modèle a cassé Extrusion 3 », two named at most and the others counted, until « Montrer », which shows them one at a
  time, or until it is built again or gone. It is worked out on the thread that
  computes, against the part before. What a model made is not said.

## What must not break

- With no server connected, no digest is worked out. The digests are the same in
  both processes, which are one build, and for an operation read back from its
  file; they are written nowhere but on the wire.
- With a step held, `attempt.document()` is the part as it stands just after it:
  names, places and the volume are of there. What is applied is applied to the
  whole. A command goes through `attempt.document()` to read and never keeps a
  place of the matter from one operation to the next.
- What changes a step that is not held is refused under a hold, in
  `Attempt::apply`, and so is a variable written again, renamed or deleted;
  adding one is not.
- `undo` and `redo` go over the model's own work, wherever it stands, and under a
  hold over what it did since alone (#1436): `Attempt::undo`, `redo`. What the user
  took back with « Tout annuler » or « Annuler le reste » is not done
  again, nor what the model had undone of that task before, until it is put back.
  `go_back_to_step` crosses all that comes after the step, so it is refused,
  naming the line, over anything the user did or undid: `Attempt::go_to`. Nor is it
  done again by the command that did it ([more](beside_the_application.md#what-the-user-undid-and-three-refusals)).
- What is done under a hold is one task of the history, one block on the user's
  screen. The hold carries it, so a hold is laid again without being released:
  on the screen in `ModelsAtWork::land`, in the file by `OnDisk::holds`, which lays
  what the session holds before each change.
- A command done never loses a hold, and one refused never changes one. A step
  that would join what is held and rests on what another model holds is refused
  before it lands, by `Held::may_be_held`, asked as it is tried and as it lands.
- What another model holds is refused by the same guard as the hand, read back
  with `take_held_off`.
- The version is in every report. It is in memory alone: a part read from its
  file by another session starts again.
