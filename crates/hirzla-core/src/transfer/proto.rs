//! Transfer operations of the local API (`docs/api-locale.md` § 30): version 23, operation
//! codes 210 to 219. Same frames, same CBOR profile and same strict decoding as the rest of
//! the API (`crate::proto`). The refusals are those of the server mode (§ 15) and of § 7.

use hirzla_vault::cbor::{self, array_max, boolean, fixed, text_max, uint, Fields, Value};
use hirzla_vault::model::Id16;
use zeroize::Zeroizing;

use crate::folders::proto::{folder_from, folder_value, WireFolder, MAX_ITEMS};
use crate::proto::wire::{self, m};
use crate::proto::ErrorCode;
use crate::server_mode::proto::{code_details, code_from, ServerCode};

/// Version of the protocol that carries the transfer operations.
pub const TRANSFER_VERSION: u64 = 23;
/// Operation codes reserved for transfers.
pub const TRANSFER_OPS: std::ops::RangeInclusive<u64> = 210..=219;
/// Most secrets in one request.
pub const MAX_SECRETS: usize = 100;
/// Longest locker name, member name or fingerprint on the wire.
const MAX_TEXT: usize = 4096;
/// Most lockers, or members of one locker, in a reply.
const MAX_LIST: usize = 1 << 16;

crate::proto::wire::wire_enum! {
    /// Transfer operation codes.
    pub enum TransferOp {
        /// Move secrets to another locker.
        SecretTransfer = 210 => "secret_transfer",
        /// What a move would do, for each locker: read only, without network.
        TransferPreview = 211 => "transfer_preview",
    }
}

/// A transfer request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferRequest {
    /// `SecretTransfer`.
    Transfer {
        /// Locker the secrets are in.
        from: Id16,
        /// Secrets, 1 to [`MAX_SECRETS`], each once.
        secrets: Vec<Id16>,
        /// Locker they go to.
        to: Id16,
        /// Folder of the target locker; `None`: its root.
        folder: Option<Id16>,
        /// Members the user was told will gain access, as the preview gave them. Anyone else
        /// who would gain access refuses the whole request.
        approved: Vec<ApprovedReader>,
    },
    /// `TransferPreview`.
    Preview {
        /// Locker the secrets are in.
        from: Id16,
        /// Secrets, 1 to [`MAX_SECRETS`], each once.
        secrets: Vec<Id16>,
    },
}

/// What became of one secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Moved: the original is in the trash.
    Moved {
        /// Identifier in the target locker.
        id: Id16,
    },
    /// Copied, but the original is still active.
    Kept {
        /// Identifier of the copy.
        id: Id16,
        /// Why; `None`: the original changed meanwhile.
        code: Option<ServerCode>,
    },
    /// Nothing was written for this secret.
    Refused(ServerCode),
}

/// A member who gains or lacks access, as the user is told before accepting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reader {
    /// Member.
    pub member: Id16,
    /// Fingerprint of the member key.
    pub fingerprint: String,
    /// Verified display name, if any.
    pub name: Option<String>,
}

/// A member the user accepted as a new reader of the secrets: the member and the key shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovedReader {
    /// Member.
    pub member: Id16,
    /// Fingerprint of the member key.
    pub fingerprint: String,
}

impl From<&Reader> for ApprovedReader {
    fn from(r: &Reader) -> Self {
        ApprovedReader {
            member: r.member,
            fingerprint: r.fingerprint.clone(),
        }
    }
}

impl ApprovedReader {
    /// Whether this approval covers `reader`: same member, with the same key.
    #[must_use]
    pub fn covers(&self, reader: &Reader) -> bool {
        self.member == reader.member && self.fingerprint == reader.fingerprint
    }
}

/// A locker the secrets could go to.
#[derive(Clone, PartialEq, Eq)]
pub struct Target {
    /// Locker.
    pub locker: Id16,
    /// Name.
    pub name: Zeroizing<String>,
    /// The personal locker.
    pub personal: bool,
    /// A shared locker.
    pub shared: bool,
    /// Active folders, by name without case, then identifier.
    pub folders: Vec<WireFolder>,
    /// Why nothing may go there, if so.
    pub refusal: Option<ServerCode>,
    /// Members who would gain access to the secrets.
    pub gains: Vec<Reader>,
    /// Members of the source locker who are not in this one.
    pub loses: Vec<Reader>,
    /// Secrets this locker does not take because of an attachment.
    pub stays: Vec<Id16>,
}

