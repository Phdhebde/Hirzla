//! `hirzla-screens` — what the clients of the core show the same way, written once: the
//! desktop, Android and iOS applications, and the command line for the texts.
//!
//! - [`org`]: the organisation policy (ADR 0086, `docs/api-locale.md` § 27): the rules in
//!   plain words, the policy locker, the accounts and the form that proposes a policy.
//! - [`transfer`]: what the user is told before and after moving secrets to another locker
//!   (ADR 0103, `docs/api-locale.md` § 30).
//! - [`web`]: which web address of a secret may be opened in the browser.
//!
//! Holds no key and no secret: it sends requests of the local API through the connection of
//! its caller ([`org::Caller`]), and hands back what the interface displays. Its texts are in
//! the five languages of the interface (ADR 0096), in the language of the process.

#![forbid(unsafe_code)]

mod i18n;
pub mod org;
pub mod transfer;
pub mod web;
