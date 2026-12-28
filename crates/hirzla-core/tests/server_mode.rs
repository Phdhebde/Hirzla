//! Server mode end to end (ADR 0032, `docs/api-locale.md` § 15): a real `hirzlad` over TLS
//! 1.3 with a hybrid group, two cores (two members, two vaults), a shared locker, a secret
//! synchronised, a member removed who can no longer read the versions written after; and a
//! refusal for each case the specification lists.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use hirzla_access::approval::{ApprovalRequest, SensitiveAction};
use hirzla_core::connections::proto::{
    ConnectionCard, ConnectionFields, ConnectionReply, ConnectionRequest, LinkState,
};
use hirzla_core::events::Log;
use hirzla_core::folders::proto::{FolderReply, FolderRequest, LockerTree};
use hirzla_core::passkey::proto::{
    Candidate, CreateArgs, PasskeyCode, PasskeyReply, PasskeyRequest, UserVerification,
};
use hirzla_core::proto::{ApiValue, ErrorCode, KdfParams, Reply, Request, Selector};
use hirzla_core::server_mode::proto::{
    AlertKind, QuarantinedOp, QuorumAction, QuorumState, ReceivedRequest, Refusal, Role,
    ServerCode, ServerReply, ServerRequest, SuspectReason,
};
use hirzla_core::server_mode::{annex_path, COMPACT_MIN};
use hirzla_core::service::{Config, Core};
use hirzla_core::transfer::proto::{
    ApprovedReader, Outcome, Target, TransferReply, TransferRequest,
};
use hirzla_crypto::password::{MIN_M_KIB, MIN_T};
use hirzla_keystore::platform::{HardeningReport, HardeningStatus};
use hirzla_server::client::{AdminClient, Client, Identity};
use hirzla_server::net::{self, Running};
use hirzla_server::seal::ShamirSeal;
use hirzla_server::store::{Store, LOCK_FILE};
use hirzla_server::tls;
use hirzla_sync::text::{ApprovalOffer, ApprovalToken, Invitation};
use hirzla_sync::wire::OpItem;
use hirzla_sync::{AccessAuthorizer, LocalDevice, Replica};
use hirzla_vault::model::{Id16, MemberKeys};
use hirzla_vault::secret::{
    Field, FieldValue, SecretEdit, SecretLink, SecretState, SecretType, SetKind, SetValue,
};
use hirzla_vault::Vault;
use rcgen::{
    BasicConstraints, CertificateParams, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair,
    KeyUsagePurpose, PKCS_ECDSA_P384_SHA384,
};
use zeroize::Zeroizing;

const PASSWORD: &str = "maître-mot-de-passe-de-test";
const SERVER_NAME: &str = "hirzlad.test";

fn z(s: &str) -> Zeroizing<String> {
    Zeroizing::new(s.to_owned())
}

/// A temporary directory reached without symbolic links (`/var` is one on macOS).
fn tempdir() -> tempfile::TempDir {
    let base = std::env::temp_dir();
    #[cfg(unix)]
    let base = base.canonicalize().unwrap();
    tempfile::tempdir_in(base).unwrap()
}

// -----------------------------------------------------------------------------------------
// A running hirzlad
// -----------------------------------------------------------------------------------------

struct Pki {
    ca: PathBuf,
    cert: PathBuf,
    key: PathBuf,
    admin_ca: PathBuf,
    admin_cert: PathBuf,
    admin_key: PathBuf,
}

fn ca(name: &str) -> (CertificateParams, KeyPair, String) {
    let key = KeyPair::generate_for(&PKCS_ECDSA_P384_SHA384).unwrap();
    let mut p = CertificateParams::new(Vec::<String>::new()).unwrap();
    p.distinguished_name.push(rcgen::DnType::CommonName, name);
    p.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    p.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    let pem = p.self_signed(&key).unwrap().pem();
    (p, key, pem)
}

fn leaf(
    issuer: &Issuer<'_, &KeyPair>,
    names: Vec<String>,
    usage: ExtendedKeyUsagePurpose,
) -> (String, String) {
    let key = KeyPair::generate_for(&PKCS_ECDSA_P384_SHA384).unwrap();
    let mut p = CertificateParams::new(names).unwrap();
    p.extended_key_usages = vec![usage];
    let cert = p.signed_by(&key, issuer).unwrap();
    (cert.pem(), key.serialize_pem())
}

impl Pki {
    fn new(dir: &Path) -> Pki {
        let (site_p, site_k, site_pem) = ca("CA du site");
        let site = Issuer::from_params(&site_p, &site_k);
        let (cert, key) = leaf(
            &site,
            vec![SERVER_NAME.into(), "127.0.0.1".into()],
            ExtendedKeyUsagePurpose::ServerAuth,
        );
        let (adm_p, adm_k, adm_pem) = ca("CA d'administration");
        let adm = Issuer::from_params(&adm_p, &adm_k);
        let (admin_cert, admin_key) = leaf(
            &adm,
            vec!["admin".into()],
            ExtendedKeyUsagePurpose::ClientAuth,
        );
        let w = |name: &str, s: &str| {
            let p = dir.join(name);
            std::fs::write(&p, s).unwrap();
            p
        };
        Pki {
            ca: w("ca.pem", &site_pem),
            cert: w("server.pem", &cert),
            key: w("server.key", &key),
            admin_ca: w("admin-ca.pem", &adm_pem),
            admin_cert: w("admin.pem", &admin_cert),
            admin_key: w("admin.key", &admin_key),
        }
    }
}

struct Server {
    running: Running,
    ca_pem: Vec<u8>,
    device_tls: Arc<rustls::ClientConfig>,
    admin_tls: Arc<rustls::ClientConfig>,
    pki: Pki,
    data: PathBuf,
    shares: Vec<hirzla_crypto::shamir::SignedShare>,
}

impl Server {
    fn start(dir: &Path) -> Server {
        let pki = Pki::new(dir);
        let data = dir.join("data");
        let setup = ShamirSeal::generate(2, 3).unwrap();
        Store::init(&data, &setup.seal, Some(setup.dealer.clone())).unwrap();
        let any: SocketAddr = "127.0.0.1:0".parse().unwrap();
        Server::launch(pki, data, setup.shares, any, any)
    }

    /// Stops the server and starts it again on the same data directory and ports.
    fn restart(self) -> Server {
        let (addr, admin) = (self.running.addr, self.running.admin_addr);
        self.running.stop();
        Server::launch(self.pki, self.data, self.shares, addr, admin)
    }

    /// Stops the server, puts back a copy of its data directory taken earlier (a restore
    /// from backup: everything written since is lost), and starts it again.
    fn restore(self, backup: &Path) -> Server {
        let (addr, admin) = (self.running.addr, self.running.admin_addr);
        self.running.stop();
        std::fs::remove_dir_all(&self.data).unwrap();
        copy_tree(backup, &self.data);
        Server::launch(self.pki, self.data, self.shares, addr, admin)
    }

    fn launch(
        pki: Pki,
        data: PathBuf,
        shares: Vec<hirzla_crypto::shamir::SignedShare>,
        listen: SocketAddr,
        admin_listen: SocketAddr,
    ) -> Server {
        let running = net::start(net::Config {
            data_dir: data.clone(),
            listen,
            admin_listen,
            tls: tls::device_server_config(
                tls::load_certs(&pki.cert).unwrap(),
                tls::load_key(&pki.key).unwrap(),
            )
            .unwrap(),
            admin_tls: tls::admin_server_config(
                tls::load_certs(&pki.cert).unwrap(),
                tls::load_key(&pki.key).unwrap(),
                tls::roots(tls::load_certs(&pki.admin_ca).unwrap()).unwrap(),
            )
            .unwrap(),
            late_retention: hirzla_server::core::LateRetention::DEFAULT,
            audit_file_max: hirzla_server::audit::AuditFileMax::DEFAULT,
        })
        .expect("server starts");
        let roots = || tls::roots(tls::load_certs(&pki.ca).unwrap()).unwrap();
        let server = Server {
            running,
            ca_pem: std::fs::read(&pki.ca).unwrap(),
            device_tls: tls::client_config(roots(), None).unwrap(),
            admin_tls: tls::client_config(
                roots(),
                Some((
                    tls::load_certs(&pki.admin_cert).unwrap(),
                    tls::load_key(&pki.admin_key).unwrap(),
                )),
            )
            .unwrap(),
            pki,
            data,
            shares,
        };
        let mut admin = server.admin();
        admin.unseal(server.shares[0].as_bytes()).unwrap();
        assert!(!admin.unseal(server.shares[1].as_bytes()).unwrap().sealed);
        server
    }

    /// Operations of a locker the server serves as stubs.
    fn pruned_in(&self, locker: &Id16) -> usize {
        self.running.with_core(|c| c.pruned_in(locker)).unwrap()
    }

    fn admin(&self) -> AdminClient {
        AdminClient::connect(self.running.admin_addr, SERVER_NAME, &self.admin_tls).unwrap()
    }

    fn url(&self) -> String {
        format!("hirzla://127.0.0.1:{}", self.running.addr.port())
    }

    /// The administrator creates the account of a member from the file that
    /// `hirzla serveur identite --sortie` writes.
    fn register(&self, member_keys: &[u8]) {
        let keys =
            MemberKeys::from_value(&hirzla_vault::cbor::decode(member_keys).unwrap()).unwrap();
        self.admin().create_account(&keys).unwrap();
    }
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let p = e.unwrap().path();
        let dst = to.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_tree(&p, &dst);
        } else if !is_lock_file(&p) {
            // The lock is not part of a backup: the server that starts on the copy makes
            // its own.
            std::fs::copy(&p, &dst).unwrap();
        }
    }
}

/// Whether `p` is the lock of a data directory, which the tests that read a running server's
/// files leave aside: Windows refuses to read a locked file. It is always empty.
fn is_lock_file(p: &Path) -> bool {
    if p.file_name() != Some(std::ffi::OsStr::new(LOCK_FILE)) {
        return false;
    }
    assert_eq!(std::fs::metadata(p).unwrap().len(), 0);
    true
}

// -----------------------------------------------------------------------------------------
// Cores
// -----------------------------------------------------------------------------------------

fn config(vault: &Path) -> Config {
    Config {
        vault_path: vault.to_path_buf(),
        auto_lock: None,
        hardening: HardeningReport {
            memory_locked: HardeningStatus::Unsupported,
            dumps_disabled: HardeningStatus::Unsupported,
            tracing_blocked: HardeningStatus::Unsupported,
        },
    }
}

struct Member {
    core: Core,
    vault: PathBuf,
    id: Id16,
    member_keys: Vec<u8>,
    fingerprint: String,
}

impl Member {
    fn new(dir: &Path, name: &str) -> Member {
        let vault = dir.join(name).join("coffre.hirzla");
        let mut core = Core::new(
            config(&vault),
            Arc::new(Log::new(Box::new(std::io::sink()))),
        );
        core.handle(Request::Init {
            password: z(PASSWORD),
            kdf: Some(KdfParams {
                m_kib: MIN_M_KIB,
                t: MIN_T,
                p: 1,
            }),
        })
        .unwrap();
        let ServerReply::Identity {
            member_keys,
            fingerprint,
            ..
        } = core.handle_server(ServerRequest::ServerIdentity).unwrap()
        else {
            panic!("identity expected");
        };
        let id = MemberKeys::from_value(&hirzla_vault::cbor::decode(&member_keys).unwrap())
            .unwrap()
            .member;
        Member {
            core,
            vault,
            id,
            member_keys,
            fingerprint,
        }
    }

    fn server(&mut self, r: ServerRequest) -> Result<ServerReply, ServerCode> {
        self.core.handle_server(r)
    }

    /// Stops the core and starts a new one on the same vault, then unlocks it: everything
    /// the server mode knows comes back from the annex.
    fn restart(&mut self) {
        self.core = Core::new(
            config(&self.vault),
            Arc::new(Log::new(Box::new(std::io::sink()))),
        );
        self.core
            .handle(Request::Unlock {
                password: z(PASSWORD),
            })
            .unwrap();
    }

    fn status(&mut self) -> Vec<hirzla_core::server_mode::proto::LockerStatus> {
        match self.server(ServerRequest::ServerStatus).unwrap() {
            ServerReply::Status { lockers, .. } => lockers,
            other => panic!("unexpected {other:?}"),
        }
    }

    fn join(
        &mut self,
        server: &Server,
        fingerprint: Option<&str>,
    ) -> Result<ServerReply, ServerCode> {
        self.server(ServerRequest::ServerJoin {
            url: server.url(),
            roots: server.ca_pem.clone(),
            fingerprint: fingerprint.map(str::to_owned),
        })
    }

    fn sync(&mut self) -> Vec<hirzla_core::server_mode::proto::SyncReport> {
        let reports = match self.server(ServerRequest::ServerSync).unwrap() {
            ServerReply::Synced(r) => r,
            other => panic!("unexpected {other:?}"),
        };
        // A successful synchronisation is dated in `ServerStatus` (ADR 0041).
        match self.server(ServerRequest::ServerStatus).unwrap() {
            ServerReply::Status { last_sync_ms, .. } => assert!(last_sync_ms.is_some()),
            other => panic!("unexpected {other:?}"),
        }
        reports
    }

    fn create(&mut self, locker: Id16, title: &str, password: &str) -> Result<Id16, ErrorCode> {
        match self.core.handle(Request::Create {
            locker: Some(locker),
            secret_type: SecretType::Password,
            fields: vec![
                (Field::Title, ApiValue::Text(z(title))),
                (Field::Password, ApiValue::Text(z(password))),
            ],
            urls: Vec::new(),
            tags: Vec::new(),
        }) {
            Ok(Reply::Created { id, .. }) => Ok(id),
            Ok(other) => panic!("unexpected {other:?}"),
            Err(e) => Err(e.code),
        }
    }

    fn update(&mut self, locker: Id16, id: Id16, password: &str) -> Result<(), ErrorCode> {
        self.core
            .handle(Request::Update {
                selector: Selector::Id { locker, id },
                set: vec![(Field::Password, ApiValue::Text(z(password)))],
                clear: Vec::new(),
                sets: Default::default(),
            })
            .map(drop)
            .map_err(|e| e.code)
    }

    fn password(&mut self, locker: Id16, id: Id16) -> Result<String, ErrorCode> {
        match self.core.handle(Request::Read {
            selector: Selector::Id { locker, id },
            field: Field::Password,
        }) {
            Ok(Reply::Value(ApiValue::Text(t))) => Ok(t.to_string()),
            Ok(other) => panic!("unexpected {other:?}"),
            Err(e) => Err(e.code),
        }
    }

    /// The device of this member, rebuilt from its vault (the core must be locked).
    fn device(&self) -> LocalDevice {
        let v = Vault::open(&self.vault, PASSWORD).unwrap();
        let (sign, kem) = v.device_private_keys().unwrap();
        LocalDevice::new(v.member_keys().clone(), v.device_cert().clone(), sign, kem).unwrap()
    }
}

fn server_fingerprint(m: &mut Member) -> String {
    match m.server(ServerRequest::ServerStatus).unwrap() {
        ServerReply::Status {
            server: Some((_, _, fp, _)),
            ..
        } => fp,
        other => panic!("unexpected {other:?}"),
    }
}

fn grant(
    m: &mut Member,
    locker: Id16,
    member: Id16,
    role: Role,
    fingerprint: Option<&str>,
) -> Result<ServerReply, ServerCode> {
    m.server(ServerRequest::RoleGrant {
        locker,
        member,
        role,
        fingerprint: fingerprint.map(str::to_owned),
    })
}

// -----------------------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------------------

/// Alice joins (fingerprint confirmed afterwards), Bob joins with the fingerprint of the
/// invitation; Alice shares a locker with Bob as reader, Bob reads the secret; Alice removes
/// Bob and writes a new version, which Bob can no longer read, even holding every operation.
#[test]
fn two_members_share_a_locker_then_one_is_removed() {
    let tmp = tempdir();
    let server = Server::start(tmp.path());
    let mut alice = Member::new(tmp.path(), "alice");
    let mut bob = Member::new(tmp.path(), "bob");
    server.register(&alice.member_keys);
    server.register(&bob.member_keys);

    // Alice: trust on first use, nothing sent before the confirmation.
    let ServerReply::Joined {
        verified, account, ..
    } = alice.join(&server, None).unwrap()
    else {
        panic!("joined expected");
    };
    assert!(!verified && !account);
    assert_eq!(
        alice.server(ServerRequest::ServerSync).unwrap_err(),
        ServerCode::ServerUnverified
    );
    let fp = server_fingerprint(&mut alice);
    assert_eq!(
        alice.server(ServerRequest::ServerConfirm {
            fingerprint: "AAAAAAAAAAAAAAAAAAAA".into()
        }),
        Err(ServerCode::FingerprintMismatch)
    );
    assert_eq!(
        alice.server(ServerRequest::ServerConfirm {
            fingerprint: fp.clone()
        }),
        Ok(ServerReply::Confirmed { account: true })
    );
    assert_eq!(
        alice.join(&server, Some(&fp)),
        Err(ServerCode::AlreadyJoined)
    );

    // Bob: the fingerprint of the invitation, checked before anything is sent.
    let ServerReply::Joined {
        verified, account, ..
    } = bob.join(&server, Some(&fp)).unwrap()
    else {
        panic!("joined expected");
    };
    assert!(verified && account);

    // Alice creates a shared locker and a secret in it, then grants Bob `Reader`, checking
    // his fingerprint (given out of band).
    let ServerReply::LockerCreated(locker) = alice
        .server(ServerRequest::SharedLockerCreate { name: z("Équipe") })
        .unwrap()
    else {
        panic!("locker expected");
    };
    let secret = alice
        .create(locker, "Base de prod", "ancien-mot-de-passe")
        .unwrap();
    assert_eq!(
        grant(
            &mut alice,
            locker,
            bob.id,
            Role::Reader,
            Some("AAAAAAAAAAAAAAAAAAAA")
        ),
        Err(ServerCode::FingerprintMismatch)
    );
    let bob_fp = bob.fingerprint.clone();
    let ServerReply::Granted {
        fingerprint,
        devices,
        ..
    } = grant(&mut alice, locker, bob.id, Role::Reader, Some(&bob_fp)).unwrap()
    else {
        panic!("granted expected");
    };
    assert_eq!((fingerprint, devices), (bob_fp, 1));
    let reports = alice.sync();
    assert!(reports.iter().all(|r| r.access && r.refused == 0));

    // Bob synchronises: the locker is listed, the secret readable.
    bob.sync();
    let Reply::List { entries, lockers } = bob
        .core
        .handle(Request::List {
            query: Some(z("prod")),
            include_trash: false,
            logins: false,
        })
        .unwrap()
    else {
        panic!("list expected");
    };
    assert!(lockers
        .iter()
        .any(|l| l.id == locker && !l.personal && l.name.as_str() == "Équipe"));
    assert!(entries.iter().any(|e| e.id == secret && e.locker == locker));
    assert_eq!(bob.password(locker, secret).unwrap(), "ancien-mot-de-passe");
    // By title too.
    assert!(bob
        .core
        .handle(Request::Read {
            selector: Selector::Title(z("base de prod")),
            field: Field::Password,
        })
        .is_ok());

    // Members, seen from both sides.
    let ServerReply::Members {
        me,
        members,
        grantable,
        grant_refusal,
        ..
    } = bob.server(ServerRequest::LockerMembers { locker }).unwrap()
    else {
        panic!("members expected");
    };
    assert_eq!(me, bob.id);
    assert_eq!(members.len(), 2);
    assert!(members
        .iter()
        .any(|m| m.member == alice.id && m.role == Role::Owner));
    assert!(members
        .iter()
        .any(|m| m.member == bob.id && m.role == Role::Reader && m.proven));
    // What a reader may do (ADR 0041): leave, nothing else.
    assert!(grantable.is_empty());
    assert_eq!(grant_refusal, Some(Refusal::RoleTooLow));
    for m in &members {
        assert!(m.change_to.is_empty());
        assert_eq!(m.change_refusal, Some(Refusal::RoleTooLow));
        let leave = m.member == bob.id;
        assert_eq!(m.remove_refusal.is_none(), leave, "{:?}", m.role);
    }
    // What the only owner may do: grant any role, move the reader to another reader role
    // only, remove the reader, but not leave.
    let ServerReply::Members {
        me,
        members,
        grantable,
        grant_refusal,
        ..
    } = alice
        .server(ServerRequest::LockerMembers { locker })
        .unwrap()
    else {
        panic!("members expected");
    };
    assert_eq!(me, alice.id);
    assert_eq!(grantable.len(), 6);
    assert_eq!(grant_refusal, None);
    let of = |id: Id16| members.iter().find(|m| m.member == id).unwrap();
    assert_eq!(
        of(bob.id).change_to,
        vec![Role::Owner, Role::Manager, Role::Editor]
    );
    assert_eq!(of(bob.id).remove_refusal, None);
    assert_eq!(of(alice.id).remove_refusal, Some(Refusal::LastOwner));

    // A reader neither writes nor grants (§ 15.4: `InvalidInput` for a write).
    assert_eq!(
        bob.update(locker, secret, "pirate"),
        Err(ErrorCode::InvalidInput)
    );
    assert_eq!(
        bob.create(locker, "Autre", "x"),
        Err(ErrorCode::InvalidInput)
    );
    assert_eq!(
        grant(&mut bob, locker, alice.id, Role::Reader, None),
        Err(ServerCode::Forbidden)
    );
    assert_eq!(
        bob.server(ServerRequest::RoleRevoke {
            locker,
            member: alice.id
        }),
        Err(ServerCode::Forbidden)
    );
    // Purge is not offered in a shared locker.
    assert_eq!(
        alice
            .core
            .handle(Request::Delete {
                selector: Selector::Id { locker, id: secret },
                purge: true,
            })
            .unwrap_err()
            .code,
        ErrorCode::Unsupported
    );

    // Alice removes Bob, then writes a new version.
    assert_eq!(
        alice.server(ServerRequest::RoleRevoke {
            locker,
            member: bob.id
        }),
        Ok(ServerReply::Done)
    );
    alice
        .update(locker, secret, "nouveau-mot-de-passe")
        .unwrap();
    assert!(alice.sync().iter().all(|r| r.refused == 0));
    assert_eq!(
        alice.password(locker, secret).unwrap(),
        "nouveau-mot-de-passe"
    );

    // Bob synchronises: whatever the server still serves him, the new version stays
    // unreadable.
    bob.sync();
    assert_ne!(
        bob.password(locker, secret).ok().as_deref(),
        Some("nouveau-mot-de-passe")
    );

    // Even with every operation of the locker (pulled here with Alice's device), Bob's
    // device cannot decrypt what was written after his removal.
    alice.core.handle(Request::Lock).unwrap();
    bob.core.handle(Request::Lock).unwrap();
    let a_dev = alice.device();
    let b_dev = Arc::new(bob.device());
    let mut c = Client::connect(
        server.running.addr,
        SERVER_NAME,
        &server.device_tls,
        None,
        &Identity::Device {
            device: &a_dev,
            present_cert: true,
        },
    )
    .unwrap();
    let mut all = Vec::new();
    let mut cursor = 0;
    loop {
        let ops = c.pull(&locker, cursor).unwrap();
        for it in ops.items {
            if let OpItem::Full { server_seq, op, .. } = it {
                cursor = cursor.max(server_seq.unwrap_or(0));
                all.push(op);
            }
        }
        if !ops.more {
            break;
        }
    }
    let _ = c.bye();
    let mut r = Replica::join(b_dev, AccessAuthorizer, locker, None);
    r.ingest(all).unwrap();
    let seen = r.secret(&secret).and_then(|v| {
        match v.merged.fields.get(&Field::Password).map(|e| &e.value) {
            Some(FieldValue::Text(t)) => Some(t.to_string()),
            _ => None,
        }
    });
    assert_eq!(seen.as_deref(), Some("ancien-mot-de-passe"));
}

