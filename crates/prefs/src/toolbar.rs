use serde::{Deserialize, Serialize};

use crate::command::Command;

mod standard;

/// Which edge of the window the toolbar is attached to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
    /// Not attached: a small window the user places wherever they like.
    Floating,
}

impl Edge {
    pub const ALL: [Self; 5] = [
        Self::Top,
        Self::Bottom,
        Self::Left,
        Self::Right,
        Self::Floating,
    ];

    /// Whether the toolbar runs down the window rather than across it.
    pub fn is_vertical(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

/// How the buttons of a group are drawn on the ribbon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupSize {
    Large,
    SmallTwoRows,
    SmallThreeRows,
    /// One split button, whatever its depth.
    Menu,
}

impl GroupSize {
    pub const ALL: [Self; 4] = [
        Self::Large,
        Self::SmallTwoRows,
        Self::SmallThreeRows,
        Self::Menu,
    ];
}

/// One entry of the toolbar.
///
/// A group holds other entries, groups included, as deep as the user cares to
/// go. That is the whole point: the arrangement is theirs, not a shape baked
/// into the code.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Item {
    Command(Command),
    Group {
        name: String,
        size: GroupSize,
        items: Vec<Item>,
    },
    Separator,
}

impl Item {
    pub fn group(name: &str, items: Vec<Item>) -> Self {
        Self::Group {
            name: name.to_string(),
            size: GroupSize::Large,
            items,
        }
    }

    fn children_mut(&mut self) -> Option<&mut Vec<Item>> {
        match self {
            Self::Group { items, .. } => Some(items),
            _ => None,
        }
    }
}

/// Where an entry sits in the tree: the rank of each group to walk through,
/// then the rank of the entry itself.
///
/// A path rather than a reference, because the settings screen moves entries
/// about while it holds one, and a reference into a tree being rearranged is
/// the shortest road to editing the wrong thing.
pub type Path = Vec<usize>;

/// Where a dragged entry is let go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Landing {
    /// The insertion line: the parent's path, then the rank the entry takes,
    /// read in the tree as it stands while dragging; the rank may equal the
    /// number of siblings.
    Between(Path),
    /// On a group: the entry becomes its last child.
    Onto(Path),
}

impl Landing {
    /// The group the entry goes into; empty for the root.
    fn group(&self) -> &[usize] {
        match self {
            Self::Between(path) => &path[..path.len().saturating_sub(1)],
            Self::Onto(path) => path,
        }
    }

    /// The same place, once the entry at `gone` has been taken out of the tree.
    fn without(self, gone: &[usize]) -> Self {
        let shift = |mut path: Path| {
            if let Some((&rank, parent)) = gone.split_last()
                && path.len() > parent.len()
                && path.starts_with(parent)
                && path[parent.len()] > rank
            {
                path[parent.len()] -= 1;
            }
            path
        };
        match self {
            Self::Between(path) => Self::Between(shift(path)),
            Self::Onto(path) => Self::Onto(shift(path)),
        }
    }
}

fn holds(items: &[Item], command: Command) -> bool {
    items.iter().any(|item| match item {
        Item::Command(held) => *held == command,
        Item::Group { items, .. } => holds(items, command),
        Item::Separator => false,
    })
}

/// The toolbar as the user has arranged it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolbarLayout {
    pub edge: Edge,
    /// Whether a logo is shown at the head of the bar.
    pub show_logo: bool,
    /// Text shown in place of a logo until there is a picture to show.
    pub logo_text: String,
    /// Show the label next to each button, or the label alone.
    pub show_labels: bool,
    /// Top-level entries. Groups at this level are the tabs of the ribbon.
    pub items: Vec<Item>,
}

impl ToolbarLayout {
    pub fn at(&self, path: &[usize]) -> Option<&Item> {
        let (&first, rest) = path.split_first()?;
        let mut item = self.items.get(first)?;
        for &step in rest {
            match item {
                Item::Group { items, .. } => item = items.get(step)?,
                _ => return None,
            }
        }
        Some(item)
    }

    fn siblings_mut(&mut self, path: &[usize]) -> Option<&mut Vec<Item>> {
        let (_, parents) = path.split_last()?;
        let mut items = &mut self.items;
        for &step in parents {
            items = items.get_mut(step)?.children_mut()?;
        }
        Some(items)
    }

    pub fn remove(&mut self, path: &[usize]) -> Option<Item> {
        let &last = path.last()?;
        let items = self.siblings_mut(path)?;
        (last < items.len()).then(|| items.remove(last))
    }

    /// Adds an entry as the last child of the group at `path`, or at the end of
    /// the toolbar when `path` is empty.
    pub fn push_into(&mut self, path: &[usize], item: Item) -> bool {
        let Some(items) = self.children_at_mut(path) else {
            return false;
        };
        items.push(item);
        true
    }

