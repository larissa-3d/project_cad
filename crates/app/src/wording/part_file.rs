use larissa_part::{FileError, PartFileError};
use larissa_solid::step::{PatchFlaw, Unread};
use larissa_solid::stl;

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
        PartFileError::UnreadStl(unread) => stl(lang, *unread),
    }
}

/// What an STL file the reader refuses is told by: the length, the count,
/// the line or the facet it names. An empty file is said to be empty rather
/// than to hold no byte.
fn stl(lang: &Catalogue, unread: stl::Unread) -> String {
    match unread {
        stl::Unread::TooShort { length: 0 } => lang.t("part_file.stl_empty"),
        stl::Unread::TooShort { length } => lang.t_with(
            "part_file.stl_too_short",
            &[("length", &length.to_string())],
        ),
        stl::Unread::CountOffItsLength { count, length } => lang.t_with(
            "part_file.stl_count_off_its_length",
            &[
                ("count", &count.to_string()),
                ("length", &length.to_string()),
            ],
        ),
        stl::Unread::Unfinished => lang.t("part_file.stl_unfinished"),
        stl::Unread::UnreadLine { line } => {
            lang.t_with("part_file.stl_unread_line", &[("line", &line.to_string())])
        }
        stl::Unread::NotFinite { facet } => {
            lang.t_with("part_file.stl_not_finite", &[("facet", &facet.to_string())])
        }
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
        Unread::PlacedSolids => lang.t("part_file.step_placed_solids"),
        Unread::EmptyShell { shell } => {
            lang.t_with("part_file.step_empty_shell", &[("shell", &number(shell))])
        }
        Unread::UnheldSurface {
            face,
            name,
            keyword,
        } => {
            // One of a kind that is read, but for what this one lacks.
            let key = match (keyword.starts_with("B_SPLINE_SURFACE"), name.is_empty()) {
                (false, true) => "part_file.step_unheld_surface",
                (false, false) => "part_file.step_unheld_surface_named",
                (true, true) => "part_file.step_unheld_b_spline",
                (true, false) => "part_file.step_unheld_b_spline_named",
            };
            let told = [
                ("face", &*number(face)),
                ("name", name),
                ("keyword", keyword),
            ];
            lang.t_with(key, &told)
        }
        Unread::UnheldPatch { face, name, why } => {
            let why = lang.t(match why {
                PatchFlaw::Closed => "part_file.step_patch_closed",
                PatchFlaw::Creased => "part_file.step_patch_creased",
                PatchFlaw::Folded => "part_file.step_patch_folded",
                PatchFlaw::Pointed => "part_file.step_patch_pointed",
                PatchFlaw::Costly => "part_file.step_patch_costly",
            });
            let key = if name.is_empty() {
                "part_file.step_unheld_patch"
            } else {
                "part_file.step_unheld_patch_named"
            };
            let told = [("face", &*number(face)), ("name", name), ("why", &why)];
            lang.t_with(key, &told)
        }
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
        Unread::TrimOffItsVertex { edge } => lang.t_with(
            "part_file.step_trim_off_its_vertex",
            &[("edge", &number(edge))],
        ),
        Unread::CornerOffItsEdges { edge } => lang.t_with(
            "part_file.step_corner_off_its_edges",
            &[("edge", &number(edge))],
        ),
        Unread::FaceInsideOut { face } => {
            lang.t_with("part_file.step_face_inside_out", &[("face", &number(face))])
        }
        Unread::Declined(_) => lang.t("part_file.step_declined"),
    }
}

#[cfg(test)]
mod tests;
