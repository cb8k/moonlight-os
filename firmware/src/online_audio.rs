//! Narrow URL policy for the first online audio import path.

/// Accept only direct HTTPS MP3 files hosted by Internet Archive domains.
/// Redirects are disabled by the caller, so this does not become an open proxy.
#[must_use]
pub fn is_allowed_archive_mp3_url(url: &str) -> bool {
    if url.len() > 512 || url.contains('#') || url.contains('@') {
        return false;
    }
    let Some(remainder) = url.strip_prefix("https://") else {
        return false;
    };
    let authority_end = remainder.find(['/', '?']).unwrap_or(remainder.len());
    let authority = &remainder[..authority_end];
    if authority.is_empty() || authority.contains(':') {
        return false;
    }
    let host = authority.to_ascii_lowercase();
    let internet_archive_host = host == "archive.org"
        || host == "www.archive.org"
        || host.strip_prefix("ia").is_some_and(|remainder| {
            remainder
                .split_once(".us.archive.org")
                .is_some_and(|(digits, suffix)| {
                    !digits.is_empty()
                        && digits.bytes().all(|byte| byte.is_ascii_digit())
                        && suffix.is_empty()
                })
        });
    if !internet_archive_host
        || host.starts_with('.')
        || host.len() > 253
        || !host
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
    {
        return false;
    }
    let path = remainder[authority_end..]
        .split('?')
        .next()
        .unwrap_or_default();
    path.to_ascii_lowercase().ends_with(".mp3")
        && !path.split('/').any(|part| part == ".." || part == ".")
}

/// Resolve an absolute or same-host redirect while retaining the host allowlist.
#[must_use]
pub fn resolve_archive_mp3_redirect(current_url: &str, location: &str) -> Option<String> {
    let target = if location.starts_with("https://") {
        location.to_string()
    } else if location.starts_with('/') {
        let remainder = current_url.strip_prefix("https://")?;
        let authority_end = remainder.find(['/', '?']).unwrap_or(remainder.len());
        format!("https://{}{location}", &remainder[..authority_end])
    } else {
        return None;
    };
    is_allowed_archive_mp3_url(&target).then_some(target)
}

#[cfg(test)]
mod tests {
    use super::{is_allowed_archive_mp3_url, resolve_archive_mp3_redirect};

    #[test]
    fn accepts_direct_archive_mp3_files_only() {
        assert!(is_allowed_archive_mp3_url(
            "https://archive.org/download/example/song.mp3"
        ));
        assert!(is_allowed_archive_mp3_url(
            "https://ia800500.us.archive.org/12/items/example/song.MP3?download=1"
        ));
        assert!(!is_allowed_archive_mp3_url(
            "https://archive.org/download/example/page.html"
        ));
        assert!(!is_allowed_archive_mp3_url(
            "http://archive.org/download/example/song.mp3"
        ));
    }

    #[test]
    fn blocks_credentials_ip_literals_and_other_hosts() {
        assert!(!is_allowed_archive_mp3_url(
            "https://user:pass@archive.org/download/example/song.mp3"
        ));
        assert!(!is_allowed_archive_mp3_url(
            "https://127.0.0.1/download/example/song.mp3"
        ));
        assert!(!is_allowed_archive_mp3_url(
            "https://archive.org.evil.example/download/example/song.mp3"
        ));
        assert!(!is_allowed_archive_mp3_url(
            "https://archive.org:8443/download/example/song.mp3"
        ));
        assert!(!is_allowed_archive_mp3_url(
            "https://random.archive.org/download/example/song.mp3"
        ));
    }

    #[test]
    fn redirects_stay_on_archive_mirrors_and_keep_mp3_suffix() {
        assert_eq!(
            resolve_archive_mp3_redirect(
                "https://archive.org/download/id/song.mp3",
                "https://ia800500.us.archive.org/12/items/id/song.mp3"
            ),
            Some("https://ia800500.us.archive.org/12/items/id/song.mp3".into())
        );
        assert_eq!(
            resolve_archive_mp3_redirect(
                "https://archive.org/download/id/song.mp3",
                "https://evil.example/song.mp3"
            ),
            None
        );
        assert_eq!(
            resolve_archive_mp3_redirect(
                "https://archive.org/download/id/song.mp3",
                "/download/id/new.mp3"
            ),
            Some("https://archive.org/download/id/new.mp3".into())
        );
    }

    #[test]
    fn rejects_oversized_and_traversal_urls() {
        assert!(!is_allowed_archive_mp3_url(&format!(
            "https://archive.org/{}.mp3",
            "a".repeat(520)
        )));
        assert!(!is_allowed_archive_mp3_url(
            "https://archive.org/download/../private/song.mp3"
        ));
    }
}
