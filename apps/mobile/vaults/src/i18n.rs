//! The messages of the Rust side of the Android and iOS applications that no other client
//! has, in the five languages of the interface (ADR 0096): `locales/<language>.json`, French
//! first. The refusals of the core come from `hirzla_core::messages`, the same for every
//! client. The language is the process's (`hirzla_i18n::current`): French until the
//! interface says otherwise.

use hirzla_i18n::Locale;

/// The catalog of the mobile applications' Rust messages.
pub static CATALOG: hirzla_i18n::Catalog = hirzla_i18n::catalog!("../locales");

/// The text of `key` in the current language.
#[must_use]
pub fn t(key: &str) -> String {
    CATALOG.t(key)
}

/// Takes the language the interface shows: exactly `fr`, `en`, `es`, `it` or `de`. `false`
/// for anything else, and nothing changes.
#[must_use]
pub fn set_language(tag: &str) -> bool {
    match Locale::parse(tag).filter(|l| l.tag() == tag) {
        Some(l) => {
            hirzla_i18n::set_current(l);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// The sources that name keys: this crate and the two applications.
    const SOURCES: [&str; 12] = [
        include_str!("dto.rs"),
        include_str!("error.rs"),
        include_str!("link.rs"),
        include_str!("vaults.rs"),
        include_str!("../../src-tauri/src/commands.rs"),
        include_str!("../../src-tauri/src/folders.rs"),
        include_str!("../../src-tauri/src/totp.rs"),
        include_str!("../../src-tauri/src/totp/export.rs"),
        include_str!("../../src-tauri/src/totp/qr.rs"),
        include_str!("../../../ios/core/src/bridge.rs"),
        include_str!("../../../ios/core/src/error.rs"),
        include_str!("../../../ios/core/src/lib.rs"),
    ];

    #[test]
    fn catalog_is_complete_in_every_language() {
        assert_eq!(CATALOG.check(), Vec::<String>::new());
    }

    #[test]
    fn every_key_used_exists_and_every_key_is_used() {
        let used: BTreeSet<&str> = SOURCES
            .iter()
            .flat_map(|s| s.split('"'))
            .filter(|k| {
                ["error.", "invalid.", "prompt."]
                    .iter()
                    .any(|ns| k.len() > ns.len() && k.starts_with(ns))
                    && k.chars()
                        .all(|c| c.is_ascii_lowercase() || "._".contains(c))
            })
            .collect();
        let known: BTreeSet<&str> = CATALOG.keys().into_iter().collect();
        assert_eq!(used, known);
    }

    #[test]
    fn only_the_five_exact_tags_are_taken() {
        for bad in ["", "FR", "en-GB", "pt", " de"] {
            assert!(!set_language(bad), "{bad}");
        }
        assert!(set_language("fr"));
    }
}
