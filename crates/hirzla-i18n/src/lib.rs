//! Languages of the interface (ADR 0096).
//!
//! Each program embeds its own catalog: one flat JSON object per language, from message key
//! to text. French is the reference: every key of the French catalog must exist in every
//! other catalog, with the same placeholders, and no other key may exist. [`Catalog::check`]
//! verifies it; each program runs it in a test, so a missing translation fails the build.
//!
//! A text names its values with `{name}`; `{{` and `}}` stand for a literal brace. A message
//! that depends on a number has one key per plural category, `key.one` and `key.other`,
//! chosen by [`Catalog::plural`] with the rules of each language.
//!
//! Command-line programs pick their language with [`Locale::for_command_line`].
//!
//! Nothing here changes a format, a protocol, a signed value or a word of the core's journal:
//! the catalogs hold only text shown to a person (ADR 0096 § 3). No message may carry a
//! secret: the values given to [`Catalog::fmt`] are the same ones the French text showed.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

/// A language of the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Locale {
    /// Français, the reference language.
    Fr,
    /// English, the language used when the system's language is not offered.
    En,
    /// Español.
    Es,
    /// Italiano.
    It,
    /// Deutsch.
    De,
}

/// The language used when none of the requested ones is offered.
pub const FALLBACK: Locale = Locale::En;

impl Locale {
    /// Every language, in the order of the catalogs given to [`Catalog::new`].
    pub const ALL: [Locale; 5] = [Locale::Fr, Locale::En, Locale::Es, Locale::It, Locale::De];

    /// The BCP 47 tag: `fr`, `en`, `es`, `it`, `de`.
    #[must_use]
    pub fn tag(self) -> &'static str {
        match self {
            Locale::Fr => "fr",
            Locale::En => "en",
            Locale::Es => "es",
            Locale::It => "it",
            Locale::De => "de",
        }
    }

    /// The name of the language in itself, as a language menu shows it.
    #[must_use]
    pub fn native_name(self) -> &'static str {
        match self {
            Locale::Fr => "Français",
            Locale::En => "English",
            Locale::Es => "Español",
            Locale::It => "Italiano",
            Locale::De => "Deutsch",
        }
    }

    fn index(self) -> usize {
        match self {
            Locale::Fr => 0,
            Locale::En => 1,
            Locale::Es => 2,
            Locale::It => 3,
            Locale::De => 4,
        }
    }

    /// The language named by a tag such as `en`, `en-GB`, `de_DE.UTF-8` or `fr_FR@euro`:
    /// only its primary subtag counts, in any case. `None` for an empty tag, `C`, `POSIX` or a
    /// language that is not offered.
    #[must_use]
    pub fn parse(tag: &str) -> Option<Locale> {
        let primary = tag
            .trim()
            .split(['-', '_', '.', '@'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        match primary.as_str() {
            "fr" => Some(Locale::Fr),
            "en" => Some(Locale::En),
            "es" => Some(Locale::Es),
            "it" => Some(Locale::It),
            "de" => Some(Locale::De),
            _ => None,
        }
    }

    /// The first offered language among `wanted`, in order of preference; [`FALLBACK`] when
    /// none is offered.
    #[must_use]
    pub fn negotiate<'a>(wanted: impl IntoIterator<Item = &'a str>) -> Locale {
        wanted
            .into_iter()
            .find_map(Locale::parse)
            .unwrap_or(FALLBACK)
    }

    /// The language named by the environment, for a command-line program: `HIRZLA_LANG`, then
    /// the POSIX variables `LC_ALL`, `LC_MESSAGES` and `LANG`, and `LANGUAGE` (a list
    /// separated by `:`). The first variable that is set and not empty decides, as POSIX
    /// says; `None` if it names no offered language, or if none is set.
    #[must_use]
    pub fn from_env() -> Option<Locale> {
        Locale::from_vars(|name| std::env::var(name).ok())
    }

    /// [`Locale::from_env`] with the variables read by `get`, for tests.
    pub fn from_vars(get: impl Fn(&str) -> Option<String>) -> Option<Locale> {
        if let Some(v) = get("HIRZLA_LANG").filter(|v| !v.trim().is_empty()) {
            if let Some(l) = Locale::parse(&v) {
                return Some(l);
            }
        }
        // GNU gettext reads LANGUAGE first, unless the locale is C.
        let posix = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .find_map(|name| get(name).filter(|v| !v.trim().is_empty()));
        let is_c = posix
            .as_deref()
            .is_some_and(|v| matches!(v.trim(), "C" | "POSIX") || v.starts_with("C."));
        if !is_c {
            if let Some(list) = get("LANGUAGE").filter(|v| !v.trim().is_empty()) {
                if let Some(l) = list.split(':').find_map(Locale::parse) {
                    return Some(l);
                }
            }
        }
        posix.as_deref().and_then(Locale::parse)
    }

    /// The language chosen in the desktop application, read from its preferences file
    /// (ADR 0071, field `language`): `None` when the file is absent, unreadable, larger than
    /// 64 KiB, or says « system ».
    #[must_use]
    pub fn from_desktop_preferences() -> Option<Locale> {
        let path = desktop_preferences_path(|name| std::env::var_os(name))?;
        let meta = std::fs::metadata(&path).ok()?;
        if !meta.is_file() || meta.len() > 64 * 1024 {
            return None;
        }
        Locale::from_preferences_json(&std::fs::read_to_string(path).ok()?)
    }

    /// The `language` field of the desktop application's preferences.
    #[must_use]
    pub fn from_preferences_json(text: &str) -> Option<Locale> {
        let v: serde_json::Value = serde_json::from_str(text).ok()?;
        v.get("language")?.as_str().and_then(Locale::parse)
    }

    /// The language of a command-line program: the environment ([`Locale::from_env`]), then
    /// the choice made in the desktop application, then [`FALLBACK`] (ADR 0096 § 2).
    #[must_use]
    pub fn for_command_line() -> Locale {
        Locale::from_env()
            .or_else(Locale::from_desktop_preferences)
            .unwrap_or(FALLBACK)
    }

    /// The plural category of `n` in this language (CLDR rules, integers only).
    #[must_use]
    pub fn plural_category(self, n: u64) -> Plural {
        match self {
            // French: 0 and 1 are singular.
            Locale::Fr => {
                if n <= 1 {
                    Plural::One
                } else {
                    Plural::Other
                }
            }
            Locale::En | Locale::Es | Locale::It | Locale::De => {
                if n == 1 {
                    Plural::One
                } else {
                    Plural::Other
                }
            }
        }
    }
}

