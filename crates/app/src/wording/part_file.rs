use larissa_part::{FileError, PartFileError};
use larissa_solid::step::Unread;

use crate::lang::Catalogue;
use crate::wording::file;

/// The only place a part file failure is turned into a sentence.
///
/// `larissa_part` names the case; this decides how it reads. The three cases it
/// carries from below — a file, a zip, a JSON document — say nothing a user
/// can act on, so what is said here is what went wrong with their part, not
/// what the library reported.
pub fn say(lang: &Catalogue, error: &PartFileError) -> String {
    match error {
        PartFileError::MissingEntry(entry) => {
            lang.t_with("part_file.missing_entry", &[("entry", entry)])
        }
        PartFileError::UnsupportedVersion(version) => lang.t_with(
            "part_file.unsupported_version",
            &[("version", &version.to_string())],
        ),
        PartFileError::UnsupportedExtension(path) => lang.t_with(
            "part_file.unsupported_extension",
            &[("path", &path.display().to_string())],
        ),
        PartFileError::File(fate) => match fate {
            FileError::Absent(path) => file::absent(lang, path),
            FileError::Refused(path) => file::refused(lang, path),
            FileError::Interrupted(path) => file::interrupted(lang, path),
        },
        PartFileError::Archive(_) => lang.t("part_file.archive_unreadable"),
        PartFileError::Json(_) => lang.t("part_file.json_unreadable"),
        PartFileError::BrokenDesign => lang.t("part_file.broken_design"),
        PartFileError::BlankName => lang.t("part_file.blank_name"),
        PartFileError::NameTaken(path) => lang.t_with(
            "part_file.name_taken",
            &[("name", &larissa_part::library::name_of(path))],
        ),
        PartFileError::Unread(unread) => step(lang, unread),
        PartFileError::UnreadStl(_) => lang.t("part_file.json_unreadable"),
    }
}

/// What a STEP file the reader declines is told by: the entity it stopped at,
/// written `#n` as the file numbers it.
fn step(lang: &Catalogue, unread: &Unread) -> String {
    let number = |entity: &usize| format!("#{entity}");
    match unread {
        Unread::Malformed {
            entity: Some(entity),
        } => lang.t_with(
            "part_file.step_malformed_at",
            &[("entity", &number(entity))],
        ),
        Unread::Malformed { entity: None } => lang.t("part_file.step_malformed"),
        Unread::NoSolid => lang.t("part_file.step_no_solid"),
        Unread::SeveralSolids { count } => lang.t_with(
            "part_file.step_several_solids",
            &[("count", &count.to_string())],
        ),
        Unread::UnheldSurface {
            face,
            name,
            keyword,
        } if name.is_empty() => lang.t_with(
            "part_file.step_unheld_surface",
            &[("face", &number(face)), ("keyword", keyword)],
        ),
        Unread::UnheldSurface {
            face,
            name,
            keyword,
        } => lang.t_with(
            "part_file.step_unheld_surface_named",
            &[
                ("face", &number(face)),
                ("name", name),
                ("keyword", keyword),
            ],
        ),
        Unread::Unheld { entity, keyword } => lang.t_with(
            "part_file.step_unheld",
            &[("entity", &number(entity)), ("keyword", keyword)],
        ),
        Unread::UnheldUnit { entity } => {
            lang.t_with("part_file.step_unheld_unit", &[("entity", &number(entity))])
        }
        Unread::EdgeOffItsFaces { edge } => lang.t_with(
            "part_file.step_edge_off_its_faces",
            &[("edge", &number(edge))],
        ),
        Unread::Declined(_) => lang.t("part_file.step_declined"),
    }
}

#[cfg(test)]
mod tests;
