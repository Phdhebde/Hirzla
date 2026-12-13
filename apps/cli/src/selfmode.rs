//! Commands of the Self mode (local API version 5, `docs/api-locale.md` § 16): KeePass
//! import, version history, password change, settings, recovery kit.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use hirzla_core::client::Client;
use hirzla_core::proto::{ApiValue, ErrorReply, MAX_PASSWORD};
use hirzla_core::selfmode::proto::{
    ImportReport, SelfCode, SelfReply, SelfRequest, SettingsArgs, VersionInfo,
};
use hirzla_vault::MAX_SHARE_FILE;
use zeroize::Zeroizing;

use crate::{
    client_message, field_by_name, hex, refusal_message, resolve, resolve_in, say, term, Session,
};

/// Shortest master password accepted by the command line for a new password.
const MIN_NEW_PASSWORD: usize = 12;

fn self_message(code: SelfCode, retry_after_s: Option<u64>) -> String {
    match code {
        SelfCode::General(code) => refusal_message(&ErrorReply {
            code,
            retry_after_s,
            versions: Vec::new(),
            detail: retry_after_s,
        }),
        SelfCode::ImportUnsupported => tr!("self.import_unsupported"),
        SelfCode::ImportKeyRejected => tr!("self.import_key_rejected"),
        SelfCode::ImportMalformed => tr!("self.import_malformed"),
    }
}

/// Sends one Self-mode request; an old core answers `UnsupportedVersion`.
pub fn call(client: &mut Client, request: &SelfRequest) -> Result<SelfReply, String> {
    match client.call_self(request) {
        Ok(Ok(r)) => Ok(r),
        Ok(Err((code, retry))) => Err(self_message(code, retry)),
        Err(e) => Err(client_message(&e)),
    }
}

fn unexpected() -> String {
    tr!("client.protocol")
}

fn new_password(prompt: &str) -> Result<Zeroizing<String>, String> {
    let p = term::read_secret(prompt, true, MAX_PASSWORD)?;
    if term::interactive() && p.chars().count() < MIN_NEW_PASSWORD {
        return Err(tr!("self.password_short", min = MIN_NEW_PASSWORD));
    }
    Ok(p)
}

fn report_lines(r: &ImportReport) -> Vec<String> {
    let mut lines = vec![trn!("self.imported", r.imported)];
    let notes = [
        (r.empty, trn!("self.import_empty", r.empty)),
        (r.recycled, trn!("self.import_recycled", r.recycled)),
        (r.refused, trn!("self.import_refused", r.refused)),
        (
            r.attachments,
            trn!("self.import_attachments", r.attachments),
        ),
        (r.history, trn!("self.import_history", r.history)),
        (r.totp, trn!("self.import_totp", r.totp)),
        (
            r.custom_skipped,
            trn!("self.import_custom", r.custom_skipped),
        ),
    ];
    for (n, text) in notes {
        if n > 0 {
            lines.push(format!("  {text}"));
        }
    }
    lines
}

/// `import-kdbx FICHIER [--fichier-cle FICHIER]`.
pub fn import_kdbx(session: &Session, file: &Path, key_file: Option<&Path>) -> Result<(), String> {
    // The core reads both files itself: only their absolute paths travel.
    let absolute = |f: &Path, missing: String| -> Result<String, String> {
        let path = std::fs::canonicalize(f).map_err(|_| missing)?;
        path.to_str()
            .map(str::to_owned)
            .ok_or_else(|| tr!("export.not_utf8"))
    };
    let path = absolute(file, tr!("export.no_file"))?;
    let key_file = key_file
        .map(|k| absolute(k, tr!("self.no_key_file")))
        .transpose()?;
    let mut c = session.connect(false)?;
    let password = if key_file.is_some() {
        term::read_optional_secret(&tr!("prompt.kdbx_optional"), MAX_PASSWORD)?
    } else {
        term::read_secret(&tr!("prompt.kdbx"), false, MAX_PASSWORD)?
    };
    eprintln!("{}", tr!("self.decrypting"));
    let SelfReply::Imported(r) = call(
        &mut c,
        &SelfRequest::ImportKdbx {
            path,
            password,
            locker: None,
            key_file,
        },
    )?
    else {
        return Err(unexpected());
    };
    for l in report_lines(&r) {
        say(&l);
    }
    Ok(())
}

