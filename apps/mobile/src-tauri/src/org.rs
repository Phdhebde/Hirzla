//! Commands of the « Organisation » screen (local API versions 18 and 22,
//! `docs/api-locale.md` § 27.5, ADR 0086). What is read, what is sent and the words are those
//! of every client (`hirzla_screens::org`): this module only checks the identifiers of the web
//! view.

use hirzla_mobile_vaults::dto::id16;
use hirzla_screens::org::form::KindValues;
use hirzla_screens::org::screen::{
    self, Account, Management, Overview, PolicyLocker, Proposal, Removal, Step,
};

use crate::commands::{NativeState, State};
use crate::error::MobileError;

/// This account and the rules applied; nothing in Self mode.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_overview(
    state: State<'_>,
    native: NativeState<'_>,
) -> Result<Option<Overview>, MobileError> {
    state.with_link(&native, screen::overview)
}

/// Creates the policy locker.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_create(state: State<'_>, native: NativeState<'_>) -> Result<PolicyLocker, MobileError> {
    state.with_link(&native, screen::create)
}

/// Confirms the fingerprint of the policy locker, as typed.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_confirm(
    state: State<'_>,
    native: NativeState<'_>,
    fingerprint: String,
) -> Result<(), MobileError> {
    state.with_link(&native, |l| screen::confirm(l, &fingerprint))
}

/// The accounts and the policy, for an owner.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_management(
    state: State<'_>,
    native: NativeState<'_>,
) -> Result<Management, MobileError> {
    state.with_link(&native, screen::management)
}

/// Accounts of the directory, by display name or by identifier.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_find(
    state: State<'_>,
    native: NativeState<'_>,
    text: String,
) -> Result<Vec<Account>, MobileError> {
    state.with_link(&native, |l| screen::find(l, &text))
}

/// Publishes the kind of an account.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_set_kind(
    state: State<'_>,
    native: NativeState<'_>,
    member: String,
    kind: String,
    not_after_ms: Option<u64>,
) -> Result<(), MobileError> {
    let member = id16(&member)?;
    state.with_link(&native, |l| {
        screen::set_kind(l, member, &kind, not_after_ms)
    })
}

/// Removes an expired account from the shared lockers.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_remove_expired(
    state: State<'_>,
    native: NativeState<'_>,
    member: String,
) -> Result<Removal, MobileError> {
    let member = id16(&member)?;
    state.with_link(&native, |l| screen::remove_expired(l, member))
}

/// Proposes a policy to the other owners.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_propose(
    state: State<'_>,
    native: NativeState<'_>,
    kinds: Vec<KindValues>,
) -> Result<Proposal, MobileError> {
    state.with_link(&native, |l| screen::propose(l, &kinds))
}

/// Approves or declines a policy proposed by another owner.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_respond(
    state: State<'_>,
    native: NativeState<'_>,
    locker: String,
    request: String,
    accept: bool,
) -> Result<(), MobileError> {
    let (locker, request) = (id16(&locker)?, id16(&request)?);
    state.with_link(&native, |l| screen::respond(l, locker, request, accept))
}

/// Sends, publishes or abandons a policy proposed from this phone.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_proceed(
    state: State<'_>,
    native: NativeState<'_>,
    request: String,
    step: Step,
) -> Result<(), MobileError> {
    let request = id16(&request)?;
    state.with_link(&native, |l| screen::proceed(l, request, step))
}
