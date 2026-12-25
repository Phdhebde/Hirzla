//! Which web address of a secret may be opened in the browser (HIR-46, HIR-66), the same for
//! the desktop, Android and iOS applications.
//!
//! The interface names a secret and a site it shows, never an address: the address comes from
//! the vault, through the core, and only an `http` or `https` one is handed to the system.

use hirzla_vault::secret::url_host;
use zeroize::Zeroizing;

/// Longest address handed to the browser.
const MAX_URL: usize = 2048;

/// The address to open for one URL of a secret, or `None` when it is not a web address.
///
/// An address without a scheme (`exemple.fr/connexion`) is read as `https`. Any other scheme
/// (`file`, `javascript`, `ssh`…) is refused, and so are spaces, control characters and
/// double quotes, which a command line could split or misread.
#[must_use]
pub fn web_address(url: &str) -> Option<String> {
    let url = url.trim();
    if url.is_empty()
        || url.len() > MAX_URL
        || url
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || c == '"')
    {
        return None;
    }
    let (scheme, rest) = match url.split_once("://") {
        Some((scheme, rest)) => (scheme.to_ascii_lowercase(), rest),
        None => {
            // "mailto:x", "javascript:x": a colon before the first slash is a scheme.
            let head = url.split(['/', '?', '#']).next().unwrap_or_default();
            if head.contains(':') && !is_host_and_port(head) {
                return None;
            }
            ("https".to_owned(), url)
        }
    };
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = host.rsplit_once('@').map_or(host, |(_, h)| h);
    if host.is_empty() || host.starts_with(':') || host.starts_with('-') {
        return None;
    }
    Some(format!("{scheme}://{rest}"))
}

/// `exemple.fr:8443`: a host then a port of digits only.
fn is_host_and_port(s: &str) -> bool {
    s.rsplit_once(':').is_some_and(|(host, port)| {
        !host.is_empty() && !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit())
    })
}

/// The first web address among the URLs of a secret, or, given a host, the first one whose
/// host is that one (the hosts the record shows, ADR 0082).
#[must_use]
pub fn first_web_address(urls: &[Zeroizing<String>], host: Option<&str>) -> Option<String> {
    urls.iter().find_map(|u| {
        let address = web_address(u)?;
        match host {
            None => Some(address),
            Some(h) => url_host(&address)
                .is_some_and(|a| a.eq_ignore_ascii_case(h.trim()))
                .then_some(address),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_addresses_are_kept() {
        assert_eq!(
            web_address("https://exemple.fr/a?b=1&c=2").as_deref(),
            Some("https://exemple.fr/a?b=1&c=2")
        );
        assert_eq!(
            web_address("  http://exemple.fr  ").as_deref(),
            Some("http://exemple.fr")
        );
        assert_eq!(
            web_address("HTTPS://Exemple.fr").as_deref(),
            Some("https://Exemple.fr")
        );
        assert_eq!(
            web_address("exemple.fr/connexion").as_deref(),
            Some("https://exemple.fr/connexion")
        );
        assert_eq!(
            web_address("exemple.fr:8443/x").as_deref(),
            Some("https://exemple.fr:8443/x")
        );
        assert_eq!(
            web_address("https://[::1]:8443/").as_deref(),
            Some("https://[::1]:8443/")
        );
    }

    #[test]
    fn other_schemes_and_odd_characters_are_refused() {
        for bad in [
            "",
            "   ",
            "javascript:alert(1)",
            "file:///etc/passwd",
            "ftp://exemple.fr",
            "mailto:a@exemple.fr",
            "ssh://hote",
            "https://",
            "https:///chemin",
            "https://-oProxy=x",
            "https://exemple.fr/a b",
            "https://exemple.fr/\"x",
            "https://exemple.fr/\nx",
            "exemple.fr:abc",
        ] {
            assert_eq!(web_address(bad), None, "{bad:?}");
        }
        assert_eq!(
            web_address(&format!("https://exemple.fr/{}", "a".repeat(MAX_URL))),
            None
        );
    }

    #[test]
    fn the_first_web_address_wins() {
        let urls = [
            Zeroizing::new("android://com.exemple".to_owned()),
            Zeroizing::new("exemple.fr".to_owned()),
            Zeroizing::new("https://autre.fr".to_owned()),
        ];
        assert_eq!(
            first_web_address(&urls, None).as_deref(),
            Some("https://exemple.fr")
        );
        assert_eq!(first_web_address(&urls[..1], None), None);
    }

    #[test]
    fn a_site_of_the_record_opens_its_own_address() {
        let urls = [
            Zeroizing::new("android://com.exemple".to_owned()),
            Zeroizing::new("https://exemple.fr/connexion".to_owned()),
            Zeroizing::new("https://Autre.fr:8443/espace".to_owned()),
            Zeroizing::new("https://autre.fr/second".to_owned()),
        ];
        assert_eq!(
            first_web_address(&urls, Some("autre.fr")).as_deref(),
            Some("https://Autre.fr:8443/espace")
        );
        assert_eq!(
            first_web_address(&urls, Some("EXEMPLE.fr")).as_deref(),
            Some("https://exemple.fr/connexion")
        );
        // A host the secret has no web address on opens nothing, not another site.
        assert_eq!(first_web_address(&urls, Some("com.exemple")), None);
        assert_eq!(first_web_address(&urls, Some("inconnu.fr")), None);
        assert_eq!(first_web_address(&urls, Some("")), None);
    }
}
