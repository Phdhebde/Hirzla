//! The audit log of the server on disk: its rotation, and the grouping of failed
//! authentications (ADR 0102, `evenements.md` § 4.1 and § 7.3).
//!
//! `audit/server.log` is the log being written. Beyond a size it is closed by a signed
//! checkpoint, renamed `server-<time>-<log id>.log`, and a new log starts, which names the
//! closed one and its last head. The server never deletes a closed log.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hirzla_audit::{
    AuditLog, Checkpoint, CheckpointPolicy, CheckpointSigner, Error, Event, Keeper, Timestamp,
};
use hirzla_crypto::sign::{ServerDomain, ServerSigningKey, Signature, VerifyingKey};

use crate::{ConfigDetail, ServerError};

const MIB: u64 = 1024 * 1024;

/// Size beyond which the audit log file is closed and a new one started (ADR 0102).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuditFileMax(u64);

impl AuditFileMax {
    /// 64 MiB: about 250 000 events.
    pub const DEFAULT: AuditFileMax = AuditFileMax(64 * MIB);
    /// Largest value accepted, in MiB: the whole file is read and verified at every start.
    pub const MAX_MIB: u64 = 1024;

    /// Reads `--audit-file-max-mib`: 1 to [`Self::MAX_MIB`], in digits only.
    ///
    /// # Errors
    /// [`ServerError::Config`].
    pub fn parse_mib(text: &str) -> Result<Self, ServerError> {
        let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
        text.parse::<u64>()
            .ok()
            .filter(|n| digits && (1..=Self::MAX_MIB).contains(n))
            .map(|n| AuditFileMax(n * MIB))
            .ok_or(ServerError::Config(ConfigDetail::AuditFileMax))
    }

    /// The size in MiB.
    #[must_use]
    pub fn mib(self) -> u64 {
        self.0 / MIB
    }

    /// A size in bytes, for the tests that reach it.
    #[doc(hidden)]
    #[must_use]
    pub fn from_bytes_for_tests(bytes: u64) -> Self {
        AuditFileMax(bytes)
    }
}

/// The server signing key, shared by the core and the audit log.
#[derive(Clone)]
pub struct SharedKey(pub Arc<ServerSigningKey>);

impl CheckpointSigner for SharedKey {
    fn keeper(&self) -> Keeper {
        Keeper::Server
    }
    fn verifying_key(&self) -> &VerifyingKey {
        self.0.verifying_key()
    }
    fn sign_checkpoint(&self, body: &[u8]) -> Result<Signature, Error> {
        Ok(self.0.sign(ServerDomain::AuditCheckpoint, body)?)
    }
}

/// The log being written, and when to close it.
pub(crate) struct ServerAudit {
    log: AuditLog<SharedKey>,
    dir: PathBuf,
    max: u64,
    /// Size at which the next rotation is tried: `max`, later after a failed one.
    rotate_at: u64,
}

impl ServerAudit {
    /// Opens `server.log` in `dir`, or creates it; ends a rotation a crash interrupted.
    pub(crate) fn open(dir: &Path, signer: SharedKey, max: AuditFileMax) -> Result<Self, Error> {
        let path = dir.join("server.log");
        let policy = CheckpointPolicy::default();
        AuditLog::<SharedKey>::finish_rotation(&path)?;
        let log = if path.exists() {
            AuditLog::open(&path, signer, policy)?
        } else {
            AuditLog::create(&path, signer, policy, None)?
        };
        Ok(ServerAudit {
            log,
            dir: dir.to_owned(),
            max: max.0,
            rotate_at: max.0,
        })
    }

    /// Records an event, in a new file if the current one is full. A rotation that fails
    /// (no space for the new file) loses nothing: the current file goes on, and the rotation
    /// is tried again a little later.
    pub(crate) fn emit(&mut self, event: Event) -> Result<(), Error> {
        if self.log.size() >= self.rotate_at {
            self.rotate_at = match self.rotate() {
                Ok(()) => self.max,
                Err(_) => self.log.size().saturating_add(self.max / 16),
            };
        }
        self.log.emit(event).map(|_| ())
    }

    pub(crate) fn checkpoint(&mut self) -> Result<Checkpoint, Error> {
        self.log.checkpoint()
    }

    fn rotate(&mut self) -> Result<(), Error> {
        // `2026-12-23T08:15:00.000Z` as `20261223T081500Z`: sorts by time, valid everywhere.
        let time: String = Timestamp::now()
            .to_string()
            .chars()
            .take(19)
            .filter(|c| !matches!(c, '-' | ':'))
            .collect();
        let name = format!("server-{time}Z-{}.log", self.log.log_id());
        self.log
            .rotate(&self.dir.join("server.log"), &self.dir.join(name))
    }
}

