//! `hirzla-mobile-vaults` — the vaults of a phone, shared by the Android application
//! (ADR 0080, cores in processes of their own) and the iOS application (ADR 0090, cores on
//! threads of the application).
//!
//! - [`link`]: a connection to one core;
//! - [`vaults`]: the registry, one core per vault in its own slot, the active vault, the
//!   creation of one more vault and the enrolment of the phone (ADR 0081, 0085); the system
//!   that starts a core is behind [`vaults::Platform`];
//! - [`error`]: refusals, without detail useful to an attacker;
//! - [`i18n`]: the messages of the mobile applications alone, in five languages.
//!
//! Holds no key: it reads the registry, which holds none, and talks to the cores as any
//! client does.

#![forbid(unsafe_code)]

pub mod dto;
pub mod error;
pub mod i18n;
pub mod link;
pub mod vaults;
