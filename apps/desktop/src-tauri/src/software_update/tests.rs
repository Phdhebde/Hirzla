#![allow(clippy::unwrap_used)]

use super::*;

const ORG: &str = "https://maj.exemple.fr/hirzla/";
const OTHER: &str = "https://miroir.exemple.fr/";

fn imposed(s: &str) -> Rule {
    Rule::Imposed(s.to_owned())
}

#[test]
fn nothing_is_active_by_default() {
    let s = Stored::default();
    assert_eq!(s.source, DEFAULT_SOURCE);
    assert!(!s.enabled);
    assert_eq!(
        resolve([], None, s.enabled, &s.source),
        Effective::Off(DecidedBy::Utilisateur)
    );
    assert_eq!(
        resolve([], None, true, DEFAULT_SOURCE).source(),
        Some(DEFAULT_SOURCE)
    );
}

#[test]
fn the_organisation_wins_then_the_administrator_then_the_user() {
    let admin = imposed(OTHER);
    // Organisation imposes: active without a gesture, above the administrator and the user.
    assert_eq!(
        resolve([&imposed(ORG)], Some(&admin), false, DEFAULT_SOURCE),
        Effective::Active {
            source: ORG.to_owned(),
            by: DecidedBy::Organisation
        }
    );
    // Organisation forbids: the user's switch does nothing.
    assert_eq!(
        resolve([&Rule::Forbidden], None, true, DEFAULT_SOURCE),
        Effective::Forbidden {
            by: DecidedBy::Organisation,
            conflict: false
        }
    );
    // Administrator, without organisation rule.
    assert_eq!(
        resolve([], Some(&admin), false, DEFAULT_SOURCE),
        Effective::Active {
            source: OTHER.to_owned(),
            by: DecidedBy::Administrateur
        }
    );
    assert_eq!(
        resolve([], Some(&Rule::Forbidden), true, DEFAULT_SOURCE),
        Effective::Forbidden {
            by: DecidedBy::Administrateur,
            conflict: false
        }
    );
}

#[test]
fn between_vaults_a_prohibition_or_a_disagreement_forbids() {
    let a = imposed(ORG);
    let b = imposed(OTHER);
    assert_eq!(
        resolve([&a, &a], None, false, DEFAULT_SOURCE).source(),
        Some(ORG)
    );
    assert_eq!(
        resolve([&a, &b], None, true, DEFAULT_SOURCE),
        Effective::Forbidden {
            by: DecidedBy::Organisation,
            conflict: true
        }
    );
    assert_eq!(
        resolve([&a, &Rule::Forbidden], None, true, DEFAULT_SOURCE),
        Effective::Forbidden {
            by: DecidedBy::Organisation,
            conflict: false
        }
    );
}

#[test]
fn a_damaged_administration_file_never_turns_a_source_on() {
    assert_eq!(
        parse_admin(&format!("# parc\nsource = {ORG}\n")),
        imposed(ORG)
    );
    assert_eq!(parse_admin("source = aucune"), Rule::Forbidden);
    for bad in [
        "",
        "# rien",
        "source",
        "source = http://exemple.fr/",
        "source = https://exemple.fr",
        "autre = oui",
        &format!("source = {ORG}\nsource = {ORG}"),
    ] {
        assert_eq!(parse_admin(bad), Rule::Forbidden, "{bad:?}");
    }
}

#[test]
fn the_state_file_round_trips_and_a_bad_source_falls_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(STATE_FILE);
    let mut s = Stored {
        enabled: true,
        source: OTHER.to_owned(),
        last_issued_ms: Some(5),
        ..Stored::default()
    };
    s.policies.insert("ab".repeat(16), Rule::Forbidden);
    write_stored(&path, &s).unwrap();
    assert_eq!(read_stored(&path).unwrap(), s);

    fs::write(
        &path,
        br#"{"enabled": true, "source": "http://piege/", "last_issued_ms": 9}"#,
    )
    .unwrap();
    let back = read_stored(&path).unwrap();
    assert!(!back.enabled);
    assert_eq!(back.source, DEFAULT_SOURCE);
    assert_eq!(back.last_issued_ms, Some(9));
}

#[test]
fn the_user_cannot_change_a_fixed_source() {
    let m = UpdateManager::default();
    m.set_user(true, OTHER).unwrap();
    assert_eq!(m.status().state, "active");
    assert!(m.set_user(true, "http://exemple.fr/").is_err());
    m.record_policies(vec![("01".repeat(16), Some(UpdateSource::Forbidden))]);
    let st = m.status();
    assert_eq!(st.state, "interdite");
    assert!(!st.editable);
    assert!(m.set_user(false, OTHER).is_err());
    // The vault leaves its organisation (mode Self): the user's setting is back.
    m.record_policies(vec![("01".repeat(16), None)]);
    assert_eq!(m.status().state, "active");
}

#[test]
fn no_check_without_an_active_source() {
    let m = UpdateManager::default();
    assert!(!m.due());
    // Nothing is fetched: the status stays without a check.
    m.check();
    assert_eq!(m.status().last_check_ms, None);
}
