//! Closes #1329.
//! - A test opens a file whose shell is empty and is told so — by the shell's
//!   number in the file, whether the file holds faces the shell does not list or
//!   none at all, as Larissa wrote an empty body —
//!   `a_file_whose_only_solid_lists_no_face_is_refused_by_the_shell_s_number`;
//!   the shell of a void as well as the outer one —
//!   `a_solid_with_a_void_is_refused_by_whichever_of_its_shells_is_empty`;
//!   and before anything else of that solid is looked at —
//!   `an_empty_shell_is_answered_before_a_broken_face_of_the_same_solid`. What the
//!   window says of it is held in `crates/app/src/wording/part_file/tests.rs`
//! - A test exports an empty body and is told so, with no file left behind — the
//!   writer's half: one that never held anything, and one a cut took everything
//!   from — `a_body_holding_no_matter_is_not_written`. That the user is asked for
//!   no place and that no file is left behind is held in
//!   `crates/app/src/export/tests.rs`, and what the window says of it in
//!   `crates/app/src/wording/export/tests.rs`
//! - No volume is ever shown as -0 — the volume of a body that holds nothing is 0
//!   and carries no minus sign —
//!   `the_volume_of_a_body_holding_no_matter_is_zero_with_no_minus_sign`; that of
//!   a mesh of no triangle is held in `crates/solid/src/body/tests.rs`
//! - What must not break: A file with several solids, one of them empty, is
//!   refused as a whole, as any file with one solid that cannot be read is today —
//!   `a_file_of_two_solids_one_of_them_empty_is_refused_whole_whichever_comes_first`;
//!   and so is a part of several bodies, one of them empty, when it is written —
//!   `an_empty_body_beside_a_full_one_refuses_them_both_whichever_comes_first`
//! - the same files, no shell of theirs emptied, open as they did —
//!   `the_same_files_open_with_every_shell_full`

mod step_reader;

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile};
use larissa_solid::step::{self, Unread, Unwritten};
use larissa_solid::{Body, Loop};
use step_reader::hand_written::{a_solid_listing_no_face, box_with_its_top_at};
use step_reader::held::{alone, encloses, instances, is_sound, told};

/// A cube of side 40 hollowed by a cube of side 10, a `BREP_WITH_VOIDS`.
const BOX_WITH_A_CUBIC_VOID: &str =
    include_str!("fixtures/a_box_with_a_cubic_void_exported_by_freecad.step");

/// A block standing on the ground from `corner`.
fn block(corner: DVec2, size: DVec3) -> Body {
    let ground = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Y,
    };
    let outline = Contour::rectangle(corner, corner + size.truncate());
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let tool = Body::default()
        .tool_raised(&profile, ground, DVec3::Z * size.z)
        .expect("the exact kernel raises a block");
    Body::default()
        .union(&tool)
        .expect("an empty part takes a block")
}

/// 30 by 20 by 10.
fn a_block() -> Body {
    block(DVec2::ZERO, DVec3::new(30.0, 20.0, 10.0))
}

/// 5 by 5 by 8, clear of the other.
fn a_block_beside_it() -> Body {
    block(DVec2::new(50.0, 0.0), DVec3::new(5.0, 5.0, 8.0))
}

