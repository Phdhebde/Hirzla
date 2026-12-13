/**
 * Frequently asked questions of the showcase (/en/faq/), in British English. Translation of
 * fr.ts (the source): same ids, same facts, same reservations.
 *
 * `a` is the direct answer: one or two self-contained sentences, plain text.
 * `detail` is optional, plain text with simple inline HTML only (<code>, <strong>, <a href>).
 * `link` points to a showcase page (through href(), the French page while it is not
 * translated) or to the documentation site (full URL starting with https://docs.hirzla.fr/,
 * rewritten by the page with `docs()`).
 *
 * Checked against release v2.2.0 on 2026-12-12.
 */
import { href } from '../../i18n/routes';
import type { FaqTheme } from './types';

const DOCS = 'https://docs.hirzla.fr';
const GH = 'https://github.com/Phdhebde/Hirzla';
const IN_FRENCH = '(in French)';

/** Guide links: the English guide once it exists, the French one until then. */
const EN_GUIDES = import.meta.glob('/src/content/guides/en/*.md', { query: '?raw', import: 'default' });
function guide(en: string, fr: string): string {
  return `/src/content/guides/en/${en}.md` in EN_GUIDES ? `/en/guides/${en}/` : `/guides/${fr}/`;
}

const p = (key: Parameters<typeof href>[0]): string => href(key, 'en');

