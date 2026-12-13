//! Messages of `hirzlad` for the administrator (ADR 0096): usage, errors, `hirzlad admin`.
//!
//! Only text shown to a person goes through the catalog. The protocol codes, the exit codes,
//! the subcommands and options, and the startup lines of `serve` (`listening …`, `bounds: …`,
//! read by supervisors and log pipelines) never change with the language.

use std::fmt::Display;

use hirzla_server::ServerError;

/// The catalog of `hirzlad`, French first.
pub static CATALOG: hirzla_i18n::Catalog = hirzla_i18n::catalog!("../locales");

/// The text of `key` in the current language.
pub fn tr(key: &str) -> String {
    CATALOG.t(key)
}

/// The text of `key` in the current language, with its values put in.
pub fn trf(key: &str, args: &[(&str, &dyn Display)]) -> String {
    CATALOG.fmt(key, args)
}

/// The text of `key.one` or `key.other` chosen by `n`, in the current language.
pub fn trp(key: &str, n: u64, args: &[(&str, &dyn Display)]) -> String {
    CATALOG.plural(key, n, args)
}

/// The details of [`ServerError::Config`], written in English where they are raised (library
/// and binary), and the key of their translation. A detail missing here is shown as written.
pub const CONFIG_DETAILS: &[(&str, &str)] = &[
    ("unexpected argument", "config.unexpected_argument"),
    ("missing value", "config.missing_value"),
    ("repeated option", "config.repeated_option"),
    ("missing option", "config.missing_option"),
    ("unknown option", "config.unknown_option"),
    ("unknown command", "config.unknown_command"),
    ("threshold", "config.threshold"),
    ("shares", "config.shares"),
    ("quorum: 2 <= threshold <= shares", "config.quorum"),
    ("the address is hirzla://HOST[:PORT]", "config.address"),
    ("the CA is too large for a link", "config.ca_too_large"),
    ("an address is IP:port, never a name", "config.ip_address"),
    (
        "a connection ceiling is a whole number",
        "config.ceiling_number",
    ),
    ("a connection ceiling cannot be zero", "config.ceiling_zero"),
    (
        "a connection ceiling is at most 65536",
        "config.ceiling_max",
    ),
    (
        "the authentication deadline is in seconds",
        "config.deadline_seconds",
    ),
    (
        "a connection deadline cannot be zero",
        "config.deadline_zero",
    ),
    (
        "the authentication deadline is 10 to 3600 seconds",
        "config.deadline_range",
    ),
    (
        "the per-source ceiling cannot exceed the total ceiling",
        "config.per_source",
    ),
    (
        "the retention of late operations is a number of days",
        "config.retention_days",
    ),
    (
        "the retention of late operations is 8 to 365 days",
        "config.retention_range",
    ),
    (
        "the administration port must differ from the device port",
        "config.same_port",
    ),
    (
        "unreadable certificate file",
        "config.unreadable_certificate",
    ),
    ("malformed certificate file", "config.malformed_certificate"),
    ("empty certificate file", "config.empty_certificate"),
    ("unreadable private key", "config.unreadable_key"),
    ("invalid CA certificate", "config.invalid_ca"),
];

/// The administrator's message for an error of `hirzlad`: the same information as the
/// English `Display`, in the current language.
pub fn error_text(e: &ServerError) -> String {
    error_text_in(hirzla_i18n::current(), e)
}

