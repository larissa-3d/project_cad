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

It ends with `release`, with the step held, with « Arrêter », and with the
server. One taken back by the user is said once, by `Answer::TakenBack` to a
command that changes the part and by a note to one that only looks; the session
then holds nothing. Opening another part lets go of it.

`Beside::seen` is the part as the model was last told of it. A change asked
after someone else's is refused once, `ChangedSince`; the session does the same
in a file. The application gives it for a model that holds something and for no
other: without a hold, a command that waited for the hand goes through as before.
A release is never refused and tells nothing: it hands what changed to the
session in a note, and the session refuses the next change with it.

What the window says of a hold is still to come: a gesture that a hold refuses
does nothing, without a word.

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
