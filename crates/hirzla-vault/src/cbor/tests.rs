//! Tests of the canonical CBOR codec: vectors of `docs/format.md` § 12.1, refusals, properties.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::test_support::hex;
use proptest::prelude::*;

fn id(start: u8) -> Value {
    Value::Bytes((start..start + 16).collect())
}

#[test]
fn spec_vectors_encode_exactly() {
    let stamp = Value::map(vec![(1, Value::Uint(42)), (2, id(0x10)), (3, id(0x20))]);
    assert_eq!(
        encode(&stamp).unwrap().to_vec(),
        hex("a301182a0250101112131415161718191a1b1c1d1e1f0350202122232425262728292a2b2c2d2e2f")
    );
    let opref = || Value::map(vec![(1, id(0x10)), (2, id(0x20)), (3, Value::Uint(7))]);
    // Keys deliberately given out of order: the encoder sorts them.
    let aad = Value::map(vec![
        (6, opref()),
        (1, Value::text("hirzla/v1/op-payload")),
        (5, Value::Uint(7)),
        (2, id(0x30)),
        (4, id(0x20)),
        (3, id(0x10)),
    ]);
    let expected = hex("a601746869727a6c612f76312f6f702d7061796c6f61640250303132333435363738393a3b3c3d3e3f0350101112131415161718191a1b1c1d1e1f0450202122232425262728292a2b2c2d2e2f050706a30150101112131415161718191a1b1c1d1e1f0250202122232425262728292a2b2c2d2e2f0307");
    assert_eq!(encode(&aad).unwrap().to_vec(), expected);
    assert_eq!(decode(&expected).unwrap(), aad_sorted(aad));
}

fn aad_sorted(v: Value) -> Value {
    decode(&encode(&v).unwrap()).unwrap()
}

#[test]
fn spec_refusals() {
    for (h, why) in [
        ("a202000100", CborError::NonCanonical), // unsorted keys
        ("a201000100", CborError::NonCanonical), // duplicate key
        ("1805", CborError::NonCanonical),       // non-shortest integer
        ("5f4100ff", CborError::Indefinite),     // indefinite length
        ("f93c00", CborError::Forbidden),        // float
        ("c100", CborError::Forbidden),          // tag
        ("f7", CborError::Forbidden),            // undefined
        ("0001", CborError::NonCanonical),       // trailing byte
        ("", CborError::Malformed),
        ("5a00000010", CborError::Malformed), // truncated byte string
        ("9fff", CborError::Indefinite),
    ] {
        assert_eq!(decode(&hex(h)).err(), Some(why), "{h}");
    }
}

#[test]
fn depth_is_limited() {
    let mut deep = vec![0x81u8; MAX_DEPTH + 2];
    deep.push(0x00);
    assert_eq!(decode(&deep).err(), Some(CborError::Limit));
    let mut ok = vec![0x81u8; MAX_DEPTH];
    ok.push(0x00);
    assert!(decode(&ok).is_ok());
}

#[test]
fn huge_declared_lengths_do_not_allocate() {
    // An array announcing 2^32 - 1 items with nothing after it.
    assert!(decode(&hex("9affffffff")).is_err());
    assert!(decode(&hex("5bffffffffffffffff")).is_err());
}

/// Number of items of a value, as [`decode_bounded`] counts them.
fn items(v: &Value) -> usize {
    1 + match v {
        Value::Array(a) => a.iter().map(items).sum(),
        Value::Map(m) => m.iter().map(|(k, v)| items(k) + items(v)).sum(),
        _ => 0,
    }
}

#[test]
fn the_item_budget_counts_every_item() {
    // [0, [1, 2], {1: null}]: 1 + 1 + (1 + 2) + (1 + 2) = 8 items.
    let bytes = hex("8300820102a101f6");
    let v = decode(&bytes).unwrap();
    assert_eq!(items(&v), 8);
    assert_eq!(decode_bounded(&bytes, 8).unwrap(), v);
    assert_eq!(decode_bounded(&bytes, 7).err(), Some(CborError::Limit));
    assert_eq!(decode_bounded(&bytes, 0).err(), Some(CborError::Limit));
    assert_eq!(decode_bounded(&hex("00"), 1).unwrap(), Value::Uint(0));
}

