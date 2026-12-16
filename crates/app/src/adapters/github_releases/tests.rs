//! What app · adapters/github_releases.rs is held to.
//!
//! Closes #1187.
//! - GitHub's answer reads as the latest release on a 200 —
//!   `a_latest_release_answered_by_github_reads_as_its_tag_and_its_page`, on a
//!   body shaped as the one `releases/latest` gives, its many other fields
//!   left unread
//! - as nothing published on a 404, the answer while the only release is a
//!   pre-release — `github_answering_not_found_means_nothing_is_published`
//! - as no answer on any other status: a refusal for asking too often, a
//!   failure of GitHub's — `a_refusal_or_a_failure_of_github_s_is_no_answer`
//! - and as no answer on a 200 whose body names no page, or is no JSON at all,
//!   as a captive portal's page is — `a_body_naming_no_page_or_no_json_is_no_answer`
//! - found in review: a page that is not on GitHub over HTTPS is no answer,
//!   since the page is handed to the system's browser and a middlebox the
//!   system trusts could name another scheme or another host —
//!   `a_page_off_github_s_own_https_is_no_answer`
//! - found in review: the page is held to `https://github.com/` rather than to
//!   the repository's path, which has changed twice and which GitHub names
//!   anew — `a_page_on_github_under_another_repository_s_name_is_still_read`
//!
//! The question itself, put over the network, is reached by no test: what is
//! held here is how its answer is read, which is where a release named wrongly
//! would come from.

use super::*;

/// What `releases/latest` answers for a published release, abridged: the
/// fields the notice reads among many it does not.
const A_LATEST_RELEASE: &str = r#"{
  "url": "https://api.github.com/repos/larissa-3d/project_cad/releases/187654321",
  "assets_url": "https://api.github.com/repos/larissa-3d/project_cad/releases/187654321/assets",
  "html_url": "https://github.com/larissa-3d/project_cad/releases/tag/v0.2.0",
  "id": 187654321,
  "author": {
    "login": "El-Tome",
    "id": 12345678,
    "type": "User",
    "site_admin": false
  },
  "node_id": "RE_kwDOLarissa3d4ZoAAA",
  "tag_name": "v0.2.0",
  "target_commitish": "main",
  "name": "Larissa 3D 0.2.0",
  "draft": false,
  "prerelease": false,
  "created_at": "2027-01-10T09:12:44Z",
  "published_at": "2027-01-10T09:30:02Z",
  "assets": [
    {
      "name": "larissa-3d-0.2.0-x86_64.AppImage",
      "content_type": "application/octet-stream",
      "size": 48213504,
      "download_count": 3,
      "browser_download_url": "https://github.com/larissa-3d/project_cad/releases/download/v0.2.0/larissa-3d-0.2.0-x86_64.AppImage"
    }
  ],
  "tarball_url": "https://api.github.com/repos/larissa-3d/project_cad/tarball/v0.2.0",
  "zipball_url": "https://api.github.com/repos/larissa-3d/project_cad/zipball/v0.2.0",
  "body": "What changed since 0.1.0."
}"#;

/// What GitHub answers when no release is published but pre-releases.
const NOT_FOUND: &str = r#"{
  "message": "Not Found",
  "documentation_url": "https://docs.github.com/rest/releases/releases#get-the-latest-release",
  "status": "404"
}"#;

/// What GitHub answers to a machine that asked too often in the hour.
const RATE_LIMITED: &str = r#"{
  "message": "API rate limit exceeded for 203.0.113.7. (But here's the good news: Authenticated requests get a higher rate limit. Check out the documentation for more details.)",
  "documentation_url": "https://docs.github.com/rest/overview/resources-in-the-rest-api#rate-limiting"
}"#;

#[test]
fn a_latest_release_answered_by_github_reads_as_its_tag_and_its_page() {
    assert_eq!(
        answer_of(200, A_LATEST_RELEASE),
        Ok(Some(Release {
            version: "v0.2.0".to_owned(),
            page: "https://github.com/larissa-3d/project_cad/releases/tag/v0.2.0".to_owned(),
        })),
        "the latest release GitHub names is read as another one",
    );
}

#[test]
fn github_answering_not_found_means_nothing_is_published() {
    assert_eq!(
        answer_of(404, NOT_FOUND),
        Ok(None),
        "a 404 from GitHub is read as something else than nothing published",
    );
}

#[test]
fn a_refusal_or_a_failure_of_github_s_is_no_answer() {
    for (status, body) in [
        (403, RATE_LIMITED),
        (429, RATE_LIMITED),
        (500, ""),
        (503, "<html><body>Unicorn!</body></html>"),
    ] {
        assert_eq!(
            answer_of(status, body),
            Err(NoAnswer),
            "a {status} from GitHub is read as an answer",
        );
    }
}

#[test]
fn a_body_naming_no_page_or_no_json_is_no_answer() {
    let without_its_page = A_LATEST_RELEASE.replace(
        r#""html_url": "https://github.com/larissa-3d/project_cad/releases/tag/v0.2.0","#,
        "",
    );
    assert!(
        !without_its_page.contains("html_url"),
        "the fixture still names its page",
    );
    let without_its_tag = A_LATEST_RELEASE.replace(r#""tag_name": "v0.2.0","#, "");
    assert!(
        !without_its_tag.contains("tag_name"),
        "the fixture still names its tag",
    );

    for (what, body) in [
        ("a release naming no page", without_its_page.as_str()),
        ("a release naming no tag", without_its_tag.as_str()),
        (
            "a captive portal's page",
            "<!DOCTYPE html><html><head><title>Wi-Fi</title></head></html>",
        ),
        ("nothing at all", ""),
    ] {
        assert_eq!(
            answer_of(200, body),
            Err(NoAnswer),
            "a 200 carrying {what} is read as an answer",
        );
    }
}

/// The page the latest release names, as `A_LATEST_RELEASE` writes it.
const ITS_PAGE: &str = "https://github.com/larissa-3d/project_cad/releases/tag/v0.2.0";

/// `A_LATEST_RELEASE` naming `page` as its page.
fn the_latest_release_on(page: &str) -> String {
    let body = A_LATEST_RELEASE.replace(
        &format!(r#""html_url": "{ITS_PAGE}""#),
        &format!(r#""html_url": "{page}""#),
    );
    assert!(
        body.contains(&format!(r#""html_url": "{page}""#)),
        "the fixture does not name {page} as its page",
    );
    body
}

#[test]
fn a_page_off_github_s_own_https_is_no_answer() {
    for page in [
        "file:///etc/passwd",
        "javascript:alert(document.cookie)",
        "http://github.com/larissa-3d/project_cad/releases/tag/v0.2.0",
        "https://evil.example/larissa-3d/project_cad/releases/tag/v0.2.0",
        "https://github.com.evil.example/larissa-3d/project_cad/releases/tag/v0.2.0",
        "https://github.com@evil.example/larissa-3d/project_cad/releases/tag/v0.2.0",
    ] {
        assert_eq!(
            answer_of(200, &the_latest_release_on(page)),
            Err(NoAnswer),
            "a release whose page is {page} is read as an answer, and its page would be handed \
             to the browser",
        );
    }
}

#[test]
fn a_page_on_github_under_another_repository_s_name_is_still_read() {
    let renamed = "https://github.com/larissa-3d/larissa/releases/tag/v0.2.0";
    assert_eq!(
        answer_of(200, &the_latest_release_on(renamed)),
        Ok(Some(Release {
            version: "v0.2.0".to_owned(),
            page: renamed.to_owned(),
        })),
        "a release on GitHub under the repository's next name is refused",
    );
}
