//! The texts of the shared screens, in the five languages (ADR 0096), French first. The
//! language is the process's (`hirzla_i18n::current`).

use std::fmt::Display;

static CATALOG: hirzla_i18n::Catalog = hirzla_i18n::catalog!("../locales");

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
    use std::collections::BTreeSet;

    /// The sources that name keys.
    const SOURCES: [&str; 4] = [
        include_str!("org/mod.rs"),
        include_str!("org/text.rs"),
        include_str!("org/form.rs"),
        include_str!("org/screen.rs"),
    ];

    #[test]
    fn catalog_is_complete_in_every_language() {
        assert_eq!(CATALOG.check(), Vec::<String>::new());
    }

    #[test]
    fn every_key_used_exists_and_every_key_is_used() {
        let known: BTreeSet<&str> = CATALOG.keys().into_iter().collect();
        let families: BTreeSet<&str> = known.iter().filter_map(|k| k.split('.').next()).collect();
        let used: BTreeSet<&str> = SOURCES
            .iter()
            .flat_map(|s| s.split('"'))
            .filter(|k| {
                k.split_once('.')
                    .is_some_and(|(f, rest)| families.contains(f) && !rest.is_empty())
                    && k.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "._".contains(c))
            })
            .collect();
        assert_eq!(used, known);
    }
}