#[test]
fn a_container_beyond_the_budget_is_refused_before_its_items_are_read() {
    // An array announcing 2^20 items, none of them present: refused for the budget (Limit),
    // not for the truncation (Malformed), so before anything is read or allocated for them.
    assert_eq!(
        decode_bounded(&hex("9a00100000"), 1000).err(),
        Some(CborError::Limit)
    );
    assert_eq!(
        decode_bounded(&hex("ba00100000"), 1000).err(),
        Some(CborError::Limit)
    );
    // Without the budget, the same input is refused only for its truncation.
    assert_eq!(decode(&hex("9a00100000")).err(), Some(CborError::Malformed));
    // A map of n entries needs 2n items: 500 entries do not fit in 999.
    assert_eq!(
        decode_bounded(&hex("ba000001f4"), 999).err(),
        Some(CborError::Limit)
    );
    // Counting goes on across siblings: three arrays of 300 integers (904 items in all) in a
    // budget of 700. The third is refused from its header, although its items are missing.
    let mut bytes = vec![0x83];
    for _ in 0..2 {
        bytes.extend_from_slice(&[0x99, 0x01, 0x2c]);
        bytes.extend(std::iter::repeat_n(0x00, 300));
    }
    bytes.extend_from_slice(&[0x99, 0x01, 0x2c]);
    assert_eq!(decode_bounded(&bytes, 700).err(), Some(CborError::Limit));
    assert_eq!(decode(&bytes).err(), Some(CborError::Malformed));
    bytes.extend(std::iter::repeat_n(0x00, 300));
    assert_eq!(
        decode_bounded(&bytes, 904).unwrap(),
        decode(&bytes).unwrap()
    );
    assert_eq!(decode_bounded(&bytes, 903).err(), Some(CborError::Limit));
}

#[test]
fn a_large_input_over_the_budget_is_refused_quickly() {
    // 15 arrays of 2^20 one-byte integers (about 15 MiB): fully decoded, about 1 GiB of
    // values. With a budget of 2^19 items, refused after half of the first array.
    let frame = |leaf: u8| {
        let mut bytes = vec![0x8f];
        for _ in 0..15 {
            bytes.extend_from_slice(&[0x9a, 0x00, 0x10, 0x00, 0x00]);
            bytes.extend(std::iter::repeat_n(leaf, 1 << 20));
        }
        bytes
    };
    let started = std::time::Instant::now();
    assert_eq!(
        decode_bounded(&frame(0x00), 1 << 19).err(),
        Some(CborError::Limit)
    );
    // The same shape with empty arrays as leaves.
    assert_eq!(
        decode_bounded(&frame(0x80), 1 << 19).err(),
        Some(CborError::Limit)
    );
    // Generous bound: even an unoptimised build stops long before decoding 15 Mi items.
    assert!(started.elapsed() < std::time::Duration::from_secs(10));
}

fn arb_value() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        any::<u64>().prop_map(Value::Uint),
        any::<u64>().prop_map(Value::Nint),
        proptest::collection::vec(any::<u8>(), 0..40).prop_map(Value::Bytes),
        ".{0,20}".prop_map(Value::Text),
        any::<bool>().prop_map(Value::Bool),
        Just(Value::Null),
    ];
    leaf.prop_recursive(4, 64, 8, |inner| {
        prop_oneof![
            proptest::collection::vec(inner.clone(), 0..8).prop_map(Value::Array),
            proptest::collection::btree_map(any::<u32>(), inner, 0..8).prop_map(|m| {
                Value::Map(
                    m.into_iter()
                        .map(|(k, v)| (Value::Uint(u64::from(k)), v))
                        .collect(),
                )
            }),
        ]
    })
}

proptest! {
    #[test]
    fn encode_then_decode_is_identity(v in arb_value()) {
        let bytes = encode(&v).unwrap();
        let back = decode(&bytes).unwrap();
        prop_assert_eq!(encode(&back).unwrap(), bytes);
    }

    #[test]
    fn the_budget_admits_exactly_the_items_of_a_value(v in arb_value()) {
        let bytes = encode(&v).unwrap();
        let n = items(&v);
        prop_assert_eq!(decode_bounded(&bytes, n).unwrap(), decode(&bytes).unwrap());
        prop_assert_eq!(decode_bounded(&bytes, n - 1).err(), Some(CborError::Limit));
    }

    #[test]
    fn decoding_arbitrary_bytes_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..64)) {
        let _ = decode(&bytes);
        let _ = decode_bounded(&bytes, 8);
    }
}