/// The reply to a transfer request.
#[derive(Clone, PartialEq, Eq)]
pub enum TransferReply {
    /// What became of each secret, in the order of the request.
    Transferred {
        /// `(secret, outcome)`.
        results: Vec<(Id16, Outcome)>,
        /// Connections that still point to the original of a moved secret.
        links_left: u64,
    },
    /// What a move would do.
    Preview {
        /// Every other readable locker.
        targets: Vec<Target>,
        /// Secrets that can go nowhere, and why.
        blocked: Vec<(Id16, ServerCode)>,
    },
}

impl std::fmt::Debug for TransferReply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The kind only: locker and folder names are not for logs.
        f.write_str(match self {
            TransferReply::Transferred { .. } => "TransferReply::Transferred",
            TransferReply::Preview { .. } => "TransferReply::Preview",
        })
    }
}

fn ids_value(ids: &[Id16]) -> Value {
    Value::Array(ids.iter().map(|i| Value::bytes(i)).collect())
}

fn ids_from(v: &Value) -> Result<Vec<Id16>, cbor::CborError> {
    array_max(v, MAX_SECRETS)?
        .iter()
        .map(fixed::<16>)
        .collect::<Result<_, _>>()
}

impl TransferRequest {
    /// The operation code.
    #[must_use]
    pub fn op(&self) -> TransferOp {
        match self {
            TransferRequest::Transfer { .. } => TransferOp::SecretTransfer,
            TransferRequest::Preview { .. } => TransferOp::TransferPreview,
        }
    }

    fn args(&self) -> Value {
        match self {
            TransferRequest::Transfer {
                from,
                secrets,
                to,
                folder,
                approved,
            } => {
                let mut e = vec![
                    (1, Value::bytes(from)),
                    (2, ids_value(secrets)),
                    (3, Value::bytes(to)),
                ];
                if let Some(f) = folder {
                    e.push((4, Value::bytes(f)));
                }
                e.push((
                    5,
                    Value::Array(approved.iter().map(approved_value).collect()),
                ));
                Value::map(e)
            }
            TransferRequest::Preview { from, secrets } => {
                Value::map(vec![(1, Value::bytes(from)), (2, ids_value(secrets))])
            }
        }
    }

    /// Encodes the request with identifier `id`.
    ///
    /// # Errors
    /// [`ErrorCode::Internal`].
    pub fn encode(&self, id: u64) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
        wire::encode_request(TRANSFER_VERSION, id, self.op() as u64, Some(self.args()))
    }

    /// Decodes a request frame. The error carries the request identifier (0 if unknown).
    ///
    /// # Errors
    /// `(id, code)`.
    pub fn decode(frame: &[u8]) -> Result<(u64, TransferRequest), (u64, ServerCode)> {
        wire::decode_request(frame, TRANSFER_VERSION, TransferOp::from_u64, |op, args| {
            Self::decode_args(op, args.ok_or(ErrorCode::Malformed)?).map_err(ServerCode::from)
        })
    }

    fn decode_args(op: TransferOp, args: &Value) -> Result<TransferRequest, ErrorCode> {
        let secrets = |f: &Fields<'_>| {
            let ids = m(f.req(2).and_then(ids_from))?;
            let distinct: std::collections::BTreeSet<&Id16> = ids.iter().collect();
            if ids.is_empty() || distinct.len() != ids.len() {
                return Err(ErrorCode::Malformed);
            }
            Ok(ids)
        };
        Ok(match op {
            TransferOp::SecretTransfer => {
                let f = m(Fields::new(args, &[1, 2, 3, 4, 5]))?;
                TransferRequest::Transfer {
                    from: m(f.req(1).and_then(fixed::<16>))?,
                    secrets: secrets(&f)?,
                    to: m(f.req(3).and_then(fixed::<16>))?,
                    folder: m(f.opt(4).map(fixed::<16>).transpose())?,
                    approved: m(array_max(m(f.req(5))?, MAX_LIST))?
                        .iter()
                        .map(|r| m(approved_from(r)))
                        .collect::<Result<_, _>>()?,
                }
            }
            TransferOp::TransferPreview => {
                let f = m(Fields::new(args, &[1, 2]))?;
                TransferRequest::Preview {
                    from: m(f.req(1).and_then(fixed::<16>))?,
                    secrets: secrets(&f)?,
                }
            }
        })
    }
}

