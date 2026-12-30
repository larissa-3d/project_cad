# History, undo and the file format

See also: [sketch](sketch.md) · [architecture](ARCHITECTURE.md)

## The principle: a part is its list of operations

The geometry of a part is **not** stored. What is stored is the run of
operations that produced it: "sketch on the XY plane", "trait from A to B",
"dimension of 100 mm". The geometry is rebuilt by replaying that list.

That choice makes three functions identical, instead of three separate
mechanisms that would end up contradicting each other:

| What the user does | What happens |
| --- | --- |
| Undo | The last thing they did is marked out of effect |
| Redo | The first thing they undid is in effect again |
| Click a step of the history | Everything shown after it is out, everything before it in effect |

In all three cases the part is then rebuilt from the beginning. There is
therefore no way for the display and the history to diverge.

A test checks explicitly that applying an operation live gives the same result
as replaying it: without which a drawing could change its look from the mere
fact of closing and reopening the part.

A dimension carries **where its annotation sits** in the same operation.
Placing a dimension is one single gesture of the user; reading "Dimension
60 mm" then "Dimension moved" at every click would have said nothing more. A
later move, with the mouse, stays an operation of its own.

A selection deleted as a block is likewise **one single operation**, with the
list of what goes — traits, dimensions and constraints together. One step per
element would have wanted as many undos as elements to take back a single
gesture. It is the only deletion: there is no separate operation to erase just
one.

And a corner dropped on another carries the joining in the step that moved it.
Recording the two apart left one undo taking back the joining alone: the corner
stayed where it had been dropped, the drawing read closed and was not, and its
area was gone until a second undo. Joining two corners by clicking them is
still a step of its own — that gesture has no drag in it.

## What is out of effect, and the abandoned branch

The history keeps every operation, and which are out of effect. With one hand at
work these are always the last ones: they wait to be redone. They are **saved in
the file**, so the redo survives closing the program.

Drawing something new after an undo erases that tail: the part has taken
another direction, and keeping the old branch would leave a redo that no longer
follows from what is on screen.

## Each undoes their own

