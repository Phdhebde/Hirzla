//! The language of the messages of `hirzla` (ADR 0096): chosen by `HIRZLA_LANG`, then the
//! locale of the system; command and option names stay French in every language.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::panic)]

use std::process::{Command, Output};

/// `hirzla` with only the given language variables, whatever the environment of the tests.
fn hirzla(env: &[(&str, &str)], args: &[&str]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_hirzla"));
    for var in [
        "HIRZLA_LANG",
        "LC_ALL",
        "LC_MESSAGES",
        "LANG",
        "LANGUAGE",
        "HIRZLA_SOCKET",
        "HIRZLA_VAULT",
        "HIRZLA_COFFRE",
    ] {
        cmd.env_remove(var);
    }
    for (name, value) in env {
        cmd.env(name, value);
    }
    cmd.args(args).output().unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8(out.stderr.clone()).unwrap()
}

#[test]
fn help_in_english_keeps_the_french_names() {
    let out = hirzla(&[("HIRZLA_LANG", "en")], &["--help"]);
    assert_eq!(out.status.code(), Some(2));
    let help = stderr(&out);
    assert!(help.starts_with("Usage: hirzla [GLOBAL OPTIONS]"), "{help}");
    assert!(help.contains("Commands:"), "{help}");
    assert!(help.contains("Lists the secrets. --corbeille: includes the trash."));
    // What the user types does not change with the language.
    for name in [
        "--corbeille",
        "--coffre ALIAS",
        "mise-a-jour verifier",
        "coffres creer",
    ] {
        assert!(help.contains(name), "{name}");
    }
    assert!(!help.contains("Commandes :"), "{help}");
}

#[test]
fn errors_follow_the_language() {
    let out = hirzla(&[("HIRZLA_LANG", "en")], &["ls", "--frob"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).starts_with("unknown option for \"ls\": --frob"),
        "{}",
        stderr(&out)
    );
    let out = hirzla(&[("HIRZLA_LANG", "fr")], &["ls", "--frob"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).starts_with("option inconnue pour « ls » : --frob"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn hirzla_lang_chooses_the_language() {
    let help = |env: &[(&str, &str)]| stderr(&hirzla(env, &["--help"]));
    assert!(help(&[("HIRZLA_LANG", "de")]).starts_with("Aufruf: hirzla"));
    assert!(help(&[("HIRZLA_LANG", "es")]).starts_with("Uso: hirzla"));
    assert!(help(&[("HIRZLA_LANG", "it")]).starts_with("Uso: hirzla [OPZIONI GLOBALI]"));
    assert!(help(&[("HIRZLA_LANG", "fr")]).starts_with("Usage : hirzla"));
    // HIRZLA_LANG wins over the locale of the system, which applies without it.
    assert!(help(&[("HIRZLA_LANG", "de"), ("LANG", "fr_FR.UTF-8")]).starts_with("Aufruf:"));
    assert!(help(&[("LANG", "de_DE.UTF-8")]).starts_with("Aufruf:"));
}
