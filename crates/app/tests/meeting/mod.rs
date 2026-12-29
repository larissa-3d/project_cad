//! Where a server and an application meet during one test: a folder of its own,
//! which holds the address and nothing else, and goes with the test. Its path is
//! short, the one of a Unix socket being held to a hundred characters or so.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use larissa_app::adapters::local_socket::Address;

pub struct Meeting(PathBuf);

impl Meeting {
    pub fn new() -> Self {
        static MADE: AtomicUsize = AtomicUsize::new(0);
        let short = match cfg!(unix) {
            true => PathBuf::from("/tmp"),
            false => std::env::temp_dir(),
        };
        let rank = MADE.fetch_add(1, Ordering::SeqCst);
        let folder = short.join(format!("l3-{}-{rank}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder to meet in");
        Self(folder)
    }

    pub fn folder(&self) -> &Path {
        &self.0
    }

    /// A folder nobody made yet.
    pub fn of_the_address(&self) -> PathBuf {
        self.0.join("model")
    }

    pub fn address(&self) -> Address {
        Address::in_folder(&self.of_the_address())
    }
}

impl Drop for Meeting {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
