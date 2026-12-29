//! SSH key operations of the local API (`docs/api-locale.md` § 33): version 26, operation codes
//! 230 to 239. Same frames, same CBOR profile and same strict decoding as the rest of the API
//! (`crate::proto`). The general error codes of § 7 are the only ones used.
//!
//! No private key nor passphrase crosses the channel, in either direction.

use hirzla_crypto::ssh::{SshKeyType, MAX_AUTH_REQUEST};
use hirzla_vault::cbor::{self, array_max, bytes_max, fixed, text_max, uint_in, Fields, Value};
use hirzla_vault::model::Id16;
use zeroize::Zeroizing;

use crate::proto::wire::{self, m, z};
use crate::proto::{peek_op, ErrorCode};

/// Version of the protocol that carries the SSH key operations.
pub const SSH_VERSION: u64 = 26;
/// Operation codes reserved for SSH keys.
pub const SSH_OPS: std::ops::RangeInclusive<u64> = 230..=239;
/// Largest host key on the wire, in bytes.
pub const MAX_HOST_KEY: usize = 16 * 1024;
/// Largest public key or signature of a reply, in bytes.
const MAX_BLOB: usize = 1024;
/// Longest title on the wire; the vault applies its own, smaller, limit.
const MAX_TITLE: usize = 4096;
/// Most identities a client reads.
const MAX_IDENTITIES: usize = 100_000;

crate::proto::wire::wire_enum! {
    /// SSH key operation codes.
    pub enum SshOp {
        /// The SSH keys of the vault, without their private half.
        SshIdentities = 230 => "ssh_identities",
        /// Sign one user authentication request.
        SshSign = 231 => "ssh_sign",
    }
}

/// An SSH key request.
#[derive(Clone, PartialEq, Eq)]
pub enum SshRequest {
    /// The SSH keys of the vault.
    Identities,
    /// Sign one user authentication request.
    Sign {
        /// Locker.
        locker: Id16,
        /// Secret.
        id: Id16,
        /// Session identifier the agent was bound to.
        session: Vec<u8>,
        /// Host key the agent was bound to (SSH wire format).
        host_key: Vec<u8>,
        /// The data to sign: a user authentication request.
        request: Vec<u8>,
    },
}

impl std::fmt::Debug for SshRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The operation only: the request names a user and a machine.
        write!(f, "SshRequest::{}", self.op().name())
    }
}

/// Whether a key can sign (§ 33.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentityState {
    /// It can: its type and its public key (SSH wire format).
    Usable(SshKeyType, Vec<u8>),
    /// A passphrase protects the file and none is stored.
    PassphraseMissing(SshKeyType, Vec<u8>),
    /// A type Hirzla does not sign with.
    TypeRefused,
    /// The file cannot be read.
    Unreadable,
}

/// An SSH key of the vault.
#[derive(Clone, PartialEq, Eq)]
pub struct SshIdentity {
    /// Its locker.
    pub locker: Id16,
    /// Its identifier.
    pub id: Id16,
    /// Its title.
    pub title: Zeroizing<String>,
    /// Whether it can sign.
    pub state: IdentityState,
}

/// A successful reply to an SSH key request.
#[derive(Clone, PartialEq, Eq)]
pub enum SshReply {
    /// The SSH keys, in the order of their titles.
    Identities(Vec<SshIdentity>),
    /// A signature, in the SSH wire format.
    Signature(Vec<u8>),
}

impl std::fmt::Debug for SshReply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never a title nor a key.
        f.write_str(match self {
            SshReply::Identities(_) => "SshReply::Identities",
            SshReply::Signature(_) => "SshReply::Signature",
        })
    }
}

/// Whether `frame` is an SSH key request: its operation code (key 3) is in [`SSH_OPS`].
#[must_use]
pub fn is_ssh_request(frame: &[u8]) -> bool {
    peek_op(frame).is_some_and(|op| SSH_OPS.contains(&op))
}

fn type_number(t: SshKeyType) -> u64 {
    match t {
        SshKeyType::Ed25519 => 1,
        SshKeyType::EcdsaP256 => 2,
        SshKeyType::EcdsaP384 => 3,
    }
}

fn type_from(v: &Value) -> Result<SshKeyType, cbor::CborError> {
    Ok(match uint_in(v, 1..=3)? {
        1 => SshKeyType::Ed25519,
        2 => SshKeyType::EcdsaP256,
        _ => SshKeyType::EcdsaP384,
    })
}

/// A byte string of 1 to `max` bytes.
fn blob_from(v: &Value, max: usize) -> Result<Vec<u8>, cbor::CborError> {
    let b = bytes_max(v, max)?;
    if b.is_empty() {
        return Err(cbor::CborError::Malformed);
    }
    Ok(b.to_vec())
}

impl SshRequest {
    /// Its operation.
    #[must_use]
    pub fn op(&self) -> SshOp {
        match self {
            SshRequest::Identities => SshOp::SshIdentities,
            SshRequest::Sign { .. } => SshOp::SshSign,
        }
    }

    fn args(&self) -> Option<Value> {
        match self {
            SshRequest::Identities => None,
            SshRequest::Sign {
                locker,
                id,
                session,
                host_key,
                request,
            } => Some(Value::map(vec![
                (1, Value::bytes(locker)),
                (2, Value::bytes(id)),
                (3, Value::bytes(session)),
                (4, Value::bytes(host_key)),
                (5, Value::bytes(request)),
            ])),
        }
    }

