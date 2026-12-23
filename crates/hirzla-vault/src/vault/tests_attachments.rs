//! Tests of the digest of an attachment, and of format version 6 (`docs/format.md` § 5.3,
//! § 8.4, ADR 0100): a file stays in its version until the transaction that writes its first
//! reference with a digest raises it to version 6; a reference without one still reads.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::secret::{Field, SetKind, SetValue, DIGEST_FORMAT_VERSION};
use crate::test_support::{new_vault, stored_versions, PASSWORD};

fn file(a: AttachmentRef) -> SecretEdit {
    SecretEdit {
        set: vec![(Field::Title, FieldValue::text("Plan"))],
        add: vec![(SetKind::Attachments, SetValue::Attachment(a))],
        ..SecretEdit::default()
    }
}

fn attachment_of(v: &Vault, l: Id16, id: Id16) -> AttachmentRef {
    let body = v.read_secret(l, id).unwrap();
    let Some(SetValue::Attachment(a)) = body.sets[&SetKind::Attachments].visible().next() else {
        panic!("no attachment")
    };
    a.clone()
}

/// Seals `data` in the place of chunk 0 with the key of the reference, as any reader of the
/// locker can.
fn replace_chunk(v: &Vault, l: Id16, a: &AttachmentRef, data: &[u8]) {
    let key = SymmetricKey::from_bytes(a.key.as_ref()).unwrap();
    let sealed = seal_padded(&key, &aad_chunk(&l, &a.id, 0, a.chunks).unwrap(), data).unwrap();
    let n = v
        .conn
        .execute(
            "UPDATE attachment_chunks SET box = ?1 WHERE attachment_id = ?2 AND chunk = 0",
            params![sealed, a.id.as_slice()],
        )
        .unwrap();
    assert_eq!(n, 1);
}

#[test]
fn the_first_attachment_with_a_digest_raises_the_file_to_version_6() {
    let (_dir, path, mut v) = new_vault();
    let l = v.personal_locker();
    let a = v
        .add_attachment(l, "plan.pdf", "application/pdf", b"contenu")
        .unwrap();
    assert_eq!(
        a.digest,
        Some(hirzla_crypto::util::sha384(b"contenu")),
        "digest of the content in clear"
    );
    // The chunks alone are not an object of version 6.
    assert_eq!(stored_versions(&path), (3, 3));
    let id = v.create_secret(l, SecretType::File, file(a)).unwrap();
    assert_eq!(v.format_version(), DIGEST_FORMAT_VERSION);
    assert_eq!(stored_versions(&path), (6, 6));
    v.close();

    let v = Vault::open(&path, PASSWORD).unwrap();
    let a = attachment_of(&v, l, id);
    assert_eq!(v.read_attachment(l, &a).unwrap().as_slice(), b"contenu");
}

#[test]
fn a_content_sealed_by_another_holder_of_the_key_is_refused() {
    let (_dir, _path, mut v) = new_vault();
    let l = v.personal_locker();
    let a = v
        .add_attachment(l, "rib.txt", "text/plain", b"FR76 0000")
        .unwrap();
    // Same key, same place, same length: only the digest tells.
    replace_chunk(&v, l, &a, b"FR76 9999");
    assert_eq!(v.read_attachment(l, &a).err(), Some(VaultError::Corrupt));
    replace_chunk(&v, l, &a, b"FR76 0000");
    assert_eq!(v.read_attachment(l, &a).unwrap().as_slice(), b"FR76 0000");
}

#[test]
fn a_reference_written_before_version_6_still_reads() {
    let (_dir, path, mut v) = new_vault();
    let l = v.personal_locker();
    let mut a = v
        .add_attachment(l, "ancien.txt", "text/plain", b"ancien")
        .unwrap();
    // As every version before 6 wrote it.
    a.digest = None;
    let id = v.create_secret(l, SecretType::File, file(a)).unwrap();
    assert_eq!(stored_versions(&path), (3, 3), "nothing of version 6");
    v.close();

    let mut v = Vault::open(&path, PASSWORD).unwrap();
    let a = attachment_of(&v, l, id);
    assert_eq!(a.digest, None);
    assert_eq!(v.read_attachment(l, &a).unwrap().as_slice(), b"ancien");
    // An edit keeps the reference as it is, and an earlier version is restored with it.
    let first = v.history(l, id).unwrap()[0].op_id;
    let new = v
        .add_attachment(l, "neuf.txt", "text/plain", b"neuf")
        .unwrap();
    v.update_secret(
        l,
        id,
        SecretEdit {
            remove: vec![(SetKind::Attachments, SetValue::Attachment(a.clone()))],
            add: vec![(SetKind::Attachments, SetValue::Attachment(new))],
            ..SecretEdit::default()
        },
    )
    .unwrap();
    assert_eq!(stored_versions(&path), (6, 6));
    v.restore_version(l, id, &first).unwrap();
    let back = attachment_of(&v, l, id);
    assert!(back == a);
    assert_eq!(v.read_attachment(l, &back).unwrap().as_slice(), b"ancien");
}
