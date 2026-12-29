//! The way between the running application and the servers of the models
//! (`larissa-3d --mcp`): a Unix socket in a folder of the user's, a named pipe
//! on Windows, and never a port of the network. One line of JSON a message.
//!
//! Only the same user gets in. The folder is closed to the others on Unix. The
//! pipe is open to its owner alone on Windows; a name there is anybody's to
//! take first, though, and nothing tells a server who holds it.

use std::path::{Path, PathBuf};

use interprocess::local_socket::Name;
use interprocess::local_socket::prelude::*;
use larissa_prefs::Locations;

mod asking;
mod lines;
mod listening;

pub use asking::TheApplication;
pub use listening::{Listening, NotListening, listen};

/// The longest message there is, pictures and exports included: what is past
/// it is refused, and never kept whole in memory.
const LONGEST_MESSAGE: usize = 256 * 1024 * 1024;

/// Where the two meet.
#[derive(Clone, Debug)]
pub struct Address {
    folder: PathBuf,
    longest_message: usize,
}

impl Address {
    /// The one place both sides look for, short because a system holds the path
    /// of a socket to a hundred characters or so.
    pub fn of(locations: &Locations) -> Self {
        Self::in_folder(&locations.data.join("model"))
    }

    /// A folder that holds nothing else, made when it is listened at.
    pub fn in_folder(folder: &Path) -> Self {
        Self {
            folder: folder.to_path_buf(),
            longest_message: LONGEST_MESSAGE,
        }
    }

    /// The longest line said or heard there, in bytes: 256 MB unless this is
    /// called.
    pub fn taking_messages_of_at_most(self, bytes: usize) -> Self {
        Self {
            longest_message: bytes,
            ..self
        }
    }

    #[cfg(unix)]
    pub fn socket(&self) -> PathBuf {
        self.folder.join("s")
    }

    #[cfg(unix)]
    fn name(&self) -> std::io::Result<Name<'static>> {
        use interprocess::local_socket::GenericFilePath;

        self.socket().to_fs_name::<GenericFilePath>()
    }

    /// A pipe has no folder: its name says which, without the one character
    /// that no name holds.
    #[cfg(windows)]
    fn name(&self) -> std::io::Result<Name<'static>> {
        use interprocess::local_socket::GenericNamespaced;

        let folder = self.folder.to_string_lossy().replace('\\', "/");
        format!("larissa-3d {folder}").to_ns_name::<GenericNamespaced>()
    }
}
