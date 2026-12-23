//! Languages of the Rust messages of the application (ADR 0096): errors, file pickers, the
//! notification area menu and its tooltip.
//!
//! The catalog is `locales/<language>.json`, French first. The language is the process's
//! (`hirzla_i18n::current`): at start the one kept in the preferences, else the system's,
//! else English; then the one the interface reports through `set_language`. Nothing here
//! changes an error code, a command name or anything sent to the core.

use std::fmt::Display;

pub use hirzla_i18n::Locale;

/// The catalog of the application's Rust messages.
pub static CATALOG: hirzla_i18n::Catalog = hirzla_i18n::catalog!("../locales");

/// The text of `key` in the current language.
#[must_use]
pub fn t(key: &str) -> String {
    CATALOG.t(key)
}

/// The text of `key` in the current language, with each `{name}` replaced by its value.
#[must_use]
pub fn fmt(key: &str, args: &[(&str, &dyn Display)]) -> String {
    CATALOG.fmt(key, args)
}

/// The text of `key.one` or `key.other` for `n`, in the current language.
#[must_use]
pub fn plural(key: &str, n: u64, args: &[(&str, &dyn Display)]) -> String {
    CATALOG.plural(key, n, args)
}

/// The language named by a stored or requested tag: exactly `fr`, `en`, `es`, `it` or `de`.
/// `None` for anything else, `en-GB` included: only the five tags are ever kept.
#[must_use]
pub fn exact_tag(tag: &str) -> Option<Locale> {
    Locale::parse(tag).filter(|l| l.tag() == tag)
}

/// The language at start: the one kept in the preferences, else the system's (the locale
/// variables, `HIRZLA_LANG` first), else English. The interface confirms or corrects it.
#[must_use]
pub fn startup_locale(chosen: Option<&str>) -> Locale {
    chosen
        .and_then(exact_tag)
        .or_else(Locale::from_env)
        .unwrap_or(hirzla_i18n::FALLBACK)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use std::collections::BTreeSet;

    /// Namespaces of the message keys: a string literal of the sources that starts with one
    /// of them, followed by a dot, is a key.
    const NAMESPACES: [&str; 7] = [
        "error.",
        "invalid.",
        "import.",
        "autotype.",
        "dialog.",
        "tray.",
        "update.",
    ];

    #[test]
    fn catalog_is_complete_in_every_language() {
        assert_eq!(CATALOG.check(), Vec::<String>::new());
    }

    /// Every string literal of `src` that looks like a key.
    fn keys_in_sources() -> BTreeSet<String> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = BTreeSet::new();
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            // This file names keys in its tests only.
            if path.extension().and_then(|e| e.to_str()) != Some("rs")
                || path.file_name().and_then(|n| n.to_str()) == Some("i18n.rs")
            {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            // A piece between two quotes made only of a namespace and key characters is a key.
            for piece in text.split('"') {
                let is_key = NAMESPACES
                    .iter()
                    .any(|ns| piece.len() > ns.len() && piece.starts_with(ns))
                    && piece
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "._".contains(c));
                if is_key {
                    found.insert(piece.to_owned());
                }
            }
        }
        found
    }

    #[test]
    fn every_key_used_exists_and_every_key_is_used() {
        let catalog: BTreeSet<&str> = CATALOG.keys().into_iter().collect();
        let used = keys_in_sources();
        let exists = |k: &str| catalog.contains(k) || catalog.contains(format!("{k}.one").as_str());
        let missing: Vec<&String> = used.iter().filter(|k| !exists(k)).collect();
        assert!(
            missing.is_empty(),
            "keys missing from the catalog: {missing:?}"
        );
        let unused: Vec<&&str> = catalog
            .iter()
            .filter(|k| {
                let base = k
                    .strip_suffix(".one")
                    .or_else(|| k.strip_suffix(".other"))
                    .unwrap_or(k);
                !used.contains(base)
            })
            .collect();
        assert!(unused.is_empty(), "keys never used: {unused:?}");
    }

    #[test]
    fn only_the_five_exact_tags_are_kept() {
        for l in Locale::ALL {
            assert_eq!(exact_tag(l.tag()), Some(l));
        }
        for bad in ["", "EN", "en-GB", "pt", "fr_FR", " de", "C"] {
            assert_eq!(exact_tag(bad), None, "{bad}");
        }
        assert_eq!(startup_locale(Some("it")), Locale::It);
    }

    #[test]
    fn messages_are_rendered_in_the_language_asked() {
        for (l, text) in [
            (Locale::Fr, "Perso : verrouillé"),
            (Locale::En, "Perso: locked"),
        ] {
            let state = CATALOG.fmt_in(l, "tray.state_locked", &[]);
            assert_eq!(
                CATALOG.fmt_in(
                    l,
                    "tray.vault_row",
                    &[("alias", &"Perso"), ("state", &state)]
                ),
                text
            );
        }
        assert_eq!(
            CATALOG.plural_in(Locale::Fr, "tray.tooltip_count", 2, &[("total", &3)]),
            "Hirzla : 2 coffres ouverts sur 3"
        );
    }
}
