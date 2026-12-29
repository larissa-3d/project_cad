# Beside the running application

Back to [larissa_mcp](README.md).

A part is worked on where it is open: on the screen of the running application
when it shows it, in its file otherwise. The crate holds both sides of that
conversation and the port between them; `larissa_app` holds what carries it, and
what the window does with it.

| What one is after | File | Way in |
| --- | --- | --- |
| The application's side: a command done on the part it shows, lent, the new part handed back | `mcp/src/on_the_screen.rs` | `carry_out_on_the_screen`, `Done` |
| The port to a running application, what its screen last showed, whether the user stopped the model, and why it does not serve | `mcp/src/application.rs` | `RunningApplication`, `NoAnswer`, `Busy`, `Unanswered` |
| What the two say to one another, a line of JSON each | `mcp/src/messages.rs`, `mcp/src/base64.rs` | `Question`, `Answer`, `PartOnScreen` |
| What the user selected, and the name `selected`, replaced by the names of what is before a command is carried out | `mcp/src/selection.rs`, `mcp/src/command/selecting.rs` | `Selected`, `named_in`, `NotSelected`, `ReadSelection` |

In the application:

| What one is after | File | Way in |
| --- | --- | --- |
| The way between the two processes: a Unix socket in a folder of the user's, a named pipe on Windows | `app/src/adapters/local_socket.rs`, `local_socket/` | `Address`, `listen`, `TheApplication` |
| What the window hears, and how it answers | `app/src/ports/models.rs` | `Heard`, `Said`, `Reply` |
| The commands given: tried on a copy, waiting for the hand, put on the screen, stopped | `app/src/models_at_work.rs`, `models_at_work/` | `ModelsAtWork::carry_on`, `look_again`, `Computing` |
| The same, from the application's frame | `app/src/app/models_beside.rs` | `CaoApp::be_reached_at`, `wait_for_the_hand_at_most` |
| What the user is in the middle of | `app/src/screens/busy.rs` | `busy` |
| What the user selected last | `app/src/screens/selected_by_hand.rs` | `SelectedByHand::follow`, `last` |
| The part a command made put in the place of the one shown | `app/src/commands/landing.rs` | `land` |
| The pill, and its button | `app/src/screens/model_pill/` | `ModelPill`, `show` |

## How a command reaches the screen

- It is heard at the top of a frame, in `App::logic`, which runs with the window
  hidden too, and carried out on a copy of the part, on a thread of its own.
- One that changes the part waits until the user is in the middle of nothing,
  20 seconds at most, before it is tried and again before it lands. The wait is
  on the clock and draws no frame. What only looks, and an export, never waits.
- When the user changed the part meanwhile, it is tried again on the part as it
  is now, three times in all, then refused.
- The file is written before the answer goes.
- The pill is there from the first command of a server until that server ends.
  « Arrêter » refuses the command under way and every change after it, until
  « Laisser continuer ».

## What `selected` means

The last thing selected by hand: what « Mesurer » was clicked on, the edges
chosen for a fillet or a chamfer, what is taken in a sketch, the row lit in the
panel. It outlives its tool, and ends when the part changes. An area lit in the
panel has no case in `Selection`: a command given `selected` is then refused,
saying that nothing is selected.

## Who may talk to the application

The same user, on the same machine. On Unix the socket is in a folder closed to
the others. On Windows the pipe is open to its owner alone; its name can still be
taken first by somebody else, and a server does not check who holds it.

One application listens, the first one started. A second window says nothing of
it, and a model does not see the part it shows; it does not begin to listen when
the first is closed.

## What must not break

- With no server connected, no frame is asked for and nothing is followed but
  what the user selects.
- What lies on the wire is a line of JSON; one nobody reads ends that
  conversation, and no other.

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
