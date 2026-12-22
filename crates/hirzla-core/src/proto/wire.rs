//! The envelope shared by every family of the local API (`docs/api-locale.md` § 4): a request
//! is `{1: version, 2: id, 3: operation, 4?: arguments}`, a reply
//! `{1: version, 2: id, 3: status, 4?: body or details}`, nothing else. Each family keeps its
//! own arguments, bodies and refusal codes; the envelope is written and read here, with the
//! same strict list of keys everywhere.

use hirzla_vault::cbor::{self, array_max, text_max, uint, Fields, Value};
use zeroize::Zeroizing;

use super::{ErrorCode, MAX_ITEMS};

/// A fieldless enumeration carried on the wire by its number (operation or error codes): the
/// enumeration, `ALL` in declaration order, `from_u64` and the stable `name` written in logs.
macro_rules! wire_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $( $(#[$vmeta:meta])* $variant:ident = $num:literal => $text:literal, )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        $vis enum $name {
            $( $(#[$vmeta])* $variant = $num, )+
        }

        impl $name {
            /// Every value, in declaration order.
            pub const ALL: [$name; [$(stringify!($variant)),+].len()] = [$($name::$variant),+];

            /// The value from its number.
            #[must_use]
            pub fn from_u64(n: u64) -> Option<$name> {
                $name::ALL.into_iter().find(|v| *v as u64 == n)
            }

            /// Stable short name, for logs.
            #[must_use]
            pub fn name(self) -> &'static str {
                match self {
                    $( $name::$variant => $text, )+
                }
            }
        }
    };
}
pub(crate) use wire_enum;

/// Maps a CBOR decoding failure to `Malformed`.
pub(crate) fn m<T>(r: Result<T, cbor::CborError>) -> Result<T, ErrorCode> {
    r.map_err(|_| ErrorCode::Malformed)
}

/// A text into erased memory.
pub(crate) fn z(s: &str) -> Zeroizing<String> {
    Zeroizing::new(s.to_owned())
}

/// Encodes a request envelope.
///
/// # Errors
/// [`ErrorCode::Internal`].
pub(crate) fn encode_request(
    version: u64,
    id: u64,
    op: u64,
    args: Option<Value>,
) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
    let mut e = vec![
        (1, Value::Uint(version)),
        (2, Value::Uint(id)),
        (3, Value::Uint(op)),
    ];
    if let Some(a) = args {
        e.push((4, a));
    }
    cbor::encode(&Value::map(e)).map_err(|_| ErrorCode::Internal)
}

/// Strict decoding of the request envelope of a family that speaks one version. Returns the
/// identifier (0 when unreadable) with the code to answer on failure: `Malformed`,
/// `UnsupportedVersion`, `UnknownOperation`, or what `args` refuses. `args` receives the
/// operation and key 4, absent or not.
///
/// # Errors
/// `(id, code)`.
pub(crate) fn decode_request<O, C: From<ErrorCode>, R>(
    frame: &[u8],
    version: u64,
    op_from: fn(u64) -> Option<O>,
    args: impl FnOnce(O, Option<&Value>) -> Result<R, C>,
) -> Result<(u64, R), (u64, C)> {
    decode_request_versioned(
        frame,
        |v| v == version,
        |op, _| op_from(op),
        |op, _, a| args(op, a),
    )
    .map(|(id, _, r)| (id, r))
    .map_err(|(id, _, c)| (id, c))
}

/// Strict decoding of the request envelope of a family that speaks several versions:
/// `accepts` says which, `op_from` reads the operation in the version of the request, `args`
/// receives the operation, that version and key 4. On failure, the version is `None` when the
/// refusal comes before the request's version is known or accepted: the family answers in its
/// own default version then.
///
/// # Errors
/// `(id, version, code)`.
#[allow(clippy::type_complexity)]
pub(crate) fn decode_request_versioned<O, C: From<ErrorCode>, R>(
    frame: &[u8],
    accepts: impl Fn(u64) -> bool,
    op_from: impl FnOnce(u64, u64) -> Option<O>,
    args: impl FnOnce(O, u64, Option<&Value>) -> Result<R, C>,
) -> Result<(u64, u64, R), (u64, Option<u64>, C)> {
    let malformed = || C::from(ErrorCode::Malformed);
    let v = cbor::decode(frame).map_err(|_| (0, None, malformed()))?;
    let f = Fields::new(&v, &[1, 2, 3, 4]).map_err(|_| (0, None, malformed()))?;
    let id = f
        .req(2)
        .and_then(uint)
        .map_err(|_| (0, None, malformed()))?;
    let version = f
        .req(1)
        .and_then(uint)
        .map_err(|_| (id, None, malformed()))?;
    if !accepts(version) {
        return Err((id, None, C::from(ErrorCode::UnsupportedVersion)));
    }
    let at = Some(version);
    let op = f.req(3).and_then(uint).map_err(|_| (id, at, malformed()))?;
    let op = op_from(op, version).ok_or_else(|| (id, at, C::from(ErrorCode::UnknownOperation)))?;
    args(op, version, f.opt(4))
        .map(|r| (id, version, r))
        .map_err(|c| (id, at, c))
}

