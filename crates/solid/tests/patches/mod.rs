//! STEP files of solids with faces on B-spline surfaces, written by hand
//! entity by entity: a prism whose ends are planes or patches, a box with one
//! long edge rounded, a shaft whose wall is a patch. The volumes and the areas
//! they are held to are closed forms, worked out beside the tests.

// Every test file that says `mod patches;` compiles this module afresh, those
// of the part and of the application by its path, and reads what it needs of
// it. What another file relies on is dead code here, which is a fact about the
// compilation unit rather than about the repository.
#![allow(dead_code, unused_imports)]

pub mod draft;
pub mod patch;
pub mod solids;

pub use patch::Patch;
pub use solids::{
    BULGE_AREA, BULGING_BOX_VOLUME, DOMED_CUBE_VOLUME, Midway, ROUND_AREA, ROUNDED_BOX_VOLUME,
    bored_bulging_box, box_with_a_top, bulging_box, domed_cube, flat_midway, prism, rounded_box,
    scaled, shaft_walled_by, stepped_block, the_bulge, the_bulge_in_pieces, the_ring, the_round,
};

/// The number of the face named `name`.
pub fn face_named(text: &str, name: &str) -> usize {
    let line = (text.lines())
        .find(|line| line.contains(&format!("=ADVANCED_FACE('{name}',")))
        .unwrap_or_else(|| panic!("the file names no face '{name}'"));
    number_of(line)
}

/// The number of the surface the face named `name` lies on.
pub fn surface_under(text: &str, name: &str) -> usize {
    let face = format!("#{}=", face_named(text, name));
    let line = (text.lines())
        .find(|line| line.starts_with(&face))
        .expect("the face was just found");
    let (_, after) = line.split_once("),#").expect("the face names its surface");
    after[..after.find(',').expect("then its sense")]
        .parse()
        .expect("a surface number")
}

/// The line of the instance numbered `number`.
pub fn line_of(text: &str, number: usize) -> &str {
    (text.lines())
        .find(|line| line.starts_with(&format!("#{number}=")))
        .unwrap_or_else(|| panic!("the file has no #{number}"))
}

fn number_of(line: &str) -> usize {
    let (number, _) = line.split_once('=').expect("an instance line");
    number
        .trim_start_matches('#')
        .parse()
        .expect("an instance number")
}
