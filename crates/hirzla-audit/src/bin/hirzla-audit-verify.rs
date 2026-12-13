//! `hirzla-audit-verify`: independent verification of a Hirzla audit log
//! (`docs/evenements.md` § 6).
//!
//! It needs only the log file and the keeper's verifying key, compared out of band. It opens
//! no network connection and writes nothing but its standard outputs.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use hirzla_audit::export::{cef, json, syslog};
use hirzla_audit::field::{EntryHash, KeyFingerprint, LockerId};
use hirzla_audit::{
    encode_file, redact, verify_file, Checkpoint, Error, Keeper, KnownHead, Record, Scope,
    VerifyOptions,
};
use hirzla_crypto::sign::{VerifyingKey, VERIFYING_KEY_LEN};

/// The catalog of the verifier (ADR 0096), French first. The exports, the exit codes and the
/// options never change with the language.
static CATALOG: hirzla_i18n::Catalog = hirzla_i18n::catalog!("../../locales");

fn tr(key: &str) -> String {
    CATALOG.t(key)
}

fn trf(key: &str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
    CATALOG.fmt(key, args)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Json,
    Cef,
    Syslog,
    Native,
}

struct Args {
    key: PathBuf,
    keeper: Keeper,
    known_checkpoints: Vec<PathBuf>,
    known_heads: Vec<KnownHead>,
    lockers: Vec<LockerId>,
    export: Option<Format>,
    syslog_host: String,
    log: PathBuf,
}

enum Failure {
    Usage(String),
    Invalid(Error),
}

/// A usage or read error, by the key of its message.
fn usage(key: &str) -> Failure {
    Failure::Usage(tr(key))
}