/// The details of an `UnsupportedVersion` refusal: the versions spoken (key 2).
pub(crate) fn supported_versions(version: u64) -> Value {
    Value::map(vec![(2, Value::Array(vec![Value::Uint(version)]))])
}

/// Encodes a reply envelope: status 0 with the body of a success, or the status of a refusal
/// with its details.
///
/// # Errors
/// [`ErrorCode::Internal`].
pub(crate) fn encode_reply(
    version: u64,
    id: u64,
    status: u64,
    body: Option<Value>,
) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
    let mut e = vec![
        (1, Value::Uint(version)),
        (2, Value::Uint(id)),
        (3, Value::Uint(status)),
    ];
    if let Some(b) = body {
        e.push((4, b));
    }
    cbor::encode(&Value::map(e)).map_err(|_| ErrorCode::Internal)
}

/// A reply envelope as read, before its family looks at the status and the body.
pub(crate) struct ReplyEnvelope<'a> {
    /// Key 1: the version the core answered in.
    pub version: u64,
    /// Key 2: the identifier of the request.
    pub id: u64,
    /// Key 3: 0 on success, otherwise the refusal code.
    pub status: u64,
    /// Key 4: the body of a success or the details of a refusal.
    pub body: Option<&'a Value>,
}

impl ReplyEnvelope<'_> {
    /// The body, required.
    ///
    /// # Errors
    /// [`ErrorCode::Malformed`] when it is absent.
    pub fn body(&self) -> Result<&Value, ErrorCode> {
        self.body.ok_or(ErrorCode::Malformed)
    }

    /// No body: what a reply without content carries.
    ///
    /// # Errors
    /// [`ErrorCode::Malformed`] when there is one.
    pub fn empty(&self) -> Result<(), ErrorCode> {
        match self.body {
            Some(_) => Err(ErrorCode::Malformed),
            None => Ok(()),
        }
    }
}

/// Reads a reply envelope (keys 1 to 4 only, 1 to 3 required) and hands it to `read`.
///
/// # Errors
/// [`ErrorCode::Malformed`], or what `read` returns.
pub(crate) fn decode_reply<T>(
    frame: &[u8],
    read: impl FnOnce(ReplyEnvelope<'_>) -> Result<T, ErrorCode>,
) -> Result<T, ErrorCode> {
    let bad = |_| ErrorCode::Malformed;
    let v = cbor::decode(frame).map_err(bad)?;
    let f = Fields::new(&v, &[1, 2, 3, 4]).map_err(bad)?;
    read(ReplyEnvelope {
        version: f.req(1).and_then(uint).map_err(bad)?,
        id: f.req(2).and_then(uint).map_err(bad)?,
        status: f.req(3).and_then(uint).map_err(bad)?,
        body: f.opt(4),
    })
}

/// Encodes the reply of a family whose refusals are the general codes of § 7 only.
///
/// # Errors
/// [`ErrorCode::Internal`].
pub(crate) fn encode_general_reply(
    version: u64,
    id: u64,
    result: Result<Option<Value>, ErrorCode>,
) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
    match result {
        Ok(body) => encode_reply(version, id, 0, body),
        Err(c) => encode_reply(
            version,
            id,
            c as u64,
            (c == ErrorCode::UnsupportedVersion).then(|| supported_versions(version)),
        ),
    }
}

/// Tags on the wire: at most [`MAX_ITEMS`] texts of at most 4096 bytes each (the vault applies
/// its own, smaller, limit).
pub(crate) fn tags_from(v: &Value) -> Result<Vec<Zeroizing<String>>, cbor::CborError> {
    array_max(v, MAX_ITEMS)?
        .iter()
        .map(|t| text_max(t, 4096).map(z))
        .collect()
}

#[cfg(test)]
mod tests;