pub(crate) fn date(wall_ms: u64) -> String {
    // Days since 1970-01-01 to a civil date (proleptic Gregorian), UTC.
    let secs = wall_ms / 1000;
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let (h, m) = ((secs % 86_400) / 3600, (secs % 3600) / 60);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(mo <= 2);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{m:02} UTC")
}

fn field_label(n: u64) -> String {
    match n {
        1 => tr!("field.title"),
        2 => tr!("field.notes"),
        3 => tr!("field.favorite"),
        10 => tr!("field.username"),
        11 => tr!("field.password"),
        12 => "TOTP".into(),
        20 => tr!("field.ssh_private"),
        21 => tr!("field.ssh_public"),
        22 => tr!("field.ssh_passphrase"),
        50 => tr!("field.host"),
        51 => tr!("field.port"),
        52 => tr!("field.domain"),
        53 => tr!("field.ssh_key"),
        54 => tr!("field.jump"),
        55 => tr!("field.host_fingerprint"),
        _ => tr!("field.another"),
    }
}

fn history_of(
    c: &mut Client,
    name: Option<&str>,
    id: Option<&str>,
) -> Result<(hirzla_core::proto::ListEntry, Vec<VersionInfo>), String> {
    let entry = resolve(c, name, id)?;
    let SelfReply::History(v) = call(
        c,
        &SelfRequest::History {
            locker: entry.locker,
            secret: entry.id,
        },
    )?
    else {
        return Err(unexpected());
    };
    Ok((entry, v))
}

/// `history NOM | --id ID`.
pub fn history(session: &Session, name: Option<&str>, id: Option<&str>) -> Result<(), String> {
    let mut c = session.connect(false)?;
    let (_, versions) = history_of(&mut c, name, id)?;
    let mut out = std::io::stdout();
    for (i, v) in versions.iter().enumerate() {
        let state = match v.state {
            1 => format!(" ({})", tr!("main.in_trash")),
            2 => format!(" ({})", tr!("self.purged")),
            _ => String::new(),
        };
        let changed: Vec<String> = v.changed.iter().map(|f| field_label(*f)).collect();
        let current = if i == 0 {
            format!("  ← {}", tr!("self.current"))
        } else {
            String::new()
        };
        let _ = writeln!(
            out,
            "{:>3}  {}  {}{}  {}{}",
            i + 1,
            date(v.wall_ms),
            v.title.as_str(),
            state,
            tr!(
                "self.changed",
                fields = if changed.is_empty() {
                    tr!("self.changed_state")
                } else {
                    changed.join(", ")
                }
            ),
            current
        );
    }
    Ok(())
}

/// `restore NOM | --id ID [--version N] [--champ C --stdout]`: out of the trash, back to
/// version N, or one field of version N.
pub fn restore(
    session: &Session,
    name: Option<&str>,
    id: Option<&str>,
    version: Option<usize>,
) -> Result<(), String> {
    let mut c = session.connect(false)?;
    match version {
        None => {
            // A secret to take out of the trash is looked for there too.
            let entry = resolve_in(&mut c, name, id, true)?;
            call(
                &mut c,
                &SelfRequest::RestoreSecret {
                    locker: entry.locker,
                    secret: entry.id,
                },
            )?;
            say(&tr!("self.restored"));
        }
        Some(n) => {
            let (entry, versions) = history_of(&mut c, name, id)?;
            let v = n
                .checked_sub(1)
                .and_then(|i| versions.get(i))
                .ok_or_else(|| tr!("self.no_version"))?;
            call(
                &mut c,
                &SelfRequest::RestoreVersion {
                    locker: entry.locker,
                    secret: entry.id,
                    version: v.op_id,
                },
            )?;
            say(&tr!("self.version_restored", n = n));
        }
    }
    Ok(())
}

