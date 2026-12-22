//! Commands of the server mode: server, lockers, approvals, quarantine, organisation,
//! devices.

use std::path::PathBuf;

use super::spec::{unknown_subcommand, Parsed};
use super::{
    number, Command, DeviceEnrolCommand, DeviceRevokeCommand, LockerCommand, OrgCommand,
    QuarantineCommand, QuorumCommand, QuorumWhat, ServerCommand,
};

/// `"serveur"`.
pub(super) fn server(p: &Parsed) -> Result<Command, String> {
    let sub = p.positional.first().map(String::as_str).unwrap_or_default();
    let label = format!("serveur {sub}");
    let arg = |i: usize, what: &str| p.arg(i, &label, what);
    let label = format!("serveur {sub}");
    let only = |names: &[&str]| p.only(&label, names);
    let sub_command = match sub {
        "identite" => {
            p.max_positional(1)?;
            only(&["--sortie"])?;
            ServerCommand::Identity {
                output: p.one("--sortie")?.map(PathBuf::from),
            }
        }
        "rejoindre" if !p.has("--ac") => {
            p.max_positional(2)?;
            only(&[])?;
            let link = arg(1, &tr!("what.link_or_address"))?;
            if !link.starts_with('@') && !link.starts_with("hirzla-invitation:") {
                return Err(tr!("args.join_link"));
            }
            ServerCommand::JoinLink { link }
        }
        "rejoindre" => {
            p.max_positional(2)?;
            only(&["--ac", "--empreinte"])?;
            ServerCommand::Join {
                url: arg(1, &tr!("what.server_address"))?,
                ca: p
                    .one("--ac")?
                    .map(PathBuf::from)
                    .ok_or_else(|| tr!("args.join_ca"))?,
                fingerprint: p.one("--empreinte")?,
            }
        }
        "confirmer" => {
            p.max_positional(2)?;
            only(&[])?;
            ServerCommand::Confirm {
                fingerprint: arg(1, &tr!("what.server_fingerprint"))?,
            }
        }
        "etat" => {
            p.max_positional(1)?;
            only(&[])?;
            ServerCommand::Status
        }
        "sync" => {
            p.max_positional(1)?;
            only(&[])?;
            ServerCommand::Sync
        }
        "invitation" => {
            p.max_positional(1)?;
            only(&[])?;
            ServerCommand::Invitation
        }
        "nom" => {
            p.max_positional(2)?;
            only(&[])?;
            ServerCommand::Name {
                name: arg(1, &tr!("what.display_name"))?,
            }
        }
        "chercher" => {
            p.max_positional(2)?;
            only(&[])?;
            ServerCommand::Search {
                text: arg(1, &tr!("what.search_text"))?,
            }
        }
        "verifier" => {
            p.max_positional(3)?;
            only(&[])?;
            ServerCommand::Verify {
                member: arg(1, &tr!("what.member_fingerprint"))?,
                fingerprint: arg(2, &tr!("what.member_fingerprint"))?,
            }
        }
        _ => return Err(unknown_subcommand("serveur")),
    };
    Ok(Command::Server(sub_command))
}

/// `"casier"`.
pub(super) fn locker(p: &Parsed) -> Result<Command, String> {
    let sub = p.positional.first().map(String::as_str).unwrap_or_default();
    let label = format!("casier {sub}");
    let arg = |i: usize, what: &str| p.arg(i, &label, what);
    for (option, owner) in [
        ("--empreinte", "ajouter"),
        ("--mot-de-passe", "exporter"),
        ("--nom", "importer"),
    ] {
        if sub != owner && p.has(option) {
            return Err(tr!(
                "args.unknown_option_for",
                command = format!("casier {sub}"),
                option = option
            ));
        }
    }
    let sub_command = match sub {
        "creer" => {
            p.max_positional(2)?;
            LockerCommand::Create {
                name: arg(1, &tr!("what.locker_name"))?,
            }
        }
        "membres" => {
            p.max_positional(2)?;
            LockerCommand::Members {
                locker: arg(1, &tr!("what.locker"))?,
            }
        }
        "ajouter" => {
            p.max_positional(4)?;
            LockerCommand::Add {
                locker: arg(1, &tr!("what.locker_member_role"))?,
                member: arg(2, &tr!("what.locker_member_role"))?,
                role: arg(3, &tr!("what.locker_member_role"))?,
                fingerprint: p.one("--empreinte")?,
            }
        }
        "retirer" => {
            p.max_positional(3)?;
            LockerCommand::Remove {
                locker: arg(1, &tr!("what.locker_member"))?,
                member: arg(2, &tr!("what.locker_member"))?,
            }
        }
        "exporter" => {
            p.max_positional(3)?;
            LockerCommand::Export {
                locker: arg(1, &tr!("what.locker_file"))?,
                file: PathBuf::from(arg(2, &tr!("what.locker_file"))?),
                choose_password: p.has("--mot-de-passe"),
            }
        }
        "importer" => {
            p.max_positional(2)?;
            LockerCommand::Import {
                file: PathBuf::from(arg(1, &tr!("what.file"))?),
                name: p.one("--nom")?,
            }
        }
        _ => return Err(unknown_subcommand("casier")),
    };
    Ok(Command::Locker(sub_command))
}

