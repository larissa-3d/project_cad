# Beside the running application

Back to [larissa_mcp](README.md).

A part is worked on where it is open: on the screen of the running application
when it shows it, in its file otherwise. The crate holds both sides of that
conversation and the port between them; `larissa_app` holds what carries it, and
what the window does with it.

| What one is after | File | Way in |
| --- | --- | --- |
| The application's side: a command done on the part it shows, lent, the new part handed back | `mcp/src/on_the_screen.rs` | `carry_out_on_the_screen`, `Beside`, `Done` |
| The port to a running application, what its screen last showed, whether the user stopped the model, and why it does not serve | `mcp/src/application.rs` | `RunningApplication`, `NoAnswer`, `Busy`, `Unanswered` |
| What the two say to one another, a line of JSON each | `mcp/src/messages.rs`, `mcp/src/base64.rs` | `Question`, `Answer`, `PartOnScreen` |
| What the user selected, and the name `selected`, replaced by the names of what is before a command is carried out | `mcp/src/selection.rs`, `mcp/src/command/selecting.rs` | `Selected`, `named_in`, `NotSelected`, `ReadSelection` |
| The same things in the part as it is now, or gone | `mcp/src/selection/since.rs` | `Selected::as_of` |
| What the user undid, refused when it is done again; the refusals counted in a row, and the block at the third | `mcp/src/not_again.rs` | `NotAgain`, `RefusedInARow`, `is_not_done_again`, over `PartDocument::does_again` |
| Which refusals are of the model's own doing, every one named | `mcp/src/its_own_doing.rs` | `is_its_own_doing` |
| The application asked just before the bytes are written | `mcp/src/called_off.rs` | `OnceLet` |

In the application:

| What one is after | File | Way in |
| --- | --- | --- |
| The way between the two processes: a Unix socket in a folder of the user's, a named pipe on Windows | `app/src/adapters/local_socket.rs`, `local_socket/` | `Address`, `listen`, `TheApplication` |
| What the window hears, and how it answers | `app/src/ports/models.rs` | `Heard`, `Said`, `Reply` |
| The commands given: tried on a copy, waiting for the hand, put on the screen | `app/src/models_at_work.rs` | `ModelsAtWork::carry_on`, `look_again` |
| What is answered with no frame of the window: what is open, a command called off, a stop, a window held by a dialog | `app/src/models_at_work/callers.rs` | `Callers::hear`, `watch` |
| The threads that compute, one for the changes and one for what only looks | `app/src/models_at_work/computing.rs` | `Computing::takes`, `has_room_for` |
| What a command made, landing on the part it was tried on | `app/src/models_at_work/landing.rs` | `ModelsAtWork::land` |
| A change refused on the part shown: counted, and what the user undid kept for them to allow | `app/src/models_at_work/refusing.rs`, `callers/refused.rs` | `ModelsAtWork::refuses`, `allow_again`, `say_why_they_are_blocked`, `Why`, `Callers::counts`, `blocked` |
| What the user took back from each model, and what is held on the part shown against what its session says as a command comes | `app/src/models_at_work/what_they_hold.rs` | `WhatTheyHold::hears`, `takes_back`, `open_under` |
| What is held given back to the user | `app/src/models_at_work/taking_back.rs` | `ModelsAtWork::take_back` |
| The steps of the user's a model broke, until they are looked at, built again or gone | `app/src/models_at_work/broken_by_a_model.rs` | `broken_between`, `BrokenByAModel` |
| What was selected as a command came | `app/src/models_at_work/selected_as_it_came.rs` | `SelectedAsItCame` |
| The same, from the application's frame | `app/src/app/models_beside.rs` | `CaoApp::be_reached_at`, `wait_for_the_hand_at_most`, `wait_for_the_window_at_most` |
| What the user is in the middle of | `app/src/screens/busy.rs` | `busy` |
| What the user selected last | `app/src/screens/selected_by_hand.rs` | `SelectedByHand::follow`, `last` |
| The part a command made put in the place of the one shown, whose holds it takes over | `app/src/commands/landing.rs` | `land`, `follow_the_history`, which Undo calls too |
| The pills, and what their buttons ask | `app/src/screens/model_pill/`, `app/src/models_at_work/pills.rs` | `pills`, `Asks`, `room_for`, `show_the_pills` |
| Where what floats over the view stands, for the pills to keep clear of it | `app/src/ui/over_the_view.rs` | `stands`, `all` |
| The question before a model is interrupted | `app/src/screens/interruption/`, `app/src/screens/ribbon/questions.rs` | `Interruption`, `asks_to_interrupt` |
| The holds against the gestures of a frame: the pills, the answer, the refusal said | `app/src/app/what_is_held.rs` | `settle` |
| What a model wants to do again, and why one is blocked, in words | `app/src/wording/refused.rs` | `wants_again`, `blocked`, `undone` |
| The names of what is held, and the sentences about it | `app/src/wording/hold.rs` | `what`, `refused`, `broke` |

