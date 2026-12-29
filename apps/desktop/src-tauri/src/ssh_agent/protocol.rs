//! The part of the SSH agent protocol Hirzla answers (OpenSSH `PROTOCOL.agent`): the list of keys,
//! a signature, and the binding of the connection to a session. Decoding is strict, sizes are
//! bounded, and nothing here decides anything.

use std::io::{self, Read};

use ssh_encoding::{Decode, Encode, Reader};

/// Largest message, in bytes. The largest useful one is a signature request (32 KiB of data).
pub const MAX_MESSAGE: usize = 64 * 1024;

const FAILURE: u8 = 5;
const SUCCESS: u8 = 6;
const REQUEST_IDENTITIES: u8 = 11;
const IDENTITIES_ANSWER: u8 = 12;
const SIGN_REQUEST: u8 = 13;
const SIGN_RESPONSE: u8 = 14;
const EXTENSION: u8 = 27;
const SESSION_BIND: &[u8] = b"session-bind@openssh.com";
/// What every key is called: its title in the vault is nobody else's business.
const COMMENT: &[u8] = b"Hirzla";

/// What a client asks.
#[derive(Debug, PartialEq, Eq)]
pub enum AgentMessage {
    /// The keys.
    Identities,
    /// A signature.
    Sign {
        /// Public key to sign with (SSH wire format).
        key: Vec<u8>,
        /// Data to sign.
        data: Vec<u8>,
    },
    /// This connection serves one session, with one host.
    Bind(SessionBinding),
    /// Something Hirzla does not do: adding, removing or locking keys, smartcards, other
    /// extensions.
    Other,
}

/// The argument of `session-bind@openssh.com`.
#[derive(Debug, PartialEq, Eq)]
pub struct SessionBinding {
    /// Host key (SSH wire format).
    pub host_key: Vec<u8>,
    /// Session identifier.
    pub session: Vec<u8>,
    /// Signature of the session identifier by the host key.
    pub signature: Vec<u8>,
    /// Whether the agent is forwarded to that host.
    pub forwarded: bool,
}