/// A plural category. The CLDR category `many` of French, Spanish and Italian (millions) is
/// written with `other`, as their grammars allow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plural {
    /// `key.one`.
    One,
    /// `key.other`.
    Other,
}

impl Plural {
    fn suffix(self) -> &'static str {
        match self {
            Plural::One => "one",
            Plural::Other => "other",
        }
    }
}

/// Identifier of the desktop application (`tauri.conf.json`), the name of its
/// configuration directory.
pub const DESKTOP_IDENTIFIER: &str = "app.hirzla.desktop";

/// Where the desktop application keeps `preferences.json`, as Tauri's configuration directory
/// places it: `%APPDATA%` on Windows, `~/Library/Application Support` on macOS,
/// `$XDG_CONFIG_HOME` or `~/.config` elsewhere.
pub fn desktop_preferences_path(
    var: impl Fn(&str) -> Option<std::ffi::OsString>,
) -> Option<std::path::PathBuf> {
    use std::path::PathBuf;
    let base: PathBuf = if cfg!(windows) {
        PathBuf::from(var("APPDATA")?)
    } else if cfg!(target_os = "macos") {
        PathBuf::from(var("HOME")?).join("Library/Application Support")
    } else {
        match var("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
            Some(d) => PathBuf::from(d),
            None => PathBuf::from(var("HOME")?).join(".config"),
        }
    };
    if !base.is_absolute() {
        return None;
    }
    Some(base.join(DESKTOP_IDENTIFIER).join("preferences.json"))
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// Sets the language of this process.
pub fn set_current(locale: Locale) {
    // Indexes are below 5: the cast cannot truncate.
    #[allow(clippy::cast_possible_truncation)]
    CURRENT.store(locale.index() as u8, Ordering::Relaxed);
}

/// The language of this process: French until [`set_current`] is called.
#[must_use]
pub fn current() -> Locale {
    let i = usize::from(CURRENT.load(Ordering::Relaxed));
    Locale::ALL.get(i).copied().unwrap_or(Locale::Fr)
}

type Map = BTreeMap<String, String>;

/// The catalog of a program: the embedded JSON sources of the five languages, parsed at
/// first use.
pub struct Catalog {
    sources: [&'static str; 5],
    parsed: OnceLock<[Map; 5]>,
}

/// Embeds the five catalogs of a directory, `fr.json` to `de.json`, in a [`Catalog`].
///
/// ```ignore
/// pub static CATALOG: hirzla_i18n::Catalog = hirzla_i18n::catalog!("../locales");
/// ```
#[macro_export]
macro_rules! catalog {
    ($dir:literal) => {
        $crate::Catalog::new([
            include_str!(concat!($dir, "/fr.json")),
            include_str!(concat!($dir, "/en.json")),
            include_str!(concat!($dir, "/es.json")),
            include_str!(concat!($dir, "/it.json")),
            include_str!(concat!($dir, "/de.json")),
        ])
    };
}

impl Catalog {
    /// A catalog from its five JSON sources, in the order of [`Locale::ALL`].
    #[must_use]
    pub const fn new(sources: [&'static str; 5]) -> Catalog {
        Catalog {
            sources,
            parsed: OnceLock::new(),
        }
    }

    fn maps(&self) -> &[Map; 5] {
        self.parsed.get_or_init(|| {
            // A catalog that does not parse leaves its language empty: every message then
            // falls back to another language. `check` reports it, and every program runs
            // `check` in its tests.
            self.sources
                .map(|s| serde_json::from_str::<Map>(s).unwrap_or_default())
        })
    }

    /// The text of `key` in `locale`, with no value put in. Falls back to English, then to
    /// French, then to the key itself: never a panic, and `check` keeps it from happening.
    #[must_use]
    pub fn get_in<'a>(&'a self, locale: Locale, key: &'a str) -> &'a str {
        let maps = self.maps();
        [locale, Locale::En, Locale::Fr]
            .into_iter()
            .find_map(|l| maps.get(l.index()).and_then(|m| m.get(key)))
            .map_or(key, String::as_str)
    }

    /// The text of `key` in the current language, with `{{` and `}}` unescaped.
    #[must_use]
    pub fn t(&self, key: &str) -> String {
        self.fmt_in(current(), key, &[])
    }

    /// The text of `key` in the current language, with each `{name}` replaced by its value.
    #[must_use]
    pub fn fmt(&self, key: &str, args: &[(&str, &dyn Display)]) -> String {
        self.fmt_in(current(), key, args)
    }

    /// [`Catalog::fmt`] in a given language.
    #[must_use]
    pub fn fmt_in(&self, locale: Locale, key: &str, args: &[(&str, &dyn Display)]) -> String {
        render(self.get_in(locale, key), args)
    }

    /// The text of `key.one` or `key.other`, chosen by `n` in the current language. `{n}`
    /// is replaced by `n`, the other names by their values.
    #[must_use]
    pub fn plural(&self, key: &str, n: u64, args: &[(&str, &dyn Display)]) -> String {
        self.plural_in(current(), key, n, args)
    }

    /// [`Catalog::plural`] in a given language.
    #[must_use]
    pub fn plural_in(
        &self,
        locale: Locale,
        key: &str,
        n: u64,
        args: &[(&str, &dyn Display)],
    ) -> String {
        let full = format!("{key}.{}", locale.plural_category(n).suffix());
        let mut all: Vec<(&str, &dyn Display)> = Vec::with_capacity(args.len() + 1);
        all.push(("n", &n));
        all.extend_from_slice(args);
        render(self.get_in(locale, &full), &all)
    }

    /// Every problem of the catalog, empty when it holds: a source that does not parse, a key
    /// of the French catalog missing in another language, a key that only another language
    /// has, a text whose placeholders differ from the French one, a brace that opens nothing,
    /// or a plural key without both `.one` and `.other`.
    #[must_use]
    pub fn check(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let mut maps: Vec<Map> = Vec::new();
        for (l, src) in Locale::ALL.iter().zip(self.sources) {
            match serde_json::from_str::<Map>(src) {
                Ok(m) => maps.push(m),
                Err(e) => {
                    problems.push(format!(
                        "{}: not a flat JSON object of strings: {e}",
                        l.tag()
                    ));
                    maps.push(Map::new());
                }
            }
        }
        let Some(fr) = maps.first() else {
            return problems;
        };
        if fr.is_empty() {
            problems.push("fr: empty catalog".to_owned());
        }
        for (l, m) in Locale::ALL.iter().zip(&maps) {
            for (k, v) in m {
                if let Err(e) = placeholders(v) {
                    problems.push(format!("{}: {k}: {e}", l.tag()));
                }
                if v.trim().is_empty() {
                    problems.push(format!("{}: {k}: empty text", l.tag()));
                }
            }
            if *l == Locale::Fr {
                continue;
            }
            for (k, v) in fr {
                match m.get(k) {
                    None => problems.push(format!("{}: missing key {k}", l.tag())),
                    Some(t) => {
                        if placeholders(v).ok() != placeholders(t).ok() {
                            problems.push(format!(
                                "{}: {k}: placeholders differ from the French text",
                                l.tag()
                            ));
                        }
                    }
                }
            }
            for k in m.keys() {
                if !fr.contains_key(k) {
                    problems.push(format!("{}: key {k} is not in the French catalog", l.tag()));
                }
            }
        }
        for k in fr.keys() {
            for (suffix, other) in [(".one", ".other"), (".other", ".one")] {
                if let Some(base) = k.strip_suffix(suffix) {
                    if !fr.contains_key(&format!("{base}{other}")) {
                        problems.push(format!("fr: {k} without {base}{other}"));
                    }
                }
            }
        }
        problems
    }

    /// Every key of the French catalog.
    #[must_use]
    pub fn keys(&self) -> Vec<&str> {
        self.maps()
            .first()
            .map(|m| m.keys().map(String::as_str).collect())
            .unwrap_or_default()
    }
}

/// The names of the placeholders of a text, or why its braces do not hold.
fn placeholders(text: &str) -> Result<BTreeSet<String>, &'static str> {
    let mut out = BTreeSet::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
            }
            '{' => {
                let mut name = String::new();
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some(c) if c.is_ascii_alphanumeric() || c == '_' => name.push(c),
                        _ => return Err("unclosed or malformed placeholder"),
                    }
                }
                if name.is_empty() {
                    return Err("empty placeholder");
                }
                out.insert(name);
            }
            '}' => return Err("lone closing brace"),
            _ => {}
        }
    }
    Ok(out)
}