    /// Moves an entry where it is let go, and returns where it ended up.
    /// Nothing changes when it would go within itself, or a command or a
    /// separator would go at the root.
    pub fn move_to(&mut self, from: &[usize], to: Landing) -> Option<Path> {
        if to.group().starts_with(from) {
            return None;
        }
        let mut moved = self.clone();
        let item = moved.remove(from)?;
        let path = moved.insert(item, to.without(from))?;
        *self = moved;
        Some(path)
    }

    /// Puts a new entry where it is let go, and returns where it ended up.
    /// Only a group may go at the root.
    pub fn insert(&mut self, item: Item, at: Landing) -> Option<Path> {
        let (mut path, rank) = match at {
            Landing::Between(mut path) => {
                let rank = path.pop()?;
                (path, Some(rank))
            }
            Landing::Onto(path) if !path.is_empty() => (path, None),
            Landing::Onto(_) => return None,
        };
        if path.is_empty() && !matches!(item, Item::Group { .. }) {
            return None;
        }
        let items = self.children_at_mut(&path)?;
        let rank = rank.unwrap_or(items.len());
        if rank > items.len() {
            return None;
        }
        items.insert(rank, item);
        path.push(rank);
        Some(path)
    }

    /// Adds an entry at the end of the selected group, or of the group holding
    /// the selection, or with nothing selected of the first group of the bar.
    pub fn add(&mut self, item: Item, near: &[usize]) -> Option<Path> {
        let group = match self.at(near) {
            Some(Item::Group { .. }) => near.to_vec(),
            Some(_) => near[..near.len() - 1].to_vec(),
            None => vec![
                self.items
                    .iter()
                    .position(|item| matches!(item, Item::Group { .. }))?,
            ],
        };
        self.insert(item, Landing::Onto(group))
    }

    /// The commands held nowhere in the bar, in the order of `Command::ALL`.
    pub fn commands_outside(&self) -> Vec<Command> {
        Command::ALL
            .into_iter()
            .filter(|&command| !holds(&self.items, command))
            .collect()
    }

    fn children_at_mut(&mut self, path: &[usize]) -> Option<&mut Vec<Item>> {
        let mut items = &mut self.items;
        for &step in path {
            items = items.get_mut(step)?.children_mut()?;
        }
        Some(items)
    }

    /// Moves an entry one place earlier or later among its siblings, and returns where it ended up.
    pub fn shift(&mut self, path: &[usize], later: bool) -> Option<Path> {
        let &last = path.last()?;
        let items = self.siblings_mut(path)?;
        let target = if later {
            (last + 1 < items.len()).then_some(last + 1)?
        } else {
            last.checked_sub(1)?
        };
        items.swap(last, target);

        let mut moved = path.to_vec();
        *moved.last_mut()? = target;
        Some(moved)
    }

    /// Moves an entry into the group just before it, and returns where it
    /// ended up. Nothing happens when there is no group to go into.
    pub fn nest(&mut self, path: &[usize]) -> Option<Path> {
        let &last = path.last()?;
        let before = last.checked_sub(1)?;
        let items = self.siblings_mut(path)?;
        if !matches!(items.get(before)?, Item::Group { .. }) {
            return None;
        }

        let item = items.remove(last);
        let group = items.get_mut(before)?.children_mut()?;
        group.push(item);
        let rank = group.len() - 1;

        let mut moved = path.to_vec();
        *moved.last_mut()? = before;
        moved.push(rank);
        Some(moved)
    }

    /// Moves an entry out of its group, to just after it.
    pub fn unnest(&mut self, path: &[usize]) -> Option<Path> {
        if path.len() < 2 {
            return None;
        }
        let item = self.remove(path)?;

        let mut parent = path.to_vec();
        parent.pop();
        let &parent_rank = parent.last()?;
        let items = self.siblings_mut(&parent)?;
        items.insert(parent_rank + 1, item);

        let mut moved = parent;
        *moved.last_mut()? = parent_rank + 1;
        Some(moved)
    }

    pub fn rename(&mut self, path: &[usize], name: String) -> bool {
        match self.at_mut(path) {
            Some(Item::Group { name: existing, .. }) => {
                *existing = name;
                true
            }
            _ => false,
        }
    }

    /// Sets how the group at `path` is drawn; nothing happens to anything else.
    pub fn resize(&mut self, path: &[usize], size: GroupSize) -> bool {
        match self.at_mut(path) {
            Some(Item::Group { size: existing, .. }) => {
                *existing = size;
                true
            }
            _ => false,
        }
    }

    fn at_mut(&mut self, path: &[usize]) -> Option<&mut Item> {
        let &last = path.last()?;
        self.siblings_mut(path)?.get_mut(last)
    }
}

#[cfg(test)]
mod tests;
