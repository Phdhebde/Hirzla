//! Frames of `docs/sync-protocol.md` § 11.2, shared by the network client (`net`, server
//! protocol) and the Self mode pairing (§ 13.2): a 4-byte big-endian length, then the
//! canonical `Message` = `{1: type, 2: req, 3: body}`, the body a map.
//!
//! Not behind the `net` feature: the pairing needs it without the network dependencies.

use hirzla_vault::cbor::{self, uint, CborError, Fields, Value};

/// Largest frame (§ 11.2).
pub const MAX_FRAME: usize = 16 * 1024 * 1024;
/// Length of the TLS exporter output (§ 11.3).
pub const EXPORTER_LEN: usize = 48;

/// `Message` = `{1: type, 2: req, 3: body}` (§ 11.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// Type.
    pub kind: u64,
    /// Request number; 0 for a spontaneous server message.
    pub req: u64,
    /// Body, a map.
    pub body: Value,
}

impl Message {
    /// A message.
    #[must_use]
    pub fn new(kind: u64, req: u64, body: Value) -> Self {
        Message { kind, req, body }
    }

    /// Canonical encoding of the frame, length prefix included.
    ///
    /// # Errors
    /// [`CborError::Malformed`] if the body is not a map or the frame is too large; the
    /// error of [`cbor::encode`] if the body does not encode.
    pub fn to_frame(&self) -> Result<Vec<u8>, CborError> {
        if !matches!(self.body, Value::Map(_)) {
            return Err(CborError::Malformed);
        }
        let enc = cbor::encode(&Value::map(vec![
            (1, Value::Uint(self.kind)),
            (2, Value::Uint(self.req)),
            (3, self.body.clone()),
        ]))?;
        if enc.len() > MAX_FRAME {
            return Err(CborError::Malformed);
        }
        let len = u32::try_from(enc.len()).map_err(|_| CborError::Malformed)?;
        let mut out = Vec::with_capacity(4 + enc.len());
        out.extend_from_slice(&len.to_be_bytes());
        out.extend_from_slice(&enc);
        Ok(out)
    }

    /// Strict decoding of a frame body (without its length prefix) that holds at most
    /// `max_items` CBOR items (`cbor::decode_bounded`).
    ///
    /// # Errors
    /// [`CborError`], also above the budget.
    pub fn decode(bytes: &[u8], max_items: usize) -> Result<Self, CborError> {
        let mut v = cbor::decode_bounded(bytes, max_items)?;
        let (kind, req) = {
            let f = Fields::new(&v, &[1, 2, 3])?;
            if !matches!(f.req(3)?, Value::Map(_)) {
                return Err(CborError::Malformed);
            }
            (uint(f.req(1)?)?, uint(f.req(2)?)?)
        };
        // Take the body out instead of cloning it: a copy would double the memory held.
        let Value::Map(entries) = &mut v else {
            return Err(CborError::Malformed);
        };
        let body = entries
            .iter_mut()
            .find(|(k, _)| *k == Value::Uint(3))
            .map(|(_, b)| std::mem::replace(b, Value::Null))
            .ok_or(CborError::Malformed)?;
        Ok(Message { kind, req, body })
    }

    /// Reads one length-prefixed frame from the start of `bytes`, without an item budget
    /// beyond [`MAX_FRAME`] (as `cbor::decode`); returns the message and the bytes used.
    ///
    /// # Errors
    /// [`CborError::Malformed`] on a short or oversized frame; [`CborError`] on a
    /// non-canonical one.
    pub fn from_frame(bytes: &[u8]) -> Result<(Self, usize), CborError> {
        let len: [u8; 4] = bytes
            .get(..4)
            .and_then(|b| b.try_into().ok())
            .ok_or(CborError::Malformed)?;
        let len = usize::try_from(u32::from_be_bytes(len)).map_err(|_| CborError::Malformed)?;
        if len > MAX_FRAME {
            return Err(CborError::Malformed);
        }
        let body = bytes.get(4..4 + len).ok_or(CborError::Malformed)?;
        Ok((Message::decode(body, usize::MAX)?, 4 + len))
    }
}
