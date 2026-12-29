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
| What someone else did since the model last saw the part, and whether it is felt where the model works | `mcp/src/changed_since.rs` | `since`, `Changed` |
| The same kept until it is told, for a file read again or a hold released | `mcp/src/session/untold.rs` | `takes_in`, `told_by`, `refuses_what_is_untold` |

## Between the session and the application

A hold is on the part shown, by the number of the server as its `Holder`: the
guard of `larissa_part` keeps the hand and the other models off it. The session
keeps it too, `Held`, and says it in `Question::Do` with `laid`, whether an
application had it already. `Answer::Done` says what is held afterwards.

As a command comes, `WhatEachKnows::hears` holds what the session says against
what is on the part shown, and there is nothing else to remember of a hold:

- not laid before, it was taken in the file: it is laid;
- laid before and not there any more, it was taken back, or went with the part it
  was on, closed since or in an application closed since. It is never laid again:
  the model is told, and holds again if it wants to.

It ends with `release`, with the step held, with « Reprendre », with « Arrêter »,
and with the server. One taken back by the user is said by `Answer::TakenBack` to
a command that changes the part, the one under way included, and by a note to one
that only looks; the session then holds nothing. It is told again until the
session says no more that it holds it, since the answer to a command called off
may be lost. Opening another part, or the same one again, lets go of
what is held.

What cannot be held on the part shown is said once too, by the same answer and
with its own reason, `HoldLost`: another model holds it, its step is gone, the
user is in it, the sketch open or its panel reopened, or the part was closed and
opened again. A command that only looks is refused with it as well, and is done
when given again. Either refusal says also what changed on the part since the model saw
it, `UnheldAndChanged`, so that the next command is not refused for that.

`Beside::seen` is the part as the model was last told of it. A change asked
after someone else's is refused once, `ChangedSince`, with a hold or without; the
session does the same in a file. What only looks is done, and says it in a note:
`changed_since`, or `changed_further_on` for what is after the step held. A
release is never refused and tells nothing: it hands what changed to the session
in a note, and the session refuses the next change with it, or notes it to the
next look.

The application keeps `seen` by server and by part, so that a part closed and
opened again is held against what the model knew. What a session did in the file
the application did not see: as the work comes to the screen, the first question
carries that file as the session left it, `known`, which becomes `seen`. The other
way round nothing is kept: a part that leaves the screen is read from its file
with nothing said of what the user did last.

## What the window does of it

- The pills are laid from the top down, each at the first place clear of the
  orientation cube and of what floats over the view: a panel, a bar or a pill that
  is to be avoided says where it is by `over_the_view::stands` as it is drawn.
- A pill for each model that holds something names the step it asked for, those
  it put in since left out, with « Reprendre ». The lines and the rows held, or
  rested on, read « réservé »: `KeptOff` is read once for all of them.
- A sketch open on the screen, or what rests on it, is not held: refused at once,
  `Busy::ReopeningAStep`, with no wait, since a sketch stays open for long.
- What opens a step to change it goes through `panels::carry_out`, which asks
  `PartDocument::may_be_opened` first. Everything else is refused by the part as
  it is recorded.
- A refusal is said in one place, `app/what_is_held.rs`, from `take_held_off`, at
  the end of each frame; the panel of the variables says its own and takes it.
  The code that asked for a change reads `was_held_off` to keep its panel open and
  to take nothing for recorded, a new sketch above all.
- Undoing, redoing, going back and compacting ask « Interrompre le modèle ? ». The
  question is on the `Ribbon`, as that of the compaction is, and commands wait
  under it. When two models stand in the way, it is asked for each in turn; when
  the model lets go meanwhile, it goes away and nothing is done.
- A step of the user's that a command leaves broken is said over the view, « Le
  modèle a cassé Extrusion 3 », until « Montrer », which shows them one at a
  time, or until it is built again or gone. It is worked out on the thread that
  computes, against the part before. What a model made is not said.

## What must not break

- With a step held, `attempt.document()` is the part as it stands just after it:
  names, places and the volume are of there. What is applied is applied to the
  whole. A command goes through `attempt.document()` to read and never keeps a
  place of the matter from one operation to the next.
- What changes a step that is not held is refused under a hold, in
  `Attempt::apply`, and so is a variable written again, renamed or deleted;
  adding one is not.
- Undo and redo under a hold never cross what the user did elsewhere.
- A command done never loses a hold, and one refused never changes one. A step
  that would join what is held and rests on what another model holds is refused
  before it lands, by `Held::may_be_held`, asked as it is tried and as it lands.
- What another model holds is refused by the same guard as the hand, read back
  with `take_held_off`.
- The version is in every report. It is in memory alone: a part read from its
  file by another session starts again.
