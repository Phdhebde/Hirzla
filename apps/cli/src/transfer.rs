//! `mv … --casier CASIER`: moves a secret to another locker (local API version 23,
//! `docs/api-locale.md` § 30, ADR 0103). What the move changes is shown before it is done:
//! who will read the secret, and who already could.

use hirzla_core::client::Client;
use hirzla_core::proto::{ErrorCode, ListEntry, LockerEntry};
use hirzla_core::server_mode::proto::ServerCode;
use hirzla_core::transfer::proto::{
    ApprovedReader, Outcome, Reader, Target, TransferReply, TransferRequest,
};

use crate::folders::{file_secret, pick_locker, Folders};
use crate::{family, hex, listing, messages, resolve, say, server, term, Session};

fn call_transfer(c: &mut Client, request: &TransferRequest) -> Result<TransferReply, String> {
    family(c.call_transfer(request), |code| {
        messages::transfer(Some(code))
    })
}

/// The members, by verified name, or by fingerprint without one.
fn names(readers: &[Reader]) -> String {
    readers
        .iter()
        .map(|r| {
            r.name
                .clone()
                .unwrap_or_else(|| server::grouped(&r.fingerprint))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// What the core says of moving `entry` to `to`, or why it cannot go there.
fn preview(c: &mut Client, entry: &ListEntry, to: &LockerEntry) -> Result<Target, String> {
    let TransferReply::Preview { targets, blocked } = call_transfer(
        c,
        &TransferRequest::Preview {
            from: entry.locker,
            secrets: vec![entry.id],
        },
    )?
    else {
        return Err(messages::protocol());
    };
    if let Some((_, code)) = blocked.first() {
        return Err(messages::transfer(Some(*code)));
    }
    // The policy locker is not among the targets.
    let target = targets
        .into_iter()
        .find(|t| t.locker == to.id)
        .ok_or_else(|| messages::transfer(Some(ServerCode::Forbidden)))?;
    if let Some(code) = target.refusal {
        return Err(messages::transfer(Some(code)));
    }
    if !target.stays.is_empty() {
        let code = ServerCode::General(ErrorCode::Unsupported);
        return Err(messages::transfer(Some(code)));
    }
    Ok(target)
}

/// Tells who already could read the secret and who will, and asks for the latter. `false`: the
/// user gave up.
fn accept(target: &Target, to: &LockerEntry, yes: bool) -> Result<bool, String> {
    if !target.loses.is_empty() {
        server::note(&tr!("move.loses", names = names(&target.loses)));
    }
    if target.gains.is_empty() {
        return Ok(true);
    }
    server::note(&tr!(
        "move.gains",
        locker = to.name.as_str(),
        names = names(&target.gains)
    ));
    if yes {
        return Ok(true);
    }
    if !term::interactive() {
        return Err(tr!("move.confirm_with_yes"));
    }
    server::confirm(&tr!("prompt.move_secret"))
}

/// `mv NOM|--id ID [DOSSIER] --casier CASIER [--oui]`.
pub fn run(
    session: &Session,
    name: Option<&str>,
    id: Option<&str>,
    locker: &str,
    folder: Option<&str>,
    yes: bool,
) -> Result<(), String> {
    let mut c = session.connect(false)?;
    let entry = resolve(&mut c, name, id)?;
    let (_, lockers) = listing(&mut c, None, false)?;
    let to = pick_locker(&lockers, Some(locker))?;
    if to.id == entry.locker {
        return match folder {
            Some(folder) => file_secret(&mut c, &entry, folder),
            None => {
                say(&tr!("move.already_there", locker = to.name.as_str()));
                Ok(())
            }
        };
    }
    let from = lockers
        .iter()
        .find(|l| l.id == entry.locker)
        .map_or("", |l| l.name.as_str());
    // Asked again as long as the members change between the answer and the move.
    let reply = loop {
        let target = preview(&mut c, &entry, &to)?;
        let folders = Folders {
            folders: &target.folders,
        };
        let folder = folder.map(|f| folders.resolve(f)).transpose()?.flatten();
        if !accept(&target, &to, yes)? {
            say(&tr!("move.abandoned"));
            return Ok(());
        }
        let request = TransferRequest::Transfer {
            from: entry.locker,
            secrets: vec![entry.id],
            to: to.id,
            folder,
            approved: target.gains.iter().map(ApprovedReader::from).collect(),
        };
        match c.call_transfer(&request) {
            // `--oui` accepted the members named above, not others.
            Ok(Err(code @ ServerCode::ReadersChanged)) if !yes && term::interactive() => {
                server::note(&messages::transfer(Some(code)));
            }
            other => break family(other, |code| messages::transfer(Some(code)))?,
        }
    };
    let TransferReply::Transferred {
        results,
        links_left,
    } = reply
    else {
        return Err(messages::protocol());
    };
    match results.first() {
        Some((_, Outcome::Moved { id })) => {
            say(&tr!(
                "move.done",
                locker = to.name.as_str(),
                from = from,
                id = hex(&id[..4])
            ));
            if links_left > 0 {
                server::note(&trn!("move.links_left", links_left));
            }
            Ok(())
        }
        Some((_, Outcome::Kept { code, .. })) => Err(tr!(
            "move.kept",
            locker = to.name.as_str(),
            from = from,
            reason = messages::transfer(*code)
        )),
        Some((_, Outcome::Refused(code))) => Err(messages::transfer(Some(*code))),
        None => Err(messages::protocol()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_member_without_a_name_is_shown_by_fingerprint() {
        let reader = |name: Option<&str>| Reader {
            member: [1; 16],
            fingerprint: "abcdefghij".into(),
            name: name.map(Into::into),
        };
        assert_eq!(
            names(&[reader(Some("Léa")), reader(None)]),
            "Léa, abcde fghij"
        );
    }
}
