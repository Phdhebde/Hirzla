//! Folders inside lockers (`docs/api-locale.md` § 20, ADR 0076): the tree the list is browsed
//! by, a new folder, and a secret put in one. A folder only arranges the secrets of its
//! locker: it carries no key and no right, and the core refuses what the role does not allow.

use hirzla_core::folders::proto::{FolderReply, FolderRequest, LockerTree};
use hirzla_crypto::util::to_hex;
use hirzla_mobile_vaults::dto::id16;
use hirzla_vault::folder::is_valid_folder_name;
use serde::Serialize;
use zeroize::Zeroizing;

use crate::commands::{NativeState, SecretRef, State};
use crate::error::MobileError;

/// A folder of a shown tree. No `Debug`: it holds the name.
#[derive(Serialize)]
pub struct FolderDto {
    id: String,
    name: Zeroizing<String>,
    /// `None`: at the root of the locker.
    parent: Option<String>,
}

/// The shown tree of a locker, and the folder of each secret that is not at its root.
#[derive(Serialize)]
pub struct TreeDto {
    locker: String,
    /// By name without case, then identifier.
    folders: Vec<FolderDto>,
    /// `[secret, folder]`.
    placements: Vec<(String, String)>,
}

impl From<LockerTree> for TreeDto {
    fn from(t: LockerTree) -> Self {
        TreeDto {
            locker: to_hex(&t.locker),
            folders: t
                .folders
                .into_iter()
                .map(|f| FolderDto {
                    id: to_hex(&f.id),
                    name: f.name,
                    parent: f.parent.map(|p| to_hex(&p)),
                })
                .collect(),
            placements: t
                .placements
                .into_iter()
                .map(|(s, f)| (to_hex(&s), to_hex(&f)))
                .collect(),
        }
    }
}

/// A folder name the vault accepts, checked before the core.
fn checked_name(name: Zeroizing<String>) -> Result<Zeroizing<String>, MobileError> {
    if !is_valid_folder_name(&name) {
        return Err(MobileError::Invalid("invalid.folder_name"));
    }
    Ok(name)
}

/// The tree of every locker this phone holds.
#[tauri::command(async, rename_all = "snake_case")]
pub fn folder_trees(
    state: State<'_>,
    native: NativeState<'_>,
) -> Result<Vec<TreeDto>, MobileError> {
    let request = FolderRequest::Tree { locker: None };
    match state.with_link(&native, |l| l.call_folder(&request))? {
        FolderReply::Trees(t) => Ok(t.into_iter().map(TreeDto::from).collect()),
        _ => Err(MobileError::Protocol),
    }
}

/// Creates a folder; answers its identifier.
#[tauri::command(async, rename_all = "snake_case")]
pub fn create_folder(
    state: State<'_>,
    native: NativeState<'_>,
    locker: String,
    name: Zeroizing<String>,
    parent: Option<String>,
) -> Result<String, MobileError> {
    let request = FolderRequest::Create {
        locker: id16(&locker)?,
        name: checked_name(name)?,
        parent: parent.as_deref().map(id16).transpose()?,
    };
    match state.with_link(&native, |l| l.call_folder(&request))? {
        FolderReply::Created(id) => Ok(to_hex(&id)),
        _ => Err(MobileError::Protocol),
    }
}

/// Puts a secret in a folder of its locker, or at its root.
#[tauri::command(async, rename_all = "snake_case")]
pub fn move_secret(
    state: State<'_>,
    native: NativeState<'_>,
    target: SecretRef,
    folder: Option<String>,
) -> Result<(), MobileError> {
    let request = FolderRequest::SecretMove {
        locker: id16(&target.locker)?,
        secret: id16(&target.id)?,
        folder: folder.as_deref().map(id16).transpose()?,
    };
    state
        .with_link(&native, |l| l.call_folder(&request))
        .map(drop)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn names_are_checked_before_the_core() {
        assert!(checked_name(Zeroizing::new("Banque".into())).is_ok());
        for bad in ["", "a\u{7}b", &"é".repeat(128)] {
            assert!(
                matches!(
                    checked_name(Zeroizing::new(bad.into())),
                    Err(MobileError::Invalid("invalid.folder_name"))
                ),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn a_tree_is_given_in_hexadecimal() {
        let t = LockerTree {
            locker: [1; 16],
            folders: vec![hirzla_core::folders::proto::WireFolder {
                id: [2; 16],
                name: Zeroizing::new("Banque".into()),
                parent: None,
            }],
            placements: vec![([3; 16], [2; 16])],
        };
        let json = serde_json::to_value(TreeDto::from(t)).unwrap();
        assert_eq!(json["locker"], "01".repeat(16));
        assert_eq!(json["folders"][0]["name"], "Banque");
        assert!(json["folders"][0]["parent"].is_null());
        assert_eq!(json["placements"][0][1], "02".repeat(16));
    }
}