fn matched(m: &mut Member, origin: &str) -> Vec<(Id16, Id16)> {
    match m.core.handle(Request::Match {
        origin: origin.to_owned(),
        logins: false,
    }) {
        Ok(Reply::Matches(entries)) => entries.iter().map(|e| (e.locker, e.id)).collect(),
        other => panic!("unexpected {other:?}"),
    }
}

fn filled_password(
    m: &mut Member,
    (locker, id): (Id16, Id16),
    origin: &str,
) -> Result<String, ErrorCode> {
    match m.core.handle(Request::Fill {
        locker,
        id,
        origin: origin.to_owned(),
        login: None,
    }) {
        Ok(Reply::Filled { password, .. }) => Ok(password.to_string()),
        Ok(other) => panic!("unexpected {other:?}"),
        Err(e) => Err(e.code),
    }
}

/// `Match` and `Fill` see the readable shared lockers (ADR 0092 § 5), with the same rules as
/// the personal ones: exact host, active secret.
#[test]
fn a_shared_secret_is_matched_and_filled_on_its_exact_host() {
    let tmp = tempdir();
    let (_server, mut members, locker) = joined(tmp.path(), &["alice", "bob"]);
    let bob_id = members[1].id;
    let bob_fp = members[1].fingerprint.clone();
    let alice = &mut members[0];
    let Reply::Created { id: secret, .. } = alice
        .core
        .handle(Request::Create {
            locker: Some(locker),
            secret_type: SecretType::Password,
            fields: vec![
                (Field::Title, ApiValue::Text(z("Instagram"))),
                (Field::Username, ApiValue::Text(z("moi"))),
                (Field::Password, ApiValue::Text(z("mot-de-passe-partage"))),
            ],
            urls: vec![z("https://www.instagram.com/accounts/login/")],
            tags: Vec::new(),
        })
        .unwrap()
    else {
        panic!("created expected");
    };
    grant(alice, locker, bob_id, Role::Reader, Some(&bob_fp)).unwrap();
    assert!(alice.sync().iter().all(|r| r.refused == 0));
    members[1].sync();

    for m in members.iter_mut() {
        // The exact host only: neither the parent domain nor another subdomain.
        assert_eq!(
            matched(m, "https://www.instagram.com"),
            vec![(locker, secret)]
        );
        assert!(matched(m, "https://instagram.com").is_empty());
        assert!(matched(m, "https://help.instagram.com").is_empty());
        assert_eq!(
            filled_password(m, (locker, secret), "https://www.instagram.com").unwrap(),
            "mot-de-passe-partage"
        );
        assert_eq!(
            filled_password(m, (locker, secret), "https://instagram.com"),
            Err(ErrorCode::NotFound)
        );
    }

    // In the trash: neither matched nor filled, here nor after synchronisation.
    members[0]
        .core
        .handle(Request::Delete {
            selector: Selector::Id { locker, id: secret },
            purge: false,
        })
        .unwrap();
    assert!(members[0].sync().iter().all(|r| r.refused == 0));
    members[1].sync();
    for m in members.iter_mut() {
        assert!(matched(m, "https://www.instagram.com").is_empty());
        assert_eq!(
            filled_password(m, (locker, secret), "https://www.instagram.com"),
            Err(ErrorCode::NotFound)
        );
    }
}

const PASSKEY_ORIGIN: &str = "https://login.forge.example";
const PASSKEY_RP: &str = "forge.example";

fn passkey_args(locker: Option<Id16>, exclude: Vec<Vec<u8>>) -> PasskeyRequest {
    PasskeyRequest::Create(Box::new(CreateArgs {
        origin: PASSKEY_ORIGIN.to_owned(),
        rp_id: PASSKEY_RP.to_owned(),
        challenge: vec![0x11; 32],
        user_id: vec![0xa5; 16],
        user_name: z("alice@forge.example"),
        display_name: None,
        algorithms: vec![-7],
        exclude,
        uv: UserVerification::Preferred,
        rp_name: Some(z("Forge")),
        locker,
        folder: None,
    }))
}

fn passkey_candidates(m: &mut Member, rp_id: &str, allow: Vec<Vec<u8>>) -> Vec<Candidate> {
    match m
        .core
        .handle_passkey(PasskeyRequest::Candidates {
            origin: format!("https://login.{rp_id}"),
            rp_id: rp_id.to_owned(),
            allow,
        })
        .unwrap()
    {
        PasskeyReply::Candidates(list) => list,
        other => panic!("unexpected {other:?}"),
    }
}

fn passkey_assert(m: &mut Member, (locker, id): (Id16, Id16)) -> Result<Vec<u8>, PasskeyCode> {
    match m.core.handle_passkey(PasskeyRequest::Assert {
        origin: PASSKEY_ORIGIN.to_owned(),
        rp_id: PASSKEY_RP.to_owned(),
        challenge: vec![0x22; 32],
        locker,
        id,
        uv: UserVerification::Preferred,
    })? {
        PasskeyReply::Assertion(a) => Ok(a.credential_id),
        other => panic!("unexpected {other:?}"),
    }
}

/// A passkey of a shared locker is offered, signs and is excluded like a personal one, for
/// every member who reads the locker; moved there from the personal locker, it stays usable.
#[test]
fn a_shared_passkey_is_offered_signs_and_is_excluded() {
    let tmp = tempdir();
    let (_server, mut members, locker) = joined(tmp.path(), &["alice", "bob"]);
    let bob_id = members[1].id;
    let bob_fp = members[1].fingerprint.clone();
    let alice = &mut members[0];

    // Created in the personal locker, then moved to the shared one.
    let PasskeyReply::Created(created) = alice
        .core
        .handle_passkey(passkey_args(None, Vec::new()))
        .unwrap()
    else {
        panic!("created expected");
    };
    let cred = created.credential_id.clone();
    let TransferReply::Transferred { results, .. } = alice
        .core
        .handle_transfer(TransferRequest::Transfer {
            from: created.locker,
            secrets: vec![created.id],
            to: locker,
            folder: None,
            approved: Vec::new(),
        })
        .unwrap()
    else {
        panic!("transferred expected");
    };
    let Outcome::Moved { id } = results[0].1 else {
        panic!("moved expected: {results:?}");
    };

    grant(alice, locker, bob_id, Role::Reader, Some(&bob_fp)).unwrap();
    assert!(alice.sync().iter().all(|r| r.refused == 0));
    members[1].sync();

    for m in members.iter_mut() {
        // Once only: the original is in the trash.
        for allow in [Vec::new(), vec![cred.clone()]] {
            let list = passkey_candidates(m, PASSKEY_RP, allow);
            assert_eq!(list.len(), 1);
            assert_eq!((list[0].locker, list[0].id), (locker, id));
            assert_eq!(list[0].credential_id, cred);
        }
        assert!(passkey_candidates(m, PASSKEY_RP, vec![vec![7; 16]]).is_empty());
        assert!(passkey_candidates(m, "autre.example", Vec::new()).is_empty());
        assert_eq!(passkey_assert(m, (locker, id)).unwrap(), cred);
        assert!(matches!(
            m.core
                .handle_passkey(passkey_args(None, vec![cred.clone()])),
            Err(PasskeyCode::CredentialExcluded)
        ));
    }

    // In the trash: neither offered nor used, here nor after synchronisation.
    members[0]
        .core
        .handle(Request::Delete {
            selector: Selector::Id { locker, id },
            purge: false,
        })
        .unwrap();
    assert!(members[0].sync().iter().all(|r| r.refused == 0));
    members[1].sync();
    for m in members.iter_mut() {
        assert!(passkey_candidates(m, PASSKEY_RP, Vec::new()).is_empty());
        assert!(passkey_assert(m, (locker, id)).is_err());
    }
}

/// Application links in a shared locker (version 21, ADR 0092 § 3): the link written by a
/// member who edits reaches the others, who are then matched and filled for exactly that
/// application; a reader cannot write one.
#[test]
fn a_shared_secret_is_matched_and_filled_in_its_linked_application() {
    use hirzla_core::proto::SetChanges;
    use hirzla_vault::secret::{AppLink, AppPlatform};
    let tmp = tempdir();
    let (_server, mut members, locker) = joined(tmp.path(), &["alice", "bob"]);
    let bob_id = members[1].id;
    let bob_fp = members[1].fingerprint.clone();
    let app = |byte: u8| AppLink {
        platform: AppPlatform::Android,
        id: "com.instagram.android".to_owned(),
        fingerprint: [byte; 32],
    };
    let link = |m: &mut Member, id: Id16, add: Vec<AppLink>, remove: Vec<AppLink>| {
        m.core.handle(Request::Update {
            selector: Selector::Id { locker, id },
            set: Vec::new(),
            clear: Vec::new(),
            sets: SetChanges {
                add_apps: add,
                remove_apps: remove,
                ..SetChanges::default()
            },
        })
    };
    let matched_app = |m: &mut Member, a: &AppLink| match m.core.handle(Request::MatchApp {
        app: a.clone(),
        logins: false,
    }) {
        Ok(Reply::Matches(entries)) => entries.iter().map(|e| (e.locker, e.id)).collect::<Vec<_>>(),
        other => panic!("unexpected {other:?}"),
    };
    let filled_in = |m: &mut Member, id: Id16, a: &AppLink| match m.core.handle(Request::FillApp {
        locker,
        id,
        app: a.clone(),
        login: None,
    }) {
        Ok(Reply::Filled { password, .. }) => Ok(password.to_string()),
        Ok(other) => panic!("unexpected {other:?}"),
        Err(e) => Err(e.code),
    };
    let links = |m: &mut Member, id: Id16| match m.core.handle(Request::ReadApps {
        selector: Selector::Id { locker, id },
    }) {
        Ok(Reply::Apps(a)) => a,
        other => panic!("unexpected {other:?}"),
    };

    let alice = &mut members[0];
    let Reply::Created { id: secret, .. } = alice
        .core
        .handle(Request::Create {
            locker: Some(locker),
            secret_type: SecretType::Password,
            fields: vec![
                (Field::Title, ApiValue::Text(z("Instagram"))),
                (Field::Username, ApiValue::Text(z("moi"))),
                (Field::Password, ApiValue::Text(z("mot-de-passe-partage"))),
            ],
            urls: Vec::new(),
            tags: Vec::new(),
        })
        .unwrap()
    else {
        panic!("created expected");
    };
    grant(alice, locker, bob_id, Role::Reader, Some(&bob_fp)).unwrap();
    link(alice, secret, vec![app(1)], Vec::new()).unwrap();
    assert!(alice.sync().iter().all(|r| r.refused == 0));
    members[1].sync();

    for m in members.iter_mut() {
        assert_eq!(matched_app(m, &app(1)), vec![(locker, secret)]);
        assert!(links(m, secret) == [app(1)]);
        assert_eq!(
            filled_in(m, secret, &app(1)).unwrap(),
            "mot-de-passe-partage"
        );
        // The same package under another signing key gets nothing.
        assert!(matched_app(m, &app(2)).is_empty());
        assert_eq!(filled_in(m, secret, &app(2)), Err(ErrorCode::NotFound));
    }

    // A reader cannot link an application: his copy and the others' stay as they were.
    assert!(link(&mut members[1], secret, vec![app(2)], Vec::new()).is_err());
    assert!(links(&mut members[1], secret) == [app(1)]);
    assert!(matched_app(&mut members[1], &app(2)).is_empty());

    // Removed by the member who edits: gone for the reader after synchronisation.
    link(&mut members[0], secret, Vec::new(), vec![app(1)]).unwrap();
    assert!(members[0].sync().iter().all(|r| r.refused == 0));
    members[1].sync();
    for m in members.iter_mut() {
        assert!(matched_app(m, &app(1)).is_empty());
        assert!(links(m, secret).is_empty());
        assert_eq!(filled_in(m, secret, &app(1)), Err(ErrorCode::NotFound));
    }
}

/// Other logins in a shared locker (version 24, ADR 0107): written by a member who edits,
/// found, listed and filled by a reader, who cannot add one.
#[test]
fn other_logins_travel_in_a_shared_locker() {
    use hirzla_core::proto::SetChanges;
    use hirzla_vault::secret::Login;
    let tmp = tempdir();
    let (_server, mut members, locker) = joined(tmp.path(), &["alice", "bob"]);
    let bob_id = members[1].id;
    let bob_fp = members[1].fingerprint.clone();
    let phone = Login::new("06 12 34 56 78", Some("téléphone"));
    let mail = Login::new("moi@shop.example", None);
    let alice = &mut members[0];
    let Reply::Created { id, .. } = alice
        .core
        .handle(Request::CreateIn {
            locker,
            folder: None,
            secret_type: SecretType::Password,
            fields: vec![
                (Field::Title, ApiValue::Text(z("Boutique"))),
                (Field::Username, ApiValue::Text(z("moi"))),
                (Field::Password, ApiValue::Text(z("mot-de-passe-partage"))),
            ],
            urls: vec![z("https://shop.example")],
            tags: Vec::new(),
            logins: vec![mail.clone()],
        })
        .unwrap()
    else {
        panic!("created expected");
    };
    grant(alice, locker, bob_id, Role::Reader, Some(&bob_fp)).unwrap();
    let add = |m: &mut Member, l: &Login| {
        m.core.handle(Request::Update {
            selector: Selector::Id { locker, id },
            set: Vec::new(),
            clear: Vec::new(),
            sets: SetChanges {
                add_logins: vec![l.clone()],
                ..SetChanges::default()
            },
        })
    };
    add(alice, &phone).unwrap();
    assert!(alice.sync().iter().all(|r| r.refused == 0));
    members[1].sync();
    let expected = [mail, phone.clone()];
    for m in members.iter_mut() {
        match m.core.handle(Request::ReadLogins {
            selector: Selector::Id { locker, id },
        }) {
            Ok(Reply::Logins(l)) => assert!(l == expected),
            other => panic!("unexpected {other:?}"),
        }
        match m.core.handle(Request::List {
            query: Some(z("12 34")),
            include_trash: false,
            logins: true,
        }) {
            Ok(Reply::List { entries, .. }) => {
                assert!(entries.len() == 1 && entries[0].logins == expected);
            }
            other => panic!("unexpected {other:?}"),
        }
        let mut fill = |login: &str| {
            m.core.handle(Request::Fill {
                locker,
                id,
                origin: "https://shop.example".into(),
                login: Some(z(login)),
            })
        };
        assert!(matches!(
            fill(&phone.value),
            Ok(Reply::Filled { username: Some(u), .. }) if u == phone.value
        ));
        assert_eq!(fill("eve").unwrap_err().code, ErrorCode::NotFound);
    }
    assert!(add(&mut members[1], &Login::new("bob", None)).is_err());
}

/// Destination of a new secret (version 19, HIR-44, `docs/api-locale.md` § 28): a shared
/// locker is offered to the members who write in it, with its folders, and a reader can
/// neither see it as a destination nor create in it.
#[test]
fn save_targets_offer_shared_lockers_to_writers_only() {
    let tmp = tempdir();
    let (_server, mut members, locker) = joined(tmp.path(), &["alice", "bob"]);
    let bob_id = members[1].id;
    let bob_fp = members[1].fingerprint.clone();
    let targets = |m: &mut Member| match m.core.handle(Request::SaveTargets).unwrap() {
        Reply::SaveTargets(t) => t,
        other => panic!("unexpected {other:?}"),
    };
    let create_in = |m: &mut Member, folder| {
        m.core.handle(Request::CreateIn {
            locker,
            folder,
            secret_type: SecretType::Password,
            fields: vec![
                (Field::Title, ApiValue::Text(z("Boutique"))),
                (Field::Password, ApiValue::Text(z("mot-de-passe-partage"))),
            ],
            urls: vec![z("https://shop.example")],
            tags: Vec::new(),
            logins: Vec::new(),
        })
    };
    let alice = &mut members[0];
    let folder = match alice
        .core
        .handle_folder(FolderRequest::Create {
            locker,
            name: z("Achats"),
            parent: None,
        })
        .unwrap()
    {
        FolderReply::Created(id) => id,
        other => panic!("unexpected {other:?}"),
    };
    // The personal locker first, then the shared one with its folder.
    let t = targets(alice);
    assert!(t[0].personal);
    let shared = t.iter().find(|x| x.locker == locker).unwrap();
    assert!(!shared.personal);
    assert!(shared.folders.iter().any(|f| f.id == folder));
    let Reply::Created { id, .. } = create_in(alice, Some(folder)).unwrap() else {
        panic!("created expected");
    };
    let placed = match alice
        .core
        .handle_folder(FolderRequest::Tree {
            locker: Some(locker),
        })
        .unwrap()
    {
        FolderReply::Trees(t) => t[0].placements.clone(),
        other => panic!("unexpected {other:?}"),
    };
    assert!(placed.contains(&(id, folder)));
    assert_eq!(
        create_in(alice, Some([9; 16])).unwrap_err().code,
        ErrorCode::InvalidInput
    );

    grant(alice, locker, bob_id, Role::Reader, Some(&bob_fp)).unwrap();
    assert!(alice.sync().iter().all(|r| r.refused == 0));
    let bob = &mut members[1];
    bob.sync();
    assert!(bob
        .core
        .handle(Request::List {
            query: None,
            include_trash: false,
            logins: false
        })
        .is_ok());
    let t = targets(bob);
    assert!(t.iter().all(|x| x.locker != locker));
    assert!(t.iter().any(|x| x.personal));
    assert_eq!(
        create_in(bob, None).unwrap_err().code,
        ErrorCode::InvalidInput
    );
}

