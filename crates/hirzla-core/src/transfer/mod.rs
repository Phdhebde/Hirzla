//! Moving secrets to another locker of the same vault in the local API
//! (`docs/api-locale.md` § 30, version 23, ADR 0103): a copy in the target locker, then the
//! original in the trash. No field of a secret leaves the core.
//!
//! - [`proto`]: operations 210 to 219;
//! - [`service`]: what the core does with them, in the vault and in shared lockers.

pub mod proto;
pub mod service;

#[cfg(test)]
mod tests;
