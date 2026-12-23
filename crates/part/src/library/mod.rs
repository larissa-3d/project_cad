use std::ffi::OsStr;
use std::path::{Path, PathBuf};

mod tidying;

pub use tidying::{create_folder, discard, move_part, rename_folder, rename_part};

use crate::file_name::{is_a_part, is_listed};
use crate::ports::{FileError, Folders};

/// A folder of the library, and everything under it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Folder {
    pub path: PathBuf,
    pub name: String,
    pub folders: Vec<Folder>,
    pub parts: Vec<Part>,
}

impl Folder {
    /// Its own parts and those of every folder under it.
    pub fn count_of_parts(&self) -> usize {
        self.parts.len()
            + self
                .folders
                .iter()
                .map(Folder::count_of_parts)
                .sum::<usize>()
    }
}

/// A part file, named by what its file is called rather than by what the
/// archive says inside: browsing a hundred parts must not mean opening a
/// hundred archives, and `create_in` writes the two the same. Or a STEP file,
/// which opens as a reference part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub path: PathBuf,
    pub name: String,
}

/// Everything the library holds under `root`, folders before parts and each
/// run in the order a reader expects.
///
/// A folder that cannot be read contributes nothing rather than stopping the
/// walk: one folder the system refuses is no reason to show none of the rest.
pub fn read(folders: &impl Folders, root: &Path) -> Result<Folder, FileError> {
    let mut folder = Folder {
        path: root.to_path_buf(),
        name: name_of(root),
        folders: Vec::new(),
        parts: Vec::new(),
    };

    for entry in folders.entries(root)? {
        if entry.folder {
            if let Ok(under) = read(folders, &entry.path) {
                folder.folders.push(under);
            }
        } else if is_listed(&entry.path) {
            folder.parts.push(Part {
                name: name_of(&entry.path),
                path: entry.path,
            });
        }
    }

    folder
        .folders
        .sort_by(|a, b| in_reading_order(&a.name, &b.name));
    folder
        .parts
        .sort_by(|a, b| in_reading_order(&a.name, &b.name));
    Ok(folder)
}

/// The library as `query` leaves it: the parts whose name holds it whatever
/// the case, and the folders on the way to one. A folder is never kept for
/// its own name; nothing typed hides nothing.
pub fn filter(library: &Folder, query: &str) -> Folder {
    keep_matching(library, &query.to_lowercase())
}

fn keep_matching(folder: &Folder, query: &str) -> Folder {
    Folder {
        path: folder.path.clone(),
        name: folder.name.clone(),
        folders: folder
            .folders
            .iter()
            .map(|under| keep_matching(under, query))
            .filter(|under| {
                query.is_empty() || !(under.folders.is_empty() && under.parts.is_empty())
            })
            .collect(),
        parts: folder
            .parts
            .iter()
            .filter(|part| part.name.to_lowercase().contains(query))
            .cloned()
            .collect(),
    }
}

/// What a path is called: a part without its extension, a STEP with it, which
/// tells it from a part of the same name, a folder without the road that leads
/// to it. The one place that decides, so the panel and a message about a name
/// taken agree.
pub fn name_of(path: &Path) -> String {
    let stem = if is_a_part(path) {
        path.file_stem()
    } else {
        path.file_name()
    };
    said(stem, path)
}

/// What the field a listed file is renamed in starts from: its name without its
/// extension, which `rename_part` puts back.
pub fn name_to_retype(file: &Path) -> String {
    said(file.file_stem(), file)
}

fn said(name: Option<&OsStr>, path: &Path) -> String {
    name.map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

fn in_reading_order(one: &str, other: &str) -> std::cmp::Ordering {
    one.to_lowercase()
        .cmp(&other.to_lowercase())
        .then_with(|| one.cmp(other))
}

#[cfg(test)]
mod tests;
