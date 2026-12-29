//! SSH keys in the local API (`docs/api-locale.md` § 33, version 26, ADR 0109): the public keys
//! an SSH agent may announce, and the signature of one user authentication request.
//!
//! The private key and its passphrase never leave the core, which signs nothing but an SSH
//! session opening (`hirzla_crypto::ssh`). The agent itself lives in the desktop application.
//!
//! - [`proto`]: operations 230 to 239;
//! - [`service`]: what the core does with them.

pub mod proto;
pub mod service;

#[cfg(test)]
mod tests;
