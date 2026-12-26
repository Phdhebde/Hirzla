//! Moving secrets to another locker, as the applications show it (ADR 0103,
//! `docs/api-locale.md` § 30): identifiers in hexadecimal, and each refusal with its stable
//! code and its sentence.

use hirzla_core::messages;
use hirzla_core::registry::id_hex as hex;
use hirzla_core::server_mode::proto::ServerCode;
use hirzla_core::transfer::proto as wire;
use hirzla_vault::model::Id16;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

/// A folder of a locker the secrets could go to. No `Debug`: it holds the name.
#[derive(Clone, Serialize)]
pub struct Folder {
    id: String,
    name: Zeroizing<String>,
    /// `None`: at the root of the locker.
    parent: Option<String>,
}

/// A member who gains or lacks access to the secrets.
#[derive(Debug, Clone, Serialize)]
pub struct Reader {
    id: String,
    /// Fingerprint of the member key: what to show without a name.
    fingerprint: String,
    /// Verified display name, if any.
    name: Option<String>,
}

/// A [`Reader`] the user accepted, sent back with the move.
#[derive(Debug, Clone, Deserialize)]
pub struct Approved {
    /// Member, in hexadecimal.
    pub id: String,
    /// Fingerprint shown in the preview.
    pub fingerprint: String,
}

/// A locker the secrets could go to. No `Debug`: it holds names.
#[derive(Clone, Serialize)]
pub struct Target {
    locker: String,
    name: Zeroizing<String>,
    personal: bool,
    shared: bool,
    folders: Vec<Folder>,
    /// Why nothing may go there, if so.
    refusal: Option<&'static str>,
    /// The sentence of `refusal`.
    message: Option<String>,
    gains: Vec<Reader>,
    loses: Vec<Reader>,
    /// Secrets that stay because of an attachment.
    stays: Vec<String>,
}

/// A secret that can go nowhere.
#[derive(Debug, Clone, Serialize)]
pub struct Blocked {
    id: String,
    code: &'static str,
    message: String,
}

/// What a move would do. No `Debug`: it holds names.
#[derive(Clone, Serialize)]
pub struct Preview {
    targets: Vec<Target>,
    blocked: Vec<Blocked>,
}

/// What became of one secret.
#[derive(Debug, Clone, Serialize)]
pub struct Moved {
    id: String,
    /// `moved`, `kept` (copied, the original stayed) or `refused` (nothing written).
    outcome: &'static str,
    /// Identifier in the target locker, except when refused.
    new_id: Option<String>,
    /// Why the original is still there; `None` when moved, or when it changed meanwhile.
    code: Option<&'static str>,
    /// The sentence that says why, unless moved.
    message: Option<String>,
}

/// The result of a move.
#[derive(Debug, Clone, Serialize)]
pub struct Transferred {
    results: Vec<Moved>,
    /// Connections that still point to the original of a moved secret.
    links_left: u64,
}

fn readers(list: Vec<wire::Reader>) -> Vec<Reader> {
    list.into_iter()
        .map(|r| Reader {
            id: hex(&r.member),
            fingerprint: r.fingerprint,
            name: r.name,
        })
        .collect()
}

fn target(t: wire::Target) -> Target {
    Target {
        locker: hex(&t.locker),
        name: t.name,
        personal: t.personal,
        shared: t.shared,
        folders: t
            .folders
            .into_iter()
            .map(|f| Folder {
                id: hex(&f.id),
                name: f.name,
                parent: f.parent.map(|p| hex(&p)),
            })
            .collect(),
        refusal: t.refusal.map(ServerCode::name),
        message: t.refusal.map(|c| messages::transfer(Some(c))),
        gains: readers(t.gains),
        loses: readers(t.loses),
        stays: t.stays.iter().map(hex).collect(),
    }
}

fn moved((id, outcome): (Id16, wire::Outcome)) -> Moved {
    let (outcome, new_id, code, message) = match outcome {
        wire::Outcome::Moved { id } => ("moved", Some(id), None, None),
        wire::Outcome::Kept { id, code } => {
            ("kept", Some(id), code, Some(messages::transfer(code)))
        }
        wire::Outcome::Refused(c) => ("refused", None, Some(c), Some(messages::transfer(Some(c)))),
    };
    Moved {
        id: hex(&id),
        outcome,
        new_id: new_id.map(|i| hex(&i)),
        code: code.map(ServerCode::name),
        message,
    }
}

