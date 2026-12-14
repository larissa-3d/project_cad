/// The version the about box reads: the release tag without its leading `v`,
/// or the package's own version when the build was given no tag.
pub fn version_shown<'a>(tag: Option<&'a str>, package: &'a str) -> &'a str {
    tag.map(|tag| tag.strip_prefix('v').unwrap_or(tag))
        .filter(|version| !version.is_empty())
        .unwrap_or(package)
}
