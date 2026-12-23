//! Messages of the core process on its standard error (ADR 0096): usage and startup errors.
//!
//! The core's log, its protocol codes and its exit codes never change with the language. The
//! language is chosen by the entry point of `hirzla-core` ([`crate::daemon::main`]); elsewhere
//! (Android, iOS) it stays French, the reference.

use std::fmt::Display;

/// The catalog of the core, French first.
pub(crate) static CATALOG: hirzla_i18n::Catalog = hirzla_i18n::catalog!("../locales");

/// The text of `key` in the current language.
pub(crate) fn tr(key: &str) -> String {
    CATALOG.t(key)
}

/// The text of `key` in the current language, with its values put in.
pub(crate) fn trf(key: &str, args: &[(&str, &dyn Display)]) -> String {
    CATALOG.fmt(key, args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hirzla_i18n::Locale;

    /// The sources where the keys are used.
    const SOURCES: &[&str] = &[
        include_str!("daemon.rs"),
        include_str!("i18n.rs"),
        include_str!("messages.rs"),
    ];

    /// The quoted words of the sources shaped like a key: dotted lowercase words with a known
    /// first segment, or a key without a dot that the catalog holds.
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
                if !rest[len..].starts_with('"') || part.split('.').any(str::is_empty) {
                    continue;
                }
                let first = part.split('.').next().unwrap_or("");
                if (part.contains('.') || fr.contains(&part)) && prefixes.contains(&first) {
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
        // A plural is named without its category: `key` stands for `key.one` and `key.other`.
        let base = |k: &str| {
            k.strip_suffix(".one")
                .or_else(|| k.strip_suffix(".other"))
                .map(str::to_owned)
        };
        for k in &used {
            assert!(
                fr.iter().any(|f| f == k || base(f).as_ref() == Some(k)),
                "key used but absent from fr.json: {k}"
            );
        }
        for k in fr {
            assert!(
                used.iter().any(|u| u == k || base(k).as_ref() == Some(u)),
                "key of fr.json never used: {k}"
            );
        }
    }

    #[test]
    fn usage_keeps_the_options_in_every_language() {
        for l in Locale::ALL {
            let usage = CATALOG.fmt_in(l, "usage", &[]);
            for option in [
                "--socket",
                "--vault-id",
                "--provisional",
                "--allow-browser-exe",
                "--client-signatures required|off",
                "--client-manifest",
            ] {
                assert!(usage.contains(option), "{l:?}: {option}");
            }
        }
        assert_eq!(
            CATALOG.fmt_in(Locale::En, "error", &[("message", &"x")]),
            "hirzla-core: x"
        );
    }
}
