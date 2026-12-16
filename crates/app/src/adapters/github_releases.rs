//! The latest release, asked of GitHub's API over HTTPS. The version this build
//! is, in the User-Agent GitHub requires, is all the request says about
//! whoever runs it.

use std::sync::Arc;
use std::time::Duration;

use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::ports::releases::{NoAnswer, Release, Releases};

/// Where GitHub answers with the latest release: it never names a draft nor a
/// pre-release there, and answers 404 while there is no other.
const LATEST: &str = "https://api.github.com/repos/larissa-3d/project_cad/releases/latest";

/// Where every page GitHub names stands. A page is handed to the system's
/// browser, so one named elsewhere, or over another scheme, is not taken.
const GITHUB_PAGES: &str = "https://github.com/";

/// How long the whole question may take, from resolving the name to the last
/// byte of the answer.
const PATIENCE: Duration = Duration::from_secs(10);

/// The releases published on the project's GitHub page.
pub struct GithubReleases {
    /// The version this build is.
    version: &'static str,
}

impl GithubReleases {
    pub fn asked_by(version: &'static str) -> Self {
        Self { version }
    }
}

impl Releases for GithubReleases {
    fn latest(&self) -> Result<Option<Release>, NoAnswer> {
        let agent = ureq::Agent::config_builder()
            .tls_config(tls())
            .timeout_global(Some(PATIENCE))
            .http_status_as_error(false)
            .user_agent(format!("larissa-3d/{}", self.version))
            .accept("application/vnd.github+json")
            .build()
            .new_agent();
        let mut response = agent.get(LATEST).call().map_err(|_| NoAnswer)?;
        let status = response.status().as_u16();
        let body = response.body_mut().read_to_string().unwrap_or_default();
        answer_of(status, &body)
    }
}

/// What an answer of GitHub's says: the release its body names on a 200,
/// none on a 404, and no answer from any other status or from a body that does
/// not name both a tag and a page on GitHub.
pub fn answer_of(status: u16, body: &str) -> Result<Option<Release>, NoAnswer> {
    match status {
        200 => release_in(body).map(Some).ok_or(NoAnswer),
        404 => Ok(None),
        _ => Err(NoAnswer),
    }
}

fn release_in(body: &str) -> Option<Release> {
    let read: serde_json::Value = serde_json::from_str(body).ok()?;
    let field = |name: &str| read.get(name)?.as_str().map(str::to_owned);
    let page = field("html_url").filter(|page| page.starts_with(GITHUB_PAGES))?;
    Some(Release {
        version: field("tag_name")?,
        page,
    })
}

/// rustls on ring, trusting the certificates the platform trusts.
// ring's provider is deprecated for lacking post-quantum key exchange; the one
// rustls prefers, aws-lc-rs, is refused by about.toml's licences and needs
// cmake and NASM on Windows, and this request only reads public release data.
#[allow(deprecated)]
fn tls() -> TlsConfig {
    TlsConfig::builder()
        .provider(TlsProvider::Rustls)
        .root_certs(RootCerts::PlatformVerifier)
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .build()
}

#[cfg(test)]
mod tests;
