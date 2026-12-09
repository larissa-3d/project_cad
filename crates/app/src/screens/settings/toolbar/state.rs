//! What the toolbar section knows between frames, and what each of its
//! gestures does to the bar. The rules of the tree itself — where a node may
//! go, which commands are outside — are `larissa_prefs`'s; this decides what is
//! selected after a gesture and how the tree and the list read.

use larissa_prefs::{Command, GroupSize, Item, Landing, Path, Shortcuts, ToolbarLayout};

use crate::lang::Catalogue;
use crate::wording;

/// What the toolbar section remembers between frames. None of it is a
/// setting, so none of it is saved.
#[derive(Default)]
pub struct ToolbarEditor {
    /// The name typed for a new group, or for the selected one.
    pub name: String,
    /// What the list of commands outside the bar is narrowed to.
    pub search: String,
    /// The entry being worked on; empty when there is none.
    selected: Path,
}

/// The sizes a selected group may take, each as the user reads it.
#[derive(Debug, PartialEq)]
pub struct SizeChoice {
    pub current: GroupSize,
    pub options: Vec<(String, GroupSize)>,
}

/// A family of commands in the list, under its heading.
#[derive(Debug, PartialEq)]
pub struct Family {
    pub heading: String,
    pub commands: Vec<Listed>,
}

/// A command of the list, under the name the user reads.
#[derive(Debug, PartialEq)]
pub struct Listed {
    pub command: Command,
    pub name: String,
}

/// A node of the tree as it reads: its name, what kind of group it is, and the
/// key the profile binds to it; and what it stands for, so that the drawing
/// never reads the bar again for a row built before an action changed it.
#[derive(Debug, PartialEq)]
pub struct TreeRow {
    pub path: Path,
    pub name: String,
    pub kind: Option<String>,
    pub key: Option<String>,
    /// Whether the row is a group, a tab included.
    pub group: bool,
    /// The command the row stands for; none for a group or a separator.
    pub command: Option<Command>,
}

impl TreeRow {
    /// Where something let go at the height `y` over this row, drawn from
    /// `top` to `bottom`, lands: the line above it over its top fifth; the
    /// rest of a group is the group itself; the rest of any other row is split
    /// at its middle between the line above it and the line below it.
    pub fn landing(&self, top: f32, bottom: f32, y: f32) -> Landing {
        let height = bottom - top;
        let mut path = self.path.clone();
        if y <= top + height / 5.0 {
            return Landing::Between(path);
        }
        if self.group {
            return Landing::Onto(path);
        }
        if y >= top + height / 2.0
            && let Some(rank) = path.last_mut()
        {
            *rank += 1;
        }
        Landing::Between(path)
    }
}

/// What a drag carries onto the tree. One type for both kinds, because egui
/// takes a payload out before it looks at its type: a row asking for a node
/// first would throw a command away.
#[derive(Debug)]
pub enum Carried {
    Node(Path),
    Command(Command),
}

/// Whether `carried`, let go at `at`, would be taken: asked of a copy of
/// `bar`, which is left as it was.
pub fn accepts(bar: &ToolbarLayout, carried: &Carried, at: &Landing) -> bool {
    let mut trial = bar.clone();
    match carried {
        Carried::Node(from) => trial.move_to(from, at.clone()).is_some(),
        Carried::Command(command) => trial.insert(Item::Command(*command), at.clone()).is_some(),
    }
}

impl ToolbarEditor {
    pub fn select(&mut self, path: Path) {
        self.selected = path;
    }

    pub fn selected(&self) -> &[usize] {
        &self.selected
    }

    /// Whether the actions on the selection can be pressed.
    pub fn actions_enabled(&self) -> bool {
        !self.selected.is_empty()
    }

    /// Puts the selection last in the group just before it.
    pub fn group(&mut self, bar: &mut ToolbarLayout) {
        self.follow(bar.nest(&self.selected));
    }

    /// Takes the selection out of its group, to just after it. A command or a
    /// separator does not come out of a tab: the root takes groups only.
    pub fn ungroup(&mut self, bar: &mut ToolbarLayout) {
        self.follow(bar.unnest(&self.selected));
    }

    pub fn move_up(&mut self, bar: &mut ToolbarLayout) {
        self.follow(bar.shift(&self.selected, false));
    }

    pub fn move_down(&mut self, bar: &mut ToolbarLayout) {
        self.follow(bar.shift(&self.selected, true));
    }

    /// Gives the selected group the name typed, and empties the field.
    pub fn rename(&mut self, bar: &mut ToolbarLayout) {
        let typed = self.name.trim();
        if !typed.is_empty() && bar.rename(&self.selected, typed.to_string()) {
            self.name.clear();
        }
    }

