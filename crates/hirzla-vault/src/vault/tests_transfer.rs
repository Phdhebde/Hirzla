//! Tests of the copy of a secret into another locker of the vault (ADR 0103).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::folder::FolderEdit;
use crate::secret::{Field, SetKind, SetValue};
use crate::test_support::{new_vault, PASSWORD};

fn chunks_in(v: &Vault, l: Id16) -> i64 {
    v.conn
        .query_row(
            "SELECT COUNT(*) FROM attachment_chunks WHERE locker_id = ?1",
            params![l.as_slice()],
            |r| r.get(0),
        )
        .unwrap()
}

fn with_file(v: &mut Vault, l: Id16) -> (Id16, AttachmentRef) {
    let a = v
        .add_attachment(l, "plan.pdf", "application/pdf", b"contenu")
        .unwrap();
    let edit = SecretEdit {
        set: vec![(Field::Title, FieldValue::text("Plan"))],
        add: vec![(SetKind::Attachments, SetValue::Attachment(a.clone()))],
        ..SecretEdit::default()
    };
    (v.create_secret(l, SecretType::File, edit).unwrap(), a)
}

#[test]
fn a_copy_seals_its_attachments_again_and_leaves_the_original() {
    let (_dir, path, mut v) = new_vault();
    let from = v.personal_locker();
    let to = v.create_locker("Travail").unwrap();
    let folder = [9; 16];
    v.edit_folders(
        to,
        vec![FolderEdit::Create {
            id: folder,
            name: Zeroizing::new("Plans".into()),
            parent: None,
        }],
    )
    .unwrap();
    let (id, original) = with_file(&mut v, from);
    let copy = v.copy_secret(from, id, to, Some(folder)).unwrap();
    assert_ne!(copy, id);
    v.close();

    let v = Vault::open(&path, PASSWORD).unwrap();
    let body = v.read_secret(to, copy).unwrap();
    assert_eq!(body.folder(), Some(folder));
    let [a] = body.attachments()[..] else {
        panic!("one attachment expected")
    };
    assert_ne!(a.id, original.id);
    assert!(a.key != original.key, "a key is never used in two lockers");
    assert_eq!(v.read_attachment(to, a).unwrap().as_slice(), b"contenu");
    // The original is whole: the trash is the caller's step.
    assert!(v.read_secret(from, id).unwrap().state.0 == SecretState::Active);
    assert!(v.read_attachment(from, &original).is_ok());
}

#[test]
fn a_refused_copy_writes_nothing() {
    let (_dir, _path, mut v) = new_vault();
    let from = v.personal_locker();
    let to = v.create_locker("Travail").unwrap();
    let (id, a) = with_file(&mut v, from);
    let refused = |r: Result<Id16, VaultError>, not_found: bool| match r {
        Err(VaultError::NotFound) => assert!(not_found),
        Err(VaultError::InvalidInput) => assert!(!not_found),
        _ => panic!("a refusal expected"),
    };
    refused(v.copy_secret(from, id, from, None), false);
    refused(v.copy_secret(from, id, [8; 16], None), true);
    refused(v.copy_secret([8; 16], id, to, None), true);
    refused(v.copy_secret(from, [8; 16], to, None), true);
    // The attachment is stored before the unknown folder is refused: nothing is left of it.
    refused(v.copy_secret(from, id, to, Some([8; 16])), false);
    assert_eq!(chunks_in(&v, to), 0);
    // An unreadable attachment.
    v.discard_attachment(from, &a).unwrap();
    refused(v.copy_secret(from, id, to, None), true);
    // A secret in the trash.
    v.trash_secret(from, id).unwrap();
    refused(v.copy_secret(from, id, to, None), false);
    assert_eq!(chunks_in(&v, to), 0);
    assert!(v.list(to).unwrap().is_empty());
}