fn reason_value(c: ServerCode) -> Value {
    let mut e = vec![(1, Value::Uint(c.status()))];
    if let Some(d) = code_details(c, TRANSFER_VERSION) {
        e.push((2, d));
    }
    Value::map(e)
}

fn reason_from(v: &Value) -> Result<ServerCode, ErrorCode> {
    let f = m(Fields::new(v, &[1, 2]))?;
    code_from(m(f.req(1).and_then(uint))?, f.opt(2))
}

fn result_value((secret, outcome): &(Id16, Outcome)) -> Value {
    let (kind, id, code) = match outcome {
        Outcome::Moved { id } => (0, Some(id), None),
        Outcome::Kept { id, code } => (1, Some(id), *code),
        Outcome::Refused(code) => (2, None, Some(*code)),
    };
    let mut e = vec![(1, Value::bytes(secret)), (2, Value::Uint(kind))];
    if let Some(i) = id {
        e.push((3, Value::bytes(i)));
    }
    if let Some(c) = code {
        e.push((4, reason_value(c)));
    }
    Value::map(e)
}

fn result_from(v: &Value) -> Result<(Id16, Outcome), ErrorCode> {
    let f = m(Fields::new(v, &[1, 2, 3, 4]))?;
    let id = m(f.opt(3).map(fixed::<16>).transpose())?;
    let code = f.opt(4).map(reason_from).transpose()?;
    let outcome = match (m(f.req(2).and_then(uint))?, id, code) {
        (0, Some(id), None) => Outcome::Moved { id },
        (1, Some(id), code) => Outcome::Kept { id, code },
        (2, None, Some(code)) => Outcome::Refused(code),
        _ => return Err(ErrorCode::Malformed),
    };
    Ok((m(f.req(1).and_then(fixed::<16>))?, outcome))
}

fn approved_value(r: &ApprovedReader) -> Value {
    Value::map(vec![
        (1, Value::bytes(&r.member)),
        (2, Value::text(&r.fingerprint)),
    ])
}

fn approved_from(v: &Value) -> Result<ApprovedReader, cbor::CborError> {
    let f = Fields::new(v, &[1, 2])?;
    Ok(ApprovedReader {
        member: fixed::<16>(f.req(1)?)?,
        fingerprint: text_max(f.req(2)?, MAX_TEXT)?.to_owned(),
    })
}

fn reader_value(r: &Reader) -> Value {
    let mut e = vec![
        (1, Value::bytes(&r.member)),
        (2, Value::text(&r.fingerprint)),
    ];
    if let Some(n) = &r.name {
        e.push((3, Value::text(n)));
    }
    Value::map(e)
}

fn reader_from(v: &Value) -> Result<Reader, cbor::CborError> {
    let f = Fields::new(v, &[1, 2, 3])?;
    Ok(Reader {
        member: fixed::<16>(f.req(1)?)?,
        fingerprint: text_max(f.req(2)?, MAX_TEXT)?.to_owned(),
        name: f
            .opt(3)
            .map(|n| text_max(n, MAX_TEXT).map(str::to_owned))
            .transpose()?,
    })
}

fn target_value(t: &Target) -> Value {
    let readers = |l: &[Reader]| Value::Array(l.iter().map(reader_value).collect());
    let mut e = vec![
        (1, Value::bytes(&t.locker)),
        (2, Value::text(&t.name)),
        (3, Value::Bool(t.personal)),
        (4, Value::Bool(t.shared)),
        (
            5,
            Value::Array(t.folders.iter().map(folder_value).collect()),
        ),
    ];
    if let Some(c) = t.refusal {
        e.push((6, reason_value(c)));
    }
    e.push((7, readers(&t.gains)));
    e.push((8, readers(&t.loses)));
    e.push((9, ids_value(&t.stays)));
    Value::map(e)
}

