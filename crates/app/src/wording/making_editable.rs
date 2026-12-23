use std::path::Path;

use larissa_part::NotEditable;
use larissa_part::history::LONGEST_IMPORT;

use crate::lang::Catalogue;

/// Why an import is not made a part of its own.
pub fn why_not(lang: &Catalogue, refused: NotEditable) -> String {
    match refused {
        NotEditable::Triangles => lang.t("making_editable.triangles"),
        NotEditable::TooLong => {
            let most = LONGEST_IMPORT / (1024 * 1024);
            lang.t_with("making_editable.too_long", &[("most", &most.to_string())])
        }
        NotEditable::SeveralBodies(count) => lang.t_with(
            "making_editable.several_bodies",
            &[("count", &count.to_string())],
        ),
    }
}

/// That no part is written at `path`, whose name is not a part's.
pub fn not_a_part_s_path(lang: &Catalogue, path: &Path) -> String {
    lang.t_with(
        "making_editable.not_a_part_s_path",
        &[("path", &path.display().to_string())],
    )
}
