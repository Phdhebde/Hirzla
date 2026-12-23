//! Tests of application links in a vault, and of format version 5 (`docs/format.md` § 5.3,
//! § 8.3, ADR 0092 § 3): a file stays in its version until the transaction that writes its
//! first link raises it to version 5.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::secret::{AppLink, AppPlatform, Field, SetKind, SetValue, APPS_FORMAT_VERSION};
use crate::test_support::{new_vault, stored_versions, PASSWORD};

fn link(id: &str, byte: u8) -> AppLink {
    AppLink {
        platform: AppPlatform::Android,
        id: id.to_owned(),
        fingerprint: [byte; 32],
    }
}

fn password(title: &str) -> SecretEdit {
    SecretEdit {
        set: vec![
            (Field::Title, FieldValue::text(title)),
            (Field::Username, FieldValue::text("camille")),
            (Field::Password, FieldValue::text("vault-app-password")),
        ],
        ..SecretEdit::default()
    }
}

fn add(l: AppLink) -> SecretEdit {
    SecretEdit {
        add: vec![(SetKind::Apps, SetValue::App(l))],
        ..SecretEdit::default()
    }
}

fn remove(l: AppLink) -> SecretEdit {
    SecretEdit {
        remove: vec![(SetKind::Apps, SetValue::App(l))],
        ..SecretEdit::default()
    }
}

#[test]
fn the_first_application_link_raises_the_file_to_version_5() {
    let (_dir, path, mut v) = new_vault();
    let l = v.personal_locker();
    let id = v
        .create_secret(l, SecretType::Password, password("Instagram"))
        .unwrap();
    // Nothing of version 5 yet: the file keeps the version it was created in.
    assert_eq!(stored_versions(&path), (3, 3));

    let instagram = link("com.instagram.android", 0x5a);
    v.update_secret(l, id, add(instagram.clone())).unwrap();
    assert_eq!(v.format_version(), APPS_FORMAT_VERSION);
    assert_eq!(stored_versions(&path), (5, 5));
    v.close();

    // The file opens again in version 5, and the link is in the secret and in the index.
    let mut v = Vault::open(&path, PASSWORD).unwrap();
    assert_eq!(v.format_version(), APPS_FORMAT_VERSION);
    assert!(v.read_secret(l, id).unwrap().app_links() == [instagram.clone()]);
    let entry = v
        .list(l)
        .unwrap()
        .into_iter()
        .find(|e| e.secret_id == id)
        .unwrap();
    assert!(entry.apps == [instagram.clone()]);

    // Removing the link empties the index entry; the file does not go back.
    v.update_secret(l, id, remove(instagram.clone())).unwrap();
    assert!(v.read_secret(l, id).unwrap().app_links().is_empty());
    assert!(v
        .list(l)
        .unwrap()
        .iter()
        .all(|e| e.secret_id != id || e.apps.is_empty()));
    assert_eq!(stored_versions(&path), (5, 5));
}

#[test]
fn a_refused_link_changes_neither_the_secret_nor_the_version() {
    let (_dir, path, mut v) = new_vault();
    let l = v.personal_locker();
    let note = v
        .create_secret(
            l,
            SecretType::Note,
            SecretEdit {
                set: vec![(Field::Title, FieldValue::text("Note"))],
                ..SecretEdit::default()
            },
        )
        .unwrap();
    let id = v
        .create_secret(l, SecretType::Password, password("Banque"))
        .unwrap();
    // A type without links, and an identifier that is not a package name.
    assert!(matches!(
        v.update_secret(l, note, add(link("com.example.app", 1))),
        Err(VaultError::InvalidInput)
    ));
    assert!(matches!(
        v.update_secret(l, id, add(link("banque", 1))),
        Err(VaultError::InvalidInput)
    ));
    assert!(v.read_secret(l, id).unwrap().app_links().is_empty());
    assert_eq!(v.format_version(), crate::FORMAT_VERSION);
    assert_eq!(stored_versions(&path), (3, 3));
}

#[test]
fn a_search_does_not_look_at_application_links() {
    let (_dir, _path, mut v) = new_vault();
    let l = v.personal_locker();
    let id = v
        .create_secret(l, SecretType::Password, password("Réseau social"))
        .unwrap();
    v.update_secret(l, id, add(link("com.instagram.android", 1)))
        .unwrap();
    assert!(v.search("instagram").is_empty());
    assert_eq!(v.search("social").len(), 1);
}