/// Refusals: unexpected server fingerprint (nothing stored), requests before joining,
/// unknown member, locker unknown, browser-only errors kept for the vault.
#[test]
fn refusals() {
    let tmp = tempdir();
    let server = Server::start(tmp.path());
    let mut alice = Member::new(tmp.path(), "alice");
    server.register(&alice.member_keys);
    // Carol has a vault but no account on the server.
    let mut carol = Member::new(tmp.path(), "carol");

    // Not joined.
    assert_eq!(
        alice.server(ServerRequest::ServerSync),
        Err(ServerCode::NotJoined)
    );
    assert_eq!(
        alice.server(ServerRequest::SharedLockerCreate { name: z("X") }),
        Err(ServerCode::NotJoined)
    );
    assert_eq!(
        alice.server(ServerRequest::ServerConfirm {
            fingerprint: "AAAAAAAAAAAAAAAAAAAA".into()
        }),
        Err(ServerCode::NotJoined)
    );

    // Unexpected fingerprint: refused before any authentication, nothing stored.
    assert_eq!(
        alice.join(&server, Some("AAAAAAAAAAAAAAAAAAAA")),
        Err(ServerCode::FingerprintMismatch)
    );
    assert!(!annex_path(&alice.vault).exists());
    assert!(matches!(
        alice.server(ServerRequest::ServerStatus),
        Ok(ServerReply::Status { server: None, .. })
    ));

    // A wrong CA: the TLS certificate does not verify.
    let other = tempdir();
    let other_ca = std::fs::read(Pki::new(other.path()).ca).unwrap();
    assert_eq!(
        alice.server(ServerRequest::ServerJoin {
            url: server.url(),
            roots: other_ca,
            fingerprint: None,
        }),
        Err(ServerCode::ServerUnreachable)
    );
    assert!(!annex_path(&alice.vault).exists());

    // A malformed address or CA.
    assert_eq!(
        alice.server(ServerRequest::ServerJoin {
            url: "https://exemple.test".into(),
            roots: server.ca_pem.clone(),
            fingerprint: None,
        }),
        Err(ServerCode::General(ErrorCode::InvalidInput))
    );
    assert_eq!(
        alice.server(ServerRequest::ServerJoin {
            url: server.url(),
            roots: b"pas un certificat".to_vec(),
            fingerprint: None,
        }),
        Err(ServerCode::General(ErrorCode::InvalidInput))
    );

    // Alice joins for real; Carol, without an account, joins but is not authenticated.
    alice.join(&server, None).unwrap();
    let fp = server_fingerprint(&mut alice);
    alice
        .server(ServerRequest::ServerConfirm {
            fingerprint: fp.clone(),
        })
        .unwrap();
    let ServerReply::Joined { account, .. } = carol.join(&server, Some(&fp)).unwrap() else {
        panic!("joined expected");
    };
    assert!(!account);
    assert!(matches!(
        carol.server(ServerRequest::ServerSync),
        Err(ServerCode::ServerUnreachable | ServerCode::ServerRefused(_))
    ));

    let ServerReply::LockerCreated(locker) = alice
        .server(ServerRequest::SharedLockerCreate { name: z("Ops") })
        .unwrap()
    else {
        panic!("locker expected");
    };
    // Carol is unknown to the server's directory; so is a random member.
    assert_eq!(
        grant(&mut alice, locker, carol.id, Role::Reader, None),
        Err(ServerCode::UnknownMember)
    );
    assert_eq!(
        grant(&mut alice, locker, [7; 16], Role::Reader, None),
        Err(ServerCode::UnknownMember)
    );
    // Unknown locker; removing someone who is not a member.
    assert_eq!(
        grant(&mut alice, [9; 16], carol.id, Role::Reader, None),
        Err(ServerCode::General(ErrorCode::NotFound))
    );
    assert_eq!(
        alice.server(ServerRequest::RoleRevoke {
            locker,
            member: carol.id
        }),
        Err(ServerCode::General(ErrorCode::NotFound))
    );
    // Empty locker name.
    assert_eq!(
        alice.server(ServerRequest::SharedLockerCreate { name: z("") }),
        Err(ServerCode::General(ErrorCode::InvalidInput))
    );

    // Locked: every server mode request is refused with the general code.
    alice.core.handle(Request::Lock).unwrap();
    assert_eq!(
        alice.server(ServerRequest::ServerStatus),
        Err(ServerCode::General(ErrorCode::Locked))
    );

    // Reopened: the annex is read back, the locker is still there.
    alice
        .core
        .handle(Request::Unlock {
            password: z(PASSWORD),
        })
        .unwrap();
    let ServerReply::Status {
        server: s,
        lockers,
        last_sync_ms,
        keylog,
    } = alice.server(ServerRequest::ServerStatus).unwrap()
    else {
        panic!("status expected");
    };
    assert_eq!(s.map(|s| (s.2, s.3)), Some((fp, true)));
    // Not kept across a lock (ADR 0041); the key log is (ADR 0040), sound.
    assert_eq!(last_sync_ms, None);
    let keylog = keylog.unwrap();
    assert!(keylog.entries > 0);
    assert_eq!(keylog.suspect, None);
    assert!(keylog.alerts.is_empty());
    assert!(lockers
        .iter()
        .any(|l| l.id == locker && l.role == Some(Role::Owner) && l.unsent == 0));
}

/// Alice, Bob and Carol on a verified server, Alice owner of a shared locker where Bob reads.
fn three_members(tmp: &Path) -> (Server, Member, Member, Member, Id16) {
    let server = Server::start(tmp);
    let mut alice = Member::new(tmp, "alice");
    let mut bob = Member::new(tmp, "bob");
    let mut carol = Member::new(tmp, "carol");
    for m in [&alice, &bob, &carol] {
        server.register(&m.member_keys);
    }
    alice.join(&server, None).unwrap();
    let fp = server_fingerprint(&mut alice);
    alice
        .server(ServerRequest::ServerConfirm {
            fingerprint: fp.clone(),
        })
        .unwrap();
    bob.join(&server, Some(&fp)).unwrap();
    carol.join(&server, Some(&fp)).unwrap();
    let ServerReply::LockerCreated(locker) = alice
        .server(ServerRequest::SharedLockerCreate {
            name: z("Historique"),
        })
        .unwrap()
    else {
        panic!("locker expected");
    };
    grant(&mut alice, locker, bob.id, Role::Reader, None).unwrap();
    (server, alice, bob, carol, locker)
}

fn annex_len(m: &Member) -> u64 {
    std::fs::metadata(annex_path(&m.vault)).unwrap().len()
}

fn clean(m: &mut Member, locker: Id16) {
    let st = m.status();
    let l = st.iter().find(|l| l.id == locker).expect("locker listed");
    assert!(l.access, "still served");
    assert_eq!((l.pending, l.quarantined, l.unsent), (0, 0, 0));
}

/// Compaction is active in Server mode (ADR 0017, ADR 0040): Alice's core compacts once
/// enough versions are prunable; nothing is pruned while Bob has not received and
/// acknowledged everything, whatever the restarts; then every device prunes, keeps the causal
/// past across restarts of its core, and Carol, who joins afterwards, reads from the stubs.
#[test]
fn compaction_in_server_mode_survives_core_restarts() {
    let tmp = tempdir();
    let (server, mut alice, mut bob, mut carol, locker) = three_members(tmp.path());
    let secret = alice.create(locker, "Routeur", "v0").unwrap();
    // 20 versions are kept by default (`sync-protocol.md` § 10.1).
    let last = 20 + COMPACT_MIN;
    for i in 1..=last {
        alice.update(locker, secret, &format!("v{i}")).unwrap();
    }
    assert!(alice.sync().iter().all(|r| r.refused == 0 && r.access));
    // Alice compacted and acknowledged; Bob has received nothing: nothing is stable.
    assert_eq!(server.pruned_in(&locker), 0);
    alice.restart();
    alice.sync();
    assert_eq!(server.pruned_in(&locker), 0, "Bob has not acknowledged");
    clean(&mut alice, locker);

    // Bob receives everything, verifies the `Compact`, acknowledges: it becomes stable, and
    // Bob prunes at once.
    bob.sync();
    let pruned = server.pruned_in(&locker);
    assert!(pruned >= COMPACT_MIN, "{pruned} stubs");
    bob.restart();
    assert_eq!(bob.password(locker, secret).unwrap(), format!("v{last}"));
    clean(&mut bob, locker);

    // Alice learns it at her next synchronisation: her annex shrinks, her state does not.
    let before = annex_len(&alice);
    alice.sync();
    assert!(annex_len(&alice) < before, "pruned bodies left the annex");
    alice.restart();
    assert_eq!(alice.password(locker, secret).unwrap(), format!("v{last}"));
    clean(&mut alice, locker);
    // Nothing more to compact: a second synchronisation emits nothing.
    assert!(alice.sync().iter().all(|r| r.sent == 0));

    // Writing after the pruning still works across restarts.
    alice.update(locker, secret, "après").unwrap();
    alice.restart();
    alice.sync();
    bob.sync();
    assert_eq!(bob.password(locker, secret).unwrap(), "après");

    // Carol joins afterwards: stubs and the `Compact` give her the same secret, also after a
    // restart of her core and of the server (deferred purge at start).
    grant(&mut alice, locker, carol.id, Role::Reader, None).unwrap();
    carol.sync();
    assert_eq!(carol.password(locker, secret).unwrap(), "après");
    carol.restart();
    assert_eq!(carol.password(locker, secret).unwrap(), "après");
    clean(&mut carol, locker);
    let server = server.restart();
    assert_eq!(server.pruned_in(&locker), pruned);
    for m in [&mut alice, &mut bob, &mut carol] {
        assert!(m.sync().iter().all(|r| r.refused == 0 && r.access));
        assert_eq!(m.password(locker, secret).unwrap(), "après");
        clean(m, locker);
    }
}

/// The local key log survives a restart of the core (`transparence.md` § 12, point 9): a
/// server restored from an old backup shows a smaller head, which the restarted core detects
/// (§ 6.7) instead of trusting it as a first contact; sharing stops, for good.
#[test]
fn a_server_rolled_back_is_detected_after_a_core_restart() {
    let tmp = tempdir();
    let server = Server::start(tmp.path());
    let mut alice = Member::new(tmp.path(), "alice");
    let mut bob = Member::new(tmp.path(), "bob");
    server.register(&alice.member_keys);
    alice.join(&server, None).unwrap();
    let fp = server_fingerprint(&mut alice);
    alice
        .server(ServerRequest::ServerConfirm {
            fingerprint: fp.clone(),
        })
        .unwrap();
    alice.sync();
    let backup = tmp.path().join("sauvegarde");
    copy_tree(&server.data, &backup);

    // The log grows: Bob's account and device.
    server.register(&bob.member_keys);
    bob.join(&server, Some(&fp)).unwrap();
    alice.sync();
    alice.restart();

    // The server is restored from the backup: its log goes back two entries.
    let server = server.restore(&backup);
    // Synchronisation goes on (the operations verify by themselves) ...
    alice.sync();
    // ... but sharing stops: no new locker, no new grant.
    assert_eq!(
        alice.server(ServerRequest::SharedLockerCreate { name: z("Après") }),
        Err(ServerCode::KeyLogRejected)
    );
    // A suspect log never becomes sound again by itself, not even after a restart.
    alice.restart();
    alice.sync();
    assert_eq!(
        alice.server(ServerRequest::SharedLockerCreate { name: z("Après") }),
        Err(ServerCode::KeyLogRejected)
    );
    // `ServerStatus` says so, with the reason (ADR 0041).
    match alice.server(ServerRequest::ServerStatus).unwrap() {
        ServerReply::Status {
            keylog: Some(k), ..
        } => assert_eq!(k.suspect, Some(SuspectReason::SizeDecrease)),
        other => panic!("unexpected {other:?}"),
    }
    drop(server);
}

/// The annex is sealed and bound to its vault: a byte changed, a file cut or an annex of
/// another vault leaves the server mode unavailable (the vault itself still opens), and
/// nothing is sent with a state that does not open.
#[test]
fn an_altered_annex_is_refused() {
    let tmp = tempdir();
    let (_server, mut alice, mut bob, _carol, locker) = three_members(tmp.path());
    let secret = alice.create(locker, "Routeur", "v0").unwrap();
    alice.sync();
    bob.sync();
    let path = annex_path(&alice.vault);
    let good = std::fs::read(&path).unwrap();

    // One byte changed.
    let mut bad = good.clone();
    let i = bad.len() / 2;
    bad[i] ^= 1;
    std::fs::write(&path, &bad).unwrap();
    alice.restart();
    assert_eq!(
        alice.server(ServerRequest::ServerStatus),
        Err(ServerCode::General(ErrorCode::Corrupt))
    );
    assert_eq!(
        alice.server(ServerRequest::ServerSync),
        Err(ServerCode::General(ErrorCode::Corrupt))
    );
    // The vault opens: its own lockers stay readable.
    assert!(alice
        .core
        .handle(Request::List {
            query: None,
            include_trash: false,
            logins: false
        })
        .is_ok());

    // Cut short.
    std::fs::write(&path, &good[..good.len() - 16]).unwrap();
    alice.restart();
    assert_eq!(
        alice.server(ServerRequest::ServerStatus),
        Err(ServerCode::General(ErrorCode::Corrupt))
    );

    // Bob's annex, copied next to Alice's vault: bound to Bob's vault, it does not open.
    std::fs::copy(annex_path(&bob.vault), &path).unwrap();
    alice.restart();
    assert_eq!(
        alice.server(ServerRequest::ServerStatus),
        Err(ServerCode::General(ErrorCode::Corrupt))
    );

    // The good one back: everything is there.
    std::fs::write(&path, &good).unwrap();
    alice.restart();
    clean(&mut alice, locker);
    assert_eq!(alice.password(locker, secret).unwrap(), "v0");
}

// -----------------------------------------------------------------------------------------
// Governance (ADR 0044, ADR 0045, ADR 0046)
// -----------------------------------------------------------------------------------------

/// Members on a verified server, each joined; the first creates a shared locker.
fn joined(tmp: &Path, names: &[&str]) -> (Server, Vec<Member>, Id16) {
    let server = Server::start(tmp);
    let mut members: Vec<Member> = names.iter().map(|n| Member::new(tmp, n)).collect();
    for m in &members {
        server.register(&m.member_keys);
    }
    members[0].join(&server, None).unwrap();
    let fp = server_fingerprint(&mut members[0]);
    members[0]
        .server(ServerRequest::ServerConfirm {
            fingerprint: fp.clone(),
        })
        .unwrap();
    for m in members.iter_mut().skip(1) {
        m.join(&server, Some(&fp)).unwrap();
    }
    let ServerReply::LockerCreated(locker) = members[0]
        .server(ServerRequest::SharedLockerCreate { name: z("Racine") })
        .unwrap()
    else {
        panic!("locker expected");
    };
    (server, members, locker)
}

fn request(reply: Result<ServerReply, ServerCode>) -> QuorumState {
    match reply {
        Ok(ServerReply::Request(q)) => q,
        other => panic!("request expected, got {other:?}"),
    }
}

fn approve(m: &mut Member, offer: &str) -> Result<String, ServerCode> {
    match m.server(ServerRequest::QuorumApprove {
        offer: offer.to_owned(),
    })? {
        ServerReply::Approved(t) => Ok(t),
        other => panic!("approval expected, got {other:?}"),
    }
}

fn collect(m: &mut Member, token: &str) -> Result<ServerReply, ServerCode> {
    m.server(ServerRequest::QuorumCollect {
        token: token.to_owned(),
    })
}

fn prepare(
    m: &mut Member,
    locker: Id16,
    action: QuorumAction,
    target: Option<Id16>,
    detail: Option<u64>,
) -> Result<ServerReply, ServerCode> {
    m.server(ServerRequest::QuorumPrepare {
        locker,
        action,
        target,
        detail,
    })
}

fn quorum_of(m: &mut Member, locker: Id16) -> (Option<u64>, Vec<Id16>) {
    match m.server(ServerRequest::LockerMembers { locker }).unwrap() {
        ServerReply::Members {
            quorum, members, ..
        } => (quorum, members.iter().map(|i| i.member).collect()),
        other => panic!("unexpected {other:?}"),
    }
}

fn inspect(m: &mut Member, offer: &str) -> ServerReply {
    m.server(ServerRequest::QuorumInspect {
        offer: offer.to_owned(),
    })
    .unwrap()
}

/// Bob, a junior owner, removes Alice, the senior one, with Carol's approval; every refusal
/// on the way: quorum not met, the target and a reader cannot sign, a forged approval from a
/// reader, an approval replayed or carried over to another request, an action that needs
/// none. Then Bob raises the quorum with Carol's approval.
#[test]
fn quorum_removes_the_senior_owner() {
    let tmp = tempdir();
    let (_server, mut m, locker) = joined(tmp.path(), &["alice", "bob", "carol", "dave"]);
    let [alice, bob, carol, dave] = &mut m[..] else {
        unreachable!()
    };
    let ids = (alice.id, bob.id, carol.id, dave.id);
    grant(alice, locker, ids.1, Role::Owner, None).unwrap();
    grant(alice, locker, ids.2, Role::Owner, None).unwrap();
    grant(alice, locker, ids.3, Role::Reader, None).unwrap();
    bob.sync();
    carol.sync();
    dave.sync();
    assert_eq!(quorum_of(bob, locker).0, Some(2));

    use QuorumAction::{OwnerRemoval, OwnerRoleChange, Policy};
    let invalid = Err(ServerCode::General(ErrorCode::InvalidInput));
    // Alice is the senior owner: removing Bob takes no approval.
    assert_eq!(
        prepare(alice, locker, OwnerRemoval, Some(ids.1), None),
        invalid
    );
    // A malformed request; a target who is not an owner.
    assert_eq!(prepare(bob, locker, OwnerRemoval, None, None), invalid);
    assert_eq!(
        prepare(bob, locker, OwnerRemoval, Some(ids.3), None),
        invalid
    );
    assert_eq!(prepare(bob, locker, Policy, None, Some(1)), invalid);
    // A reader cannot prepare anything.
    assert_eq!(
        prepare(dave, locker, Policy, None, Some(3)),
        Err(ServerCode::Forbidden)
    );

    let q = request(prepare(bob, locker, OwnerRemoval, Some(ids.0), None));
    assert_eq!((q.counted.clone(), q.required), (vec![ids.1], 2));
    assert!(q.offer.starts_with("hirzla-demande:"));
    // Not enough approvals yet.
    assert_eq!(
        bob.server(ServerRequest::QuorumApply { request: q.request }),
        Err(ServerCode::QuorumNotMet(1, 2))
    );

    // The target and a reader cannot sign; the target sees the request for what it is.
    match inspect(alice, &q.offer) {
        ServerReply::Inspected {
            target,
            issuer,
            can_sign,
            ..
        } => assert_eq!((target, issuer, can_sign), (Some(ids.0), ids.1, false)),
        other => panic!("unexpected {other:?}"),
    }
    assert_eq!(approve(alice, &q.offer), Err(ServerCode::Forbidden));
    assert_eq!(approve(dave, &q.offer), Err(ServerCode::Forbidden));
    // An altered offer is not even read.
    let mut altered: Vec<char> = q.offer.chars().collect();
    let i = altered.len() / 2;
    altered[i] = if altered[i] == 'A' { 'B' } else { 'A' };
    let altered: String = altered.into_iter().collect();
    assert_eq!(approve(carol, &altered), Err(ServerCode::ApprovalInvalid));

    // Dave forges an approval with his own device, outside the core's checks.
    dave.core.handle(Request::Lock).unwrap();
    let offer = ApprovalOffer::decode(&q.offer).unwrap();
    let device = dave.device();
    let forged = ApprovalToken {
        locker_id: locker,
        request_id: q.request,
        approval: device
            .approve(&ApprovalRequest {
                locker_id: locker,
                request_id: q.request,
                action: SensitiveAction::OwnerRemoval,
                target: offer.target,
                detail: None,
                issuer: ids.1,
                approver_member: ids.3,
                approver_device: device.device_id(),
                rules_hash: None,
            })
            .unwrap(),
    }
    .encode()
    .unwrap();
    assert_eq!(collect(bob, &forged), Err(ServerCode::ApprovalInvalid));

    // Carol reads, then signs.
    match inspect(carol, &q.offer) {
        ServerReply::Inspected {
            name,
            action,
            can_sign,
            issuer_fingerprint,
            ..
        } => {
            assert_eq!(name.as_deref().map(String::as_str), Some("Racine"));
            assert_eq!(action, OwnerRemoval);
            assert!(can_sign);
            assert_eq!(
                issuer_fingerprint.as_deref(),
                Some(bob.fingerprint.as_str())
            );
        }
        other => panic!("unexpected {other:?}"),
    }
    let token = approve(carol, &q.offer).unwrap();
    assert!(token.starts_with("hirzla-accord:"));

    // Carried over to another request of the same locker: the signature does not hold.
    let other = request(prepare(
        bob,
        locker,
        OwnerRoleChange,
        Some(ids.0),
        Some(Role::Editor.code()),
    ));
    let mut moved = ApprovalToken::decode(&token).unwrap();
    moved.request_id = other.request;
    assert_eq!(
        collect(bob, &moved.encode().unwrap()),
        Err(ServerCode::ApprovalInvalid)
    );
    // The request lives on Bob's core only.
    assert_eq!(
        collect(carol, &token),
        Err(ServerCode::General(ErrorCode::NotFound))
    );

    let q2 = request(collect(bob, &token));
    assert_eq!((q2.counted.clone(), q2.required), (vec![ids.1, ids.2], 2));
    // Replayed: refused.
    assert_eq!(collect(bob, &token), Err(ServerCode::ApprovalInvalid));
    match bob
        .server(ServerRequest::QuorumList { locker: None })
        .unwrap()
    {
        ServerReply::Requests(r) => assert_eq!(r.len(), 2),
        other => panic!("unexpected {other:?}"),
    }
    bob.server(ServerRequest::QuorumCancel {
        request: other.request,
    })
    .unwrap();
    assert_eq!(
        bob.server(ServerRequest::QuorumCancel {
            request: other.request,
        }),
        Err(ServerCode::General(ErrorCode::NotFound))
    );

    // Restarted, the request is still there with its approval (annex v3).
    bob.restart();
    match bob
        .server(ServerRequest::QuorumList {
            locker: Some(locker),
        })
        .unwrap()
    {
        ServerReply::Requests(r) => assert_eq!(
            r.iter()
                .map(|x| (x.request, x.counted.len()))
                .collect::<Vec<_>>(),
            vec![(q.request, 2)]
        ),
        other => panic!("unexpected {other:?}"),
    }

    assert_eq!(
        bob.server(ServerRequest::QuorumApply { request: q.request }),
        Ok(ServerReply::Done)
    );
    assert_eq!(
        bob.server(ServerRequest::QuorumApply { request: q.request }),
        Err(ServerCode::General(ErrorCode::NotFound))
    );
    assert_eq!(
        collect(bob, &token),
        Err(ServerCode::General(ErrorCode::NotFound))
    );

    carol.sync();
    let (_, members) = quorum_of(carol, locker);
    assert!(!members.contains(&ids.0));
    assert!(members.contains(&ids.1));
    alice.sync();
    assert!(
        !alice
            .status()
            .iter()
            .find(|l| l.id == locker)
            .unwrap()
            .access
    );

    // Bob raises the quorum to 3, Carol approving.
    let p = request(prepare(bob, locker, Policy, None, Some(3)));
    let token = approve(carol, &p.offer).unwrap();
    request(collect(bob, &token));
    bob.server(ServerRequest::QuorumApply { request: p.request })
        .unwrap();
    carol.sync();
    assert_eq!(quorum_of(carol, locker).0, Some(3));
    // Two owners left: Carol, the junior, can no longer meet the quorum against Bob.
    assert_eq!(
        prepare(
            carol,
            locker,
            OwnerRoleChange,
            Some(ids.1),
            Some(Role::Editor.code())
        ),
        Err(ServerCode::Forbidden)
    );
}

