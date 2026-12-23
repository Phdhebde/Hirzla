//! The single error type of `hirzlad`. Messages never carry key material, content, or
//! anything that would tell an attacker which check failed.

/// Errors of the server.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ServerError {
    /// A message, a record or a configuration value is malformed.
    #[error("malformed data")]
    Malformed,
    /// A cryptographic operation or verification failed. The cause is never given.
    #[error("cryptographic failure")]
    Crypto,
    /// The server is sealed: the root key is not available.
    #[error("the server is sealed")]
    Sealed,
    /// The seal provider is not available in this build (PKCS#11, TPM).
    #[error("seal provider unavailable")]
    SealUnavailable,
    /// A share or a set of shares was refused.
    #[error("share refused")]
    ShareRefused,
    /// Local storage failed or is inconsistent.
    #[error("storage failure")]
    Storage,
    /// The audit log refused an event: the audited action is refused (`evenements.md` § 7.1).
    #[error("audit log unavailable")]
    Audit,
    /// TLS configuration or handshake failure.
    #[error("TLS failure")]
    Tls,
    /// Invalid configuration or command line.
    #[error("invalid configuration: {0}")]
    Config(ConfigDetail),
    /// The peer answered with an error code of `sync-protocol.md` § 11.7.
    #[error("refused by the peer (code {0})")]
    Refused(u64),
    /// The peer broke the protocol (unexpected message, bad server key, bad receipt).
    #[error("protocol violation")]
    Protocol,
    /// Input/output failure.
    #[error("input/output failure")]
    Io(#[from] std::io::Error),
}

/// Declares [`ConfigDetail`]: for each detail, its English text (the `Display` of the error,
/// the same in every language) and, when it has one, the key of its translation in the
/// catalog of `hirzlad`.
macro_rules! config_details {
    ($($variant:ident => $text:literal $(, $key:literal)?;)+) => {
        /// What is wrong in a configuration or a command line ([`ServerError::Config`]).
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[non_exhaustive]
        pub enum ConfigDetail {
            $(
                #[doc = $text]
                $variant,
            )+
            /// A detail raised by `hirzla_sync::net`, kept as written.
            Net(&'static str),
        }

        impl ConfigDetail {
            /// Every detail raised by the server itself.
            pub const ALL: &'static [ConfigDetail] = &[$(ConfigDetail::$variant),+];

            /// The English text.
            #[must_use]
            pub fn text(self) -> &'static str {
                match self {
                    $(ConfigDetail::$variant => $text,)+
                    ConfigDetail::Net(text) => text,
                }
            }

            /// The key of the translation in the catalog of `hirzlad`, if the detail has one;
            /// without one, the English text is shown in every language.
            #[must_use]
            pub fn key(self) -> Option<&'static str> {
                match self {
                    $(ConfigDetail::$variant => config_details!(@key $($key)?),)+
                    ConfigDetail::Net(_) => None,
                }
            }
        }
    };
    (@key) => { None };
    (@key $key:literal) => { Some($key) };
}

config_details! {
    UnexpectedArgument => "unexpected argument", "config.unexpected_argument";
    MissingValue => "missing value", "config.missing_value";
    RepeatedOption => "repeated option", "config.repeated_option";
    MissingOption => "missing option", "config.missing_option";
    UnknownOption => "unknown option", "config.unknown_option";
    UnknownCommand => "unknown command", "config.unknown_command";
    Threshold => "threshold", "config.threshold";
    Shares => "shares", "config.shares";
    Quorum => "quorum: 2 <= threshold <= shares", "config.quorum";
    Address => "the address is hirzla://HOST[:PORT]", "config.address";
    CaTooLarge => "the CA is too large for a link", "config.ca_too_large";
    IpAddress => "an address is IP:port, never a name", "config.ip_address";
    CeilingNumber => "a connection ceiling is a whole number", "config.ceiling_number";
    CeilingZero => "a connection ceiling cannot be zero", "config.ceiling_zero";
    CeilingMax => "a connection ceiling is at most 65536", "config.ceiling_max";
    DeadlineSeconds => "the authentication deadline is in seconds", "config.deadline_seconds";
    DeadlineZero => "a connection deadline cannot be zero", "config.deadline_zero";
    DeadlineRange => "the authentication deadline is 10 to 3600 seconds", "config.deadline_range";
    PerSource => "the per-source ceiling cannot exceed the total ceiling", "config.per_source";
    RetentionDays => "the retention of late operations is a number of days", "config.retention_days";
    RetentionRange => "the retention of late operations is 8 to 365 days", "config.retention_range";
    AuditFileMax => "the size of an audit log file is 1 to 1024 MiB", "config.audit_file_max";
    SamePort => "the administration port must differ from the device port", "config.same_port";
    UnreadableCertificate => "unreadable certificate file", "config.unreadable_certificate";
    MalformedCertificate => "malformed certificate file", "config.malformed_certificate";
    EmptyCertificate => "empty certificate file", "config.empty_certificate";
    UnreadableKey => "unreadable private key", "config.unreadable_key";
    InvalidCa => "invalid CA certificate", "config.invalid_ca";
    AccountExists => "account exists";
    DataDirectoryInUse => "the data directory is in use by another hirzlad process";
    DataDirectoryTaken => "the data directory already holds a server";
}