/// [`error_text`] in a given language.
fn error_text_in(locale: hirzla_i18n::Locale, e: &ServerError) -> String {
    let t = |key: &str| CATALOG.fmt_in(locale, key, &[]);
    let key = match e {
        ServerError::Malformed => "error.malformed",
        ServerError::Crypto => "error.crypto",
        ServerError::Sealed => "error.sealed",
        ServerError::SealUnavailable => "error.seal_unavailable",
        ServerError::ShareRefused => "error.share_refused",
        ServerError::Storage => "error.storage",
        ServerError::Audit => "error.audit",
        ServerError::Tls => "error.tls",
        ServerError::Protocol => "error.protocol",
        ServerError::Io(_) => "error.io",
        ServerError::Config(detail) => {
            let detail = CONFIG_DETAILS
                .iter()
                .find(|(english, _)| english == detail)
                .map_or_else(|| (*detail).to_owned(), |(_, key)| t(key));
            return CATALOG.fmt_in(locale, "error.config", &[("detail", &detail)]);
        }
        ServerError::Refused(code) => {
            return CATALOG.fmt_in(locale, "error.refused", &[("code", code)])
        }
        _ => return e.to_string(),
    };
    t(key)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use hirzla_i18n::Locale;

    /// The sources of the binary, where the keys are used.
    const SOURCES: &[&str] = &[
        include_str!("main.rs"),
        include_str!("admin.rs"),
        include_str!("i18n.rs"),
    ];

    /// The string literals of the sources shaped like a key of the catalog: a known first
    /// segment, then dotted lowercase words (`"admin.status"`, `"error.config"`).
    fn literal_keys() -> Vec<String> {
        let fr = CATALOG.keys();
        let prefixes: Vec<&str> = fr.iter().filter_map(|k| k.split('.').next()).collect();
        let mut keys = Vec::new();
        for src in SOURCES {
            for (i, _) in src.match_indices('"') {
                let rest = &src[i + 1..];
                let len = rest
                    .find(|c: char| !(c.is_ascii_lowercase() || c == '_' || c == '.'))
                    .unwrap_or(rest.len());
                let part = &rest[..len];
                // A file name (`include_str!("admin.rs")`) is not a key.
                if !rest[len..].starts_with('"') || part.ends_with(".rs") {
                    continue;
                }
                let shaped = part.split('.').all(|w| !w.is_empty());
                let first = part.split('.').next().unwrap_or("");
                if shaped && (part.contains('.') || fr.contains(&part)) && prefixes.contains(&first)
                {
                    keys.push(part.to_owned());
                }
            }
        }
        keys
    }

    #[test]
    fn catalog_is_complete() {
        assert_eq!(CATALOG.check(), Vec::<String>::new());
    }

    #[test]
    fn every_used_key_exists_and_every_key_is_used() {
        let fr = CATALOG.keys();
        let used = literal_keys();
        for k in &used {
            let present = fr.contains(&k.as_str())
                || (fr.contains(&format!("{k}.one").as_str())
                    && fr.contains(&format!("{k}.other").as_str()));
            assert!(present, "key used but absent from fr.json: {k}");
        }
        for k in fr {
            let base = k
                .strip_suffix(".one")
                .or_else(|| k.strip_suffix(".other"))
                .unwrap_or(k);
            assert!(
                used.iter().any(|u| u == k || u == base),
                "key of fr.json never used: {k}"
            );
        }
    }

    /// Every detail of `ServerError::Config` raised by the server on its command line has
    /// its translation.
    #[test]
    fn every_config_detail_is_translated() {
        let sources = [
            include_str!("main.rs"),
            include_str!("tls.rs"),
            include_str!("net.rs"),
            include_str!("seal.rs"),
            include_str!("core.rs"),
        ];
        // Raised by the service, never by the command line.
        let service_only = ["account exists"];
        for src in sources {
            for (i, _) in src.match_indices("ServerError::Config(\"") {
                let rest = &src[i + "ServerError::Config(\"".len()..];
                let detail = &rest[..rest.find('"').unwrap()];
                assert!(
                    service_only.contains(&detail)
                        || CONFIG_DETAILS.iter().any(|(d, _)| *d == detail),
                    "untranslated configuration detail: {detail}"
                );
            }
        }
        // Details split over several lines.
        for src in sources {
            for (i, _) in src.match_indices("ServerError::Config(\n") {
                let rest = &src[i..];
                let open = rest.find('"').unwrap() + 1;
                let detail = &rest[open..open + rest[open..].find('"').unwrap()];
                assert!(
                    CONFIG_DETAILS.iter().any(|(d, _)| *d == detail),
                    "untranslated configuration detail: {detail}"
                );
            }
        }
    }

    #[test]
    fn errors_are_rendered_in_each_language() {
        let e = ServerError::Config("a connection ceiling cannot be zero");
        assert_eq!(
            error_text_in(Locale::Fr, &e),
            "configuration non valide : un plafond de connexions ne peut pas être nul"
        );
        assert_eq!(error_text_in(Locale::En, &e), e.to_string());
        assert_eq!(
            error_text_in(Locale::De, &ServerError::Config("not in the table")),
            "ungültige Konfiguration: not in the table"
        );
        assert_eq!(
            error_text_in(Locale::En, &ServerError::Config("not in the table")),
            "invalid configuration: not in the table"
        );
        assert_eq!(
            error_text_in(Locale::En, &ServerError::Refused(7)),
            ServerError::Refused(7).to_string()
        );
    }
}