fn inbox(m: &mut Member) -> Vec<ReceivedRequest> {
    match m.server(ServerRequest::QuorumInbox).unwrap() {
        ServerReply::Inbox(r) => r,
        other => panic!("inbox expected, got {other:?}"),
    }
}

fn send(m: &mut Member, request: Id16) -> QuorumState {
    request_of(m.server(ServerRequest::QuorumSend { request }))
}

fn request_of(reply: Result<ServerReply, ServerCode>) -> QuorumState {
    request(reply)
}

fn respond(
    m: &mut Member,
    locker: Id16,
    request: Id16,
    accept: bool,
) -> Result<ServerReply, ServerCode> {
    m.server(ServerRequest::QuorumRespond {
        locker,
        request,
        accept,
    })
}

fn held_mail(server: &Server, m: &Member) -> usize {
    let device = m.device().device_id();
    server.running.with_core(|c| c.held_mail(&device)).unwrap()
}

fn listed(m: &mut Member, request: Id16) -> QuorumState {
    match m
        .server(ServerRequest::QuorumList { locker: None })
        .unwrap()
    {
        ServerReply::Requests(r) => r.into_iter().find(|q| q.request == request).unwrap(),
        other => panic!("unexpected {other:?}"),
    }
}

/// ADR 0070: Bob sends his request to remove Alice through the server. Carol finds it in her
/// inbox after a synchronisation (and after a restart), signs it there, and Bob collects her
/// approval at his next synchronisation. Alice, the target, receives a cover she never sees;
/// Dave, a reader, receives nothing. A request declined is noted; one cancelled leaves the
/// inbox.
#[test]
fn approvals_travel_sealed_through_the_server() {
    let tmp = tempdir();
    let (server, mut m, locker) = joined(tmp.path(), &["alice", "bob", "carol", "dave"]);
    let [alice, bob, carol, dave] = &mut m[..] else {
        unreachable!()
    };
    let ids = (alice.id, bob.id, carol.id, dave.id);
    grant(alice, locker, ids.1, Role::Owner, None).unwrap();
    grant(alice, locker, ids.2, Role::Owner, None).unwrap();
    grant(alice, locker, ids.3, Role::Reader, None).unwrap();
    bob.sync();
    carol.sync();
    dave.sync();

    use QuorumAction::{OwnerRemoval, Policy};
    let q = request(prepare(bob, locker, OwnerRemoval, Some(ids.0), None));
    assert_eq!(q.sent_ms, None);
    let sent = send(bob, q.request);
    assert!(sent.sent_ms.is_some());
    assert_eq!(sent.queued, 0, "the server took everything");
    // One mail for Carol, a cover of the same size for Alice, nothing for Dave.
    assert_eq!(held_mail(&server, carol), 1);
    assert_eq!(held_mail(&server, alice), 1);
    assert_eq!(held_mail(&server, dave), 0);
    // Sent again: nobody is served twice.
    send(bob, q.request);
    assert_eq!(held_mail(&server, carol), 1);
    assert_eq!(
        respond(carol, locker, q.request, true),
        Err(ServerCode::General(ErrorCode::NotFound)),
        "nothing received yet"
    );

    carol.sync();
    assert_eq!(held_mail(&server, carol), 0, "taken and acknowledged");
    let got = inbox(carol);
    assert_eq!(got.len(), 1);
    let r = &got[0];
    assert_eq!(
        (r.request, r.locker, r.action, r.target, r.issuer),
        (q.request, locker, OwnerRemoval, Some(ids.0), ids.1)
    );
    assert_eq!(r.name.as_deref().map(String::as_str), Some("Racine"));
    assert!(r.can_sign);
    assert_eq!(r.required, 2);
    assert_eq!(r.offer, q.offer);
    assert_eq!(
        r.issuer_fingerprint.as_deref(),
        Some(bob.fingerprint.as_str())
    );
    // The target and the reader see nothing.
    alice.sync();
    dave.sync();
    assert!(inbox(alice).is_empty());
    assert!(inbox(dave).is_empty());
    assert_eq!(held_mail(&server, alice), 0);

    // Kept across a restart (annex v5).
    carol.restart();
    assert_eq!(inbox(carol), got);

    // Carol signs from her inbox; the approval reaches Bob at his next synchronisation.
    let ServerReply::Approved(token) = respond(carol, locker, q.request, true).unwrap() else {
        panic!("approval expected");
    };
    assert!(token.starts_with("hirzla-accord:"));
    assert!(inbox(carol).is_empty());
    assert_eq!(listed(bob, q.request).counted, vec![ids.1]);
    bob.sync();
    assert_eq!(listed(bob, q.request).counted, vec![ids.1, ids.2]);
    // The same approval by copy is a replay.
    assert_eq!(collect(bob, &token), Err(ServerCode::ApprovalInvalid));

    // A request declined.
    let p = request(prepare(bob, locker, Policy, None, Some(3)));
    send(bob, p.request);
    carol.sync();
    assert_eq!(inbox(carol).len(), 1);
    assert_eq!(
        respond(carol, locker, p.request, false),
        Ok(ServerReply::Done)
    );
    bob.sync();
    assert_eq!(listed(bob, p.request).declined, vec![ids.2]);

    // A request cancelled leaves the inbox.
    let c = request(prepare(bob, locker, Policy, None, Some(3)));
    send(bob, c.request);
    carol.sync();
    assert_eq!(inbox(carol).len(), 1);
    bob.server(ServerRequest::QuorumCancel { request: c.request })
        .unwrap();
    bob.sync();
    carol.sync();
    assert!(inbox(carol).is_empty());

    // Applied: Alice is removed.
    bob.server(ServerRequest::QuorumApply { request: q.request })
        .unwrap();
    carol.sync();
    assert!(!quorum_of(carol, locker).1.contains(&ids.0));
}

thread_local! {
    static CLOCK_SHIFT: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

fn shifted_clock() -> u64 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    u64::try_from(now).unwrap() + CLOCK_SHIFT.with(std::cell::Cell::get)
}

fn quarantine(m: &mut Member, locker: Id16) -> Result<(Vec<QuarantinedOp>, bool), ServerCode> {
    match m.server(ServerRequest::QuarantineList { locker })? {
        ServerReply::Quarantine { ops, can_decide } => Ok((ops, can_decide)),
        other => panic!("unexpected {other:?}"),
    }
}

/// Carol writes two secrets while Alice, who has not seen them, removes her: both land in
/// quarantine on Alice's core. A reader may not decide; Alice accepts one; the other is
/// rejected on its own after the delay (§ 9.3).
#[test]
fn quarantine_is_decided_or_rejected_after_the_delay() {
    let tmp = tempdir();
    let (_server, mut m, locker) = joined(tmp.path(), &["alice", "bob", "carol"]);
    let [alice, bob, carol] = &mut m[..] else {
        unreachable!()
    };
    alice.core.set_server_clock(shifted_clock);
    grant(alice, locker, bob.id, Role::Reader, None).unwrap();
    grant(alice, locker, carol.id, Role::Editor, None).unwrap();
    bob.sync();
    carol.sync();
    let kept = carol.create(locker, "Gardé", "accepté").unwrap();
    let dropped = carol.create(locker, "Rejeté", "rejeté").unwrap();
    carol.sync();

    // Alice removes Carol without having received her writes.
    alice
        .server(ServerRequest::RoleRevoke {
            locker,
            member: carol.id,
        })
        .unwrap();
    alice.sync();
    let (ops, can_decide) = quarantine(alice, locker).unwrap();
    assert_eq!(ops.len(), 2);
    assert!(can_decide);
    assert!(ops.iter().all(|o| o.member == carol.id && o.cause == 1));
    assert_eq!(
        alice
            .status()
            .iter()
            .find(|l| l.id == locker)
            .unwrap()
            .quarantined,
        2
    );

    // Bob, a reader, cannot decide.
    bob.sync();
    if let Ok((_, can)) = quarantine(bob, locker) {
        assert!(!can);
    }
    assert_eq!(
        bob.server(ServerRequest::QuarantineDecide {
            locker,
            ops: vec![ops[0].op_id],
            accept: true,
        }),
        Err(ServerCode::Forbidden)
    );
    // Unknown operation.
    assert_eq!(
        alice.server(ServerRequest::QuarantineDecide {
            locker,
            ops: vec![[0x55; 48]],
            accept: true,
        }),
        Err(ServerCode::General(ErrorCode::NotFound))
    );

    // Which operation is which: the readable title tells.
    let keep = ops
        .iter()
        .find(|o| o.secret == Some(kept))
        .expect("kept listed");
    assert_eq!(keep.title.as_deref().map(String::as_str), Some("Gardé"));
    alice
        .server(ServerRequest::QuarantineDecide {
            locker,
            ops: vec![keep.op_id],
            accept: true,
        })
        .unwrap();
    assert_eq!(quarantine(alice, locker).unwrap().0.len(), 1);
    assert_eq!(alice.password(locker, kept).unwrap(), "accepté");
    assert!(alice.password(locker, dropped).is_err());

    // Eight days later, the remaining one is rejected on Alice's next synchronisation.
    CLOCK_SHIFT.with(|c| c.set(8 * 24 * 3_600_000));
    alice.sync();
    assert!(quarantine(alice, locker).unwrap().0.is_empty());
    assert!(alice.password(locker, dropped).is_err());
    assert_eq!(alice.password(locker, kept).unwrap(), "accepté");
    CLOCK_SHIFT.with(|c| c.set(0));
}

/// The invitation link carries the address, the CA and the fingerprint (ADR 0046): a link
/// altered by one character, or carrying another fingerprint, is refused before anything is
/// stored.
#[test]
fn invitation_link() {
    let tmp = tempdir();
    let server = Server::start(tmp.path());
    let mut alice = Member::new(tmp.path(), "alice");
    let mut bob = Member::new(tmp.path(), "bob");
    server.register(&alice.member_keys);
    server.register(&bob.member_keys);
    alice.join(&server, None).unwrap();
    let fingerprint = server_fingerprint(&mut alice);

    let link = |fingerprint: &str| {
        Invitation {
            address: server.url(),
            roots: server.ca_pem.clone(),
            fingerprint: fingerprint.to_owned(),
            policy_locker: None,
        }
        .encode()
        .unwrap()
    };
    let good = link(&fingerprint);
    assert!(good.starts_with("hirzla-invitation:"));

    let mut altered: Vec<char> = good.chars().collect();
    let i = altered.len() / 2;
    altered[i] = if altered[i] == 'A' { 'B' } else { 'A' };
    let altered: String = altered.into_iter().collect();
    for bad in [
        altered.as_str(),
        "hirzla-invitation:",
        "https://hirzlad.test",
    ] {
        assert_eq!(
            bob.server(ServerRequest::ServerJoinLink {
                link: bad.to_owned()
            }),
            Err(ServerCode::InvitationInvalid)
        );
    }
    assert_eq!(
        bob.server(ServerRequest::ServerJoinLink {
            link: link("AAAAAAAAAAAAAAAAAAAA")
        }),
        Err(ServerCode::FingerprintMismatch)
    );
    assert!(!annex_path(&bob.vault).exists());

    // Line breaks and blanks, as a paste leaves them, are tolerated.
    let (head, tail) = good.split_at(40);
    let ServerReply::Joined { account, .. } = bob
        .server(ServerRequest::ServerJoinLink {
            link: format!("  {head}\n{tail}\n"),
        })
        .unwrap()
    else {
        panic!("joined expected");
    };
    assert!(account);
    match bob.server(ServerRequest::ServerStatus).unwrap() {
        ServerReply::Status {
            server: Some((_, _, fp, verified)),
            ..
        } => assert_eq!((fp, verified), (fingerprint, true)),
        other => panic!("unexpected {other:?}"),
    }
}

/// A server that inscribes a removal in the key log and withholds the `Revoke`
/// (`transparence.md` § 6.5): an hour after the device found it, writes in the locker are
/// frozen, an alert says why, across a restart of the core.
#[test]
fn a_withheld_removal_freezes_the_locker_after_an_hour() {
    let tmp = tempdir();
    let (server, mut m, locker) = joined(tmp.path(), &["alice", "bob"]);
    let [alice, bob] = &mut m[..] else {
        unreachable!()
    };
    bob.core.set_server_clock(shifted_clock);
    grant(alice, locker, bob.id, Role::Editor, None).unwrap();
    bob.sync();
    let secret = bob.create(locker, "Avant", "v0").unwrap();
    bob.sync();

    server
        .running
        .with_core(|c| c.inscribe_withheld_removal_for_tests(locker, [0x42; 16], [0x24; 48]))
        .unwrap();
    bob.sync();
    let frozen = |b: &mut Member| b.status().iter().find(|l| l.id == locker).unwrap().frozen;
    // Found, not yet late.
    assert!(!frozen(bob));
    bob.update(locker, secret, "v1").unwrap();
    bob.sync();

    CLOCK_SHIFT.with(|c| c.set(2 * 3_600_000));
    assert!(frozen(bob));
    let alerts = match bob.server(ServerRequest::ServerStatus).unwrap() {
        ServerReply::Status {
            keylog: Some(k), ..
        } => k.alerts,
        other => panic!("unexpected {other:?}"),
    };
    assert!(alerts
        .iter()
        .any(|a| a.kind == AlertKind::WithheldRemoval && a.locker == Some(locker)));
    assert!(bob.update(locker, secret, "v2").is_err());
    assert!(bob.create(locker, "Après", "v3").is_err());
    // Reading stays possible.
    assert_eq!(bob.password(locker, secret).unwrap(), "v1");

    // The watch is kept in the annex: still frozen after a restart.
    bob.restart();
    bob.core.set_server_clock(shifted_clock);
    assert!(frozen(bob));
    assert!(bob.update(locker, secret, "v2").is_err());
    CLOCK_SHIFT.with(|c| c.set(0));

    // Alice's core found it now: not frozen for another hour, then it refuses her grants.
    alice.core.set_server_clock(shifted_clock);
    alice.sync();
    assert!(!frozen(alice));
    CLOCK_SHIFT.with(|c| c.set(2 * 3_600_000));
    assert_eq!(
        alice.server(ServerRequest::RoleRevoke {
            locker,
            member: bob.id
        }),
        Err(ServerCode::LockerFrozen)
    );
    CLOCK_SHIFT.with(|c| c.set(0));
}

/// A second device of `m`'s member, certified by the member key of `m`'s vault (enrolling a
/// second device is not specified yet: the test does it through the vault). The core of `m`
/// must be locked.
fn pirate_device(m: &Member) -> Arc<LocalDevice> {
    use hirzla_crypto::kem;
    use hirzla_crypto::sign::DeviceSigningKey;
    let v = Vault::open(&m.vault, PASSWORD).unwrap();
    let sign = DeviceSigningKey::generate().unwrap();
    let kem = kem::PrivateKey::generate().unwrap();
    let mut cert = hirzla_vault::model::DeviceCert {
        member: v.member_id(),
        device: [0x5a; 16],
        sig: sign.verifying_key().as_bytes().to_vec(),
        kem: kem.public_key().as_bytes().to_vec(),
        issued_ms: 1,
        issuer_sig: Vec::new(),
    };
    cert.issuer_sig = v.certify_device_for_tests(&cert.body().unwrap()).unwrap();
    Arc::new(LocalDevice::new(v.member_keys().clone(), cert, sign, kem).unwrap())
}

/// Opens a session as `device` (certificate presented, inscribed at first contact) and
/// returns the lockers the server lists for it; `None` if the server refuses the session.
fn session_lockers(server: &Server, device: &LocalDevice) -> Option<Vec<Id16>> {
    let c = Client::connect(
        server.running.addr,
        SERVER_NAME,
        &server.device_tls,
        None,
        &Identity::Device {
            device,
            present_cert: true,
        },
    )
    .ok()?;
    let lockers = c
        .auth
        .as_ref()
        .map(|a| a.lockers.iter().map(|l| l.locker).collect())
        .unwrap_or_default();
    let _ = c.bye();
    Some(lockers)
}

fn alerts(m: &mut Member) -> Vec<hirzla_core::server_mode::proto::KeyLogAlert> {
    match m.server(ServerRequest::ServerStatus).unwrap() {
        ServerReply::Status {
            keylog: Some(k), ..
        } => k.alerts,
        other => panic!("unexpected {other:?}"),
    }
}

