//! Tests of several logins in a vault, and of format version 7 (`docs/format.md` § 5.3, § 8.3,
//! ADR 0107): a file stays in its version until the transaction that writes a second login.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::secret::{Field, Login, SetKind, SetValue, LOGINS_FORMAT_VERSION};
use crate::test_support::{new_vault, stored_versions, PASSWORD};

fn password(title: &str) -> SecretEdit {
    SecretEdit {
        set: vec![
            (Field::Title, FieldValue::text(title)),
            (Field::Username, FieldValue::text("camille")),
            (Field::Password, FieldValue::text("vault-login-password")),
        ],
        ..SecretEdit::default()
    }
}

fn edit(main: Option<&str>, add: &[Login], remove: &[Login]) -> SecretEdit {
    let element = |l: &Login| (SetKind::Logins, SetValue::Login(l.clone()));
    SecretEdit {
        set: main
            .map(|m| (Field::Username, FieldValue::text(m)))
            .into_iter()
            .collect(),
        add: add.iter().map(element).collect(),
        remove: remove.iter().map(element).collect(),
        ..SecretEdit::default()
    }
}

fn phone() -> Login {
    Login::new("+33 6 12 34 56 78", Some("téléphone"))
}

#[test]
fn the_second_login_raises_the_file_to_version_7() {
    let (_dir, path, mut v) = new_vault();
    let l = v.personal_locker();
    let id = v
        .create_secret(l, SecretType::Password, password("Boutique"))
        .unwrap();
    assert_eq!(stored_versions(&path), (3, 3));
    // Refused: neither the secret nor the version changes.
    assert!(matches!(
        v.update_secret(l, id, edit(None, &[Login::new("camille", None)], &[])),
        Err(VaultError::InvalidInput)
    ));
    assert!(v.read_secret(l, id).unwrap().logins().is_empty());
    assert_eq!(stored_versions(&path), (3, 3));

    v.update_secret(l, id, edit(None, &[phone()], &[])).unwrap();
    assert_eq!(v.format_version(), LOGINS_FORMAT_VERSION);
    assert_eq!(stored_versions(&path), (7, 7));
    v.close();

    let mut v = Vault::open(&path, PASSWORD).unwrap();
    assert!(v.read_secret(l, id).unwrap().logins() == [phone()]);
    let entry = |v: &Vault| {
        let list = v.list(l).unwrap();
        list.into_iter().find(|e| e.secret_id == id).unwrap()
    };
    assert!(entry(&v).logins == [phone()]);
    v.update_secret(l, id, edit(None, &[], &[phone()])).unwrap();
    assert!(entry(&v).logins.is_empty());
    assert_eq!(stored_versions(&path), (7, 7));
}

#[test]
fn a_search_finds_a_secret_by_any_login_but_not_by_a_label() {
    let (_dir, _path, mut v) = new_vault();
    let l = v.personal_locker();
    let id = v
        .create_secret(l, SecretType::Password, password("Boutique"))
        .unwrap();
    v.update_secret(l, id, edit(None, &[phone()], &[])).unwrap();
    assert_eq!(v.search("12 34").len(), 1);
    assert_eq!(v.search("CAMILLE").len(), 1);
    assert!(v.search("téléphone").is_empty());
}

#[test]
fn an_earlier_version_is_restored_with_its_logins() {
    let (_dir, _path, mut v) = new_vault();
    let l = v.personal_locker();
    let id = v
        .create_secret(l, SecretType::Password, password("Boutique"))
        .unwrap();
    v.update_secret(l, id, edit(None, &[phone()], &[])).unwrap();
    let with_phone = v.history(l, id).unwrap();
    let before = with_phone
        .iter()
        .find(|h| h.body.logins() == [phone()])
        .unwrap()
        .op_id;
    // Swapped with the main one, in a single version.
    let camille = Login::new("camille", None);
    let swap = edit(
        Some(&phone().value),
        std::slice::from_ref(&camille),
        &[phone()],
    );
    v.update_secret(l, id, swap).unwrap();
    assert_eq!(v.history(l, id).unwrap().len(), with_phone.len() + 1);
    assert!(v.read_secret(l, id).unwrap().logins() == [camille]);

    v.restore_version(l, id, &before).unwrap();
    let body = v.read_secret(l, id).unwrap();
    assert!(body.logins() == [phone()]);
    assert!(matches!(
        &body.fields[&Field::Username].value,
        FieldValue::Text(t) if t.as_str() == "camille"
    ));
}

#[test]
fn an_exported_locker_keeps_the_logins() {
    let (_dir, _path, mut v) = new_vault();
    let l = v.personal_locker();
    let id = v
        .create_secret(l, SecretType::Password, password("Boutique"))
        .unwrap();
    v.update_secret(l, id, edit(None, &[phone()], &[])).unwrap();
    let (content, _) = v.export_locker(l).unwrap();
    assert!(content.secrets[0].logins == [phone()]);
}

/// ADR 0108: a profile belongs to the same version.
#[test]
fn a_profile_raises_the_file_to_version_7() {
    let (_dir, path, mut v) = new_vault();
    let l = v.personal_locker();
    let profile = |country: &str| SecretEdit {
        set: vec![
            (Field::Title, FieldValue::text("Personnel")),
            (Field::Country, FieldValue::text(country)),
        ],
        ..SecretEdit::default()
    };
    assert!(v
        .create_secret(l, SecretType::Profile, profile("france"))
        .is_err());
    assert_eq!(stored_versions(&path), (3, 3));
    let id = v
        .create_secret(l, SecretType::Profile, profile("FR"))
        .unwrap();
    assert_eq!(stored_versions(&path), (7, 7));
    v.close();
    let v = Vault::open(&path, PASSWORD).unwrap();
    assert_eq!(
        v.read_secret(l, id).unwrap().secret_type,
        SecretType::Profile
    );
}
