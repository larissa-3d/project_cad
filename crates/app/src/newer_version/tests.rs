//! What app · newer_version.rs is held to.
//!
//! Closes #1187.
//! - found in review: a build as new as the release published, or newer, is
//!   told of nothing — a development build ahead of the last release included
//!   — `a_build_as_new_as_the_published_release_or_newer_is_told_of_nothing`
//! - found in review: a pre-release is told of the release it comes before,
//!   its tag's `v` left out — `a_pre_release_is_told_of_the_release_it_comes_before`
//! - found in review: a tag that is no version is told of nothing —
//!   `a_tag_that_is_no_version_is_told_of_nothing`

use super::*;

/// Where a release's page stands, whichever it is: what is compared is the
/// version alone.
const PAGE: &str = "https://github.com/larissa-3d/project_cad/releases/tag/v0.2.0";

/// The latest release, tagged `tag`.
fn published(tag: &str) -> LatestRelease {
    LatestRelease {
        version: tag.to_owned(),
        page: PAGE.to_owned(),
    }
}

#[test]
fn a_build_as_new_as_the_published_release_or_newer_is_told_of_nothing() {
    for (running, tag) in [
        ("0.2.0", "v0.2.0"),
        ("0.2.0", "0.2.0"),
        ("0.2.1", "v0.2.0"),
        ("0.3.0-dev", "v0.2.0"),
        ("1.0.0", "v0.2.0"),
    ] {
        assert_eq!(
            newer(Some(&published(tag)), running),
            None,
            "running {running} with {tag} published, a newer version is told of",
        );
    }
}

#[test]
fn a_pre_release_is_told_of_the_release_it_comes_before() {
    assert_eq!(
        newer(Some(&published("v0.2.0")), "0.2.0-rc.1"),
        Some(Notice {
            version: "0.2.0".to_owned(),
            page: PAGE.to_owned(),
        }),
        "running 0.2.0-rc.1 with v0.2.0 published, the release it comes before is not told \
         of as it should be",
    );
}

#[test]
fn a_tag_that_is_no_version_is_told_of_nothing() {
    for tag in ["latest", "v0.2", "version-0.2.0", "v", ""] {
        assert_eq!(
            newer(Some(&published(tag)), "0.1.0"),
            None,
            "running 0.1.0 with a release tagged {tag:?}, a newer version is told of",
        );
    }
}
