//! The export of Google Authenticator (ADR 0106 § 4): `otpauth-migration://offline?data=…`,
//! base64 of a protobuf message, several accounts per QR code and several codes per export.
//!
//! Google does not document the format. Read here: the fields every known export carries. An
//! unknown field is skipped, as protobuf asks; an unknown version, a truncated message or a
//! value of the wrong kind refuses the whole code: nothing is guessed.
//!
//! ```text
//! payload: 1 repeated account, 2 version, 3 batch size, 4 batch index, 5 batch id
//! account: 1 secret, 2 name, 3 issuer, 4 algorithm, 5 digits, 6 type
//! ```

use data_encoding::{BASE32_NOPAD, BASE64_NOPAD};
use zeroize::Zeroizing;

use super::{decode, parse, shown, Account};

/// Longest export accepted, in bytes. A QR code holds less than 3 KiB.
pub const MAX_EXPORT: usize = 16 * 1024;
/// Most accounts in one code, and most codes in one export.
const MAX_COUNT: usize = 100;
/// The versions seen: 2 adds an identifier to each account, not read here.
const VERSIONS: std::ops::RangeInclusive<u64> = 1..=2;

/// One QR code of an export. No `Debug`: it holds keys.
pub struct Export {
    /// The same for every code of an export.
    pub batch: u64,
    /// Rank of this code, from 0.
    pub index: usize,
    /// How many codes the export has.
    pub count: usize,
    /// Its accounts, in order.
    pub accounts: Vec<Exported>,
}

/// An account of an export. No `Debug`: it holds a key.
pub struct Exported {
    /// Its names, shown to the user.
    pub account: Account,
    /// Its `otpauth://totp/` address, that [`parse`] accepts; `None` when Hirzla cannot keep
    /// it: a counter (HOTP), an unknown algorithm, a key out of bounds.
    pub address: Option<Zeroizing<String>>,
}

/// A value of a protobuf field.
enum Wire<'a> {
    Number(u64),
    Bytes(&'a [u8]),
    /// A fixed-size number: no field read here is one.
    Other,
}

/// Reads one base 128 number.
fn number(input: &mut &[u8]) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let (&byte, rest) = input.split_first()?;
        *input = rest;
        let part = u64::from(byte & 0x7f);
        if shift == 63 && part > 1 {
            return None;
        }
        value |= part << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

fn take<'a>(input: &mut &'a [u8], len: usize) -> Option<&'a [u8]> {
    let (taken, rest) = input.split_at_checked(len)?;
    *input = rest;
    Some(taken)
}

/// Reads one field: its number and its value. `None` when the message is malformed.
fn field<'a>(input: &mut &'a [u8]) -> Option<(u64, Wire<'a>)> {
    let key = number(input)?;
    let value = match key & 7 {
        0 => Wire::Number(number(input)?),
        1 => take(input, 8).map(|_| Wire::Other)?,
        2 => {
            let len = usize::try_from(number(input)?).ok()?;
            Wire::Bytes(take(input, len)?)
        }
        5 => take(input, 4).map(|_| Wire::Other)?,
        _ => return None,
    };
    (key >> 3 != 0).then_some((key >> 3, value))
}

/// An account; `None` when the message is malformed, never for a key Hirzla cannot keep.
fn account(mut input: &[u8]) -> Option<Exported> {
    let (mut secret, mut name, mut issuer): (&[u8], &str, &str) = (&[], "", "");
    let (mut algorithm, mut digits, mut kind) = (0, 0, 0);
    while !input.is_empty() {
        match field(&mut input)? {
            (1, Wire::Bytes(b)) => secret = b,
            (2, Wire::Bytes(b)) => name = std::str::from_utf8(b).ok()?,
            (3, Wire::Bytes(b)) => issuer = std::str::from_utf8(b).ok()?,
            (4, Wire::Number(n)) => algorithm = n,
            (5, Wire::Number(n)) => digits = n,
            (6, Wire::Number(n)) => kind = n,
            (1..=6, _) => return None,
            _ => {}
        }
    }
    // The name often carries the issuer too: « Exemple:ada ».
    let (prefix, account) = match name.split_once(':') {
        Some((p, a)) => (Some(p), a),
        None => (None, name),
    };
    let account = Account {
        issuer: shown(issuer).or_else(|| prefix.and_then(shown)),
        account: shown(account),
    };
    let algorithm = match algorithm {
        // Not said: the default of the applications.
        0 | 1 => Some("SHA1"),
        2 => Some("SHA256"),
        3 => Some("SHA512"),
        _ => None,
    };
    let digits = match digits {
        0 | 1 => Some(6),
        2 => Some(8),
        _ => None,
    };
    let address = match (kind, algorithm, digits) {
        (2, Some(algorithm), Some(digits)) => address(secret, algorithm, digits, &account),
        _ => None,
    };
    Some(Exported { account, address })
}