/// `history NOM --version N --champ C`: one field of an earlier version.
pub fn read_version(
    session: &Session,
    name: Option<&str>,
    id: Option<&str>,
    version: usize,
    field: &str,
    stdout: bool,
) -> Result<(), String> {
    let field = field_by_name(field)?;
    let mut c = session.connect(false)?;
    let (entry, versions) = history_of(&mut c, name, id)?;
    let v = version
        .checked_sub(1)
        .and_then(|i| versions.get(i))
        .ok_or_else(|| tr!("self.no_version"))?;
    let SelfReply::Value(value) = call(
        &mut c,
        &SelfRequest::ReadVersion {
            locker: entry.locker,
            secret: entry.id,
            version: v.op_id,
            field,
        },
    )?
    else {
        return Err(unexpected());
    };
    let text = match value {
        ApiValue::Text(t) => t,
        ApiValue::Bool(b) => Zeroizing::new(if b { "oui" } else { "non" }.to_owned()),
    };
    let clear_s = crate::status(&mut c)?.clipboard_clear_s;
    crate::deliver(&text, stdout, clear_s)
}

/// `passwd`.
pub fn change_password(session: &Session) -> Result<(), String> {
    let mut c = session.connect(false)?;
    let current = term::read_secret(&tr!("prompt.current_master"), false, MAX_PASSWORD)?;
    let new = new_password(&tr!("prompt.new_master"))?;
    call(&mut c, &SelfRequest::ChangePassword { current, new })?;
    say(&tr!("self.password_changed"));
    Ok(())
}

fn yes_no(v: &str, what: &str) -> Result<bool, String> {
    match v {
        "oui" | "yes" | "1" => Ok(true),
        "non" | "no" | "0" => Ok(false),
        _ => Err(tr!("self.yes_no", option = what)),
    }
}

/// Changes asked to the settings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SettingsChange {
    pub auto_lock_s: Option<u64>,
    pub clipboard_clear_s: Option<u64>,
    pub lock_on_sleep: Option<String>,
    pub lock_on_session_lock: Option<String>,
}

/// `settings [--verrouillage S] [--presse-papiers S] [--veille oui|non] [--session oui|non]`.
pub fn settings(session: &Session, change: &SettingsChange) -> Result<(), String> {
    let mut c = session.connect(false)?;
    let SelfReply::Settings(mut s) = call(&mut c, &SelfRequest::GetSettings)? else {
        return Err(unexpected());
    };
    if change != &SettingsChange::default() {
        s = SettingsArgs {
            auto_lock_s: change.auto_lock_s.unwrap_or(s.auto_lock_s),
            clipboard_clear_s: change.clipboard_clear_s.unwrap_or(s.clipboard_clear_s),
            lock_on_sleep: change
                .lock_on_sleep
                .as_deref()
                .map(|v| yes_no(v, "--veille"))
                .transpose()?
                .unwrap_or(s.lock_on_sleep),
            lock_on_session_lock: change
                .lock_on_session_lock
                .as_deref()
                .map(|v| yes_no(v, "--session"))
                .transpose()?
                .unwrap_or(s.lock_on_session_lock),
        };
        call(&mut c, &SelfRequest::SetSettings(s)).map_err(|e| {
            if e == tr!("refusal.invalid_input") {
                tr!("self.settings_refused")
            } else {
                e
            }
        })?;
        say(&tr!("self.settings_saved"));
    }
    let on = |b: bool| if b { tr!("word.yes") } else { tr!("word.no") };
    say(&tr!(
        "self.settings",
        lock = s.auto_lock_s,
        clear = s.clipboard_clear_s,
        sleep = on(s.lock_on_sleep),
        session = on(s.lock_on_session_lock)
    ));
    Ok(())
}

/// Writes a new file, private to the user, refusing to replace one.
fn write_private(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts
        .open(path)
        .map_err(|_| tr!("self.cannot_create", path = path.display()))?;
    f.write_all(bytes)
        .and_then(|()| f.sync_all())
        .map_err(|_| tr!("self.cannot_write", path = path.display()))
}

