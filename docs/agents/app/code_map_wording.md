# larissa_app — the wording of the interface

Where the sentences of the interface live: the key a case earns, the language file, what a measure or a snap says, and the tests that keep the wording honest.
Back to the [crate page](README.md).

| What one is after | File | Way in |
| --- | --- | --- |
| What a key actually says, in French and in any language dropped in | `app/src/lang/` | `Catalogue::french`, `load`, `t`, `t_with`, `t_moment`, `fr.json` |
| What a command, its help and its family are called | `app/src/wording/command.rs` | `label`, `hint`, `family_heading` |
| What a history step and its unfolded line say | `app/src/wording/history/` | `label` in `mod.rs`, `detail` in `detail.rs` |
| What a dimension measures and spans | `app/src/wording/dimension.rs` | `label`, `spans` |
| A size written from variables, and what is wrong with a formula | `app/src/wording/formula.rs` | `sized`, `unreadable`, `unusable` |
| What the part says when it refuses a change to its variables, a reference part's among them | `app/src/wording/variables.rs` | `refused`, `name` |
| Why an import is not made editable, and why no part is made of it in the file chosen (#1196) | `app/src/wording/making_editable.rs` | `why_not`, `not_made` |
| Why a model's task was neither taken back nor put back | `app/src/wording/block.rs` | `not_moved` |
| What a model holds, what it refuses the hand and what it broke, by the names of the tree | `app/src/wording/hold.rs` | `what`, `works_on`, `refused`, `broke` |
| What a measure says, one number per side of its triangle | `app/src/wording/measure.rs` | `says`, `Said` |
| What an operation just did, said to the user | `app/src/wording/outcome.rs` | `message` |
| What a rule of the drawing is called and marked | `app/src/wording/constraints.rs` | `label`, `mark`, `axis` |
| What a way of drawing a circle asks for | `app/src/wording/circle.rs` | `asks_for` |
| What a way of drawing an arc asks for | `app/src/wording/arc.rs` | `asks_for` |
| What a work plane is called | `app/src/wording/plane.rs` | `label` |
| What a snap is called beside its ring | `app/src/wording/snap.rs` | `name` |
| What a face of the orientation cube is called | `app/src/wording/cube.rs` | `face` |
| What a profile is called | `app/src/wording/settings.rs` | `profile` |
| What a key and a chord are called | `app/src/wording/shortcuts.rs` | `chord` |
| What a toolbar placement, a tree entry, its type and a group's size are called | `app/src/wording/toolbar.rs` | `edge`, `item`, `kind`, `size` |

- What went wrong with a part file, a STEP file the reader declined told by the entity it stopped
  at, an edge by its number, a face by its number, its name and its surface, a face facing into its
  solid by the face's number, a trim or a polyline end off its vertex by the edge whose vertex it
  misses; an STL file the reader refused told by the length, the count, the line or the facet it
  names, an empty one as empty (#1186)
  File: `app/src/wording/part_file.rs`
  Way in: `say`, `step`, `stl`

| What one is after | File | Way in |
| --- | --- | --- |
| What went wrong with the settings | `app/src/wording/storage.rs` | `say` |
| The three ways the disk can refuse | `app/src/wording/file.rs` | `absent`, `refused`, `interrupted` |

`app/src/wording/` decides which key a case from a lower crate earns, one file
per source; what that key says lives in `app/src/lang/fr.json`. A sentence a
screen writes itself — a heading, a prompt, a button — names its key on the
spot instead, since it translates no case of anything. No source below
`larissa_app` says its own sentences, and none inside it writes one out either:
`crates/app/tests/architecture.rs` holds both counts at zero, and the first
file to write a sentence back in fails the gate.

A key names a sentence but does not carry it, and `Catalogue::t` answers with
the key itself when `lang/fr.json` has no entry for it — so a typo would show
on screen rather than at build time. `crates/app/tests/language_keys.rs` closes
that: a key named in Rust with no entry fails the gate, and so does an entry no
Rust file names, which is what a rename leaves behind.

A sentence still has to be drawable. The application draws text in Inter and
figures in JetBrains Mono, each with the fonts `egui` ships behind it. A mark
neither chain carries comes out as an empty box — five buttons in a row once
read as the same square, and the text chain still has no `⌂`.
`crates/app/tests/glyphs.rs` asks the application's own fonts, for every entry
of the language file and every literal of `larissa_app`, so a mark nobody can draw
cannot reach a screen.