## How a command reaches the screen

- It is heard by the thread of its server and taken at the top of a frame, in
  `App::logic`, which runs with the window hidden too. It is carried out on a
  copy of the part, away from the window: the changes one at a time on one
  thread, what only looks on another.
- It is answered once, by whoever comes first: the window, the client that calls
  it off, the user who stops it, the watch on a dialog. The window takes the way
  to answer before it puts a part on the screen, so nothing lands of a command
  that was refused.
- One called off computes to its end, since nothing cuts it short, and its result
  is thrown away; a new thread takes over at once. Eight are computed at a time
  at most, those left behind included; what comes past them waits for one to end.
- One that changes the part waits until the user is in the middle of nothing,
  20 seconds at most, before it is tried and again before it lands. The wait is
  on the clock and draws no frame. What only looks, and an export, never waits.
- When the user changed the part meanwhile, it is tried again on the part as it
  is now, three times in all, then refused. A model that was told of the part
  before is then refused once with what changed, whether it holds something or
  not, and so is a command whose wait ended on a change; given again, it is done.
- The file is written before the answer goes. When it cannot be, the change
  stays on the screen, the report notes `not_saved` with the reason, and the
  application tries again at its next frames.
- A dialog of the system's holds the window, and no frame is drawn. What is open
  is told all the same, as the last frame left it, so that work on another file
  goes on; a command on the part shown is refused after 20 seconds, `InADialog`.
  A window at rest draws no frame either: the watch wakes it halfway, and only
  one that does not come is taken for held.
- In a file, what is there is compared whole, byte for byte, with what the
  session last read or wrote, just before the write. When it differs, be it by the
  eye of a section, the command is done again on the part read afresh, three times
  in all, and refused as any change is when a step differs. A picture is left out.
- The pill is there from the first command of a server until that server ends.
  « Arrêter » refuses the command under way and every change after it, until
  « Laisser continuer ».
- A stop is of the session, which says it in `Question::Open`. An application
  started since shows it at once. One that knows the server goes by what the user
  did there last, since the session learns of « Laisser continuer » only from the
  answer.

## What the user undid, and three refusals