/// `text` with each `{name}` replaced. A name without a value stays as written.
fn render(text: &str, args: &[(&str, &dyn Display)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                out.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                out.push('}');
            }
            '{' => {
                let mut name = String::new();
                let mut closed = false;
                for c in chars.by_ref() {
                    if c == '}' {
                        closed = true;
                        break;
                    }
                    name.push(c);
                }
                match args.iter().find(|(n, _)| *n == name) {
                    Some((_, v)) if closed => out.push_str(&v.to_string()),
                    _ => {
                        out.push('{');
                        out.push_str(&name);
                        if closed {
                            out.push('}');
                        }
                    }
                }
            }
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    static GOOD: Catalog = Catalog::new([
        r#"{"a": "Bonjour {name}", "n.one": "{n} secret", "n.other": "{n} secrets", "b": "{{x}}"}"#,
        r#"{"a": "Hello {name}", "n.one": "{n} secret", "n.other": "{n} secrets", "b": "{{x}}"}"#,
        r#"{"a": "Hola {name}", "n.one": "{n} secreto", "n.other": "{n} secretos", "b": "{{x}}"}"#,
        r#"{"a": "Ciao {name}", "n.one": "{n} segreto", "n.other": "{n} segreti", "b": "{{x}}"}"#,
        r#"{"a": "Hallo {name}", "n.one": "{n} Geheimnis", "n.other": "{n} Geheimnisse", "b": "{{x}}"}"#,
    ]);

    #[test]
    fn good_catalog_checks() {
        assert_eq!(GOOD.check(), Vec::<String>::new());
        assert_eq!(
            GOOD.fmt_in(Locale::En, "a", &[("name", &"Zoé")]),
            "Hello Zoé"
        );
        assert_eq!(GOOD.fmt_in(Locale::En, "b", &[]), "{x}");
        assert_eq!(GOOD.plural_in(Locale::Fr, "n", 0, &[]), "0 secret");
        assert_eq!(GOOD.plural_in(Locale::En, "n", 0, &[]), "0 secrets");
        assert_eq!(GOOD.plural_in(Locale::De, "n", 1, &[]), "1 Geheimnis");
        assert_eq!(GOOD.plural_in(Locale::It, "n", 2, &[]), "2 segreti");
        assert_eq!(GOOD.get_in(Locale::Es, "absent"), "absent");
    }

    #[test]
    fn missing_extra_and_placeholder_problems_are_reported() {
        let bad = Catalog::new([
            r#"{"a": "Bonjour {name}", "p.one": "un"}"#,
            r#"{"a": "Hello {nom}", "p.one": "one"}"#,
            r#"{"p.one": "uno", "a": "Hola {name"}"#,
            r#"{"a": "Ciao {name}", "p.one": "uno", "z": "extra"}"#,
            "not json",
        ]);
        let p = bad.check().join("\n");
        assert!(p.contains("en: a: placeholders differ"), "{p}");
        assert!(p.contains("es: a: unclosed"), "{p}");
        assert!(p.contains("it: key z is not in the French catalog"), "{p}");
        assert!(p.contains("de: not a flat JSON object"), "{p}");
        assert!(p.contains("de: missing key a"), "{p}");
        assert!(p.contains("fr: p.one without p.other"), "{p}");
    }

    #[test]
    fn fallback_never_panics() {
        let partial = Catalog::new([r#"{"a": "A fr"}"#, r#"{"a": "A en"}"#, "{}", "{}", "x"]);
        assert_eq!(partial.get_in(Locale::Es, "a"), "A en");
        assert_eq!(partial.get_in(Locale::De, "a"), "A en");
    }

    #[test]
    fn tags_are_parsed_and_negotiated() {
        assert_eq!(Locale::parse("de_DE.UTF-8"), Some(Locale::De));
        assert_eq!(Locale::parse("en-GB"), Some(Locale::En));
        assert_eq!(Locale::parse("FR"), Some(Locale::Fr));
        assert_eq!(Locale::parse("fr_FR@euro"), Some(Locale::Fr));
        assert_eq!(Locale::parse("C"), None);
        assert_eq!(Locale::parse("pt-BR"), None);
        assert_eq!(Locale::negotiate(["pt-BR", "it-IT", "en"]), Locale::It);
        assert_eq!(Locale::negotiate(["ja"]), FALLBACK);
        assert_eq!(Locale::negotiate([]), FALLBACK);
    }

    #[test]
    fn environment_order() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |n: &str| {
                pairs
                    .iter()
                    .find(|(k, _)| *k == n)
                    .map(|(_, v)| (*v).to_owned())
            }
        };
        assert_eq!(Locale::from_vars(env(&[])), None);
        assert_eq!(
            Locale::from_vars(env(&[("LANG", "de_DE.UTF-8")])),
            Some(Locale::De)
        );
        assert_eq!(
            Locale::from_vars(env(&[("LANG", "de_DE.UTF-8"), ("LC_ALL", "es_ES.UTF-8")])),
            Some(Locale::Es)
        );
        assert_eq!(
            Locale::from_vars(env(&[("LANG", "fr_FR.UTF-8"), ("HIRZLA_LANG", "it")])),
            Some(Locale::It)
        );
        assert_eq!(
            Locale::from_vars(env(&[("LANG", "en_US.UTF-8"), ("LANGUAGE", "pt:fr:en")])),
            Some(Locale::Fr)
        );
        assert_eq!(
            Locale::from_vars(env(&[("LC_ALL", "C"), ("LANGUAGE", "fr")])),
            None
        );
    }

    #[test]
    fn desktop_preferences() {
        assert_eq!(
            Locale::from_preferences_json(r#"{"keep_in_tray":true,"language":"de"}"#),
            Some(Locale::De)
        );
        assert_eq!(
            Locale::from_preferences_json(r#"{"keep_in_tray":true}"#),
            None
        );
        assert_eq!(Locale::from_preferences_json(r#"{"language":null}"#), None);
        assert_eq!(Locale::from_preferences_json("not json"), None);
        if cfg!(all(unix, not(target_os = "macos"))) {
            let p = desktop_preferences_path(|n| match n {
                "HOME" => Some("/home/u".into()),
                _ => None,
            });
            assert_eq!(
                p,
                Some("/home/u/.config/app.hirzla.desktop/preferences.json".into())
            );
            assert_eq!(desktop_preferences_path(|_| Some("relative".into())), None);
        }
    }

    #[test]
    fn current_language_is_process_wide() {
        set_current(Locale::De);
        assert_eq!(current(), Locale::De);
        set_current(Locale::Fr);
        assert_eq!(current(), Locale::Fr);
    }
}