impl ConfigDetail {
    /// The detail of a [`hirzla_sync::net::NetError::Config`]: the certificate details
    /// that `hirzla_sync` shares with the server get their translation.
    fn from_net(text: &'static str) -> Self {
        ConfigDetail::ALL
            .iter()
            .copied()
            .find(|d| d.text() == text)
            .unwrap_or(ConfigDetail::Net(text))
    }
}

impl std::fmt::Display for ConfigDetail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.text())
    }
}

impl From<hirzla_vault::cbor::CborError> for ServerError {
    fn from(_: hirzla_vault::cbor::CborError) -> Self {
        ServerError::Malformed
    }
}

impl From<hirzla_crypto::Error> for ServerError {
    fn from(_: hirzla_crypto::Error) -> Self {
        ServerError::Crypto
    }
}

impl From<hirzla_access::AccessError> for ServerError {
    fn from(_: hirzla_access::AccessError) -> Self {
        ServerError::Malformed
    }
}

impl From<hirzla_sync::SyncError> for ServerError {
    fn from(_: hirzla_sync::SyncError) -> Self {
        ServerError::Malformed
    }
}

impl From<hirzla_audit::Error> for ServerError {
    fn from(_: hirzla_audit::Error) -> Self {
        ServerError::Audit
    }
}

impl From<rustls::Error> for ServerError {
    fn from(_: rustls::Error) -> Self {
        ServerError::Tls
    }
}

impl From<hirzla_sync::net::NetError> for ServerError {
    fn from(e: hirzla_sync::net::NetError) -> Self {
        use hirzla_sync::net::NetError;
        match e {
            NetError::Crypto => ServerError::Crypto,
            NetError::Tls => ServerError::Tls,
            NetError::Config(c) => ServerError::Config(ConfigDetail::from_net(c)),
            NetError::Refused(c) => ServerError::Refused(c),
            NetError::Protocol => ServerError::Protocol,
            NetError::Io(e) => ServerError::Io(e),
            _ => ServerError::Malformed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The English text stays what logs and supervisors read.
    #[test]
    fn config_display_is_the_english_detail() {
        assert_eq!(
            ServerError::Config(ConfigDetail::CeilingZero).to_string(),
            "invalid configuration: a connection ceiling cannot be zero"
        );
        assert_eq!(
            ServerError::Config(ConfigDetail::DataDirectoryInUse).to_string(),
            "invalid configuration: the data directory is in use by another hirzlad process"
        );
    }

    /// A certificate detail of `hirzla_sync` keeps its translation; any other is kept as
    /// written, without one.
    #[test]
    fn net_details_map_to_server_details() {
        use hirzla_sync::net::NetError;
        let e = ServerError::from(NetError::Config("invalid CA certificate"));
        assert!(matches!(e, ServerError::Config(ConfigDetail::InvalidCa)));
        let e = ServerError::from(NetError::Config("server name"));
        assert!(matches!(
            e,
            ServerError::Config(d @ ConfigDetail::Net("server name")) if d.key().is_none()
        ));
    }

    #[test]
    fn details_are_distinct() {
        for (i, d) in ConfigDetail::ALL.iter().enumerate() {
            assert!(ConfigDetail::ALL[i + 1..]
                .iter()
                .all(|e| e.text() != d.text()));
        }
    }
}