/// The address of an account, if the vault can keep it.
fn address(
    secret: &[u8],
    algorithm: &str,
    digits: u8,
    account: &Account,
) -> Option<Zeroizing<String>> {
    let key = Zeroizing::new(BASE32_NOPAD.encode(secret));
    let encode = |t: &Option<String>| -> String {
        url::form_urlencoded::byte_serialize(t.as_deref().unwrap_or_default().as_bytes()).collect()
    };
    let issuer = encode(&account.issuer);
    let label = encode(&account.account).replace('+', "%20");
    let mut text = Zeroizing::new(String::with_capacity(
        key.len() + issuer.len() + label.len() + 96,
    ));
    for part in [
        "otpauth://totp/",
        &label,
        "?secret=",
        &key,
        "&algorithm=",
        algorithm,
        "&digits=",
        if digits == 8 { "8" } else { "6" },
        "&period=30&issuer=",
        &issuer,
    ] {
        text.push_str(part);
    }
    // The bounds of the vault are judged in one place.
    parse(&text)?;
    Some(text)
}

/// One QR code of an export of Google Authenticator; `None` for anything else.
#[must_use]
pub fn parse_export(input: &str) -> Option<Export> {
    let text = input.trim();
    if text.len() > MAX_EXPORT {
        return None;
    }
    let query = text.strip_prefix("otpauth-migration://offline?")?;
    // Base64, percent-encoded or not: a « + » is one of its characters, never a space.
    let query = Zeroizing::new(query.replace('+', "%2B"));
    let mut data = None;
    for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
        let value = Zeroizing::new(value.into_owned());
        if key == "data" && data.replace(value).is_some() {
            return None;
        }
    }
    let data = data?;
    let bytes = decode(&BASE64_NOPAD, data.trim_end_matches('=').as_bytes())?;
    let mut input = bytes.as_slice();
    let mut accounts = Vec::new();
    let (mut version, mut count, mut index, mut batch) = (0, 0, 0, 0);
    while !input.is_empty() {
        match field(&mut input)? {
            (1, Wire::Bytes(b)) => accounts.push(account(b)?),
            (2, Wire::Number(n)) => version = n,
            (3, Wire::Number(n)) => count = n,
            (4, Wire::Number(n)) => index = n,
            (5, Wire::Number(n)) => batch = n,
            (1..=5, _) => return None,
            _ => {}
        }
    }
    let count = usize::try_from(count).ok()?.max(1);
    let index = usize::try_from(index).ok()?;
    let ok = VERSIONS.contains(&version)
        && (1..=MAX_COUNT).contains(&accounts.len())
        && count <= MAX_COUNT
        && index < count;
    ok.then_some(Export {
        batch,
        index,
        count,
        accounts,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use proptest::prelude::*;

    /// A published example: « Hello! » then `de ad be ef`, « Example:alice@google.com ».
    /// It carries no version; one is added here.
    const PUBLISHED: &str = "CjEKCkhlbGxvId6tvu8SGEV4YW1wbGU6YWxpY2VAZ29vZ2xlLmNvbRoHRXhhbXBsZTAC";

    fn num(tag: u8, n: u8) -> Vec<u8> {
        vec![tag << 3, n]
    }
    fn bytes(tag: u8, b: &[u8]) -> Vec<u8> {
        [&[tag << 3 | 2, u8::try_from(b.len()).unwrap()], b].concat()
    }
    fn uri(message: &[u8]) -> String {
        format!(
            "otpauth-migration://offline?data={}",
            url::form_urlencoded::byte_serialize(data_encoding::BASE64.encode(message).as_bytes())
                .collect::<String>()
        )
    }
    fn one(secret: &[u8], name: &str, issuer: &str, rest: &[Vec<u8>]) -> Vec<u8> {
        let parts = [
            bytes(1, secret),
            bytes(2, name.as_bytes()),
            bytes(3, issuer.as_bytes()),
        ];
        bytes(1, &[parts.concat(), rest.concat()].concat())
    }
    const KEY: &[u8] = b"12345678901234567890";

    #[test]
    fn the_published_example_is_read() {
        let mut message = BASE64_NOPAD.decode(PUBLISHED.as_bytes()).unwrap();
        assert!(parse_export(&uri(&message)).is_none(), "no version");
        message.extend(num(2, 1));
        let e = parse_export(&uri(&message)).unwrap();
        assert_eq!((e.index, e.count, e.accounts.len()), (0, 1, 1));
        let a = &e.accounts[0];
        assert_eq!(a.account.issuer.as_deref(), Some("Example"));
        assert_eq!(a.account.account.as_deref(), Some("alice@google.com"));
        let c = parse(a.address.as_ref().unwrap()).unwrap();
        assert_eq!(c.secret.as_slice(), b"Hello!\xde\xad\xbe\xef");
        assert_eq!((c.algorithm, c.digits, c.period), (1, 6, 30));
    }

    #[test]
    fn every_account_keeps_its_parameters() {
        let message = [
            one(KEY, "ada", "A & B+C", &[num(4, 2), num(5, 2), num(6, 2)]),
            one(
                KEY,
                "Forge:max",
                "",
                &[num(4, 3), num(5, 1), num(6, 2), bytes(8, b"id")],
            ),
            num(2, 2),
            num(3, 3),
            num(4, 1),
            num(5, 77),
        ]
        .concat();
        let e = parse_export(&uri(&message)).unwrap();
        assert_eq!((e.batch, e.index, e.count), (77, 1, 3));
        let of = |i: usize| parse(e.accounts[i].address.as_ref().unwrap()).unwrap();
        assert_eq!((of(0).algorithm, of(0).digits), (2, 8));
        assert_eq!(of(0).issuer.as_deref(), Some("A & B+C"));
        assert_eq!((of(1).algorithm, of(1).digits), (3, 6));
        assert_eq!(of(1).issuer.as_deref(), Some("Forge"));
        assert_eq!(e.accounts[1].account.account.as_deref(), Some("max"));
        assert_eq!(of(1).secret.as_slice(), KEY);
    }

    #[test]
    fn what_the_vault_cannot_keep_is_named_and_the_others_stay() {
        let message = [
            one(KEY, "compteur", "", &[num(6, 1), num(7, 3)]),
            one(KEY, "sans type", "", &[]),
            one(KEY, "md5", "", &[num(4, 4), num(6, 2)]),
            one(KEY, "chiffres", "", &[num(5, 3), num(6, 2)]),
            one(b"court", "court", "", &[num(6, 2)]),
            one(KEY, "bon", "", &[num(6, 2)]),
            num(2, 1),
        ]
        .concat();
        let e = parse_export(&uri(&message)).unwrap();
        let kept: Vec<bool> = e.accounts.iter().map(|a| a.address.is_some()).collect();
        assert_eq!(kept, [false, false, false, false, false, true]);
        assert_eq!(e.accounts[0].account.account.as_deref(), Some("compteur"));
    }

    #[test]
    fn anything_else_is_refused() {
        let good = [one(KEY, "ada", "", &[num(6, 2)]), num(2, 1)].concat();
        assert!(parse_export(&uri(&good)).is_some());
        // Cut anywhere: truncated, or left without its version.
        for n in 0..good.len() {
            assert!(parse_export(&uri(&good[..n])).is_none(), "{n}");
        }
        for bad in [
            [good.clone(), num(2, 3)].concat(),
            num(2, 1),
            [good.clone(), num(3, 2), num(4, 2)].concat(),
            [good.clone(), num(3, 101)].concat(),
            [good.clone(), bytes(2, b"x")].concat(),
            [good.clone(), vec![3 << 3 | 3]].concat(),
            [
                good.clone(),
                vec![
                    0x18, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f,
                ],
            ]
            .concat(),
            [one(KEY, "ada", "", &[bytes(6, b"2")]), num(2, 1)].concat(),
            [bytes(1, &bytes(2, b"\xff")), num(2, 1)].concat(),
            [vec![bytes(1, b""); 101].concat(), num(2, 1)].concat(),
        ] {
            assert!(parse_export(&uri(&bad)).is_none(), "{bad:02x?}");
        }
        let text = uri(&good);
        for bad in [
            text.replace("offline", "online"),
            text.replace("data=", "date="),
            format!("{text}&data=AAAA"),
            text.replace("data=", "data=*"),
            format!("{text}&x={}", "a".repeat(MAX_EXPORT)),
            "otpauth://totp/x?secret=GEZDGNBVGY3TQOJQ".to_owned(),
        ] {
            assert!(parse_export(&bad).is_none(), "{bad}");
        }
    }

    proptest! {
        #[test]
        fn any_message_is_read_or_refused(message in proptest::collection::vec(any::<u8>(), 0..300)) {
            if let Some(e) = parse_export(&uri(&message)) {
                prop_assert!(e.index < e.count && !e.accounts.is_empty());
            }
        }
    }
}
