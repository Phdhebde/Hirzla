//! Messages of the synchronisation protocol (`docs/sync-protocol.md` § 11), as `hirzlad` reads
//! them from a device (`FrameBuffer`, item budget `MAX_ITEMS_TO_SERVER`) and as the core reads
//! them from the server (`read_message`, `MAX_ITEMS_FROM_SERVER`): the frame, then every body
//! decoder. Must never panic.
#![no_main]

use hirzla_sync::net::proto::{
    read_account, read_ack, read_blob, read_create_account, read_find_members, read_get_chunk,
    read_get_keylog_proof, read_id, read_index, read_mail_get, read_mail_put, read_mail_put_result,
    read_mailbox_put, read_message, read_object_hash, read_pair, read_push, read_push_result,
    read_subscribe, AdminStatus, Auth, AuthOk, FrameBuffer, Hello, HelloAck, KeyLogEntries,
    MailItems, MemberKeysResult, MembersFound, Message, Ops, Pull, PutChunk, Receipt,
    MAX_ITEMS_FROM_SERVER, MAX_ITEMS_TO_SERVER,
};
use hirzla_vault::cbor::Value;
use libfuzzer_sys::fuzz_target;

fn bodies(v: &Value) {
    let _ = Hello::from_value(v);
    let _ = HelloAck::from_value(v);
    let _ = Auth::from_value(v);
    let _ = AuthOk::from_value(v);
    let _ = Pull::from_value(v);
    let _ = Ops::from_value(v);
    let _ = Receipt::from_value(v);
    let _ = PutChunk::from_value(v);
    let _ = MemberKeysResult::from_value(v);
    let _ = KeyLogEntries::from_value(v);
    let _ = AdminStatus::from_value(v);
    let _ = read_push(v);
    let _ = read_push_result(v);
    let _ = read_subscribe(v);
    let _ = read_ack(v);
    let _ = read_get_chunk(v);
    let _ = read_blob(v, 1 << 20);
    let _ = read_id(v);
    let _ = read_mailbox_put(v);
    let _ = read_pair(v);
    let _ = read_get_keylog_proof(v);
    let _ = read_object_hash(v);
    let _ = read_create_account(v);
    let _ = read_account(v);
    let _ = read_index(v);
    let _ = read_find_members(v);
    let _ = MembersFound::from_value(v);
    // Approval mail (§ 11.12, ADR 0070): the bodies, then the clear header and the content
    // of each mail carried.
    let _ = read_mail_put_result(v);
    let _ = read_mail_get(v);
    if let Ok(mails) = read_mail_put(v) {
        for m in &mails {
            let _ = hirzla_sync::mail::read_header(m);
        }
    }
    if let Ok(items) = MailItems::from_value(v) {
        for it in &items.items {
            let _ = hirzla_sync::mail::read_header(&it.mail);
        }
    }
}

fuzz_target!(|data: &[u8]| {
    let _ = hirzla_sync::mail::read_header(data);
    let _ = hirzla_sync::mail::MailContent::decode(data);
    for budget in [MAX_ITEMS_TO_SERVER, MAX_ITEMS_FROM_SERVER, 16] {
        if let Ok(m) = Message::decode(data, budget) {
            bodies(&m.body);
        }
    }
    let mut fb = FrameBuffer::default();
    fb.extend(data);
    while let Ok(Some(m)) = fb.next_message() {
        bodies(&m.body);
    }
    let mut r = data;
    while let Ok(m) = read_message(&mut r) {
        bodies(&m.body);
    }
});