fn holding_nothing() -> [(&'static str, Body); 2] {
    let larger = block(DVec2::splat(-5.0), DVec3::new(40.0, 30.0, 12.0));
    let cut_away = a_block()
        .difference(&larger)
        .expect("the exact kernel takes the whole block away");
    let bodies = [
        ("a body nothing was ever added to", Body::default()),
        ("a block less a larger one", cut_away),
    ];
    for (what, body) in &bodies {
        assert!(body.is_empty(), "{what} holds matter");
    }
    bodies
}

/// The box with a cubic void, written as Larissa spaces its instances, and the
/// numbers of its outer shell and of its void's.
fn a_box_with_a_void() -> (String, [usize; 2]) {
    let text = BOX_WITH_A_CUBIC_VOID.replace(" = ", "=");
    let shells = two_shells(&text);
    (text, shells)
}

/// Both blocks written to one file, and the number of the shell of each.
fn two_blocks() -> (String, [usize; 2]) {
    let text =
        step::of_bodies(&[a_block(), a_block_beside_it()], 1.0).expect("two blocks are written");
    let shells = two_shells(&text);
    (text, shells)
}

fn two_shells(text: &str) -> [usize; 2] {
    instances(text, "CLOSED_SHELL")
        .try_into()
        .expect("the file holds two shells")
}

/// The faces the shell `#shell` lists, and `text` on either side of them.
fn around_the_faces_of(text: &str, shell: usize) -> [&str; 3] {
    let opening = format!("#{shell}=CLOSED_SHELL('',(");
    let at = text.find(&opening).expect("the shell is written") + opening.len();
    let (before, rest) = text.split_at(at);
    let closes = rest.find(')').expect("its list closes");
    let (faces, after) = rest.split_at(closes);
    assert!(faces.starts_with('#'), "#{shell} lists no face as it is");
    [before, faces, after]
}

fn emptied(text: &str, shell: usize) -> String {
    let [before, _, after] = around_the_faces_of(text, shell);
    format!("{before}{after}")
}

fn is_refused_by_its_shell(what: &str, text: &str, shell: usize) {
    let answered = step::read(text, 1.0);

    assert_eq!(
        answered.as_ref().err(),
        Some(&Unread::EmptyShell { shell }),
        "{what}: {}",
        told(&answered)
    );
}

#[test]
fn a_file_whose_only_solid_lists_no_face_is_refused_by_the_shell_s_number() {
    let full = box_with_its_top_at(5.0);
    let its_shell = instances(&full, "CLOSED_SHELL")[0];
    let of_nothing = a_solid_listing_no_face();

    is_refused_by_its_shell(
        "a block whose shell lists none of its faces",
        &emptied(&full, its_shell),
        its_shell,
    );
    is_refused_by_its_shell(
        "a solid of a file that holds no face",
        &of_nothing,
        instances(&of_nothing, "CLOSED_SHELL")[0],
    );
}

#[test]
fn a_file_of_two_solids_one_of_them_empty_is_refused_whole_whichever_comes_first() {
    let (text, [first, second]) = two_blocks();

    is_refused_by_its_shell("the first one empty", &emptied(&text, first), first);
    is_refused_by_its_shell("the second one empty", &emptied(&text, second), second);
}

#[test]
fn a_solid_with_a_void_is_refused_by_whichever_of_its_shells_is_empty() {
    let (text, [outer, void]) = a_box_with_a_void();

    is_refused_by_its_shell("its void's shell empty", &emptied(&text, void), void);
    is_refused_by_its_shell("its outer shell empty", &emptied(&text, outer), outer);
}

#[test]
fn an_empty_shell_is_answered_before_a_broken_face_of_the_same_solid() {
    const NOWHERE: usize = 999_999;
    let (text, [outer, void]) = a_box_with_a_void();
    let [before, faces, after] = around_the_faces_of(&text, outer);
    let broken = format!("{before}#{NOWHERE},{faces}{after}");
    assert_eq!(
        step::read(&broken, 1.0).err(),
        Some(Unread::Malformed {
            entity: Some(NOWHERE)
        }),
        "the outer shell naming a face the file does not hold, its void's shell full"
    );

    is_refused_by_its_shell(
        "the outer shell naming a face the file does not hold, its void's shell empty",
        &emptied(&broken, void),
        void,
    );
}

#[test]
fn the_same_files_open_with_every_shell_full() {
    let hand_written = alone("the block", &box_with_its_top_at(5.0));
    is_sound("the block", &hand_written, 6, 24.0);

    let (text, _) = a_box_with_a_void();
    let voided = alone("the box with a void", &text);
    is_sound("the box with a void", &voided, 12, 63_000.0);

    let (text, _) = two_blocks();
    let answered = step::read(&text, 1.0);
    let Ok([first, second]) = answered.as_deref() else {
        panic!("the two blocks are not both read: {}", told(&answered));
    };
    encloses("the first block", first, 6_000.0);
    encloses("the second block", second, 200.0);
}

#[test]
fn a_body_holding_no_matter_is_not_written() {
    for (what, body) in holding_nothing() {
        assert_eq!(step::of(&body, 1.0).err(), Some(Unwritten::Empty), "{what}");
        assert_eq!(
            step::of_bodies(&[body], 1.0).err(),
            Some(Unwritten::Empty),
            "{what}, as the one body of a part"
        );
    }
}

#[test]
fn an_empty_body_beside_a_full_one_refuses_them_both_whichever_comes_first() {
    for (what, empty) in holding_nothing() {
        assert_eq!(
            step::of_bodies(&[empty.clone(), a_block()], 1.0).err(),
            Some(Unwritten::Empty),
            "{what}, then a block"
        );
        assert_eq!(
            step::of_bodies(&[a_block(), empty], 1.0).err(),
            Some(Unwritten::Empty),
            "a block, then {what}"
        );
    }
}

#[test]
fn the_volume_of_a_body_holding_no_matter_is_zero_with_no_minus_sign() {
    for (what, body) in holding_nothing() {
        let volume = body.volume();

        assert!(
            volume == 0.0 && volume.is_sign_positive(),
            "{what} encloses {volume:?} mm³"
        );
    }
}