/// `"accord"`.
pub(super) fn quorum(p: &Parsed) -> Result<Command, String> {
    let sub = p.positional.first().map(String::as_str).unwrap_or_default();
    let label = format!("accord {sub}");
    let arg = |i: usize, what: &str| p.arg(i, &label, what);
    let sub_command = match sub {
        "preparer" => {
            let locker = arg(1, &tr!("what.locker_action"))?;
            let what = match p.positional.get(2).map(String::as_str) {
                Some("retrait") => {
                    p.max_positional(4)?;
                    QuorumWhat::Removal {
                        member: arg(3, &tr!("what.member"))?,
                    }
                }
                Some("role") => {
                    p.max_positional(5)?;
                    QuorumWhat::RoleChange {
                        member: arg(3, &tr!("what.member_role"))?,
                        role: arg(4, &tr!("what.member_role"))?,
                    }
                }
                Some("quorum") => {
                    p.max_positional(4)?;
                    QuorumWhat::Policy {
                        quorum: number(&arg(3, &tr!("what.quorum_n"))?, "quorum")?,
                    }
                }
                _ => return Err(tr!("args.prepare_usage")),
            };
            QuorumCommand::Prepare { locker, what }
        }
        "voir" => {
            p.max_positional(2)?;
            QuorumCommand::Inspect {
                offer: arg(1, &tr!("what.request"))?,
            }
        }
        "signer" => {
            p.max_positional(2)?;
            QuorumCommand::Approve {
                offer: arg(1, &tr!("what.request"))?,
            }
        }
        "ajouter" => {
            p.max_positional(2)?;
            QuorumCommand::Collect {
                token: arg(1, &tr!("what.approval"))?,
            }
        }
        "liste" => {
            p.max_positional(2)?;
            QuorumCommand::List {
                locker: p.positional.get(1).cloned(),
            }
        }
        "appliquer" => {
            p.max_positional(2)?;
            QuorumCommand::Apply {
                request: arg(1, &tr!("what.request_id"))?,
            }
        }
        "annuler" => {
            p.max_positional(2)?;
            QuorumCommand::Cancel {
                request: arg(1, &tr!("what.request_id"))?,
            }
        }
        "envoyer" => {
            p.max_positional(2)?;
            QuorumCommand::Send {
                request: arg(1, &tr!("what.request_id"))?,
            }
        }
        "recues" | "reçues" => {
            p.max_positional(1)?;
            QuorumCommand::Inbox
        }
        "repondre" | "répondre" => {
            p.max_positional(3)?;
            let request = arg(1, &tr!("what.request_id_answer"))?;
            let accept = match arg(2, &tr!("what.accept_refuse"))?.as_str() {
                "accepter" => true,
                "refuser" => false,
                _ => return Err(tr!("args.answer_usage")),
            };
            QuorumCommand::Respond { request, accept }
        }
        _ => return Err(unknown_subcommand("accord")),
    };
    Ok(Command::Quorum(sub_command))
}

/// `"quarantaine"`.
pub(super) fn quarantine(p: &Parsed) -> Result<Command, String> {
    let locker = p
        .positional
        .first()
        .cloned()
        .ok_or_else(|| tr!("args.quarantine_locker"))?;
    let decide = match p.positional.get(1).map(String::as_str) {
        None => None,
        Some(verb @ ("accepter" | "rejeter")) => {
            let ops: Vec<String> = p.positional[2..].to_vec();
            if ops.is_empty() {
                return Err(tr!("args.quarantine_ops", verb = verb));
            }
            Some((verb == "accepter", ops))
        }
        Some(_) => return Err(tr!("args.quarantine_usage")),
    };
    Ok(Command::Quarantine(QuarantineCommand { locker, decide }))
}

/// `"organisation"`.
pub(super) fn organisation(p: &Parsed) -> Result<Command, String> {
    let sub = p.positional.first().map(String::as_str).unwrap_or_default();
    let label = format!("organisation {sub}");
    let arg = |i: usize, what: &str| p.arg(i, &label, what);
    if sub != "type" && p.has("--echeance") {
        return Err(tr!(
            "args.unknown_option_for",
            command = format!("organisation {sub}"),
            option = "--echeance"
        ));
    }
    let sub_command = match sub {
        "politique" => {
            p.max_positional(1)?;
            OrgCommand::Policy
        }
        "creer-politique" => {
            p.max_positional(1)?;
            OrgCommand::CreatePolicyLocker
        }
        "confirmer" => {
            p.max_positional(2)?;
            OrgCommand::Confirm {
                fingerprint: arg(1, &tr!("what.policy_fingerprint"))?,
            }
        }
        "comptes" => {
            p.max_positional(1)?;
            OrgCommand::Accounts
        }
        "type" => {
            p.max_positional(3)?;
            OrgCommand::Kind {
                member: arg(1, &tr!("what.member_kind"))?,
                kind: arg(2, &tr!("what.member_kind"))?,
                deadline: p.one("--echeance")?,
            }
        }
        "proposer" => {
            p.max_positional(2)?;
            OrgCommand::Propose {
                file: PathBuf::from(arg(1, &tr!("what.rules_file"))?),
            }
        }
        _ => return Err(unknown_subcommand("organisation")),
    };
    Ok(Command::Org(sub_command))
}

/// `"appareil"`.
pub(super) fn device(p: &Parsed) -> Result<Command, String> {
    p.max_positional(2)?;
    Ok(match p.positional.first().map(String::as_str) {
        Some("liste") => {
            if p.positional.len() > 1 {
                return Err(tr!("args.device_list"));
            }
            Command::DeviceList
        }
        Some("revoquer") => Command::DeviceRevoke(DeviceRevokeCommand {
            device: p
                .positional
                .get(1)
                .cloned()
                .ok_or_else(|| tr!("args.device_revoke"))?,
            yes: p.has("--oui"),
        }),
        Some("ajouter") => Command::DeviceEnrol(DeviceEnrolCommand {
            code: p
                .positional
                .get(1)
                .cloned()
                .ok_or_else(|| tr!("args.device_enrol"))?,
        }),
        _ => return Err(unknown_subcommand("appareil")),
    })
}