/// Length of a grouping window (ADR 0102): 10 minutes from the first failure.
const WINDOW_MS: u64 = 10 * 60 * 1000;
/// Failures recorded one by one in a window, for one origin.
const RECORDED_PER_WINDOW: u32 = 8;
/// Origins followed at once; the failures of any other share one group, without origin.
const MAX_ORIGINS: usize = 256;

struct Window {
    since_ms: u64,
    recorded: u32,
    grouped: u64,
}

/// Failures of each origin (`K`: a source address, a device) over a window. The first ones
/// are recorded one by one; the next ones are only counted, and the count is recorded when
/// the window ends. What anyone can write to the log is thus bounded, however fast they try.
pub(crate) struct FailureGroups<K> {
    /// `None`: every origin beyond [`MAX_ORIGINS`].
    windows: BTreeMap<Option<K>, Window>,
}

impl<K: Ord + Copy> FailureGroups<K> {
    pub(crate) fn new() -> Self {
        FailureGroups {
            windows: BTreeMap::new(),
        }
    }

    /// Counts a failure of `origin`; whether to record it on its own. The windows already
    /// ended must have been taken ([`FailureGroups::take_ended`]).
    pub(crate) fn admit(&mut self, origin: K, now: u64) -> bool {
        let key = Some(origin);
        let key = if self.windows.contains_key(&key) || self.windows.len() < MAX_ORIGINS {
            key
        } else {
            None
        };
        let w = self.windows.entry(key).or_insert(Window {
            since_ms: now,
            recorded: 0,
            grouped: 0,
        });
        if w.recorded < RECORDED_PER_WINDOW {
            w.recorded += 1;
            true
        } else {
            w.grouped = w.grouped.saturating_add(1);
            false
        }
    }

    /// Forgets the windows ended at `now` (or begun after it: the clock stepped back);
    /// returns the origin and count of those that grouped failures.
    pub(crate) fn take_ended(&mut self, now: u64) -> Vec<(Option<K>, u64)> {
        self.take(|w| {
            now.checked_sub(w.since_ms)
                .is_none_or(|age| age >= WINDOW_MS)
        })
    }

    /// The same for every window, ended or not: the server stops.
    pub(crate) fn take_all(&mut self) -> Vec<(Option<K>, u64)> {
        self.take(|_| true)
    }

    fn take(&mut self, ended: impl Fn(&Window) -> bool) -> Vec<(Option<K>, u64)> {
        let mut out = Vec::new();
        self.windows.retain(|k, w| {
            let end = ended(w);
            if end && w.grouped > 0 {
                out.push((*k, w.grouped));
            }
            !end
        });
        out
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn the_file_size_is_bounded_and_in_digits() {
        assert_eq!(
            AuditFileMax::parse_mib("64").unwrap(),
            AuditFileMax::DEFAULT
        );
        assert_eq!(AuditFileMax::parse_mib("1024").unwrap().mib(), 1024);
        for t in ["", "0", "1025", "-1", "+5", " 5", "5M", "1.5"] {
            assert!(
                matches!(AuditFileMax::parse_mib(t), Err(ServerError::Config(_))),
                "{t:?}"
            );
        }
    }

    #[test]
    fn failures_beyond_the_first_are_grouped_per_origin() {
        let mut g = FailureGroups::new();
        let recorded = (0..1000).filter(|i| g.admit(1u8, *i)).count();
        assert_eq!(recorded, 8);
        // Another origin keeps its own detail.
        assert!(g.admit(2, 500));
        assert!(g.take_ended(WINDOW_MS - 1).is_empty());
        assert_eq!(g.take_ended(WINDOW_MS), [(Some(1), 992)]);
        // A new window: recorded one by one again.
        assert!(g.admit(1, WINDOW_MS));
        // Nothing grouped, nothing to record; the clock stepping back ends a window too.
        assert!(g.take_ended(0).is_empty());
        assert!(g.windows.is_empty());
    }

    #[test]
    fn origins_are_bounded_and_the_rest_share_one_group() {
        let mut g = FailureGroups::new();
        let recorded = (0..10_000u32).filter(|i| g.admit(*i, 0)).count();
        assert_eq!(recorded, MAX_ORIGINS + 8);
        assert_eq!(g.windows.len(), MAX_ORIGINS + 1);
        assert_eq!(g.take_all(), [(None, 10_000 - 256 - 8)]);
        assert!(g.windows.is_empty());
    }
}
