//! What a model is refused when it makes a part. That one is made, saved and
//! open is held by every file here; a name already taken, by
//! `the_disk_and_the_session.rs`.
//!
//! - a name of blanks alone says `blanks`, and leaves the open part open —
//!   `a_part_with_a_blank_name_is_refused`
//! - with no folder of its own, `folder` is asked for —
//!   `with_nowhere_to_keep_parts_the_folder_is_asked_for`
//! - a folder the disk refuses leaves the open part open —
//!   `a_part_the_disk_refuses_is_not_made`

mod a_model_at_work;

use a_model_at_work::{Disk, Model};
use larissa_mcp::{Command, Session};
use serde_json::json;

#[test]
fn a_part_with_a_blank_name_is_refused() {
    let mut model = Model::with_a_sketch();
    for name in ["", "   "] {
        let said = model.refused("create_part", json!({"name": name}));
        assert!(said.contains("blanks"), "{said}");
    }
}

#[test]
fn with_nowhere_to_keep_parts_the_folder_is_asked_for() {
    let disk = Disk::empty();
    let mut session = Session::new(disk, chrono::Utc::now, None);
    let asked = Command::read("create_part", json!({"name": "Bracket"})).expect("it reads");

    let said = session
        .carry_out(asked)
        .expect_err("a part was put nowhere")
        .to_string();

    assert!(said.contains("give one as folder"), "{said}");
    assert!(session.document().is_none());
}

#[test]
fn a_part_the_disk_refuses_is_not_made() {
    let mut model = Model::with_a_sketch();
    model.disk.refuse_writes(true);
    let said = model.refused("create_part", json!({"name": "Plate"}));
    assert!(said.contains("Plate.lpart"), "{said}");
}
