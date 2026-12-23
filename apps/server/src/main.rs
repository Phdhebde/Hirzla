//! `hirzlad` — the blind server. It relays, orders and stores encrypted operations,
//! serves the key directory and keeps the audit log. It never holds a secret key
//! that could decrypt a user secret.
//!
//! ```text
//! hirzlad init  --data DIR --threshold T --shares N --shares-out DIR
//! hirzlad invitation --data DIR --address hirzla://HOST[:PORT] --ca PEM [--v1]
//! hirzlad serve --data DIR --listen ADDR --cert PEM --key PEM
//!               --admin-listen ADDR --admin-cert PEM --admin-key PEM --admin-client-ca PEM
//!               [--max-connections N] [--max-per-source N] [--auth-timeout SECONDS]
//!               [--admin-max-connections N] [--admin-max-per-source N]
//!               [--late-retention-days DAYS] [--audit-file-max-mib N]
//! hirzlad admin etat|desceller|creer-compte|casier-de-politique|point-de-controle|arreter OPTIONS
//! ```
//!
//! One self-contained binary: no runtime dependency, no configuration service, no outbound
//! connection. `serve` starts sealed; custodians hand their shares over the administration
//! port until the quorum unseals the root key.

#![forbid(unsafe_code)]

mod admin;
mod i18n;

use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::net::SocketAddr;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use hirzla_server::audit::AuditFileMax;
use hirzla_server::core::LateRetention;
use hirzla_server::net::{self, Config, Limits};
use hirzla_server::seal::ShamirSeal;
use hirzla_server::store::{SealHeader, Store};
use hirzla_server::{tls, ConfigDetail, ServerError};
use hirzla_sync::text::{fingerprint, Invitation};

use hirzla_crypto::util::to_hex;
use i18n::{error_text, tr, trf};

fn options(args: &[String]) -> Result<BTreeMap<String, String>, ServerError> {
    let mut m = BTreeMap::new();
    let mut it = args.iter();
    while let Some(k) = it.next() {
        let Some(name) = k.strip_prefix("--") else {
            return Err(ServerError::Config(ConfigDetail::UnexpectedArgument));
        };
        let v = it
            .next()
            .ok_or(ServerError::Config(ConfigDetail::MissingValue))?;
        if m.insert(name.to_owned(), v.clone()).is_some() {
            return Err(ServerError::Config(ConfigDetail::RepeatedOption));
        }
    }
    Ok(m)
}

fn get<'a>(o: &'a BTreeMap<String, String>, k: &'static str) -> Result<&'a str, ServerError> {
    o.get(k)
        .map(String::as_str)
        .ok_or(ServerError::Config(ConfigDetail::MissingOption))
}

fn write_private(path: &Path, bytes: &[u8]) -> Result<(), ServerError> {
    let mut o = OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    let mut f = o.open(path)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    Ok(())
}

fn init(o: &BTreeMap<String, String>) -> Result<(), ServerError> {
    let dir = PathBuf::from(get(o, "data")?);
    let out = PathBuf::from(get(o, "shares-out")?);
    let threshold: u8 = get(o, "threshold")?
        .parse()
        .map_err(|_| ServerError::Config(ConfigDetail::Threshold))?;
    let count: u8 = get(o, "shares")?
        .parse()
        .map_err(|_| ServerError::Config(ConfigDetail::Shares))?;
    let setup = ShamirSeal::generate(threshold, count)?;
    let header = Store::init(&dir, &setup.seal, Some(setup.dealer.clone()))?;
    std::fs::create_dir_all(&out)?;
    for s in &setup.shares {
        write_private(&out.join(format!("share-{}.bin", s.index())), s.as_bytes())?;
    }
    // The first three lines are fixed words and values, the same in every language.
    report(&format!(
        "server_id {}\nserver_key_fingerprint {}\nfingerprint {}\n{}",
        to_hex(&header.server_id),
        to_hex(&hirzla_crypto::util::sha384(header.server_key.as_bytes())),
        fingerprint(header.server_key.as_bytes()),
        trf(
            "init.shares",
            &[
                ("count", &count),
                ("threshold", &threshold),
                ("dir", &out.display()),
            ]
        )
    ));
    Ok(())
}

