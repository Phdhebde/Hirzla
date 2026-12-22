//! Messages of `hirzlad` for the administrator (ADR 0096): usage, errors, `hirzlad admin`.
//!
//! Only text shown to a person goes through the catalog. The protocol codes, the exit codes,
//! the subcommands and options, and the startup lines of `serve` (`listening …`, `bounds: …`,
//! read by supervisors and log pipelines) never change with the language.

use std::fmt::Display;

#[cfg(test)]
use hirzla_server::ConfigDetail;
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
            let detail = detail.key().map_or_else(|| detail.text().to_owned(), t);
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
        include_str!("error.rs"),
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

    /// Every detail of `ServerError::Config` that has a key finds it in the catalog, in
    /// every language (`catalog_is_complete`).
    #[test]
    fn every_config_key_exists() {
        let fr = CATALOG.keys();
        for d in ConfigDetail::ALL {
            if let Some(key) = d.key() {
                assert!(fr.contains(&key), "{d:?}: {key}");
            }
        }
    }

    #[test]
    fn errors_are_rendered_in_each_language() {
        let e = ServerError::Config(ConfigDetail::CeilingZero);
        assert_eq!(
            error_text_in(Locale::Fr, &e),
            "configuration non valide : un plafond de connexions ne peut pas être nul"
        );
        assert_eq!(error_text_in(Locale::En, &e), e.to_string());
        assert_eq!(
            error_text_in(
                Locale::De,
                &ServerError::Config(ConfigDetail::Net("not in the table"))
            ),
            "ungültige Konfiguration: not in the table"
        );
        assert_eq!(
            error_text_in(
                Locale::En,
                &ServerError::Config(ConfigDetail::Net("not in the table"))
            ),
            "invalid configuration: not in the table"
        );
        assert_eq!(
            error_text_in(Locale::En, &ServerError::Refused(7)),
            ServerError::Refused(7).to_string()
        );
    }
}
