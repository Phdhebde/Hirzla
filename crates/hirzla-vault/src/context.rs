//! Associated data and KEM contexts shared by the vault and the synchronisation
//! (`docs/format.md` § 2.4, § 2.5 registry): `CBOR(map)`, key 1 carrying the label.
//!
//! One definition per label: a typo in a copy would break interoperability silently.

use zeroize::Zeroizing;

use crate::cbor::{self, CborError, Value};
use crate::model::{Id16, OpRef};

/// Label of the AAD of the sealed content of an operation (format § 7.2).
pub const OP_PAYLOAD: &str = "hirzla/v1/op-payload";
/// Label of the KEM context of a locker-key envelope (format § 3.3).
pub const LOCKER_KEY: &str = "hirzla/v1/locker-key";

/// Associated data or KEM context: the canonical encoding of the map `entries`.
///
/// # Errors
/// [`CborError::NonCanonical`] on a duplicate key.
pub fn encode(entries: Vec<(u64, Value)>) -> Result<Zeroizing<Vec<u8>>, CborError> {
    cbor::encode(&Value::map(entries))
}

/// AAD of the sealed content of an operation (format § 7.2).
///
/// # Errors
/// As [`encode`].
pub fn op_payload(
    locker: &Id16,
    opref: &OpRef,
    epoch: &OpRef,
) -> Result<Zeroizing<Vec<u8>>, CborError> {
    encode(vec![
        (1, Value::text(OP_PAYLOAD)),
        (2, Value::bytes(locker)),
        (3, Value::bytes(&opref.member)),
        (4, Value::bytes(&opref.device)),
        (5, Value::Uint(opref.seq)),
        (6, epoch.to_value()),
    ])
}

/// KEM context of a locker-key envelope (format § 3.3).
///
/// # Errors
/// As [`encode`].
pub fn locker_key(
    locker: &Id16,
    epoch: &OpRef,
    member: &Id16,
    device: &Id16,
) -> Result<Zeroizing<Vec<u8>>, CborError> {
    encode(vec![
        (1, Value::text(LOCKER_KEY)),
        (2, Value::bytes(locker)),
        (3, epoch.to_value()),
        (4, Value::bytes(member)),
        (5, Value::bytes(device)),
    ])
}
