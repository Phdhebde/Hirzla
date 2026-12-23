//! Commands of the « Organisation » screen (local API versions 18 and 22,
//! `docs/api-locale.md` § 27.5, ADR 0086): the account kind and the rules of this vault, the
//! confirmation of the policy locker and, for its owners, the accounts and the policy.
//!
//! What is read, what is sent and the words are those of every client
//! (`hirzla_screens::org`): this module only checks the identifiers of the web view.

use hirzla_core::org::proto::{OrgReply, OrgRequest};
use hirzla_core::server_mode::proto::{ServerCode, ServerReply, ServerRequest};
use hirzla_screens::org::form::KindValues;
use hirzla_screens::org::screen::{
    self, Account, Management, Overview, PolicyLocker, Proposal, Removal,
};
use hirzla_screens::org::{Caller, Refusal};
use hirzla_vault::model::Id16;

use crate::commands::{id16, State};
use crate::error::DesktopError;
use crate::link::CoreLink;

impl From<Refusal> for DesktopError {
    fn from(r: Refusal) -> Self {
        DesktopError::Org(r)
    }
}

impl Caller for CoreLink {
    type Error = DesktopError;

    fn org(&mut self, request: &OrgRequest) -> Result<Result<OrgReply, ServerCode>, DesktopError> {
        self.call_org(request)
    }

    fn server(&mut self, request: &ServerRequest) -> Result<ServerReply, DesktopError> {
        self.call_server(request)
    }

    fn refused(code: ServerCode) -> DesktopError {
        DesktopError::from_server(code)
    }

    fn protocol() -> DesktopError {
        DesktopError::Protocol
    }
}

fn member_arg(member: &str) -> Result<Id16, DesktopError> {
    id16(member).map_err(|_| DesktopError::Invalid("invalid.member_id"))
}

/// This account and the rules applied; nothing in Self mode.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_overview(state: State<'_>) -> Result<Option<Overview>, DesktopError> {
    state.with_link(screen::overview)
}

/// Creates the policy locker.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_create(state: State<'_>) -> Result<PolicyLocker, DesktopError> {
    state.with_link(screen::create)
}

/// Confirms the fingerprint of the policy locker, as typed.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_confirm(state: State<'_>, fingerprint: String) -> Result<(), DesktopError> {
    state.with_link(|l| screen::confirm(l, &fingerprint))
}

/// The accounts and the policy, for an owner.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_management(state: State<'_>) -> Result<Management, DesktopError> {
    state.with_link(screen::management)
}

/// Accounts of the directory, by display name or by identifier.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_find(state: State<'_>, text: String) -> Result<Vec<Account>, DesktopError> {
    state.with_link(|l| screen::find(l, &text))
}

/// Publishes the kind of an account.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_set_kind(
    state: State<'_>,
    member: String,
    kind: String,
    not_after_ms: Option<u64>,
) -> Result<(), DesktopError> {
    let member = member_arg(&member)?;
    state.with_link(|l| screen::set_kind(l, member, &kind, not_after_ms))
}

/// Removes an expired account from the shared lockers.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_remove_expired(state: State<'_>, member: String) -> Result<Removal, DesktopError> {
    let member = member_arg(&member)?;
    state.with_link(|l| screen::remove_expired(l, member))
}

/// Proposes a policy to the other owners.
#[tauri::command(async, rename_all = "snake_case")]
pub fn org_propose(state: State<'_>, kinds: Vec<KindValues>) -> Result<Proposal, DesktopError> {
    state.with_link(|l| screen::propose(l, &kinds))
}
