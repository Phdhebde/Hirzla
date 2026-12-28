//! Tauri build step: checks the configuration and declares the application's commands, so
//! that each one needs an explicit permission (`capabilities/main.json`).

#![forbid(unsafe_code)]

const COMMANDS: &[&str] = &[
    "set_language",
    "app_status",
    "list_vaults",
    "select_vault",
    "lock_all",
    "erase_vault",
    "create_vault",
    "unlock",
    "unlock_fingerprint",
    "enroll_fingerprint",
    "lock",
    "list_secrets",
    "reveal_field",
    "copy_field",
    "open_site",
    "create_login",
    "profile_card",
    "copy_profile",
    "totp_code",
    "totp_copy",
    "totp_add",
    "totp_qr",
    "totp_export",
    "totp_qr_set",
    "totp_qr_create",
    "totp_qr_cancel",
    "folder_trees",
    "create_folder",
    "move_secret",
    "transfer_preview",
    "transfer_secrets",
    "enrol_start",
    "invitation_take",
    "invitation_server",
    "enrol_wait",
    "enrol_finish",
    "enrol_cancel",
    "server_sync",
    "device_code",
    "org_overview",
    "org_create",
    "org_confirm",
    "org_management",
    "org_find",
    "org_set_kind",
    "org_remove_expired",
    "org_propose",
    "org_respond",
    "org_proceed",
    "autofill_request",
    "autofill_fill",
    "list_app_links",
    "remove_app_link",
    "autofill_cancel",
    "autofill_state",
    "autofill_settings",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .unwrap_or_else(|e| {
        // A build script reports its failure by panicking; there is no secret here.
        #[allow(clippy::panic)]
        {
            panic!("tauri build: {e:#}")
        }
    });
}
