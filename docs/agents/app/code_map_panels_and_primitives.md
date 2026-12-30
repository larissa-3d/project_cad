# larissa_app — panels and primitives

Where the panel of a tool in several steps, the primitives of `ui/` and what the tree says by a case live.
Back to the [crate page](README.md).

| What one is after | File | Way in |
| --- | --- | --- |
| What the section view's panel and its steps say | `app/src/wording/section.rs` | `side`, `Side`, `step_asks`, `Asked` |
| What the message pill says on a step of any panel in steps | `app/src/wording/steps.rs` | `asks` |
| What the steps of that panel say, and what the message pill says for each | `app/src/wording/copy_panel.rs` | `element`, `axis`, `centre_at`, `step_asks`, `Asked` |
| The 300 px panel of a tool in several steps, over a view, in front: its title and context, dragged by its title, closed from a control beside it, and brought back inside a view it no longer fits | `app/src/ui/floating_panel.rs` | `tool_panel`, `panel_row`, `kept_inside` |
| What the panels in numbered steps share: a step's dot and row, its title, the buttons at the foot | `app/src/screens/viewport/render/step_panel.rs` | `step`, `title`, `foot` |
| The dot of a numbered step, done, current or to come | `app/src/ui/step_dot.rs` | `step_dot`, `Progress`, `face` |
| A chip: an element chosen, or the invitation to click one in the view | `app/src/ui/chip.rs` | `chip`, `ChipKind` |
| A border in dashes, round at its corners, for a place still empty: the inviting chip's, the empty list's | `app/src/ui/dashed.rs` | `dashed_border` |
| What stands where a list has nothing to show: a dashed frame round an icon, what is missing and how to fill it | `app/src/ui/empty_state.rs` | `empty_state` |
| A number field with its − and + | `app/src/ui/number_field.rs` | `number_field`, `nudged` |
| The eye beside a row: the `eye` icon while what the row names is shown, `eye-off` while it is not, called what a click on it does; the same button wearing a volume's `body-opaque`, `body-see-through` or `body-hidden` | `app/src/ui/eye.rs` | `eye`, `visibility` |
| A secondary button (C15): transparent within a border, greyed while it would do nothing | `app/src/ui/secondary_button.rs` | `secondary_button`, `secondary_button_width` |
| A line of a history: its number in monospace, its name, and its detail beneath, quieter while undone; a quiet mark at the end of the name's line, or in the place of a detail it has not | `app/src/ui/history_line.rs` | `history_line`, `HistoryLine` |
| The box at the head of a line, to keep it; what an unfolded row of the tree holds, set in under its name with a rule down its side | `app/src/ui/keep_box.rs`, `app/src/ui/tree_row.rs` | `keep_box`; `held_in_the_row` |

- The step reader's card: ◀ and ▶ at the ends of a row of boxes that scrolls sideways under a thin
  quiet bar of its own, brought to the box read to whenever it changes, a box solid while played and
  dashed once not, in its alert's colours with a dot in its corner, a small arrow between two; the
  line under the row on two lines at most, the counter on the right of its first, then the legend
  File: `app/src/ui/reader_card.rs`, `app/src/ui/step_box.rs`
  Way in: `reader_card`, `ReaderCard`, `Asked`; `step_box`, `StepBox`, `step_arrow`

| What one is after | File | Way in |
| --- | --- | --- |
| A quiet link at the foot of a list: unframed text in the quiet colour | `app/src/ui/quiet_link.rs` | `quiet_link` |
| The frame of a card, raised a shade, bordered and rounded: the step reader's, the recent parts' | `app/src/ui/card.rs` | `card_frame` |
| A quiet word beside what it speaks of, a count beside a title, never selectable | `app/src/ui/quiet_note.rs` | `quiet_note` |
| A line of a list that answers a click as one button named for whoever cannot see it, whatever it holds, lit on hover with the pointing hand | `app/src/ui/line_button.rs` | `line_button` |

- A part's picture drawn small at the size a screen asks — 22 × 18 in the library's column, 64 × 48
  on a recent part's line — its texture kept between frames by what the picture is and let go of
  once no longer drawn, or a quiet frame of that size while it has none; on a recent part's line,
  set in a bordered box that stands there empty while it has none; a `Picture` handed over as plain
  pixels
  File: `app/src/ui/thumbnail.rs`, `app/src/picture/mod.rs`
  Way in: `thumbnail`, `framed_thumbnail`, `Pixels`; `pixels`