A command that does again what the user undid of a model's work is refused, the
refusal carrying the number of what was undone (`NotAgain::Undone`; what is the same
is told in [`history.md`](../../history.md#what-the-user-undid-is-not-done-again-by-a-model)).

- The window says it, « Le modèle veut refaire 4. Cercle », the last asked taking
  the place of the one before. « Autoriser » lets any model do it, does nothing by
  itself and writes nothing: the model sends its command again. « Ignorer » puts the
  message aside. It goes too once the user puts the thing back or the part closes.
  Allowed while the same command is being computed, it is computed again with the
  leave and done: nothing is counted.
- Known limit: the command is compared as it is written, not by what it comes to. An
  extrusion by `h` undone is refused still once `h` is changed, and one by what `h`
  was worth is let through. A wrong refusal costs the user one click on
  « Autoriser ».
- In a file with no application nobody can allow it: the sentence says to ask the
  user, in the application with the part open.

Three refusals in a row block the model (`RefusedInARow`). The second warns of it;
the third says, after its reason, that the model is blocked and to ask the user.

- A refusal of a command that would change the part counts when it is of the model's
  own doing (`its_own_doing.rs`, which names every refusal, for a new one to be
  placed by hand). It is not when the user is busy or in the sketch, the part
  changed, what was held is taken back or lost, the command is called off, the
  application does not answer, the disk or the file fails, or on a bug. A change
  done starts the count again. What only looks, `hold` and `release` do neither.
- What it did stays, what it held is let go, and it may only look, as after
  « Arrêter ». The next command that reaches the window tells it that it held
  something as it was blocked (`HoldLost::Blocked`), not that the user took it back.
- The pill says why the last was refused: the line undone, the step another holds, or
  one sentence for the rest. The words are those of that moment, and stay when the
  part closes or another is opened. A pill too long for the view goes on two lines.
- « Laisser continuer » lets it go on, the count at nought. So does « Autoriser »
  when that is what blocked it, which lifts no stop of the user's.
- The window counts for each server, the session for its files, and neither knows of
  the other: a session blocked on a file works on the part once the application
  shows it, and is blocked still once it does not. Nothing lifts that but another
  session.

## What `selected` means

The last thing selected by hand: what « Mesurer » was clicked on, the edges
chosen for a fillet or a chamfer, what is taken in a sketch, the row lit in the
panel. It outlives its tool, and ends when the part changes. An area lit in the
panel has no case in `Selection`: a command given `selected` is then refused,
saying that nothing is selected.

With a step held, it is the same thing in the part as it stands there; one made
after the step held is refused, saying so.

It is taken when the command comes, and kept while it waits or is done again. A
face or a line goes by a number that another may bear after an undo: what was
selected is looked for again in the operations that gave the numbers, and is
`Gone` unless they are all still there with nothing in between.

## A session that opened nothing

With nothing opened or created in the session, a command that needs a part takes
the one on the screen, as `open_part` with no path would: `read_selection` may be
the first call. A part the session opened or created stays its own, whatever the
screen shows later. With the application running and nothing on its screen, the
command is refused, saying so; with no application, it says that no part is open.
`list_parts` marks the part on the screen with `on_screen: true`, and lists it
even when it is in another folder.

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
  conversation, and no other. A line holds 256 MB at most, pictures and exports
  included. An answer past it becomes a refusal, which does not claim that
  nothing was done; a question past it is not said.
- What is open is answered within 5 seconds, and so is a command called off; past
  them the application is said not to answer, and nothing is written.
- `Question::Open` is asked before each command, and again before anything is
  written: a change, an export, a new part, a thumbnail. It is asked last, the
  bytes built and read back. A part the application opened meanwhile is not
  written; its command is given to the application.
- A part is told as open just before its file is read. What is left is the moment
  between the answer and the write: a part opened right then is read as it was,
  and the window's next save writes over what the model did. Nothing is computed
  in that moment, and the two processes hold no lock against it.
- What the application did not answer to is not done again when it may have
  changed the part: the refusal says that it is not known. What only looks, and
  an export, is done on the file.
- Of a part on the screen the session keeps only what it was told, a light list
  and never the part. Once the part is there no more its file is read, and held
  against that list ([how](holding_a_step.md)).
- Stopped by the user, a session changes and writes nothing more, thumbnails
  included, and answers what only looks. The application going away does not
  lift it.
- `selected` is a name where a thing is named and nowhere else: a variable may be
  called so. It is read on the side of the screen. `change_edge_blend` finds the same edge in the part before the step,
  by what it is and not by its rank.
- `Question::Open` and `Answer::Open` are read by every build and keep their
  form: they are what tells two builds apart.
