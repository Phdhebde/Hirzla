//! Moving secrets to another locker (`docs/api-locale.md` § 30, local API version 23,
//! ADR 0103). The core copies, checks the rights and trashes the originals; what is shown is
//! the same in every application (`hirzla_screens::transfer`).

use hirzla_core::transfer::proto::{ApprovedReader, TransferRequest};
use hirzla_mobile_vaults::dto::id16;
use hirzla_screens::transfer::{Approved, Preview, Transferred};
use hirzla_vault::model::Id16;

use crate::commands::{NativeState, State};
use crate::error::MobileError;

fn ids(list: &[String]) -> Result<Vec<Id16>, MobileError> {
    list.iter().map(|s| id16(s)).collect()
}

/// What moving secrets would do, for each other locker: nothing is written.
#[tauri::command(async, rename_all = "snake_case")]
pub fn transfer_preview(
    state: State<'_>,
    native: NativeState<'_>,
    from: String,
    ids: Vec<String>,
) -> Result<Preview, MobileError> {
    let request = TransferRequest::Preview {
        from: id16(&from)?,
        secrets: self::ids(&ids)?,
    };
    let reply = state.with_link(&native, |l| l.call_transfer(&request))?;
    Preview::of(reply).ok_or(MobileError::Protocol)
}

/// Moves secrets to another locker, in one of its folders or at its root. `approved`: the
/// members the user was told will gain access.
#[tauri::command(async, rename_all = "snake_case")]
pub fn transfer_secrets(
    state: State<'_>,
    native: NativeState<'_>,
    from: String,
    ids: Vec<String>,
    to: String,
    folder: Option<String>,
    approved: Vec<Approved>,
) -> Result<Transferred, MobileError> {
    let request = TransferRequest::Transfer {
        from: id16(&from)?,
        secrets: self::ids(&ids)?,
        to: id16(&to)?,
        folder: folder.as_deref().map(id16).transpose()?,
        approved: approved
            .into_iter()
            .map(|a| {
                Ok(ApprovedReader {
                    member: id16(&a.id)?,
                    fingerprint: a.fingerprint,
                })
            })
            .collect::<Result<_, MobileError>>()?,
    };
    let reply = state.with_link(&native, |l| l.call_transfer(&request))?;
    Transferred::of(reply).ok_or(MobileError::Protocol)
}
