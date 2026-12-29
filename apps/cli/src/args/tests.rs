#![allow(clippy::unwrap_used, clippy::panic)]
use super::*;
use hirzla_core::generator::{rules, Profile};
use hirzla_core::proto::classes;

fn p(a: &[&str]) -> Result<Args, String> {
    parse(a.iter().map(OsString::from))
}

/// `parse` with a chosen environment, whatever the environment of the test process.
fn pe(a: &[&str], env: &[(&str, &str)]) -> Result<Args, String> {
    parse_with(a.iter().map(OsString::from), &|name| {
        env.iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| OsString::from(v))
    })
}

/// `--coffre` and `HIRZLA_COFFRE` (ADR 0085): the vault a command is for.
#[test]
fn parses_the_vault_alias() {
    let a = pe(&["ls"], &[]).unwrap();
    assert_eq!((a.vault_alias, a.socket, a.vault), (None, None, None));
    assert_eq!(
        pe(&["--coffre", "Client X", "ls"], &[])
            .unwrap()
            .vault_alias,
        Some("Client X".to_owned())
    );
    assert_eq!(
        pe(&["ls"], &[("HIRZLA_COFFRE", "société")])
            .unwrap()
            .vault_alias,
        Some("société".to_owned())
    );
    // The option wins over the variable; an empty variable chooses nothing.
    assert_eq!(
        pe(&["--coffre", "perso", "ls"], &[("HIRZLA_COFFRE", "client")])
            .unwrap()
            .vault_alias,
        Some("perso".to_owned())
    );
    assert_eq!(
        pe(&["ls"], &[("HIRZLA_COFFRE", "")]).unwrap().vault_alias,
        None
    );
    assert!(pe(&["--coffre"], &[]).is_err());

    // `--socket` and `--vault` name a core outside the registry: `--coffre` with them
    // is refused, whether they come from the command line or from the environment.
    for (args, env) in [
        (&["--coffre", "x", "--socket", "/s", "ls"][..], &[][..]),
        (&["--vault", "/v", "--coffre", "x", "ls"][..], &[][..]),
        (&["--coffre", "x", "ls"][..], &[("HIRZLA_SOCKET", "/s")][..]),
        (&["--coffre", "x", "ls"][..], &[("HIRZLA_VAULT", "/v")][..]),
    ] {
        let err = pe(args, env).unwrap_err();
        assert!(err.contains("--coffre"), "{err}");
    }
    // The alias of the environment only gives way to them.
    let a = pe(&["--socket", "/s", "ls"], &[("HIRZLA_COFFRE", "client")]).unwrap();
    assert_eq!(
        (a.vault_alias, a.socket),
        (None, Some(OsString::from("/s")))
    );
    let a = pe(
        &["ls"],
        &[("HIRZLA_COFFRE", "client"), ("HIRZLA_VAULT", "/v")],
    )
    .unwrap();
    assert_eq!((a.vault_alias, a.vault), (None, Some(PathBuf::from("/v"))));
}