    /// Puts a separator where a command added now would go.
    pub fn add_separator(&mut self, bar: &mut ToolbarLayout) {
        if self.actions_enabled() {
            bar.add(Item::Separator, &self.selected);
        }
    }

    pub fn remove(&mut self, bar: &mut ToolbarLayout) {
        bar.remove(&self.selected);
        self.selected.clear();
    }

    /// A new group at the end of the bar, under the name typed or the one a
    /// group gets by default.
    pub fn add_group(&mut self, bar: &mut ToolbarLayout, lang: &Catalogue) {
        let typed = self.name.trim();
        let name = if typed.is_empty() {
            lang.t("settings.toolbar.new_group")
        } else {
            typed.to_string()
        };
        bar.items.push(Item::group(&name, Vec::new()));
        self.name.clear();
    }

    /// The sizes offered while a group is selected, its own marked.
    pub fn size_choice(&self, bar: &ToolbarLayout, lang: &Catalogue) -> Option<SizeChoice> {
        let Some(Item::Group { size, .. }) = bar.at(&self.selected) else {
            return None;
        };
        Some(SizeChoice {
            current: *size,
            options: GroupSize::ALL
                .into_iter()
                .map(|size| (wording::toolbar::size(lang, size), size))
                .collect(),
        })
    }

    pub fn choose_size(&self, bar: &mut ToolbarLayout, size: GroupSize) {
        bar.resize(&self.selected, size);
    }

    /// Moves the node dragged from `from` where it is let go, where it becomes
    /// the selection.
    pub fn drop_node(&mut self, bar: &mut ToolbarLayout, from: &[usize], at: Landing) {
        self.follow(bar.move_to(from, at));
    }

    /// Puts a command dragged from the list where it is let go, selected.
    pub fn drop_command(&mut self, bar: &mut ToolbarLayout, command: Command, at: Landing) {
        self.follow(bar.insert(Item::Command(command), at));
    }

    /// Adds a command of the list where the bar puts it beside the selection,
    /// and selects it there.
    pub fn add_command(&mut self, bar: &mut ToolbarLayout, command: Command) {
        self.follow(bar.add(Item::Command(command), &self.selected));
    }

    /// The commands the bar does not hold whose name holds the search, under
    /// their family; a family with none left is not listed.
    pub fn outside(&self, bar: &ToolbarLayout, lang: &Catalogue) -> Vec<Family> {
        let search = folded(self.search.trim());
        let mut families: Vec<Family> = Vec::new();
        for command in bar.commands_outside() {
            let name = wording::command::label(lang, command);
            if !folded(&name).contains(&search) {
                continue;
            }
            let heading = wording::command::family_heading(lang, command.family());
            if families
                .last()
                .is_none_or(|family| family.heading != heading)
            {
                families.push(Family {
                    heading,
                    commands: Vec::new(),
                });
            }
            if let Some(family) = families.last_mut() {
                family.commands.push(Listed { command, name });
            }
        }
        families
    }

    /// Every node of the bar, each group before what it holds.
    pub fn rows(&self, bar: &ToolbarLayout, keys: &Shortcuts, lang: &Catalogue) -> Vec<TreeRow> {
        let mut rows = Vec::new();
        rows_of(&bar.items, &[], keys, lang, &mut rows);
        rows
    }

    /// Puts the whole bar back as a fresh installation has it.
    pub fn reset(&mut self, bar: &mut ToolbarLayout) {
        *bar = ToolbarLayout::default();
        self.selected.clear();
    }

    fn follow(&mut self, moved: Option<Path>) {
        if let Some(path) = moved {
            self.selected = path;
        }
    }
}

fn rows_of(
    items: &[Item],
    within: &[usize],
    keys: &Shortcuts,
    lang: &Catalogue,
    rows: &mut Vec<TreeRow>,
) {
    for (rank, item) in items.iter().enumerate() {
        let path = [within, &[rank]].concat();
        let command = match item {
            Item::Command(command) => Some(*command),
            _ => None,
        };
        rows.push(TreeRow {
            path: path.clone(),
            name: wording::toolbar::item(lang, item),
            kind: wording::toolbar::kind(lang, item, within.is_empty()),
            key: command
                .and_then(|command| keys.chord_for(command))
                .map(|chord| wording::shortcuts::chord(lang, chord)),
            group: matches!(item, Item::Group { .. }),
            command,
        });
        if let Item::Group { items, .. } = item {
            rows_of(items, &path, keys, lang, rows);
        }
    }
}

/// `text` in lower case with its accents taken off, so that a search typed
/// either way finds the name.
fn folded(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|letter| match letter {
            'à' | 'â' | 'ä' => 'a',
            'ç' => 'c',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ÿ' => 'y',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests;
