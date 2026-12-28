//! An export of Google Authenticator, read by the camera one QR code after the other (ADR
//! 0106 § 4). Its accounts wait here with their keys, each under a number of its own, until
//! the user puts it on a secret. Same rules as one code (`super::qr`), but a longer life: ten
//! minutes after the last action, since there may be many accounts.

use std::time::{Duration, Instant, SystemTime};

use hirzla_vault::totp::export::Export;
use hirzla_vault::totp::Account;
use serde::Serialize;
use zeroize::Zeroizing;

use super::qr::left;

/// How long the accounts wait after the last action.
pub(super) const LIFETIME: Duration = Duration::from_secs(600);

/// Where an account is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    /// It waits for a choice.
    Waiting,
    /// It is on a secret: its key is forgotten here.
    Placed,
    /// Hirzla cannot keep it: a counter, or values out of bounds.
    Refused,
}

/// An account of the export. No `Debug`: it holds a key.
struct Item {
    request: u64,
    account: Account,
    address: Option<Zeroizing<String>>,
    place: Place,
}

/// The export being read. No `Debug`: it holds keys.
pub(super) struct Waiting {
    batch: u64,
    count: usize,
    /// The ranks of the codes read.
    read: Vec<usize>,
    items: Vec<Item>,
    since: Instant,
    wall: SystemTime,
}

/// An account, as the web view knows it: never its key.
#[derive(Serialize)]
pub struct ExportedDto {
    request: u64,
    issuer: Option<String>,
    account: Option<String>,
    place: Place,
}

/// An export, as the web view knows it.
#[derive(Serialize)]
pub struct ExportDto {
    /// Codes read, of `count`.
    read: usize,
    count: usize,
    accounts: Vec<ExportedDto>,
    seconds_left: u64,
}

impl Waiting {
    pub(super) fn new(batch: u64, count: usize, now: Instant, wall: SystemTime) -> Self {
        Waiting {
            batch,
            count,
            read: Vec::new(),
            items: Vec::new(),
            since: now,
            wall,
        }
    }

    /// Whether `e` is another code of this export.
    pub(super) fn is_of(&self, e: &Export) -> bool {
        self.batch == e.batch && self.count == e.count
    }

    /// Adds the accounts of a code; one already read adds nothing.
    pub(super) fn add(&mut self, e: Export, mut number: impl FnMut() -> u64) {
        if self.read.contains(&e.index) {
            return;
        }
        self.read.push(e.index);
        self.items.extend(e.accounts.into_iter().map(|a| Item {
            request: number(),
            place: match a.address {
                Some(_) => Place::Waiting,
                None => Place::Refused,
            },
            account: a.account,
            address: a.address,
        }));
    }

    pub(super) fn left(&self, now: Instant, wall: SystemTime) -> Option<Duration> {
        left(LIFETIME, self.since, self.wall, now, wall)
    }

    /// An action of the user: the ten minutes start again.
    pub(super) fn touch(&mut self, now: Instant, wall: SystemTime) {
        self.since = now;
        self.wall = wall;
    }

    pub(super) fn get(&self, request: u64) -> Option<(Zeroizing<String>, Account)> {
        let i = self.items.iter().find(|i| i.request == request)?;
        Some((i.address.clone()?, i.account.clone()))
    }

    /// The account is on a secret: its key is forgotten.
    pub(super) fn placed(&mut self, request: u64) {
        if let Some(i) = self.items.iter_mut().find(|i| i.request == request) {
            i.address = None;
            i.place = Place::Placed;
        }
    }

    pub(super) fn dto(&self, left: Duration) -> ExportDto {
        ExportDto {
            read: self.read.len(),
            count: self.count,
            accounts: self
                .items
                .iter()
                .map(|i| ExportedDto {
                    request: i.request,
                    issuer: i.account.issuer.clone(),
                    account: i.account.account.clone(),
                    place: i.place,
                })
                .collect(),
            seconds_left: left.as_secs() + 1,
        }
    }
}
