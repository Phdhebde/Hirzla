//! Command-line arguments of `hirzla`. Hand-written so that every message is in French;
//! no secret is ever accepted as an argument (it would show in the process list).

use std::ffi::OsString;
use std::path::PathBuf;

use hirzla_core::generator::{rules, Profile, Spec};
use hirzla_core::proto::classes;

use crate::methods::{
    kind_from_name, MethodsCommand, ACCEPT_CLASSICAL_FLAG, WITHOUT_RECOVERY_FLAG,
};
use crate::selfmode::{Recovery, SettingsChange};

pub const USAGE: &str = "\
Usage : hirzla [OPTIONS GLOBALES] COMMANDE [ARGUMENTS]

Commandes :
  init                    Crée le coffre. Le mot de passe maître est demandé deux fois.
  unlock                  Ouvre le coffre (démarre le noyau si besoin).
                          --materiel [RANG] : avec Windows Hello, Touch ID ou une clé de
                          sécurité FIDO2 (la première méthode utilisable, ou celle du RANG).
  lock                    Verrouille le coffre.
  ls [RECHERCHE]          Liste les secrets. --corbeille : inclut la corbeille.
  get NOM                 Copie un secret dans le presse-papiers (effacement différé),
                          ou l'écrit sur la sortie standard si elle n'est pas un terminal.
                          --champ CHAMP, --id ID, --stdout.
  set NOM                 Crée le secret NOM, ou le modifie s'il existe. La valeur est
                          demandée (ou lue sur l'entrée standard).
                          --identifiant U, --url URL, --tag T, --note, --generer [LONGUEUR],
                          --casier CASIER (casier partagé, à la création).
                          Secret existant : --url et --tag ajoutent, --retirer-url URL et
                          --retirer-tag T retirent ; sans --identifiant ni --generer, la
                          valeur n'est pas redemandée.
  rm NOM                  Met un secret à la corbeille. --purger : suppression définitive.
                          --id ID.
  gen [TAILLE]            Génère un mot de passe (24 caractères par défaut) et affiche
                          son entropie. --stdout. TAILLE : caractères, mots, syllabes
                          ou chiffres selon le mode.
                          --mode caracteres|phrase|prononcable|pin|modele
                          --profil defaut|longue-duree|site-capricieux|wifi|compte-de-service
                          Caractères : --sans-minuscules, --sans-majuscules,
                          --sans-chiffres, --sans-symboles, --min MIN,MAJ,CHIFFRES,SYMBOLES,
                          --symboles LISTE, --exclure LISTE.
                          Règles : --sans-ambigus, --memes-touches (AZERTY et QWERTY),
                          --sans-repetition, --lettre-en-tete, --sans-suite (pin).
                          Phrase, prononçable : --separateur C, --majuscule, --chiffres N.
                          Modèle : --modele MODELE (a A 9 # * tirés, le reste recopié,
                          \\x pour un x littéral), --symboles, --exclure.
  history NOM             Versions d'un secret, la plus récente en premier. --id ID.
                          --version N --champ CHAMP : un champ d'une version (comme get).
  restore NOM             Sort un secret de la corbeille. --id ID.
                          --version N : rétablit la version N (voir history).
  import-kdbx FICHIER     Importe une base KeePass KDBX 3.1 ou 4 ; son mot de passe est demandé.
                          --fichier-cle FICHIER : fichier clé de la base (mot de passe vide
                          permis).
  totp NOM                Copie le code TOTP actuel d'un secret (effacement différé), ou
                          l'écrit sur la sortie standard si elle n'est pas un terminal.
                          --id ID, --stdout, --suivant (code de la période suivante).
  totp NOM --definir      Ajoute ou remplace le TOTP d'un mot de passe ou d'un code TOTP.
                          L'URI otpauth:// ou le secret base32 est demandé sans écho.
  totp NOM --retirer      Retire le TOTP d'un secret. --id ID.
  totp NOM --creer        Range un nouveau secret de type code TOTP (URI ou secret
                          demandé). --identifiant U, --casier CASIER, --tag T.
  passwd                  Change le mot de passe maître.
  settings                Affiche les réglages ; les change avec --verrouillage S,
                          --presse-papiers S, --veille oui|non, --session oui|non.
  connexion ssh NOM --hote H
                          Range une connexion SSH. --port P, --identifiant U, --cle CLÉ,
                          --rebond REBOND, --empreinte E, --mot-de-passe (demandé),
                          --casier CASIER, --tag T.
  connexion rdp NOM --hote H
                          Range une connexion RDP. --port P, --identifiant U, --domaine D,
                          --rebond REBOND, --empreinte E, --mot-de-passe (demandé),
                          --casier CASIER, --tag T.
  connexion voir NOM      Fiche d'une connexion, sans son mot de passe. --id ID.
  connexion modifier NOM  Modifie une connexion : options de création (sauf --casier et
                          --tag), --titre T, --effacer CHAMP. --id ID.
  dossier liste           Arbre des dossiers d'un casier, avec le nombre de secrets de
                          chacun et leur identifiant (#…). --casier CASIER.
  dossier creer CHEMIN    Crée le dossier, et ses parents manquants. --casier CASIER.
  dossier renommer CHEMIN NOM
                          Renomme un dossier. --casier CASIER.
  dossier deplacer CHEMIN DESTINATION
                          Déplace un dossier (« / » : la racine du casier). --casier CASIER.
  dossier supprimer CHEMIN
                          Supprime un dossier et ses sous-dossiers ; leurs secrets vont à
                          la corbeille. --oui (sans question), --casier CASIER.
  mv NOM DESTINATION      Range un secret dans un dossier de son casier (« / » : la
                          racine). --id ID.
  cle-ssh ajouter NOM FICHIER
                          Range une clé SSH privée existante (format OpenSSH).
                          --publique FICHIER, --identifiant U, --phrase (demandée),
                          --casier CASIER, --tag T.
  methods                 Méthodes de déverrouillage du coffre et celles qu'on peut ajouter
                          sur ce poste. Le mot de passe maître reste toujours valable.
  methods add hello|touchid|fido2
                          Ajoute Windows Hello, Touch ID ou une clé de sécurité FIDO2
                          (coffre ouvert ; le mot de passe maître est redemandé).
                          Windows Hello et Touch ID, cryptographie classique seulement :
                          --accepter-risque-classique, après lecture de l'avertissement.
  methods remove RANG     Retire la méthode matérielle du RANG (la dernière seulement).
  methods bind [--sans-kit]
                          Lie le coffre à ce poste (Secure Enclave du Mac, Keystore du
                          téléphone) : le mot de passe seul ne l'ouvre plus ailleurs. Sans kit
                          de recouvrement, --sans-kit accepte de perdre le coffre avec le poste.
  methods unbind          Délie le coffre de ce poste.
  recovery status         État du kit de recouvrement à quorum.
  recovery create T N DOSSIER
                          Crée un kit : N parts, T suffisent. Écrit les parts dans DOSSIER.
  recovery unlock PART…   Ouvre le coffre avec T parts ; un nouveau mot de passe est demandé.
  recovery remove         Retire le kit : ses parts n'ouvrent plus le coffre.
  status                  État du noyau et du coffre.

Mode Serveur :
  serveur identite        Affiche l'empreinte de votre clé de membre et le code de contrôle
                          du poste. --sortie FICHIER : écrit la clé publique de membre
                          pour l'administrateur du serveur.
  serveur invitation      Affiche le lien d'invitation du serveur rattaché et son code QR,
                          à scanner avec l'appareil photo d'un téléphone à ajouter.
  serveur rejoindre ADRESSE --ac PEM [--empreinte E]
                          Rattache le coffre au serveur (hirzla://hôte[:port]). Sans
                          --empreinte, confirmez ensuite l'empreinte affichée.
  serveur rejoindre LIEN  Rattache le coffre avec le lien d'invitation de l'administrateur
                          (hirzla-invitation:…, ou @FICHIER) : adresse, autorité et
                          empreinte en un seul texte.
  serveur confirmer EMPREINTE
                          Confirme l'empreinte du serveur, vérifiée hors bande.
  serveur etat            Serveur rattaché et état des casiers partagés.
  serveur sync            Synchronise les casiers partagés.
  serveur nom NOM         Donne à votre clé de membre le nom affiché aux autres membres
                          du serveur (64 octets au plus), signé par cette clé et inscrit
                          au registre. NOM vide (\"\") : retire le nom.
  serveur chercher TEXTE  Cherche des membres du serveur par leur nom affiché. Un nom ne
                          prouve rien : comparez l'empreinte avant de partager.
  serveur verifier MEMBRE EMPREINTE
                          Note que vous avez comparé hors bande l'empreinte d'un membre.
  casier creer NOM        Crée un casier partagé.
  casier membres CASIER   Liste les membres d'un casier partagé et leurs rôles.
  casier ajouter CASIER MEMBRE ROLE [--empreinte E]
                          Donne un rôle à un membre (ou change son rôle).
  casier retirer CASIER MEMBRE
                          Retire un membre du casier.
  casier exporter CASIER FICHIER [--mot-de-passe]
                          Écrit une copie chiffrée d'un casier du coffre (sans serveur).
                          Sans --mot-de-passe, une phrase de passe est tirée et affichée
                          une fois : transmettez-la par un autre canal que le fichier.
                          --mot-de-passe : choisir le mot de passe (16 caractères au moins).
  casier importer FICHIER [--nom NOM]
                          Importe un export dans un nouveau casier du coffre (mot de passe
                          demandé). --nom : nom du nouveau casier.
  accord preparer CASIER retrait MEMBRE | role MEMBRE ROLE | quorum N
                          Prépare une action qui demande l'accord d'autres propriétaires
                          et écrit la demande (hirzla-demande:…) à leur transmettre.
  accord voir DEMANDE     Montre ce qu'une demande ferait, sans la signer.
  accord signer DEMANDE   Signe une demande et écrit l'accord (hirzla-accord:…) à rendre.
  accord ajouter ACCORD   Joint un accord reçu à votre demande.
  accord liste [CASIER]   Demandes en cours et accords recueillis.
  accord appliquer ID     Publie l'action quand le quorum est atteint.
  accord annuler ID       Abandonne une demande.
  accord envoyer ID       Envoie la demande aux autres propriétaires, scellée par le
                          serveur, qui ne peut ni la lire ni la signer.
  accord recues           Demandes reçues par le serveur, à examiner.
  accord repondre ID accepter|refuser
                          Signe ou refuse une demande reçue et renvoie la réponse. Vérifiez
                          d'abord de vive voix que la demande vient bien du demandeur.
  quarantaine CASIER [accepter|rejeter OP…]
                          Opérations en quarantaine d'un casier ; les accepte ou les
                          rejette (propriétaires).
  appareil liste          Vos appareils : identifiant, code affiché en rejoignant le
                          compte, date d'inscription, révoqué ou non. Pour retrouver un
                          téléphone perdu ou volé.
  appareil revoquer APPAREIL [--oui]
                          Révoque un autre appareil inscrit à votre nom (perdu, volé ou
                          inconnu), depuis un appareil de certification. Définitif.
                          --oui : sans demande de confirmation.
  appareil ajouter CODE   Ajoute un nouvel appareil à votre compte (téléphone) : CODE est
                          le code affiché par l'appareil. Depuis un appareil de
                          certification rattaché au serveur.
Organisation (mode Serveur) :
  organisation politique  Politique appliquée à ce coffre : type du compte, échéance,
                          casier de politique, règles et réglages ramenés.
  organisation creer-politique
                          Crée le casier de politique de l'organisation (une fois). Donnez
                          son empreinte à l'administrateur du serveur, qui l'enregistre.
  organisation confirmer EMPREINTE
                          Confirme l'empreinte du casier de politique, comparée hors bande.
  organisation comptes    Comptes du casier de politique et leurs types (propriétaires).
  organisation type MEMBRE interne|prestataire|machine [--echeance DATE]
                          Donne son type à un compte. --echeance : AAAA-MM-JJ (fin du jour,
                          UTC) ou AAAA-MM-JJTHH:MMZ, prestataire ou machine seulement.
  organisation proposer FICHIER
                          Prépare une politique (une section par type : [interne],
                          [prestataire], [machine] ; lignes « clé = valeur ») et écrit la
                          demande à faire signer par d'autres propriétaires.
  stop                    Verrouille le coffre et arrête le noyau.

Plusieurs coffres sur cet appareil (chacun a son noyau et se déverrouille seul) :
  coffres                 Liste les coffres inscrits et leur état. * : coffre par défaut.
  coffres ajouter ALIAS FICHIER [--defaut]
                          Inscrit un coffre existant sous le nom ALIAS (64 octets au
                          plus). Ce nom est lisible sans déverrouiller le coffre.
  coffres creer ALIAS [FICHIER] [--defaut] [--kdf-memory KIO --kdf-passes N]
                          Crée un coffre de plus et l'inscrit sous le nom ALIAS. Sans
                          FICHIER, il est rangé à côté du coffre par défaut.
  coffres rejoindre ALIAS LIEN [FICHIER] [--defaut]
                          Crée un coffre et le rattache au serveur du lien d'invitation
                          (nouveau compte). LIEN : le texte, ou @FICHIER.
  coffres enroler ALIAS LIEN [FICHIER] [--defaut]
                          Rejoint votre compte sur le serveur du lien : enrôle cet
                          appareil, à certifier depuis un autre (« appareil ajouter »).
  coffres renommer ALIAS NOUVEL_ALIAS
                          Change le nom d'un coffre inscrit.
  coffres defaut ALIAS    Choisit le coffre des commandes sans --coffre.
  coffres retirer ALIAS   Arrête le noyau du coffre et le retire de la liste. Son fichier
                          n'est pas effacé.
  coffres supprimer ALIAS Efface le coffre de cet appareil : fichier, annexe et clés de ses
                          méthodes. Demande d'attendre 5 secondes, de retaper l'alias, puis
                          le mot de passe maître. Exige un terminal.

Mises à jour hors ligne (sans réseau ni noyau) :
  mise-a-jour verifier FICHIER
                          Vérifie un paquet de mise à jour signé et affiche son contenu.
  mise-a-jour appliquer FICHIER [--repertoire DOSSIER]
                          Vérifie puis installe le paquet dans DOSSIER (par défaut, celui
                          de hirzla). Arrêtez le noyau et l'application avant. Refuse une
                          version égale ou antérieure à celle installée.
                          --cle-editeur FICHIER : clé publique d'éditeur (développement).

Options globales :
  --version               Affiche la version de hirzla.
  --coffre ALIAS          Coffre auquel s'adresse la commande (ou HIRZLA_COFFRE) ; par
                          défaut, le coffre par défaut de « hirzla coffres ».
  --socket POINT          Point de connexion du noyau (ou HIRZLA_SOCKET).
  --core EXÉCUTABLE       Exécutable du noyau attendu (par défaut : hirzla-core à côté
                          de hirzla).
  --vault FICHIER         Coffre, transmis au noyau quand hirzla le démarre (ou HIRZLA_VAULT).
                          --socket et --vault ne passent pas par la liste des coffres et
                          excluent --coffre.

Champs : titre, identifiant, mot-de-passe, notes.
CLÉ, REBOND : titre d'une clé SSH, d'une connexion SSH du coffre. --effacer accepte port,
identifiant, domaine, mot-de-passe, cle, rebond, empreinte, notes.
Rôles : proprietaire, gestionnaire, editeur, lecteur, sans-divulgation, auditeur.
CASIER : nom d'un casier partagé (d'un casier du coffre pour « casier exporter ») ou
début de son identifiant (4 chiffres hexadécimaux au moins). MEMBRE : identifiant du membre (32 chiffres hexadécimaux).
DEMANDE, ACCORD, LIEN : le texte lui-même, ou @FICHIER. ID : début de l'identifiant de la
demande (4 chiffres hexadécimaux au moins). OP : début de l'identifiant d'une opération
(8 chiffres hexadécimaux au moins). APPAREIL : identifiant de l'appareil (32 chiffres
hexadécimaux).";

/// A command of the server mode (`docs/api-locale.md` § 15.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerCommand {
    Identity {
        output: Option<PathBuf>,
    },
    Join {
        url: String,
        ca: PathBuf,
        fingerprint: Option<String>,
    },
    /// With an invitation link (ADR 0046): the text, or `@FILE`.
    JoinLink {
        link: String,
    },
    Confirm {
        fingerprint: String,
    },
    Status,
    Sync,
    /// The invitation link of the joined server, with its QR code (ADR 0081).
    Invitation,
    /// Set (or, empty, withdraw) the display name of the member (ADR 0069).
    Name {
        name: String,
    },
    /// Search members by display name.
    Search {
        text: String,
    },
    /// Record a fingerprint compared out of band.
    Verify {
        member: String,
        fingerprint: String,
    },
}

/// `hirzla organisation` (`docs/api-locale.md` § 27.5, ADR 0086).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrgCommand {
    /// 200: the policy applied to this vault.
    Policy,
    /// 201: creates the policy locker.
    CreatePolicyLocker,
    /// 202: confirms the fingerprint of the pinned policy locker.
    Confirm { fingerprint: String },
    /// 204: the accounts of the policy locker.
    Accounts,
    /// 203: sets the kind of an account, with its deadline.
    Kind {
        member: String,
        kind: String,
        deadline: Option<String>,
    },
    /// 205: proposes the rules of a file, for the quorum.
    Propose { file: PathBuf },
}