impl Preview {
    /// The preview in a reply; `None` if the reply is another one.
    #[must_use]
    pub fn of(reply: wire::TransferReply) -> Option<Preview> {
        let wire::TransferReply::Preview { targets, blocked } = reply else {
            return None;
        };
        Some(Preview {
            targets: targets.into_iter().map(target).collect(),
            blocked: blocked
                .into_iter()
                .map(|(id, c)| Blocked {
                    id: hex(&id),
                    code: c.name(),
                    message: messages::transfer(Some(c)),
                })
                .collect(),
        })
    }
}

impl Transferred {
    /// The result in a reply; `None` if the reply is another one.
    #[must_use]
    pub fn of(reply: wire::TransferReply) -> Option<Transferred> {
        let wire::TransferReply::Transferred {
            results,
            links_left,
        } = reply
        else {
            return None;
        };
        Some(Transferred {
            results: results.into_iter().map(moved).collect(),
            links_left,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use hirzla_core::folders::proto::WireFolder;
    use hirzla_core::proto::ErrorCode;

    #[test]
    fn a_preview_names_who_gains_and_says_why_a_locker_refuses() {
        let reply = wire::TransferReply::Preview {
            targets: vec![wire::Target {
                locker: [1; 16],
                name: Zeroizing::new("Équipe".into()),
                personal: false,
                shared: true,
                folders: vec![WireFolder {
                    id: [2; 16],
                    name: Zeroizing::new("Prod".into()),
                    parent: None,
                }],
                refusal: Some(ServerCode::Forbidden),
                gains: vec![wire::Reader {
                    member: [3; 16],
                    fingerprint: "abcd".into(),
                    name: Some("Léa".into()),
                }],
                loses: vec![],
                stays: vec![[4; 16]],
            }],
            blocked: vec![([5; 16], ServerCode::General(ErrorCode::NotFound))],
        };
        assert!(Transferred::of(reply.clone()).is_none());
        let json = serde_json::to_value(Preview::of(reply).unwrap()).unwrap();
        let t = &json["targets"][0];
        assert_eq!(t["locker"], "01".repeat(16));
        assert_eq!(t["folders"][0]["name"], "Prod");
        assert_eq!(t["refusal"], "forbidden");
        assert_eq!(
            t["message"],
            messages::transfer(Some(ServerCode::Forbidden))
        );
        assert_eq!(t["gains"][0]["name"], "Léa");
        assert_eq!(t["stays"][0], "04".repeat(16));
        assert_eq!(json["blocked"][0]["code"], "not_found");
    }

    #[test]
    fn a_result_tells_moved_kept_and_refused_apart() {
        let reply = wire::TransferReply::Transferred {
            results: vec![
                ([1; 16], wire::Outcome::Moved { id: [2; 16] }),
                (
                    [3; 16],
                    wire::Outcome::Kept {
                        id: [4; 16],
                        code: None,
                    },
                ),
                (
                    [5; 16],
                    wire::Outcome::Refused(ServerCode::General(ErrorCode::Unsupported)),
                ),
            ],
            links_left: 1,
        };
        assert!(Preview::of(reply.clone()).is_none());
        let json = serde_json::to_value(Transferred::of(reply).unwrap()).unwrap();
        let r = &json["results"];
        assert_eq!(r[0]["outcome"], "moved");
        assert_eq!(r[0]["new_id"], "02".repeat(16));
        assert!(r[0]["message"].is_null());
        assert_eq!(r[1]["outcome"], "kept");
        assert!(r[1]["code"].is_null());
        assert_eq!(r[1]["message"], messages::transfer(None));
        assert_eq!(r[2]["outcome"], "refused");
        assert!(r[2]["new_id"].is_null());
        assert_eq!(r[2]["code"], "unsupported");
        assert_eq!(json["links_left"], 1);
    }
}
