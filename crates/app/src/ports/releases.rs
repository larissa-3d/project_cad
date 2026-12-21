//! What the shell asks of the place its releases are published: the latest
//! one, its version and its page, and nothing else. A newer version is shown,
//! never fetched.

/// The releases of the application, as they are published.
pub trait Releases: Send {
    /// The latest release, drafts and pre-releases left out; `None` when none
    /// is published, `NoAnswer` when the question could not be put or its
    /// answer could not be read.
    fn latest(&self) -> Result<Option<Release>, NoAnswer>;
}

/// A release, as its tag and its page name it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    /// The tag as it is written, `v0.1.1` or `0.1.1`.
    pub version: String,
    /// Where its page stands, for a browser to open.
    pub page: String,
}

/// No answer was had: the network cut, or an answer that could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoAnswer;