/// What a quorum request does (`docs/api-locale.md` § 15.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuorumWhat {
    Removal { member: String },
    RoleChange { member: String, role: String },
    Policy { quorum: u64 },
}

/// A command on approvals (`docs/api-locale.md` § 15.6, ADR 0044). Texts may be `@FILE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuorumCommand {
    Prepare {
        locker: String,
        what: QuorumWhat,
    },
    Inspect {
        offer: String,
    },
    Approve {
        offer: String,
    },
    Collect {
        token: String,
    },
    List {
        locker: Option<String>,
    },
    Apply {
        request: String,
    },
    Cancel {
        request: String,
    },
    /// ADR 0070.
    Send {
        request: String,
    },
    Inbox,
    Respond {
        request: String,
        accept: bool,
    },
}

/// `quarantaine CASIER [accepter|rejeter OP…]` (ADR 0045).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuarantineCommand {
    pub locker: String,
    /// `Some((accept, ops))` to decide.
    pub decide: Option<(bool, Vec<String>)>,
}

/// `appareil revoquer APPAREIL [--oui]` (ADR 0059).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceRevokeCommand {
    pub device: String,
    /// Confirmed on the command line: no question asked.
    pub yes: bool,
}

/// `appareil ajouter CODE` (ADR 0081).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceEnrolCommand {
    pub code: String,
}