/// ADR 0059: a device certified with Alice's member key, unknown to her, shows up in the key
/// log (alert 2) and receives envelopes when Bob shares a locker with her. Alice revokes it
/// from her certification device: the revocation is published in the locker, the key turns,
/// the server inscribes it and stops serving the locker to that device. Refusals: this
/// device, an unknown device, another member's device, a device in no locker held here, a
/// device already revoked.
#[test]
fn an_unknown_device_is_revoked_from_its_alert() {
    let tmp = tempdir();
    let (server, mut m, locker) = joined(tmp.path(), &["bob", "alice"]);
    let [bob, alice] = &mut m[..] else {
        unreachable!()
    };
    let ServerReply::Identity { device: mine, .. } =
        alice.server(ServerRequest::ServerIdentity).unwrap()
    else {
        panic!("identity expected");
    };

    // A device certified with Alice's key opens a session: inscribed at first contact.
    alice.core.handle(Request::Lock).unwrap();
    let pirate = pirate_device(alice);
    let p = pirate.device_id();
    assert_eq!(session_lockers(&server, &pirate), Some(Vec::new()));
    alice
        .core
        .handle(Request::Unlock {
            password: z(PASSWORD),
        })
        .unwrap();
    alice.sync();
    assert!(alerts(alice)
        .iter()
        .any(|a| a.kind == AlertKind::UnknownOwnDevice && a.device == Some(p)));

    // Refusals before anything is signed.
    let revoke = |m: &mut Member, device: Id16| m.server(ServerRequest::DeviceRevoke { device });
    let not_found = Err(ServerCode::General(ErrorCode::NotFound));
    assert_eq!(revoke(alice, mine), not_found);
    assert_eq!(revoke(alice, [0x77; 16]), not_found);
    // Bob cannot revoke Alice's device: only her member key signs its revocation.
    assert_eq!(revoke(bob, p), not_found);
    // Bob shares his locker with Alice: the grant envelopes the key for both her devices.
    grant(bob, locker, alice.id, Role::Reader, None).unwrap();
    let alice_id = alice.id;
    let devices_of_alice =
        |b: &mut Member| match b.server(ServerRequest::LockerMembers { locker }).unwrap() {
            ServerReply::Members { members, .. } => {
                members
                    .iter()
                    .find(|x| x.member == alice_id)
                    .unwrap()
                    .devices
            }
            other => panic!("unexpected {other:?}"),
        };
    assert_eq!(devices_of_alice(bob), 2);
    assert_eq!(session_lockers(&server, &pirate), Some(vec![locker]));
    alice.sync();

    assert_eq!(
        revoke(alice, p),
        Ok(ServerReply::DeviceRevoked { lockers: 1 })
    );
    // Her own revocation is expected in the key log: no « révocation inconnue ».
    assert!(!alerts(alice)
        .iter()
        .any(|a| a.kind == AlertKind::UnknownOwnRevocation));
    assert_eq!(revoke(alice, p), Err(ServerCode::AlreadyRevoked));
    // The server inscribed the revocation and refuses the sessions of that device.
    assert_eq!(session_lockers(&server, &pirate), None);
    bob.sync();
    assert_eq!(devices_of_alice(bob), 1);
    // The locker turned its key: Bob writes, Alice reads.
    let secret = bob
        .create(locker, "Après la révocation", "nouveau")
        .unwrap();
    bob.sync();
    alice.sync();
    assert_eq!(alice.password(locker, secret).unwrap(), "nouveau");
    // Already revoked, also after a restart (from the annex and the key log).
    alice.restart();
    assert_eq!(revoke(alice, p), Err(ServerCode::AlreadyRevoked));
}

/// ADR 0066: a device certified with the member key, in no locker held by the member (it has
/// received no key yet), is revoked from its alert: the revocation goes to the key log
/// directly (`PostRevocation`). The server refuses its sessions, and nobody envelopes a key
/// for it afterwards.
#[test]
fn a_device_in_no_locker_is_revoked_through_the_key_log() {
    let tmp = tempdir();
    let (server, mut m, locker) = joined(tmp.path(), &["bob", "alice"]);
    let [bob, alice] = &mut m[..] else {
        unreachable!()
    };
    alice.core.handle(Request::Lock).unwrap();
    let pirate = pirate_device(alice);
    let p = pirate.device_id();
    assert_eq!(session_lockers(&server, &pirate), Some(Vec::new()));
    alice
        .core
        .handle(Request::Unlock {
            password: z(PASSWORD),
        })
        .unwrap();
    alice.sync();
    assert!(alerts(alice)
        .iter()
        .any(|a| a.kind == AlertKind::UnknownOwnDevice && a.device == Some(p)));

    // Bob still cannot revoke it: only Alice's member key signs its revocation.
    assert_eq!(
        bob.server(ServerRequest::DeviceRevoke { device: p }),
        Err(ServerCode::General(ErrorCode::NotFound))
    );
    let revoke = |m: &mut Member| m.server(ServerRequest::DeviceRevoke { device: p });
    assert_eq!(revoke(alice), Ok(ServerReply::DeviceRevoked { lockers: 0 }));
    // Her own revocation is expected in the key log: no « révocation inconnue ».
    assert!(!alerts(alice)
        .iter()
        .any(|a| a.kind == AlertKind::UnknownOwnRevocation));
    assert_eq!(revoke(alice), Err(ServerCode::AlreadyRevoked));
    // The server refuses the sessions of the revoked device.
    assert_eq!(session_lockers(&server, &pirate), None);

    // Bob shares his locker with Alice: only her own device receives the key.
    grant(bob, locker, alice.id, Role::Reader, None).unwrap();
    let alice_id = alice.id;
    match bob.server(ServerRequest::LockerMembers { locker }).unwrap() {
        ServerReply::Members { members, .. } => {
            let a = members.iter().find(|x| x.member == alice_id).unwrap();
            assert_eq!(a.devices, 1);
        }
        other => panic!("unexpected {other:?}"),
    }
    alice.sync();
    // Still revoked, without an alert, after a restart.
    alice.restart();
    assert_eq!(revoke(alice), Err(ServerCode::AlreadyRevoked));
    alice.sync();
    assert!(!alerts(alice)
        .iter()
        .any(|a| a.kind == AlertKind::UnknownOwnRevocation));
}

/// Replaces the local key log (key 5, `format.md` § 15.2) of `m`'s annex with the one of
/// `earlier`, an annex taken before: the state of a core that emitted (and pushed) its
/// operations but never read the key log entries the server wrote since, as after a
/// connection lost then a restart. The core of `m` must be locked.
fn rewind_keylog(m: &Member, earlier: &[u8]) {
    use hirzla_vault::cbor::{self, Value};
    let v = Vault::open(&m.vault, PASSWORD).unwrap();
    let path = annex_path(&m.vault);
    let key5 = |c: &Value| match c {
        Value::Map(e) => e
            .iter()
            .find(|(k, _)| *k == Value::Uint(5))
            .map(|(_, x)| x.clone())
            .unwrap(),
        _ => panic!("map expected"),
    };
    let old = cbor::decode(&v.unseal_server_state(earlier).unwrap()).unwrap();
    let mut now = cbor::decode(
        &v.unseal_server_state(&std::fs::read(&path).unwrap())
            .unwrap(),
    )
    .unwrap();
    let Value::Map(entries) = &mut now else {
        panic!("map expected")
    };
    for (k, x) in entries.iter_mut() {
        if *k == Value::Uint(5) {
            *x = key5(&old);
        }
    }
    let sealed = v.seal_server_state(&cbor::encode(&now).unwrap()).unwrap();
    std::fs::write(&path, sealed).unwrap();
}

/// ADR 0059 § 4: the core restarts between the emission of its `DeviceRemove` and the
/// reading of its inscription (kind 3) in the key log. The revocation it issued stays
/// expected (its `DeviceRemove` is in the annex): no « révocation inconnue » (alert 3).
#[test]
fn an_own_revocation_read_after_a_restart_raises_no_alert() {
    let tmp = tempdir();
    let (server, mut m, locker) = joined(tmp.path(), &["bob", "alice"]);
    let [bob, alice] = &mut m[..] else {
        unreachable!()
    };
    alice.core.handle(Request::Lock).unwrap();
    let pirate = pirate_device(alice);
    let p = pirate.device_id();
    assert_eq!(session_lockers(&server, &pirate), Some(Vec::new()));
    alice.restart();
    grant(bob, locker, alice.id, Role::Reader, None).unwrap();
    alice.sync();
    assert!(alerts(alice)
        .iter()
        .any(|a| a.kind == AlertKind::UnknownOwnDevice && a.device == Some(p)));
    let before = std::fs::read(annex_path(&alice.vault)).unwrap();

    assert_eq!(
        alice.server(ServerRequest::DeviceRevoke { device: p }),
        Ok(ServerReply::DeviceRevoked { lockers: 1 })
    );
    // The inscription was read in the same session: forget it, then restart.
    alice.core.handle(Request::Lock).unwrap();
    rewind_keylog(alice, &before);
    alice.restart();
    assert!(!alerts(alice)
        .iter()
        .any(|a| a.kind == AlertKind::UnknownOwnRevocation));
    // The next synchronisation reads the inscription again: still expected.
    alice.sync();
    let after = alerts(alice);
    assert!(!after
        .iter()
        .any(|a| a.kind == AlertKind::UnknownOwnRevocation));
    assert!(after
        .iter()
        .any(|a| a.kind == AlertKind::UnknownOwnDevice && a.device == Some(p)));
    assert_eq!(
        alice.server(ServerRequest::DeviceRevoke { device: p }),
        Err(ServerCode::AlreadyRevoked)
    );
}

// -----------------------------------------------------------------------------------------
// Display names (ADR 0069)
// -----------------------------------------------------------------------------------------

fn set_name(m: &mut Member, name: &str) -> Result<ServerReply, ServerCode> {
    m.server(ServerRequest::ProfileSet {
        name: name.to_owned(),
    })
}

fn own_name(m: &mut Member) -> Option<String> {
    match m.server(ServerRequest::ServerIdentity).unwrap() {
        ServerReply::Identity { name, .. } => name,
        other => panic!("unexpected {other:?}"),
    }
}

fn search(
    m: &mut Member,
    text: &str,
) -> Result<(Vec<hirzla_core::server_mode::proto::FoundInfo>, bool), ServerCode> {
    match m.server(ServerRequest::MemberSearch {
        text: text.to_owned(),
    })? {
        ServerReply::Found { members, more } => Ok((members, more)),
        other => panic!("unexpected {other:?}"),
    }
}

/// Name and « fingerprint compared » of each member of `locker`, as `m` sees them.
fn names_in(m: &mut Member, locker: Id16) -> Vec<(Id16, Option<String>, bool)> {
    match m.server(ServerRequest::LockerMembers { locker }).unwrap() {
        ServerReply::Members { members, .. } => members
            .into_iter()
            .map(|x| (x.member, x.name, x.verified))
            .collect(),
        other => panic!("unexpected {other:?}"),
    }
}

fn keylog_entries(m: &mut Member) -> u64 {
    match m.server(ServerRequest::ServerStatus).unwrap() {
        ServerReply::Status {
            keylog: Some(k), ..
        } => k.entries,
        other => panic!("unexpected {other:?}"),
    }
}

/// ADR 0069: each member signs its display name with its member key; the name is inscribed
/// in the key log and another member sees it only once its own core verified the chain. A
/// member is found by its name, added by its identifier, and its fingerprint compared once.
/// The names and the compared fingerprints come back from the annex without network.
#[test]
fn display_names_are_signed_inscribed_and_searched() {
    let tmp = tempdir();
    let (server, mut m, locker) = joined(tmp.path(), &["alice", "bob", "carol"]);
    let [alice, bob, carol] = &mut m[..] else {
        unreachable!()
    };
    let n = |s: &str| Some(s.to_owned());

    // No name before one is given; an invalid one is refused before anything is signed.
    assert_eq!(own_name(alice), None);
    for bad in ["Alice ", " Alice", "Al\u{202E}ice", "A\u{200B}", "a\tb"] {
        assert_eq!(
            set_name(alice, bad),
            Err(ServerCode::General(ErrorCode::InvalidInput)),
            "{bad:?}"
        );
    }
    assert_eq!(set_name(alice, "Alice Martin"), Ok(ServerReply::Done));
    assert_eq!(own_name(alice), n("Alice Martin"));
    // The same name again inscribes nothing.
    let before = keylog_entries(alice);
    assert_eq!(set_name(alice, "Alice Martin"), Ok(ServerReply::Done));
    assert_eq!(keylog_entries(alice), before);
    assert_eq!(set_name(bob, "Bob Durand"), Ok(ServerReply::Done));
    assert_eq!(set_name(carol, "Carole DURAND"), Ok(ServerReply::Done));
    // Her own profile is expected in the key log: no alert.
    assert!(alerts(alice).is_empty());

    // Search: case ignored, each answer verified against the local key log.
    assert_eq!(
        search(alice, "d").unwrap_err(),
        ServerCode::General(ErrorCode::InvalidInput)
    );
    assert_eq!(search(alice, "personne").unwrap(), (Vec::new(), false));
    let (found, more) = search(alice, "durand").unwrap();
    assert!(!more);
    assert_eq!(
        found
            .iter()
            .map(|f| (
                f.member,
                f.name.as_str(),
                f.fingerprint.as_str(),
                f.verified
            ))
            .collect::<Vec<_>>(),
        vec![
            (bob.id, "Bob Durand", bob.fingerprint.as_str(), false),
            (carol.id, "Carole DURAND", carol.fingerprint.as_str(), false),
        ]
    );

    // The fingerprint compared out of band: refused if it is not the one of the key, or for
    // a member this core never saw.
    let verify = |m: &mut Member, member: Id16, fp: &str| {
        m.server(ServerRequest::MemberVerify {
            member,
            fingerprint: fp.to_owned(),
        })
    };
    let (bob_fp, carol_fp) = (bob.fingerprint.clone(), carol.fingerprint.clone());
    assert_eq!(
        verify(alice, bob.id, &carol_fp),
        Err(ServerCode::FingerprintMismatch)
    );
    assert_eq!(
        verify(alice, [0x77; 16], &bob_fp),
        Err(ServerCode::General(ErrorCode::NotFound))
    );
    assert_eq!(verify(alice, bob.id, &bob_fp), Ok(ServerReply::Done));
    let (found, _) = search(alice, "Durand").unwrap();
    assert_eq!(
        found.iter().map(|f| f.verified).collect::<Vec<_>>(),
        vec![true, false]
    );

    // Members are added by identifier; the grant gives the name back. A grant with the
    // expected fingerprint counts as a comparison, a grant without does not.
    let ServerReply::Granted { name, .. } =
        grant(alice, locker, bob.id, Role::Editor, None).unwrap()
    else {
        panic!("granted expected");
    };
    assert_eq!(name, n("Bob Durand"));
    grant(alice, locker, carol.id, Role::Reader, None).unwrap();
    assert_eq!(names_in(alice, locker), {
        let mut v = vec![
            (alice.id, n("Alice Martin"), true),
            (bob.id, n("Bob Durand"), true),
            (carol.id, n("Carole DURAND"), false),
        ];
        v.sort();
        v
    });
    grant(alice, locker, carol.id, Role::Editor, Some(&carol_fp)).unwrap();
    assert!(names_in(alice, locker)
        .iter()
        .all(|(_, name, verified)| name.is_some() && *verified));

    // Bob learns the names of the locker at his next synchronisation, each verified by his
    // own core; he compared no fingerprint.
    bob.sync();
    let seen = names_in(bob, locker);
    assert!(seen.contains(&(alice.id, n("Alice Martin"), false)));
    assert!(seen.contains(&(bob.id, n("Bob Durand"), true)));
    assert!(seen.contains(&(carol.id, n("Carole DURAND"), false)));

    // A new name replaces the old one once the key log is read; a withdrawn name leaves
    // the identifier and the fingerprint only, and is no longer found.
    assert_eq!(set_name(bob, "Robert Durand"), Ok(ServerReply::Done));
    assert_eq!(set_name(carol, ""), Ok(ServerReply::Done));
    assert_eq!(own_name(carol), None);
    assert!(names_in(alice, locker).contains(&(bob.id, n("Bob Durand"), true)));
    alice.sync();
    let seen = names_in(alice, locker);
    assert!(seen.contains(&(bob.id, n("Robert Durand"), true)));
    assert!(seen.contains(&(carol.id, None, true)));
    assert_eq!(search(alice, "carole").unwrap().0, Vec::new());

    // Everything comes back from the annex, without the server.
    alice.restart();
    let running = server.running;
    running.stop();
    assert_eq!(own_name(alice), n("Alice Martin"));
    assert_eq!(names_in(alice, locker), seen);
    assert_eq!(set_name(alice, "Alice"), Err(ServerCode::ServerUnreachable));
}

/// ADR 0069, point 2: a profile signed with the member key but not issued by this core
/// (a stolen key, a server replaying nothing but inscribing what it received) raises the
/// alert « nom affiché inconnu inscrit à votre nom ». A profile issued here does not, even
/// when its inscription is read after a restart; its rank follows the inscribed one.
#[test]
fn a_profile_issued_elsewhere_raises_an_alert() {
    use hirzla_access::profile::MemberProfile;
    let tmp = tempdir();
    let (server, mut m, _locker) = joined(tmp.path(), &["alice"]);
    let alice = &mut m[0];
    assert_eq!(set_name(alice, "Alice Martin"), Ok(ServerReply::Done));
    alice.sync();
    assert!(alerts(alice).is_empty());
    let before = std::fs::read(annex_path(&alice.vault)).unwrap();

    // Her own second profile, whose inscription the core forgets before a restart.
    assert_eq!(set_name(alice, "Alice M."), Ok(ServerReply::Done));
    alice.core.handle(Request::Lock).unwrap();
    rewind_keylog(alice, &before);
    alice.restart();
    alice.sync();
    assert!(alerts(alice).is_empty());
    assert_eq!(own_name(alice), Some("Alice M.".to_owned()));

    // Someone else signs with her member key.
    alice.core.handle(Request::Lock).unwrap();
    let forged = {
        let v = Vault::open(&alice.vault, PASSWORD).unwrap();
        let mut p = MemberProfile {
            member: v.member_id(),
            seq: 3,
            name: "Mallory".to_owned(),
            issued_ms: 9,
            sig: Vec::new(),
        };
        p.sig = v.sign_member_profile(p.seq, &p.name, p.issued_ms).unwrap();
        p.encode().unwrap()
    };
    let device = alice.device();
    let mut c = Client::connect(
        server.running.addr,
        SERVER_NAME,
        &server.device_tls,
        None,
        &Identity::Device {
            device: &device,
            present_cert: true,
        },
    )
    .unwrap();
    let index = c.put_member_profile(&forged).unwrap();
    // A profile already inscribed is not inscribed again (R7), nor one of a lower rank.
    assert!(c.put_member_profile(&forged).is_err());
    let _ = c.bye();
    alice.restart();
    alice.sync();
    assert_eq!(
        alerts(alice)
            .iter()
            .filter(|a| a.kind == AlertKind::UnknownOwnProfile)
            .map(|a| a.index)
            .collect::<Vec<_>>(),
        vec![Some(index)]
    );
    // The name is the one her key signed last; she takes it back with a higher rank.
    assert_eq!(own_name(alice), Some("Mallory".to_owned()));
    assert_eq!(set_name(alice, "Alice Martin"), Ok(ServerReply::Done));
    assert_eq!(own_name(alice), Some("Alice Martin".to_owned()));
    assert_eq!(
        alerts(alice)
            .iter()
            .filter(|a| a.kind == AlertKind::UnknownOwnProfile)
            .count(),
        1
    );
}

// -----------------------------------------------------------------------------------------
// Connections in a shared locker (ADR 0067 § 5)
// -----------------------------------------------------------------------------------------

fn connection(
    m: &mut Member,
    locker: Option<Id16>,
    secret_type: SecretType,
    fields: ConnectionFields,
) -> Result<SecretLink, ErrorCode> {
    match m.core.handle_connection(ConnectionRequest::Create {
        locker,
        secret_type,
        fields,
        tags: Vec::new(),
    })? {
        ConnectionReply::Created { locker, id } => Ok(SecretLink { locker, secret: id }),
        other => panic!("unexpected {other:?}"),
    }
}

fn connection_card(m: &mut Member, l: SecretLink) -> ConnectionCard {
    match m
        .core
        .handle_connection(ConnectionRequest::Read {
            locker: l.locker,
            id: l.secret,
        })
        .unwrap()
    {
        ConnectionReply::Card(card) => *card,
        other => panic!("unexpected {other:?}"),
    }
}

