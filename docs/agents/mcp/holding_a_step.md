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
keeps it too, `Held`, and says it in `Question::Do`: an application that does not
know of it, the part just opened or the application started since, lays it on
the part. `Answer::Done` says what is held afterwards.

It ends with `release`, with the step held, with « Reprendre », with « Arrêter »,
and with the server. One taken back by the user is said once, by
`Answer::TakenBack` to a command that changes the part, the one under way
included, and by a note to one that only looks; the session then holds nothing.
Opening another part, or the same one again, lets go of it.

What cannot be held on the part shown is said once too, by the same answer and
with its own reason, `HoldLost`: another model holds it, its step is gone, the
user is in the sketch, or the part was closed and opened again. That last one
never comes back by itself. A command that only looks is refused with it as well,
and is done when given again.

`Beside::seen` is the part as the model was last told of it. A change asked
after someone else's is refused once, `ChangedSince`, with a hold or without; the
session does the same in a file. A release is never refused and tells nothing: it
hands what changed to the session in a note, and the session refuses the next
change with it.

## What the window does of it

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
- What another model holds is refused by the same guard as the hand, read back
  with `take_held_off`.
- The version is in every report. It is in memory alone: a part read from its
  file by another session starts again.