/// `hirzla coffres` (`docs/api-locale.md` § 25.6, ADR 0085): the vault registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultsCommand {
    /// The registered vaults and their state.
    List,
    /// Register an existing vault file.
    Add {
        alias: String,
        file: PathBuf,
        default: bool,
    },
    /// Create a Self vault through a provisional core and register it (§ 25.9).
    Create {
        alias: String,
        file: Option<PathBuf>,
        default: bool,
        kdf: Option<(u32, u32, u32)>,
    },
    /// Create a vault, join the server of an invitation link (a new account, ADR 0046)
    /// and register it.
    Join {
        alias: String,
        link: String,
        file: Option<PathBuf>,
        default: bool,
    },
    /// Enrol this device into the user's account on the server of the link (ADR 0081),
    /// which creates the vault, and register it.
    Enrol {
        alias: String,
        link: String,
        file: Option<PathBuf>,
        default: bool,
    },
    /// Change an alias.
    Rename { alias: String, new_alias: String },
    /// Choose the default vault.
    Default { alias: String },
    /// Stop the core of a vault and remove it from the registry; its file is kept.
    Remove { alias: String },
    /// Erase a vault from this device, after two confirmations (ADR 0091).
    Erase { alias: String },
}

/// A command on shared lockers (`docs/api-locale.md` § 15.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockerCommand {
    Create {
        name: String,
    },
    Members {
        locker: String,
    },
    Add {
        locker: String,
        member: String,
        role: String,
        fingerprint: Option<String>,
    },
    Remove {
        locker: String,
        member: String,
    },
    /// Encrypted export of a locker of the vault (ADR 0077).
    Export {
        locker: String,
        file: PathBuf,
        /// The user chooses the password instead of a drawn passphrase.
        choose_password: bool,
    },
    /// Import of an export into a new locker (ADR 0077).
    Import {
        file: PathBuf,
        name: Option<String>,
    },
}

/// Fields of a connection given on the command line (`docs/api-locale.md` § 17.5). The
/// password is never an argument: `password` asks for it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConnectionOptions {
    pub host: Option<String>,
    pub port: Option<u16>,
    pub username: Option<String>,
    pub domain: Option<String>,
    /// Title of an SSH key of the vault.
    pub key: Option<String>,
    /// Title of an SSH connection of the vault.
    pub jump: Option<String>,
    pub host_key: Option<String>,
    pub password: bool,
}

/// `connexion ssh|rdp|voir|modifier` (ADR 0067).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionCommand {
    Create {
        rdp: bool,
        name: String,
        options: ConnectionOptions,
        locker: Option<String>,
        tags: Vec<String>,
    },
    Show {
        name: Option<String>,
        id: Option<String>,
    },
    Update {
        name: Option<String>,
        id: Option<String>,
        options: ConnectionOptions,
        title: Option<String>,
        clear: Vec<String>,
    },
}

/// `dossier liste|creer|renommer|deplacer|supprimer` (ADR 0076). A CHEMIN separates names
/// with `/`; a `#` followed by at least 4 hexadecimal digits designates a folder by id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderCommand {
    List {
        locker: Option<String>,
    },
    Create {
        path: String,
        locker: Option<String>,
    },
    Rename {
        path: String,
        name: String,
        locker: Option<String>,
    },
    Move {
        path: String,
        destination: String,
        locker: Option<String>,
    },
    Delete {
        path: String,
        locker: Option<String>,
        yes: bool,
    },
}

/// `cle-ssh ajouter NOM FICHIER` (ADR 0067).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshKeyAdd {
    pub name: String,
    pub file: PathBuf,
    pub public: Option<PathBuf>,
    pub username: Option<String>,
    pub passphrase: bool,
    pub locker: Option<String>,
    pub tags: Vec<String>,
}

/// An offline update command (ADR 0043).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateCommand {
    Verify {
        file: PathBuf,
        key: Option<PathBuf>,
    },
    Apply {
        file: PathBuf,
        dir: Option<PathBuf>,
        key: Option<PathBuf>,
    },
}

/// What to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Init {
        kdf: Option<(u32, u32, u32)>,
    },
    Unlock,
    /// `unlock --materiel [RANG]` (ADR 0075).
    UnlockHardware {
        rank: Option<u8>,
    },
    Methods(MethodsCommand),
    Lock,
    Ls {
        query: Option<String>,
        trash: bool,
    },
    Get {
        name: Option<String>,
        id: Option<String>,
        field: Option<String>,
        stdout: bool,
    },
    Set {
        name: String,
        username: Option<String>,
        urls: Vec<String>,
        tags: Vec<String>,
        remove_urls: Vec<String>,
        remove_tags: Vec<String>,
        note: bool,
        generate: Option<u32>,
        locker: Option<String>,
    },
    Rm {
        name: Option<String>,
        id: Option<String>,
        purge: bool,
    },
    Gen {
        spec: Spec,
        stdout: bool,
    },
    History {
        name: Option<String>,
        id: Option<String>,
        version: Option<usize>,
        field: Option<String>,
        stdout: bool,
    },
    Restore {
        name: Option<String>,
        id: Option<String>,
        version: Option<usize>,
    },
    ImportKdbx {
        file: PathBuf,
        key_file: Option<PathBuf>,
    },
    Passwd,
    Settings(SettingsChange),
    Recovery(Recovery),
    Connection(ConnectionCommand),
    SshKeyAdd(SshKeyAdd),
    Folder(FolderCommand),
    /// `mv NOM|--id ID DESTINATION` (ADR 0076).
    Mv {
        name: Option<String>,
        id: Option<String>,
        destination: String,
    },
    Totp(TotpCommand),
    Status,
    Stop,
    Server(ServerCommand),
    Locker(LockerCommand),
    Quorum(QuorumCommand),
    Quarantine(QuarantineCommand),
    /// `organisation …` (`docs/api-locale.md` § 27.5, ADR 0086).
    Org(OrgCommand),
    DeviceRevoke(DeviceRevokeCommand),
    /// `appareil liste`.
    DeviceList,
    DeviceEnrol(DeviceEnrolCommand),
    /// `coffres …` (ADR 0085).
    Vaults(VaultsCommand),
    Update(UpdateCommand),
    /// `--version`: prints the version of `hirzla`, without starting the core.
    Version,
    /// Internal: the clipboard helper process (`__clipboard SECONDS`).
    ClipboardHelper {
        seconds: u64,
    },
}