/// Alice stores a bastion and a server in a shared locker; the server jumps through the
/// bastion and uses a key kept in her personal locker. Bob, a reader, sees the connection
/// and its jump, reads its password, and sees the key link as broken: a link gives no right.
#[test]
fn connections_are_shared_and_a_link_gives_no_right() {
    let tmp = tempdir();
    let (_server, mut members, locker) = joined(tmp.path(), &["alice", "bob"]);
    let mut bob = members.pop().unwrap();
    let mut alice = members.pop().unwrap();

    let ConnectionReply::Created {
        locker: personal,
        id: key_id,
    } = alice
        .core
        .handle_connection(ConnectionRequest::SshKeyCreate {
            locker: None,
            title: z("Clé de déploiement"),
            private_key: Zeroizing::new(
                b"-----BEGIN OPENSSH PRIVATE KEY-----\nAAAA\n-----END OPENSSH PRIVATE KEY-----\n"
                    .to_vec(),
            ),
            public_key: Some(z("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIFictive deploy")),
            passphrase: None,
            username: None,
            tags: Vec::new(),
        })
        .unwrap()
    else {
        panic!("created expected");
    };
    assert_ne!(personal, locker);
    let key = SecretLink {
        locker: personal,
        secret: key_id,
    };

    let bastion = connection(
        &mut alice,
        Some(locker),
        SecretType::SshConnection,
        ConnectionFields {
            title: Some(z("Bastion Hornn")),
            host: Some(z("bastion.exemple.test")),
            port: Some(2222),
            username: Some(z("max")),
            ..ConnectionFields::default()
        },
    )
    .unwrap();
    let web = connection(
        &mut alice,
        Some(locker),
        SecretType::SshConnection,
        ConnectionFields {
            title: Some(z("Serveur web")),
            host: Some(z("web-01.exemple.test")),
            username: Some(z("admin")),
            password: Some(z("mot-de-passe-du-serveur")),
            ssh_key: Some(key),
            jump: Some(bastion),
            ..ConnectionFields::default()
        },
    )
    .unwrap();
    // An RDP connection goes through the same bastion.
    let rdp = connection(
        &mut alice,
        Some(locker),
        SecretType::RdpConnection,
        ConnectionFields {
            title: Some(z("Poste d'administration")),
            host: Some(z("10.0.0.12")),
            domain: Some(z("EXEMPLE")),
            username: Some(z("Max Dupont")),
            jump: Some(bastion),
            ..ConnectionFields::default()
        },
    )
    .unwrap();

    // The writer sees every link resolved.
    let card = connection_card(&mut alice, web);
    assert_eq!(card.ssh_key.as_ref().unwrap().state, LinkState::Valid);
    assert_eq!(card.jumps.len(), 1);
    assert_eq!(card.jumps[0].state, LinkState::Valid);

    let bob_fp = bob.fingerprint.clone();
    grant(&mut alice, locker, bob.id, Role::Reader, Some(&bob_fp)).unwrap();
    assert!(alice.sync().iter().all(|r| r.refused == 0));
    assert!(bob.sync().iter().all(|r| r.refused == 0));

    let card = connection_card(&mut bob, web);
    assert_eq!(card.secret_type, SecretType::SshConnection);
    assert_eq!(
        card.fields.host.as_ref().unwrap().as_str(),
        "web-01.exemple.test"
    );
    assert_eq!(card.effective_port, 22);
    assert!(card.has_password);
    assert_eq!(card.jumps.len(), 1);
    assert_eq!(card.jumps[0].link, bastion);
    assert_eq!(card.jumps[0].state, LinkState::Valid);
    assert_eq!(card.jumps[0].port, Some(2222));
    assert_eq!(
        card.jumps[0].host.as_ref().unwrap().as_str(),
        "bastion.exemple.test"
    );
    // The key is in a locker Bob does not hold: the link is kept and shown as broken.
    let shown = card.ssh_key.as_ref().unwrap();
    assert_eq!(shown.link, key);
    assert_eq!(shown.state, LinkState::Broken);
    assert!(shown.title.is_none() && shown.public_key.is_none());
    assert_eq!(
        bob.password(locker, web.secret).unwrap(),
        "mot-de-passe-du-serveur"
    );

    let card = connection_card(&mut bob, rdp);
    assert_eq!(card.secret_type, SecretType::RdpConnection);
    assert_eq!(card.effective_port, 3389);
    assert_eq!(card.jumps[0].state, LinkState::Valid);

    // A reader writes nothing, a connection no more than a password (same code as `Update`).
    assert_eq!(
        bob.core
            .handle_connection(ConnectionRequest::Update {
                locker,
                id: web.secret,
                set: ConnectionFields {
                    port: Some(2200),
                    ..ConnectionFields::default()
                },
                clear: Vec::new(),
            })
            .unwrap_err(),
        ErrorCode::InvalidInput
    );
}

// -----------------------------------------------------------------------------------------
// Folders in a shared locker (ADR 0076, `docs/api-locale.md` § 20)
// -----------------------------------------------------------------------------------------

fn folder(m: &mut Member, r: FolderRequest) -> Result<FolderReply, ErrorCode> {
    m.core.handle_folder(r)
}

fn shared_tree(m: &mut Member, locker: Id16) -> LockerTree {
    match folder(
        m,
        FolderRequest::Tree {
            locker: Some(locker),
        },
    )
    .unwrap()
    {
        FolderReply::Trees(mut t) => t.remove(0),
        other => panic!("unexpected {other:?}"),
    }
}

/// Alice creates folders in a shared locker and puts a secret in one; Bob, editor, sees the
/// same tree after a sync, renames and deletes; Carol, reader, may not change the tree. The
/// server only ever relays sealed operations: no folder name reaches its store.
#[test]
fn folders_of_a_shared_locker_synchronise() {
    let tmp = tempdir();
    let (server, mut members, locker) = joined(tmp.path(), &["alice", "bob", "carol"]);
    let (bob_id, carol_id) = (members[1].id, members[2].id);
    let bob_fp = members[1].fingerprint.clone();
    let carol_fp = members[2].fingerprint.clone();
    grant(&mut members[0], locker, bob_id, Role::Editor, Some(&bob_fp)).unwrap();
    grant(
        &mut members[0],
        locker,
        carol_id,
        Role::Reader,
        Some(&carol_fp),
    )
    .unwrap();
    let name = "Dossier-Partage-Confidentiel-71c3";
    let FolderReply::Created(top) = folder(
        &mut members[0],
        FolderRequest::Create {
            locker,
            name: z(name),
            parent: None,
        },
    )
    .unwrap() else {
        panic!("created expected");
    };
    let secret = members[0].create(locker, "Base", "mot-de-passe").unwrap();
    folder(
        &mut members[0],
        FolderRequest::SecretMove {
            locker,
            secret,
            folder: Some(top),
        },
    )
    .unwrap();
    members[0].sync();
    members[1].sync();
    members[2].sync();
    let t = shared_tree(&mut members[1], locker);
    assert_eq!(t.folders.len(), 1);
    assert_eq!(t.folders[0].name.as_str(), name);
    assert_eq!(t.placements, vec![(secret, top)]);

    // Bob (editor) creates a sub-folder and renames the top one.
    let FolderReply::Created(sub) = folder(
        &mut members[1],
        FolderRequest::Create {
            locker,
            name: z("Sous"),
            parent: Some(top),
        },
    )
    .unwrap() else {
        panic!("created expected");
    };
    folder(
        &mut members[1],
        FolderRequest::Rename {
            locker,
            folder: top,
            name: z("Renommé"),
        },
    )
    .unwrap();
    // Carol (reader) may not.
    assert_eq!(
        folder(
            &mut members[2],
            FolderRequest::Create {
                locker,
                name: z("Non"),
                parent: None,
            },
        )
        .err(),
        Some(ErrorCode::InvalidInput)
    );
    members[1].sync();
    members[0].sync();
    let t = shared_tree(&mut members[0], locker);
    assert_eq!(t.folders.len(), 2);
    assert!(t
        .folders
        .iter()
        .any(|f| f.id == sub && f.parent == Some(top)));
    assert!(t
        .folders
        .iter()
        .any(|f| f.id == top && f.name.as_str() == "Renommé"));

    // Alice deletes the top folder: the secret goes to the trash, for everyone.
    assert!(
        folder(
            &mut members[0],
            FolderRequest::Delete {
                locker,
                folder: top
            }
        )
        .unwrap()
            == FolderReply::Trashed(1)
    );
    members[0].sync();
    members[1].sync();
    let t = shared_tree(&mut members[1], locker);
    assert!(t.folders.is_empty());
    let Reply::List { entries, .. } = members[1]
        .core
        .handle(Request::List {
            query: None,
            include_trash: true,
            logins: false,
        })
        .unwrap()
    else {
        panic!("list expected");
    };
    assert!(entries.iter().any(|e| e.id == secret && e.state == 1));

    // The server's store never saw the folder name.
    let mut stored = Vec::new();
    let mut todo = vec![server.data.clone()];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                todo.push(p);
            } else if !is_lock_file(&p) {
                stored.extend(std::fs::read(&p).unwrap());
            }
        }
    }
    assert!(!stored.is_empty());
    assert!(!stored.windows(name.len()).any(|w| w == name.as_bytes()));
}

/// Enrolment of a second device of the same member through the server (ADR 0081): the new
/// device starts with the invitation link and shows a code; the certification device fetches
/// its keys by that code, approves, and once the new device has created its vault and
/// authenticated, adds it to the shared lockers. The new device reads the secrets, neither
/// device raises an « unknown device » alert, across a restart; a locker created afterwards
/// includes the new device; a wrong code, a non-certification device and a second vault are
/// refused.
#[test]
fn a_second_device_is_enrolled_through_the_server() {
    let tmp = tempdir();
    let server = Server::start(tmp.path());
    let mut alice = Member::new(tmp.path(), "alice");
    server.register(&alice.member_keys);
    alice.join(&server, None).unwrap();
    let fingerprint = server_fingerprint(&mut alice);
    alice
        .server(ServerRequest::ServerConfirm {
            fingerprint: fingerprint.clone(),
        })
        .unwrap();
    let ServerReply::LockerCreated(famille) = alice
        .server(ServerRequest::SharedLockerCreate { name: z("Famille") })
        .unwrap()
    else {
        panic!("locker expected");
    };
    let secret = alice.create(famille, "Banque", "s3cret-banque").unwrap();
    alice.sync();
    // The link comes from Alice's core (`ServerInvitation`), on one line; it opens the
    // same server as the administrator's.
    let ServerReply::Invitation(link) = alice.server(ServerRequest::ServerInvitation).unwrap()
    else {
        panic!("invitation expected");
    };
    assert!(!link.contains(char::is_whitespace));
    let parsed = Invitation::decode(&link).unwrap();
    assert_eq!(parsed.roots, server.ca_pem);
    assert_eq!(parsed.fingerprint, fingerprint);

    // The phone: no vault, an enrolment started with the link.
    let phone_vault = tmp.path().join("phone").join("coffre.hirzla");
    let mut phone = Core::new(
        config(&phone_vault),
        Arc::new(Log::new(Box::new(std::io::sink()))),
    );
    let ServerReply::EnrolCode(code) = phone
        .handle_server(ServerRequest::DeviceEnrolStart { link: link.clone() })
        .unwrap()
    else {
        panic!("code expected");
    };
    assert_eq!(
        phone.handle_server(ServerRequest::DeviceEnrolWait).unwrap(),
        ServerReply::EnrolState(None)
    );
    // Finishing before the package arrived is refused.
    assert_eq!(
        phone.handle_server(ServerRequest::DeviceEnrolFinish {
            password: z(PASSWORD),
            kdf: None,
            fingerprint: alice.fingerprint.clone(),
        }),
        Err(ServerCode::General(ErrorCode::NotFound))
    );

    // A wrong code finds nothing; the right one gives the member fingerprint.
    let mut wrong = code.clone();
    wrong.replace_range(0..1, if code.starts_with('A') { "B" } else { "A" });
    assert!(alice
        .server(ServerRequest::DeviceEnrolFetch { code: wrong })
        .is_err());
    let ServerReply::EnrolPeer {
        fingerprint: member_fp,
        device,
    } = alice
        .server(ServerRequest::DeviceEnrolFetch {
            code: code.to_lowercase(),
        })
        .unwrap()
    else {
        panic!("peer expected");
    };
    assert_eq!(member_fp, alice.fingerprint);
    // Completing before approval is refused.
    assert_eq!(
        alice.server(ServerRequest::DeviceEnrolComplete { device }),
        Err(ServerCode::General(ErrorCode::NotFound))
    );
    assert_eq!(
        alice
            .server(ServerRequest::DeviceEnrolApprove { device })
            .unwrap(),
        ServerReply::Done
    );
    // Not authenticated yet: nothing to add.
    assert_eq!(
        alice
            .server(ServerRequest::DeviceEnrolComplete { device })
            .unwrap(),
        ServerReply::EnrolCompleted(None)
    );

    // The phone receives the package, shows the same member fingerprint, creates its vault.
    assert_eq!(
        phone.handle_server(ServerRequest::DeviceEnrolWait).unwrap(),
        ServerReply::EnrolState(Some(alice.fingerprint.clone()))
    );
    // A fingerprint the user did not see is refused, and the enrolment is kept: no vault
    // is created for a member that was not confirmed.
    let mut other_fp = alice.fingerprint.clone();
    other_fp.replace_range(0..1, if other_fp.starts_with('A') { "B" } else { "A" });
    for wrong in [other_fp.as_str(), ""] {
        assert_eq!(
            phone.handle_server(ServerRequest::DeviceEnrolFinish {
                password: z(PASSWORD),
                kdf: None,
                fingerprint: wrong.to_owned(),
            }),
            Err(ServerCode::FingerprintMismatch)
        );
    }
    // A master password under the floor too: another one can still be given.
    assert_eq!(
        phone.handle_server(ServerRequest::DeviceEnrolFinish {
            password: z("onze-lettre"),
            kdf: None,
            fingerprint: alice.fingerprint.clone(),
        }),
        Err(ServerCode::General(ErrorCode::PasswordTooShort))
    );
    assert!(!phone_vault.exists());
    // The fingerprint as shown, grouped and in lower case, is accepted.
    phone
        .handle_server(ServerRequest::DeviceEnrolFinish {
            password: z(PASSWORD),
            kdf: Some(KdfParams {
                m_kib: MIN_M_KIB,
                t: MIN_T,
                p: 1,
            }),
            fingerprint: format!(
                "{} {}",
                alice.fingerprint[..10].to_lowercase(),
                &alice.fingerprint[10..]
            ),
        })
        .unwrap();
    // A second enrolment is refused: a vault exists.
    assert_eq!(
        phone.handle_server(ServerRequest::DeviceEnrolStart { link: link.clone() }),
        Err(ServerCode::General(ErrorCode::VaultExists))
    );
    let mut phone = Member {
        core: phone,
        vault: phone_vault,
        id: alice.id,
        member_keys: alice.member_keys.clone(),
        fingerprint: alice.fingerprint.clone(),
    };
    // Same member, another device, not a certification device.
    let ServerReply::Identity {
        fingerprint: phone_fp,
        device: phone_device,
        ..
    } = phone.server(ServerRequest::ServerIdentity).unwrap()
    else {
        panic!("identity expected");
    };
    assert_eq!(phone_fp, alice.fingerprint);
    assert_eq!(phone_device, device);
    assert_eq!(
        phone.server(ServerRequest::DeviceEnrolFetch { code: code.clone() }),
        Err(ServerCode::Forbidden)
    );

    // The phone authenticated: Alice adds it to « Famille ».
    assert_eq!(
        alice
            .server(ServerRequest::DeviceEnrolComplete { device })
            .unwrap(),
        ServerReply::EnrolCompleted(Some(1))
    );
    phone.sync();
    assert_eq!(phone.password(famille, secret).unwrap(), "s3cret-banque");
    // The phone writes; Alice reads.
    let from_phone = phone.create(famille, "Wifi", "mot-de-passe-wifi").unwrap();
    phone.sync();
    alice.sync();
    assert_eq!(
        alice.password(famille, from_phone).unwrap(),
        "mot-de-passe-wifi"
    );

    // No alert « unknown device » on either side, after a restart too.
    let unknown = |m: &mut Member| {
        alerts(m)
            .iter()
            .filter(|a| a.kind == AlertKind::UnknownOwnDevice)
            .count()
    };
    assert_eq!(unknown(&mut alice), 0);
    assert_eq!(unknown(&mut phone), 0);
    alice.restart();
    phone.restart();
    alice.sync();
    phone.sync();
    assert_eq!(unknown(&mut alice), 0);
    assert_eq!(unknown(&mut phone), 0);

    // A locker created afterwards includes the phone.
    let ServerReply::LockerCreated(travail) = alice
        .server(ServerRequest::SharedLockerCreate { name: z("Travail") })
        .unwrap()
    else {
        panic!("locker expected");
    };
    let s2 = alice.create(travail, "VPN", "vpn-secret").unwrap();
    alice.sync();
    phone.sync();
    assert_eq!(phone.password(travail, s2).unwrap(), "vpn-secret");

    // Alice lists her devices (`MemberDevices`): this one first, then the phone, with the
    // control code it showed while joining, inscribed and active in both lockers.
    let devices = |m: &mut Member| match m.server(ServerRequest::MemberDevices).unwrap() {
        ServerReply::Devices(d) => d,
        other => panic!("devices expected, got {other:?}"),
    };
    let list = devices(&mut alice);
    assert_eq!(list.len(), 2, "{list:?}");
    assert!(list[0].this_device && !list[0].revoked);
    assert!(list[0].enrol_code.is_some() && list[0].logged_ms.is_some());
    let p = &list[1];
    assert_eq!(p.device, device);
    assert!(!p.this_device && !p.revoked);
    assert_eq!(
        p.enrol_code.as_deref(),
        Some(code.replace(char::is_whitespace, "").as_str())
    );
    assert!(p.logged_ms.is_some() && p.issued_ms.is_some());
    assert_eq!(p.lockers.len(), 2);
    assert!(p.lockers.contains(&famille) && p.lockers.contains(&travail));
    // The phone sees the same two devices, itself first.
    let from_phone = devices(&mut phone);
    assert_eq!(from_phone.len(), 2);
    assert!(from_phone[0].this_device && from_phone[0].device == device);

    // The phone keeps a secret of its own, in its personal locker.
    let lockers_of = |m: &mut Member| match m
        .core
        .handle(Request::List {
            query: None,
            include_trash: false,
            logins: false,
        })
        .unwrap()
    {
        Reply::List { lockers, .. } => lockers,
        other => panic!("list expected, got {other:?}"),
    };
    let phone_personal = lockers_of(&mut phone)
        .into_iter()
        .find(|l| l.personal)
        .unwrap()
        .id;
    let own = phone
        .create(phone_personal, "Code du portail", "1234-portail")
        .unwrap();

    // The phone was stolen: Alice revokes it from her list. It is then listed as revoked,
    // last, and what Alice writes afterwards no longer reaches it.
    assert_eq!(
        alice
            .server(ServerRequest::DeviceRevoke { device })
            .unwrap(),
        ServerReply::DeviceRevoked { lockers: 2 }
    );
    let list = devices(&mut alice);
    let last = list.last().unwrap();
    assert_eq!(last.device, device);
    assert!(last.revoked);
    assert!(last.lockers.is_empty());
    assert_eq!(
        alice.server(ServerRequest::DeviceRevoke { device }),
        Err(ServerCode::AlreadyRevoked)
    );
    let after = alice
        .create(famille, "Après le vol", "nouveau-secret")
        .unwrap();
    alice.sync();

    // At its next session the phone gets its revocation, signed by Alice's member key,
    // verifies it, and erases its shared lockers (ADR 0089): what it read is gone from it,
    // what Alice wrote afterwards never reached it. Its personal locker is kept, and the
    // vault is back to the Self mode.
    assert_eq!(
        phone.server(ServerRequest::ServerSync),
        Err(ServerCode::DeviceRevoked)
    );
    assert!(phone.password(famille, secret).is_err());
    assert!(phone.password(travail, s2).is_err());
    assert!(phone.password(famille, after).is_err());
    assert_eq!(phone.password(phone_personal, own).unwrap(), "1234-portail");
    assert!(lockers_of(&mut phone).iter().all(|l| l.personal));
    match phone.server(ServerRequest::ServerStatus).unwrap() {
        ServerReply::Status {
            server, lockers, ..
        } => {
            assert!(server.is_none() && lockers.is_empty());
        }
        other => panic!("status expected, got {other:?}"),
    }
    assert_eq!(
        phone.server(ServerRequest::ServerSync),
        Err(ServerCode::NotJoined)
    );
    // Also after a restart: nothing of the shared lockers comes back.
    phone.restart();
    assert!(phone.password(famille, secret).is_err());
    assert_eq!(phone.password(phone_personal, own).unwrap(), "1234-portail");
    // Alice is not affected.
    assert_eq!(alice.password(famille, after).unwrap(), "nouveau-secret");
}

// -----------------------------------------------------------------------------------------
// Organisation policy (ADR 0086, lot A; `docs/api-locale.md` § 27)
// -----------------------------------------------------------------------------------------

use hirzla_access::org_policy::{AccountKind, OrgRules, Rules, RULE_AUTO_LOCK_MAX};
use hirzla_core::org::proto::{offer_rules, OrgReply, OrgRequest, PolicyView};

fn org(m: &mut Member, r: OrgRequest) -> Result<OrgReply, ServerCode> {
    m.core.handle_org(r)
}

fn view(m: &mut Member) -> PolicyView {
    match org(m, OrgRequest::OrgPolicyRead) {
        Ok(OrgReply::Policy(v)) => v,
        other => panic!("policy expected, got {other:?}"),
    }
}

