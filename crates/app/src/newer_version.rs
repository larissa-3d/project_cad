//! Whether a newer version than this one is published: asked once, on a thread
//! of its own so that no frame waits for the network, and the notice its
//! answer earns. Nothing is ever downloaded: the notice names a version and a
//! page, and that is all.

use std::sync::mpsc::{self, Receiver, TryRecvError};

use crate::ports::releases::{NoAnswer, Release, Releases};

/// What a newer version is called, and where its page stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    /// The version, without the `v` its tag may carry.
    pub version: String,
    pub page: String,
}

/// The question put to the releases, from before it is asked to its answer.
pub struct NewerVersion {
    current: &'static str,
    asking: Asking,
}

enum Asking {
    NotYet(Box<dyn Releases>),
    Waiting(Receiver<Result<Option<Release>, NoAnswer>>),
    Heard(Option<Notice>),
}

impl NewerVersion {
    /// The question `releases` will be asked, this build being `current`.
    pub fn asking(releases: impl Releases + 'static, current: &'static str) -> Self {
        Self {
            current,
            asking: Asking::NotYet(Box::new(releases)),
        }
    }

    /// Puts the question the first time it is called, if it is `wanted`, and
    /// calls `wake` once its answer is in. What that first call decided holds
    /// for the launch.
    pub fn ask(&mut self, wanted: bool, wake: impl FnOnce() + Send + 'static) {
        let asking = std::mem::replace(&mut self.asking, Asking::Heard(None));
        self.asking = match asking {
            Asking::NotYet(_) if !wanted => Asking::Heard(None),
            Asking::NotYet(releases) => {
                let (told, heard) = mpsc::channel();
                std::thread::spawn(move || {
                    // The shell may be gone by then, and nobody is left to tell.
                    let _ = told.send(releases.latest());
                    wake();
                });
                Asking::Waiting(heard)
            }
            asked => asked,
        };
    }

    /// The newer version to tell of, once the answer is in and names one.
    pub fn notice(&mut self) -> Option<&Notice> {
        if let Asking::Waiting(heard) = &self.asking {
            match heard.try_recv() {
                Ok(answer) => {
                    let release = answer.ok().flatten();
                    self.asking = Asking::Heard(release.and_then(|r| newer(r, self.current)));
                }
                Err(TryRecvError::Disconnected) => self.asking = Asking::Heard(None),
                Err(TryRecvError::Empty) => {}
            }
        }
        match &self.asking {
            Asking::Heard(notice) => notice.as_ref(),
            _ => None,
        }
    }
}

/// The notice `release` earns when it is strictly newer than `current`; none
/// when either version cannot be read.
fn newer(release: Release, current: &str) -> Option<Notice> {
    let version = release
        .version
        .strip_prefix('v')
        .unwrap_or(&release.version);
    let published = semver::Version::parse(version).ok()?;
    let running = semver::Version::parse(current).ok()?;
    (published > running).then(|| Notice {
        version: version.to_owned(),
        page: release.page,
    })
}