/// `hirzla totp` (`docs/api-locale.md` § 22.5): one secret, by name or `--id`, and what to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TotpCommand {
    pub name: Option<String>,
    pub id: Option<String>,
    pub action: TotpAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TotpAction {
    /// The current code, or with `next` the code of the next time step.
    Code { stdout: bool, next: bool },
    /// Add or replace the TOTP of the secret.
    Set,
    /// Remove the TOTP of the secret.
    Clear,
    /// Create a TOTP secret named `name`.
    Create {
        username: Option<String>,
        locker: Option<String>,
        tags: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub socket: Option<OsString>,
    pub core: Option<PathBuf>,
    pub vault: Option<PathBuf>,
    /// `--coffre ALIAS` or `HIRZLA_COFFRE`: the registered vault the command is for.
    pub vault_alias: Option<String>,
    pub command: Command,
}

fn text(v: OsString, what: &str) -> Result<String, String> {
    v.into_string()
        .map_err(|_| format!("{what} : texte non valide (UTF-8 attendu)."))
}

/// Options of `gen`.
const GEN_OPTIONS: &[&str] = &[
    "--stdout",
    "--mode",
    "--profil",
    "--sans-minuscules",
    "--sans-majuscules",
    "--sans-chiffres",
    "--sans-symboles",
    "--min",
    "--symboles",
    "--exclure",
    "--sans-ambigus",
    "--memes-touches",
    "--sans-repetition",
    "--lettre-en-tete",
    "--sans-suite",
    "--separateur",
    "--majuscule",
    "--chiffres",
    "--modele",
];

/// Settings of `gen` from its size, its flags and its valued options. An option that
/// does not belong to the mode is refused here; bounds are checked by the core.
fn gen_spec(
    size: Option<u32>,
    has: &dyn Fn(&str) -> bool,
    values: &[(&str, String)],
) -> Result<Spec, String> {
    let value = |name: &str| {
        values
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    };
    let given = |name: &str| has(name) || value(name).is_some();
    // Everything but `--stdout`, to tell which options a mode may not take.
    let settings = &GEN_OPTIONS[1..];
    let only = |mode: &str, allowed: &[&str]| -> Result<(), String> {
        match settings
            .iter()
            .find(|o| given(o) && !allowed.contains(o) && **o != "--mode")
        {
            Some(o) => Err(format!("{o} ne s'applique pas à « {mode} ».")),
            None => Ok(()),
        }
    };

    if let Some(id) = value("--profil") {
        only("--profil", &["--profil"])?;
        if size.is_some() || given("--mode") {
            return Err("--profil fixe tous les réglages : ni TAILLE ni --mode.".into());
        }
        return Profile::from_id(id).map(Profile::spec).ok_or_else(|| {
            format!(
                "--profil : profil inconnu. Profils : {}.",
                Profile::ALL.map(Profile::id).join(", ")
            )
        });
    }

    let mut rule_mask = 0;
    for (flag, bit) in [
        ("--sans-ambigus", rules::NO_AMBIGUOUS),
        ("--memes-touches", rules::SAME_KEYS),
        ("--sans-repetition", rules::NO_REPEAT),
        ("--lettre-en-tete", rules::START_LETTER),
        ("--sans-suite", rules::NO_SEQUENCE),
    ] {
        if has(flag) {
            rule_mask |= bit;
        }
    }
    let digits = value("--chiffres")
        .map(|v| number(v, "--chiffres"))
        .transpose()?
        .unwrap_or(0);
    let mode = match value("--mode") {
        Some(m) => m,
        None if given("--modele") => "modele",
        None => "caracteres",
    };
    match mode {
        "caracteres" => {
            only(
                mode,
                &[
                    "--sans-minuscules",
                    "--sans-majuscules",
                    "--sans-chiffres",
                    "--sans-symboles",
                    "--min",
                    "--symboles",
                    "--exclure",
                    "--sans-ambigus",
                    "--memes-touches",
                    "--sans-repetition",
                    "--lettre-en-tete",
                ],
            )?;
            let families = [
                ("--sans-minuscules", classes::LOWER),
                ("--sans-majuscules", classes::UPPER),
                ("--sans-chiffres", classes::DIGITS),
                ("--sans-symboles", classes::SYMBOLS),
            ];
            let mut mask = classes::ALL;
            for (flag, bit) in families {
                if has(flag) {
                    mask &= !bit;
                }
            }
            let minimums = match value("--min") {
                // One of each chosen family, as before.
                None => families.map(|(_, bit)| u8::from(mask & bit != 0)),
                Some(v) => {
                    let parts: Vec<&str> = v.split(',').collect();
                    let parts: [&str; 4] = parts.try_into().map_err(|_| {
                        "--min : quatre nombres attendus, MIN,MAJ,CHIFFRES,SYMBOLES.".to_owned()
                    })?;
                    let mut minimums = [0u8; 4];
                    for (slot, part) in minimums.iter_mut().zip(parts) {
                        *slot = number(part, "--min")?;
                    }
                    minimums
                }
            };
            Ok(Spec::Characters {
                length: size.unwrap_or(24),
                classes: mask,
                minimums,
                symbols: value("--symboles").map(str::to_owned),
                excluded: value("--exclure").unwrap_or_default().to_owned(),
                rules: rule_mask,
            })
        }
        "phrase" => {
            only(mode, &["--separateur", "--majuscule", "--chiffres"])?;
            let mut separator = value("--separateur").unwrap_or("-").chars();
            let (Some(separator), None) = (separator.next(), separator.next()) else {
                return Err("--separateur : un seul caractère attendu.".into());
            };
            Ok(Spec::Passphrase {
                words: size.unwrap_or(6),
                separator,
                capitalize: has("--majuscule"),
                digits,
            })
        }
        "prononcable" => {
            only(mode, &["--majuscule", "--chiffres", "--sans-ambigus"])?;
            Ok(Spec::Pronounceable {
                syllables: size.unwrap_or(9),
                capitalize: has("--majuscule"),
                digits,
                rules: rule_mask,
            })
        }
        "pin" => {
            only(mode, &["--sans-repetition", "--sans-suite"])?;
            Ok(Spec::Pin {
                length: size.unwrap_or(6),
                rules: rule_mask,
            })
        }
        "modele" => {
            only(
                mode,
                &[
                    "--modele",
                    "--symboles",
                    "--exclure",
                    "--sans-ambigus",
                    "--memes-touches",
                    "--sans-repetition",
                ],
            )?;
            if size.is_some() {
                return Err("le mode « modele » ne prend pas de TAILLE.".into());
            }
            Ok(Spec::Template {
                template: value("--modele")
                    .ok_or_else(|| "--modele MODELE attendu.".to_owned())?
                    .to_owned(),
                symbols: value("--symboles").map(str::to_owned),
                excluded: value("--exclure").unwrap_or_default().to_owned(),
                rules: rule_mask,
            })
        }
        _ => Err("--mode : caracteres, phrase, prononcable, pin ou modele.".into()),
    }
}

fn number<T: std::str::FromStr>(v: &str, what: &str) -> Result<T, String> {
    v.parse().map_err(|_| format!("{what} : nombre attendu."))
}

pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Args, String> {
    parse_with(args, &|name| std::env::var_os(name))
}

/// [`parse`] with the environment given: `HIRZLA_SOCKET`, `HIRZLA_VAULT` and `HIRZLA_COFFRE`
/// are read through `env`.
fn parse_with(
    args: impl IntoIterator<Item = OsString>,
    env: &dyn Fn(&str) -> Option<OsString>,
) -> Result<Args, String> {
    let mut it = args.into_iter().peekable();
    let mut socket = env("HIRZLA_SOCKET");
    let mut core = None;
    let mut vault = env("HIRZLA_VAULT").map(PathBuf::from);
    // An empty variable is no choice; an alias that is not UTF-8 names no vault.
    let env_alias = match env("HIRZLA_COFFRE").filter(|v| !v.is_empty()) {
        Some(v) => Some(text(v, "HIRZLA_COFFRE")?),
        None => None,
    };
    let mut vault_alias: Option<String> = None;
    let command = loop {
        let Some(arg) = it.next() else {
            return Err(USAGE.to_owned());
        };
        let arg = text(arg, "argument")?;
        let mut value = |name: &str| {
            it.next()
                .ok_or_else(|| format!("{name} attend une valeur."))
        };
        match arg.as_str() {
            "--socket" => socket = Some(value("--socket")?),
            "--core" => core = Some(PathBuf::from(value("--core")?)),
            "--vault" => vault = Some(PathBuf::from(value("--vault")?)),
            "--coffre" => vault_alias = Some(text(value("--coffre")?, "--coffre")?),
            "-h" | "--help" | "help" => return Err(USAGE.to_owned()),
            "-V" | "--version" => {
                return Ok(Args {
                    socket,
                    core,
                    vault,
                    vault_alias: None,
                    command: Command::Version,
                })
            }
            _ if arg.starts_with('-') => return Err(format!("option inconnue : {arg}\n\n{USAGE}")),
            _ => break arg,
        }
    };

    let mut positional: Vec<String> = Vec::new();
    let mut flags: Vec<(String, Option<String>)> = Vec::new();
    // Options that take a value; `--generer` takes an optional one.
    let with_value = [
        "--champ",
        "--id",
        "--identifiant",
        "--url",
        "--tag",
        "--retirer-url",
        "--retirer-tag",
        "--kdf-memory",
        "--kdf-passes",
        "--kdf-lanes",
        "--version",
        "--verrouillage",
        "--presse-papiers",
        "--veille",
        "--session",
        "--casier",
        "--sortie",
        "--ac",
        "--empreinte",
        "--repertoire",
        "--cle-editeur",
        "--hote",
        "--port",
        "--domaine",
        "--cle",
        "--rebond",
        "--titre",
        "--effacer",
        "--publique",
        "--echeance",
        "--mode",
        "--profil",
        "--min",
        "--symboles",
        "--exclure",
        "--separateur",
        "--chiffres",
        "--modele",
        "--nom",
        "--fichier-cle",
    ];
    while let Some(arg) = it.next() {
        let arg = text(arg, "argument")?;
        if arg == "--generer" {
            let next_is_number = it
                .peek()
                .and_then(|n| n.to_str())
                .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
            let v = if next_is_number {
                it.next().map(|v| text(v, "--generer")).transpose()?
            } else {
                None
            };
            flags.push((arg, v));
        } else if with_value.contains(&arg.as_str()) {
            let v = it
                .next()
                .ok_or_else(|| format!("{arg} attend une valeur."))?;
            flags.push((arg.clone(), Some(text(v, &arg)?)));
        } else if arg.starts_with("--") {
            flags.push((arg, None));
        } else {
            positional.push(arg);
        }
    }

    let allowed: &[&str] = match command.as_str() {
        "init" => &["--kdf-memory", "--kdf-passes", "--kdf-lanes"],
        "ls" => &["--corbeille"],
        "unlock" => &["--materiel"],
        "methods" => &[ACCEPT_CLASSICAL_FLAG, WITHOUT_RECOVERY_FLAG],
        "get" => &["--champ", "--id", "--stdout"],
        "set" => &[
            "--identifiant",
            "--url",
            "--tag",
            "--retirer-url",
            "--retirer-tag",
            "--note",
            "--generer",
            "--casier",
        ],
        "connexion" => &[
            "--hote",
            "--port",
            "--identifiant",
            "--domaine",
            "--cle",
            "--rebond",
            "--empreinte",
            "--mot-de-passe",
            "--casier",
            "--tag",
            "--id",
            "--titre",
            "--effacer",
        ],
        "dossier" => &["--casier", "--oui"],
        "mv" => &["--id"],
        "cle-ssh" => &[
            "--publique",
            "--identifiant",
            "--phrase",
            "--casier",
            "--tag",
        ],
        "serveur" => &["--sortie", "--ac", "--empreinte"],
        "casier" => &["--empreinte", "--mot-de-passe", "--nom"],
        "appareil" => &["--oui"],
        "organisation" => &["--echeance"],
        "coffres" => &["--defaut", "--kdf-memory", "--kdf-passes", "--kdf-lanes"],
        "mise-a-jour" => &["--repertoire", "--cle-editeur"],
        "rm" => &["--purger", "--id"],
        "totp" => &[
            "--id",
            "--stdout",
            "--suivant",
            "--definir",
            "--retirer",
            "--creer",
            "--identifiant",
            "--casier",
            "--tag",
        ],
        "history" => &["--id", "--version", "--champ", "--stdout"],
        "restore" => &["--id", "--version"],
        "import-kdbx" => &["--fichier-cle"],
        "settings" => &[
            "--verrouillage",
            "--presse-papiers",
            "--veille",
            "--session",
        ],
        "gen" => GEN_OPTIONS,
        _ => &[],
    };
    if let Some((f, _)) = flags.iter().find(|(f, _)| !allowed.contains(&f.as_str())) {
        return Err(format!("option inconnue pour « {command} » : {f}"));
    }
    let has = |name: &str| flags.iter().any(|(f, _)| f == name);
    let one = |name: &str| -> Result<Option<String>, String> {
        let mut values = flags
            .iter()
            .filter(|(f, _)| f == name)
            .filter_map(|(_, v)| v.clone());
        let first = values.next();
        if values.next().is_some() {
            return Err(format!("{name} ne peut être donné qu'une fois."));
        }
        Ok(first)
    };
    let all = |name: &str| -> Vec<String> {
        flags
            .iter()
            .filter(|(f, _)| f == name)
            .filter_map(|(_, v)| v.clone())
            .collect()
    };
    let max_positional = |n: usize| -> Result<(), String> {
        if positional.len() > n {
            Err(format!("trop d'arguments pour « {command} ».\n\n{USAGE}"))
        } else {
            Ok(())
        }
    };

    // The explicit derivation cost of a vault to create (`init`, `coffres creer`).
    let kdf_cost = || -> Result<Option<(u32, u32, u32)>, String> {
        let m = one("--kdf-memory")?;
        let t = one("--kdf-passes")?;
        let p = one("--kdf-lanes")?;
        match (m, t, p) {
            (None, None, None) => Ok(None),
            (Some(m), Some(t), p) => Ok(Some((
                number(&m, "--kdf-memory")?,
                number(&t, "--kdf-passes")?,
                p.map(|p| number(&p, "--kdf-lanes"))
                    .transpose()?
                    .unwrap_or(1),
            ))),
            _ => Err("--kdf-memory et --kdf-passes vont ensemble.".to_owned()),
        }
    };

    let command = match command.as_str() {
        "init" => {
            max_positional(0)?;
            Command::Init { kdf: kdf_cost()? }
        }
        "unlock" if has("--materiel") => {
            max_positional(1)?;
            Command::UnlockHardware {
                rank: positional
                    .first()
                    .map(|r| number::<u8>(r, "RANG"))
                    .transpose()?,
            }
        }
        "unlock" => {
            max_positional(0)?;
            Command::Unlock
        }
        "methods" => {
            let usage =
                "« methods » attend rien, add hello|touchid|fido2, remove RANG, bind ou unbind.";
            if has(WITHOUT_RECOVERY_FLAG) && positional.first().map(String::as_str) != Some("bind")
            {
                return Err(format!("{WITHOUT_RECOVERY_FLAG} va avec « methods bind »."));
            }
            Command::Methods(match positional.as_slice() {
                [a, k] if a == "add" => MethodsCommand::Add {
                    kind: kind_from_name(k).ok_or_else(|| usage.to_owned())?,
                    accept_classical_risk: has(ACCEPT_CLASSICAL_FLAG),
                },
                _ if has(ACCEPT_CLASSICAL_FLAG) => {
                    return Err(format!("{ACCEPT_CLASSICAL_FLAG} va avec « methods add »."))
                }
                [] => MethodsCommand::List,
                [a, r] if a == "remove" => MethodsCommand::Remove {
                    rank: number(r, "RANG")?,
                },
                [a] if a == "bind" => MethodsCommand::Bind {
                    without_recovery: has(WITHOUT_RECOVERY_FLAG),
                },
                [a] if a == "unbind" => MethodsCommand::Unbind,
                _ => return Err(usage.to_owned()),
            })
        }
        "lock" => {
            max_positional(0)?;
            Command::Lock
        }
        "status" => {
            max_positional(0)?;
            Command::Status
        }
        "stop" => {
            max_positional(0)?;
            Command::Stop
        }
        "ls" => {
            max_positional(1)?;
            Command::Ls {
                query: positional.first().cloned(),
                trash: has("--corbeille"),
            }
        }
        "history" | "restore" => {
            max_positional(1)?;
            let name = positional.first().cloned();
            let id = one("--id")?;
            if name.is_some() == id.is_some() {
                return Err(format!(
                    "« {command} » attend un NOM ou --id ID, l'un des deux."
                ));
            }
            let version = one("--version")?
                .map(|v| number::<usize>(&v, "--version"))
                .transpose()?;
            if version == Some(0) {
                return Err("--version : les versions sont numérotées à partir de 1.".into());
            }
            if command == "history" {
                let field = one("--champ")?;
                if field.is_some() != version.is_some() {
                    return Err("--version et --champ vont ensemble avec « history ».".into());
                }
                Command::History {
                    name,
                    id,
                    version,
                    field,
                    stdout: has("--stdout"),
                }
            } else {
                Command::Restore { name, id, version }
            }
        }
        "import-kdbx" => {
            max_positional(1)?;
            let file = positional.first().cloned().ok_or_else(|| {
                "« import-kdbx » attend le FICHIER de la base KeePass.".to_owned()
            })?;
            Command::ImportKdbx {
                file: PathBuf::from(file),
                key_file: one("--fichier-cle")?.map(PathBuf::from),
            }
        }
        "passwd" => {
            max_positional(0)?;
            Command::Passwd
        }
        "settings" => {
            max_positional(0)?;
            Command::Settings(SettingsChange {
                auto_lock_s: one("--verrouillage")?
                    .map(|v| number(&v, "--verrouillage"))
                    .transpose()?,
                clipboard_clear_s: one("--presse-papiers")?
                    .map(|v| number(&v, "--presse-papiers"))
                    .transpose()?,
                lock_on_sleep: one("--veille")?,
                lock_on_session_lock: one("--session")?,
            })
        }
        "recovery" => {
            let usage = "« recovery » attend status, create T N DOSSIER, unlock PART… ou remove.";
            let (action, rest) = positional.split_first().ok_or_else(|| usage.to_owned())?;
            Command::Recovery(match (action.as_str(), rest) {
                ("status", []) => Recovery::Status,
                ("remove", []) => Recovery::Remove,
                ("create", [t, n, dir]) => Recovery::Create {
                    threshold: number(t, "T")?,
                    count: number(n, "N")?,
                    dir: PathBuf::from(dir),
                },
                ("unlock", files) if !files.is_empty() => Recovery::Unlock {
                    files: files.iter().map(PathBuf::from).collect(),
                },
                _ => return Err(usage.to_owned()),
            })
        }
        "get" | "rm" => {
            max_positional(1)?;
            let name = positional.first().cloned();
            let id = one("--id")?;
            if name.is_some() == id.is_some() {
                return Err(format!(
                    "« {command} » attend un NOM ou --id ID, l'un des deux."
                ));
            }
            if command == "get" {
                Command::Get {
                    name,
                    id,
                    field: one("--champ")?,
                    stdout: has("--stdout"),
                }
            } else {
                Command::Rm {
                    name,
                    id,
                    purge: has("--purger"),
                }
            }
        }
        "totp" => {
            max_positional(1)?;
            let name = positional.first().cloned();
            let id = one("--id")?;
            let actions = ["--definir", "--retirer", "--creer"]
                .iter()
                .filter(|a| has(a))
                .count();
            if actions > 1 {
                return Err(
                    "« totp » prend une seule action : --definir, --retirer ou --creer.".into(),
                );
            }
            let creating = has("--creer");
            if creating && (name.is_none() || id.is_some()) {
                return Err("« totp --creer » attend le NOM du nouveau secret, sans --id.".into());
            }
            if !creating && name.is_some() == id.is_some() {
                return Err("« totp » attend un NOM ou --id ID, l'un des deux.".into());
            }
            let code_only = ["--stdout", "--suivant"];
            let create_only = ["--identifiant", "--casier", "--tag"];
            if actions > 0 && code_only.iter().any(|f| has(f)) {
                return Err("--stdout et --suivant ne valent que pour copier un code.".into());
            }
            if !creating && create_only.iter().any(|f| has(f)) {
                return Err("--identifiant, --casier et --tag ne valent qu'avec --creer.".into());
            }
            let action = if creating {
                TotpAction::Create {
                    username: one("--identifiant")?,
                    locker: one("--casier")?,
                    tags: all("--tag"),
                }
            } else if has("--definir") {
                TotpAction::Set
            } else if has("--retirer") {
                TotpAction::Clear
            } else {
                TotpAction::Code {
                    stdout: has("--stdout"),
                    next: has("--suivant"),
                }
            };
            Command::Totp(TotpCommand { name, id, action })
        }
        "set" => {
            max_positional(1)?;
            let name = positional
                .first()
                .cloned()
                .ok_or_else(|| "« set » attend le NOM du secret.".to_owned())?;
            let generate = if has("--generer") {
                Some(
                    one("--generer")?
                        .map(|v| number(&v, "--generer"))
                        .transpose()?
                        .unwrap_or(24),
                )
            } else {
                None
            };
            Command::Set {
                name,
                username: one("--identifiant")?,
                urls: all("--url"),
                tags: all("--tag"),
                remove_urls: all("--retirer-url"),
                remove_tags: all("--retirer-tag"),
                note: has("--note"),
                generate,
                locker: one("--casier")?,
            }
        }
        "connexion" => {
            let sub = positional.first().map(String::as_str).unwrap_or_default();
            max_positional(2)?;
            let only = |names: &[&str]| -> Result<(), String> {
                match flags.iter().find(|(f, _)| !names.contains(&f.as_str())) {
                    Some((f, _)) => Err(format!("option inconnue pour « connexion {sub} » : {f}")),
                    None => Ok(()),
                }
            };
            let options = || -> Result<ConnectionOptions, String> {
                let port = one("--port")?
                    .map(|p| number::<u16>(&p, "--port"))
                    .transpose()?;
                if port == Some(0) {
                    return Err("--port : de 1 à 65535.".to_owned());
                }
                Ok(ConnectionOptions {
                    host: one("--hote")?,
                    port,
                    username: one("--identifiant")?,
                    domain: one("--domaine")?,
                    key: one("--cle")?,
                    jump: one("--rebond")?,
                    host_key: one("--empreinte")?,
                    password: has("--mot-de-passe"),
                })
            };
            let name = positional.get(1).cloned();
            let sub_command = match sub {
                "ssh" | "rdp" => {
                    let rdp = sub == "rdp";
                    if rdp {
                        only(&[
                            "--hote",
                            "--port",
                            "--identifiant",
                            "--domaine",
                            "--rebond",
                            "--empreinte",
                            "--mot-de-passe",
                            "--casier",
                            "--tag",
                        ])?;
                    } else {
                        only(&[
                            "--hote",
                            "--port",
                            "--identifiant",
                            "--cle",
                            "--rebond",
                            "--empreinte",
                            "--mot-de-passe",
                            "--casier",
                            "--tag",
                        ])?;
                    }
                    let options = options()?;
                    if options.host.is_none() {
                        return Err(format!("« connexion {sub} » attend --hote H."));
                    }
                    ConnectionCommand::Create {
                        rdp,
                        name: name.ok_or_else(|| format!("« connexion {sub} » attend le NOM."))?,
                        options,
                        locker: one("--casier")?,
                        tags: all("--tag"),
                    }
                }
                "voir" => {
                    only(&["--id"])?;
                    let id = one("--id")?;
                    if name.is_some() == id.is_some() {
                        return Err(
                            "« connexion voir » attend un NOM ou --id ID, l'un des deux.".into(),
                        );
                    }
                    ConnectionCommand::Show { name, id }
                }
                "modifier" => {
                    only(&[
                        "--hote",
                        "--port",
                        "--identifiant",
                        "--domaine",
                        "--cle",
                        "--rebond",
                        "--empreinte",
                        "--mot-de-passe",
                        "--id",
                        "--titre",
                        "--effacer",
                    ])?;
                    let id = one("--id")?;
                    if name.is_some() == id.is_some() {
                        return Err(
                            "« connexion modifier » attend un NOM ou --id ID, l'un des deux."
                                .into(),
                        );
                    }
                    let options = options()?;
                    let title = one("--titre")?;
                    let clear = all("--effacer");
                    if options == ConnectionOptions::default()
                        && title.is_none()
                        && clear.is_empty()
                    {
                        return Err("« connexion modifier » : rien à modifier.".into());
                    }
                    ConnectionCommand::Update {
                        name,
                        id,
                        options,
                        title,
                        clear,
                    }
                }
                _ => {
                    return Err(format!(
                        "sous-commande de « connexion » inconnue.\n\n{USAGE}"
                    ))
                }
            };
            Command::Connection(sub_command)
        }
        "dossier" => {
            max_positional(3)?;
            let sub = positional.first().map(String::as_str).unwrap_or_default();
            let arg = |i: usize, what: &str| -> Result<String, String> {
                positional
                    .get(i)
                    .cloned()
                    .ok_or_else(|| format!("« dossier {sub} » attend {what}."))
            };
            let at_most = |n: usize| -> Result<(), String> {
                if positional.len() > n {
                    Err(format!("trop d'arguments pour « dossier {sub} »."))
                } else {
                    Ok(())
                }
            };
            if has("--oui") && sub != "supprimer" {
                return Err(format!("option inconnue pour « dossier {sub} » : --oui"));
            }
            let locker = one("--casier")?;
            Command::Folder(match sub {
                "liste" => {
                    at_most(1)?;
                    FolderCommand::List { locker }
                }
                "creer" => {
                    at_most(2)?;
                    FolderCommand::Create {
                        path: arg(1, "un CHEMIN")?,
                        locker,
                    }
                }
                "renommer" => FolderCommand::Rename {
                    path: arg(1, "un CHEMIN et un NOM")?,
                    name: arg(2, "un CHEMIN et un NOM")?,
                    locker,
                },
                "deplacer" => FolderCommand::Move {
                    path: arg(1, "un CHEMIN et une DESTINATION")?,
                    destination: arg(2, "un CHEMIN et une DESTINATION")?,
                    locker,
                },
                "supprimer" => {
                    at_most(2)?;
                    FolderCommand::Delete {
                        path: arg(1, "un CHEMIN")?,
                        locker,
                        yes: has("--oui"),
                    }
                }
                _ => return Err(format!("sous-commande de « dossier » inconnue.\n\n{USAGE}")),
            })
        }
        "mv" => {
            max_positional(2)?;
            let id = one("--id")?;
            let (name, destination) = match (positional.as_slice(), &id) {
                ([name, destination], None) => (Some(name.clone()), destination.clone()),
                ([destination], Some(_)) => (None, destination.clone()),
                _ => return Err("« mv » attend NOM DESTINATION, ou --id ID DESTINATION.".into()),
            };
            Command::Mv {
                name,
                id,
                destination,
            }
        }
        "cle-ssh" => {
            max_positional(3)?;
            let usage = "« cle-ssh » attend ajouter NOM FICHIER.";
            match (
                positional.first().map(String::as_str),
                positional.get(1),
                positional.get(2),
            ) {
                (Some("ajouter"), Some(name), Some(file)) => Command::SshKeyAdd(SshKeyAdd {
                    name: name.clone(),
                    file: PathBuf::from(file),
                    public: one("--publique")?.map(PathBuf::from),
                    username: one("--identifiant")?,
                    passphrase: has("--phrase"),
                    locker: one("--casier")?,
                    tags: all("--tag"),
                }),
                _ => return Err(usage.to_owned()),
            }
        }
        "serveur" => {
            let sub = positional.first().map(String::as_str).unwrap_or_default();
            let arg = |i: usize, what: &str| -> Result<String, String> {
                positional
                    .get(i)
                    .cloned()
                    .ok_or_else(|| format!("« serveur {sub} » attend {what}."))
            };
            let only = |names: &[&str]| -> Result<(), String> {
                match flags.iter().find(|(f, _)| !names.contains(&f.as_str())) {
                    Some((f, _)) => Err(format!("option inconnue pour « serveur {sub} » : {f}")),
                    None => Ok(()),
                }
            };
            let sub_command = match sub {
                "identite" => {
                    max_positional(1)?;
                    only(&["--sortie"])?;
                    ServerCommand::Identity {
                        output: one("--sortie")?.map(PathBuf::from),
                    }
                }
                "rejoindre" if !has("--ac") => {
                    max_positional(2)?;
                    only(&[])?;
                    let link = arg(1, "le LIEN d'invitation, ou l'ADRESSE et --ac PEM")?;
                    if !link.starts_with('@') && !link.starts_with("hirzla-invitation:") {
                        return Err("« serveur rejoindre » attend un lien hirzla-invitation:…, \
                             @FICHIER, ou une ADRESSE avec --ac PEM."
                            .to_owned());
                    }
                    ServerCommand::JoinLink { link }
                }
                "rejoindre" => {
                    max_positional(2)?;
                    only(&["--ac", "--empreinte"])?;
                    ServerCommand::Join {
                        url: arg(1, "l'ADRESSE du serveur")?,
                        ca: one("--ac")?
                            .map(PathBuf::from)
                            .ok_or_else(|| "« serveur rejoindre » attend --ac PEM.".to_owned())?,
                        fingerprint: one("--empreinte")?,
                    }
                }
                "confirmer" => {
                    max_positional(2)?;
                    only(&[])?;
                    ServerCommand::Confirm {
                        fingerprint: arg(1, "l'EMPREINTE du serveur")?,
                    }
                }
                "etat" => {
                    max_positional(1)?;
                    only(&[])?;
                    ServerCommand::Status
                }
                "sync" => {
                    max_positional(1)?;
                    only(&[])?;
                    ServerCommand::Sync
                }
                "invitation" => {
                    max_positional(1)?;
                    only(&[])?;
                    ServerCommand::Invitation
                }
                "nom" => {
                    max_positional(2)?;
                    only(&[])?;
                    ServerCommand::Name {
                        name: arg(1, "le NOM à afficher (\"\" pour le retirer)")?,
                    }
                }
                "chercher" => {
                    max_positional(2)?;
                    only(&[])?;
                    ServerCommand::Search {
                        text: arg(1, "le TEXTE à chercher")?,
                    }
                }
                "verifier" => {
                    max_positional(3)?;
                    only(&[])?;
                    ServerCommand::Verify {
                        member: arg(1, "le MEMBRE et son EMPREINTE")?,
                        fingerprint: arg(2, "le MEMBRE et son EMPREINTE")?,
                    }
                }
                _ => return Err(format!("sous-commande de « serveur » inconnue.\n\n{USAGE}")),
            };
            Command::Server(sub_command)
        }
        "casier" => {
            let sub = positional.first().map(String::as_str).unwrap_or_default();
            let arg = |i: usize, what: &str| -> Result<String, String> {
                positional
                    .get(i)
                    .cloned()
                    .ok_or_else(|| format!("« casier {sub} » attend {what}."))
            };
            for (option, owner) in [
                ("--empreinte", "ajouter"),
                ("--mot-de-passe", "exporter"),
                ("--nom", "importer"),
            ] {
                if sub != owner && has(option) {
                    return Err(format!("option inconnue pour « casier {sub} » : {option}"));
                }
            }
            let sub_command = match sub {
                "creer" => {
                    max_positional(2)?;
                    LockerCommand::Create {
                        name: arg(1, "le NOM du casier")?,
                    }
                }
                "membres" => {
                    max_positional(2)?;
                    LockerCommand::Members {
                        locker: arg(1, "le CASIER")?,
                    }
                }
                "ajouter" => {
                    max_positional(4)?;
                    LockerCommand::Add {
                        locker: arg(1, "le CASIER, le MEMBRE et le ROLE")?,
                        member: arg(2, "le CASIER, le MEMBRE et le ROLE")?,
                        role: arg(3, "le CASIER, le MEMBRE et le ROLE")?,
                        fingerprint: one("--empreinte")?,
                    }
                }
                "retirer" => {
                    max_positional(3)?;
                    LockerCommand::Remove {
                        locker: arg(1, "le CASIER et le MEMBRE")?,
                        member: arg(2, "le CASIER et le MEMBRE")?,
                    }
                }
                "exporter" => {
                    max_positional(3)?;
                    LockerCommand::Export {
                        locker: arg(1, "le CASIER et le FICHIER")?,
                        file: PathBuf::from(arg(2, "le CASIER et le FICHIER")?),
                        choose_password: has("--mot-de-passe"),
                    }
                }
                "importer" => {
                    max_positional(2)?;
                    LockerCommand::Import {
                        file: PathBuf::from(arg(1, "le FICHIER")?),
                        name: one("--nom")?,
                    }
                }
                _ => return Err(format!("sous-commande de « casier » inconnue.\n\n{USAGE}")),
            };
            Command::Locker(sub_command)
        }
        "accord" => {
            let sub = positional.first().map(String::as_str).unwrap_or_default();
            let arg = |i: usize, what: &str| -> Result<String, String> {
                positional
                    .get(i)
                    .cloned()
                    .ok_or_else(|| format!("« accord {sub} » attend {what}."))
            };
            let sub_command = match sub {
                "preparer" => {
                    let locker = arg(1, "le CASIER et l'action")?;
                    let what =
                        match positional.get(2).map(String::as_str) {
                            Some("retrait") => {
                                max_positional(4)?;
                                QuorumWhat::Removal {
                                    member: arg(3, "le MEMBRE")?,
                                }
                            }
                            Some("role") => {
                                max_positional(5)?;
                                QuorumWhat::RoleChange {
                                    member: arg(3, "le MEMBRE et le ROLE")?,
                                    role: arg(4, "le MEMBRE et le ROLE")?,
                                }
                            }
                            Some("quorum") => {
                                max_positional(4)?;
                                QuorumWhat::Policy {
                                    quorum: number(&arg(3, "le quorum N")?, "quorum")?,
                                }
                            }
                            _ => return Err(
                                "« accord preparer » attend : retrait MEMBRE, role MEMBRE ROLE \
                                 ou quorum N."
                                    .to_owned(),
                            ),
                        };
                    QuorumCommand::Prepare { locker, what }
                }
                "voir" => {
                    max_positional(2)?;
                    QuorumCommand::Inspect {
                        offer: arg(1, "la DEMANDE")?,
                    }
                }
                "signer" => {
                    max_positional(2)?;
                    QuorumCommand::Approve {
                        offer: arg(1, "la DEMANDE")?,
                    }
                }
                "ajouter" => {
                    max_positional(2)?;
                    QuorumCommand::Collect {
                        token: arg(1, "l'ACCORD")?,
                    }
                }
                "liste" => {
                    max_positional(2)?;
                    QuorumCommand::List {
                        locker: positional.get(1).cloned(),
                    }
                }
                "appliquer" => {
                    max_positional(2)?;
                    QuorumCommand::Apply {
                        request: arg(1, "l'ID de la demande")?,
                    }
                }
                "annuler" => {
                    max_positional(2)?;
                    QuorumCommand::Cancel {
                        request: arg(1, "l'ID de la demande")?,
                    }
                }
                "envoyer" => {
                    max_positional(2)?;
                    QuorumCommand::Send {
                        request: arg(1, "l'ID de la demande")?,
                    }
                }
                "recues" | "reçues" => {
                    max_positional(1)?;
                    QuorumCommand::Inbox
                }
                "repondre" | "répondre" => {
                    max_positional(3)?;
                    let request = arg(1, "l'ID de la demande et accepter ou refuser")?;
                    let accept = match arg(2, "accepter ou refuser")?.as_str() {
                        "accepter" => true,
                        "refuser" => false,
                        _ => {
                            return Err("« accord repondre » attend accepter ou refuser.".to_owned())
                        }
                    };
                    QuorumCommand::Respond { request, accept }
                }
                _ => return Err(format!("sous-commande de « accord » inconnue.\n\n{USAGE}")),
            };
            Command::Quorum(sub_command)
        }
        "quarantaine" => {
            let locker = positional
                .first()
                .cloned()
                .ok_or_else(|| "« quarantaine » attend le CASIER.".to_owned())?;
            let decide = match positional.get(1).map(String::as_str) {
                None => None,
                Some(verb @ ("accepter" | "rejeter")) => {
                    let ops: Vec<String> = positional[2..].to_vec();
                    if ops.is_empty() {
                        return Err(format!(
                            "« quarantaine CASIER {verb} » attend une OP au moins."
                        ));
                    }
                    Some((verb == "accepter", ops))
                }
                Some(_) => {
                    return Err(
                        "« quarantaine CASIER » attend accepter OP… ou rejeter OP….".to_owned()
                    )
                }
            };
            Command::Quarantine(QuarantineCommand { locker, decide })
        }
        "organisation" => {
            let sub = positional.first().map(String::as_str).unwrap_or_default();
            let arg = |i: usize, what: &str| -> Result<String, String> {
                positional
                    .get(i)
                    .cloned()
                    .ok_or_else(|| format!("« organisation {sub} » attend {what}."))
            };
            if sub != "type" && has("--echeance") {
                return Err(format!(
                    "option inconnue pour « organisation {sub} » : --echeance"
                ));
            }
            let sub_command = match sub {
                "politique" => {
                    max_positional(1)?;
                    OrgCommand::Policy
                }
                "creer-politique" => {
                    max_positional(1)?;
                    OrgCommand::CreatePolicyLocker
                }
                "confirmer" => {
                    max_positional(2)?;
                    OrgCommand::Confirm {
                        fingerprint: arg(1, "l'EMPREINTE du casier de politique")?,
                    }
                }
                "comptes" => {
                    max_positional(1)?;
                    OrgCommand::Accounts
                }
                "type" => {
                    max_positional(3)?;
                    OrgCommand::Kind {
                        member: arg(1, "le MEMBRE et son TYPE")?,
                        kind: arg(2, "le MEMBRE et son TYPE")?,
                        deadline: one("--echeance")?,
                    }
                }
                "proposer" => {
                    max_positional(2)?;
                    OrgCommand::Propose {
                        file: PathBuf::from(arg(1, "le FICHIER des règles")?),
                    }
                }
                _ => {
                    return Err(format!(
                        "sous-commande de « organisation » inconnue.\n\n{USAGE}"
                    ))
                }
            };
            Command::Org(sub_command)
        }
        "appareil" => {
            max_positional(2)?;
            match positional.first().map(String::as_str) {
                Some("liste") => {
                    if positional.len() > 1 {
                        return Err("« appareil liste » ne prend pas d'argument.".to_owned());
                    }
                    Command::DeviceList
                }
                Some("revoquer") => Command::DeviceRevoke(DeviceRevokeCommand {
                    device: positional.get(1).cloned().ok_or_else(|| {
                        "« appareil revoquer » attend l'identifiant de l'APPAREIL.".to_owned()
                    })?,
                    yes: has("--oui"),
                }),
                Some("ajouter") => Command::DeviceEnrol(DeviceEnrolCommand {
                    code: positional.get(1).cloned().ok_or_else(|| {
                        "« appareil ajouter » attend le CODE affiché par l'appareil.".to_owned()
                    })?,
                }),
                _ => {
                    return Err(format!(
                        "sous-commande de « appareil » inconnue.\n\n{USAGE}"
                    ))
                }
            }
        }
        "coffres" => {
            max_positional(4)?;
            let sub = positional.first().map(String::as_str);
            let creates = matches!(sub, Some("creer" | "rejoindre" | "enroler"));
            if has("--defaut") && !(creates || sub == Some("ajouter")) {
                return Err(
                    "--defaut ne s'applique qu'à « coffres ajouter », « creer », « rejoindre » \
                     et « enroler »."
                        .into(),
                );
            }
            if sub != Some("creer")
                && ["--kdf-memory", "--kdf-passes", "--kdf-lanes"]
                    .iter()
                    .any(|f| has(f))
            {
                return Err(
                    "--kdf-memory, --kdf-passes et --kdf-lanes ne s'appliquent qu'à \
                            « coffres creer »."
                        .into(),
                );
            }
            let arg = |n: usize, what: &str| {
                positional
                    .get(n)
                    .cloned()
                    .ok_or_else(|| format!("« coffres {} » attend {what}.", sub.unwrap_or("")))
            };
            let at_most = |n: usize| {
                if positional.len() > n {
                    Err(format!(
                        "trop d'arguments pour « coffres {} ».",
                        sub.unwrap_or("")
                    ))
                } else {
                    Ok(())
                }
            };
            Command::Vaults(match sub {
                None => VaultsCommand::List,
                Some("liste") => {
                    at_most(1)?;
                    VaultsCommand::List
                }
                Some("ajouter") => {
                    at_most(3)?;
                    VaultsCommand::Add {
                        alias: arg(1, "ALIAS FICHIER")?,
                        file: PathBuf::from(arg(2, "ALIAS FICHIER")?),
                        default: has("--defaut"),
                    }
                }
                Some("creer") => {
                    at_most(3)?;
                    VaultsCommand::Create {
                        alias: arg(1, "ALIAS [FICHIER]")?,
                        file: positional.get(2).map(PathBuf::from),
                        default: has("--defaut"),
                        kdf: kdf_cost()?,
                    }
                }
                Some("rejoindre") => VaultsCommand::Join {
                    alias: arg(1, "ALIAS LIEN [FICHIER]")?,
                    link: arg(2, "ALIAS LIEN [FICHIER]")?,
                    file: positional.get(3).map(PathBuf::from),
                    default: has("--defaut"),
                },
                Some("enroler") => VaultsCommand::Enrol {
                    alias: arg(1, "ALIAS LIEN [FICHIER]")?,
                    link: arg(2, "ALIAS LIEN [FICHIER]")?,
                    file: positional.get(3).map(PathBuf::from),
                    default: has("--defaut"),
                },
                Some("renommer") => {
                    at_most(3)?;
                    VaultsCommand::Rename {
                        alias: arg(1, "ALIAS NOUVEL_ALIAS")?,
                        new_alias: arg(2, "ALIAS NOUVEL_ALIAS")?,
                    }
                }
                Some("defaut") => {
                    at_most(2)?;
                    VaultsCommand::Default {
                        alias: arg(1, "l'ALIAS du coffre")?,
                    }
                }
                Some("retirer") => {
                    at_most(2)?;
                    VaultsCommand::Remove {
                        alias: arg(1, "l'ALIAS du coffre")?,
                    }
                }
                Some("supprimer") => {
                    at_most(2)?;
                    VaultsCommand::Erase {
                        alias: arg(1, "l'ALIAS du coffre")?,
                    }
                }
                Some(_) => {
                    return Err(format!("sous-commande de « coffres » inconnue.\n\n{USAGE}"))
                }
            })
        }
        "mise-a-jour" => {
            max_positional(2)?;
            let usage = "« mise-a-jour » attend verifier FICHIER ou appliquer FICHIER.";
            let file = positional
                .get(1)
                .map(PathBuf::from)
                .ok_or_else(|| usage.to_owned())?;
            let key = one("--cle-editeur")?.map(PathBuf::from);
            match positional.first().map(String::as_str) {
                Some("verifier") => {
                    if has("--repertoire") {
                        return Err(
                            "option inconnue pour « mise-a-jour verifier » : --repertoire".into(),
                        );
                    }
                    Command::Update(UpdateCommand::Verify { file, key })
                }
                Some("appliquer") => Command::Update(UpdateCommand::Apply {
                    file,
                    dir: one("--repertoire")?.map(PathBuf::from),
                    key,
                }),
                _ => return Err(usage.to_owned()),
            }
        }
        "gen" => {
            max_positional(1)?;
            let size = positional
                .first()
                .map(|l| number(l, "TAILLE"))
                .transpose()?;
            let mut values = Vec::new();
            for name in GEN_OPTIONS {
                if let Some(v) = one(name)? {
                    values.push((*name, v));
                }
            }
            let spec = gen_spec(size, &|name| has(name), &values)?;
            Command::Gen {
                spec,
                stdout: has("--stdout"),
            }
        }
        "__clipboard" => {
            max_positional(1)?;
            let seconds = positional
                .first()
                .map(|s| number(s, "durée"))
                .transpose()?
                .ok_or_else(|| "durée attendue.".to_owned())?;
            Command::ClipboardHelper { seconds }
        }
        other => return Err(format!("commande inconnue : {other}\n\n{USAGE}")),
    };
    // `--socket` and `--vault` name a core outside the registry (§ 25.5): with them, an
    // alias on the command line would be silently ignored, so it is refused; the alias of
    // the environment only gives way.
    let outside_registry = socket.is_some() || vault.is_some();
    if vault_alias.is_some() && outside_registry {
        return Err(
            "--coffre ne se combine pas avec --socket ni --vault (ni HIRZLA_SOCKET, \
             HIRZLA_VAULT)."
                .into(),
        );
    }
    let vault_alias = vault_alias.or(env_alias.filter(|_| !outside_registry));
    Ok(Args {
        socket,
        core,
        vault,
        vault_alias,
        command,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use super::*;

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
                "u"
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
        for bad in [
            &["dossier"][..],
            &["dossier", "creer"],
            &["dossier", "renommer", "A"],
            &["dossier", "creer", "A", "--oui"],
            &["dossier", "liste", "en-trop"],
            &["dossier", "liste", "--id", "abcd"],
            &["mv", "GitHub"],
            &["mv", "GitHub", "A", "--id", "abcd"],
        ] {
            assert!(p(bad).is_err(), "{bad:?}");
        }
    }
}
