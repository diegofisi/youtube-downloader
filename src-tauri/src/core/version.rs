//! Dotted numeric versions: app releases (`v1.2.0`) and yt-dlp's dates (`2026.12.12`).

/// Parses `v1.2.0` / `2026.12.12`; None for anything else (pre-releases, paths, junk).
pub fn parse(version: &str) -> Option<Vec<u64>> {
    let v = version.trim();
    v.strip_prefix('v')
        .unwrap_or(v)
        .split('.')
        .map(|part| part.parse().ok())
        .collect()
}

/// Is `candidate` strictly newer? An unreadable candidate never is; an unreadable
/// current version always loses.
pub fn is_newer(candidate: &str, current: &str) -> bool {
    parse(candidate).is_some_and(|c| parse(current).is_none_or(|cur| c > cur))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_numerically_not_alphabetically() {
        assert!(is_newer("v1.10.0", "1.9.9"));
        assert!(!is_newer("v1.2.0", "1.2.0"));
        assert!(!is_newer("1.1.5", "1.2.0"));
        assert!(is_newer("2026.12.12", "2026.08.19"));
        assert!(is_newer("2026.12.12.1", "2026.12.12"));
    }

    #[test]
    fn unreadable_versions_never_trigger_an_update() {
        assert!(!is_newer("nightly", "1.0.0"));
        assert!(!is_newer("1.2.0-beta", "1.0.0"));
        assert!(!is_newer("../../evil", "1.0.0"));
        assert!(is_newer("1.0.0", ""));
    }
}
