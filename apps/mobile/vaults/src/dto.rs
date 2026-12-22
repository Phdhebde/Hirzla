//! What the interfaces of Android (Tauri) and iOS (Swift) send and check the same way before
//! anything reaches the core: field names, identifiers, master passwords, text values.

use hirzla_core::proto::{ApiValue, MAX_PASSWORD};
use hirzla_vault::model::Id16;
use hirzla_vault::secret::Field;
use serde::Deserialize;
use zeroize::Zeroizing;

use crate::error::MobileError;

/// Shortest master password accepted when creating a vault, in characters (as on the
/// desktop).
pub const MIN_MASTER_CHARS: usize = 12;

/// Fields the interface may read.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FieldName {
    /// User name.
    Username,
    /// Password.
    Password,
    /// Notes.
    Notes,
}

impl FieldName {
    /// The field of the vault.
    #[must_use]
    pub fn field(self) -> Field {
        match self {
            FieldName::Username => Field::Username,
            FieldName::Password => Field::Password,
            FieldName::Notes => Field::Notes,
        }
    }
}

/// A locker or secret identifier sent by the interface: 32 lower-case hexadecimal digits.
///
/// # Errors
/// [`MobileError::Invalid`].
pub fn id16(s: &str) -> Result<Id16, MobileError> {
    hirzla_core::registry::parse_id_hex(s)
        .ok_or(MobileError::Invalid("Identifiant de secret non valide."))
}

/// A master password as the core accepts it: 1 to [`MAX_PASSWORD`] bytes.
///
/// # Errors
/// [`MobileError::Invalid`].
pub fn check_master(password: &str) -> Result<(), MobileError> {
    if password.is_empty() || password.len() > MAX_PASSWORD {
        return Err(MobileError::Invalid(
            "Le mot de passe maître doit compter de 1 à 4 096 octets.",
        ));
    }
    Ok(())
}

/// The master password of a vault to create, typed twice.
///
/// # Errors
/// [`MobileError::Invalid`].
pub fn check_new_master(password: &str, confirmation: &str) -> Result<(), MobileError> {
    check_master(password)?;
    if password.chars().count() < MIN_MASTER_CHARS {
        return Err(MobileError::Invalid(
            "Le mot de passe maître doit compter au moins 12 caractères.",
        ));
    }
    if !hirzla_crypto::util::constant_time_eq(password.as_bytes(), confirmation.as_bytes()) {
        return Err(MobileError::Invalid("Les deux saisies diffèrent."));
    }
    Ok(())
}

/// A text value of at most `max` bytes.
///
/// # Errors
/// [`MobileError::Invalid`].
pub fn text(t: Zeroizing<String>, max: usize) -> Result<ApiValue, MobileError> {
    if t.len() > max {
        return Err(MobileError::Invalid("Valeur trop longue."));
    }
    Ok(ApiValue::Text(t))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn identifiers_are_lower_case_hexadecimal() {
        let id = [0xab; 16];
        assert_eq!(id16(&"ab".repeat(16)).unwrap(), id);
        for bad in [
            "",
            "AB".repeat(16).as_str(),
            &"ab".repeat(15),
            &"zz".repeat(16),
        ] {
            assert!(id16(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn master_passwords_are_checked() {
        assert!(check_master("").is_err());
        assert!(check_master(&"x".repeat(MAX_PASSWORD + 1)).is_err());
        assert!(check_master("x").is_ok());
        assert!(check_new_master("short", "short").is_err());
        assert!(check_new_master("long enough pass", "long enough pasS").is_err());
        assert!(check_new_master("long enough pass", "long enough pass").is_ok());
    }

    #[test]
    fn text_values_are_bounded() {
        assert!(text(Zeroizing::new("ab".into()), 1).is_err());
        assert!(text(Zeroizing::new("a".into()), 1).is_ok());
    }
}
