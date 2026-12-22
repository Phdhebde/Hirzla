//! Languages of `hirzla` (ADR 0096): the catalog of its messages and the macros that read it.
//!
//! Only text shown to a person goes through the catalog. Subcommands, options, the values
//! they take, exit codes, machine-readable output and anything sent to the core stay as they
//! are, whatever the language (ADR 0096 § 3). No message carries a secret: the values given
//! to the macros are the ones the French text showed.

/// The messages of `hirzla` in the five languages, French first.
pub static CATALOG: hirzla_i18n::Catalog = hirzla_i18n::catalog!("../locales");

/// The text of a message key in the language of this process, with its `{name}` values put
/// in. The key is a string literal, followed by `name = value` pairs.
macro_rules! tr {
    ($key:literal) => {
        $crate::i18n::CATALOG.t($key)
    };
    ($key:literal, $($name:ident = $val:expr),+ $(,)?) => {
        $crate::i18n::CATALOG.fmt(
            $key,
            &[$((stringify!($name), &$val as &dyn ::std::fmt::Display)),+],
        )
    };
}

/// The text of `key.one` or `key.other`, chosen by the number `n` in the language of this
/// process, `{n}` and the other values put in. The key is a string literal, then the number,
/// then `name = value` pairs.
macro_rules! trn {
    ($key:literal, $n:expr $(, $name:ident = $val:expr)* $(,)?) => {
        $crate::i18n::CATALOG.plural(
            $key,
            <u64 as ::std::convert::TryFrom<_>>::try_from($n).unwrap_or(u64::MAX),
            &[$((stringify!($name), &$val as &dyn ::std::fmt::Display)),*],
        )
    };
}

/// Pads `text` with spaces to `width` characters (not bytes): the columns of a table keep
/// their alignment in every language.
pub fn pad(text: &str, width: usize) -> String {
    let n = text.chars().count();
    let mut s = String::with_capacity(text.len() + width.saturating_sub(n));
    s.push_str(text);
    s.extend(std::iter::repeat_n(' ', width.saturating_sub(n)));
    s
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use std::collections::BTreeSet;

    use hirzla_i18n::Locale;

    use super::CATALOG;

    /// Every key the code reads: the literal of each `tr!`, and `….one` / `….other` for
    /// each `trn!`, in every source file of the crate (subdirectories included).
    fn used_keys() -> BTreeSet<String> {
        let mut dirs = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
        let mut files = Vec::new();
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                    files.push(path);
                }
            }
        }
        let mut keys = BTreeSet::new();
        for path in files {
            let text = std::fs::read_to_string(&path).unwrap();
            for (marker, plural) in [("tr!(", false), ("trn!(", true)] {
                let mut rest = text.as_str();
                while let Some(i) = rest.find(marker) {
                    rest = rest[i + marker.len()..].trim_start();
                    // The macro definitions themselves take `$key`, not a literal.
                    let Some(r) = rest.strip_prefix('"') else {
                        continue;
                    };
                    rest = r;
                    let end = rest.find('"').unwrap();
                    let key = &rest[..end];
                    // A string that is no key (such as the markers of this very test).
                    if key.is_empty()
                        || !key.chars().all(|c| {
                            c.is_ascii_lowercase() || c.is_ascii_digit() || "._".contains(c)
                        })
                    {
                        continue;
                    }
                    if plural {
                        keys.insert(format!("{key}.one"));
                        keys.insert(format!("{key}.other"));
                    } else {
                        keys.insert(key.to_owned());
                    }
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
    fn every_key_used_exists_and_every_key_is_used() {
        let used = used_keys();
        let known: BTreeSet<String> = CATALOG.keys().into_iter().map(str::to_owned).collect();
        let missing: Vec<_> = used.difference(&known).collect();
        let unused: Vec<_> = known.difference(&used).collect();
        assert!(
            missing.is_empty(),
            "keys used but not in fr.json: {missing:?}"
        );
        assert!(unused.is_empty(), "keys of fr.json never used: {unused:?}");
    }

    #[test]
    fn help_keeps_the_french_option_names() {
        // ADR 0096 § 3: options do not change with the language, only their help.
        for l in Locale::ALL {
            let usage = CATALOG.fmt_in(l, "usage", &[]);
            for flag in [
                "--corbeille",
                "--champ",
                "--coffre",
                "--generer",
                "mise-a-jour",
            ] {
                assert!(usage.contains(flag), "{}: {flag}", l.tag());
            }
        }
    }

    #[test]
    fn help_lines_fit_the_terminal() {
        for l in Locale::ALL {
            for line in CATALOG.fmt_in(l, "usage", &[]).lines() {
                assert!(line.chars().count() <= 100, "{}: {line}", l.tag());
            }
        }
    }
}
