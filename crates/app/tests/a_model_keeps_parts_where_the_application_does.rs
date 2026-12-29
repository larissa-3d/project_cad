//! With no folder named, a model's part goes in the folder the application
//! keeps its parts in, settled as a launch of the application settles it: the
//! documents folder of the user, and the `CAO` folder of an earlier version
//! renamed first, its parts and the recent ones following. The rule itself is
//! held by `crates/app/src/remembered/tests.rs`.
//!
//! - `the_folder_of_an_earlier_version_is_settled_as_a_launch_does`
//!
//! It is tried under a home folder of its own, which only Unix takes from the
//! environment.

#![cfg(unix)]

mod mcp_client;

use std::path::{Path, PathBuf};

use larissa_app::adapters::files::DiskFiles;
use larissa_prefs::{Locations, RecentList};
use mcp_client::{Client, Folder};
use serde_json::{Value, json};

/// Where the platform puts things for a user at home there, saying to a Linux
/// that the documents are in `Documents`.
fn a_user_at(home: &Path) -> Locations {
    let documents = home.join("Documents");
    std::fs::create_dir_all(&documents).expect("a documents folder");
    let (config, data) = match cfg!(target_os = "macos") {
        true => {
            let both = home.join("Library/Application Support/dev.cao.cao");
            (both.clone(), both)
        }
        false => {
            std::fs::create_dir_all(home.join(".config")).expect("a config folder");
            std::fs::write(
                home.join(".config/user-dirs.dirs"),
                "XDG_DOCUMENTS_DIR=\"$HOME/Documents\"\n",
            )
            .expect("the user's folders are said");
            (home.join(".config/cao"), home.join(".local/share/cao"))
        }
    };
    Locations {
        config,
        data,
        documents: Some(documents),
    }
}

fn answered(client: &mut Client, tool: &str, arguments: Value) -> Value {
    let called = client.call(tool, arguments);
    assert!(!called.is_error, "{tool} was refused: {}", called.text);
    let told: Value = serde_json::from_str(&called.text).expect("JSON");
    told["answer"].clone()
}

#[test]
fn the_folder_of_an_earlier_version_is_settled_as_a_launch_does() {
    let home = Folder::new("a_home_folder");
    let at = a_user_at(home.path());
    let earlier = home.path().join("Documents/CAO");
    let settled = home.path().join("Documents/Larissa 3D");
    let mut client = Client::start_at_home(home.path());
    client.initialize();
    answered(
        &mut client,
        "create_part",
        json!({"name": "Old", "folder": earlier}),
    );
    assert!(client.close_and_wait());
    let mut recents = RecentList::default();
    recents.push(earlier.join("Old.lpart"), "Old", chrono::Utc::now());
    recents.save(&DiskFiles, &at).expect("the recents are kept");

    let mut client = Client::start_at_home(home.path());
    client.initialize();
    let made = answered(&mut client, "create_part", json!({"name": "New"}));

    assert_eq!(made["path"], json!(settled.join("New.lpart")));
    assert!(!earlier.exists(), "the parts of before stay in CAO");
    assert!(settled.join("Old.lpart").exists());
    let listed = answered(&mut client, "list_parts", json!({}));
    let names: Vec<&Value> = listed["parts"]
        .as_array()
        .expect("a list of parts")
        .iter()
        .map(|part| &part["name"])
        .collect();
    assert_eq!(names.len(), 2, "{listed}");
    let kept: Vec<PathBuf> = RecentList::load(&DiskFiles, &at)
        .expect("the recents are read")
        .entries()
        .iter()
        .map(|entry| entry.path.clone())
        .collect();
    assert_eq!(kept, [settled.join("Old.lpart")]);
}