/// Writes the invitation link (`sync-protocol.md` § 11.10, ADR 0046, ADR 0086) on standard
/// output: the address, the site CA and the fingerprint of the server key, read from the clear
/// header of the data directory without unsealing it; version 2 with the registered policy
/// locker, version 1 without one or with `--v1`.
fn invitation(o: &BTreeMap<String, String>, v1: bool) -> Result<(), ServerError> {
    let header = SealHeader::read(Path::new(get(o, "data")?))?;
    let address = get(o, "address")?;
    let ok = address
        .strip_prefix("hirzla://")
        .is_some_and(|h| !h.is_empty() && !h.contains(['/', '@', '?', '#']));
    if !ok {
        return Err(ServerError::Config(ConfigDetail::Address));
    }
    let ca = Path::new(get(o, "ca")?);
    tls::load_certs(ca)?;
    let roots = std::fs::read(ca)?;
    let link = Invitation {
        address: address.to_owned(),
        roots,
        fingerprint: fingerprint(header.server_key.as_bytes()),
        policy_locker: if v1 { None } else { header.policy_locker },
    }
    .encode()
    .map_err(|_| ServerError::Config(ConfigDetail::CaTooLarge))?;
    writeln!(std::io::stdout().lock(), "{link}")?;
    Ok(())
}

fn addr(o: &BTreeMap<String, String>, k: &'static str) -> Result<SocketAddr, ServerError> {
    // Addresses only: a name would need a resolver, that is an outbound request.
    get(o, k)?
        .parse()
        .map_err(|_| ServerError::Config(ConfigDetail::IpAddress))
}

/// Options of `serve`. Any other is refused: a mistyped bound must not be ignored.
const SERVE_OPTIONS: &[&str] = &[
    "data",
    "listen",
    "cert",
    "key",
    "admin-listen",
    "admin-cert",
    "admin-key",
    "admin-client-ca",
    "max-connections",
    "max-per-source",
    "auth-timeout",
    "admin-max-connections",
    "admin-max-per-source",
    "late-retention-days",
    "audit-file-max-mib",
];

/// Highest connection ceiling accepted on the command line: one thread per connection.
const MAX_CEILING: usize = 65_536;

/// Accepted deadline to authenticate, in seconds: at least the TLS handshake deadline, at
/// most an hour.
const AUTH_TIMEOUT_SECS: RangeInclusive<u64> = 10..=3600;

fn ceiling(o: &BTreeMap<String, String>, k: &str) -> Result<Option<usize>, ServerError> {
    let Some(v) = o.get(k) else {
        return Ok(None);
    };
    let n: usize = v
        .parse()
        .map_err(|_| ServerError::Config(ConfigDetail::CeilingNumber))?;
    if n == 0 {
        return Err(ServerError::Config(ConfigDetail::CeilingZero));
    }
    if n > MAX_CEILING {
        return Err(ServerError::Config(ConfigDetail::CeilingMax));
    }
    Ok(Some(n))
}

/// Bounds of the device and administration ports (ADR 0051): the defaults
/// ([`Limits::DEVICE`], [`Limits::ADMIN`]), changed by the options given.
fn limits(o: &BTreeMap<String, String>) -> Result<(Limits, Limits), ServerError> {
    let mut device = Limits::DEVICE;
    let mut admin = Limits::ADMIN;
    if let Some(n) = ceiling(o, "max-connections")? {
        device.max_connections = n;
    }
    if let Some(n) = ceiling(o, "max-per-source")? {
        device.max_per_source = n;
    }
    if let Some(n) = ceiling(o, "admin-max-connections")? {
        admin.max_connections = n;
    }
    if let Some(n) = ceiling(o, "admin-max-per-source")? {
        admin.max_per_source = n;
    }
    if let Some(v) = o.get("auth-timeout") {
        let secs: u64 = v
            .parse()
            .map_err(|_| ServerError::Config(ConfigDetail::DeadlineSeconds))?;
        if secs == 0 {
            return Err(ServerError::Config(ConfigDetail::DeadlineZero));
        }
        if !AUTH_TIMEOUT_SECS.contains(&secs) {
            return Err(ServerError::Config(ConfigDetail::DeadlineRange));
        }
        device.auth_timeout = Duration::from_secs(secs);
    }
    for l in [&device, &admin] {
        if l.max_per_source > l.max_connections {
            return Err(ServerError::Config(ConfigDetail::PerSource));
        }
        l.validate()?;
    }
    Ok((device, admin))
}

