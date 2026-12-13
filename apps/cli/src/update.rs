//! `hirzla mise-a-jour verifier|appliquer FICHIER` (ADR 0043, `docs/livraison.md` § 8):
//! offline update packages. Neither the network nor the core is involved.

use std::path::{Path, PathBuf};

use hirzla_core::release::update::{
    apply_package, check_applicable, installed_version, verify_package,
};
use hirzla_core::release::{
    current_platform, Manifest, PublisherKeys, ReleaseError, DELIVERY_BUILD,
};

use crate::args::UpdateCommand;
use crate::say;

fn message(e: ReleaseError) -> String {
    match e {
        ReleaseError::Io => tr!("update.io"),
        ReleaseError::Malformed => tr!("update.malformed"),
        ReleaseError::Signature => tr!("update.signature"),
        ReleaseError::NoPublisherKey => tr!("update.no_key"),
        ReleaseError::BadPublisherKey => tr!("update.bad_key"),
        ReleaseError::FileName => tr!("update.file_name"),
        ReleaseError::TooLarge => tr!("update.too_large"),
        ReleaseError::Content => tr!("update.content"),
        ReleaseError::Platform => tr!("update.platform"),
        ReleaseError::NotNewer => tr!("update.not_newer"),
        ReleaseError::Inconsistent => tr!("update.inconsistent"),
        ReleaseError::AppBundle => tr!("update.app_bundle"),
        // Release notices only (ADR 0094): never returned for a package.
        ReleaseError::Expired => tr!("update.expired"),
        ReleaseError::Replayed => tr!("update.replayed"),
        ReleaseError::Internal => tr!("update.internal"),
    }
}

fn keys(key: Option<&PathBuf>) -> Result<PublisherKeys, String> {
    match key {
        Some(_) if DELIVERY_BUILD => Err(tr!("update.key_in_delivery")),
        Some(path) => PublisherKeys::from_file(path).map_err(message),
        None => PublisherKeys::compiled().map_err(message),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn describe(m: &Manifest) {
    say(&tr!("update.version", version = m.version));
    say(&tr!("update.system", platform = m.platform));
    say(&tr!("update.files"));
    for f in &m.files {
        say(&tr!(
            "update.file",
            name = f.name,
            size = f.size,
            sha = hex(&f.sha384)
        ));
    }
}

fn install_dir(dir: Option<&PathBuf>) -> Result<PathBuf, String> {
    match dir {
        Some(d) => Ok(d.clone()),
        // Through a symbolic link (Homebrew), the installation is where the link points.
        None => std::env::current_exe()
            .ok()
            .and_then(|p| std::fs::canonicalize(&p).ok().or(Some(p)))
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .ok_or_else(|| tr!("update.no_dir")),
    }
}

pub fn run(command: &UpdateCommand) -> Result<(), String> {
    match command {
        UpdateCommand::Verify { file, key } => {
            let keys = keys(key.as_ref())?;
            let m = verify_package(file, &keys).map_err(message)?;
            say(&tr!("update.authentic"));
            describe(&m);
            let installed = installed_version(&install_dir(None)?);
            match check_applicable(&m, &current_platform(), installed) {
                Ok(()) => say(&tr!("update.applicable", installed = installed)),
                Err(e) => say(&tr!("update.not_applicable", reason = message(e))),
            }
            Ok(())
        }
        UpdateCommand::Apply { file, dir, key } => {
            let keys = keys(key.as_ref())?;
            let dir = install_dir(dir.as_ref())?;
            let m = apply_package(file, &keys, &dir, &current_platform()).map_err(message)?;
            say(&tr!(
                "update.installed",
                version = m.version,
                dir = dir.display()
            ));
            Ok(())
        }
    }
}
