//! Commands of the server mode (`docs/api-locale.md` § 15.6): joining a `hirzlad`,
//! synchronising, shared lockers and roles. The core does every network exchange and holds
//! every key; this module only formats requests and replies.

use hirzla_core::client::Client;
use hirzla_core::proto::{ErrorCode, ErrorReply, LockerEntry, Reply, Request};
use hirzla_core::server_mode::proto::{
    normalise_fingerprint, AlertKind, KeyLogStatus, QuarantinedOp, QuorumAction, QuorumState,
    ReceivedRequest, Role, ServerCode, ServerReply, ServerRequest, SuspectReason,
};
use hirzla_vault::model::{Id16, OpId};
use zeroize::Zeroizing;

use crate::args::{
    DeviceEnrolCommand, DeviceRevokeCommand, LockerCommand, QuarantineCommand, QuorumCommand,
    QuorumWhat, ServerCommand,
};
use crate::{client_message, hex, refusal_message, say, Session};

pub(crate) fn server_message(code: ServerCode) -> String {
    match code {
        ServerCode::General(c) => refusal_message(&ErrorReply::new(c)),
        ServerCode::NotJoined => tr!("server.not_joined"),
        ServerCode::AlreadyJoined => tr!("server.already_joined"),
        ServerCode::ServerUnverified => tr!("server.unverified"),
        ServerCode::FingerprintMismatch => tr!("server.fingerprint_mismatch"),
        ServerCode::ServerUnreachable => tr!("server.unreachable"),
        ServerCode::DeviceRevoked => tr!("server.device_revoked"),
        ServerCode::ServerRefused(3) => tr!("server.refused_device"),
        ServerCode::ServerRefused(c) => tr!("server.refused", code = c),
        ServerCode::Forbidden => tr!("server.forbidden"),
        ServerCode::UnknownMember => tr!("server.unknown_member"),
        ServerCode::KeyLogRejected => tr!("server.keylog_rejected"),
        ServerCode::ApprovalInvalid => tr!("server.approval_invalid"),
        ServerCode::QuorumNotMet(counted, required) => {
            trn!("server.quorum_not_met", counted, required = required)
        }
        ServerCode::LockerFrozen => tr!("server.locker_frozen"),
        ServerCode::InvitationInvalid => tr!("server.invitation_invalid"),
        ServerCode::AlreadyRevoked => tr!("server.already_revoked"),
    }
}

/// A text argument: the text itself, or `@FILE` to read it from a file.
pub(crate) fn text_arg(typed: &str) -> Result<String, String> {
    match typed.strip_prefix('@') {
        Some(path) => std::fs::read_to_string(path)
            .map(|t| t.trim().to_owned())
            .map_err(|_| tr!("server.read_failed", path = path)),
        None => Ok(typed.trim().to_owned()),
    }
}

/// Explanations go to standard error, so that the text to hand over is alone on standard
/// output.
pub(crate) fn note(text: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "{text}");
}

pub(crate) fn call_server(c: &mut Client, request: &ServerRequest) -> Result<ServerReply, String> {
    match c.call_server(request) {
        Ok(Ok(r)) => Ok(r),
        Ok(Err(code)) => Err(server_message(code)),
        Err(e) => Err(client_message(&e)),
    }
}

pub(crate) fn bad_reply<T>() -> Result<T, String> {
    Err(tr!("client.protocol"))
}