/// `--late-retention-days` (ADR 0058): optional, checked before anything is read or bound.
fn late_retention(o: &BTreeMap<String, String>) -> Result<LateRetention, ServerError> {
    o.get("late-retention-days")
        .map_or(Ok(LateRetention::DEFAULT), |v| LateRetention::parse_days(v))
}

/// `--audit-file-max-mib` (ADR 0102): optional, checked before anything is read or bound.
fn audit_file_max(o: &BTreeMap<String, String>) -> Result<AuditFileMax, ServerError> {
    o.get("audit-file-max-mib")
        .map_or(Ok(AuditFileMax::DEFAULT), |v| AuditFileMax::parse_mib(v))
}

fn serve(o: &BTreeMap<String, String>) -> Result<(), ServerError> {
    if o.keys().any(|k| !SERVE_OPTIONS.contains(&k.as_str())) {
        return Err(ServerError::Config(ConfigDetail::UnknownOption));
    }
    // Checked before reading any key or binding any port.
    let (device_limits, admin_limits) = limits(o)?;
    let late_retention = late_retention(o)?;
    let audit_file_max = audit_file_max(o)?;
    let device_tls = tls::device_server_config(
        tls::load_certs(Path::new(get(o, "cert")?))?,
        tls::load_key(Path::new(get(o, "key")?))?,
    )?;
    let admin_tls = tls::admin_server_config(
        tls::load_certs(Path::new(get(o, "admin-cert")?))?,
        tls::load_key(Path::new(get(o, "admin-key")?))?,
        tls::roots(tls::load_certs(Path::new(get(o, "admin-client-ca")?))?)?,
    )?;
    let running = net::start_with_limits(
        Config {
            data_dir: PathBuf::from(get(o, "data")?),
            listen: addr(o, "listen")?,
            admin_listen: addr(o, "admin-listen")?,
            tls: device_tls,
            admin_tls,
            late_retention,
            audit_file_max,
        },
        device_limits,
        admin_limits,
    )?;
    // Startup lines: fixed English words, read by supervisors and log pipelines (the
    // addresses are taken from the first one), never translated.
    report(&format!(
        "listening {} admin {} (sealed), late operations kept {} days",
        running.addr,
        running.admin_addr,
        late_retention.days()
    ));
    report(&format!(
        "bounds: devices {} connections, {} per source, authentication within {} s; administration {} connections, {} per source",
        device_limits.max_connections,
        device_limits.max_per_source,
        device_limits.auth_timeout.as_secs(),
        admin_limits.max_connections,
        admin_limits.max_per_source
    ));
    report(&format!(
        "audit log: a new file every {} MiB",
        audit_file_max.mib()
    ));
    running.wait();
    Ok(())
}

/// Operator output: to standard error, so that standard output stays free for scripting.
fn report(s: &str) {
    write_line(&format!("hirzlad: {s}"));
}

/// Output of the administration tool, to standard error like the rest of `hirzlad`.
fn report_admin(s: &str) {
    write_line(s);
}

/// Writes a line to standard error. Not `eprintln!`, which panics when the reader has closed
/// the pipe: a supervisor that stops reading must not stop the server.
fn write_line(s: &str) {
    let _ = writeln!(std::io::stderr(), "{s}");
}

