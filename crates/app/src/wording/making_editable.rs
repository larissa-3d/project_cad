use larissa_part::history::LONGEST_IMPORT;
use larissa_part::{NotEditable, NotMade, PartFileError};

use crate::lang::Catalogue;
use crate::wording::part_file;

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

/// Why no part is made of an import in the file chosen.
pub fn not_made(lang: &Catalogue, refused: NotMade) -> String {
    match refused {
        NotMade::NotAPart(path) => lang.t_with(
            "making_editable.not_a_part_s_path",
            &[("path", &path.display().to_string())],
        ),
        NotMade::Taken(path) => part_file::say(lang, &PartFileError::NameTaken(path)),
        NotMade::NotEditable(why) => why_not(lang, why),
        NotMade::File(error) => part_file::say(lang, &error),
    }
}