fn target_from(v: &Value) -> Result<Target, ErrorCode> {
    let f = m(Fields::new(v, &[1, 2, 3, 4, 5, 6, 7, 8, 9]))?;
    let readers = |k: u64| -> Result<Vec<Reader>, ErrorCode> {
        m(array_max(m(f.req(k))?, MAX_LIST))?
            .iter()
            .map(|r| m(reader_from(r)))
            .collect()
    };
    Ok(Target {
        locker: m(f.req(1).and_then(fixed::<16>))?,
        name: Zeroizing::new(m(f.req(2).and_then(|n| text_max(n, MAX_TEXT)))?.to_owned()),
        personal: m(f.req(3).and_then(boolean))?,
        shared: m(f.req(4).and_then(boolean))?,
        folders: m(array_max(m(f.req(5))?, MAX_ITEMS))?
            .iter()
            .map(|x| m(folder_from(x)))
            .collect::<Result<_, _>>()?,
        refusal: f.opt(6).map(reason_from).transpose()?,
        gains: readers(7)?,
        loses: readers(8)?,
        stays: m(f.req(9).and_then(ids_from))?,
    })
}

fn blocked_from(v: &Value) -> Result<(Id16, ServerCode), ErrorCode> {
    let f = m(Fields::new(v, &[1, 2]))?;
    Ok((
        m(f.req(1).and_then(fixed::<16>))?,
        reason_from(m(f.req(2))?)?,
    ))
}

impl TransferReply {
    fn body(&self) -> Value {
        match self {
            TransferReply::Transferred {
                results,
                links_left,
            } => Value::map(vec![
                (1, Value::Array(results.iter().map(result_value).collect())),
                (2, Value::Uint(*links_left)),
            ]),
            TransferReply::Preview { targets, blocked } => Value::map(vec![
                (1, Value::Array(targets.iter().map(target_value).collect())),
                (
                    2,
                    Value::Array(
                        blocked
                            .iter()
                            .map(|(s, c)| {
                                Value::map(vec![(1, Value::bytes(s)), (2, reason_value(*c))])
                            })
                            .collect(),
                    ),
                ),
            ]),
        }
    }

    /// Encodes a reply to request `id`.
    ///
    /// # Errors
    /// [`ErrorCode::Internal`].
    pub fn encode(
        id: u64,
        result: &Result<TransferReply, ServerCode>,
    ) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
        match result {
            Ok(r) => wire::encode_reply(TRANSFER_VERSION, id, 0, Some(r.body())),
            Err(c) => wire::encode_reply(
                TRANSFER_VERSION,
                id,
                c.status(),
                code_details(*c, TRANSFER_VERSION),
            ),
        }
    }

    /// Decodes the reply to an operation `op`.
    ///
    /// # Errors
    /// [`ErrorCode::Malformed`] for a reply that does not follow the protocol.
    pub fn decode(
        op: TransferOp,
        frame: &[u8],
    ) -> Result<(u64, Result<TransferReply, ServerCode>), ErrorCode> {
        wire::decode_reply(frame, |r| {
            if r.status != 0 {
                // A core that does not speak version 23 answers in one of its own.
                return Ok((r.id, Err(code_from(r.status, r.body)?)));
            }
            if r.version != TRANSFER_VERSION {
                return Err(ErrorCode::Malformed);
            }
            let f = m(Fields::new(r.body()?, &[1, 2]))?;
            let reply = match op {
                TransferOp::SecretTransfer => TransferReply::Transferred {
                    results: m(array_max(m(f.req(1))?, MAX_SECRETS))?
                        .iter()
                        .map(result_from)
                        .collect::<Result<_, _>>()?,
                    links_left: m(f.req(2).and_then(uint))?,
                },
                TransferOp::TransferPreview => TransferReply::Preview {
                    targets: m(array_max(m(f.req(1))?, MAX_LIST))?
                        .iter()
                        .map(target_from)
                        .collect::<Result<_, _>>()?,
                    blocked: m(array_max(m(f.req(2))?, MAX_SECRETS))?
                        .iter()
                        .map(blocked_from)
                        .collect::<Result<_, _>>()?,
                },
            };
            Ok((r.id, Ok(reply)))
        })
    }
}