fn main() -> ExitCode {
    hirzla_i18n::set_current(hirzla_i18n::Locale::for_command_line());
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("--version") => {
            report(env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("init") => options(&args[1..]).and_then(|o| init(&o)),
        Some("invitation") => {
            // `--v1` is the one flag without a value.
            let v1 = args[1..].iter().any(|a| a == "--v1");
            let rest: Vec<String> = args[1..].iter().filter(|a| *a != "--v1").cloned().collect();
            options(&rest).and_then(|o| invitation(&o, v1))
        }
        Some("serve") => options(&args[1..]).and_then(|o| serve(&o)),
        // Administration tool (ADR 0053): messages in the language of the interface, its own
        // exit codes.
        Some("admin") => {
            return match args.get(1).map(String::as_str) {
                Some("aide" | "--help" | "-h") | None => {
                    report_admin(&tr("admin.usage"));
                    ExitCode::SUCCESS
                }
                _ => match admin::run(&args[1..]) {
                    Ok(text) => {
                        report_admin(&text);
                        ExitCode::SUCCESS
                    }
                    Err(msg) => {
                        report_admin(&trf("admin.error", &[("message", &msg)]));
                        ExitCode::from(1)
                    }
                },
            };
        }
        _ => Err(ServerError::Config(ConfigDetail::UnknownCommand)),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            report(&format!("{}\n{}", error_text(&e), tr("usage")));
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn opts(args: &[&str]) -> BTreeMap<String, String> {
        let v: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        options(&v).unwrap()
    }

    #[test]
    fn default_bounds_without_options() {
        let (device, admin) = limits(&opts(&[])).unwrap();
        assert_eq!(device, Limits::DEVICE);
        assert_eq!(admin, Limits::ADMIN);
    }

    #[test]
    fn options_set_the_bounds() {
        let (device, admin) = limits(&opts(&[
            "--max-connections",
            "4096",
            "--max-per-source",
            "256",
            "--auth-timeout",
            "120",
            "--admin-max-connections",
            "8",
            "--admin-max-per-source",
            "2",
        ]))
        .unwrap();
        assert_eq!(device.max_connections, 4096);
        assert_eq!(device.max_per_source, 256);
        assert_eq!(device.auth_timeout, Duration::from_secs(120));
        assert_eq!(device.handshake_timeout, Limits::DEVICE.handshake_timeout);
        assert_eq!(admin.max_connections, 8);
        assert_eq!(admin.max_per_source, 2);
        assert_eq!(admin.auth_timeout, Limits::ADMIN.auth_timeout);
    }

    #[test]
    fn invalid_bounds_are_configuration_errors() {
        for bad in [
            &["--max-connections", "0"][..],
            &["--max-per-source", "0"],
            &["--admin-max-connections", "0"],
            &["--admin-max-per-source", "0"],
            &["--auth-timeout", "0"],
            &["--max-connections", "-1"],
            &["--max-connections", "ten"],
            &["--max-connections", " 10"],
            &["--max-connections", "65537"],
            &["--auth-timeout", "9"],
            &["--auth-timeout", "3601"],
            &["--auth-timeout", "1.5"],
            // Above the default total ceiling (1024), or above an explicit one.
            &["--max-per-source", "2048"],
            &["--max-connections", "16", "--max-per-source", "17"],
            &["--admin-max-connections", "2"],
        ] {
            let r = limits(&opts(bad));
            assert!(matches!(r, Err(ServerError::Config(_))), "{bad:?}");
        }
    }

    #[test]
    fn bounds_at_the_edges_are_accepted() {
        let (device, _) = limits(&opts(&[
            "--max-connections",
            "65536",
            "--max-per-source",
            "65536",
            "--auth-timeout",
            "10",
        ]))
        .unwrap();
        assert_eq!(device.max_per_source, 65_536);
        let (device, _) =
            limits(&opts(&["--max-per-source", "1", "--auth-timeout", "3600"])).unwrap();
        assert_eq!(device.max_per_source, 1);
        assert_eq!(device.auth_timeout, Duration::from_secs(3600));
    }
}
