//! Whether a newer version than this one is published: asked at most once a
//! day, on a thread of its own so that no frame waits for the network, and the
//! notice its answer earns. Nothing is ever downloaded: the notice names a
//! version and a page, and that is all.

use std::sync::mpsc::{self, Receiver, TryRecvError};

use chrono::{DateTime, Utc};
use larissa_prefs::{LatestRelease, VersionCheck};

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

    /// Decides the first time it is called, and calls `wake` once an answer
    /// is in. Not `wanted`, nothing is asked nor told. When the `last` check
    /// is under a day old at `now`, nothing is asked and the release it found
    /// is told of if it is newer. Otherwise the question is put. What that
    /// first call decided holds for the launch.
    pub fn ask(
        &mut self,
        wanted: bool,
        last: impl FnOnce() -> Option<VersionCheck>,
        now: DateTime<Utc>,
        wake: impl FnOnce() + Send + 'static,
    ) {
        let asking = std::mem::replace(&mut self.asking, Asking::Heard(None));
        self.asking = match asking {
            Asking::NotYet(_) if !wanted => Asking::Heard(None),
            Asking::NotYet(releases) => match last().filter(|check| !check.is_due(now)) {
                Some(check) => Asking::Heard(newer(check.latest.as_ref(), self.current)),
                None => {
                    let (told, heard) = mpsc::channel();
                    let asked = std::thread::Builder::new().spawn(move || {
                        // The shell may be gone by then, and nobody is left to tell.
                        let _ = told.send(releases.latest());
                        wake();
                    });
                    match asked {
                        Ok(_) => Asking::Waiting(heard),
                        Err(_) => Asking::Heard(None),
                    }
                }
            },
            asked => asked,
        };
    }

    /// The check to write down, heard at `now`, when the answer came in since
    /// the last call and named a release or nothing published. No answer is
    /// nothing to write: the next launch asks again.
    pub fn hear(&mut self, now: DateTime<Utc>) -> Option<VersionCheck> {
        let Asking::Waiting(heard) = &self.asking else {
            return None;
        };
        let answer = match heard.try_recv() {
            Ok(answer) => answer.ok(),
            Err(TryRecvError::Disconnected) => None,
            Err(TryRecvError::Empty) => return None,
        };
        let latest = answer.map(|release| release.map(LatestRelease::from));
        self.asking = Asking::Heard(newer(latest.clone().flatten().as_ref(), self.current));
        Some(VersionCheck {
            checked_at: now,
            latest: latest?,
        })
    }

    /// The newer version to tell of, once it is known and until it is
    /// dismissed.
    pub fn notice(&self) -> Option<&Notice> {
        match &self.asking {
            Asking::Heard(notice) => notice.as_ref(),
            _ => None,
        }
    }

    /// Tells of it no more, for the rest of the launch.
    pub fn dismiss(&mut self) {
        if let Asking::Heard(notice) = &mut self.asking {
            *notice = None;
        }
    }
}

impl From<Release> for LatestRelease {
    fn from(release: Release) -> Self {
        Self {
            version: release.version,
            page: release.page,
        }
    }
}

/// The notice `latest` earns when it is strictly newer than `current`; none
/// when there is none, or when either version cannot be read.
fn newer(latest: Option<&LatestRelease>, current: &str) -> Option<Notice> {
    let latest = latest?;
    let version = latest.version.strip_prefix('v').unwrap_or(&latest.version);
    let published = semver::Version::parse(version).ok()?;
    let running = semver::Version::parse(current).ok()?;
    (published > running).then(|| Notice {
        version: version.to_owned(),
        page: latest.page.clone(),
    })
}

#[cfg(test)]
mod tests;