| What one is after | File | Way in |
| --- | --- | --- |
| A question asked in a modal, answered by one of two buttons, or of several, the backdrop or Escape answering no, or the last; with a row of choices between what it says and its answers when it has one, the one chosen standing chosen (#1186) | `app/src/ui/question.rs` | `Question`, `ask`, `ask_among`, `ask_choosing` |
| A segmented selector (C6): choices side by side in one frame, the one chosen standing out, one still to come greyed with a word after its name; a word beside it stands on its middle in a row `OUTER_HEIGHT` tall | `app/src/ui/segmented.rs`, `app/src/screens/settings/mod.rs` | `segmented`, `Segment`, `OUTER_HEIGHT`; `labelled_choice` |
| A switch (C7): a round knob on a track, left on the neutral fill while off, right on the amber while on, its label beside it, turned over by a click on either | `app/src/ui/switch.rs` | `switch` |
| A row of a measure's palette: a thin bar in the row's colour, its label and its value in the monospace face, one height whatever it says, a blank row as tall | `app/src/ui/measure_row.rs` | `measure_row`, `blank_row`, `Row` |
| The key a command answers to, in monospace on a button that stands selected while it waits for the next key: the shortcuts' page | `app/src/ui/key_button.rs` | `key_button` |
| An entry of a navigation down the side of a window: its icon beside its name, the open one lit with an amber line down its left; the preferences list their sections with it | `app/src/ui/navigation_entry.rs`, `app/src/screens/settings/mod.rs` | `navigation_entry`; `sections` |
| The title a window draws itself once it does without egui's title bar, its icon beside its name; the cross that closes it; a field that drops its list of choices, its label beside it — the preferences' header is made of them | `app/src/ui/window_title.rs`, `app/src/ui/close_button.rs`, `app/src/ui/drop_down.rs` | `window_title`, `close_button`, `drop_down` |
| A field that shows a value rather than taking one typed, framed as a field with an icon before the value; a single-line field as tall as a card's | `app/src/ui/shown_field.rs`, `app/src/ui/text_edit.rs` | `shown_field`, `HEIGHT`; `tall_text_edit` |
| The redesign's icons, embedded from `docs/redesign/icons/`, handed to egui drawn in white so that a widget's tint gives their colour, and drawn at the three sizes the redesign uses | `app/src/ui/icon.rs` | `Icon`, `IconSize`, `install`, `Icon::image` |
| A button of the ribbon: its icon above its name, its icon alone with names off, or a row of a menu, the icon in the colour of the name | `app/src/ui/tool_button.rs` | `tool_button`, `icon_button`, `menu_entry` |
| A toggle of the ribbon's header: its icon beside its name, pressed while its panel shows; « Préférences » wears the same face | `app/src/ui/panel_toggle.rs` | `panel_toggle`, `panel_button` |
| A short run of text on a rounded patch of its own, as the view stands at the end of the title bar, and the same or a name cut short past a width; the message on a patch with round ends and a dot before it, centred where it is told and never over what the row holds, coloured by its tone and cut short when the row has no room left | `app/src/ui/pill.rs` | `pill`, `pill_within`, `name_within`, `note_within`, `message_pill`, `Tone` |
| What floats over a view, saying where it stands, for what is laid after it to keep clear | `app/src/ui/over_the_view.rs` | `stands`, `all`; read by the pills of the models, `room_for` |
| The text logo at the head of the tab row, amber with its letters spaced out, shown on a fresh install and switched off in the preferences; the same amber drawn at the screen title's 52 points over the home screen | `app/src/ui/logo.rs`, `prefs/src/toolbar/standard.rs` | `logo`, `screen_title`; `show_logo` |
| The chrome's theme: dark whatever the system says, its `Visuals` and `Style`, the two typefaces | `app/src/ui/theme.rs` | `install`, `font_definitions` |
| The redesign's tokens the chrome wears, each named after its path in `docs/redesign/tokens.json` | `app/src/ui/theme/tokens.rs` | `BACKGROUND_PANEL`, `TEXT_PRIMARY`, `ACCENT_AMBER_TEXT`, … |
| What the tree says by a case: a sketch's and a kept section's eye's hover, a volume's state and its visibility button | `app/src/wording/part_tree.rs` | `eye`, `section_eye`, `volume_state`, `visibility_button` |