fn decode_hex(s: &str) -> Option<Vec<u8>> {
    let s: String = s.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

/// Raw bytes of `expected` length, or hexadecimal text.
fn read_binary_or_hex(path: &PathBuf, expected: Option<usize>) -> Result<Vec<u8>, Failure> {
    let bytes = std::fs::read(path).map_err(|_| usage("usage.unreadable_file"))?;
    if expected.is_some_and(|n| bytes.len() == n) {
        return Ok(bytes);
    }
    if let Some(decoded) = std::str::from_utf8(&bytes).ok().and_then(decode_hex) {
        return Ok(decoded);
    }
    Ok(bytes)
}

fn parse_args(raw: Vec<OsString>) -> Result<Args, Failure> {
    let mut key = None;
    let mut keeper = Keeper::Server;
    let mut known_checkpoints = Vec::new();
    let mut known_heads = Vec::new();
    let mut lockers = Vec::new();
    let mut export = None;
    let mut syslog_host = "-".to_owned();
    let mut log = None;
    let mut it = raw.into_iter();
    while let Some(arg) = it.next() {
        let Some(a) = arg.to_str() else {
            if log.replace(PathBuf::from(arg)).is_some() {
                return Err(usage("usage.one_log"));
            }
            continue;
        };
        let mut value = || it.next().ok_or_else(|| usage("usage.missing_value"));
        match a {
            "-h" | "--help" => return Err(Failure::Usage(String::new())),
            "--key" => key = Some(PathBuf::from(value()?)),
            "--keeper" => {
                keeper = match value()?.to_str() {
                    Some("server") => Keeper::Server,
                    Some("device") => Keeper::Device,
                    _ => return Err(usage("usage.keeper")),
                }
            }
            "--known-checkpoint" => known_checkpoints.push(PathBuf::from(value()?)),
            "--known-head" => {
                let v = value()?;
                let parsed = v.to_str().and_then(|s| {
                    let (seq, hex) = s.split_once(':')?;
                    let head: [u8; 32] = decode_hex(hex)?.try_into().ok()?;
                    Some(KnownHead {
                        seq: seq.parse().ok()?,
                        head: EntryHash::from_bytes(head),
                    })
                });
                known_heads.push(parsed.ok_or_else(|| usage("usage.known_head"))?);
            }
            "--scope-locker" => {
                let v = value()?;
                let id: [u8; 16] = v
                    .to_str()
                    .and_then(decode_hex)
                    .and_then(|b| b.try_into().ok())
                    .ok_or_else(|| usage("usage.scope_locker"))?;
                lockers.push(LockerId::from_bytes(id));
            }
            "--export" => {
                export = Some(match value()?.to_str() {
                    Some("json") => Format::Json,
                    Some("cef") => Format::Cef,
                    Some("syslog") => Format::Syslog,
                    Some("native") => Format::Native,
                    _ => return Err(usage("usage.export")),
                })
            }
            "--syslog-host" => {
                syslog_host = value()?
                    .into_string()
                    .map_err(|_| usage("usage.syslog_ascii"))?;
            }
            s if s.starts_with('-') => return Err(usage("usage.unknown_option")),
            _ => {
                if log.replace(PathBuf::from(arg)).is_some() {
                    return Err(usage("usage.one_log"));
                }
            }
        }
    }
    Ok(Args {
        key: key.ok_or_else(|| usage("usage.key_required"))?,
        keeper,
        known_checkpoints,
        known_heads,
        lockers,
        export,
        syslog_host,
        log: log.ok_or_else(|| usage("usage.missing_log"))?,
    })
}

/// A checkpoint kept outside the log: bare (field « cbor » of the JSON export) or as the
/// record written by `hirzlad admin point-de-controle`.
fn known_checkpoint(bytes: &[u8]) -> Result<Checkpoint, Error> {
    match Checkpoint::from_bytes(bytes) {
        Ok(cp) => Ok(cp),
        Err(bare) => match Record::from_bytes(bytes) {
            Ok(Record::Checkpoint(cp)) => Ok(cp),
            _ => Err(bare),
        },
    }
}

fn run(args: &Args) -> Result<(), Failure> {
    let key_bytes = read_binary_or_hex(&args.key, Some(VERIFYING_KEY_LEN))?;
    let key = VerifyingKey::from_bytes(&key_bytes).map_err(|_| usage("usage.invalid_key"))?;
    let mut known = args.known_heads.clone();
    for path in &args.known_checkpoints {
        let bytes = read_binary_or_hex(path, None)?;
        let cp = known_checkpoint(&bytes).map_err(Failure::Invalid)?;
        known.push(KnownHead::from_checkpoint(&cp, &key, args.keeper).map_err(Failure::Invalid)?);
    }
    let log = std::fs::read(&args.log).map_err(|_| usage("usage.unreadable_log"))?;
    let options = VerifyOptions {
        key: &key,
        keeper: args.keeper,
        known: &known,
        allow_uncovered: false,
    };
    let (parsed, report) = verify_file(&log, &options).map_err(Failure::Invalid)?;

    let partial = match report.anchor {
        Some(seq) => trf("summary.partial", &[("seq", &seq)]),
        None => String::new(),
    };
    let summary = trf(
        "summary",
        &[
            ("log", &report.log_id),
            // A fixed word of the log format (`server`, `device`), not translated.
            ("keeper", &report.keeper.name()),
            ("fingerprint", &KeyFingerprint::of(&key)),
            ("first", &report.first_seq),
            ("last", &report.last_seq),
            ("visible", &report.entries),
            ("elided", &report.elided),
            ("checkpoints", &report.checkpoints),
            ("last_checkpoint", &report.last_checkpoint),
            ("head", &report.head),
            (
                "known_checked",
                &(known.len() as u64 - report.known_unchecked),
            ),
            ("known_unchecked", &report.known_unchecked),
            ("regressions", &report.time_regressions),
        ],
    ) + &partial;

    let Some(format) = args.export else {
        let mut out = std::io::stdout().lock();
        out.write_all(summary.as_bytes())
            .map_err(|_| usage("usage.write_failed"))?;
        return Ok(());
    };
    eprint!("{summary}");
    let records = if args.lockers.is_empty() {
        parsed.records
    } else {
        redact(&parsed.records, &Scope::Lockers(args.lockers.clone())).map_err(Failure::Invalid)?
    };
    let log_id = parsed.header.log_id;
    let mut out: Vec<u8> = Vec::new();
    match format {
        Format::Native => {
            out = encode_file(parsed.header, &records).map_err(Failure::Invalid)?;
        }
        Format::Json => {
            for r in &records {
                out.extend_from_slice(
                    json::record_line(&log_id, r)
                        .map_err(Failure::Invalid)?
                        .as_bytes(),
                );
            }
        }
        Format::Cef => {
            for r in &records {
                let line = match r {
                    Record::Entry(e) => cef::entry(e).map_err(Failure::Invalid)?,
                    Record::Checkpoint(c) => cef::checkpoint(c),
                    Record::Elided(_) => continue,
                };
                out.extend_from_slice(line.as_bytes());
                out.push(b'\n');
            }
        }
        Format::Syslog => {
            let config = syslog::SyslogConfig::new(
                13,
                &args.syslog_host,
                "hirzla-audit",
                "-",
                syslog::DEFAULT_SD_ID,
            )
            .map_err(|_| usage("usage.syslog_host"))?;
            for r in &records {
                let msg = match r {
                    Record::Entry(e) => syslog::entry(&config, e).map_err(Failure::Invalid)?,
                    Record::Checkpoint(c) => syslog::checkpoint(&config, c),
                    Record::Elided(_) => continue,
                };
                out.extend_from_slice(&syslog::frame(&msg));
            }
        }
    }
    std::io::stdout()
        .lock()
        .write_all(&out)
        .map_err(|_| usage("usage.write_failed"))
}

/// The message for a refusal, in the current language. Sequence numbers locate the fault;
/// nothing else is shown.
fn explain(e: Error) -> String {
    let at = |key: &str, seq: u64| trf(key, &[("seq", &seq)]);
    match e {
        Error::Truncated => tr("invalid.truncated"),
        Error::Malformed | Error::NonCanonical | Error::Limit | Error::Encoding => {
            tr("invalid.malformed")
        }
        Error::UnsupportedVersion => tr("invalid.unsupported"),
        Error::WrongLog => tr("invalid.wrong_log"),
        Error::BrokenChain(s) => at("invalid.broken_chain", s),
        Error::MisplacedEvent(s) => at("invalid.misplaced", s),
        Error::CheckpointMismatch(s) => at("invalid.checkpoint_mismatch", s),
        Error::BadSignature(s) => at("invalid.bad_signature", s),
        Error::NoCheckpoint => tr("invalid.no_checkpoint"),
        Error::EmptyLog => tr("invalid.empty"),
        Error::Uncovered(s) => at("invalid.uncovered", s),
        Error::KnownCheckpointMissing(s) => at("invalid.known_missing", s),
        _ => tr("invalid.unknown"),
    }
}

fn main() -> ExitCode {
    hirzla_i18n::set_current(hirzla_i18n::Locale::for_command_line());
    let raw: Vec<OsString> = std::env::args_os().skip(1).collect();
    let result = parse_args(raw).and_then(|args| run(&args));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Usage(msg)) if msg.is_empty() => {
            let _ = writeln!(std::io::stdout().lock(), "{}", tr("usage"));
            ExitCode::SUCCESS
        }
        Err(Failure::Usage(msg)) => {
            eprintln!("{}\n\n{}", trf("error", &[("message", &msg)]), tr("usage"));
            ExitCode::from(2)
        }
        Err(Failure::Invalid(e)) => {
            eprintln!("{}", trf("invalid_log", &[("reason", &explain(e))]));
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use hirzla_i18n::Locale;

    const SOURCE: &str = include_str!("hirzla-audit-verify.rs");

    /// The quoted words of this file shaped like a key: dotted lowercase words, or a key
    /// without a dot that the catalog holds.
    fn literal_keys() -> Vec<String> {
        let fr = CATALOG.keys();
        let prefixes: Vec<&str> = fr.iter().filter_map(|k| k.split('.').next()).collect();
        let mut keys = Vec::new();
        for (i, _) in SOURCE.match_indices('"') {
            let rest = &SOURCE[i + 1..];
            let len = rest
                .find(|c: char| !(c.is_ascii_lowercase() || c == '_' || c == '.'))
                .unwrap_or(rest.len());
            let part = &rest[..len];
            if !rest[len..].starts_with('"') || part.split('.').any(str::is_empty) {
                continue;
            }
            let first = part.split('.').next().unwrap_or("");
            if (part.contains('.') || fr.contains(&part)) && prefixes.contains(&first) {
                keys.push(part.to_owned());
            }
        }
        keys
    }

    #[test]
    fn catalog_is_complete() {
        assert_eq!(CATALOG.check(), Vec::<String>::new());
    }

    #[test]
    fn every_used_key_exists_and_every_key_is_used() {
        let fr = CATALOG.keys();
        let used = literal_keys();
        for k in &used {
            assert!(
                fr.contains(&k.as_str()),
                "key used but absent from fr.json: {k}"
            );
        }
        for k in fr {
            assert!(
                used.iter().any(|u| u == k),
                "key of fr.json never used: {k}"
            );
        }
    }

    #[test]
    fn refusals_name_the_sequence_in_every_language() {
        for l in Locale::ALL {
            let text = CATALOG.fmt_in(l, "invalid.broken_chain", &[("seq", &6)]);
            assert!(text.contains('6'), "{l:?}: {text}");
        }
        assert_eq!(
            CATALOG.fmt_in(Locale::En, "invalid_log", &[("reason", &"no checkpoint")]),
            "Invalid log: no checkpoint."
        );
    }
}
