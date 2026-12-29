use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use crate::PartFileError;
use crate::ports::Files;

/// What a part file is named with.
pub const PART_EXTENSION: &str = "lpart";
const STEP_EXTENSIONS: [&str; 2] = ["step", "stp"];
const STL_EXTENSION: &str = "stl";

/// Whether `path` names a part file, whatever the case of its extension.
pub(crate) fn is_a_part(path: &Path) -> bool {
    is_named_with(path, &[PART_EXTENSION])
}

/// Whether `path` names a STEP file, whatever the case of its extension.
pub fn is_a_step(path: &Path) -> bool {
    is_named_with(path, &STEP_EXTENSIONS)
}

/// Whether `path` names an STL file, whatever the case of its extension.
pub fn is_an_stl(path: &Path) -> bool {
    is_named_with(path, &[STL_EXTENSION])
}

/// Whether the library lists the file at `path`. An STL is left out: its unit
/// has to be asked before it opens, and a double click asks nothing.
pub(crate) fn is_listed(path: &Path) -> bool {
    is_a_part(path) || is_a_step(path)
}

fn is_named_with(path: &Path, extensions: &[&str]) -> bool {
    path.extension().is_some_and(|found| {
        extensions
            .iter()
            .any(|known| found.eq_ignore_ascii_case(known))
    })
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

pub(crate) fn said(name: Option<&OsStr>, path: &Path) -> String {
    name.map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// The name a new part takes in `dir`, and where it lands.
///
/// A part whose file would land on one already there is stepped past rather
/// than written over: `create_in` has no second chance to give back what it
/// overwrote.
///
/// A name nothing survives is refused rather than replaced: which word an
/// untitled part carries is the interface's to choose, not this crate's.
pub(crate) fn free_in(
    files: &impl Files,
    dir: &Path,
    wanted: &str,
) -> Result<(String, PathBuf), PartFileError> {
    if sanitize(wanted).is_empty() {
        return Err(PartFileError::BlankName);
    }
    let taken = |name: &str| files.exists(&path_in(dir, name));
    let name = if taken(wanted) {
        (2..)
            .map(|suffix| format!("{wanted} {suffix}"))
            .find(|candidate| !taken(candidate))
            .unwrap_or_else(|| wanted.to_string())
    } else {
        wanted.to_string()
    };
    let path = path_in(dir, &name);
    Ok((name, path))
}

/// Where `file` would go in `dir` once called `wanted`, or nothing when the
/// name is one no file can carry. A STEP keeps its extension as it is written,
/// typed again after the name or not.
pub(crate) fn asked_for(dir: &Path, file: &Path, wanted: &str) -> Option<PathBuf> {
    let Some(kept) = file.extension().filter(|_| is_a_step(file)) else {
        return part_file_in(dir, wanted);
    };
    let name = match wanted.trim().rsplit_once('.') {
        Some((name, typed)) if kept.eq_ignore_ascii_case(typed) => name,
        _ => wanted,
    };
    Some(part_file_in(dir, name)?.with_extension(kept))
}

/// Where a part called `name` is kept in `dir`, or nothing when the name is one
/// no file can carry. Whether a file is there already is not looked at.
pub fn part_file_in(dir: &Path, name: &str) -> Option<PathBuf> {
    (!sanitize(name).is_empty()).then(|| path_in(dir, name))
}

/// Where a folder called `wanted` would go under `dir`, or nothing when the
/// name is one no folder can carry.
pub(crate) fn folder_asked_for(dir: &Path, wanted: &str) -> Option<PathBuf> {
    let cleaned = sanitize(wanted);
    (!cleaned.is_empty()).then(|| dir.join(cleaned))
}

fn path_in(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{}.{PART_EXTENSION}", sanitize(name)))
}

fn sanitize(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' {
                c
            } else {
                '_'
            }
        })
        .collect();
    cleaned.trim().to_string()
}

#[cfg(test)]
mod tests;