    /// Encodes the request with identifier `id` (client side, tests).
    ///
    /// # Errors
    /// [`ErrorCode::Internal`].
    pub fn encode(&self, id: u64) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
        wire::encode_request(SSH_VERSION, id, self.op() as u64, self.args())
    }

    /// Strict decoding of an SSH key request. Returns the identifier (0 if unreadable) with
    /// the code to answer on failure.
    ///
    /// # Errors
    /// `(id, code)`.
    pub fn decode(frame: &[u8]) -> Result<(u64, SshRequest), (u64, ErrorCode)> {
        wire::decode_request(frame, SSH_VERSION, SshOp::from_u64, |op, args| match op {
            SshOp::SshIdentities if args.is_none() => Ok(SshRequest::Identities),
            SshOp::SshIdentities => Err(ErrorCode::Malformed),
            SshOp::SshSign => {
                let f = m(Fields::new(
                    args.ok_or(ErrorCode::Malformed)?,
                    &[1, 2, 3, 4, 5],
                ))?;
                Ok(SshRequest::Sign {
                    locker: m(f.req(1).and_then(fixed::<16>))?,
                    id: m(f.req(2).and_then(fixed::<16>))?,
                    session: m(f.req(3).and_then(|v| blob_from(v, MAX_BLOB)))?,
                    host_key: m(f.req(4).and_then(|v| blob_from(v, MAX_HOST_KEY)))?,
                    request: m(f.req(5).and_then(|v| blob_from(v, MAX_AUTH_REQUEST)))?,
                })
            }
        })
    }
}

fn identity_value(i: &SshIdentity) -> Value {
    let mut e = vec![
        (1, Value::bytes(&i.locker)),
        (2, Value::bytes(&i.id)),
        (3, Value::text(&i.title)),
    ];
    let (state, key) = match &i.state {
        IdentityState::Usable(t, blob) => (0, Some((t, blob))),
        IdentityState::PassphraseMissing(t, blob) => (1, Some((t, blob))),
        IdentityState::TypeRefused => (2, None),
        IdentityState::Unreadable => (3, None),
    };
    e.push((4, Value::Uint(state)));
    if let Some((t, blob)) = key {
        e.push((5, Value::Uint(type_number(*t))));
        e.push((6, Value::bytes(blob)));
    }
    Value::map(e)
}

fn identity_from(v: &Value) -> Result<SshIdentity, cbor::CborError> {
    let f = Fields::new(v, &[1, 2, 3, 4, 5, 6])?;
    let key_type = f.opt(5).map(type_from).transpose()?;
    let blob = f.opt(6).map(|b| blob_from(b, MAX_BLOB)).transpose()?;
    let state = match (f.req(4).and_then(|s| uint_in(s, 0..=3))?, key_type, blob) {
        (0, Some(t), Some(b)) => IdentityState::Usable(t, b),
        (1, Some(t), Some(b)) => IdentityState::PassphraseMissing(t, b),
        (2, None, None) => IdentityState::TypeRefused,
        (3, None, None) => IdentityState::Unreadable,
        _ => return Err(cbor::CborError::Malformed),
    };
    Ok(SshIdentity {
        locker: f.req(1).and_then(fixed::<16>)?,
        id: f.req(2).and_then(fixed::<16>)?,
        title: f.req(3).and_then(|t| text_max(t, MAX_TITLE)).map(z)?,
        state,
    })
}

impl SshReply {
    fn body(&self) -> Value {
        Value::map(vec![(
            1,
            match self {
                SshReply::Identities(l) => Value::Array(l.iter().map(identity_value).collect()),
                SshReply::Signature(s) => Value::bytes(s),
            },
        )])
    }

    /// Encodes a reply (success or refusal) to request `id`.
    ///
    /// # Errors
    /// [`ErrorCode::Internal`].
    pub fn encode(
        id: u64,
        result: &Result<SshReply, ErrorCode>,
    ) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
        wire::encode_general_reply(
            SSH_VERSION,
            id,
            result.as_ref().map(|r| Some(r.body())).map_err(|c| *c),
        )
    }

    /// Decodes the reply to an SSH key request of operation `op` (client side, tests).
    ///
    /// # Errors
    /// [`ErrorCode::Malformed`].
    pub fn decode(
        op: SshOp,
        frame: &[u8],
    ) -> Result<(u64, Result<SshReply, ErrorCode>), ErrorCode> {
        wire::decode_reply(frame, |r| {
            let bad = |_| ErrorCode::Malformed;
            let version = r.version;
            let id = r.id;
            let status = r.status;
            // A core that does not know version 26 answers with another version.
            if status != 0 {
                let code = ErrorCode::from_u64(status).ok_or(ErrorCode::Malformed)?;
                return Ok((id, Err(code)));
            }
            if version != SSH_VERSION {
                return Err(ErrorCode::Malformed);
            }
            let b = Fields::new(r.body()?, &[1]).map_err(bad)?;
            let v = b.req(1).map_err(bad)?;
            let reply = match op {
                SshOp::SshIdentities => SshReply::Identities(
                    array_max(v, MAX_IDENTITIES)
                        .and_then(|a| a.iter().map(identity_from).collect())
                        .map_err(bad)?,
                ),
                SshOp::SshSign => SshReply::Signature(blob_from(v, MAX_BLOB).map_err(bad)?),
            };
            Ok((id, Ok(reply)))
        })
    }
}
