//! Profiles in the local API (`docs/api-locale.md` § 32, version 25, ADR 0108): creating,
//! reading and changing the contact details of a person, a secret of type 9
//! (`docs/format.md` § 8.6).
//!
//! These operations are for the full clients only. Filling a web page is not one of them: it
//! has its own rules (ADR 0108 § 3) and is not written yet.
//!
//! - [`proto`]: operations 220 to 222;
//! - [`service`]: what the core does with them;
//! - [`display`]: how the clients write a date and a postal address.

pub mod display;
pub mod proto;
pub mod service;

#[cfg(test)]
mod tests;
