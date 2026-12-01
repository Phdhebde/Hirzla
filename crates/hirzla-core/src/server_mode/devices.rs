//! Revocation of another device of the member, from a certification device (ADR 0059,
//! `sync-protocol.md` § 9.7, `transparence.md` § 6.4): the answer to the alert « appareil
//! inconnu inscrit à votre nom ».
//!
//! - The member key signs the `DeviceRevocation` inside `hirzla-vault`; it never reaches
//!   this module.
//! - The revocation is published by a `DeviceRemove` (new epoch) in every locker held here
//!   where the member has a role and the device is still active; `hirzlad` inscribes it in the
//!   key log (entry kind 3) when it accepts the first one, and learns nothing it did not
//!   know: it already has every control body in clear (`sync-protocol.md` § 12).
//! - A device that no locker held here carries (the usual case of a device certified with a
//!   stolen member key, which has not received any key yet) has its revocation posted to the
//!   key log directly, by `PostRevocation` (ADR 0066, `transparence.md` § 4).

use std::collections::{BTreeMap, BTreeSet};

use hirzla_access::keylog::{revocation_object, EntryKind};
use hirzla_sync::control::DeviceRevocation;
use hirzla_sync::net::proto::code;
use hirzla_sync::net::NetError;
use hirzla_vault::model::Id16;
use hirzla_vault::{Vault, VaultError};

use super::proto::{MemberDevice, ServerCode, ServerReply};
use super::{emit_error, general, internal, net, read_log, write_log, ServerMode};
use crate::proto::ErrorCode;

/// Whether `rev` is a genuine revocation of this device (ADR 0089): it names this member and
/// this device, and verifies with the member key this vault holds. Only then are the shared
/// lockers erased; the server, which does not hold the member's private key, cannot make one.
pub(super) fn revokes_this_device(
    rev: &DeviceRevocation,
    member: &Id16,
    device: &Id16,
    keys: &hirzla_vault::model::MemberKeys,
) -> bool {
    rev.member == *member && rev.device == *device && rev.verify(keys).is_ok()
}

impl ServerMode {
    /// `MemberDevices` (198): the devices of the member as this device knows them, from the
    /// local key log (inscriptions and revocations) and from the lockers held here (active
    /// devices and their certificates). No network: as of the last synchronisation. This
    /// device first, then the active devices by inscription, the revoked ones last.
    ///
    /// # Errors
    /// [`ServerCode::NotJoined`].
    pub(super) fn member_devices(&self) -> Result<ServerReply, ServerCode> {
        let me = self.me();
        let j = self.joined()?;
        let mut found: BTreeMap<Id16, MemberDevice> = BTreeMap::new();
        let entry = |found: &mut BTreeMap<Id16, MemberDevice>, device: Id16| {
            found.entry(device).or_insert_with(|| MemberDevice {
                device,
                this_device: device == me.device,
                revoked: false,
                logged_ms: None,
                issued_ms: None,
                enrol_code: None,
                lockers: Vec::new(),
            });
        };
        let known = |found: &mut BTreeMap<Id16, MemberDevice>,
                     cert: &hirzla_vault::model::DeviceCert| {
            entry(found, cert.device);
            if let Some(d) = found.get_mut(&cert.device) {
                if d.enrol_code.is_none() {
                    d.enrol_code =
                        hirzla_sync::enrol::control_code(&cert.device, &cert.sig, &cert.kem).ok();
                    d.issued_ms = Some(cert.issued_ms);
                }
            }
        };
        known(&mut found, self.device.cert());
        for e in read_log(&j.keylog.monitor)?.entries() {
            let Some(device) = e.device.filter(|_| e.member == me.member) else {
                continue;
            };
            entry(&mut found, device);
            if let Some(d) = found.get_mut(&device) {
                match e.kind {
                    EntryKind::DeviceCert => d.logged_ms = Some(e.logged_ms),
                    EntryKind::DeviceRevocation => d.revoked = true,
                    _ => {}
                }
            }
        }
        for (id, s) in &j.lockers {
            let Some(a) = s.replica.authorization() else {
                continue;
            };
            let state = a.access().state();
            if let Some(m) = state.member(&me.member) {
                for cert in m.devices.values() {
                    known(&mut found, cert);
                    if let Some(d) = found.get_mut(&cert.device) {
                        d.lockers.push(*id);
                    }
                }
            }
            for d in found.values_mut() {
                d.revoked |= state.is_revoked(&me.member, &d.device);
            }
        }
        let mut devices: Vec<MemberDevice> = found.into_values().collect();
        devices.sort_by_key(|d| {
            (
                !d.this_device,
                d.revoked,
                d.logged_ms.unwrap_or(u64::MAX),
                d.device,
            )
        });
        Ok(ServerReply::Devices(devices))
    }

