//! Key exchange group negotiated on the device port (ADR 0028, `crypto.md` § Transport):
//! `SecP384r1MLKEM1024` between current peers, `X25519MLKEM768` still accepted for the devices
//! released before it.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

mod common;

use std::net::TcpStream;
use std::sync::Arc;

use common::{init_data, Pki, Server, SERVER_NAME};
use rustls::crypto::aws_lc_rs::kx_group;
use rustls::crypto::SupportedKxGroup;
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, NamedGroup};

/// Completes a TLS handshake with the device port and returns the negotiated group.
fn negotiated(server: &Server, config: Arc<ClientConfig>) -> NamedGroup {
    let name = ServerName::try_from(SERVER_NAME).unwrap();
    let mut conn = ClientConnection::new(config, name).unwrap();
    let mut sock = TcpStream::connect(server.running.addr).unwrap();
    while conn.is_handshaking() {
        conn.complete_io(&mut sock).unwrap();
    }
    conn.negotiated_key_exchange_group().unwrap().name()
}

/// A client configuration offering only `groups`, otherwise the device profile.
fn offering(pki: &Pki, groups: Vec<&'static dyn SupportedKxGroup>) -> Arc<ClientConfig> {
    let mut provider = rustls::crypto::aws_lc_rs::default_provider();
    provider.kx_groups = groups;
    let roots =
        hirzla_server::tls::roots(hirzla_server::tls::load_certs(&pki.ca).unwrap()).unwrap();
    let mut cfg = ClientConfig::builder_with_provider(Arc::new(provider))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    cfg.alpn_protocols = vec![hirzla_server::proto::ALPN.to_vec()];
    Arc::new(cfg)
}

#[test]
fn current_peers_negotiate_the_strict_group() {
    let tmp = tempfile::tempdir().unwrap();
    let pki = Pki::new(tmp.path());
    let data = init_data(&tmp.path().join("data"));
    let server = Server::start(pki, &data);

    assert_eq!(
        negotiated(&server, server.pki.device_tls()),
        NamedGroup::secp384r1MLKEM1024
    );
}

#[test]
fn a_device_released_before_still_connects_with_x25519mlkem768() {
    let tmp = tempfile::tempdir().unwrap();
    let pki = Pki::new(tmp.path());
    let data = init_data(&tmp.path().join("data"));
    let server = Server::start(pki, &data);

    let previous = offering(&server.pki, vec![kx_group::X25519MLKEM768]);
    assert_eq!(negotiated(&server, previous), NamedGroup::X25519MLKEM768);
}

#[test]
fn the_profile_offers_hybrid_groups_only() {
    let names: Vec<NamedGroup> = hirzla_server::tls::HYBRID_GROUPS
        .iter()
        .map(|g| g.name())
        .collect();
    assert_eq!(
        names,
        vec![NamedGroup::secp384r1MLKEM1024, NamedGroup::X25519MLKEM768]
    );
}