export const FAQ: FaqTheme[] = [
  {
    id: 'choisir',
    theme: 'Choosing',
    items: [
      {
        id: 'qu-est-ce-que-hirzla',
        q: 'What is Hirzla?',
        a: 'Hirzla is a free and open source password manager for Windows, macOS and Linux that encrypts your secrets on your computer with hybrid classical and post-quantum cryptography. It works on its own, with no account and no server, or connected to a self-hosted server that cannot read any secret.',
        detail: 'It stores passwords, notes, TOTP codes, passkeys, SSH and RDP connections and attached files, in lockers. The only process that holds the keys is the <strong>core</strong>, <code>hirzla-core</code>; the application, the browser extension and the command line only receive the secret requested.',
        link: { href: `${DOCS}/decouvrir/`, label: 'Discover Hirzla in the documentation' },
      },
      {
        id: 'hirzla-est-il-gratuit',
        q: 'Is Hirzla free?',
        a: 'Yes. Hirzla is free for everyone, individuals, businesses and public bodies, with no subscription, no account and no paid edition.',
        detail: 'The <code>hirzlad</code> server, the extension and the command line are free too. There is no “enterprise” edition with reserved features.',
        link: { href: p('licence'), label: 'Licence and terms of use' },
      },
      {
        id: 'hirzla-est-il-open-source',
        q: 'Is Hirzla open source?',
        a: 'Yes. All of Hirzla’s code, application, core, server, extension and command line, is published on GitHub under the free AGPL-3.0-or-later licence.',
        detail: `The specifications of the vault format, the synchronisation protocol and the cryptography are published in the same repository, along with the <a href="${GH}/blob/main/docs/modele-de-menace.md">threat model</a> ${IN_FRENCH} and the architecture decisions.`,
        link: { href: p('openSource'), label: 'An open source password manager' },
      },
      {
        id: 'systemes-pris-en-charge',
        q: 'Which systems does Hirzla run on?',
        a: 'The application runs on Windows 10 and 11 (x64), macOS 11 and later on Mac computers with Apple silicon, and Linux x86-64 with deb and rpm packages. The hirzlad server runs on Linux x86-64.',
        detail: 'The extension works with Firefox 128 and later and with Chromium browsers: Chrome, Edge, Brave. The <code>hirzla</code> command line is provided for all three systems. The page of each release lists the files actually published.',
        link: { href: p('telecharger'), label: 'Download Hirzla' },
      },
      {
        id: 'mac-intel',
        q: 'Does Hirzla run on a Mac with an Intel processor?',
        a: 'No. The only macOS installer published, Hirzla_<version>_aarch64.pkg, targets Mac computers with Apple silicon (M1 and later).',
        detail: 'Installation is through this package or through Homebrew: <code>brew tap hirzla/hirzla</code>, <code>brew trust hirzla/hirzla</code>, then <code>brew install --cask hirzla</code>.',
        link: { href: `${DOCS}/installer/macos/`, label: 'Install Hirzla on macOS' },
      },
      {
        id: 'applications-mobiles',
        q: 'Is there an Android or iPhone app?',
        a: 'Not yet. The Android and iOS apps are in development and have not been published yet: no file and no store listing is available.',
        detail: 'Hirzla does not offer a web interface either. Today, it is used on a computer, with the application, the browser extension or the command line.',
        link: { href: p('comparatif'), label: 'Comparison with other password managers' },
      },
      {
        id: 'faut-il-internet',
        q: 'Does Hirzla need an internet connection?',
        a: 'No. Hirzla can be installed, used and updated on a computer with no network, and opens no connection that you have not configured.',
        detail: 'Server mode connects only to your organisation’s server. The desktop application can check for new versions, but this is turned off by default: nothing leaves the computer until you, or your organisation, turn it on.',
        link: { href: p('horsLigne'), label: 'An offline password manager' },
      },
      {
        id: 'faut-il-un-compte',
        q: 'Do I need to create an account?',
        a: 'No. In Self mode, there is neither an account nor a server: your vault is an encrypted file on your computer.',
        detail: 'In Server mode, your organisation’s administrator registers your account on the organisation’s server. No account is ever created with the publisher of Hirzla.',
        link: { href: `${DOCS}/decouvrir/modes/`, label: 'Self mode and Server mode' },
      },
      {
        id: 'difference-keepass',
        q: 'How is it different from KeePass or KeePassXC?',
        a: 'Like KeePass, Hirzla is free, open source and keeps a local vault that can be used offline. It adds hybrid post-quantum cryptography, an isolated core that alone holds the keys, and a Server mode for sharing lockers with roles and an audit log.',
        detail: 'Hirzla directly imports KeePass and KeePassXC databases in KDBX 3.1 and 4 format. KeePass has the advantage of its long track record, its many plugins and its mobile ports.',
        link: { href: p('alternativeKeepass'), label: 'Hirzla, a KeePass alternative' },
      },
      {
        id: 'difference-bitwarden',
        q: 'How is it different from Bitwarden or Vaultwarden?',
        a: 'Like Bitwarden, Hirzla offers a self-hostable server and team sharing. Hirzla also works with no server at all, encrypts end to end with hybrid post-quantum cryptography, and enforces rights with keys: the server cannot grant access.',
        detail: 'Bitwarden has the advantage of published mobile apps, a web interface, extensions in the stores and published external audits, which Hirzla does not have to date.',
        link: { href: p('comparatif'), label: 'Detailed comparison' },
      },
      {
        id: 'importer-depuis-un-autre-gestionnaire',
        q: 'Can I import my passwords from another password manager?',
        a: 'Yes. Hirzla directly imports a KeePass or KeePassXC database in KDBX 3.1 or 4 format, and CSV exports from KeePass, KeePassXC, Bitwarden, Firefox and Chrome.',
        detail: 'The KDBX database is decrypted in the core, with no intermediate file. A CSV export, on the other hand, leaves an unencrypted file on the disk: delete it after the import.',
        link: { href: guide('migrating-to-hirzla', 'migrer-vers-hirzla'), label: 'Guide: migrating to Hirzla' },
      },
      {
        id: 'totp-et-cles-d-acces',
        q: 'Does Hirzla handle TOTP codes and passkeys?',
        a: 'Yes. Hirzla generates TOTP two-factor authentication codes, and its extension creates and uses WebAuthn passkeys whose private key never leaves the core.',
        detail: 'The extension’s passkeys mode is disabled by default; once enabled, every creation or sign-in is confirmed in a Hirzla window. TOTP entries imported from KeePass are carried over.',
        link: { href: guide('totp-and-passkeys', 'totp-et-passkeys'), label: 'Guide: TOTP and passkeys' },
      },
    ],
  },
  {
    id: 'securite',
    theme: 'Security',
    items: [
      {
        id: 'mot-de-passe-maitre-oublie',
        q: 'What happens if I forget my master password?',
        a: 'Nobody can reset it, because it is not stored anywhere. You reopen your vault with your recovery kit if you created one; with neither the master password nor the kit, the vault is permanently unreadable.',
        detail: 'The recovery kit splits a backup key into shares (Shamir’s secret sharing): you choose how many shares are enough, for example three out of five, and you entrust them to people you trust. An added FIDO2 key or Windows Hello also opens the vault, but does not replace the kit.',
        link: { href: `${DOCS}/utiliser/recouvrement/`, label: 'Backup and recovery' },
      },
      {
        id: 'certifie-anssi',
        q: 'Is Hirzla certified by ANSSI?',
        a: 'No. Hirzla is designed according to the recommendations of ANSSI (the French national cybersecurity agency). Neither certified nor qualified to date.',
        detail: 'A CSPN evaluation file is being prepared: this is a goal, not a result. Hirzla does not claim compliance with any standard.',
        link: { href: p('securite'), label: 'Hirzla’s security' },
      },
      {
        id: 'audite',
        q: 'Has Hirzla been audited?',
        a: 'Not yet by an independent third party. The code, the specifications and the threat model are public so that they can be reviewed.',
        detail: 'The primitives are checked with the official test vectors (NIST ACVP and CAVP, Wycheproof, RFC 9106), by cross-testing with RustCrypto and by seventeen fuzzing targets.',
        link: { href: p('securite'), label: 'What is checked, and how' },
      },
      {
        id: 'cryptographie-maison',
        q: 'Does Hirzla use its own cryptography?',
        a: 'No. Hirzla implements no cryptographic algorithm itself: it assembles primitives from recognised libraries, AWS-LC (through aws-lc-rs) and RustCrypto.',
        detail: `Argon2id comes from the RustCrypto <code>argon2</code> library and Shamir sharing from <code>vsss-rs</code>. The details are in <a href="${GH}/blob/main/docs/crypto.md">docs/crypto.md</a> ${IN_FRENCH}.`,
        link: { href: p('postQuantique'), label: 'Hirzla’s cryptography' },
      },
      {
        id: 'windows-hello-touch-id-fido2',
        q: 'Can I unlock Hirzla with Windows Hello, Touch ID or a FIDO2 key?',
        a: 'Yes, since version 1.1.0. A FIDO2 security key that supports hmac-secret can be added directly; Windows Hello and Touch ID are disabled by default and can be allowed after a warning.',
        detail: 'Windows Hello and Touch ID rely on classical cryptography: an attacker who later had a quantum computer could open a copy of the vault taken today. FIDO2 keys do not carry this risk. The master password always remains valid.',
        link: { href: `${DOCS}/utiliser/deverrouillage/`, label: 'Unlock with Windows Hello, Touch ID or a security key' },
      },
      {
        id: 'extension-navigateur-sure',
        q: 'Can the browser extension fill in my passwords on a fake website?',
        a: 'No. The extension only fills in a login on the exact origin saved with it, over https, and only when you ask it to.',
        detail: 'It is the core, not the extension, that compares the origin: a lookalike domain or an <code>http</code> address receives nothing. Autofill is triggered by clicking the icon or by <code>Alt+Shift+H</code>. The extension stores no secret and never opens the vault.',
        link: { href: `${DOCS}/installer/extension/`, label: 'Install the browser extension' },
      },
      {
        id: 'ou-sont-les-cles',
        q: 'Where are the encryption keys kept?',
        a: 'Only in the hirzla-core core, a process separate from the interface. The application, the extension and the command line only receive the secret requested, over an authenticated local channel.',
        detail: 'The core checks the signature of each client before answering it, and each client checks the core. The vault locks after inactivity, when the computer goes to sleep and when the session is locked; the clipboard is cleared after a copy.',
        link: { href: `${DOCS}/decouvrir/fonctionnement/`, label: 'How Hirzla works' },
      },
      {
        id: 'signaler-une-vulnerabilite',
        q: 'How do I report a vulnerability?',
        a: 'Through GitHub’s private reporting, never in a public issue. State the version, the system, the steps to reproduce and the estimated impact.',
        detail: 'An acknowledgement is sent within 3 working days. Only the latest published version receives security fixes: check the problem on that version before reporting it.',
        link: { href: p('signaler'), label: 'Report a vulnerability' },
      },
    ],
  },
  {
    id: 'post-quantique',
    theme: 'Post-quantum',
    items: [
      {
        id: 'qu-est-ce-que-le-post-quantique',
        q: 'What does “post-quantum” mean for a password manager?',
        a: 'It means that the encryption is designed to also withstand a future quantum computer, which would break the public-key algorithms used today (RSA, elliptic curves).',
        detail: 'Hirzla combines classical algorithms with post-quantum algorithms standardised by NIST in 2024: ML-KEM (FIPS 203) to establish keys and ML-DSA (FIPS 204) to sign.',
        link: { href: p('postQuantique'), label: 'Hirzla’s post-quantum encryption' },
      },
      {
        id: 'enregistrer-maintenant-dechiffrer-plus-tard',
        q: 'What is “harvest now, decrypt later”?',
        a: 'It is the attack of copying encrypted data today in order to decrypt it on the day a quantum computer is able to. A password or an infrastructure secret can keep its value for years: it must be protected right now.',
        detail: 'In French, it is called <em>enregistrer maintenant, déchiffrer plus tard</em>. It is the main threat that Hirzla’s hybrid cryptography addresses, for the vault, backups and sharing.',
        link: { href: guide('quantum-computers-and-passwords', 'ordinateur-quantique-et-mots-de-passe'), label: 'Guide: quantum computers and passwords' },
      },
      {
        id: 'pourquoi-hybride',
        q: 'Why “hybrid” encryption?',
        a: 'Because both algorithms have to be broken to reach your secrets. If the post-quantum algorithm, which is more recent, revealed a weakness, the classical algorithm would still protect them; if a quantum computer broke the classical one, the post-quantum one would hold.',
        detail: 'The two established secrets are combined with HKDF-SHA-512, and a signature is valid only if both signatures verify. This is the approach ANSSI recommends for the post-quantum transition.',
        link: { href: `${DOCS}/decouvrir/post-quantique/`, label: 'What hybrid means' },
      },
      {
        id: 'quels-algorithmes',
        q: 'Which algorithms does Hirzla use?',
        a: 'ECDH P-384 combined with ML-KEM-1024 to establish keys, ECDSA P-384 combined with ML-DSA-87 to sign, AES-256-GCM to encrypt each secret and Argon2id for the master password.',
        detail: 'Added to these are AES-256-KW with padding (RFC 5649) to wrap keys, HKDF-SHA-512 (RFC 5869) for derivation, SHA-384 and SHA-512, and SHA3-256 for the audit log. Each object carries the identifier of its suite (<code>SuiteId</code>), which makes it possible to change algorithms later.',
        link: { href: p('postQuantique'), label: 'Full table of algorithms' },
      },
      {
        id: 'aes-256-quantique',
        q: 'Can AES-256 withstand a quantum computer?',
        a: 'Yes, as far as is currently known. Grover’s algorithm halves the security of a symmetric key against a quantum search, which leaves about 128 bits for a 256-bit key.',
        detail: 'That is why Hirzla uses 256-bit symmetric keys everywhere. It is the public-key algorithms, used for sharing and signing, that must be replaced or paired with post-quantum algorithms.',
        link: { href: `${p('glossaire')}#aes-256-gcm`, label: 'AES-256-GCM in the glossary' },
      },
      {
        id: 'tout-est-il-post-quantique',
        q: 'Is everything in Hirzla post-quantum?',
        a: 'No, and this is stated openly: TOTP codes, passkeys and the SSH agent use the classical algorithms imposed by the websites and servers concerned. They protect none of Hirzla’s data.',
        detail: 'Unlocking with Windows Hello or Touch ID is classical too, which is why it is disabled by default. The TLS connection to the server uses a hybrid group (<code>SecP384r1MLKEM1024</code> or <code>X25519MLKEM768</code>); the content itself is already end-to-end encrypted with hybrid ML-KEM-1024.',
        link: { href: `${GH}/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md`, label: `Decision on mechanisms imposed by third parties ${IN_FRENCH}` },
      },
    ],
  },
  {
    id: 'serveur',
    theme: 'Server mode',
    items: [
      {
        id: 'partage-en-equipe',
        q: 'How do I share passwords with a team using Hirzla?',
        a: 'Your organisation installs a hirzlad server, each person links their vault to it, then the owner of a locker adds members to it with a role.',
        detail: 'Granting access means encrypting the locker key for that person: a right is a key, not a row in a database. Removing a member rotates the locker key.',
        link: { href: p('entreprise'), label: 'Hirzla for businesses' },
      },
      {
        id: 'roles',
        q: 'Which roles can be given in a shared locker?',
        a: 'Five roles: Owner (read, write, share, manage roles), Manager (read, write, share), Editor (read, write), Reader (read) and Auditor (view the log, without any secret value).',
        detail: 'Only a more senior owner can remove an owner; removing a more senior owner requires a <strong>quorum</strong> of owners, two by default.',
        link: { href: `${DOCS}/utiliser/partager/`, label: 'Share a locker' },
      },
      {
        id: 'serveur-lit-mes-mots-de-passe',
        q: 'Can the server read my passwords?',
        a: 'No. The hirzlad server receives blocks already encrypted on the computers and holds no key able to open them: it is a blind server.',
        detail: 'A server administrator, or an attacker who compromises the server, can neither read a secret nor grant themselves access to a locker. The server does, however, know some metadata: identifiers, padded sizes, connection times and the sequence of operations, but no content and no locker name.',
        link: { href: p('serveur'), label: 'The hirzlad blind server' },
      },
      {
        id: 'administrateur-acces-casiers',
        q: 'Does the server administrator have access to the lockers?',
        a: 'No. The administrator manages the accounts and the operation of the server, but has access to no locker, and the server cannot grant itself any right.',
        detail: 'An append-only key transparency log detects a public key substitution, divergent views or a rollback to an old backup. Each member is alerted if an unknown device is registered in their name.',
        link: { href: `${DOCS}/administrer/comptes/`, label: 'Manage accounts' },
      },
      {
        id: 'serveur-en-panne',
        q: 'What happens if the server goes down?',
        a: 'Nobody is blocked. Each computer keeps a full, encrypted copy of its lockers and continues to read and write; changes are merged automatically when the server comes back.',
        detail: 'The merge is deterministic: there are no conflicts to resolve by hand.',
        link: { href: `${DOCS}/administrer/exploitation/`, label: 'Operate the server' },
      },
      {
        id: 'appareil-perdu',
        q: 'How do I revoke a lost or stolen device?',
        a: 'From your certifying device, in the “Your devices” list: revocation removes the device from all its lockers and rotates their keys.',
        detail: 'Since version 2.1.0, the revoked device erases its shared lockers the next time it connects. This is a cooperative measure: a device that stays offline does not apply it, and revocation does not undo what has already been read. The application lists the secrets to change.',
        link: { href: `${DOCS}/utiliser/rejoindre-un-serveur/`, label: 'Join a server and manage your devices' },
      },
      {
        id: 'journal-d-audit',
        q: 'What does the audit log contain?',
        a: 'Events chained with SHA3-256 and signed, containing only identifiers, key fingerprints, IP addresses, codes and counters. No secret value, no title, no note, no website address and no username.',
        detail: 'Deleting, inserting, modifying or truncating an entry is detected. The log can be exported in CEF format over syslog on TLS to your SIEM, and verified offline with <code>hirzla-audit-verify</code>.',
        link: { href: `${GH}/blob/main/docs/evenements.md`, label: `Audit log specification ${IN_FRENCH}` },
      },
      {
        id: 'reseau-isole',
        q: 'Is Hirzla suitable for an air-gapped network?',
        a: 'Yes, it is a design goal. Hirzla makes no unconfigured network call, the hirzlad server is hosted on premises and opens no outbound connection, and the product can apply an update offline, from a signed package.',
        detail: 'The <code>.hirzla-maj</code> update package is signed with the publisher’s hybrid key and verified before being applied. These packages are not published automatically with each release: updating can also be done by installing the new deb, rpm, MSI or pkg package, with no network.',
        link: { href: p('horsLigne'), label: 'Hirzla offline and on an air-gapped network' },
      },
      {
        id: 'prerequis-serveur',
        q: 'What do I need to install the server?',
        a: 'A Linux x86-64 machine reachable by IP address (port 7443 by default), TLS certificates from your certificate authority, and trustees for the shares of the server’s seal.',
        detail: 'Administration goes through a separate port, protected by a client certificate. At start-up, a quorum of trustees (for example three) unseals the server. No outbound access is needed.',
        link: { href: `${DOCS}/administrer/`, label: 'Install and administer the server' },
      },
    ],
  },
  {
    id: 'installation',
    theme: 'Installation',
    items: [
      {
        id: 'avertissement-smartscreen',
        q: 'Why do Windows and macOS show a warning during installation?',
        a: 'Because the installers do not yet carry an Authenticode or Apple signature. Windows SmartScreen and macOS Gatekeeper therefore show a warning on first installation.',
        detail: 'Free Authenticode signing by the SignPath Foundation is planned. In the meantime, verify the downloaded file before opening it.',
        link: { href: p('codeSigning'), label: 'Code signing policy' },
      },
      {
        id: 'verifier-le-telechargement',
        q: 'How do I verify a downloaded file?',
        a: 'Compare its SHA-256 checksum with the release’s SHA256SUMS file, then verify its provenance attestation with gh attestation verify.',
        detail: 'Command: <code>gh attestation verify FILE --repo Phdhebde/Hirzla</code>. Once installed, the core itself verifies the signed manifest of the executables and refuses to start if it does not match.',
        link: { href: `${DOCS}/installer/`, label: 'Download and verify' },
      },
      {
        id: 'mises-a-jour',
        q: 'How do I update Hirzla?',
        a: 'By installing the new version over the old one, offline with the signed update package, or from the application if you turn on the check for new versions, which is off by default.',
        detail: 'Your vaults are kept. The application only runs an installer after verifying the release notice signed with the publisher key and the SHA-384 fingerprint of the downloaded file. Only the latest published version receives security fixes.',
        link: { href: `${DOCS}/installer/mise-a-jour/`, label: 'Update Hirzla' },
      },
      {
        id: 'extension-boutiques',
        q: 'Why is the extension not in the browser stores?',
        a: 'It has not been published there to date: the extension is installed manually from the release file, then you register the native host that connects it to the core.',
        detail: 'The <code>hirzla-extension-&lt;version&gt;.zip</code> file is published with each release. The instructions cover Firefox, Chrome, Chromium, Edge and Brave.',
        link: { href: `${DOCS}/installer/extension/`, label: 'Install the browser extension' },
      },
    ],
  },
  {
    id: 'vie-privee',
    theme: 'Privacy',
    items: [
      {
        id: 'ou-sont-stockees-mes-donnees',
        q: 'Where is my data stored?',
        a: 'On your computer, in an encrypted vault file. In Server mode, an encrypted copy of the shared lockers is also kept on your organisation’s server.',
        detail: 'No data is sent to the publisher of Hirzla or to any third party. A computer can hold up to 16 vaults, each opened by its own core.',
        link: { href: `${DOCS}/utiliser/plusieurs-coffres/`, label: 'Several vaults on one computer' },
      },
      {
        id: 'telemetrie',
        q: 'Does Hirzla send telemetry?',
        a: 'No. Hirzla sends no telemetry, no usage statistics and no crash reports, and opens no connection that you have not configured.',
        link: { href: p('confidentialite'), label: 'Privacy' },
      },
      {
        id: 'editeur-acces-donnees',
        q: 'Can the publisher of Hirzla access my passwords?',
        a: 'No. The publisher runs no online service: they receive neither your vaults, nor your keys, nor any information about how you use the software.',
        detail: 'In Server mode, the server belongs to your organisation and remains blind: it holds no key able to open a secret.',
        link: { href: p('securite'), label: 'Hirzla’s security' },
      },
      {
        id: 'le-site-me-suit-il',
        q: 'Does the hirzla.fr website track me?',
        a: 'No. This website sets no cookie and loads no third-party resource: no font, no image and no script from another domain.',
        link: { href: p('confidentialite'), label: 'Website privacy policy' },
      },
    ],
  },
  {
    id: 'licence',
    theme: 'Licence and price',
    items: [
      {
        id: 'agpl-pour-une-entreprise',
        q: 'What does the AGPL licence mean for a business?',
        a: 'You can use, study, modify and redistribute Hirzla free of charge, including for professional purposes. In return, if you distribute Hirzla, or if users use a version you have modified over a network, you offer them the corresponding source code.',
        detail: `Section 13 of the AGPL is what sets it apart from the GPL. This summary is not legal advice; the authoritative text is <a href="${GH}/blob/main/LICENSE">LICENSE</a>.`,
        link: { href: p('licence'), label: 'Hirzla’s licence explained' },
      },
      {
        id: 'deployer-en-interne',
        q: 'Can I deploy Hirzla in my organisation without any formalities?',
        a: 'Yes, with the official unmodified version: using it internally, hirzlad server included, requires no formalities. Your configuration files, roles and policies are not modifications of the program.',
        detail: 'If you modify the program and your employees use it over the network, offer them the source code of your version: an internal repository is enough. If you offer a modified version to third parties, publish its source code under the AGPL.',
        link: { href: `${GH}/blob/main/LICENSING.md`, label: `LICENSING.md: deploying hirzlad in your organisation ${IN_FRENCH}` },
      },
      {
        id: 'licence-commerciale',
        q: 'Is there a commercial licence or a paid plan?',
        a: 'No. Since 2026-12-12, Hirzla has been distributed under the AGPL-3.0-or-later licence alone, the same for everyone, free of charge; the former special licence option has been withdrawn.',
        detail: `This decision is explained in <a href="${GH}/blob/main/docs/adr/0095-licence-agpl-seule.md">ADR 0095</a> ${IN_FRENCH}. It also makes the project eligible for free signing of the Windows installers by the SignPath Foundation.`,
        link: { href: p('licence'), label: 'Licence and price' },
      },
      {
        id: 'contribuer',
        q: 'How can I contribute to Hirzla?',
        a: 'With a pull request on GitHub, after signing the contributor licence agreement (CLA) offered by CLA Assistant and adding a Signed-off-by line to each commit.',
        detail: 'You keep the copyright in your work: you grant a licence, you assign nothing. If you contribute on behalf of an employer, make sure they allow you to.',
        link: { href: `${GH}/blob/main/CONTRIBUTING.md`, label: `Contribution guide ${IN_FRENCH}` },
      },
      {
        id: 'nom-et-logo',
        q: 'Can I redistribute Hirzla under its name?',
        a: 'You can redistribute unmodified Hirzla with its licence notices. A derived version distributed by a third party must carry another name, unless the publisher agrees otherwise.',
        detail: 'The licence grants no rights to the name “Hirzla”, its logo or its visual identity, as the AGPL allows (section 7 e).',
        link: { href: p('licence'), label: 'Licence and trade mark' },
      },
    ],
  },
];