    /// `DeviceRevoke` (49).
    ///
    /// # Errors
    /// [`ErrorCode::NotFound`] for this device or a device unknown to the member,
    /// [`ServerCode::AlreadyRevoked`], [`ServerCode::Forbidden`] without the member key,
    /// [`ServerCode::KeyLogRejected`] while the key log is suspect, [`ErrorCode::Unsupported`]
    /// when no locker held here carries the device and the server does not know
    /// `PostRevocation`, [`ServerCode::LockerFrozen`] when every locker that carries it is
    /// frozen, network errors.
    pub(super) fn device_revoke(
        &mut self,
        vault: &Vault,
        device: Id16,
    ) -> Result<ServerReply, ServerCode> {
        let me = self.me();
        self.joined()?;
        if device == me.device {
            return Err(general(ErrorCode::NotFound));
        }
        self.revocable(&me.member, &device)?;
        if !vault.holds_member_key() {
            return Err(ServerCode::Forbidden);
        }
        let mut client = self.session()?;
        self.update_keylog(vault, &mut client)?;
        self.keylog_sound()?;
        // The key log may have learnt the revocation from another certification device.
        self.revocable(&me.member, &device)?;
        let now = self.now();
        let carriers = self.carriers(&me.member, &device)?;
        if carriers.is_empty() {
            let result = self.post_revocation(vault, &mut client, device, now);
            let _ = client.bye();
            return result;
        }
        let frozen = self.frozen_lockers(now)?;
        let open: Vec<Id16> = carriers
            .into_iter()
            .filter(|l| !frozen.contains(l))
            .collect();
        if open.is_empty() {
            return Err(ServerCode::LockerFrozen);
        }
        let rev = self.sign_revocation(vault, me.member, device, now)?;
        // A revocation issued here is expected in the key log, not an alert (§ 6.4).
        let object = revocation_object(&rev).map_err(internal)?;
        write_log(&self.joined()?.keylog.monitor)?.expect_own(object);
        let mut emitted = 0u64;
        {
            let j = self.joined.as_mut().ok_or(ServerCode::NotJoined)?;
            for id in &open {
                let s = j.lockers.get_mut(id).ok_or(general(ErrorCode::NotFound))?;
                s.replica.device_remove(rev.clone()).map_err(emit_error)?;
                emitted += 1;
            }
        }
        let mut failure = None;
        for id in &open {
            if let Err(e) = self.publish(vault, &mut client, id) {
                failure = Some(e);
                break;
            }
        }
        if failure.is_none() {
            // The inscription (kind 3) is read while it is still expected.
            failure = self.update_keylog(vault, &mut client).err();
        }
        let _ = client.bye();
        match failure {
            Some(e) => Err(e),
            None => Ok(ServerReply::DeviceRevoked { lockers: emitted }),
        }
    }

    /// Posts the revocation of `device` to the key log, when no locker held here carries it
    /// (ADR 0066), then reads the key log again, where the inscription is expected.
    fn post_revocation(
        &mut self,
        vault: &Vault,
        client: &mut hirzla_sync::net::client::Client,
        device: Id16,
        now: u64,
    ) -> Result<ServerReply, ServerCode> {
        let me = self.me();
        let rev = self.sign_revocation(vault, me.member, device, now)?;
        let object = revocation_object(&rev).map_err(internal)?;
        write_log(&self.joined()?.keylog.monitor)?.expect_own(object);
        match client.post_revocation(&rev) {
            Ok(_) => {}
            // A server older than ADR 0066 does not know the message: as before it.
            Err(NetError::Refused(c)) if c == code::MALFORMED => {
                return Err(general(ErrorCode::Unsupported));
            }
            Err(e) => return Err(net(e)),
        }
        self.update_keylog(vault, client)?;
        Ok(ServerReply::DeviceRevoked { lockers: 0 })
    }

