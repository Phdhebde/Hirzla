//! The organisation policy in the local API (`docs/api-locale.md` § 27, version 18, ADR 0086,
//! lot A): account kinds, the policy locker and the organisation policy.
//!
//! - [`proto`]: operations 200 to 205;
//! - [`service`]: what the core does with them, and how it applies the policy to the open
//!   vault (settings, unlock methods, export, deadline).

pub mod proto;
pub mod service;

#[cfg(test)]
mod tests;