/// Reads a share file (at most 16 Kio) into an erasing buffer.
fn read_share(path: &Path) -> Result<Zeroizing<Vec<u8>>, String> {
    let f =
        std::fs::File::open(path).map_err(|_| tr!("self.cannot_read", path = path.display()))?;
    let mut bytes = Zeroizing::new(Vec::with_capacity(MAX_SHARE_FILE + 1));
    f.take(MAX_SHARE_FILE as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| tr!("self.cannot_read", path = path.display()))?;
    if bytes.len() > MAX_SHARE_FILE {
        return Err(tr!("self.not_a_share", path = path.display()));
    }
    Ok(bytes)
}

/// What `recovery` does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recovery {
    Status,
    Create {
        threshold: u8,
        count: u8,
        dir: PathBuf,
    },
    Unlock {
        files: Vec<PathBuf>,
    },
    Remove,
}

/// `recovery status | create T N DOSSIER | unlock PART… | remove`.
pub fn recovery(session: &Session, what: &Recovery) -> Result<(), String> {
    match what {
        Recovery::Status => {
            let mut c = session.connect(false)?;
            match call(&mut c, &SelfRequest::RecoveryStatus)? {
                SelfReply::RecoveryStatus(None) => say(&tr!("self.no_kit")),
                SelfReply::RecoveryStatus(Some(i)) => say(&tr!(
                    "self.kit_status",
                    id = hex(&i.kit_id[..4]),
                    threshold = i.threshold,
                    count = i.count
                )),
                _ => return Err(unexpected()),
            }
            Ok(())
        }
        Recovery::Create {
            threshold,
            count,
            dir,
        } => {
            if !dir.is_dir() {
                return Err(tr!("self.not_a_dir", path = dir.display()));
            }
            let mut c = session.connect(false)?;
            let SelfReply::RecoveryKit { kit_id, shares } = call(
                &mut c,
                &SelfRequest::RecoveryCreate {
                    threshold: *threshold,
                    count: *count,
                },
            )?
            else {
                return Err(unexpected());
            };
            let tag = hex(&kit_id[..4]);
            for (i, share) in shares.iter().enumerate() {
                let path = dir.join(format!("hirzla-part-{tag}-{}.hirzla-part", i + 1));
                write_private(&path, share)?;
                say(&path.display().to_string());
            }
            say(&tr!(
                "self.kit_created",
                id = tag,
                threshold = threshold,
                count = count
            ));
            Ok(())
        }
        Recovery::Unlock { files } => {
            let shares = files
                .iter()
                .map(|f| read_share(f))
                .collect::<Result<Vec<_>, _>>()?;
            let mut c = session.connect(true)?;
            let new_password = new_password(&tr!("prompt.new_master"))?;
            call(
                &mut c,
                &SelfRequest::RecoveryUnlock {
                    shares,
                    new_password,
                },
            )?;
            say(&tr!("self.recovery_unlocked"));
            Ok(())
        }
        Recovery::Remove => {
            let mut c = session.connect(false)?;
            call(&mut c, &SelfRequest::RecoveryRemove)?;
            say(&tr!("self.kit_removed"));
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hirzla_core::proto::ErrorCode;

    #[test]
    fn dates_are_civil_utc() {
        assert_eq!(date(0), "1970-01-01 00:00 UTC");
        assert_eq!(date(951_782_400_000), "2000-02-29 00:00 UTC");
        assert_eq!(date(1_763_208_000_000 + 3_660_000), "2025-11-15 13:01 UTC");
    }

    #[test]
    fn messages_name_no_secret() {
        for c in [
            SelfCode::ImportUnsupported,
            SelfCode::ImportKeyRejected,
            SelfCode::ImportMalformed,
        ] {
            assert!(!self_message(c, None).is_empty());
        }
        assert!(self_message(SelfCode::General(ErrorCode::Throttled), Some(4)).contains('4'));
    }
}