fn set_kind(
    by: &mut Member,
    member: Id16,
    account_kind: AccountKind,
    not_after_ms: Option<u64>,
) -> Result<OrgReply, ServerCode> {
    org(
        by,
        OrgRequest::AccountKindSet {
            member,
            account_kind,
            not_after_ms,
        },
    )
}

fn refused<T>(code: ErrorCode) -> Result<T, ServerCode> {
    Err(ServerCode::General(code))
}

fn now_ms() -> u64 {
    u64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap()
}

/// Encrypted export of `locker`, through the export service (`docs/api-locale.md` § 25).
fn export(m: &mut Member, locker: Id16, dir: &Path) -> Result<(), ErrorCode> {
    use hirzla_core::locker_export::proto::{ExportCode, ExportRequest};
    use hirzla_core::locker_export::service::serve;
    use hirzla_vault::export::ExportCost;
    let core = std::mem::replace(
        &mut m.core,
        Core::new(
            config(&m.vault),
            Arc::new(Log::new(Box::new(std::io::sink()))),
        ),
    );
    let lock = std::sync::Mutex::new(core);
    let result = serve(
        || lock.lock().unwrap(),
        ExportRequest::LockerExport {
            locker,
            path: dir.join("casier.hirzla-export").display().to_string(),
            password: Some(z("une phrase choisie assez longue")),
        },
        ExportCost {
            m_kib: MIN_M_KIB,
            t: MIN_T,
            p: 1,
        },
    );
    m.core = lock.into_inner().unwrap();
    match result {
        Ok(_) => Ok(()),
        Err(ExportCode::General(c)) => Err(c),
        Err(other) => panic!("unexpected {other:?}"),
    }
}

/// Alice creates the policy locker, the administrator registers it; Carol (contractor) and
/// Dave (machine) receive it at their next synchronisation, Carol confirms its fingerprint.
/// The policy proposed by Alice and approved by Bob reaches Carol: her settings come down,
/// the export is refused. Then her deadline passes: the vault locks, refuses to open, and
/// the server refuses her session. Every refusal on the way.
#[test]
fn the_organisation_policy_reaches_a_contractor_until_her_deadline() {
    let tmp = tempdir();
    let (server, mut m, racine) = joined(tmp.path(), &["alice", "bob", "carol", "dave"]);
    let [alice, bob, carol, dave] = &mut m[..] else {
        unreachable!()
    };
    let ids = (alice.id, bob.id, carol.id, dave.id);
    grant(alice, racine, ids.2, Role::Editor, None).unwrap();
    carol.sync();
    carol.create(racine, "Accès", "mot-de-passe").unwrap();

    // No policy locker: the rules of a contractor without policy, nothing constrains.
    let v = view(carol);
    assert_eq!(
        (v.designation.is_some(), v.account_kind, v.received),
        (false, AccountKind::Contractor.code(), false)
    );
    assert_eq!(v.rules, hirzla_access::org_policy::default_rules());
    assert!(v.forced.is_empty());
    assert_eq!(
        org(alice, OrgRequest::OrgRulesRead),
        refused(ErrorCode::Unauthorized)
    );
    assert_eq!(
        org(alice, OrgRequest::AccountKindList),
        refused(ErrorCode::Unauthorized)
    );
    assert_eq!(
        set_kind(alice, ids.2, AccountKind::Contractor, None),
        refused(ErrorCode::Unauthorized)
    );

    // Alice creates it, pinned at once and verified; a second one is refused.
    let OrgReply::Created(d) = org(alice, OrgRequest::PolicyLockerCreate).unwrap() else {
        panic!("designation expected");
    };
    assert!(d.verified);
    assert_eq!(
        org(alice, OrgRequest::PolicyLockerCreate),
        refused(ErrorCode::Unauthorized)
    );
    assert_eq!(view(alice).designation, Some(d.clone()));
    // Nothing is written in it but the operations of § 27.
    assert_eq!(
        alice.create(d.locker, "Note", "valeur"),
        Err(ErrorCode::InvalidInput)
    );
    // The server does not designate it yet: Bob, synchronised, has nothing pinned.
    bob.sync();
    assert_eq!(view(bob).designation, None);

    // The administrator registers it with its fingerprint; a wrong fingerprint is refused.
    let mut wrong = d.fingerprint.clone().into_bytes();
    wrong[0] = if wrong[0] == b'A' { b'B' } else { b'A' };
    let wrong = String::from_utf8(wrong).unwrap();
    assert!(server
        .admin()
        .register_policy_locker(&d.locker, &wrong)
        .is_err());
    server
        .admin()
        .register_policy_locker(&d.locker, &d.fingerprint)
        .unwrap();

    // Bob becomes an owner there (the policy takes a quorum of two). Carol is a contractor
    // until a deadline, Dave a machine: each is granted `Reader` there with its kind.
    grant(alice, d.locker, ids.1, Role::Owner, None).unwrap();
    let deadline = now_ms() + 3_600_000;
    set_kind(alice, ids.0, AccountKind::Internal, None).unwrap();
    set_kind(alice, ids.2, AccountKind::Contractor, Some(deadline)).unwrap();
    set_kind(alice, ids.3, AccountKind::Machine, None).unwrap();
    // A machine is never an owner nor a manager, of any locker.
    assert_eq!(
        grant(alice, racine, ids.3, Role::Owner, None),
        refused(ErrorCode::InvalidInput)
    );
    assert_eq!(
        grant(alice, racine, ids.3, Role::Manager, None),
        refused(ErrorCode::InvalidInput)
    );
    grant(alice, racine, ids.3, Role::Reader, None).unwrap();
    let OrgReply::Accounts(accounts) = org(alice, OrgRequest::AccountKindList).unwrap() else {
        panic!("accounts expected");
    };
    let kinds: Vec<(Id16, u64, Option<u64>, bool)> = accounts
        .iter()
        .map(|a| (a.member, a.account_kind, a.not_after_ms, a.reader))
        .collect();
    let mut expected = vec![
        (ids.0, 1, None, true),
        (ids.1, 2, None, true),
        (ids.2, 2, Some(deadline), true),
        (ids.3, 3, None, true),
    ];
    expected.sort();
    assert_eq!(kinds, expected);

    // Carol synchronises: the server's designation is pinned, not verified yet.
    carol.sync();
    dave.sync();
    let v = view(carol);
    let pinned = v.designation.clone().unwrap();
    assert_eq!(
        (pinned.locker, &pinned.fingerprint, pinned.verified),
        (d.locker, &d.fingerprint, false)
    );
    assert_eq!(
        (v.account_kind, v.not_after_ms, v.received),
        (2, Some(deadline), false)
    );
    assert_eq!(view(dave).account_kind, 3);
    // A reader of the policy locker acts on nothing there.
    assert_eq!(
        set_kind(carol, ids.2, AccountKind::Internal, None),
        refused(ErrorCode::Unauthorized)
    );
    assert_eq!(
        org(carol, OrgRequest::PolicyLockerCreate),
        refused(ErrorCode::Unauthorized)
    );
    // The fingerprint compared out of band: a wrong one is refused, the right one confirms.
    assert_eq!(
        org(
            carol,
            OrgRequest::PolicyLockerConfirm {
                fingerprint: wrong.clone()
            }
        ),
        refused(ErrorCode::InvalidInput)
    );
    assert!(!view(carol).designation.unwrap().verified);
    org(
        carol,
        OrgRequest::PolicyLockerConfirm {
            fingerprint: d.fingerprint.to_lowercase(),
        },
    )
    .unwrap();
    assert!(view(carol).designation.unwrap().verified);

    // Alice proposes a policy; alone she does not meet the quorum, Bob approves.
    let rules = OrgRules {
        by_kind: [(
            2,
            Rules {
                auto_lock_max_s: Some(60),
                clipboard_clear_max_s: Some(10),
                export: Some(false),
                approval: Some(1),
                ..Rules::default()
            },
        )]
        .into(),
    };
    let OrgReply::Request(q) = org(
        alice,
        OrgRequest::OrgPolicyPropose {
            rules: rules.clone(),
        },
    )
    .unwrap() else {
        panic!("request expected");
    };
    assert_eq!(
        (q.action, q.locker, q.required),
        (QuorumAction::OrgPolicy, d.locker, 2)
    );
    assert_eq!(
        alice.server(ServerRequest::QuorumApply { request: q.request }),
        Err(ServerCode::QuorumNotMet(1, 2))
    );
    assert_eq!(
        org(
            carol,
            OrgRequest::OrgPolicyPropose {
                rules: rules.clone()
            }
        ),
        refused(ErrorCode::Unauthorized)
    );
    bob.sync();
    // Carol is only a reader there: she cannot approve.
    assert_eq!(approve(carol, &q.offer), Err(ServerCode::Forbidden));
    // Bob is shown the rules before he signs; nothing is in force yet.
    assert_eq!(offer_rules(&q.offer), Some(rules.clone()));
    assert_eq!(
        org(bob, OrgRequest::OrgRulesRead),
        Ok(OrgReply::Rules(None))
    );
    let token = approve(bob, &q.offer).unwrap();
    collect(alice, &token).unwrap();
    alice
        .server(ServerRequest::QuorumApply { request: q.request })
        .unwrap();
    // The whole policy, for whoever holds a role in the policy locker.
    assert_eq!(
        org(alice, OrgRequest::OrgRulesRead),
        Ok(OrgReply::Rules(Some(rules.clone())))
    );

    // Carol synchronises: the rules of her kind apply, her local settings are not changed.
    carol.sync();
    let v = view(carol);
    assert!(v.received);
    assert_eq!(v.rules.auto_lock_max_s, Some(60));
    assert_eq!(v.not_applied, vec![6]);
    assert_eq!(
        v.forced.iter().map(|f| f.key).collect::<Vec<_>>(),
        vec![RULE_AUTO_LOCK_MAX, 5]
    );
    assert_eq!(
        carol.core.auto_lock_delay(),
        std::time::Duration::from_secs(60)
    );
    assert_eq!(carol.core.clipboard_clear_s(), 10);
    assert_eq!(
        export(carol, racine, tmp.path()),
        Err(ErrorCode::PolicyEnforced)
    );
    // Nor does a secret of a shared locker go to a locker of her vault (ADR 0103 § 5); the
    // preview says so, and the other way stays open.
    let own = personal_locker(carol);
    let held = active(carol, racine)[0];
    assert_eq!(
        transfer(carol, racine, &[held], own),
        refused(ErrorCode::PolicyEnforced)
    );
    assert_eq!(active(carol, racine), vec![held]);
    assert!(active(carol, own).is_empty());
    let (targets, _) = preview(carol, racine, &[held]);
    assert_eq!(
        targets
            .iter()
            .map(|t| (t.locker, t.refusal))
            .collect::<Vec<_>>(),
        vec![(own, Some(ServerCode::General(ErrorCode::PolicyEnforced)))]
    );
    let mine = carol.create(own, "À moi", "x").unwrap();
    let (targets, _) = preview(carol, own, &[mine]);
    assert_eq!(
        targets
            .iter()
            .map(|t| (t.locker, t.refusal))
            .collect::<Vec<_>>(),
        vec![(racine, None)],
        "the policy locker is never offered"
    );
    assert_eq!(
        transfer(carol, own, &[mine], d.locker),
        Err(ServerCode::Forbidden)
    );
    // An internal account, without rules for its kind, keeps its own settings; an account
    // without `AccountPut` is a contractor (Bob).
    bob.sync();
    assert_eq!(
        bob.core.auto_lock_delay(),
        std::time::Duration::from_secs(60)
    );
    assert!(alice.core.auto_lock_delay() > std::time::Duration::from_secs(60));
    // Restarted, the pin and the policy come back from the annex.
    carol.restart();
    assert_eq!(
        carol.core.auto_lock_delay(),
        std::time::Duration::from_secs(60)
    );
    assert!(view(carol).designation.unwrap().verified);

    // Alice brings the deadline close; once it passes, Carol's vault locks at the next tick.
    let soon = now_ms() + 2_500;
    set_kind(alice, ids.2, AccountKind::Contractor, Some(soon)).unwrap();
    carol.sync();
    assert!(carol.core.is_unlocked());
    while now_ms() <= soon + 200 {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    carol.core.tick(std::time::Instant::now());
    assert!(!carol.core.is_unlocked());
    // It no longer opens, and says until when the account ran.
    let e = carol
        .core
        .handle(Request::Unlock {
            password: z(PASSWORD),
        })
        .unwrap_err();
    assert_eq!((e.code, e.detail), (ErrorCode::AccountExpired, Some(soon)));
    assert!(!carol.core.is_unlocked());
    // The server refuses her session too; Dave's still opens.
    assert_eq!(session_lockers(&server, &carol.device()), None);
    dave.core.handle(Request::Lock).unwrap();
    assert!(session_lockers(&server, &dave.device()).is_some());
    // The owners see her account expired.
    let OrgReply::Accounts(accounts) = org(alice, OrgRequest::AccountKindList).unwrap() else {
        panic!("accounts expected");
    };
    let expired: Vec<Id16> = accounts
        .iter()
        .filter(|a| a.expired)
        .map(|a| a.member)
        .collect();
    assert_eq!(expired, vec![ids.2]);

    // Alice extends the deadline: at the opening, once the password is verified, Carol's core
    // synchronises the policy locker alone, reads the extension and opens the vault.
    let later = now_ms() + 3_600_000;
    set_kind(alice, ids.2, AccountKind::Contractor, Some(later)).unwrap();
    let racine_cursor = |m: &mut Member| {
        m.status()
            .into_iter()
            .find(|l| l.id == racine)
            .map(|l| l.cursor)
    };
    alice
        .create(racine, "Écrit pendant l'échéance", "x")
        .unwrap();
    alice.sync();
    carol
        .core
        .handle(Request::Unlock {
            password: z(PASSWORD),
        })
        .unwrap();
    assert!(carol.core.is_unlocked());
    assert_eq!(view(carol).not_after_ms, Some(later));
    // No other locker was touched: what Alice wrote meanwhile comes with the next sync.
    let before = racine_cursor(carol);
    carol.sync();
    assert!(racine_cursor(carol) > before);
}

/// A kind this version does not know, written by another client: the operation is valid
/// (ADR 0086 § 1), but the device it reaches does not open the vault (`PolicyUnreadable`).
#[test]
fn an_unknown_account_kind_keeps_the_vault_closed() {
    let tmp = tempdir();
    let (server, mut m, racine) = joined(tmp.path(), &["alice", "carol"]);
    let [alice, carol] = &mut m[..] else {
        unreachable!()
    };
    grant(alice, racine, carol.id, Role::Reader, None).unwrap();
    let OrgReply::Created(d) = org(alice, OrgRequest::PolicyLockerCreate).unwrap() else {
        panic!("designation expected");
    };
    let create_op = server
        .admin()
        .register_policy_locker(&d.locker, &d.fingerprint)
        .unwrap();
    set_kind(alice, carol.id, AccountKind::Contractor, None).unwrap();
    carol.sync();
    assert_eq!(view(carol).designation.map(|p| p.locker), Some(d.locker));

    // Another client of Alice's writes kind 9 for Carol.
    alice.core.handle(Request::Lock).unwrap();
    let dev = Arc::new(alice.device());
    let mut r = Replica::join(
        Arc::clone(&dev),
        AccessAuthorizer,
        d.locker,
        Some(create_op),
    );
    let mut c = Client::connect(
        server.running.addr,
        SERVER_NAME,
        &server.device_tls,
        None,
        &Identity::Device {
            device: &dev,
            present_cert: true,
        },
    )
    .unwrap();
    let mut cursor = 0;
    c.sync(&mut r, &mut cursor).unwrap();
    assert!(view(carol).alerts.is_empty());

    // What a device signals without rejecting anything (ADR 0086 § 1, § 2): a secret in the
    // policy locker (3), Alice herself made a machine while she owns lockers (4), an
    // `AccountPut` in another locker (2).
    r.put_secret(
        None,
        SecretType::Password,
        hirzla_vault::secret::SecretEdit {
            set: vec![(Field::Title, FieldValue::Text(z("Égaré")))],
            ..Default::default()
        },
    )
    .unwrap();
    r.account_put(alice.id, 3, None).unwrap();
    c.sync(&mut r, &mut cursor).unwrap();
    let mut other = Replica::join(Arc::clone(&dev), AccessAuthorizer, racine, None);
    let mut other_cursor = 0;
    c.sync(&mut other, &mut other_cursor).unwrap();
    other.account_put(carol.id, 2, None).unwrap();
    c.sync(&mut other, &mut other_cursor).unwrap();
    carol.sync();
    assert_eq!(view(carol).alerts, vec![2, 3, 4]);

    r.account_put(carol.id, 9, None).unwrap();
    c.sync(&mut r, &mut cursor).unwrap();
    let _ = c.bye();

    carol.server(ServerRequest::ServerSync).unwrap();
    assert!(!carol.core.is_unlocked());
    let e = carol
        .core
        .handle(Request::Unlock {
            password: z(PASSWORD),
        })
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::PolicyUnreadable);

    // Erin joins with a link that designates another policy locker: she pins it, and the
    // server's designation, different, is refused and signalled (alert 1).
    let mut erin = Member::new(tmp.path(), "erin");
    server.register(&erin.member_keys);
    alice
        .core
        .handle(Request::Unlock {
            password: z(PASSWORD),
        })
        .unwrap();
    let fingerprint = server_fingerprint(alice);
    let link = Invitation {
        address: server.url(),
        roots: server.ca_pem.clone(),
        fingerprint,
        policy_locker: Some(hirzla_sync::text::PolicyLockerRef {
            locker: [0x77; 16],
            create_op: [0x66; 48],
        }),
    }
    .encode()
    .unwrap();
    erin.server(ServerRequest::ServerJoinLink { link }).unwrap();
    assert_eq!(
        view(&mut erin).designation.map(|p| p.locker),
        Some([0x77; 16])
    );
    erin.sync();
    let v = view(&mut erin);
    assert_eq!(v.designation.map(|p| p.locker), Some([0x77; 16]));
    assert_eq!(v.alerts, vec![1]);
}

/// A server that refuses the pinned policy locker to a device does not loosen what that
/// device has read there (ADR 0086 § 5): the rules, the export refusal and the deadline stay,
/// also after a restart. The refusal is obtained here by removing Carol from the policy
/// locker, whose `Revoke` the server no longer serves her.
#[test]
fn a_refused_policy_locker_keeps_the_policy() {
    let tmp = tempdir();
    let (server, mut m, racine) = joined(tmp.path(), &["alice", "bob", "carol"]);
    let [alice, bob, carol] = &mut m[..] else {
        unreachable!()
    };
    grant(alice, racine, carol.id, Role::Editor, None).unwrap();
    let OrgReply::Created(d) = org(alice, OrgRequest::PolicyLockerCreate).unwrap() else {
        panic!("designation expected");
    };
    server
        .admin()
        .register_policy_locker(&d.locker, &d.fingerprint)
        .unwrap();
    // The policy takes a quorum of two: Bob owns the policy locker too.
    grant(alice, d.locker, bob.id, Role::Owner, None).unwrap();
    let deadline = now_ms() + 3_600_000;
    set_kind(alice, carol.id, AccountKind::Contractor, Some(deadline)).unwrap();
    let rules = OrgRules {
        by_kind: [(
            2,
            Rules {
                auto_lock_max_s: Some(60),
                export: Some(false),
                ..Rules::default()
            },
        )]
        .into(),
    };
    let OrgReply::Request(q) = org(alice, OrgRequest::OrgPolicyPropose { rules }).unwrap() else {
        panic!("request expected");
    };
    bob.sync();
    let token = approve(bob, &q.offer).unwrap();
    collect(alice, &token).unwrap();
    alice
        .server(ServerRequest::QuorumApply { request: q.request })
        .unwrap();
    carol.sync();
    let before = view(carol);
    assert!(before.received);
    assert_eq!(before.not_after_ms, Some(deadline));
    assert_eq!(before.rules.auto_lock_max_s, Some(60));

    assert_eq!(
        alice.server(ServerRequest::RoleRevoke {
            locker: d.locker,
            member: carol.id
        }),
        Ok(ServerReply::Done)
    );
    alice.sync();
    let reports = carol.sync();
    assert!(
        !reports
            .iter()
            .find(|r| r.locker == d.locker)
            .unwrap()
            .access,
        "the server refuses the policy locker"
    );

    let kept = |carol: &mut Member| {
        let v = view(carol);
        assert!(v.received);
        assert_eq!(v.not_after_ms, Some(deadline));
        assert_eq!(v.rules, before.rules);
        assert_eq!(
            carol.core.auto_lock_delay(),
            std::time::Duration::from_secs(60)
        );
        assert_eq!(
            export(carol, racine, tmp.path()),
            Err(ErrorCode::PolicyEnforced)
        );
    };
    kept(carol);
    carol.restart();
    kept(carol);
}

