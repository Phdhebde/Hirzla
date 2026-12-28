//! How the clients write a profile for a person to read or paste: one rule for all of them.

use hirzla_i18n::Locale;
use hirzla_vault::secret::Field;
use zeroize::Zeroizing;

use super::proto::ProfileFields;

/// A date of the vault (`YYYY-MM-DD`) in the order and with the separator of a language: day
/// first in the five languages of the clients.
#[must_use]
pub fn local_date(iso: &str, locale: Locale) -> Zeroizing<String> {
    let separator = if locale == Locale::De { "." } else { "/" };
    let parts: Vec<&str> = iso.rsplit('-').collect();
    Zeroizing::new(parts.join(separator))
}

/// The postal address on several lines: the street, the postal code with the city, the region.
/// The country is left out: it is written only on a letter sent abroad, and has its own row.
/// `None` when one part at most is known, which its own row copies.
#[must_use]
pub fn postal_address(fields: &ProfileFields) -> Option<Zeroizing<String>> {
    let get = |f: Field| fields.get(f).map(|t| t.as_str());
    let parts = [
        get(Field::StreetAddress),
        get(Field::PostalCode),
        get(Field::Locality),
        get(Field::Region),
    ];
    if parts.iter().flatten().count() < 2 {
        return None;
    }
    let [street, code, city, region] = parts;
    let mut out = Zeroizing::new(String::new());
    for (separator, part) in [
        ("", street),
        ("\n", code),
        (if code.is_some() { " " } else { "\n" }, city),
        ("\n", region),
    ] {
        if let Some(p) = part {
            if !out.is_empty() {
                out.push_str(separator);
            }
            out.push_str(p);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn fields(entries: &[(Field, &str)]) -> ProfileFields {
        let mut f = ProfileFields::default();
        for (k, v) in entries {
            assert!(f.set(*k, Zeroizing::new((*v).to_owned())));
        }
        f
    }

    #[test]
    fn an_address_is_written_as_on_an_envelope() {
        let all = [
            (Field::StreetAddress, "12 rue des Lilas\nBâtiment B"),
            (Field::PostalCode, "01000"),
            (Field::Locality, "Bourg-en-Bresse"),
            (Field::Region, "Ain"),
            (Field::Country, "FR"),
        ];
        let of = |e: &[(Field, &str)]| postal_address(&fields(e)).map(|a| a.to_string());
        assert_eq!(
            of(&all).as_deref(),
            Some("12 rue des Lilas\nBâtiment B\n01000 Bourg-en-Bresse\nAin")
        );
        assert_eq!(of(&all[1..3]).as_deref(), Some("01000 Bourg-en-Bresse"));
        assert_eq!(
            of(&[all[0], all[2]]).as_deref(),
            Some("12 rue des Lilas\nBâtiment B\nBourg-en-Bresse")
        );
        assert_eq!(of(&all[..1]), None);
        assert_eq!(of(&all[4..]), None);
    }

    #[test]
    fn a_date_is_shown_day_first() {
        let shown = |l| local_date("1988-02-29", l).to_string();
        assert_eq!(shown(Locale::Fr), "29/02/1988");
        assert_eq!(shown(Locale::En), "29/02/1988");
        assert_eq!(shown(Locale::De), "29.02.1988");
    }
}
