---
title: Glossary
description: "Glossary of the Hirzla password manager: vault, locker, sealed secret, lease, core, transparency log, with the French terms and code names."
---

# Glossary

This glossary defines the terms used by Hirzla, in the application and in this documentation.
For each term it gives the French term, which is the label you will find in the application
(currently in French), and the name used in the code. It follows the project's reference
glossary, [`docs/glossaire.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/glossaire.md)
(in French).

## Vault and secrets { #coffre-et-secrets }

| Term | French | In code | Definition |
| --- | --- | --- | --- |
| Vault | Coffre | `Vault` | All the lockers of a user or an organisation. On a workstation, a `.hirzla` file. |
| Locker | Casier | `Locker` | Group of secrets that share a key and permissions. |
| Personal locker | Casier personnel | `PersonalLocker` | Locker belonging to a single member; it also holds the list of their devices. It is not synchronised by the server. |
| Folder | Dossier | `Folder` | A way of arranging a locker's secrets, as a tree. A folder carries neither a key nor permissions. |
| Displayed tree | Arbre affiché | `FolderTree` | The folder tree as each workstation computes it from the merged state. |
| Secret | Secret | `Secret` | An entry in the vault: password, note, SSH key, connection, TOTP code, passkey, file. |
| Sealed / unsealed | Scellé / descellé | `sealed` / `unsealed` | State of a secret: encrypted at rest, or decrypted in memory. |
| Locked / unlocked | Verrouillé / ouvert | `locked` / `unlocked` | State of the vault: its key is unavailable, or available. |
| Version | Version | `Version` | Complete state of a secret at a given moment; the history keeps the previous versions. |
| Lease | Bail | `Lease` | Temporary access to a secret. |
| Passphrase | Phrase de passe | `Passphrase` | Words drawn at random from a list, separated; one of the generator's modes. |
| Pattern | Modèle | `Template` | Sequence of characters that sets the kind of character at each position of a generated value (letter, digit, symbol). |
| Generator profile | Profil de génération | `Profile` | Named generator settings, for example « Site capricieux » (*Fussy site*). |
| SSH connection | Connexion SSH | `SshConnection` | Secret that describes SSH access: host, port, account, password or linked key, jump host, host key fingerprint. |
| RDP connection | Connexion RDP | `RdpConnection` | Secret that describes Remote Desktop access: host, port, domain, account, password, jump host. |
| Jump host | Rebond | `Jump` | SSH connection through which another connection passes (bastion). |
| Host key fingerprint | Empreinte de l'hôte | `HostKey` | SHA-256 fingerprint of an SSH host's key or of an RDP server's certificate. |
| Secret link | Lien de secret | `SecretLink` | Reference from one secret to another; it grants no permission and can be broken. |

## Workstation, core and unlocking { #poste-noyau-et-deverrouillage }

| Term | French | In code | Definition |
| --- | --- | --- | --- |
| Core | Noyau | `Core` | The `hirzla-core` process, the only one that holds the keys. The application, the extension and the command line talk to it without seeing its keys. |
| Device | Appareil | `Device` | A computer or phone enrolled by a member. |
| Device key | Clé du poste | `DeviceKey` | Key that opens the local vault. Each unlock method (password, Windows Hello, Touch ID, FIDO2 key, kit) wraps it in its own way. |
| Recovery kit | Kit de recouvrement | `RecoveryKit` | Backup shares of a vault in Self mode; a minimum number of shares reopens the vault and requires a new master password. |
| Trustee | Dépositaire | `Trustee` | Person who holds a recovery share. |
| Vault registry | Registre des coffres | `VaultRegistry` | Local list of a device's vaults, with no key or secret. |
| Vault alias | Alias de coffre | `VaultAlias` | Local name of a vault, chosen by the user, readable without unlocking. |
| Active vault | Coffre actif | `ActiveVault` | In an application, the vault targeted by the commands of the current screen. |
| Vault router | Aiguillage | `VaultRouter` | Part of the client that finds, launches and verifies a vault's core. |
| Core slot | Emplacement de noyau | `CoreSlot` | On Android, one of the sixteen processes declared in advance, each serving at most one vault. |
| Publisher key | Clé d'éditeur | `PublisherKey` | The publisher's hybrid key; it signs the client manifest and the update packages. |
| Client manifest | Manifeste des clients | `ClientManifest` | Signed list of the fingerprints of the installed executables; the core refuses a client that is not in it. |
| Update package | Paquet de mise à jour | `UpdatePackage` | Signed file that carries a new version, applied without a network. |

## Server mode, sharing and roles { #mode-serveur-partage-et-roles }

| Term | French | In code | Definition |
| --- | --- | --- | --- |
| Member | Membre | `Member` | Person or machine that holds a role. |
| Machine member | Membre machine | `MachineMember` | Agent (Hornn bastion, rotation) that is a member of a locker. |
| Member key | Clé du membre | `MemberKey` | Signing key that identifies a member and certifies their devices. |
| Device certificate | Certificat d'appareil | `DeviceCert` | Public keys of a device, signed with the member key. |
| Certification device | Appareil de certification | `CertificationDevice` | Device that holds the member's private key; only this device adds or revokes devices. |
| Enrollment | Enrôlement | `Enrolment` | Adding a device to a member. |
| Device revocation | Révocation d'appareil | `DeviceRevocation` | Permanent removal of a device, signed with the member key. |
| Revocation notice | Avis de révocation | `DeviceRevokedNotice` | Server message that hands a revoked device its own revocation. |
| Erasure on revocation | Effacement à la révocation | `RevocationErase` | Removal, by the device itself, of its shared lockers once its revocation has been verified; the personal locker is kept. |
| Display name | Nom affiché | `DisplayName` | Name a member gives themselves, signed and recorded in the log; it proves nothing. |
| Member profile | Profil de membre | `MemberProfile` | Object signed with the member key, which carries their display name. |
| Grant | Attribution | `Grant` | Signed operation that gives a role. |
| Seniority | Ancienneté | `Seniority` | Rank of an owner; only a more senior owner can remove them. |
| Approval | Accord | `Approval` | An owner's signature attached to an action that requires several. |
| Quorum | Quorum | `Quorum` | Number of owners required to remove a more senior owner. |
| Approval mail | Courrier des accords | `ApprovalMail` | Sealed package, carried by the server, that contains a request, an approval or a refusal. |
| Request to review | Demande à examiner | `ReceivedRequest` | Approval request received, kept until it is answered. |
| Cover package | Paquet leurre | `Cover` | Package of the same size sent to the target of a request and discarded by its core, so that the server cannot single out the target. Not to be confused with a decoy. |
| Quarantine | Quarantaine | `Quarantine` | Suspicious operation, neither applied nor distributed, awaiting an owner's decision. |
| Fingerprint | Empreinte | `Fingerprint` | Short digest of a public key, to be compared through another channel (phone, in person). |
| Compared fingerprint | Empreinte comparée | `verified` | The user has compared, through another channel, the fingerprint of a member's current key. |
| Transparency log | Registre de transparence | `KeyLog` | Public, verifiable, append-only log of public keys; each workstation checks it before sharing. |
| Seal | Sceau | `Seal` | What protects the server's root key: a quorum of shares handed to trustees. |
| Decoy | Leurre | `Decoy` | Fake credential intended to signal a theft. Planned, not yet implemented. |
| Session authorisation | Autorisation de session | `SessionGrant` | Single-use authorisation signed by the Hornn bastion, before an agent unseals a secret. |
| Account type | Type de compte | `AccountKind` | Internal, contractor or machine; signed by an owner of the organisation. |
| Policy locker | Casier de politique | `PolicyLocker` | Locker with no secrets that carries the account types and the organisation policy. |
| Organisation policy | Politique d'organisation | `OrgPolicy` | Rules imposed on joined vaults, by account type. |
| Expiry date | Échéance | `NotAfter` | Date after which a contractor or machine account can no longer open a session or its vault. |
| Enforced by your organisation | Imposé par l'organisation | `PolicyEnforced` | Setting brought back to the policy's rule, or action refused by it. |
| Approver device | Appareil d'approbation | `ApproverDevice` | A member's device that gives its approval before an unsealing. Specified, not yet implemented. |
| Approver list | Liste d'approbation | `ApproverSet` | A member's approver devices, ordered and signed. Specified, not yet implemented. |

## Technical terms { #termes-techniques }

| Term | French | In code | Definition |
| --- | --- | --- | --- |
| Operation | Opération | `Operation` | An encrypted and signed change; the unit of synchronisation. |
| Head | Tête | `Head` | Operation or version that is not in the past of any other. |
| Epoch | Époque | `Epoch` | A locker key, identified by the operation that created it; it changes when a member or a device is removed. |
| Fork | Bifurcation | `Fork` | Two operations from the same device with the same rank: a sign of an anomaly. |
| Reseal | Rescellement | `Reseal` | New, identical version of a secret, sealed under the current epoch. |
| Compaction | Compaction | `Compaction` | Pruning of unneeded versions from a log. |
| Stub | Souche | `Stub` | What remains of a pruned operation. |
| Exchange file | Fichier d'échange | `ExchangeFile` | Sealed file that carries operations in Self mode. |
| Locker key | Clé de casier | `LockerKey` | Symmetric key of a locker. |
| Data key | Clé de donnée | `DataKey` | Key of a secret version. |
| Envelope | Enveloppe | `KeyEnvelope` | Locker key encrypted for one of a member's devices. |
| Sealed box | Boîte scellée | `SealedBox` | Data encrypted under a fresh data key, which is itself wrapped. |
| Block identifier | Identifiant de bloc | `BlockId` | Opaque identifier of sealed content, bound to the encryption's associated data. |
| Suite | Suite | `SuiteId` | Identifier of a set of algorithms (suite V1 is hybrid). |

## Other terms used on this site { #autres-termes-employes-sur-ce-site }

| Term | French | Definition |
| --- | --- | --- |
| Self mode | Mode Self | Hirzla on its own on a workstation, with no server and no account. |
| Server mode | Mode Serveur | Hirzla connected to a `hirzlad` server that synchronises shared lockers and manages permissions, without being able to read any secret. |
| `hirzlad` | `hirzlad` | The Hirzla server, to be installed on your infrastructure. |
| Native host | Hôte natif | The `hirzla-native-host` program, which connects the browser extension to the workstation's core. |
| Device-bound vault | Coffre lié au poste | Vault that the master password alone no longer opens: the computer's chip is also needed (macOS, from the command line). |
| Hybrid | Hybride | Combination of a classical algorithm and a post-quantum algorithm; both must be broken. See [Why post-quantum](../guides/post-quantique.md). |
| ML-KEM-1024, ML-DSA-87 | ML-KEM-1024, ML-DSA-87 | Post-quantum algorithms standardised by NIST (FIPS 203 and 204), for key exchange and signatures. |
| Argon2id | Argon2id | Slow, memory-hard key derivation function, applied to the master password. |
