# Beside the running application

Back to [larissa_mcp](README.md).

A part is worked on where it is open: on the screen of the running application
when it shows it, in its file otherwise. The crate holds both sides of that
conversation and the port between them. No adapter carries it yet, so that the
server works as one beside which no application runs.

| What one is after | File | Way in |
| --- | --- | --- |
| The application's side: a command done on the part it shows, lent, the new part handed back | `mcp/src/on_the_screen.rs` | `carry_out_on_the_screen`, `Done` |
| The port to a running application, what its screen last showed, whether the user stopped the model, and why it does not serve | `mcp/src/application.rs` | `RunningApplication`, `NoAnswer`, `Busy`, `Unanswered` |
| What the two say to one another, a line of JSON each | `mcp/src/messages.rs`, `mcp/src/base64.rs` | `Question`, `Answer`, `PartOnScreen` |
| What the user selected, and the name `selected`, replaced by the names of what is before a command is carried out | `mcp/src/selection.rs`, `mcp/src/command/selecting.rs` | `Selected`, `named_in`, `NotSelected`, `ReadSelection` |

## What must not break

- `Question::Open` is asked before each command, and again before anything is
  written: a change, an export, a new part, a thumbnail. A part the application
  opened meanwhile is not written; its command is given to the application.
- What the application did not answer to is not done again when it may have
  changed the part: the refusal says that it is not known. What only looks, and
  an export, is done on the file.
- Nothing is kept of a part while it is on the screen. Once it is there no more
  its file is read again, with neither `ChangedOnDisk` nor a note.
- Stopped by the user, a session changes and writes nothing more, thumbnails
  included, and answers what only looks. The application going away does not
  lift it.
- `selected` is a name where a thing is named and nowhere else: a variable may be
  called so. It is read on the side of the screen, at the moment the command
  arrives. `change_edge_blend` finds the same edge in the part before the step,
  by what it is and not by its rank.
- `Question::Open` and `Answer::Open` are read by every build and keep their
  form: they are what tells two builds apart.
