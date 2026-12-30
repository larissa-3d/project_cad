# Connecting Claude Code to the application

Back to [larissa_mcp](README.md).

The application serves a model itself: started with `--mcp`, it speaks the Model
Context Protocol over stdin and stdout and opens no window. Nothing else is
installed.

```sh
claude mcp add larissa -- <path>/larissa-3d --mcp
```

`<path>` is the folder of the binary, written whole: `target/debug` or
`target/release` of a checkout, `Larissa 3D.app/Contents/MacOS` for the
application on macOS. As written, the server is known in the folder the command
is run from; `--scope user` before `larissa` makes it known everywhere.
`claude mcp remove larissa` takes it out. Claude Code starts the server by
itself, and ends it with the session: after the binary is built again, a new
session is needed.

## What it can do

- Make a part, open one, and list those there are in the folder where the
  application keeps its parts or in another.
- Draw: every shape, dimension and rule of the sketch, trimming, splitting,
  rounded and chamfered corners, mirrors and patterns; move, turn, resize and
  erase what is drawn; name sizes with variables.
- Raise, turn and cut matter, round and chamfer edges, keep sections, draw on a
  face or on a section.
- Hold a step, `hold`, to work on it or put others in right after it while the
  user carries on further on, and give it back, `release`.
- Change an earlier step, undo, redo, go back to a step.
- Read all of it back, and measure it: `read_part` tells the whole part in one
  text.
- See it: `look_at_part` gives pictures from the front, the top, the side and
  three quarters, the names the commands take written on what is in sight. Named
  alone, a face or an edge is lit; given a sketch, its dimensions are drawn. This
  needs a graphics processor, the rest does not.
- Open a STEP or an STL file as a reference, make a part of a STEP file of one
  body, and write a part out as STEP or STL.

Each command is saved in the part's file at once, as a step of the same history
the application shows. A refused one changes nothing and says why; one cancelled
while it runs changes nothing either. The file takes the picture the library
shows when the model leaves the part, for another or at the end of the session.
The commands are listed by the server with what each takes; the table is in
`mcp/src/command.rs`.

## How the server ends

Once the client has closed the conversation, the command under way has 2 seconds
to finish, then is left there. When something is being drawn by then, whichever
command asked for it, the server waits up to 8 seconds more: the graphics library
crashes when the process ends under it (`wait_for_the_end`, in
`mcp/src/server.rs`). Past them it ends all the same, and the part goes without
its picture.

## What is left out

- What only shows: turning the camera freely, the views kept, what is hidden or
  seen through.
- The files looked after in the library: a part is not renamed, moved nor thrown
  away, and no folder is.
- Changing a reference, and making a part of an STL file or of a STEP file of
  several bodies.

`crates/app/tests/every_tool_has_its_command.rs` holds this list to the
application's own commands.

## Beside the open application

A part open in the application is worked on there: each command shows as it lands,
marked « modèle » in the history, and is saved. `open_part` with no path takes the
part on the screen, and `selected` names what the user selected in it. A command
waits for the gesture under way to end, and is refused while a dialog stays open.
While a model works a pill says so,
and its « Arrêter » button stops it, until « Laisser continuer » or a new
conversation, even when the application is closed meanwhile. While it holds a step
the pill names it, and « Reprendre » gives it back without stopping the model;
what it holds cannot be changed by hand until then. What was made stays:
« Annuler » takes back the user's last change, never the model's, and a click on a
line of the history goes back over both.

What the user undid of its work, a model does not do again: it is refused, the
window says what it wanted, and « Autoriser » lets it. Refused three times in a row,
it is stopped until « Laisser continuer ».

A part that is not on the screen is worked on in its file. Only the first
application started is reached: a part open in a second one is not to be given to
a model, since that window does not read its file again and its next save writes
over what the model did. The other way, a model finds that the file changed: a
command that changes the part does nothing once, reads the part again and says
what changed, and
one that only looks at it reads it again, answers and notes it.

How the two talk: [beside_the_application.md](beside_the_application.md).