// -----------------------------------------------------------------------------------------
// Moving secrets to another locker (ADR 0103, `docs/api-locale.md` § 30)
// -----------------------------------------------------------------------------------------

type Results = Vec<(Id16, Outcome)>;

/// Accepts the readers the preview tells at this moment, then moves.
fn transfer_to(
    m: &mut Member,
    from: Id16,
    secrets: &[Id16],
    to: Id16,
    folder: Option<Id16>,
) -> Result<(Results, u64), ServerCode> {
    let approved = gains(m, from, secrets, to);
    transfer_approved(m, from, secrets, to, folder, approved)
}

/// Those who would gain access, as the preview tells them.
fn gains(m: &mut Member, from: Id16, secrets: &[Id16], to: Id16) -> Vec<ApprovedReader> {
    preview(m, from, secrets)
        .0
        .iter()
        .find(|t| t.locker == to)
        .map(|t| t.gains.iter().map(ApprovedReader::from).collect())
        .unwrap_or_default()
}

fn transfer_approved(
    m: &mut Member,
    from: Id16,
    secrets: &[Id16],
    to: Id16,
    folder: Option<Id16>,
    approved: Vec<ApprovedReader>,
) -> Result<(Results, u64), ServerCode> {
    match m.core.handle_transfer(TransferRequest::Transfer {
        from,
        secrets: secrets.to_vec(),
        to,
        folder,
        approved,
    })? {
        TransferReply::Transferred {
            results,
            links_left,
        } => Ok((results, links_left)),
        other => panic!("unexpected {other:?}"),
    }
}

fn transfer(m: &mut Member, from: Id16, secrets: &[Id16], to: Id16) -> Result<Results, ServerCode> {
    transfer_to(m, from, secrets, to, None).map(|(r, _)| r)
}

fn preview(m: &mut Member, from: Id16, secrets: &[Id16]) -> (Vec<Target>, Vec<(Id16, ServerCode)>) {
    match m
        .core
        .handle_transfer(TransferRequest::Preview {
            from,
            secrets: secrets.to_vec(),
        })
        .unwrap()
    {
        TransferReply::Preview { targets, blocked } => (targets, blocked),
        other => panic!("unexpected {other:?}"),
    }
}

fn moved(r: &(Id16, Outcome)) -> Id16 {
    match r.1 {
        Outcome::Moved { id } => id,
        other => panic!("a move expected, got {other:?}"),
    }
}

fn listed_in(m: &mut Member, locker: Id16, trashed: bool) -> Vec<Id16> {
    match m
        .core
        .handle(Request::List {
            query: None,
            include_trash: true,
            logins: false,
        })
        .unwrap()
    {
        Reply::List { entries, .. } => entries
            .iter()
            .filter(|e| e.locker == locker && (e.state == SecretState::Trash as u64) == trashed)
            .map(|e| e.id)
            .collect(),
        other => panic!("unexpected {other:?}"),
    }
}

fn active(m: &mut Member, locker: Id16) -> Vec<Id16> {
    listed_in(m, locker, false)
}

fn personal_locker(m: &mut Member) -> Id16 {
    match m
        .core
        .handle(Request::List {
            query: None,
            include_trash: false,
            logins: false,
        })
        .unwrap()
    {
        Reply::List { lockers, .. } => lockers.iter().find(|l| l.personal).unwrap().id,
        other => panic!("unexpected {other:?}"),
    }
}

fn shared_locker(m: &mut Member, name: &str) -> Id16 {
    match m
        .server(ServerRequest::SharedLockerCreate { name: z(name) })
        .unwrap()
    {
        ServerReply::LockerCreated(l) => l,
        other => panic!("unexpected {other:?}"),
    }
}

/// A secret kept in a personal locker goes to a shared one: the members read it without any
/// other step, in the folder asked for. An editor takes it out again; a reader does not.
#[test]
fn a_secret_moves_to_a_shared_locker_and_back() {
    let tmp = tempdir();
    let (_server, mut m, team) = joined(tmp.path(), &["alice", "bob", "carol"]);
    let [alice, bob, carol] = &mut m[..] else {
        unreachable!()
    };
    grant(alice, team, bob.id, Role::Editor, None).unwrap();
    grant(alice, team, carol.id, Role::Reader, None).unwrap();
    set_name(bob, "Bob").unwrap();
    let own = personal_locker(alice);
    let FolderReply::Created(web) = folder(
        alice,
        FolderRequest::Create {
            locker: team,
            name: z("Web"),
            parent: None,
        },
    )
    .unwrap() else {
        panic!("folder expected")
    };
    let a = alice.create(own, "Site", "mot-de-passe").unwrap();
    let b = alice.create(own, "Forge", "autre").unwrap();
    alice.sync();

    // Who gains access is told before anything is written.
    let (targets, blocked) = preview(alice, own, &[a, b]);
    assert!(blocked.is_empty());
    let [t] = &targets[..] else {
        panic!("one target expected")
    };
    assert_eq!((t.locker, t.shared, t.refusal), (team, true, None));
    assert_eq!(t.folders.len(), 1);
    let mut gains: Vec<_> = t.gains.iter().map(|r| (r.member, r.name.clone())).collect();
    gains.sort();
    let mut expected = vec![(bob.id, Some("Bob".to_owned())), (carol.id, None)];
    expected.sort();
    assert_eq!(gains, expected);
    assert!(t.gains.iter().any(|r| r.fingerprint == bob.fingerprint));
    assert!(t.loses.is_empty() && t.stays.is_empty());

    let (results, left) = transfer_to(alice, own, &[a, b], team, Some(web)).unwrap();
    assert_eq!(left, 0);
    let (a2, b2) = (moved(&results[0]), moved(&results[1]));
    assert_eq!(listed_in(alice, own, true).len(), 2);
    assert!(active(alice, own).is_empty());
    // Everything already left: nothing waits for another synchronisation.
    assert!(alice.status().iter().all(|l| l.unsent == 0));
    bob.sync();
    carol.sync();
    assert_eq!(bob.password(team, a2).unwrap(), "mot-de-passe");
    assert_eq!(carol.password(team, b2).unwrap(), "autre");
    assert!(shared_tree(bob, team).placements.contains(&(a2, web)));

    // Carol, a reader, moves nothing: neither out nor in.
    let hers = personal_locker(carol);
    assert_eq!(
        transfer(carol, team, &[a2], hers).unwrap(),
        vec![(a2, Outcome::Refused(ServerCode::Forbidden))]
    );
    let note = carol.create(hers, "À elle", "x").unwrap();
    assert_eq!(
        transfer(carol, hers, &[note], team),
        Err(ServerCode::Forbidden)
    );
    let (targets, blocked) = preview(carol, team, &[a2]);
    assert_eq!(blocked, vec![(a2, ServerCode::Forbidden)]);
    assert_eq!(targets[0].locker, hers);
    assert_eq!(
        preview(carol, hers, &[note]).0[0].refusal,
        Some(ServerCode::Forbidden)
    );
    assert_eq!(active(carol, hers), vec![note]);

    // Bob, an editor, takes one out; those who could read it are told to him.
    let his = personal_locker(bob);
    let (targets, _) = preview(bob, team, &[a2]);
    assert_eq!(targets[0].loses.len(), 2);
    assert!(targets[0].gains.is_empty());
    let out = moved(&transfer(bob, team, &[a2], his).unwrap()[0]);
    assert_eq!(bob.password(his, out).unwrap(), "mot-de-passe");
    bob.sync();
    alice.sync();
    assert_eq!(active(alice, team), vec![b2]);
    // The trash of the shared locker still gives it to its members.
    assert_eq!(listed_in(alice, team, true), vec![a2]);
    assert_eq!(alice.password(team, a2).unwrap(), "mot-de-passe");
}

/// A right withdrawn and not known here yet is found by the first synchronisation; without
/// server, nothing is written, and a move out of a shared locker still works.
#[test]
fn rights_are_judged_on_what_the_server_says_now() {
    let tmp = tempdir();
    let (server, mut m, team) = joined(tmp.path(), &["alice", "bob"]);
    let [alice, bob] = &mut m[..] else {
        unreachable!()
    };
    grant(alice, team, bob.id, Role::Editor, None).unwrap();
    let held = alice.create(team, "Commun", "x").unwrap();
    alice.sync();
    bob.sync();
    let his = personal_locker(bob);
    let id = bob.create(his, "Site", "mot-de-passe").unwrap();
    grant(alice, team, bob.id, Role::Reader, None).unwrap();
    alice.sync();
    assert_eq!(transfer(bob, his, &[id], team), Err(ServerCode::Forbidden));
    assert_eq!(active(bob, his), vec![id]);
    assert_eq!(active(bob, team), vec![held]);

    let own = personal_locker(alice);
    let mine = alice.create(own, "À moi", "y").unwrap();
    server.running.stop();
    assert_eq!(
        transfer(alice, own, &[mine], team),
        Err(ServerCode::ServerUnreachable)
    );
    assert_eq!(active(alice, own), vec![mine]);
    assert_eq!(active(alice, team), vec![held]);
    let out = moved(&transfer(alice, team, &[held], own).unwrap()[0]);
    assert_eq!(alice.password(own, out).unwrap(), "x");
    assert_eq!(listed_in(alice, team, true), vec![held]);
}

/// A member added to the target locker after the preview, and not known here yet, does not get
/// the secret without the user accepting it: nothing is written, and the next preview names
/// that member (ADR 0103 § 4).
#[test]
fn a_reader_added_after_the_preview_refuses_the_move() {
    let tmp = tempdir();
    let (_server, mut m, team) = joined(tmp.path(), &["alice", "bob", "carol"]);
    let [alice, bob, carol] = &mut m[..] else {
        unreachable!()
    };
    grant(alice, team, bob.id, Role::Editor, None).unwrap();
    alice.sync();
    bob.sync();
    let his = personal_locker(bob);
    let a = bob.create(his, "Site", "mot-de-passe").unwrap();
    let b = bob.create(his, "Forge", "autre").unwrap();
    let shown = gains(bob, his, &[a, b], team);
    assert_eq!(
        shown.iter().map(|r| r.member).collect::<Vec<_>>(),
        [alice.id]
    );

    grant(alice, team, carol.id, Role::Reader, None).unwrap();
    alice.sync();
    let refused = Err(ServerCode::ReadersChanged);
    assert_eq!(
        transfer_approved(bob, his, &[a, b], team, None, shown.clone()),
        refused
    );
    // Nothing was copied, here or on the server, and the originals did not move.
    assert_eq!(active(bob, his).len(), 2);
    assert!(listed_in(bob, his, true).is_empty());
    assert!(active(bob, team).is_empty());
    bob.sync();
    carol.sync();
    assert!(active(carol, team).is_empty());

    // The refusal lasts until the new reader is accepted, by member and by key.
    let now = gains(bob, his, &[a, b], team);
    assert_eq!(now.len(), 2);
    assert!(now.iter().any(|r| r.member == carol.id));
    assert_eq!(
        transfer_approved(bob, his, &[a], team, None, shown),
        refused
    );
    assert_eq!(
        transfer_approved(bob, his, &[a], team, None, Vec::new()),
        refused
    );
    let mut other_key = now.clone();
    other_key[0].fingerprint = "AUTRE".into();
    assert_eq!(
        transfer_approved(bob, his, &[a], team, None, other_key),
        refused
    );
    let (r, _) = transfer_approved(bob, his, &[a, b], team, None, now.clone()).unwrap();
    let there = moved(&r[0]);
    carol.sync();
    assert_eq!(carol.password(team, there).unwrap(), "mot-de-passe");

    // Fewer readers than accepted is no surprise.
    let c = bob.create(his, "Banque", "z").unwrap();
    assert_eq!(
        alice.server(ServerRequest::RoleRevoke {
            locker: team,
            member: carol.id
        }),
        Ok(ServerReply::Done)
    );
    alice.sync();
    moved(
        &transfer_approved(bob, his, &[c], team, None, now)
            .unwrap()
            .0[0],
    );
}

/// The transport of attachments through the server is not there: a refusal, not a loss.
#[test]
fn a_secret_with_an_attachment_stays_out_of_a_shared_locker() {
    let tmp = tempdir();
    let (_server, mut m, team) = joined(tmp.path(), &["alice"]);
    let alice = &mut m[0];
    let own = personal_locker(alice);
    let plain = alice.create(own, "Sans fichier", "x").unwrap();
    alice.core.handle(Request::Lock).unwrap();
    let mut v = Vault::open(&alice.vault, PASSWORD).unwrap();
    let file = v
        .add_attachment(own, "plan.pdf", "application/pdf", b"contenu")
        .unwrap();
    let with_file = v
        .create_secret(
            own,
            SecretType::File,
            SecretEdit {
                set: vec![(Field::Title, FieldValue::text("Plan"))],
                add: vec![(SetKind::Attachments, SetValue::Attachment(file))],
                ..SecretEdit::default()
            },
        )
        .unwrap();
    v.close();
    alice.restart();
    let (targets, blocked) = preview(alice, own, &[plain, with_file]);
    assert!(blocked.is_empty());
    assert_eq!(targets[0].stays, vec![with_file]);
    let r = transfer(alice, own, &[with_file, plain], team).unwrap();
    assert_eq!(
        r[0],
        (
            with_file,
            Outcome::Refused(ServerCode::General(ErrorCode::Unsupported))
        )
    );
    assert_eq!(active(alice, team), vec![moved(&r[1])]);
    assert_eq!(active(alice, own), vec![with_file]);
}

/// What a relay does with a connection, given its rank: cut it, or let it pass.
type Gate = Box<dyn FnMut(usize) -> bool + Send>;

/// A relay in front of `server`; `gate` is asked before each connection is passed on.
fn relay(server: &Server, mut gate: Gate) -> (String, Arc<Mutex<Option<Gate>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!(
        "hirzla://127.0.0.1:{}",
        listener.local_addr().unwrap().port()
    );
    let upstream = server.running.addr;
    let next: Arc<Mutex<Option<Gate>>> = Arc::default();
    let replaced = Arc::clone(&next);
    std::thread::spawn(move || {
        let mut rank = 0;
        for client in listener.incoming() {
            let Ok(client) = client else { return };
            if let Some(g) = replaced.lock().unwrap().take() {
                (gate, rank) = (g, 0);
            }
            rank += 1;
            if !gate(rank) {
                continue;
            }
            let up = TcpStream::connect(upstream).unwrap();
            for (mut from, mut to) in [
                (client.try_clone().unwrap(), up.try_clone().unwrap()),
                (up, client),
            ] {
                std::thread::spawn(move || {
                    let _ = std::io::copy(&mut from, &mut to);
                    let _ = to.shutdown(Shutdown::Write);
                });
            }
        }
    });
    (url, next)
}

/// Alice behind a relay, Bob straight to the server, both owners or editors of two shared
/// lockers.
#[allow(clippy::type_complexity)]
fn behind_a_relay(
    tmp: &Path,
) -> (
    Server,
    Member,
    Member,
    (Id16, Id16),
    Arc<Mutex<Option<Gate>>>,
) {
    let server = Server::start(tmp);
    let mut alice = Member::new(tmp, "alice");
    let mut bob = Member::new(tmp, "bob");
    server.register(&alice.member_keys);
    server.register(&bob.member_keys);
    let (url, gate) = relay(&server, Box::new(|_| true));
    alice
        .server(ServerRequest::ServerJoin {
            url,
            roots: server.ca_pem.clone(),
            fingerprint: None,
        })
        .unwrap();
    let fingerprint = server_fingerprint(&mut alice);
    alice
        .server(ServerRequest::ServerConfirm {
            fingerprint: fingerprint.clone(),
        })
        .unwrap();
    bob.join(&server, Some(&fingerprint)).unwrap();
    let from = shared_locker(&mut alice, "Départ");
    let to = shared_locker(&mut alice, "Arrivée");
    for l in [from, to] {
        grant(&mut alice, l, bob.id, Role::Editor, None).unwrap();
    }
    alice.sync();
    bob.sync();
    (server, alice, bob, (from, to), gate)
}

/// The network goes down between the copy and its confirmation: the original stays active,
/// and the answer says so. Nothing is lost, and nothing is taken up later on its own.
#[test]
fn a_cut_after_the_copy_keeps_the_original() {
    let tmp = tempdir();
    let (_server, mut alice, mut bob, (from, to), gate) = behind_a_relay(tmp.path());
    let id = alice.create(from, "Site", "mot-de-passe").unwrap();
    alice.sync();
    // The first synchronisation of the move passes, the second is cut.
    *gate.lock().unwrap() = Some(Box::new(|rank| rank == 1));
    let r = transfer(&mut alice, from, &[id], to).unwrap();
    let Outcome::Kept { id: copy, code } = r[0].1 else {
        panic!("the original must stay, got {r:?}")
    };
    assert_eq!(code, Some(ServerCode::ServerUnreachable));
    assert_eq!(active(&mut alice, from), vec![id]);
    assert_eq!(alice.password(to, copy).unwrap(), "mot-de-passe");

    *gate.lock().unwrap() = Some(Box::new(|_| true));
    alice.sync();
    bob.sync();
    assert_eq!(active(&mut bob, from), vec![id]);
    assert_eq!(active(&mut bob, to), vec![copy]);

    // The last synchronisation is cut: the move is done, the trash leaves with the next one.
    *gate.lock().unwrap() = Some(Box::new(|rank| rank <= 2));
    let r = transfer(&mut alice, from, &[id], to).unwrap();
    moved(&r[0]);
    bob.sync();
    assert_eq!(active(&mut bob, from), vec![id]);
    *gate.lock().unwrap() = Some(Box::new(|_| true));
    alice.sync();
    bob.sync();
    assert!(active(&mut bob, from).is_empty());
}

/// Bob changes the password while Alice moves the secret: her copy does not have it, so the
/// original stays.
#[test]
fn a_change_received_during_the_move_keeps_the_original() {
    let tmp = tempdir();
    let (_server, mut alice, bob, (from, to), gate) = behind_a_relay(tmp.path());
    let bob = Arc::new(Mutex::new(bob));
    let changed = alice.create(from, "Site", "ancien").unwrap();
    let quiet = alice.create(from, "Forge", "autre").unwrap();
    alice.sync();
    let b = Arc::clone(&bob);
    *gate.lock().unwrap() = Some(Box::new(move |rank| {
        if rank == 2 {
            let mut bob = b.lock().unwrap();
            bob.sync();
            bob.update(from, changed, "nouveau").unwrap();
            bob.sync();
        }
        true
    }));
    let r = transfer(&mut alice, from, &[changed, quiet], to).unwrap();
    let Outcome::Kept { id: copy, code } = r[0].1 else {
        panic!("the original must stay, got {r:?}")
    };
    assert_eq!(code, None);
    moved(&r[1]);
    assert_eq!(active(&mut alice, from), vec![changed]);
    assert_eq!(alice.password(from, changed).unwrap(), "nouveau");
    assert_eq!(alice.password(to, copy).unwrap(), "ancien");
}

/// A connection of a locker where the member only reads keeps its link, and is counted.
#[test]
fn a_link_that_cannot_be_written_is_counted() {
    let tmp = tempdir();
    let (_server, mut m, team) = joined(tmp.path(), &["alice", "bob"]);
    let [alice, bob] = &mut m[..] else {
        unreachable!()
    };
    let named = |title: &str, jump| ConnectionFields {
        title: Some(z(title)),
        host: Some(z("hote.exemple.test")),
        jump,
        ..ConnectionFields::default()
    };
    let ssh = SecretType::SshConnection;
    let source = shared_locker(alice, "Départ");
    let bastion = connection(alice, Some(source), ssh, named("Bastion", None)).unwrap();
    let web = connection(alice, Some(team), ssh, named("Web", Some(bastion))).unwrap();
    grant(alice, source, bob.id, Role::Editor, None).unwrap();
    grant(alice, team, bob.id, Role::Reader, None).unwrap();
    alice.sync();
    bob.sync();
    let own = personal_locker(bob);
    let near = connection(bob, None, ssh, named("Proche", Some(bastion))).unwrap();
    let (r, left) = transfer_to(bob, source, &[bastion.secret], own, None).unwrap();
    assert_eq!(left, 1);
    let place = SecretLink {
        locker: own,
        secret: moved(&r[0]),
    };
    assert_eq!(connection_card(bob, near).jumps[0].link, place);
    assert_eq!(connection_card(bob, web).jumps[0].link, bastion);
}