/// A fingerprint in groups of five characters, easier to compare aloud.
pub(crate) fn grouped(fp: &str) -> String {
    fp.as_bytes()
        .chunks(5)
        .map(|c| String::from_utf8_lossy(c).into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

fn fingerprint_arg(typed: &str) -> Result<String, String> {
    normalise_fingerprint(typed).ok_or_else(|| tr!("server.bad_fingerprint"))
}

pub fn role_name(r: Role) -> String {
    match r {
        Role::Owner => tr!("role.owner"),
        Role::Manager => tr!("role.manager"),
        Role::Editor => tr!("role.editor"),
        Role::Reader => tr!("role.reader"),
        Role::BlindUser => tr!("role.blind"),
        Role::Auditor => tr!("role.auditor"),
    }
}

fn role_by_name(name: &str) -> Result<Role, String> {
    match name {
        "proprietaire" | "propriétaire" => Ok(Role::Owner),
        "gestionnaire" => Ok(Role::Manager),
        "editeur" | "éditeur" => Ok(Role::Editor),
        "lecteur" => Ok(Role::Reader),
        "sans-divulgation" => Ok(Role::BlindUser),
        "auditeur" => Ok(Role::Auditor),
        _ => Err(tr!("server.unknown_role", name = name)),
    }
}

pub(crate) fn member_arg(typed: &str) -> Result<Id16, String> {
    id_arg(typed, "MEMBRE")
}

fn device_arg(typed: &str) -> Result<Id16, String> {
    id_arg(typed, "APPAREIL")
}

fn id_arg(typed: &str, what: &str) -> Result<Id16, String> {
    let bad = || tr!("server.bad_id", what = what);
    if typed.len() != 32 || !typed.is_ascii() {
        return Err(bad());
    }
    let mut id = [0u8; 16];
    for (i, b) in id.iter_mut().enumerate() {
        *b = u8::from_str_radix(&typed[2 * i..2 * i + 2], 16).map_err(|_| bad())?;
    }
    Ok(id)
}

/// The shared lockers the core lists.
fn shared_lockers(c: &mut Client) -> Result<Vec<LockerEntry>, String> {
    match c
        .call(&Request::List {
            query: None,
            include_trash: false,
        })
        .map_err(|e| client_message(&e))?
    {
        Reply::List { lockers, .. } => Ok(lockers.into_iter().filter(|l| !l.personal).collect()),
        _ => bad_reply(),
    }
}

/// Finds a shared locker by exact name (case-insensitive) or by identifier prefix.
pub fn resolve_locker(c: &mut Client, typed: &str) -> Result<Id16, String> {
    let lockers = shared_lockers(c)?;
    let lower = typed.to_ascii_lowercase();
    let by_prefix = lower.len() >= 4 && lower.chars().all(|ch| ch.is_ascii_hexdigit());
    let hits: Vec<&LockerEntry> = lockers
        .iter()
        .filter(|l| {
            l.name
                .chars()
                .flat_map(char::to_lowercase)
                .eq(typed.chars().flat_map(char::to_lowercase))
                || (by_prefix && hex(&l.id).starts_with(&lower))
        })
        .collect();
    match hits.as_slice() {
        [one] => Ok(one.id),
        [] => Err(tr!("server.locker_not_found", locker = typed)),
        _ => Err(tr!("folder.lockers_ambiguous")),
    }
}

pub fn run_server(session: &Session, command: &ServerCommand) -> Result<(), String> {
    let mut c = session.connect(false)?;
    match command {
        ServerCommand::Invitation => {
            let ServerReply::Invitation(link) =
                call_server(&mut c, &ServerRequest::ServerInvitation)?
            else {
                return bad_reply();
            };
            if crate::term::interactive() {
                note(&tr!("server.invitation_scan"));
                if let Some(qr) = qr_terminal(&link) {
                    say(&qr);
                }
            }
            say(&link);
            Ok(())
        }
        ServerCommand::Identity { output } => {
            let ServerReply::Identity {
                member_keys,
                fingerprint,
                device,
                control_code,
                name,
            } = call_server(&mut c, &ServerRequest::ServerIdentity)?
            else {
                return bad_reply();
            };
            if let Some(path) = output {
                std::fs::write(path, &member_keys).map_err(|_| tr!("server.write_failed"))?;
                say(&tr!("server.identity_written", path = path.display()));
            }
            say(&tr!(
                "server.identity",
                member = hex(&member_id(&member_keys)?),
                name = name
                    .as_deref()
                    .map_or_else(|| tr!("server.no_name"), str::to_owned),
                fingerprint = grouped(&fingerprint),
                device = hex(&device),
                code = control_code,
            ));
            Ok(())
        }
        ServerCommand::Join {
            url,
            ca,
            fingerprint,
        } => {
            let roots = std::fs::read(ca).map_err(|_| tr!("server.ca_read_failed"))?;
            let fingerprint = fingerprint.as_deref().map(fingerprint_arg).transpose()?;
            let ServerReply::Joined {
                fingerprint,
                verified,
                account,
                ..
            } = call_server(
                &mut c,
                &ServerRequest::ServerJoin {
                    url: url.clone(),
                    roots,
                    fingerprint,
                },
            )?
            else {
                return bad_reply();
            };
            if verified {
                say(&tr!("server.joined", fingerprint = grouped(&fingerprint)));
                say_account(account);
            } else {
                say(&tr!(
                    "server.joined_unverified",
                    fingerprint = grouped(&fingerprint)
                ));
            }
            Ok(())
        }
        ServerCommand::JoinLink { link } => {
            let link = text_arg(link)?;
            let ServerReply::Joined {
                fingerprint,
                account,
                ..
            } = call_server(&mut c, &ServerRequest::ServerJoinLink { link })?
            else {
                return bad_reply();
            };
            say(&tr!(
                "vault_new.joined",
                fingerprint = grouped(&fingerprint)
            ));
            say_account(account);
            Ok(())
        }
        ServerCommand::Confirm { fingerprint } => {
            let fingerprint = fingerprint_arg(fingerprint)?;
            let ServerReply::Confirmed { account } =
                call_server(&mut c, &ServerRequest::ServerConfirm { fingerprint })?
            else {
                return bad_reply();
            };
            say(&tr!("server.confirmed"));
            say_account(account);
            Ok(())
        }
        ServerCommand::Name { name } => {
            call_server(&mut c, &ServerRequest::ProfileSet { name: name.clone() })?;
            if name.is_empty() {
                say(&tr!("server.name_removed"));
            } else {
                say(&tr!("server.name_set", name = name));
            }
            Ok(())
        }
        ServerCommand::Search { text } => {
            let ServerReply::Found { members, more } =
                call_server(&mut c, &ServerRequest::MemberSearch { text: text.clone() })?
            else {
                return bad_reply();
            };
            if members.is_empty() {
                say(&tr!("server.no_member_named"));
            }
            for m in &members {
                say(&format!(
                    "{}  {}  {}  {}",
                    hex(&m.member),
                    grouped(&m.fingerprint),
                    if m.verified {
                        tr!("server.fingerprint_compared")
                    } else {
                        tr!("server.fingerprint_to_compare")
                    },
                    tr!("org.quoted_name", name = m.name)
                ));
            }
            if more {
                note(&tr!("server.more_members"));
            }
            if !members.is_empty() {
                note(&tr!("server.name_proves_nothing"));
            }
            Ok(())
        }
        ServerCommand::Verify {
            member,
            fingerprint,
        } => {
            let member = member_arg(member)?;
            let fingerprint = fingerprint_arg(fingerprint)?;
            call_server(
                &mut c,
                &ServerRequest::MemberVerify {
                    member,
                    fingerprint,
                },
            )?;
            say(&tr!("server.verified_member"));
            Ok(())
        }
        ServerCommand::Status => {
            let ServerReply::Status {
                server,
                lockers,
                keylog,
                ..
            } = call_server(&mut c, &ServerRequest::ServerStatus)?
            else {
                return bad_reply();
            };
            let Some((url, _, fingerprint, verified)) = server else {
                say(&tr!("server.none_self"));
                return Ok(());
            };
            say(&tr!(
                "server.status",
                url = url,
                fingerprint = grouped(&fingerprint),
                state = if verified {
                    tr!("server.verified")
                } else {
                    tr!("server.not_verified")
                }
            ));
            if let Some(k) = &keylog {
                say(&keylog_lines(k));
            }
            if lockers.is_empty() {
                say(&tr!("server.no_shared_locker"));
            }
            for l in &lockers {
                let name = l
                    .name
                    .as_ref()
                    .map_or_else(|| tr!("server.unreadable_name"), |n| n.as_str().to_owned());
                let role = l.role.map_or_else(|| tr!("server.no_role"), role_name);
                let mut line = format!(
                    "{}  {name}  {role}  {}",
                    hex(&l.id[..4]),
                    tr!("server.to_send", n = l.unsent)
                );
                if l.pending > 0 {
                    line.push_str(&format!(", {}", tr!("server.pending", n = l.pending)));
                }
                if l.quarantined > 0 {
                    line.push_str(&format!(
                        ", {}",
                        tr!("server.quarantined", n = l.quarantined)
                    ));
                }
                if !l.access {
                    line.push_str(&format!(", {}", tr!("server.access_removed")));
                }
                if l.frozen {
                    line.push_str(&format!(", {}", tr!("server.frozen")));
                }
                say(&line);
            }
            Ok(())
        }
        ServerCommand::Sync => {
            let ServerReply::Synced(reports) = call_server(&mut c, &ServerRequest::ServerSync)?
            else {
                return bad_reply();
            };
            if reports.is_empty() {
                say(&tr!("server.synced_none"));
            }
            for r in &reports {
                let mut line = format!(
                    "{}  {}, {}",
                    hex(&r.locker[..4]),
                    trn!("server.received", r.received),
                    trn!("server.sent", r.sent)
                );
                if r.refused > 0 {
                    line.push_str(&format!(", {}", trn!("server.refused_ops", r.refused)));
                }
                if !r.access {
                    line.push_str(&format!(", {}", tr!("server.access_removed_by_server")));
                }
                say(&line);
            }
            Ok(())
        }
    }
}

/// The state of the local key log and its alerts (`docs/api-locale.md` § 15.2, ADR 0041).
fn keylog_lines(k: &KeyLogStatus) -> String {
    let mut out = match k.suspect {
        None => trn!("server.keylog_ok", k.entries),
        Some(r) => tr!(
            "server.keylog_suspect",
            reason = match r {
                SuspectReason::RootMismatch => tr!("server.suspect_root"),
                SuspectReason::SizeDecrease => tr!("server.suspect_size"),
                SuspectReason::RuleViolation => tr!("server.suspect_rule"),
                SuspectReason::PeerHead | SuspectReason::Unserved => tr!("server.suspect_peer"),
                SuspectReason::ProofEntry => tr!("server.suspect_proof"),
            }
        ),
    };
    for a in &k.alerts {
        let what = match a.kind {
            AlertKind::ForeignMemberKey => tr!("server.alert_foreign_key"),
            AlertKind::UnknownOwnDevice => {
                let d = a.device.map_or_else(String::new, |d| hex(&d));
                tr!("server.alert_unknown_device", device = d)
            }
            AlertKind::UnknownOwnRevocation => tr!(
                "server.alert_unknown_revocation",
                device = a.device.map_or_else(String::new, |d| hex(&d))
            ),
            AlertKind::WithheldRemoval => tr!("server.alert_withheld_removal"),
            AlertKind::UninscribedRemoval => tr!("server.alert_uninscribed_removal"),
            AlertKind::WithheldInscription => tr!("server.alert_withheld_inscription"),
            AlertKind::WithheldOperation => tr!("server.alert_withheld_operation"),
            AlertKind::UnknownOwnProfile => tr!("server.alert_unknown_profile"),
        };
        let mut place = String::new();
        if let Some(i) = a.index {
            place.push_str(&format!(", {}", tr!("server.alert_entry", i = i)));
        }
        if let Some(l) = a.locker {
            place.push_str(&format!(
                ", {}",
                tr!("server.alert_locker", id = hex(&l[..4]))
            ));
        }
        out.push('\n');
        out.push_str(&tr!("server.alert", what = what, place = place));
    }
    out
}

fn say_account(account: bool) {
    if account {
        say(&tr!("vault_new.account_known"));
    } else {
        say(&tr!("server.account_unknown"));
    }
}

/// The member identifier inside an encoded `MemberKeys`.
fn member_id(member_keys: &[u8]) -> Result<Id16, String> {
    let v = hirzla_vault::cbor::decode(member_keys).map_err(|_| tr!("client.protocol"))?;
    hirzla_vault::model::MemberKeys::from_value(&v)
        .map(|k| k.member)
        .map_err(|_| tr!("client.protocol"))
}

pub fn run_locker(session: &Session, command: &LockerCommand) -> Result<(), String> {
    let mut c = session.connect(false)?;
    match command {
        LockerCommand::Create { name } => {
            let ServerReply::LockerCreated(id) = call_server(
                &mut c,
                &ServerRequest::SharedLockerCreate {
                    name: Zeroizing::new(name.clone()),
                },
            )?
            else {
                return bad_reply();
            };
            say(&tr!(
                "server.locker_created",
                name = name,
                id = hex(&id[..4])
            ));
            Ok(())
        }
        LockerCommand::Members { locker } => {
            let locker = resolve_locker(&mut c, locker)?;
            let ServerReply::Members { members, .. } =
                call_server(&mut c, &ServerRequest::LockerMembers { locker })?
            else {
                return bad_reply();
            };
            for m in &members {
                say(&format!(
                    "{}  {}  {}  {}  {}{}{}",
                    hex(&m.member),
                    crate::i18n::pad(&role_name(m.role), 16),
                    trn!("server.devices", m.devices),
                    grouped(&m.fingerprint),
                    if m.verified {
                        tr!("server.fingerprint_compared")
                    } else {
                        tr!("server.fingerprint_to_compare")
                    },
                    if m.proven {
                        String::new()
                    } else {
                        format!("  ({})", tr!("server.unproven"))
                    },
                    m.name.as_deref().map_or_else(String::new, |n| format!(
                        "  {}",
                        tr!("org.quoted_name", name = n)
                    )),
                ));
            }
            Ok(())
        }
        LockerCommand::Add {
            locker,
            member,
            role,
            fingerprint,
        } => {
            let role = role_by_name(role)?;
            let member = member_arg(member)?;
            let fingerprint = fingerprint.as_deref().map(fingerprint_arg).transpose()?;
            let locker = resolve_locker(&mut c, locker)?;
            let ServerReply::Granted {
                fingerprint,
                devices,
                name,
            } = call_server(
                &mut c,
                &ServerRequest::RoleGrant {
                    locker,
                    member,
                    role,
                    fingerprint,
                },
            )?
            else {
                return bad_reply();
            };
            let devices = trn!("server.devices", devices);
            say(&match name.as_deref() {
                Some(n) => tr!(
                    "server.granted_to",
                    role = role_name(role),
                    name = n,
                    fingerprint = grouped(&fingerprint),
                    devices = devices
                ),
                None => tr!(
                    "server.granted",
                    role = role_name(role),
                    fingerprint = grouped(&fingerprint),
                    devices = devices
                ),
            });
            Ok(())
        }
        LockerCommand::Remove { locker, member } => {
            let member = member_arg(member)?;
            let locker = resolve_locker(&mut c, locker)?;
            call_server(&mut c, &ServerRequest::RoleRevoke { locker, member })?;
            say(&tr!("server.member_removed"));
            Ok(())
        }
        LockerCommand::Export { .. } | LockerCommand::Import { .. } => {
            drop(c);
            crate::locker_export::run(session, command)
        }
    }
}

/// `appareil liste`: the devices of the member as this device knows them (`MemberDevices`),
/// to find a lost or stolen phone and revoke it.
pub fn run_device_list(session: &Session) -> Result<(), String> {
    let mut c = session.connect(false)?;
    let ServerReply::Devices(devices) = call_server(&mut c, &ServerRequest::MemberDevices)? else {
        return bad_reply();
    };
    for d in &devices {
        let state = if d.this_device {
            tr!("device.this")
        } else if d.revoked {
            tr!("device.revoked")
        } else {
            tr!("device.active")
        };
        let code = d
            .enrol_code
            .as_deref()
            .map(grouped)
            .unwrap_or_else(|| "—".into());
        let when = d
            .logged_ms
            .map(|t| tr!("device.logged", date = crate::selfmode::date(t)))
            .unwrap_or_else(|| tr!("device.not_logged"));
        say(&format!(
            "{}  {}  {code}  {when}  {}",
            hex(&d.device),
            crate::i18n::pad(&state, 12),
            trn!("device.lockers", d.lockers.len())
        ));
    }
    if devices.iter().any(|d| !d.this_device && !d.revoked) {
        note(&tr!("device.list_note"));
    }
    Ok(())
}

/// `appareil revoquer APPAREIL [--oui]` (ADR 0059): the member key of this device signs
/// the revocation, published in every locker where the device appears.
pub fn run_device_revoke(session: &Session, command: &DeviceRevokeCommand) -> Result<(), String> {
    let device = device_arg(&command.device)?;
    if !command.yes {
        if !crate::term::interactive() {
            return Err(tr!("device.revoke_confirm_yes"));
        }
        note(&tr!("device.revoke_warning", device = hex(&device)));
        if !confirm(&tr!("prompt.revoke_device"))? {
            say(&tr!("device.revoke_abandoned"));
            return Ok(());
        }
    }
    let mut c = session.connect(false)?;
    let reply = match c.call_server(&ServerRequest::DeviceRevoke { device }) {
        Ok(Ok(r)) => r,
        Ok(Err(code)) => return Err(device_revoke_message(code)),
        Err(e) => return Err(client_message(&e)),
    };
    let ServerReply::DeviceRevoked { lockers } = reply else {
        return bad_reply();
    };
    say(&trn!("device.revoked_in", lockers));
    Ok(())
}

/// `appareil ajouter CODE` (ADR 0081): fetches the keys of the new device by its code,
/// shows the member fingerprint to compare, certifies it on « oui », then waits until it has
/// authenticated to add it to the shared lockers.
pub fn run_device_enrol(session: &Session, command: &DeviceEnrolCommand) -> Result<(), String> {
    if !crate::term::interactive() {
        return Err(tr!("device.enrol_terminal"));
    }
    let mut c = session.connect(false)?;
    let mut call = |r: &ServerRequest| match c.call_server(r) {
        Ok(Ok(r)) => Ok(r),
        Ok(Err(code)) => Err(device_enrol_message(code)),
        Err(e) => Err(client_message(&e)),
    };
    let ServerReply::EnrolPeer {
        fingerprint,
        device,
    } = call(&ServerRequest::DeviceEnrolFetch {
        code: command.code.clone(),
    })?
    else {
        return bad_reply();
    };
    note(&tr!(
        "device.enrol_fingerprint",
        fingerprint = grouped(&fingerprint)
    ));
    if !confirm(&tr!("prompt.add_device"))? {
        say(&tr!("device.add_abandoned"));
        return Ok(());
    }
    call(&ServerRequest::DeviceEnrolApprove { device })?;
    say(&tr!("device.certified"));
    for _ in 0..300 {
        match call(&ServerRequest::DeviceEnrolComplete { device })? {
            ServerReply::EnrolCompleted(Some(n)) => {
                say(&trn!("device.added", n));
                return Ok(());
            }
            ServerReply::EnrolCompleted(None) => {
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
            _ => return bad_reply(),
        }
    }
    Err(tr!("device.enrol_timeout"))
}

/// Refusals of the enrolment operations (ADR 0081).
pub(crate) fn device_enrol_message(code: ServerCode) -> String {
    match code {
        ServerCode::Forbidden => tr!("device.enrol_forbidden"),
        ServerCode::General(ErrorCode::NotFound) => tr!("device.enrol_not_found"),
        ServerCode::General(ErrorCode::InvalidInput) => tr!("device.enrol_bad_code"),
        ServerCode::FingerprintMismatch => tr!("device.enrol_mismatch"),
        ServerCode::General(ErrorCode::Unsupported) => tr!("device.enrol_no_locker"),
        other => server_message(other),
    }
}

/// Refusals of `DeviceRevoke` that mean something else than for the locker operations.
fn device_revoke_message(code: ServerCode) -> String {
    match code {
        ServerCode::Forbidden => tr!("device.revoke_forbidden"),
        ServerCode::General(ErrorCode::Unsupported) => tr!("device.revoke_no_locker"),
        ServerCode::General(ErrorCode::NotFound) => tr!("device.revoke_not_found"),
        other => server_message(other),
    }
}

/// Asks a question on the terminal: only « oui », or the word for yes in the language of the
/// interface, confirms.
pub(crate) fn confirm(prompt: &str) -> Result<bool, String> {
    use std::io::Write;
    let mut err = std::io::stderr();
    let _ = write!(err, "{prompt}");
    let _ = err.flush();
    let mut line = String::new();
    std::io::stdin()
        .read_line(&mut line)
        .map_err(|_| tr!("term.read_failed"))?;
    let answer = line.trim();
    Ok(answer.eq_ignore_ascii_case("oui")
        || answer.to_lowercase() == tr!("confirm.yes").to_lowercase())
}

fn action_line(
    action: QuorumAction,
    target: Option<&Id16>,
    detail: Option<u64>,
    name: impl Fn(&Id16) -> String,
) -> String {
    match action {
        QuorumAction::OwnerRemoval => tr!(
            "quorum.owner_removal",
            owner = target.map_or_else(String::new, &name)
        ),
        QuorumAction::OwnerRoleChange => tr!(
            "quorum.owner_role_change",
            owner = target.map_or_else(String::new, &name),
            role = detail
                .and_then(Role::from_code)
                .map_or_else(|| tr!("quorum.unknown_role"), role_name)
        ),
        QuorumAction::Policy => tr!("quorum.policy", n = detail.unwrap_or_default()),
        QuorumAction::OrgPolicy => tr!("quorum.org_policy"),
    }
}

fn state_line(q: &QuorumState) -> String {
    let mut line = format!(
        "{}  {}  {}  {}",
        hex(&q.request[..4]),
        tr!("server.alert_locker", id = hex(&q.locker[..4])),
        action_line(q.action, q.target.as_ref(), q.detail, |m| hex(m)),
        trn!("quorum.approvals", q.counted.len(), required = q.required)
    );
    if let Some(t) = q.sent_ms {
        line.push_str(&format!("  {}", tr!("quorum.sent_ago", ago = ago(t))));
    }
    if !q.declined.is_empty() {
        let who: Vec<String> = q.declined.iter().map(|m| hex(&m[..4])).collect();
        line.push_str(&format!(
            "  {}",
            tr!("quorum.declined_by", who = who.join(", "))
        ));
    }
    if q.queued > 0 {
        line.push_str(&format!("  {}", trn!("quorum.queued", q.queued)));
    }
    line
}

/// « il y a … » from a wall clock time in milliseconds.
fn ago(ms: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
    let min = now.saturating_sub(ms) / 60_000;
    match min {
        0 => tr!("ago.now"),
        1..=59 => tr!("ago.minutes", n = min),
        60..=1439 => tr!("ago.hours", n = min / 60),
        _ => tr!("ago.days", n = min / 1440),
    }
}

fn inbox(c: &mut Client) -> Result<Vec<ReceivedRequest>, String> {
    match call_server(c, &ServerRequest::QuorumInbox)? {
        ServerReply::Inbox(r) => Ok(r),
        _ => bad_reply(),
    }
}

/// A member as the approver sees it: name, identifier, fingerprint, compared or not.
fn person(m: &Id16, fp: Option<&str>, name: Option<&str>, verified: bool) -> String {
    let named = name.map_or_else(String::new, |n| {
        format!("{}, ", tr!("org.quoted_name", name = n))
    });
    match fp {
        Some(fp) => format!(
            "{named}{} ({})",
            hex(m),
            if verified {
                tr!("quorum.fp_compared", fingerprint = grouped(fp))
            } else {
                tr!("quorum.fp_to_compare", fingerprint = grouped(fp))
            }
        ),
        None => format!("{named}{} ({})", hex(m), tr!("quorum.fp_unknown")),
    }
}

fn received_text(r: &ReceivedRequest) -> String {
    let mut text = tr!(
        "quorum.received",
        id = hex(&r.request[..4]),
        name = r
            .name
            .as_deref()
            .map_or_else(|| tr!("server.unreadable_name"), |n| n.as_str().to_owned()),
        locker = hex(&r.locker[..4]),
        action = action_line(r.action, r.target.as_ref(), r.detail, |m| person(
            m,
            r.target_fingerprint.as_deref(),
            r.target_name.as_deref(),
            r.target_verified
        )),
        issuer = person(
            &r.issuer,
            r.issuer_fingerprint.as_deref(),
            r.issuer_name.as_deref(),
            r.issuer_verified
        ),
        ago = ago(r.received_ms),
        quorum = r.required,
    );
    if !r.can_sign {
        text.push_str(" · ");
        text.push_str(&tr!("quorum.cannot_sign_it"));
    }
    text
}

/// A received request by the start of its identifier (4 hexadecimal digits at least).
fn resolve_received(list: &[ReceivedRequest], typed: &str) -> Result<ReceivedRequest, String> {
    let lower = typed.to_ascii_lowercase();
    if lower.len() < 4 || !lower.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return Err(tr!("quorum.bad_id"));
    }
    let hits: Vec<&ReceivedRequest> = list
        .iter()
        .filter(|r| hex(&r.request).starts_with(&lower))
        .collect();
    match hits.as_slice() {
        [one] => Ok((*one).clone()),
        [] => Err(tr!("quorum.received_not_found", id = typed)),
        _ => Err(tr!("quorum.ambiguous")),
    }
}

fn requests(c: &mut Client, locker: Option<Id16>) -> Result<Vec<QuorumState>, String> {
    match call_server(c, &ServerRequest::QuorumList { locker })? {
        ServerReply::Requests(r) => Ok(r),
        _ => bad_reply(),
    }
}

/// A request by the start of its identifier (4 hexadecimal digits at least).
fn resolve_request(c: &mut Client, typed: &str) -> Result<Id16, String> {
    let lower = typed.to_ascii_lowercase();
    if lower.len() < 4 || !lower.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return Err(tr!("quorum.bad_id"));
    }
    let hits: Vec<Id16> = requests(c, None)?
        .into_iter()
        .map(|q| q.request)
        .filter(|id| hex(id).starts_with(&lower))
        .collect();
    match hits.as_slice() {
        [one] => Ok(*one),
        [] => Err(tr!("quorum.not_found", id = typed)),
        _ => Err(tr!("quorum.ambiguous")),
    }
}

pub fn run_quorum(session: &Session, command: &QuorumCommand) -> Result<(), String> {
    let mut c = session.connect(false)?;
    match command {
        QuorumCommand::Prepare { locker, what } => {
            let locker = resolve_locker(&mut c, locker)?;
            let (action, target, detail) = match what {
                QuorumWhat::Removal { member } => {
                    (QuorumAction::OwnerRemoval, Some(member_arg(member)?), None)
                }
                QuorumWhat::RoleChange { member, role } => (
                    QuorumAction::OwnerRoleChange,
                    Some(member_arg(member)?),
                    Some(role_by_name(role)?.code()),
                ),
                QuorumWhat::Policy { quorum } => (QuorumAction::Policy, None, Some(*quorum)),
            };
            let ServerReply::Request(q) = call_server(
                &mut c,
                &ServerRequest::QuorumPrepare {
                    locker,
                    action,
                    target,
                    detail,
                },
            )?
            else {
                return bad_reply();
            };
            note(&trn!(
                "quorum.prepared",
                q.required.saturating_sub(1),
                id = hex(&q.request[..4]),
                action = action_line(q.action, q.target.as_ref(), q.detail, |m| hex(m))
            ));
            say(&q.offer);
            Ok(())
        }
        QuorumCommand::Inspect { offer } | QuorumCommand::Approve { offer } => {
            let offer = text_arg(offer)?;
            let ServerReply::Inspected {
                locker,
                name,
                action,
                target,
                target_fingerprint,
                detail,
                issuer,
                issuer_fingerprint,
                can_sign,
                target_name,
                issuer_name,
            } = call_server(
                &mut c,
                &ServerRequest::QuorumInspect {
                    offer: offer.clone(),
                },
            )?
            else {
                return bad_reply();
            };
            let who = |m: &Id16, fp: &Option<String>, name: &Option<String>| {
                let named = name.as_deref().map_or_else(String::new, |n| {
                    format!("{}, ", tr!("org.quoted_name", name = n))
                });
                match fp {
                    Some(fp) => format!(
                        "{named}{} ({})",
                        hex(m),
                        tr!("quorum.fp", fingerprint = grouped(fp))
                    ),
                    None => format!("{named}{} ({})", hex(m), tr!("quorum.fp_unknown")),
                }
            };
            note(&tr!(
                "quorum.inspected",
                name = name
                    .as_deref()
                    .map_or_else(|| tr!("server.unreadable_name"), |n| n.as_str().to_owned()),
                locker = hex(&locker[..4]),
                action = action_line(action, target.as_ref(), detail, |m| who(
                    m,
                    &target_fingerprint,
                    &target_name
                )),
                issuer = who(&issuer, &issuer_fingerprint, &issuer_name)
            ));
            if matches!(command, QuorumCommand::Inspect { .. }) {
                note(&if can_sign {
                    tr!("quorum.can_sign")
                } else {
                    tr!("quorum.cannot_sign")
                });
                return Ok(());
            }
            let ServerReply::Approved(token) =
                call_server(&mut c, &ServerRequest::QuorumApprove { offer })?
            else {
                return bad_reply();
            };
            note(&tr!("quorum.approved"));
            say(&token);
            Ok(())
        }
        QuorumCommand::Collect { token } => {
            let token = text_arg(token)?;
            let ServerReply::Request(q) =
                call_server(&mut c, &ServerRequest::QuorumCollect { token })?
            else {
                return bad_reply();
            };
            say(&tr!("quorum.collected", state = state_line(&q)));
            if q.counted.len() as u64 >= q.required {
                say(&tr!("quorum.reached", id = hex(&q.request[..4])));
            }
            Ok(())
        }
        QuorumCommand::List { locker } => {
            let locker = locker
                .as_deref()
                .map(|l| resolve_locker(&mut c, l))
                .transpose()?;
            let list = requests(&mut c, locker)?;
            if list.is_empty() {
                say(&tr!("quorum.none"));
            }
            for q in &list {
                say(&state_line(q));
            }
            Ok(())
        }
        QuorumCommand::Apply { request } => {
            let request = resolve_request(&mut c, request)?;
            call_server(&mut c, &ServerRequest::QuorumApply { request })?;
            say(&tr!("quorum.applied"));
            Ok(())
        }
        QuorumCommand::Cancel { request } => {
            let request = resolve_request(&mut c, request)?;
            call_server(&mut c, &ServerRequest::QuorumCancel { request })?;
            say(&tr!("quorum.cancelled"));
            Ok(())
        }
        QuorumCommand::Send { request } => {
            let request = resolve_request(&mut c, request)?;
            let ServerReply::Request(q) =
                call_server(&mut c, &ServerRequest::QuorumSend { request })?
            else {
                return bad_reply();
            };
            say(&tr!("quorum.sent", state = state_line(&q)));
            note(&tr!("quorum.sent_note"));
            Ok(())
        }
        QuorumCommand::Inbox => {
            let list = inbox(&mut c)?;
            if list.is_empty() {
                say(&tr!("quorum.inbox_empty"));
            }
            for r in &list {
                say(&received_text(r));
            }
            if !list.is_empty() {
                note(&tr!("quorum.inbox_note"));
            }
            Ok(())
        }
        QuorumCommand::Respond { request, accept } => {
            let r = resolve_received(&inbox(&mut c)?, request)?;
            if *accept {
                say(&received_text(&r));
                // ADR 0070, point 4: a request that came through the server is no safer
                // than one pasted: the device of the initiator may have been stolen.
                let who = r
                    .issuer_name
                    .as_deref()
                    .map_or_else(|| hex(&r.issuer[..4]), |n| tr!("org.quoted_name", name = n));
                note(&tr!("quorum.check_in_person", who = who));
                if !confirm(&tr!("prompt.sign_request"))? {
                    say(&tr!("quorum.nothing_signed"));
                    return Ok(());
                }
            }
            let reply = call_server(
                &mut c,
                &ServerRequest::QuorumRespond {
                    locker: r.locker,
                    request: r.request,
                    accept: *accept,
                },
            )?;
            match reply {
                ServerReply::Approved(token) => {
                    say(&tr!("quorum.responded"));
                    note(&tr!("quorum.responded_offline"));
                    say(&token);
                }
                ServerReply::Done => say(&tr!("quorum.declined")),
                _ => return bad_reply(),
            }
            Ok(())
        }
    }
}

fn quarantine_line(o: &QuarantinedOp) -> String {
    let what = match (&o.title, o.class) {
        (Some(t), _) => tr!("org.quoted_name", name = t.as_str()),
        (None, 2) => tr!("quarantine.control_op"),
        (None, _) => tr!("quarantine.unreadable"),
    };
    format!(
        "{}  {}  {}  {}",
        hex(&o.op_id[..4]),
        tr!("quarantine.member", id = hex(&o.member[..4])),
        if o.cause == 2 {
            tr!("quarantine.fork")
        } else {
            tr!("quarantine.concurrent_removal")
        },
        what
    )
}

/// Operations by the start of their identifier (8 hexadecimal digits at least).
fn resolve_ops(listed: &[QuarantinedOp], typed: &[String]) -> Result<Vec<OpId>, String> {
    let mut out = Vec::new();
    for t in typed {
        let lower = t.to_ascii_lowercase();
        if lower.len() < 8 || !lower.chars().all(|ch| ch.is_ascii_hexdigit()) {
            return Err(tr!("quarantine.bad_op"));
        }
        let hits: Vec<OpId> = listed
            .iter()
            .map(|o| o.op_id)
            .filter(|id| hex(id).starts_with(&lower))
            .collect();
        match hits.as_slice() {
            [one] => out.push(*one),
            [] => return Err(tr!("quarantine.op_not_found", op = t)),
            _ => return Err(tr!("quarantine.op_ambiguous", op = t)),
        }
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

pub fn run_quarantine(session: &Session, command: &QuarantineCommand) -> Result<(), String> {
    let mut c = session.connect(false)?;
    let locker = resolve_locker(&mut c, &command.locker)?;
    let ServerReply::Quarantine { ops, can_decide } =
        call_server(&mut c, &ServerRequest::QuarantineList { locker })?
    else {
        return bad_reply();
    };
    match &command.decide {
        None => {
            if ops.is_empty() {
                say(&tr!("quarantine.none"));
            }
            for o in &ops {
                say(&quarantine_line(o));
            }
            if !ops.is_empty() && !can_decide {
                say(&tr!("quarantine.owners_only"));
            }
            if can_decide {
                // ADR 0059, part 2: the only removal an owner signs for another member's
                // device is the removal of the member (all its devices) from the locker.
                let mut authors: Vec<Id16> = ops.iter().map(|o| o.member).collect();
                authors.sort_unstable();
                authors.dedup();
                for m in authors {
                    say(&tr!(
                        "quarantine.remove_author",
                        id = hex(&m[..4]),
                        locker = command.locker,
                        member = hex(&m)
                    ));
                }
            }
            Ok(())
        }
        Some((accept, typed)) => {
            let chosen = resolve_ops(&ops, typed)?;
            let n = chosen.len();
            call_server(
                &mut c,
                &ServerRequest::QuarantineDecide {
                    locker,
                    ops: chosen,
                    accept: *accept,
                },
            )?;
            say(&if *accept {
                trn!("quarantine.accepted", n)
            } else {
                trn!("quarantine.rejected", n)
            });
            Ok(())
        }
    }
}

/// The QR code of `text` for a terminal: black modules on a white background whatever the
/// terminal's colours, two modules per character (half blocks), with a quiet zone.
fn qr_terminal(text: &str) -> Option<String> {
    use qrcodegen::{QrCode, QrCodeEcc};
    let qr = QrCode::encode_text(text, QrCodeEcc::Low).ok()?;
    let quiet = 2;
    let size = qr.size();
    let dark = |x: i32, y: i32| qr.get_module(x, y);
    let mut out = String::new();
    let mut y = -quiet;
    while y < size + quiet {
        out.push_str("\x1b[30;47m");
        for x in -quiet..size + quiet {
            out.push(match (dark(x, y), dark(x, y + 1)) {
                (true, true) => '\u{2588}',
                (true, false) => '\u{2580}',
                (false, true) => '\u{2584}',
                (false, false) => ' ',
            });
        }
        out.push_str("\x1b[0m\n");
        y += 2;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn parses_roles_members_and_fingerprints() {
        assert_eq!(role_by_name("lecteur").unwrap(), Role::Reader);
        assert_eq!(role_by_name("sans-divulgation").unwrap(), Role::BlindUser);
        assert!(role_by_name("admin").is_err());
        assert_eq!(member_arg(&"0f".repeat(16)).unwrap(), [0x0f; 16]);
        assert!(member_arg("0f").is_err());
        assert!(member_arg(&"zz".repeat(16)).is_err());
        assert_eq!(grouped("ABCDEFGHIJKLMNOPQRST"), "ABCDE FGHIJ KLMNO PQRST");
        assert!(fingerprint_arg("abcde fghij klmno pqrs1").is_err());
        assert_eq!(
            fingerprint_arg("abcde-fghij-klmno-pqr23").unwrap(),
            "ABCDEFGHIJKLMNOPQR23"
        );
    }

    #[test]
    fn operations_are_found_by_prefix() {
        let op = |b: u8| QuarantinedOp {
            op_id: [b; 48],
            member: [1; 16],
            device: [2; 16],
            cause: 1,
            class: 1,
            wall_ms: None,
            title: None,
            secret: None,
            received_ms: 0,
            due_ms: 0,
        };
        let listed = vec![op(0xab), op(0xcd)];
        assert_eq!(
            resolve_ops(&listed, &["CDCDCDCD".into(), "abababab".into()]).unwrap(),
            vec![[0xab; 48], [0xcd; 48]]
        );
        assert!(resolve_ops(&listed, &["abab".into()]).is_err());
        assert!(resolve_ops(&listed, &["efefefef".into()]).is_err());
        assert!(quarantine_line(&listed[0]).contains("retrait concurrent"));
    }

    #[test]
    fn text_arguments_are_trimmed_or_read() {
        assert_eq!(text_arg("  hirzla-accord:x \n").unwrap(), "hirzla-accord:x");
        assert!(text_arg("@/nonexistent/lien.txt").is_err());
    }
}