/// `hirzla coffres` (`docs/api-locale.md` § 25.6).
#[test]
fn parses_the_vault_registry_commands() {
    let v = |a: &[&str]| match pe(a, &[]).unwrap().command {
        Command::Vaults(c) => c,
        other => panic!("{other:?}"),
    };
    assert_eq!(v(&["coffres"]), VaultsCommand::List);
    assert_eq!(v(&["coffres", "liste"]), VaultsCommand::List);
    assert_eq!(
        v(&["coffres", "ajouter", "Client X", "/d/client.hirzla"]),
        VaultsCommand::Add {
            alias: "Client X".to_owned(),
            file: PathBuf::from("/d/client.hirzla"),
            default: false,
        }
    );
    assert_eq!(
        v(&["coffres", "ajouter", "perso", "p.hirzla", "--defaut"]),
        VaultsCommand::Add {
            alias: "perso".to_owned(),
            file: PathBuf::from("p.hirzla"),
            default: true,
        }
    );
    assert_eq!(
        v(&["coffres", "renommer", "perso", "maison"]),
        VaultsCommand::Rename {
            alias: "perso".to_owned(),
            new_alias: "maison".to_owned(),
        }
    );
    assert_eq!(
        v(&["coffres", "defaut", "perso"]),
        VaultsCommand::Default {
            alias: "perso".to_owned(),
        }
    );
    assert_eq!(
        v(&["coffres", "retirer", "perso"]),
        VaultsCommand::Remove {
            alias: "perso".to_owned(),
        }
    );
    assert_eq!(
        v(&["coffres", "supprimer", "perso"]),
        VaultsCommand::Erase {
            alias: "perso".to_owned(),
        }
    );
    // Creation through a provisional core (§ 25.9).
    assert_eq!(
        v(&["coffres", "creer", "Client X"]),
        VaultsCommand::Create {
            alias: "Client X".to_owned(),
            file: None,
            default: false,
            kdf: None,
        }
    );
    assert_eq!(
        v(&[
            "coffres",
            "creer",
            "perso",
            "p.hirzla",
            "--defaut",
            "--kdf-memory",
            "65536",
            "--kdf-passes",
            "3"
        ]),
        VaultsCommand::Create {
            alias: "perso".to_owned(),
            file: Some(PathBuf::from("p.hirzla")),
            default: true,
            kdf: Some((65536, 3, 1)),
        }
    );
    assert_eq!(
        v(&["coffres", "rejoindre", "société", "hirzla-invitation:x"]),
        VaultsCommand::Join {
            alias: "société".to_owned(),
            link: "hirzla-invitation:x".to_owned(),
            file: None,
            default: false,
        }
    );
    assert_eq!(
        v(&[
            "coffres",
            "enroler",
            "société",
            "@lien.txt",
            "s.hirzla",
            "--defaut"
        ]),
        VaultsCommand::Enrol {
            alias: "société".to_owned(),
            link: "@lien.txt".to_owned(),
            file: Some(PathBuf::from("s.hirzla")),
            default: true,
        }
    );
    for bad in [
        &["coffres", "creer"][..],
        &["coffres", "creer", "a", "f", "g"],
        &["coffres", "creer", "a", "--kdf-memory", "65536"],
        &["coffres", "rejoindre", "a"],
        &["coffres", "rejoindre", "a", "l", "f", "g"],
        &[
            "coffres",
            "rejoindre",
            "a",
            "l",
            "--kdf-memory",
            "65536",
            "--kdf-passes",
            "3",
        ],
        &["coffres", "enroler", "a"],
        &["coffres", "enroler", "a", "l", "--kdf-passes", "3"],
        &[
            "coffres",
            "ajouter",
            "a",
            "f",
            "--kdf-memory",
            "65536",
            "--kdf-passes",
            "3",
        ],
        &["coffres", "renommer", "a", "b", "c"],
    ] {
        assert!(pe(bad, &[]).is_err(), "{bad:?}");
    }
    for bad in [
        &["coffres", "ajouter"][..],
        &["coffres", "ajouter", "perso"],
        &["coffres", "ajouter", "perso", "a", "b"],
        &["coffres", "renommer", "perso"],
        &["coffres", "defaut"],
        &["coffres", "defaut", "a", "b"],
        &["coffres", "retirer"],
        &["coffres", "retirer", "a", "b"],
        &["coffres", "liste", "a"],
        &["coffres", "effacer", "perso"],
        &["coffres", "--defaut"],
        &["coffres", "retirer", "perso", "--defaut"],
        &["coffres", "retirer", "perso", "--purger"],
        &["coffres", "supprimer"],
        &["coffres", "supprimer", "a", "b"],
        &["coffres", "supprimer", "perso", "--oui"],
    ] {
        assert!(pe(bad, &[]).is_err(), "{bad:?}");
    }
    // The registry commands take no vault: the alias is an argument, not `--coffre`.
    let a = pe(&["--coffre", "perso", "coffres"], &[]).unwrap();
    assert_eq!(a.command, Command::Vaults(VaultsCommand::List));
}
#[test]
fn parses_organisation() {
    let o = |a: &[&str]| match p(a).unwrap().command {
        Command::Org(c) => c,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(o(&["organisation", "politique"]), OrgCommand::Policy);
    assert_eq!(
        o(&["organisation", "creer-politique"]),
        OrgCommand::CreatePolicyLocker
    );
    assert_eq!(
        o(&["organisation", "confirmer", "ABCDE"]),
        OrgCommand::Confirm {
            fingerprint: "ABCDE".into()
        }
    );
    assert_eq!(o(&["organisation", "comptes"]), OrgCommand::Accounts);
    assert_eq!(
        o(&["organisation", "proposer", "regles.txt"]),
        OrgCommand::Propose {
            file: PathBuf::from("regles.txt")
        }
    );
    assert_eq!(
        o(&[
            "organisation",
            "type",
            "ab",
            "prestataire",
            "--echeance",
            "2027-06-30"
        ]),
        OrgCommand::Kind {
            member: "ab".into(),
            kind: "prestataire".into(),
            deadline: Some("2027-06-30".into()),
        }
    );
    for bad in [
        &["organisation"][..],
        &["organisation", "inconnue"],
        &["organisation", "politique", "x"],
        &["organisation", "confirmer"],
        &["organisation", "type", "ab"],
        &["organisation", "comptes", "--echeance", "2027-01-01"],
        &["organisation", "type", "ab", "machine", "--oui"],
        &["organisation", "proposer"],
        &["organisation", "proposer", "a", "b"],
    ] {
        assert!(p(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn parses_totp() {
    let t = |a: &[&str]| match p(a).unwrap().command {
        Command::Totp(t) => t,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        t(&["totp", "Forge"]),
        TotpCommand {
            name: Some("Forge".into()),
            id: None,
            action: TotpAction::Code {
                stdout: false,
                next: false
            },
        }
    );
    assert_eq!(
        t(&["totp", "--id", "a1b2", "--stdout", "--suivant"]).action,
        TotpAction::Code {
            stdout: true,
            next: true
        }
    );
    assert_eq!(t(&["totp", "Forge", "--definir"]).action, TotpAction::Set);
    assert_eq!(
        t(&["totp", "--id", "a1b2", "--retirer"]).action,
        TotpAction::Clear
    );
    assert_eq!(
        t(&[
            "totp",
            "Forge",
            "--creer",
            "--identifiant",
            "alice",
            "--tag",
            "2fa"
        ])
        .action,
        TotpAction::Create {
            username: Some("alice".into()),
            locker: None,
            tags: vec!["2fa".into()],
        }
    );
    for bad in [
        &["totp"][..],
        &["totp", "Forge", "--id", "a1b2"],
        &["totp", "Forge", "--definir", "--retirer"],
        &["totp", "Forge", "--definir", "--stdout"],
        &["totp", "Forge", "--identifiant", "alice"],
        &["totp", "--id", "a1b2", "--creer"],
        &["totp", "Forge", "Autre"],
        &["totp", "Forge", "--champ", "titre"],
    ] {
        assert!(p(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn version_needs_no_command() {
    assert_eq!(p(&["--version"]).unwrap().command, Command::Version);
    assert_eq!(p(&["-V"]).unwrap().command, Command::Version);
}

#[test]
fn parses_commands() {
    assert_eq!(p(&["unlock"]).unwrap().command, Command::Unlock);
    assert_eq!(
        p(&["unlock", "--materiel"]).unwrap().command,
        Command::UnlockHardware { rank: None }
    );
    assert_eq!(
        p(&["unlock", "--materiel", "2"]).unwrap().command,
        Command::UnlockHardware { rank: Some(2) }
    );
    assert!(p(&["unlock", "2"]).is_err());
    assert!(p(&["unlock", "--materiel", "x"]).is_err());
    assert_eq!(
        p(&["methods"]).unwrap().command,
        Command::Methods(MethodsCommand::List)
    );
    assert_eq!(
        p(&["methods", "add", "fido2"]).unwrap().command,
        Command::Methods(MethodsCommand::Add {
            kind: 4,
            accept_classical_risk: false
        })
    );
    assert_eq!(
        p(&["methods", "add", "hello"]).unwrap().command,
        Command::Methods(MethodsCommand::Add {
            kind: 5,
            accept_classical_risk: false
        })
    );
    assert_eq!(
        p(&["methods", "add", "touchid", "--accepter-risque-classique"])
            .unwrap()
            .command,
        Command::Methods(MethodsCommand::Add {
            kind: 3,
            accept_classical_risk: true
        })
    );
    assert!(p(&["methods", "--accepter-risque-classique"]).is_err());
    assert!(p(&["methods", "remove", "2", "--accepter-risque-classique"]).is_err());
    assert_eq!(
        p(&["methods", "remove", "3"]).unwrap().command,
        Command::Methods(MethodsCommand::Remove { rank: 3 })
    );
    assert!(p(&["methods", "add", "tpm"]).is_err());
    assert!(p(&["methods", "remove"]).is_err());
    assert_eq!(
        p(&["methods", "bind"]).unwrap().command,
        Command::Methods(MethodsCommand::Bind {
            without_recovery: false
        })
    );
    assert_eq!(
        p(&["methods", "bind", "--sans-kit"]).unwrap().command,
        Command::Methods(MethodsCommand::Bind {
            without_recovery: true
        })
    );
    assert_eq!(
        p(&["methods", "unbind"]).unwrap().command,
        Command::Methods(MethodsCommand::Unbind)
    );
    assert!(p(&["methods", "unbind", "--sans-kit"]).is_err());
    assert!(p(&["methods", "--sans-kit"]).is_err());
    assert!(p(&["methods", "add", "fido2", "--materiel"]).is_err());
    let a = p(&["--socket", "/s", "get", "GitHub", "--champ", "identifiant"]).unwrap();
    assert_eq!(a.socket, Some(OsString::from("/s")));
    assert_eq!(
        a.command,
        Command::Get {
            name: Some("GitHub".into()),
            id: None,
            field: Some("identifiant".into()),
            stdout: false
        }
    );
    assert_eq!(
        p(&["set", "x", "--generer", "--url", "a", "--url", "b"])
            .unwrap()
            .command,
        Command::Set {
            name: "x".into(),
            username: None,
            urls: vec!["a".into(), "b".into()],
            tags: vec![],
            remove_urls: vec![],
            remove_tags: vec![],
            logins: vec![],
            remove_logins: vec![],
            remove_apps: vec![],
            note: false,
            generate: Some(24),
            locker: None,
        }
    );
    assert_eq!(
        p(&[
            "set",
            "x",
            "--retirer-url",
            "a",
            "--tag",
            "t",
            "--retirer-tag",
            "u",
            "--autre-identifiant",
            "l",
            "--retirer-identifiant",
            "m",
            "--retirer-application",
            "com.exemple.app"
        ])
        .unwrap()
        .command,
        Command::Set {
            name: "x".into(),
            username: None,
            urls: vec![],
            tags: vec!["t".into()],
            remove_urls: vec!["a".into()],
            remove_tags: vec!["u".into()],
            logins: vec!["l".into()],
            remove_logins: vec!["m".into()],
            remove_apps: vec!["com.exemple.app".into()],
            note: false,
            generate: None,
            locker: None,
        }
    );
    assert_eq!(
        p(&["serveur", "rejoindre", "hirzla://h", "--ac", "ca.pem"])
            .unwrap()
            .command,
        Command::Server(ServerCommand::Join {
            url: "hirzla://h".into(),
            ca: PathBuf::from("ca.pem"),
            fingerprint: None,
        })
    );
    assert_eq!(
        p(&[
            "casier",
            "ajouter",
            "Ops",
            "00ff",
            "lecteur",
            "--empreinte",
            "E"
        ])
        .unwrap()
        .command,
        Command::Locker(LockerCommand::Add {
            locker: "Ops".into(),
            member: "00ff".into(),
            role: "lecteur".into(),
            fingerprint: Some("E".into()),
        })
    );
    assert_eq!(
        p(&["casier", "exporter", "Perso", "/tmp/x.hirzla-export"])
            .unwrap()
            .command,
        Command::Locker(LockerCommand::Export {
            locker: "Perso".into(),
            file: PathBuf::from("/tmp/x.hirzla-export"),
            choose_password: false,
        })
    );
    assert_eq!(
        p(&["casier", "exporter", "Perso", "x", "--mot-de-passe"])
            .unwrap()
            .command,
        Command::Locker(LockerCommand::Export {
            locker: "Perso".into(),
            file: PathBuf::from("x"),
            choose_password: true,
        })
    );
    assert_eq!(
        p(&["casier", "importer", "x", "--nom", "Reçu"])
            .unwrap()
            .command,
        Command::Locker(LockerCommand::Import {
            file: PathBuf::from("x"),
            name: Some("Reçu".into()),
        })
    );
    assert!(p(&["casier", "exporter", "Perso"]).is_err());
    assert!(p(&["casier", "importer"]).is_err());
    assert!(p(&["casier", "importer", "x", "--mot-de-passe"]).is_err());
    assert!(p(&["casier", "exporter", "P", "x", "--nom", "N"]).is_err());
    assert!(p(&["casier", "creer", "P", "--nom", "N"]).is_err());
    assert!(matches!(
        p(&["set", "x", "--casier", "Ops"]).unwrap().command,
        Command::Set {
            locker: Some(_),
            ..
        }
    ));
    assert!(matches!(
        p(&["set", "x", "--generer", "32"]).unwrap().command,
        Command::Set {
            generate: Some(32),
            ..
        }
    ));
    assert_eq!(
        p(&["gen", "16", "--sans-symboles"]).unwrap().command,
        Command::Gen {
            spec: Spec::characters(16, 7),
            stdout: false
        }
    );
    assert_eq!(
        p(&["init", "--kdf-memory", "65536", "--kdf-passes", "3"])
            .unwrap()
            .command,
        Command::Init {
            kdf: Some((65536, 3, 1))
        }
    );
}

#[test]
fn parses_profile_commands() {
    assert_eq!(
        p(&[
            "profil",
            "ajouter",
            "Personnel",
            "--ville",
            "Lyon",
            "--prenom",
            "Marie",
            "--adresse",
            "12 rue des Lilas",
            "--adresse",
            "Bâtiment B",
            "--casier",
            "Maison",
            "--tag",
            "perso",
        ])
        .unwrap()
        .command,
        Command::Profile(ProfileCommand::Create {
            name: "Personnel".into(),
            details: vec![
                ("prenom", "Marie".into()),
                ("adresse", "12 rue des Lilas\nBâtiment B".into()),
                ("ville", "Lyon".into()),
            ],
            locker: Some("Maison".into()),
            tags: vec!["perso".into()],
        })
    );
    assert_eq!(
        p(&["profil", "voir", "--id", "00ff"]).unwrap().command,
        Command::Profile(ProfileCommand::Show {
            name: None,
            id: Some("00ff".into()),
        })
    );
    assert_eq!(
        p(&["profil", "modifier", "Personnel", "--effacer", "mail"])
            .unwrap()
            .command,
        Command::Profile(ProfileCommand::Update {
            name: Some("Personnel".into()),
            id: None,
            details: vec![],
            title: None,
            clear: vec!["mail".into()],
        })
    );
    for bad in [
        &["profil"][..],
        &["profil", "ajouter"],
        &["profil", "ajouter", "P", "--id", "00ff"],
        &[
            "profil", "ajouter", "P", "--mail", "a@b.fr", "--mail", "c@d.fr",
        ],
        &["profil", "voir"],
        &["profil", "voir", "P", "--id", "00ff"],
        &["profil", "voir", "P", "--mail", "a@b.fr"],
        &["profil", "modifier", "P"],
        &["profil", "modifier", "P", "--casier", "C"],
        &["profil", "supprimer", "P"],
    ] {
        assert!(p(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn parses_connection_commands() {
    assert_eq!(
        p(&[
            "connexion",
            "ssh",
            "Serveur web",
            "--hote",
            "web-01.exemple.test",
            "--port",
            "2222",
            "--identifiant",
            "admin",
            "--cle",
            "Clé de déploiement",
            "--rebond",
            "Bastion Hornn",
            "--mot-de-passe",
            "--tag",
            "prod",
        ])
        .unwrap()
        .command,
        Command::Connection(ConnectionCommand::Create {
            rdp: false,
            name: "Serveur web".into(),
            options: ConnectionOptions {
                host: Some("web-01.exemple.test".into()),
                port: Some(2222),
                username: Some("admin".into()),
                key: Some("Clé de déploiement".into()),
                jump: Some("Bastion Hornn".into()),
                password: true,
                ..ConnectionOptions::default()
            },
            locker: None,
            tags: vec!["prod".into()],
        })
    );
    assert_eq!(
        p(&[
            "connexion",
            "rdp",
            "Poste",
            "--hote",
            "10.0.0.12",
            "--domaine",
            "EXEMPLE",
            "--casier",
            "Ops",
        ])
        .unwrap()
        .command,
        Command::Connection(ConnectionCommand::Create {
            rdp: true,
            name: "Poste".into(),
            options: ConnectionOptions {
                host: Some("10.0.0.12".into()),
                domain: Some("EXEMPLE".into()),
                ..ConnectionOptions::default()
            },
            locker: Some("Ops".into()),
            tags: vec![],
        })
    );
    assert_eq!(
        p(&["connexion", "voir", "--id", "00ff"]).unwrap().command,
        Command::Connection(ConnectionCommand::Show {
            name: None,
            id: Some("00ff".into()),
        })
    );
    assert_eq!(
        p(&[
            "connexion",
            "modifier",
            "Poste",
            "--titre",
            "Poste 2",
            "--effacer",
            "port",
            "--effacer",
            "rebond",
        ])
        .unwrap()
        .command,
        Command::Connection(ConnectionCommand::Update {
            name: Some("Poste".into()),
            id: None,
            options: ConnectionOptions::default(),
            title: Some("Poste 2".into()),
            clear: vec!["port".into(), "rebond".into()],
        })
    );
    assert_eq!(
        p(&["cle-ssh", "ajouter", "Clé", "id_ed25519", "--phrase"])
            .unwrap()
            .command,
        Command::SshKeyAdd(SshKeyAdd {
            name: "Clé".into(),
            file: PathBuf::from("id_ed25519"),
            public: None,
            username: None,
            passphrase: true,
            locker: None,
            tags: vec![],
        })
    );
}

#[test]
fn refuses_bad_connection_usage() {
    // A host is required; a port is 1 to 65535; no secret is an argument.
    assert!(p(&["connexion", "ssh", "x"]).is_err());
    assert!(p(&["connexion", "ssh", "--hote", "h"]).is_err());
    assert!(p(&["connexion", "ssh", "x", "--hote", "h", "--port", "0"]).is_err());
    assert!(p(&["connexion", "ssh", "x", "--hote", "h", "--port", "65536"]).is_err());
    assert!(p(&[
        "connexion",
        "ssh",
        "x",
        "--hote",
        "h",
        "--mot-de-passe",
        "secret"
    ])
    .is_err());
    // Options of the other protocol.
    assert!(p(&["connexion", "ssh", "x", "--hote", "h", "--domaine", "d"]).is_err());
    assert!(p(&["connexion", "rdp", "x", "--hote", "h", "--cle", "k"]).is_err());
    // Creation options that an update does not take, and the reverse.
    assert!(p(&["connexion", "modifier", "x", "--casier", "c", "--port", "1"]).is_err());
    assert!(p(&["connexion", "modifier", "x", "--tag", "t"]).is_err());
    assert!(p(&["connexion", "ssh", "x", "--hote", "h", "--titre", "t"]).is_err());
    assert!(p(&["connexion", "modifier", "x"]).is_err());
    assert!(p(&["connexion", "modifier", "x", "--id", "00ff", "--port", "1"]).is_err());
    assert!(p(&["connexion", "voir"]).is_err());
    assert!(p(&["connexion", "voir", "x", "--port", "1"]).is_err());
    assert!(p(&["connexion", "ouvrir", "x"]).is_err());
    assert!(p(&["cle-ssh", "ajouter", "x"]).is_err());
    assert!(p(&["cle-ssh", "generer", "x", "f"]).is_err());
    assert!(p(&["cle-ssh", "ajouter", "x", "f", "--mot-de-passe"]).is_err());
}

#[test]
fn parses_generator_settings() {
    let spec = |a: &[&str]| match p(a).unwrap().command {
        Command::Gen { spec, .. } => spec,
        _ => Spec::characters(0, 0),
    };
    assert_eq!(spec(&["gen"]), Spec::characters(24, classes::ALL));
    assert_eq!(
        spec(&[
            "gen",
            "32",
            "--sans-symboles",
            "--min",
            "2,2,4,0",
            "--exclure",
            "-x",
            "--sans-ambigus",
            "--sans-repetition",
            "--lettre-en-tete",
        ]),
        Spec::Characters {
            length: 32,
            classes: 7,
            minimums: [2, 2, 4, 0],
            symbols: None,
            excluded: "-x".into(),
            rules: rules::NO_AMBIGUOUS | rules::NO_REPEAT | rules::START_LETTER,
        }
    );
    assert_eq!(
        spec(&["gen", "--symboles", "-_", "--memes-touches"]),
        Spec::Characters {
            length: 24,
            classes: classes::ALL,
            minimums: [1; 4],
            symbols: Some("-_".into()),
            excluded: String::new(),
            rules: rules::SAME_KEYS,
        }
    );
    assert_eq!(
        spec(&["gen", "--mode", "phrase"]),
        Spec::Passphrase {
            words: 6,
            separator: '-',
            capitalize: false,
            digits: 0
        }
    );
    assert_eq!(
        spec(&[
            "gen",
            "8",
            "--mode",
            "phrase",
            "--separateur",
            " ",
            "--majuscule",
            "--chiffres",
            "2"
        ]),
        Spec::Passphrase {
            words: 8,
            separator: ' ',
            capitalize: true,
            digits: 2
        }
    );
    assert_eq!(
        spec(&["gen", "--mode", "prononcable", "--sans-ambigus"]),
        Spec::Pronounceable {
            syllables: 9,
            capitalize: false,
            digits: 0,
            rules: rules::NO_AMBIGUOUS
        }
    );
    assert_eq!(
        spec(&["gen", "8", "--mode", "pin", "--sans-suite"]),
        Spec::Pin {
            length: 8,
            rules: rules::NO_SEQUENCE
        }
    );
    assert_eq!(
        spec(&["gen", "--modele", "Aa-9999", "--sans-repetition"]),
        Spec::Template {
            template: "Aa-9999".into(),
            symbols: None,
            excluded: String::new(),
            rules: rules::NO_REPEAT
        }
    );
    assert_eq!(
        spec(&["gen", "--profil", "longue-duree"]),
        Profile::LongTerm.spec()
    );
    for refused in [
        &["gen", "--mode", "inconnu"][..],
        &["gen", "--profil", "inconnu"],
        &["gen", "12", "--profil", "wifi"],
        &["gen", "--profil", "wifi", "--sans-ambigus"],
        &["gen", "--profil", "wifi", "--mode", "pin"],
        &["gen", "--mode", "pin", "--sans-ambigus"],
        &["gen", "--mode", "phrase", "--sans-symboles"],
        &["gen", "--mode", "phrase", "--separateur", "--"],
        &["gen", "--mode", "modele"],
        &["gen", "4", "--modele", "aaaa"],
        &["gen", "--sans-suite"],
        &["gen", "--min", "1,1,1"],
        &["gen", "--min", "1,1,1,x"],
        &["gen", "--chiffres", "deux", "--mode", "phrase"],
        &["gen", "--mode", "pin", "--mode", "phrase"],
        &["gen", "--inconnu"],
    ] {
        assert!(p(refused).is_err(), "{refused:?}");
    }
}

#[test]
fn parses_update_commands() {
    assert_eq!(
        p(&["mise-a-jour", "verifier", "p.hirzla-maj"])
            .unwrap()
            .command,
        Command::Update(UpdateCommand::Verify {
            file: "p.hirzla-maj".into(),
            key: None
        })
    );
    assert_eq!(
        p(&[
            "mise-a-jour",
            "appliquer",
            "p",
            "--repertoire",
            "/opt/hirzla",
            "--cle-editeur",
            "k.pub"
        ])
        .unwrap()
        .command,
        Command::Update(UpdateCommand::Apply {
            file: "p".into(),
            dir: Some("/opt/hirzla".into()),
            key: Some("k.pub".into())
        })
    );
    for bad in [
        &["mise-a-jour"][..],
        &["mise-a-jour", "verifier"],
        &["mise-a-jour", "installer", "p"],
        &["mise-a-jour", "verifier", "p", "q"],
        &["mise-a-jour", "verifier", "p", "--repertoire", "d"],
        &["mise-a-jour", "appliquer", "p", "--force"],
    ] {
        assert!(p(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn parses_device_revocation() {
    let d = "ab".repeat(16);
    assert_eq!(
        p(&["appareil", "revoquer", &d]).unwrap().command,
        Command::DeviceRevoke(DeviceRevokeCommand {
            device: d.clone(),
            yes: false
        })
    );
    assert_eq!(
        p(&["appareil", "revoquer", &d, "--oui"]).unwrap().command,
        Command::DeviceRevoke(DeviceRevokeCommand {
            device: d.clone(),
            yes: true
        })
    );
    assert!(p(&["appareil", "revoquer"]).is_err());
    assert!(p(&["appareil", "retirer", &d]).is_err());
    assert_eq!(
        p(&["appareil", "liste"]).unwrap().command,
        Command::DeviceList
    );
    assert!(p(&["appareil", "liste", &d]).is_err());
    assert!(p(&["appareil", "revoquer", &d, "x"]).is_err());
    assert!(p(&["appareil", "revoquer", &d, "--empreinte", "E"]).is_err());
    assert!(p(&["casier", "membres", "x", "--oui"]).is_err());
}

#[test]
fn refuses_bad_usage() {
    assert!(p(&[]).is_err());
    assert!(p(&["frobnicate"]).is_err());
    assert!(p(&["get"]).is_err());
    assert!(p(&["get", "a", "--id", "b"]).is_err());
    assert!(p(&["get", "a", "b"]).is_err());
    assert!(p(&["ls", "--purger"]).is_err());
    assert!(p(&["set"]).is_err());
    assert!(p(&["init", "--kdf-memory", "1"]).is_err());
    assert!(p(&["gen", "abc"]).is_err());
    assert!(p(&["get", "a", "--champ"]).is_err());
    assert!(p(&["--nope", "ls"]).is_err());
    assert_eq!(
        p(&["serveur", "rejoindre", "hirzla-invitation:abc"])
            .unwrap()
            .command,
        Command::Server(ServerCommand::JoinLink {
            link: "hirzla-invitation:abc".into()
        })
    );
    assert_eq!(
        p(&["serveur", "rejoindre", "@lien.txt"]).unwrap().command,
        Command::Server(ServerCommand::JoinLink {
            link: "@lien.txt".into()
        })
    );
    assert!(p(&["serveur", "rejoindre", "@lien.txt", "--empreinte", "X"]).is_err());
    assert_eq!(
        p(&["accord", "preparer", "Ops", "retrait", "ab"])
            .unwrap()
            .command,
        Command::Quorum(QuorumCommand::Prepare {
            locker: "Ops".into(),
            what: QuorumWhat::Removal {
                member: "ab".into()
            }
        })
    );
    assert_eq!(
        p(&["accord", "preparer", "Ops", "role", "ab", "editeur"])
            .unwrap()
            .command,
        Command::Quorum(QuorumCommand::Prepare {
            locker: "Ops".into(),
            what: QuorumWhat::RoleChange {
                member: "ab".into(),
                role: "editeur".into()
            }
        })
    );
    assert_eq!(
        p(&["accord", "preparer", "Ops", "quorum", "3"])
            .unwrap()
            .command,
        Command::Quorum(QuorumCommand::Prepare {
            locker: "Ops".into(),
            what: QuorumWhat::Policy { quorum: 3 }
        })
    );
    assert!(p(&["accord", "preparer", "Ops", "quorum", "trois"]).is_err());
    assert!(p(&["accord", "preparer", "Ops", "exporter"]).is_err());
    assert!(p(&["accord", "preparer", "Ops", "retrait", "ab", "cd"]).is_err());
    assert_eq!(
        p(&["accord", "liste"]).unwrap().command,
        Command::Quorum(QuorumCommand::List { locker: None })
    );
    assert_eq!(
        p(&["accord", "signer", "@d.txt"]).unwrap().command,
        Command::Quorum(QuorumCommand::Approve {
            offer: "@d.txt".into()
        })
    );
    assert!(p(&["accord", "appliquer"]).is_err());
    assert_eq!(
        p(&["accord", "envoyer", "ab12"]).unwrap().command,
        Command::Quorum(QuorumCommand::Send {
            request: "ab12".into()
        })
    );
    assert_eq!(
        p(&["accord", "recues"]).unwrap().command,
        Command::Quorum(QuorumCommand::Inbox)
    );
    assert_eq!(
        p(&["accord", "repondre", "ab12", "refuser"])
            .unwrap()
            .command,
        Command::Quorum(QuorumCommand::Respond {
            request: "ab12".into(),
            accept: false
        })
    );
    assert!(p(&["accord", "repondre", "ab12"]).is_err());
    assert!(p(&["accord", "repondre", "ab12", "peut-etre"]).is_err());
    assert!(p(&["accord", "recues", "x"]).is_err());
    assert!(p(&["accord", "voter", "x"]).is_err());
    assert_eq!(
        p(&["quarantaine", "Ops"]).unwrap().command,
        Command::Quarantine(QuarantineCommand {
            locker: "Ops".into(),
            decide: None
        })
    );
    assert_eq!(
        p(&["quarantaine", "Ops", "rejeter", "0011aabb", "ccdd0011"])
            .unwrap()
            .command,
        Command::Quarantine(QuarantineCommand {
            locker: "Ops".into(),
            decide: Some((false, vec!["0011aabb".into(), "ccdd0011".into()]))
        })
    );
    assert!(p(&["quarantaine"]).is_err());
    assert!(p(&["quarantaine", "Ops", "accepter"]).is_err());
    assert!(p(&["quarantaine", "Ops", "ignorer", "x"]).is_err());
    assert_eq!(
        p(&["serveur", "nom", "Marie Durand"]).unwrap().command,
        Command::Server(ServerCommand::Name {
            name: "Marie Durand".into()
        })
    );
    assert_eq!(
        p(&["serveur", "nom", ""]).unwrap().command,
        Command::Server(ServerCommand::Name {
            name: String::new()
        })
    );
    assert_eq!(
        p(&["serveur", "chercher", "dur"]).unwrap().command,
        Command::Server(ServerCommand::Search { text: "dur".into() })
    );
    assert_eq!(
        p(&["serveur", "verifier", "00ff", "ABCD"]).unwrap().command,
        Command::Server(ServerCommand::Verify {
            member: "00ff".into(),
            fingerprint: "ABCD".into()
        })
    );
    assert!(p(&["serveur", "nom"]).is_err());
    assert!(p(&["serveur", "nom", "a", "b"]).is_err());
    assert!(p(&["serveur", "chercher"]).is_err());
    assert!(p(&["serveur", "verifier", "00ff"]).is_err());
    assert!(p(&["serveur", "nom", "a", "--empreinte", "E"]).is_err());
    assert!(p(&["serveur"]).is_err());
    assert!(p(&["serveur", "rejoindre", "hirzla://h"]).is_err());
    assert!(p(&["serveur", "etat", "--ac", "x"]).is_err());
    assert!(p(&["casier", "ajouter", "Ops", "00ff"]).is_err());
    assert!(p(&["casier", "retirer", "Ops", "00ff", "--empreinte", "E"]).is_err());
    assert!(p(&["history"]).is_err());
    assert!(p(&["history", "a", "--version", "2"]).is_err());
    assert!(p(&["restore", "a", "--version", "0"]).is_err());
    assert!(p(&["import-kdbx"]).is_err());
    assert!(p(&["recovery"]).is_err());
    assert!(p(&["recovery", "create", "2", "3"]).is_err());
    assert!(p(&["recovery", "unlock"]).is_err());
    assert!(p(&["settings", "--veille"]).is_err());
}

#[test]
fn parses_self_mode_commands() {
    assert_eq!(
        p(&["restore", "--id", "abcd", "--version", "2"])
            .unwrap()
            .command,
        Command::Restore {
            name: None,
            id: Some("abcd".into()),
            version: Some(2)
        }
    );
    assert_eq!(
        p(&[
            "history",
            "Banque",
            "--version",
            "3",
            "--champ",
            "mot-de-passe"
        ])
        .unwrap()
        .command,
        Command::History {
            name: Some("Banque".into()),
            id: None,
            version: Some(3),
            field: Some("mot-de-passe".into()),
            stdout: false
        }
    );
    assert_eq!(
        p(&["import-kdbx", "base.kdbx"]).unwrap().command,
        Command::ImportKdbx {
            file: "base.kdbx".into(),
            key_file: None,
        }
    );
    assert_eq!(
        p(&["import-kdbx", "base.kdbx", "--fichier-cle", "base.keyx"])
            .unwrap()
            .command,
        Command::ImportKdbx {
            file: "base.kdbx".into(),
            key_file: Some("base.keyx".into()),
        }
    );
    assert!(p(&["import-kdbx", "base.kdbx", "--fichier-cle"]).is_err());
    assert_eq!(
        p(&["settings", "--veille", "non", "--verrouillage", "600"])
            .unwrap()
            .command,
        Command::Settings(SettingsChange {
            auto_lock_s: Some(600),
            lock_on_sleep: Some("non".into()),
            ..SettingsChange::default()
        })
    );
    assert_eq!(
        p(&["recovery", "create", "2", "3", "/parts"])
            .unwrap()
            .command,
        Command::Recovery(Recovery::Create {
            threshold: 2,
            count: 3,
            dir: "/parts".into()
        })
    );
    assert_eq!(
        p(&["recovery", "unlock", "a", "b"]).unwrap().command,
        Command::Recovery(Recovery::Unlock {
            files: vec!["a".into(), "b".into()]
        })
    );
    assert_eq!(p(&["passwd"]).unwrap().command, Command::Passwd);
}

#[test]
fn parses_folder_commands() {
    assert_eq!(
        p(&["dossier", "liste", "--casier", "Équipe"])
            .unwrap()
            .command,
        Command::Folder(FolderCommand::List {
            locker: Some("Équipe".into())
        })
    );
    assert_eq!(
        p(&["dossier", "deplacer", "A/B", "/"]).unwrap().command,
        Command::Folder(FolderCommand::Move {
            path: "A/B".into(),
            destination: "/".into(),
            locker: None,
        })
    );
    assert_eq!(
        p(&["dossier", "supprimer", "A", "--oui"]).unwrap().command,
        Command::Folder(FolderCommand::Delete {
            path: "A".into(),
            locker: None,
            yes: true,
        })
    );
    assert_eq!(
        p(&["mv", "--id", "abcd", "Banque"]).unwrap().command,
        Command::Mv {
            name: None,
            id: Some("abcd".into()),
            destination: "Banque".into(),
        }
    );
    assert_eq!(
        p(&["mv", "GitHub", "/"]).unwrap().command,
        Command::Mv {
            name: Some("GitHub".into()),
            id: None,
            destination: "/".into(),
        }
    );
    // Another locker: the folder is optional.
    for (args, name, id, folder, yes) in [
        (
            &["mv", "GitHub", "--casier", "Équipe"][..],
            Some("GitHub"),
            None,
            None,
            false,
        ),
        (
            &["mv", "GitHub", "A/B", "--casier", "Équipe", "--oui"],
            Some("GitHub"),
            None,
            Some("A/B"),
            true,
        ),
        (
            &["mv", "--id", "abcd", "--casier", "Équipe"],
            None,
            Some("abcd"),
            None,
            false,
        ),
        (
            &["mv", "--id", "abcd", "A", "--casier", "Équipe"],
            None,
            Some("abcd"),
            Some("A"),
            false,
        ),
    ] {
        assert_eq!(
            p(args).unwrap().command,
            Command::MvLocker {
                name: name.map(Into::into),
                id: id.map(Into::into),
                locker: "Équipe".into(),
                folder: folder.map(Into::into),
                yes,
            },
            "{args:?}"
        );
    }
    assert_eq!(
        p(&["ls", "git", "--casier", "Équipe"]).unwrap().command,
        Command::Ls {
            query: Some("git".into()),
            trash: false,
            locker: Some("Équipe".into()),
        }
    );
    for bad in [
        &["dossier"][..],
        &["dossier", "creer"],
        &["dossier", "renommer", "A"],
        &["dossier", "creer", "A", "--oui"],
        &["dossier", "liste", "en-trop"],
        &["dossier", "liste", "--id", "abcd"],
        &["mv", "GitHub"],
        &["mv", "GitHub", "A", "--id", "abcd"],
        &["mv", "GitHub", "A", "--oui"],
        &["mv", "--id", "abcd"],
        &["mv", "--casier", "Équipe"],
        &["mv", "A", "B", "--id", "abcd", "--casier", "Équipe"],
    ] {
        assert!(p(bad).is_err(), "{bad:?}");
    }
}

/// An option takes its value even for a command that refuses it: the refusal names the
/// option, and a missing value is reported as such.
#[test]
fn a_refused_option_still_takes_its_value() {
    let e = p(&["get", "x", "--version", "3"]).unwrap_err();
    assert_eq!(
        e,
        tr!(
            "args.unknown_option_for",
            command = "get",
            option = "--version"
        )
    );
    let e = p(&["get", "x", "--version"]).unwrap_err();
    assert_eq!(e, tr!("args.needs_value", option = "--version"));
    let e = p(&["lock", "--id", "x"]).unwrap_err();
    assert_eq!(
        e,
        tr!("args.unknown_option_for", command = "lock", option = "--id")
    );
}