/// Reads one message; `None` when the client is gone.
///
/// # Errors
/// A read error, or a message empty or too long.
pub fn read_message(from: &mut impl Read) -> io::Result<Option<Vec<u8>>> {
    let mut length = [0u8; 4];
    if let Err(e) = from.read_exact(&mut length) {
        return match e.kind() {
            io::ErrorKind::UnexpectedEof => Ok(None),
            _ => Err(e),
        };
    }
    let length = usize::try_from(u32::from_be_bytes(length)).unwrap_or(usize::MAX);
    if length == 0 || length > MAX_MESSAGE {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut message = vec![0; length];
    from.read_exact(&mut message)?;
    Ok(Some(message))
}

/// Reads what `message` asks; `None` if it is malformed.
#[must_use]
pub fn parse(message: &[u8]) -> Option<AgentMessage> {
    let mut r = message;
    let string = |r: &mut &[u8]| Vec::<u8>::decode(r).ok();
    let asked = match u8::decode(&mut r).ok()? {
        REQUEST_IDENTITIES => AgentMessage::Identities,
        SIGN_REQUEST => {
            let key = string(&mut r)?;
            let data = string(&mut r)?;
            // The flags choose the hash of an RSA signature; there is none here.
            u32::decode(&mut r).ok()?;
            AgentMessage::Sign { key, data }
        }
        EXTENSION => {
            if string(&mut r)? != SESSION_BIND {
                return Some(AgentMessage::Other);
            }
            AgentMessage::Bind(SessionBinding {
                host_key: string(&mut r)?,
                session: string(&mut r)?,
                signature: string(&mut r)?,
                forwarded: match u8::decode(&mut r).ok()? {
                    0 => false,
                    1 => true,
                    _ => return None,
                },
            })
        }
        _ => return Some(AgentMessage::Other),
    };
    r.is_finished().then_some(asked)
}

/// A reply with its length: `kind`, then `body`.
fn reply(kind: u8, body: &[u8]) -> Vec<u8> {
    let mut message = Vec::with_capacity(body.len() + 1);
    message.push(kind);
    message.extend_from_slice(body);
    framed(&message)
}

fn framed(message: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(message.len() + 4);
    // Writing to memory does not fail, and no reply comes near 4 GiB.
    let _ = message.encode(&mut out);
    out
}

/// « No », without a reason.
#[must_use]
pub fn failure() -> Vec<u8> {
    reply(FAILURE, &[])
}

/// « Done ».
#[must_use]
pub fn success() -> Vec<u8> {
    reply(SUCCESS, &[])
}

/// The list of keys: one, or none.
#[must_use]
pub fn identities(key: Option<&[u8]>) -> Vec<u8> {
    let mut body = Vec::new();
    let _ = u32::from(key.is_some()).encode(&mut body);
    if let Some(key) = key {
        let _ = key.encode(&mut body);
        let _ = COMMENT.encode(&mut body);
    }
    reply(IDENTITIES_ANSWER, &body)
}

/// A signature (SSH wire format).
#[must_use]
pub fn signature(signature: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    let _ = signature.encode(&mut body);
    reply(SIGN_RESPONSE, &body)
}

/// What a client sends, for the tests.
#[cfg(test)]
pub(super) mod client {
    use super::{framed, Encode, SessionBinding, EXTENSION, SESSION_BIND, SIGN_REQUEST};

    pub fn bind(b: &SessionBinding) -> Vec<u8> {
        let mut m = vec![EXTENSION];
        for s in [SESSION_BIND, &b.host_key, &b.session, &b.signature] {
            let _ = s.encode(&mut m);
        }
        m.push(u8::from(b.forwarded));
        framed(&m)
    }

    pub fn sign(key: &[u8], data: &[u8]) -> Vec<u8> {
        let mut m = vec![SIGN_REQUEST];
        let _ = key.encode(&mut m);
        let _ = data.encode(&mut m);
        m.extend([0; 4]);
        framed(&m)
    }

    pub fn list() -> Vec<u8> {
        framed(&[super::REQUEST_IDENTITIES])
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::indexing_slicing)]
    use super::*;

    fn binding() -> SessionBinding {
        SessionBinding {
            host_key: vec![1, 2],
            session: vec![3; 32],
            signature: vec![4],
            forwarded: false,
        }
    }

    fn read(mut bytes: &[u8]) -> Option<AgentMessage> {
        parse(&read_message(&mut bytes).unwrap().unwrap())
    }

    #[test]
    fn the_three_requests_are_read() {
        assert_eq!(read(&client::list()), Some(AgentMessage::Identities));
        assert_eq!(
            read(&client::bind(&binding())),
            Some(AgentMessage::Bind(binding()))
        );
        assert_eq!(
            read(&client::sign(b"cle", b"donnees")),
            Some(AgentMessage::Sign {
                key: b"cle".to_vec(),
                data: b"donnees".to_vec()
            })
        );
    }

    #[test]
    fn everything_else_is_something_hirzla_does_not_do() {
        // Add, remove, remove all, smartcards, lock, unlock, constrained add, SSH 1.
        for kind in [1, 9, 17, 18, 19, 20, 21, 22, 23, 25, 26, 255] {
            assert_eq!(parse(&[kind, 0, 0]), Some(AgentMessage::Other), "{kind}");
        }
        let mut query = vec![EXTENSION];
        b"query".as_slice().encode(&mut query).unwrap();
        assert_eq!(parse(&query), Some(AgentMessage::Other));
    }

    #[test]
    fn a_malformed_message_is_refused() {
        for whole in [client::bind(&binding()), client::sign(b"cle", b"donnees")] {
            let whole = &whole[4..];
            for cut in 1..whole.len() {
                assert!(
                    !matches!(
                        parse(&whole[..cut]),
                        Some(AgentMessage::Bind(_) | AgentMessage::Sign { .. })
                    ),
                    "{cut}"
                );
            }
            let mut longer = whole.to_vec();
            longer.push(0);
            assert_eq!(parse(&longer), None);
        }
        let mut odd = client::bind(&binding())[4..].to_vec();
        *odd.last_mut().unwrap() = 2;
        assert_eq!(parse(&odd), None);
        assert_eq!(parse(&[]), None);
        assert_eq!(parse(&[REQUEST_IDENTITIES, 0]), None);
    }

    #[test]
    fn sizes_are_bounded() {
        let mut huge = u32::MAX.to_be_bytes().to_vec();
        huge.extend([0; 64]);
        assert!(read_message(&mut huge.as_slice()).is_err());
        assert!(read_message(&mut [0u8; 4].as_slice()).is_err());
        assert!(read_message(&mut [0u8; 2].as_slice()).unwrap().is_none());
        assert!(read_message(&mut [0u8, 0, 0, 9, 1].as_slice()).is_err());
    }

    #[test]
    fn replies_have_the_layout_of_the_protocol() {
        assert_eq!(failure(), [0, 0, 0, 1, 5]);
        assert_eq!(success(), [0, 0, 0, 1, 6]);
        assert_eq!(identities(None), [0, 0, 0, 5, 12, 0, 0, 0, 0]);
        assert_eq!(
            identities(Some(b"k")),
            [
                &[0, 0, 0, 20, 12, 0, 0, 0, 1, 0, 0, 0, 1, b'k', 0, 0, 0, 6][..],
                b"Hirzla"
            ]
            .concat()
        );
        assert_eq!(signature(b"s"), [0, 0, 0, 6, 14, 0, 0, 0, 1, b's']);
    }
}
