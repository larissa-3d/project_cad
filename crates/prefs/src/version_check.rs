//! The last time the application asked whether a newer version is published,
//! and the release it was told of, so that a launch asks at most once a day.

use std::path::PathBuf;

use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use crate::locations::Locations;
use crate::ports::Files;
use crate::storage::StorageError;

/// A question answered: when, and the latest release the answer named, none
/// when nothing was published. The release is kept rather than whether it was
/// newer, which only the version running can tell.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionCheck {
    pub checked_at: DateTime<Utc>,
    pub latest: Option<LatestRelease>,
}

/// A release, as its tag and its page name it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LatestRelease {
    /// The tag as it is written, `v0.1.1` or `0.1.1`.
    pub version: String,
    pub page: String,
}

impl VersionCheck {
    /// Whether a day has gone by since this check at `now`, or `now` stands
    /// before it, the clock having been put back.
    pub fn is_due(&self, now: DateTime<Utc>) -> bool {
        !(TimeDelta::zero()..TimeDelta::days(1)).contains(&(now - self.checked_at))
    }

    fn state_path(at: &Locations) -> PathBuf {
        at.config.join("version_check.json")
    }

    /// The check written last; `None` when there is none, or when it cannot be
    /// read back, which costs one more question.
    pub fn load(files: &impl Files, at: &Locations) -> Option<Self> {
        serde_json::from_slice(&files.read(&Self::state_path(at)).ok()?).ok()
    }

    pub fn save(&self, files: &impl Files, at: &Locations) -> Result<(), StorageError> {
        let json = serde_json::to_string_pretty(self)?;
        Ok(files.write(&Self::state_path(at), json.as_bytes())?)
    }
}

#[cfg(test)]
mod tests;