    /// Signs the revocation of `device` with the member key, inside the vault.
    fn sign_revocation(
        &self,
        vault: &Vault,
        member: Id16,
        device: Id16,
        now: u64,
    ) -> Result<DeviceRevocation, ServerCode> {
        let issuer_sig = vault
            .sign_device_revocation(&device, now)
            .map_err(|e| match e {
                VaultError::Unsupported => ServerCode::Forbidden,
                VaultError::InvalidInput => general(ErrorCode::NotFound),
                other => internal(other),
            })?;
        Ok(DeviceRevocation {
            member,
            device,
            revoked_ms: now,
            issuer_sig,
        })
    }

    /// Whether `device` is a device of `member` known here and not revoked yet: in the key
    /// log, or in a locker held here.
    fn revocable(&self, member: &Id16, device: &Id16) -> Result<(), ServerCode> {
        let j = self.joined()?;
        let in_log = read_log(&j.keylog.monitor)?
            .directory()
            .device(member, device);
        if in_log.is_some_and(|r| r.revocation.is_some()) {
            return Err(ServerCode::AlreadyRevoked);
        }
        let mut known = in_log.is_some();
        for s in j.lockers.values() {
            let Some(a) = s.replica.authorization() else {
                continue;
            };
            let state = a.access().state();
            if state.is_revoked(member, device) {
                return Err(ServerCode::AlreadyRevoked);
            }
            known |= state
                .member(member)
                .is_some_and(|e| e.devices.contains_key(device));
        }
        if known {
            Ok(())
        } else {
            Err(general(ErrorCode::NotFound))
        }
    }

    /// The lockers held here that can carry the `DeviceRemove`: served by the server, the
    /// member holds a role there and the device is active there (`sync-protocol.md` § 9.7).
    fn carriers(&self, member: &Id16, device: &Id16) -> Result<BTreeSet<Id16>, ServerCode> {
        let j = self.joined()?;
        Ok(j.lockers
            .iter()
            .filter(|(_, s)| s.access)
            .filter(|(_, s)| {
                s.replica
                    .authorization()
                    .is_some_and(|a| a.access().state().active_device(member, device).is_some())
            })
            .map(|(id, _)| *id)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::revokes_this_device;
    use hirzla_sync::testing::TestMember;

    /// Only a revocation of this very device, signed by this member's key, erases (ADR 0089);
    /// every other one is refused and nothing is erased.
    #[test]
    fn only_a_genuine_revocation_of_this_device_erases() {
        let alice = TestMember::new();
        let mallory = TestMember::new();
        let phone = [7; 16];
        let other = [8; 16];
        let keys = &alice.keys;
        let member = &alice.keys.member;

        assert!(revokes_this_device(
            &alice.revoke(&phone),
            member,
            &phone,
            keys
        ));
        // Another device of the same member.
        assert!(!revokes_this_device(
            &alice.revoke(&other),
            member,
            &phone,
            keys
        ));
        // Signed by another member, for this device identifier.
        assert!(!revokes_this_device(
            &mallory.revoke(&phone),
            member,
            &phone,
            keys
        ));
        // Another member's revocation, relabelled with this member: the signature fails.
        let mut relabelled = mallory.revoke(&phone);
        relabelled.member = *member;
        assert!(!revokes_this_device(&relabelled, member, &phone, keys));
        // Signature altered.
        let mut altered = alice.revoke(&phone);
        if let Some(b) = altered.issuer_sig.last_mut() {
            *b ^= 1;
        }
        assert!(!revokes_this_device(&altered, member, &phone, keys));
        // Signature missing.
        let mut unsigned = alice.revoke(&phone);
        unsigned.issuer_sig.clear();
        assert!(!revokes_this_device(&unsigned, member, &phone, keys));
        // Body altered after signing (time).
        let mut redated = alice.revoke(&phone);
        redated.revoked_ms += 1;
        assert!(!revokes_this_device(&redated, member, &phone, keys));
    }
}