A user and a model work on one list, and each undoes and redoes what they did
themselves, wherever it stands (#1436). `History` marks each operation out of
effect with who undid it (`history/marks.rs`); whose copy it is, `Author`, is a
model's from `copy_to_work_on_as` to `take_holds_of`, and is no part of the file.

- **Undo** takes out the author's last operation in effect, **redo** brings back
  the first that author undid. An import is never undone.
- **A click on a line** crosses both. All that is shown after it is out, undone by
  who clicked; all that was undone before is in effect again. One on the line the
  part stands at changes nothing.
- **Recording** drops the author's own undone operations from the end of the
  list. One that cannot leave, since something stands after it, stays out for
  good, and so does a model's that the user undid: neither is redone nor brought
  back by a click. The user's then has no line, the model's keeps its own. What
  the other undid can still be redone.

A variable whose name another took since is not brought back, and « Rétablir »
says so once hovered. What redo does next is worked out once for each thing done,
not at every frame. In the panel a line undone for good is struck through: a click
on it does not bring it back.

### A model's task is one block

What a model does from the moment it holds a step to its release is one *task*
(`history/tasks.rs`), and so is what it does in a row under no hold, until the user
does something or takes that task back. Taking the same hold again without letting
go of it goes on with the same task. A task is named by the number of its first
operation. Under a hold, a model's undo and redo stay within the task of that hold.

- **The list** shows a task as one block (`history/listed.rs`), right after the
  lines of the step held, or where it was begun when none was. The numbers stay
  those of the order things were done in. With no task the list is `lines` itself.
- **A click on a line** leaves in effect what is *shown* down to it
  (`PartDocument::stand_after`), blocks included.
- **« Tout annuler »** takes the whole task out (`document/taking_back.rs`), and only
  « Remettre » brings it back, whole: not the user's redo, nor a click, nor the
  model. Nor does what had been undone of the task before that, marked so
  (`Out::UndoneBefore`): put back, the task is as it was, and that can be redone again.
  Some of the task kept, the model undoes and redoes that as ever. Putting back is
  refused while another variable has the name of one of the task's.
- **A line kept** stays with all it cannot hold without (`needed_by` in
  `document/standing_on.rs`): what laid or made what it names, all the way down,
  through the user's work too; and for matter, all that was done in the drawing it
  is raised from. What has no line, a section say, goes with the line before it
  (`document/keeping.rs`).
- **What rests on something** (`resting_on`) names a thing it laid
  (`replay/laid_by.rs`), or would no longer hold without it. The second is only seen
  by rebuilding the part without it: a corner cut on the user's own line names
  nothing of the model's line that makes it. What is done to the rest of what it
  names, an erase or a move of several, rests on none of it. What keeps a step so
  broken is what the task did in its drawing, then the task's steps of matter, then
  all of the task.
- **With something resting on what would go**, `take_back` refuses and names it, and
  the application asks: keep what that needs too, take back all the same
  (`take_back_all_the_same`: it is said broken until the task is put back), or do
  nothing.
- What a model holds is not moved: the user is asked first.

### What the user undid is not done again by a model

A model that sends again what the user took out of its work is refused (#1371),
however it went: undone by a click, with its task, line by line, or undone and gone
on from since. What the model undid itself, or the user put back, is not asked.

- **The same** is judged on what was just recorded (`history/done_again.rs`): the
  operation, read by the things it names and not by their ranks, equals one of the
  model's that is out. Sizes are compared as written, a millimetre aside is
  another. A drawing is the same when it is the same sketch or one laid at the same
  place; opening a sketch is never refused. Nothing is replayed for it, and nothing
  is looked at while the user took out nothing of a model's.
- **A known limit**: a formula is compared as written too, not by what it is worth.
  An extrusion by `h` undone, then `h` changed, is still refused, and one by what `h`
  was worth goes through. A wrong refusal costs the user one click on « Autoriser ».
- **Allowed** by the user, it goes through (`document/doing_again.rs`): the number
  of what was undone is kept beside the holds, in memory alone, until it is put back
  or the part closes. Done again then undone again, it is refused again.
- **Not known**: what the user erased by hand; what stands on a drawing other than
  the first, by the things it names there; and a drawing opened on its cached
  geometry is read by its ranks as they are.

What is out is in one place, `out`, with why: undone, and by whom; gone for good, said apart for a
model's work the user undid; or taken back with its task. How many operations are `applied` is worked out of it as
the file is written.

A size, a rule or a move set on something erased since is said broken rather than
done to nothing (`broken.rs`): so reads what a redone erase leaves.

### What a name was recorded under

An operation names what others laid by a rank: a point, a line, a face, an edge by
its faces. That rank is kept as it was recorded, in memory and in the file. It
counts what the operations then in effect had laid, so two things make it another
thing's: undoing out of order, which changes which they are, and a change of an
earlier step (#1435), which has one of them lay another number. A hole added to the
first sketch gives the block raised from it one more face, and every face of the
steps after it goes up by one.

So a name is read as a thing: **the operation that laid it, and the how-manieth it
laid**. The replay finds the rank that thing has now (`replay/reading.rs`). To do
so it needs the *layout* the name was recorded under: what was out of effect, and
how many things each other operation had laid (`history/layouts.rs`). A layout is
said only where it is not what the history gives of itself: where what was out of
effect then is not what is out before the operation now, or where the rank, counted
among what each lays now, would be of another thing. Operations recorded under one
layout share it. With neither, none is said and nothing is translated: a hole no
name feels says nothing, nor does one undone since.

How many things each had laid is read once on the part as it stands before the
change, the undo or the redo. The part is then rebuilt with every name read through
that, and what it lays now is held against it to tell which names need a layout
(`history/settling.rs`). So a change rebuilds the part once, however many names stand
on it. What that part cannot tell is replayed (`history/counting.rs`): the whole of
it once, for a part just opened on its cached geometry; or as far as the operation,
the drawings alone where it names elements, for one redone after what it was
recorded with went out or was changed.

What is out lays nothing. Sketches, sections and variables are ranked among all
that were made rather than among what is laid, so their ranks never move: one out
of effect keeps its own, with nothing there (`PartDocument::has_sketch`).

A thing not there names nothing, and **never another thing instead**:

- what lays nothing — an erase, a move of several, a cut taken off — is done to
  what is left, and does nothing once none is, its drawing gone included: it is not
  said broken;
- what lays something — a mirror, a pattern, a fillet, a split, a blend — or needs
  the one thing it names waits whole, is said broken, and is done again once the
  thing is back. A gesture waits as one. A blend is still handed to the kernel, which
  declines it, so that its row says why;
- a drawing on a face or a section that is gone stays on its plane, adrift;
- a change of a step of matter that cannot be read is said broken, and the step
  stands as the change before it had it.

An operation that lays another number of things than it did is taken at its word:
the third is the third it lays now, and is not there if it lays two. Which is the
third may change inside the step whose own outline changes (#1443). A name that had
moved before #1435, in a part already saved so, is not put back; the part taken back
to before the change that moved it has it right again, whatever was done between,
and keeps it from there on: what nothing done since moves is read as it was recorded,
and what was said or remembered of it is forgotten.

A model and the panel are told of an operation under the ranks things have now
(`PartDocument::read_as`, `raised_as`).

## A step put in among the others

A step made while the part is read to an earlier key step goes in after that
one, and the later steps replay on top. A fillet or a chamfer does as a sketch or
an extrusion does (#1370), though it is no key step: it stands on the key step
before it. So a part read through a key step shows the blends standing on it, and
what is put in next goes after them. A blend the kernel declines there records
nothing; a later step that loses its edge stays, and is said broken.

Its operation is still the last in the list, so undo takes it back first.

## What a model holds, and the part's version

A model holds a step while it works on it, or the whole part. The hold covers the
step and all it rests on: its sketch, the section under that sketch, the
variables under their sizes, and every step of matter before a step laid on a
face or an edge, which does not say which of them shaped it. What the model puts
in after the step it holds joins it, and is held with it.

What would change a held step by hand is refused whole, in `larissa_part` and
before anything is done:

- a stroke, a change, a variable, a section's eye, a deletion;
- matter put in under a held step laid on a face or an edge;
- an undo, a redo or a step back in the history, judged on every operation it
  would cross.

So is opening a held step to change it, which the application asks before it opens
anything. What goes back over a held step asks first whether to interrupt the
model.

A model works in a copy that carries every hold but its own, and the part that lands takes over
the holds of the one it replaces, but for a step that is gone.

The version of a part is a number that every change raises, undo and redo
included. It never goes down, so a part undone back to what it was is not taken
for the one it was.

Both are in memory alone. No file holds them, and they tell no two parts apart.

## The points, and why they are not recomputed

A "trait" operation does not keep two positions but two **references**: either
an existing point, or a point to be created at such a position.

That matters: snapping depends on the zoom at the moment of the click (10
pixels on screen are worth more or fewer millimetres depending on the
distance). Replaying the snapping later could therefore weld different points
and rebuild another drawing. The decision is taken once, at the click, and
kept.

The same goes for a shape pulled by hand. How far a side travelled
(`MoveSegment`) and how far round a shape turned (`TurnShape`, in radians) are
recorded with the step, the grid's pull already in; a point dragged records the
place it was taken to, turned onto the grid when its shape pivots. What the
drag may do — which point stays, which traits keep their direction — is read
again at the replay, off the same drawing the gesture was shown on: before the
drop lays its holds.

## The tree

The history folds at the bottom of the "Pièce" panel. Unfolded, it is one flat
list, one numbered line per operation, its detail under its name; a sketch and
a volume are named as their rows above name them. Undone steps stay listed,
dimmed, and the current one stands lit. Clicking a line puts the part back in
the state it was in just after that step; a sketch's line reopens it from its
menu. A line a command of a model made reads « modèle », and one a model keeps
the hand off « réservé ».

« Compacter l'historique », which rewrote the list as the steps that still
describe the part, was taken out by #1445; it would come back as a new feature.

What a model did in one task is folded under one title, « Modèle · 3 actions ». A
click unfolds it and selects it, another folds it. Folded, it reads « réservé » while
a model holds one of its steps, or the step it follows. Unfolded it offers « Tout
annuler » and « Remettre », and what it holds is set in from its title. While it is
selected, undo takes it back and redo puts it back; once nothing of it is left to
move, they are the user's own again. Escape, a click on the drawing, on a line or on
another block lets go of it, as does the history folded away or its panel shut; so
does anything the user records, by whatever door, an undo or a redo of their own, and
the rest of it taken back while some is kept. Nothing a model does lets go of it. With nothing of it in effect it is
dimmed.

Each of its lines in effect has a box. A line ticked is kept, and « Tout annuler » is
then « Annuler le reste », greyed once all of it is kept. What a ticked line needs is
ticked with it, its box not moving, and reads « nécessaire à l'étape 6 »; it is worked
out at the click, and again once the part changed, for all of them at once: that takes
a rebuild of the part, and another only while something kept is found broken without
what it does not name. Folding the block, the history or its panel forgets the ticks.

## Extrusion in the history

An extrusion is an operation like any other: it opens its own line in the tree,
and going back before it returns the part to the state of a drawing. The volume
is never stored — it is rebuilt by replaying the operations, exactly like the
geometry of the sketch.

The extruded area is remembered by **the position clicked** and not by its
rank, for the same reason as the points of a trait: a rank would move as soon
as another shape is drawn. See [extrusion.md](extrusion.md).

## Deleting takes nothing out of the list

A deletion is an operation like the others, and it **marks** what disappears
instead of removing it. Taking a trait out of the middle of the list would
shift the rank of every one after it, and each dimension recorded against those
ranks would then name another piece of the drawing — silently.

That is what allows undoing a deletion like any other step, and replaying it
identically. See [sketch.md](sketch.md).

## The file format

A `.lpart` is a **zip archive**, and no longer a single JSON object:

```
.lpart
├── part.json                     the identity of the part: id, name, dates,
│                                 schema version
├── geometry.json                 what replaying the design below came to, a
│                                 cache
├── picture.json                  how big the picture below is, when there is
│                                 one
├── picture.rgba                  a picture of the part, rows of pixels, four
│                                 bytes each
└── design/
    ├── history.json              the index: what each step is and what it
    │                             stands on, and which kept sections' eyes
    │                             were opened or shut by hand, and which
    │                             operations a model made
    ├── import-0/                 only in a part that stands on a STEP file
    │   ├── steps.json            the name that file had
    │   └── source.step           the file itself, byte for byte
    ├── sketch-0/steps.json       what was drawn on that sketch
    ├── extrusion-0/steps.json    how far it went, and which way
    ├── sketch-1/steps.json
    ├── section-0/steps.json      how far a kept section stands from its plane,
    │                             how each side is drawn, and what changed it
    └── variables.json            every change made to the part's variables,
                                  when it has any
```

The extension is `.lpart` and the schema version starts at 1. A file under any
other extension, or written by a later version than the one reading it, is
refused by name; the files of the development phase, under another extension,
are not read. `.lassem` is reserved for the assembly, which does not exist yet:
no code reads or writes it.

**Version 3 is said only while something is out before something else, was
undone by a model, or is named as it was then** (#1436, #1435): `out` in the index, by
operation number, with who undid it, and `layouts`, what some operations were recorded
under. Each layout holds `of`, their numbers, and what sets it apart from the one
before it, so that fifty changes under fifty names weigh little: `out`, what was out of
effect then and not in the one before, or the other way round; `laid`, how many things
of each kind those had laid that had not laid as many in the ones before, the noughts at
the end left out. The first is set apart from nothing. `laid` is left out while those
recorded are out themselves. An older
application would show what is out, or read the names wrong, so it refuses the
file. `applied` leaves out what the user undid at the end, as ever. Once nothing is
marked nor recorded otherwise both fields are gone, and the part is written at 1 or
2 again. A part with a layout is replayed when it is opened, whatever its cached
geometry.

What the user undid of a model's work then went on from says so there,
`for_good_by_the_user`. And `taken_out` holds, as `layouts` does, what such work was
recorded under, as soon as anything its names are counted among may be otherwise once
the part is opened: something done since changed an earlier step, or what was out of
effect before it then is not what is out now. It is what tells it done again. Neither is there in a part where nothing was so undone.

**Version 2 is said only by a part that stands on an import** (#1196). Every
other part is still written at version 1, which an application older than the
import opens as before; a part with an import it refuses by its number, rather
than by a step whose kind it cannot name. A file that says 1 and holds an
import is broken.

A version-1 file is read as it stands, so version 2 converts nothing. The chain
of `larissa_migrate`, one step from n to n + 1, still holds no step, and
`PartDocument::load` does not call it: the first change of the format that an
older file cannot be read through wires it in, with its first step.

Separating the files allows each part to evolve independently, and leaves room
for what will come along (materials, exported meshes) without rewriting the rest
at every save.

### The variables are a table of the part, not a step of it

A change to the part's variables is an operation of the history like any
other — numbered, undone, redone — but filed under no step: the index names
the numbers of those changes, and `design/variables.json` holds them. Every
size an operation records is a formula over the table, worked out as the part
is rebuilt. See [variables.md](variables.md).

### What designed the part sits apart from what the part is

`design/` holds how the part was arrived at; the root holds what it is. The
split is what gives the two things that are coming a place they do not have to
argue over: the rebuilt geometry of a step, cached beside the operations that
produce it, and a `simulation/` folder run against the part as a whole.

### The index says what each step stands on, the folder says what it does

`design/history.json` names the **major steps** in the order they were made —
today an import, a sketch, an extrusion, a revolution, a blend and a kept
section; tomorrow a drilling. Per step it holds what that step **stands on**, and the numbers of the
operations recorded under it. What the step *does* is in its folder.

The line between the two is not a matter of taste:

> **A field belongs in the index when losing what it points at is something
> the user has to be told about.**

The plane a sketch is drawn on, the sketch an extrusion lifts, the areas
clicked, the axis a revolution turns around: all of those name something that
can be erased, moved or cut away, and the day the history can be edited each of
them is a warning waiting to be shown. A distance, an angle, a mode point at
nothing and cannot be lost, so they stay in the folder — which is also what
keeps the index still while the tools that write those values grow. An
extrusion that gains a draft angle changes one folder and leaves the index
exactly as it was.

```json
{ "kind": "sketch",    "plane": { "origin": [0,0,0], "u": [1,0,0], "v": [0,1,0] },
  "operations": [1,2,3,4,5,6] }
{ "kind": "extrusion", "sketch": 0, "picks": [[4.67, -59.19]],
  "operations": [7] }
```

That line cuts the operation that opens a step in two. **A sketch has nothing
left** once its plane has gone up, so `CreateSketch` disappears from the folder
and lives on as a line of the index — keeping its number, so that undo can
still take back the making of the sketch. Six numbers, five entries in
`sketch-0/steps.json`. An extrusion leaves `{"distance": 10, "mode": "add"}`
behind. Only `document::design` knows about the cut; above it a history is one
list of whole operations, and a test takes an operation apart and puts it back
to hold that.

**Every major step gets a folder**, an extrusion with nothing drawn in it
included. A short step written straight into the index would be a second layout
every reader has to know, and it would want a folder the day its geometry is
cached there.

**The folder is named by the step's rank in its kind, counting from zero** —
`sketch-0`, `extrusion-0`, `sketch-1`. That is the rank the operations
themselves already speak in: every operation of a sketch names it by that same
number, so `sketch-1` is the sketch the operations call 1. There is one
numbering, not two.

An earlier draft of this gave each step a number handed out once and never
reused, on the grounds that a rank moves when a step is deleted. It was dropped:
what a never-reused number buys is a name for a step that survives an edit, and
nothing outside the design points at a step yet. The day something does — a
simulation frozen on one extrusion, a note — it comes back as a field designed
for that, rather than guessed at now.

**Every operation does carry a number of its own**, in the order the user did
it, kept in the index beside the step holding it. That one is never reused, and
it is a different thing: the operation number says *when*, so that undo can walk
the whole tree back in the order things were done; the step's rank says *where*.

The kinds are **written out by name**, so a kind added later costs no change of
format: a part written before that kind existed names only the kinds it knew.
The import is the exception, for the older application's sake (see above).

### An import is the first step, and the part keeps its STEP file

A STEP file opens as a reference, which nothing changes and nothing writes
(#1185). Made a part of its own (#1196), it becomes a `.lpart` whose first step
is an `import`; the `.step` it came from is never written.

```json
{ "kind": "import", "operations": [1] }
```

The line says nothing more, since an import stands on nothing. Its folder holds
the name of the file and, in `source.step`, **the file byte for byte**. The
solid the kernel reads from it is not what is kept: STEP is a stable standard,
where the kernel's own serialization changes from one version to the next. A
history can be replayed after such a change, and an imported body lost to it
could not be recovered.

The replay reads the file again and the steps after it build on the solid it
gives. The reading is shared by every replay of an open part, so undo does not
pay for it, and a part whose cache holds opens without it.

What sets it apart from the other steps:

- **It is always first, and there is one.** An index that lists it elsewhere,
  or twice, is broken, so a part with anything done to it already does not
  record one. A file of several bodies, an STL, or a STEP file longer
  than a part keeps is not made a part.
- **It is never undone.** Undo and a click in the history stop at it: undone, it
  would be dropped by the next thing drawn, and the part would have lost the
  file it stands on.
- **It fixes the scale**, a unit of the drawing being a millimetre: the solid has
  its size already, so no first dimension gives the part its own.
- **It is marked experimental, and so is every step over it**: a quiet
  « expérimental » on its row, which heads the volumes, on each sketch and
  volume, and on each line of the history that opens a step. It has no eye, as
  it is always drawn, and it is the first box of the step reader.
- **A part that has lost it does not open.** With the file missing from the
  archive, or declined by the reader when no cache answers for it, the part is
  refused with that reason: opened without its body, the next save would write
  the loss down.

The drawings and the blends laid on the imported solid name its faces by number,
in the order the reader gives them. That order is therefore part of the format:
see [the numbers of faces](agents/solid/face_and_edge_names.md).

### A kept section is a step that raises nothing

« Enregistrer la coupe » (#692) records a `SaveSection`, which opens a step of
the kind `section`. Its index line holds the plane and, when it was laid on a
face, the face it follows; its folder holds the distance, how each side is
drawn and the two angles the plane is tilted by (#693), then every
`EditSection` and `DeleteSection` made to it since. A deletion is a record, as
erasing a trait is, so undo brings the section back.

The two angles turn the plane about its own `u`, then its own `v`, around a
pivot chosen with the plane and saved with the section: the middle of the
part when an origin plane is chosen, the point of the face under that middle
when a face is. It is kept along the plane's `u`, `v` and normal, so a section
on a face follows the face, and matter raised elsewhere moves nothing. The
distance then moves the plane along its tilted normal from the pivot; at 0 and
0 the cut is the one an untilted section made. A section written before the
angles existed — in its folder or in the cache of the geometry — reads both as
0 and no pivot, which it never needs.

That makes a section a step like the others for undo, for the file and for the
replay order, and it touches none of the matter: the body, its volume and its
exports are what they are without it. The history leaves these
operations out — it lists what was done to the drawing or the matter.

A section is named by its rank among the sections ever made, the way a sketch
is, so deleting one leaves the others' names alone. Its step replays before
everything raised after it, so the replay keeps only what the section was last
asked to be, and its face is looked for where the section is used: on the part
as it stands for the tree and the view, on the part as the replay has built it
for a drawing laid on it. A face the part no longer has leaves the section
broken, cutting nothing, until it is moved to another plane.

A drawing started on the cut of a kept section opens its step with
`CreateSketchOnSection`, written in the index as a sketch line carrying
`"section": n`. It follows the section, and is adrift where it was laid when
the section's face is gone. Deleting the section takes it out of the tree and
out of reach of any change, but leaves the drawing standing where the section
put it: on the plane it last cut along, or on its face as the part carries it. A drawing started on the cut
of a section view never kept is a plain `CreateSketch` on a fixed plane.

Which section the canvas cuts with is worked out from what the hand chose for
each section's eye, which the file keeps beside the steps (see below), and from
the point the part is read to. No version changed: a part written before
sections reads exactly as it did, and the sketch line of one written since says
nothing new until it stands on a section.

The grouping this describes is no longer worked out from the list of
operations. The history records it, and `Feature::all` turns it into positions
in the list. The history the user reads no longer groups by step: it is a flat
list, one line per operation.

### The geometry is cached at the root, and the design stays the truth

`geometry.json` holds what replaying the design last came to — the drawing of
every sketch and the matter of the part. It sits at the root, since it answers
to the part as a whole and not to any one step of its design. Opening a part of
240 steps takes some seventy milliseconds of replay against three of reading
that geometry back.

It is written **when the part is put away** — closed, or left for the start
menu — and not at the end of every gesture like the rest of the archive. A part
closed is a part nothing more is coming to; a gesture is only ever followed by
another one, and geometry written there is geometry written again a second
later. The picture is written at that same moment, for the same reason. A
gesture that saves the design alone leaves no geometry behind it, so there is
nothing to invalidate: the entry is either the one the part was put away with,
or absent.

It is a cache and never the truth. It carries a print of the design it was
rebuilt from — folded over the index **and** every step's folder, the STEP file
of an import included, since neither half says what the part is on its own — and
a part whose cache is missing,
damaged, or answers to another design replays its design instead of refusing to
open — so a design edited by
any hand other than a save can never show a shape the part no longer describes.

It also carries the version of the tool that rebuilt it, bumped by hand the day
replaying the same design stops giving the same geometry — a fix in the solver,
in an extrusion, in a boolean, or in the STEP reader when it changes what a file
already read comes to. Without that, a part fixed by such a change would
go on showing the shape it was cached with until somebody edited it.

That is how the part is rid of the flats, the polygon kernel #579 removed: a
cache stamped by a rebuild of their days, or holding matter no kernel of today
reads, is dropped and the design replayed on the exact kernel, where a step it
cannot compute is a broken step
(`a_cache_stamped_by_the_flats_rebuild_is_replayed_though_written_as_today`,
`a_cache_whose_matter_no_kernel_of_today_reads_is_replayed_on_the_exact_kernel`).
No compatibility is kept with parts saved before the cache (decided
2026-11-17), so nothing refuses a cache for having been the flats'. A clipped
drawing of a body, which a section the kernel declines leaves, is not a solid
and is not serialized.

JSON rather than the `.bin` the layout first called for: what the cache saves is
the rebuild, not the reading, and a binary codec would buy a couple of
milliseconds on the reading and cost a dependency — the same argument as the
picture below.

There is no `metadata.json`. `part.json` holds the identity, and a file named
after no particular content is where fields with nowhere else to go come to
pile up; the day something concrete needs writing down, it is named then.

### The picture is kept, because the geometry is not

The two `picture` entries hold what the part looked like when it was last put
away, so the files panel can show a folder without opening what is in it. That
is the whole reason they are there: no geometry is saved, so a picture drawn
while listing means replaying every history in the folder — measured at fifteen
times the cost on parts averaging seven operations, and linear in them after
that.

No image format. The archive already deflates what it holds, and a rendering is
mostly flat ground with a few strokes on it: a 128×128 picture is 64 KB of
pixels and about 3 KB in the file. A codec would buy nothing and cost a
dependency.

A part written before this carries neither entry and opens exactly as it did,
so no version was bumped for it. A picture that cannot be read whole is a part
with no picture, never a part that refuses to open: nothing of the drawing is
in there.

### A section's eye set by hand is kept beside the steps

Whether the eye of a kept section was opened or shut by hand is written in
`design/history.json` as `section_choices`, section by section, and only for the
sections the hand set: one left to the rule has no entry. It is no step of the
history, so undo does not take it back. Opening one by hand, or saving a new
section, gives every section opened by hand back to the rule; one shut by hand
stays shut.

A choice is read only while its section stands, and is kept while it does not:
a section undone, rewound away or deleted reads no choice, and comes back with
its own when it is redone, brought forward or its deleting undone. The file
carries those kept choices as well. A choice is forgotten only once its rank
can be given again — a new operation dropping what was undone — so that the
next section saved, which takes that rank, comes with none.

A part written before this carries no such field and opens with no section set
by hand, so no version was bumped for it.

### What a model made is named by its operations' numbers

`design/history.json` holds `by_a_model`, the numbers of the operations a
command of a model made, in the order they were made, beside `variables`. The
field is absent when there are none, so a part made by hand is written as it
was before it, and no version was bumped: an older application opens the part
without its marks.

```json
{ "steps": [{ "kind": "sketch", "operations": [2, 3, 4] }],
  "variables": [1, 5], "by_a_model": [3, 5], "applied": 5 }
```

An operation keeps its author while it is undone, and loses it with its number
when something new drops it. A gesture folded from several operations is a
model's as soon as one of them was; « Cote » folds in the points it hung on a cut,
never one a model laid there.

Beside it, `tasks` says what was done in one go: the `number` of each task, its
`operations`, and the step it stands `after` when one was held. It is absent when
there are none. A part written before it has what its model made gathered anew, each
run between two things of the user's being one task.

### Earlier versions are not converted

A file written by an earlier version is **refused**, with the reason, instead
of being converted. As long as the tool moves this much, a conversion would be
likelier to rebuild a part askew than to save anything useful. The flat list
that `design/history.json` used to hold is one of those, as was the flat layout
before `design/` existed: no reader is kept for either, and the schema version
went up each time so that a part written under one of them says so rather than
opening with no history at all. Those are the versions of the development phase;
version 1 is not among them, and is read beside versions 2 and 3.

## What is missing

- The history cannot be edited: a step cannot be removed from the middle, nor
  reordered, nor can the parameters of a past operation be changed. The file is
  laid out for it — one folder per step, a number that names it for good — but
  nothing reads that yet beyond writing it back.
- A sketch started on a face records the plane it was given and stays there.
  The face can move under it, and nothing says so.
- An area to extrude is named by a point stored inside it, and a drawing pulled
  about can leave that point outside every area — in which case the extrusion
  goes silently. Naming an area by the curves that bound it is the next piece
  of work.
- No branches: one single line of history.
- A very long part is rebuilt entirely at every undo and redo. That is
  instantaneous at the current sizes; it will want cached intermediate states
  the day it is not.
