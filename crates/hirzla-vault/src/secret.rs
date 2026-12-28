//! Secret versions (`SecretBody`, § 7.3), locker metadata (`LockerBody`, § 7.4), the field
//! schema of the nine secret types (§ 8), the merge rules (`sync-protocol.md` § 8) and the
//! index entries (§ 10). Types 7 and 8 (SSH and RDP connections) belong to format version 2
//! (§ 8.5, ADR 0067); the `folder` field and the folders of a locker to version 3 (§ 7.5,
//! ADR 0076); the application links of a secret to version 5 (§ 8.3, ADR 0092); its other
//! logins to version 7 (§ 8.3, ADR 0107), and so does type 9 (profile, § 8.6, ADR 0108).

use std::collections::{BTreeMap, BTreeSet};

use zeroize::Zeroizing;

use crate::cbor::{
    self, array_max, boolean, bytes_max, check_sorted, fixed, text_max, uint, uint_in, CborError,
    Fields, Value,
};
use crate::folder::{
    edit_folders, folders_from_value, folders_to_value, merge_folders, FolderEdit, FolderTree,
    Folders,
};
use crate::model::{op_ids_value, Dot, Id16, OpId, Stamp};

/// Type of a secret (§ 8.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SecretType {
    /// Password.
    Password = 1,
    /// SSH key.
    SshKey = 2,
    /// TOTP code.
    Totp = 3,
    /// Passkey.
    Passkey = 4,
    /// Note.
    Note = 5,
    /// File.
    File = 6,
    /// SSH connection (format version 2).
    SshConnection = 7,
    /// RDP connection (format version 2).
    RdpConnection = 8,
    /// Profile: the contact details of a person (format version 7).
    Profile = 9,
}

impl SecretType {
    /// All types.
    pub const ALL: [SecretType; 9] = [
        SecretType::Password,
        SecretType::SshKey,
        SecretType::Totp,
        SecretType::Passkey,
        SecretType::Note,
        SecretType::File,
        SecretType::SshConnection,
        SecretType::RdpConnection,
        SecretType::Profile,
    ];

    /// The first format version that knows this type (`docs/format.md` § 5.3).
    #[must_use]
    pub fn min_format_version(self) -> u16 {
        if self == SecretType::Profile {
            PROFILE_FORMAT_VERSION
        } else if self.is_connection() {
            2
        } else {
            1
        }
    }

    /// Whether the type is an SSH or RDP connection (§ 8.5).
    #[must_use]
    pub fn is_connection(self) -> bool {
        matches!(self, SecretType::SshConnection | SecretType::RdpConnection)
    }

    /// Port used when a connection carries none (§ 8.5); `None` for the other types.
    #[must_use]
    pub fn default_port(self) -> Option<u16> {
        match self {
            SecretType::SshConnection => Some(22),
            SecretType::RdpConnection => Some(3389),
            _ => None,
        }
    }

    fn from_u64(n: u64) -> Result<Self, CborError> {
        SecretType::ALL
            .into_iter()
            .find(|t| *t as u64 == n)
            .ok_or(CborError::Malformed)
    }
}

/// A field of `fields` (§ 8.2, § 8.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Field {
    /// Title.
    Title = 1,
    /// Notes.
    Notes = 2,
    /// Favourite.
    Favorite = 3,
    /// Folder of the secret inside its locker (format version 3, ADR 0076).
    Folder = 4,
    /// User name.
    Username = 10,
    /// Password.
    Password = 11,
    /// TOTP configuration.
    Totp = 12,
    /// SSH private key.
    SshPrivateKey = 20,
    /// SSH public key.
    SshPublicKey = 21,
    /// SSH key passphrase.
    SshPassphrase = 22,
    /// Passkey relying party.
    RpId = 40,
    /// Passkey credential identifier.
    CredentialId = 41,
    /// Passkey user handle.
    UserHandle = 42,
    /// Passkey display name.
    DisplayName = 43,
    /// Passkey private key (COSE_Key).
    PasskeyPrivateKey = 44,
    /// Passkey COSE algorithm.
    Alg = 45,
    /// Passkey signature counter.
    SignCount = 46,
    /// Discoverable passkey.
    Discoverable = 47,
    /// Host of a connection.
    Host = 50,
    /// Port of a connection.
    Port = 51,
    /// Domain of an RDP connection.
    Domain = 52,
    /// SSH key of an SSH connection (link to a secret of type 2).
    SshKeyLink = 53,
    /// Jump host of a connection (link to an SSH connection).
    Jump = 54,
    /// Host key fingerprint of a connection.
    HostKey = 55,
    /// Form of address of a profile.
    Honorific = 60,
    /// First name of a profile.
    GivenName = 61,
    /// Other first names of a profile.
    AdditionalName = 62,
    /// Family name of a profile.
    FamilyName = 63,
    /// Birth date of a profile, `YYYY-MM-DD`.
    BirthDate = 64,
    /// Company of a profile.
    Organization = 65,
    /// Mail address of a profile.
    Email = 66,
    /// Phone number of a profile, as typed.
    Phone = 67,
    /// Street address of a profile, 1 to 4 lines.
    StreetAddress = 68,
    /// Postal code of a profile.
    PostalCode = 69,
    /// City of a profile.
    Locality = 70,
    /// Region or state of a profile.
    Region = 71,
    /// Country of a profile, ISO 3166-1 alpha-2 code.
    Country = 72,
}

impl Field {
    const ALL: [Field; 37] = [
        Field::Title,
        Field::Notes,
        Field::Favorite,
        Field::Folder,
        Field::Username,
        Field::Password,
        Field::Totp,
        Field::SshPrivateKey,
        Field::SshPublicKey,
        Field::SshPassphrase,
        Field::RpId,
        Field::CredentialId,
        Field::UserHandle,
        Field::DisplayName,
        Field::PasskeyPrivateKey,
        Field::Alg,
        Field::SignCount,
        Field::Discoverable,
        Field::Host,
        Field::Port,
        Field::Domain,
        Field::SshKeyLink,
        Field::Jump,
        Field::HostKey,
        Field::Honorific,
        Field::GivenName,
        Field::AdditionalName,
        Field::FamilyName,
        Field::BirthDate,
        Field::Organization,
        Field::Email,
        Field::Phone,
        Field::StreetAddress,
        Field::PostalCode,
        Field::Locality,
        Field::Region,
        Field::Country,
    ];

    /// The fields that only a profile has (§ 8.6), in the order of their numbers.
    pub const PROFILE: [Field; 13] = [
        Field::Honorific,
        Field::GivenName,
        Field::AdditionalName,
        Field::FamilyName,
        Field::BirthDate,
        Field::Organization,
        Field::Email,
        Field::Phone,
        Field::StreetAddress,
        Field::PostalCode,
        Field::Locality,
        Field::Region,
        Field::Country,
    ];

    /// The field from its number (§ 8).
    #[must_use]
    pub fn from_u64(n: u64) -> Option<Self> {
        Field::ALL.into_iter().find(|f| *f as u64 == n)
    }
}

/// A set of `sets` (§ 8.2, § 8.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SetKind {
    /// Tags.
    Tags = 1,
    /// URLs.
    Urls = 2,
    /// Attachments.
    Attachments = 3,
    /// SSH hosts.
    Hosts = 4,
    /// Application links (format version 5, ADR 0092).
    Apps = 5,
    /// Other logins of the same account (format version 7, ADR 0107).
    Logins = 6,
}

impl SetKind {
    const ALL: [SetKind; 6] = [
        SetKind::Tags,
        SetKind::Urls,
        SetKind::Attachments,
        SetKind::Hosts,
        SetKind::Apps,
        SetKind::Logins,
    ];

    /// The set from its number (§ 8).
    #[must_use]
    pub fn from_u64(n: u64) -> Option<Self> {
        SetKind::ALL.into_iter().find(|s| *s as u64 == n)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Text(usize),
    Bytes(usize),
    Bool,
    Uint,
    Alg,
    Totp,
    /// Host name or address of a connection (§ 8.5).
    Host,
    /// Port, 1 to 65 535.
    Port,
    /// User name or domain of a connection: no control character, no leading `-` (§ 8.5).
    Login(usize),
    /// Link to another secret (§ 8.5).
    Link,
    /// Host key fingerprint, `SHA256:` and 43 base64 characters (§ 8.5).
    HostKey,
    /// Folder: an `ID16`, or `null` for the root of the locker (§ 7.5).
    Folder,
    /// One line of a profile: not empty, no control character (§ 8.6).
    Line(usize),
    /// Street address of a profile: 1 to 4 lines (§ 8.6).
    Address(usize),
    /// Calendar date, `YYYY-MM-DD` (§ 8.6).
    Date,
    /// Two capital letters (§ 8.6).
    Country,
}

/// Longest host of a connection, in bytes.
pub const MAX_HOST: usize = 255;
/// Prefix of a host key fingerprint.
const HOST_KEY_PREFIX: &str = "SHA256:";
/// Characters of an unpadded base64 SHA-256 after the prefix.
const HOST_KEY_DIGEST_CHARS: usize = 43;

/// Whether `s` is an acceptable host of a connection (§ 8.5): 1 to 255 bytes among
/// `A-Z a-z 0-9 . - _ :`, not starting with `-`.
#[must_use]
pub fn is_valid_host(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_HOST
        && !s.starts_with('-')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b':'))
}

/// Whether `s` is an acceptable user name or domain of a connection (§ 8.5).
#[must_use]
pub fn is_valid_login(s: &str) -> bool {
    !s.starts_with('-') && !s.chars().any(char::is_control)
}

/// Whether `s` has the form of a host key fingerprint (§ 8.5). The digest is not decoded:
/// only its alphabet and length are checked.
#[must_use]
pub fn is_valid_host_key(s: &str) -> bool {
    s.strip_prefix(HOST_KEY_PREFIX).is_some_and(|d| {
        d.len() == HOST_KEY_DIGEST_CHARS
            && d.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/'))
    })
}

/// Most lines of the street address of a profile.
pub const MAX_ADDRESS_LINES: usize = 4;
/// Length of a calendar date.
const DATE_LEN: usize = 10;

/// Whether `s` is an acceptable line of a profile (§ 8.6).
fn is_valid_line(s: &str) -> bool {
    !s.is_empty() && !s.chars().any(char::is_control)
}

/// Whether `s` is an acceptable street address (§ 8.6): 1 to 4 lines, none of them empty,
/// separated by U+000A.
fn is_valid_address(s: &str) -> bool {
    s.split('\n').count() <= MAX_ADDRESS_LINES && s.split('\n').all(is_valid_line)
}

/// Whether `s` is a date of the Gregorian calendar written `YYYY-MM-DD` (§ 8.6).
#[must_use]
pub fn is_valid_date(s: &str) -> bool {
    let b = s.as_bytes();
    let shape = b.len() == DATE_LEN
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            _ => c.is_ascii_digit(),
        });
    if !shape {
        return false;
    }
    let part = |r: core::ops::Range<usize>| s.get(r).and_then(|t| t.parse::<u16>().ok());
    let (Some(year), Some(month), Some(day)) = (part(0..4), part(5..7), part(8..10)) else {
        return false;
    };
    let leap = (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    year > 0 && (1..=days).contains(&day)
}

/// Whether `s` has the form of a country code (§ 8.6). The list of countries changes: a
/// reader checks the form only, the core checks the list when it writes.
fn is_country_form(s: &str) -> bool {
    s.len() == 2 && s.bytes().all(|b| b.is_ascii_uppercase())
}

/// The countries of ISO 3166-1, two letters each, sorted.
const COUNTRIES: &str = "ADAEAFAGAIALAMAOAQARASATAUAWAXAZBABBBDBEBFBGBHBIBJBLBMBNBOBQBRBSBTBVBW\
BYBZCACCCDCFCGCHCICKCLCMCNCOCRCUCVCWCXCYCZDEDJDKDMDODZECEEEGEHERESETFIFJFKFMFOFRGAGBGDGEGFGGGH\
GIGLGMGNGPGQGRGSGTGUGWGYHKHMHNHRHTHUIDIEILIMINIOIQIRISITJEJMJOJPKEKGKHKIKMKNKPKRKWKYKZLALBLCLI\
LKLRLSLTLULVLYMAMCMDMEMFMGMHMKMLMMMNMOMPMQMRMSMTMUMVMWMXMYMZNANCNENFNGNINLNONPNRNUNZOMPAPEPFPG\
PHPKPLPMPNPRPSPTPWPYQARERORSRURWSASBSCSDSESGSHSISJSKSLSMSNSOSRSSSTSVSXSYSZTCTDTFTGTHTJTKTLTMTN\
TOTRTTTVTWTZUAUGUMUSUYUZVAVCVEVGVIVNVUWFWSYEYTZAZMZW";

/// The country codes of ISO 3166-1 alpha-2, sorted.
pub fn countries() -> impl Iterator<Item = &'static str> {
    (0..COUNTRIES.len() / 2).filter_map(|i| COUNTRIES.get(2 * i..2 * i + 2))
}

/// Whether `s` is a country code of ISO 3166-1 alpha-2 (§ 8.6, rule of the writer).
#[must_use]
pub fn is_known_country(s: &str) -> bool {
    countries().any(|c| c == s)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Merge {
    Register,
    Counter,
}

struct FieldSpec {
    kind: Kind,
    merge: Merge,
    sensitive: bool,
}

const MIB: usize = 1024 * 1024;

fn field_spec(t: SecretType, f: Field) -> Option<FieldSpec> {
    use SecretType as T;
    let s = |kind, sensitive| {
        Some(FieldSpec {
            kind,
            merge: Merge::Register,
            sensitive,
        })
    };
    match f {
        Field::Title => s(Kind::Text(1024), false),
        Field::Notes => s(Kind::Text(MIB), true),
        Field::Favorite => s(Kind::Bool, false),
        Field::Folder => s(Kind::Folder, false),
        Field::Username if matches!(t, T::Password | T::SshKey | T::Totp | T::Passkey) => {
            s(Kind::Text(1024), false)
        }
        Field::Username if t.is_connection() => s(Kind::Login(1024), false),
        Field::Password if t == T::Password || t.is_connection() => s(Kind::Text(4096), true),
        Field::Host if t.is_connection() => s(Kind::Host, false),
        Field::Port if t.is_connection() => s(Kind::Port, false),
        Field::Domain if t == T::RdpConnection => s(Kind::Login(255), false),
        Field::SshKeyLink if t == T::SshConnection => s(Kind::Link, false),
        Field::Jump if t.is_connection() => s(Kind::Link, false),
        Field::HostKey if t.is_connection() => s(Kind::HostKey, false),
        Field::Totp if matches!(t, T::Password | T::Totp) => s(Kind::Totp, true),
        Field::SshPrivateKey if t == T::SshKey => s(Kind::Bytes(64 * 1024), true),
        Field::SshPublicKey if t == T::SshKey => s(Kind::Text(16 * 1024), false),
        Field::SshPassphrase if t == T::SshKey => s(Kind::Text(1024), true),
        Field::RpId if t == T::Passkey => s(Kind::Text(255), false),
        Field::CredentialId if t == T::Passkey => s(Kind::Bytes(1023), false),
        Field::UserHandle if t == T::Passkey => s(Kind::Bytes(64), false),
        Field::DisplayName if t == T::Passkey => s(Kind::Text(256), false),
        Field::PasskeyPrivateKey if t == T::Passkey => s(Kind::Bytes(16 * 1024), true),
        Field::Alg if t == T::Passkey => s(Kind::Alg, false),
        Field::SignCount if t == T::Passkey => Some(FieldSpec {
            kind: Kind::Uint,
            merge: Merge::Counter,
            sensitive: false,
        }),
        Field::Discoverable if t == T::Passkey => s(Kind::Bool, false),
        // Contact details never enter the index (ADR 0108 § 1).
        _ if t != T::Profile => None,
        Field::Honorific | Field::Phone => s(Kind::Line(64), true),
        Field::GivenName
        | Field::AdditionalName
        | Field::FamilyName
        | Field::Organization
        | Field::Locality
        | Field::Region => s(Kind::Line(256), true),
        Field::BirthDate => s(Kind::Date, true),
        Field::Email => s(Kind::Line(1024), true),
        Field::StreetAddress => s(Kind::Address(1024), true),
        Field::PostalCode => s(Kind::Line(32), true),
        Field::Country => s(Kind::Country, true),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ElemKind {
    Text(usize),
    Attachment,
    App,
    Login,
}

struct SetSpec {
    elem: ElemKind,
    max: usize,
}

fn set_spec(t: SecretType, s: SetKind) -> Option<SetSpec> {
    use SecretType as T;
    match s {
        SetKind::Tags => Some(SetSpec {
            elem: ElemKind::Text(128),
            max: 64,
        }),
        SetKind::Attachments => Some(SetSpec {
            elem: ElemKind::Attachment,
            max: 64,
        }),
        SetKind::Urls if matches!(t, T::Password | T::Totp) => Some(SetSpec {
            elem: ElemKind::Text(2048),
            max: 32,
        }),
        SetKind::Hosts if t == T::SshKey => Some(SetSpec {
            elem: ElemKind::Text(255),
            max: 64,
        }),
        SetKind::Apps if matches!(t, T::Password | T::Totp) => Some(SetSpec {
            elem: ElemKind::App,
            max: MAX_APP_LINKS,
        }),
        SetKind::Logins if t == T::Password => Some(SetSpec {
            elem: ElemKind::Login,
            max: MAX_MERGED_LOGINS,
        }),
        _ => None,
    }
}

fn required_fields(t: SecretType) -> &'static [Field] {
    match t {
        SecretType::Passkey => &[
            Field::Title,
            Field::RpId,
            Field::CredentialId,
            Field::PasskeyPrivateKey,
        ],
        SecretType::SshConnection | SecretType::RdpConnection => &[Field::Title, Field::Host],
        _ => &[Field::Title],
    }
}

/// Whether `f` is a field of type `t` that holds a link to another secret (§ 8.5).
#[must_use]
pub fn is_link_field(t: SecretType, f: Field) -> bool {
    field_spec(t, f).is_some_and(|s| s.kind == Kind::Link)
}

/// Longest element and most elements of a text set `s` of type `t` (tags, URLs, hosts);
/// `None` if the set is not allowed for the type or does not hold text.
#[must_use]
pub fn text_set_bounds(t: SecretType, s: SetKind) -> Option<(usize, usize)> {
    match set_spec(t, s)? {
        SetSpec {
            elem: ElemKind::Text(len),
            max,
        } => Some((len, max)),
        _ => None,
    }
}

/// Decodes the value of field `f` of a secret of type `t`, under the rules of § 8.3.
///
/// # Errors
/// [`CborError::Malformed`] if the field is not allowed for the type or the value breaks
/// its rules.
pub fn field_value_from_value(t: SecretType, f: Field, v: &Value) -> Result<FieldValue, CborError> {
    let spec = field_spec(t, f).ok_or(CborError::Malformed)?;
    field_from_value(spec.kind, v)
}

/// Whether a field never enters the index (§ 8).
#[must_use]
pub fn is_sensitive(t: SecretType, f: Field) -> bool {
    field_spec(t, f).is_none_or(|s| s.sensitive)
}

// -----------------------------------------------------------------------------------------
// Values
// -----------------------------------------------------------------------------------------

/// TOTP configuration (§ 8.3).
#[derive(Clone, PartialEq, Eq)]
pub struct TotpConfig {
    /// Shared secret, 10 to 128 bytes.
    pub secret: Zeroizing<Vec<u8>>,
    /// 1 SHA-1, 2 SHA-256, 3 SHA-512.
    pub algorithm: u8,
    /// 6 to 8.
    pub digits: u8,
    /// 15 to 300 seconds.
    pub period: u16,
    /// Issuer.
    pub issuer: Option<String>,
}

/// Reference to an attachment (§ 8.4). Holds its key: erased on drop.
#[derive(Clone, PartialEq, Eq)]
pub struct AttachmentRef {
    /// Identifier.
    pub id: Id16,
    /// Key of the attachment.
    pub key: Zeroizing<[u8; 32]>,
    /// File name.
    pub name: String,
    /// Media type.
    pub media_type: String,
    /// Size in bytes.
    pub size: u64,
    /// Number of chunks.
    pub chunks: u64,
    /// SHA-384 of the content in clear (format version 6, ADR 0100). `None` only for an
    /// attachment added before version 6.
    pub digest: Option<[u8; 48]>,
}

/// First format version that knows the other logins of a secret (§ 5.3, § 8.3, ADR 0107).
pub const LOGINS_FORMAT_VERSION: u16 = 7;
/// First format version that knows profiles (§ 5.3, § 8.6, ADR 0108): the same as the other
/// logins, so that devices are updated once.
pub const PROFILE_FORMAT_VERSION: u16 = LOGINS_FORMAT_VERSION;
/// Most other logins written in one secret (§ 8.3).
pub const MAX_LOGINS: usize = 8;
/// Most visible elements read in the set: concurrent additions may pass [`MAX_LOGINS`].
pub const MAX_MERGED_LOGINS: usize = 64;
/// Longest login, in bytes: the limit of the `username` field.
pub const MAX_LOGIN: usize = 1024;
/// Longest label of a login, in bytes.
pub const MAX_LOGIN_LABEL: usize = 128;
/// First format version whose attachments carry the digest of their content (§ 8.4).
pub const DIGEST_FORMAT_VERSION: u16 = 6;
/// First format version that may carry application links (`docs/format.md` § 5.3).
pub const APPS_FORMAT_VERSION: u16 = 5;
/// Most application links of one secret (§ 8.3).
pub const MAX_APP_LINKS: usize = 32;
/// Longest identifier of an application link, in bytes (§ 8.3).
pub const MAX_APP_ID: usize = 255;

/// Platform of an application link (§ 8.3). A value this build does not know is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AppPlatform {
    /// Android: the identifier is a package name, the fingerprint that of its signing
    /// certificate.
    Android = 1,
}

impl AppPlatform {
    /// The platform from its number (§ 8.3).
    #[must_use]
    pub fn from_u64(n: u64) -> Option<Self> {
        (n == AppPlatform::Android as u64).then_some(AppPlatform::Android)
    }
}

/// Whether `s` is an acceptable identifier of an application link (§ 8.3): an Android
/// package name, 1 to 255 bytes among `A-Z a-z 0-9 _ .`, with at least one dot, none of them
/// first or last. Compared byte for byte, never normalised.
#[must_use]
pub fn is_valid_app_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_APP_ID
        && s.contains('.')
        && !s.starts_with('.')
        && !s.ends_with('.')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.'))
}

/// An application link (§ 8.3, format version 5, ADR 0092 § 3): the application in which the
/// user accepted that the secret be filled without a warning. Both the identifier and the
/// fingerprint must match: a namesake signed by another key is another link.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AppLink {
    /// Platform.
    pub platform: AppPlatform,
    /// Package name.
    pub id: String,
    /// SHA-256 of the signing certificate.
    pub fingerprint: [u8; 32],
}

impl std::fmt::Debug for AppLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never the application: it says where the user has an account.
        f.write_str("AppLink")
    }
}

impl AppLink {
    /// Whether the link follows the rules of § 8.3.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        is_valid_app_id(&self.id)
    }

    /// Canonical value.
    #[must_use]
    pub fn to_value(&self) -> Value {
        Value::map(vec![
            (1, Value::Uint(self.platform as u64)),
            (2, Value::text(&self.id)),
            (3, Value::bytes(&self.fingerprint)),
        ])
    }

    /// Strict decoding.
    ///
    /// # Errors
    /// [`CborError::Malformed`] for an unknown key or platform, an identifier that is not a
    /// package name, or a fingerprint that is not 32 bytes.
    pub fn from_value(v: &Value) -> Result<Self, CborError> {
        let f = Fields::new(v, &[1, 2, 3])?;
        let platform = AppPlatform::from_u64(uint(f.req(1)?)?).ok_or(CborError::Malformed)?;
        let id = text_max(f.req(2)?, MAX_APP_ID)?;
        if !is_valid_app_id(id) {
            return Err(CborError::Malformed);
        }
        Ok(AppLink {
            platform,
            id: id.to_owned(),
            fingerprint: fixed::<32>(f.req(3)?)?,
        })
    }
}

/// Other login of a secret (§ 8.3, format version 7, ADR 0107): one more way to name the same
/// account, with the same password. The main one stays the `username` field.
#[derive(Clone, PartialEq, Eq)]
pub struct Login {
    /// What the user types, 1 to 1,024 bytes.
    pub value: Zeroizing<String>,
    /// Name given by the user ("phone"), 1 to 128 bytes.
    pub label: Option<Zeroizing<String>>,
}

impl std::fmt::Debug for Login {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never the value: it may be a mail address or a phone number.
        f.write_str("Login")
    }
}

impl Login {
    /// A login, with or without a label.
    #[must_use]
    pub fn new(value: &str, label: Option<&str>) -> Self {
        Login {
            value: Zeroizing::new(value.to_owned()),
            label: label.map(|l| Zeroizing::new(l.to_owned())),
        }
    }

    /// Whether the login follows the rules of § 8.3.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        (1..=MAX_LOGIN).contains(&self.value.len())
            && self
                .label
                .as_ref()
                .is_none_or(|l| (1..=MAX_LOGIN_LABEL).contains(&l.len()))
    }

    /// Canonical value.
    #[must_use]
    pub fn to_value(&self) -> Value {
        let mut e = vec![(1, Value::text(&self.value))];
        if let Some(l) = &self.label {
            e.push((2, Value::text(l)));
        }
        Value::map(e)
    }

    /// Strict decoding.
    ///
    /// # Errors
    /// [`CborError::Malformed`] for an unknown key, an empty or too long value or label.
    pub fn from_value(v: &Value) -> Result<Self, CborError> {
        let f = Fields::new(v, &[1, 2])?;
        let login = Login::new(
            text_max(f.req(1)?, MAX_LOGIN)?,
            f.opt(2).map(|l| text_max(l, MAX_LOGIN_LABEL)).transpose()?,
        );
        if !login.is_valid() {
            return Err(CborError::Malformed);
        }
        Ok(login)
    }
}

/// Link to another secret (§ 8.5): a weak reference, which grants nothing and may dangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SecretLink {
    /// Locker of the target.
    pub locker: Id16,
    /// Target secret.
    pub secret: Id16,
}

/// Value of a field.
#[derive(Clone, PartialEq, Eq)]
pub enum FieldValue {
    /// Text.
    Text(Zeroizing<String>),
    /// Bytes.
    Bytes(Zeroizing<Vec<u8>>),
    /// Boolean.
    Bool(bool),
    /// Unsigned integer.
    Uint(u64),
    /// COSE algorithm (−7, −8 or −257).
    Alg(i64),
    /// TOTP configuration.
    Totp(TotpConfig),
    /// Link to another secret.
    Link(SecretLink),
    /// Folder of the secret; `None` is the root of the locker (ADR 0076).
    Folder(Option<Id16>),
}

impl FieldValue {
    /// Text value.
    #[must_use]
    pub fn text(s: &str) -> Self {
        FieldValue::Text(Zeroizing::new(s.to_owned()))
    }

    /// Bytes value.
    #[must_use]
    pub fn bytes(b: &[u8]) -> Self {
        FieldValue::Bytes(Zeroizing::new(b.to_vec()))
    }
}

/// Element of a set.
#[derive(Clone, PartialEq, Eq)]
pub enum SetValue {
    /// Tag, URL or host.
    Text(Zeroizing<String>),
    /// Attachment.
    Attachment(AttachmentRef),
    /// Application link (format version 5).
    App(AppLink),
    /// Other login (format version 7).
    Login(Login),
}

impl SetValue {
    /// Text element.
    #[must_use]
    pub fn text(s: &str) -> Self {
        SetValue::Text(Zeroizing::new(s.to_owned()))
    }
}

/// User-defined field.
#[derive(Clone, PartialEq, Eq)]
pub struct CustomField {
    /// Label.
    pub label: String,
    /// Value.
    pub value: Zeroizing<String>,
    /// Masked and kept out of the index.
    pub sensitive: bool,
}

pub(crate) fn field_to_value(v: &FieldValue) -> Value {
    match v {
        FieldValue::Text(t) => Value::text(t),
        FieldValue::Bytes(b) => Value::bytes(b),
        FieldValue::Bool(b) => Value::Bool(*b),
        FieldValue::Uint(n) => Value::Uint(*n),
        FieldValue::Alg(a) => Value::int(*a),
        FieldValue::Totp(t) => {
            let mut e = vec![
                (1, Value::bytes(&t.secret)),
                (2, Value::Uint(u64::from(t.algorithm))),
                (3, Value::Uint(u64::from(t.digits))),
                (4, Value::Uint(u64::from(t.period))),
            ];
            if let Some(i) = &t.issuer {
                e.push((5, Value::text(i)));
            }
            Value::map(e)
        }
        FieldValue::Link(l) => Value::map(vec![
            (1, Value::bytes(&l.locker)),
            (2, Value::bytes(&l.secret)),
        ]),
        FieldValue::Folder(Some(f)) => Value::bytes(f),
        FieldValue::Folder(None) => Value::Null,
    }
}

fn field_from_value(kind: Kind, v: &Value) -> Result<FieldValue, CborError> {
    Ok(match kind {
        Kind::Text(max) => FieldValue::Text(Zeroizing::new(text_max(v, max)?.to_owned())),
        Kind::Bytes(max) => FieldValue::Bytes(Zeroizing::new(bytes_max(v, max)?.to_vec())),
        Kind::Bool => FieldValue::Bool(boolean(v)?),
        Kind::Uint => FieldValue::Uint(uint(v)?),
        Kind::Alg => match v {
            Value::Nint(6) => FieldValue::Alg(-7),
            Value::Nint(7) => FieldValue::Alg(-8),
            Value::Nint(256) => FieldValue::Alg(-257),
            _ => return Err(CborError::Malformed),
        },
        Kind::Totp => {
            let f = Fields::new(v, &[1, 2, 3, 4, 5])?;
            let secret = bytes_max(f.req(1)?, 128)?;
            if secret.len() < 10 {
                return Err(CborError::Malformed);
            }
            let small = |v: &Value, r: core::ops::RangeInclusive<u64>| {
                uint_in(v, r).and_then(|n| u16::try_from(n).map_err(|_| CborError::Malformed))
            };
            FieldValue::Totp(TotpConfig {
                secret: Zeroizing::new(secret.to_vec()),
                algorithm: small(f.req(2)?, 1..=3)? as u8,
                digits: small(f.req(3)?, 6..=8)? as u8,
                period: small(f.req(4)?, 15..=300)?,
                issuer: f
                    .opt(5)
                    .map(|i| text_max(i, 256).map(str::to_owned))
                    .transpose()?,
            })
        }
        Kind::Host => {
            let t = text_max(v, MAX_HOST)?;
            if !is_valid_host(t) {
                return Err(CborError::Malformed);
            }
            FieldValue::Text(Zeroizing::new(t.to_owned()))
        }
        Kind::Port => FieldValue::Uint(uint_in(v, 1..=u64::from(u16::MAX))?),
        Kind::Login(max) => {
            let t = text_max(v, max)?;
            if !is_valid_login(t) {
                return Err(CborError::Malformed);
            }
            FieldValue::Text(Zeroizing::new(t.to_owned()))
        }
        Kind::Link => {
            let f = Fields::new(v, &[1, 2])?;
            FieldValue::Link(SecretLink {
                locker: fixed::<16>(f.req(1)?)?,
                secret: fixed::<16>(f.req(2)?)?,
            })
        }
        Kind::HostKey => {
            let t = text_max(v, HOST_KEY_PREFIX.len() + HOST_KEY_DIGEST_CHARS)?;
            if !is_valid_host_key(t) {
                return Err(CborError::Malformed);
            }
            FieldValue::Text(Zeroizing::new(t.to_owned()))
        }
        Kind::Line(max) | Kind::Address(max) => checked_text(kind, max, v)?,
        Kind::Date => checked_text(kind, DATE_LEN, v)?,
        Kind::Country => checked_text(kind, 2, v)?,
        Kind::Folder => match v {
            Value::Null => FieldValue::Folder(None),
            f => FieldValue::Folder(Some(fixed::<16>(f)?)),
        },
    })
}

/// A text of at most `max` bytes under the rules of `kind`.
fn checked_text(kind: Kind, max: usize, v: &Value) -> Result<FieldValue, CborError> {
    let t = FieldValue::Text(Zeroizing::new(text_max(v, max)?.to_owned()));
    if kind_matches(kind, &t) {
        Ok(t)
    } else {
        Err(CborError::Malformed)
    }
}

fn kind_matches(kind: Kind, v: &FieldValue) -> bool {
    match (kind, v) {
        (Kind::Text(max), FieldValue::Text(t)) => t.len() <= max,
        (Kind::Bytes(max), FieldValue::Bytes(b)) => b.len() <= max,
        (Kind::Bool, FieldValue::Bool(_)) | (Kind::Uint, FieldValue::Uint(_)) => true,
        (Kind::Alg, FieldValue::Alg(a)) => matches!(a, -7 | -8 | -257),
        (Kind::Totp, FieldValue::Totp(t)) => {
            (10..=128).contains(&t.secret.len())
                && (1..=3).contains(&t.algorithm)
                && (6..=8).contains(&t.digits)
                && (15..=300).contains(&t.period)
                && t.issuer.as_ref().is_none_or(|i| i.len() <= 256)
        }
        (Kind::Host, FieldValue::Text(t)) => is_valid_host(t),
        (Kind::Port, FieldValue::Uint(n)) => (1..=u64::from(u16::MAX)).contains(n),
        (Kind::Login(max), FieldValue::Text(t)) => t.len() <= max && is_valid_login(t),
        (Kind::Link, FieldValue::Link(_)) => true,
        (Kind::HostKey, FieldValue::Text(t)) => is_valid_host_key(t),
        (Kind::Folder, FieldValue::Folder(_)) => true,
        (Kind::Line(max), FieldValue::Text(t)) => t.len() <= max && is_valid_line(t),
        (Kind::Address(max), FieldValue::Text(t)) => t.len() <= max && is_valid_address(t),
        (Kind::Date, FieldValue::Text(t)) => is_valid_date(t),
        (Kind::Country, FieldValue::Text(t)) => is_country_form(t),
        _ => false,
    }
}

/// Size of an attachment chunk before padding (§ 8.4).
pub const CHUNK_LEN: u64 = 1_048_572;
/// Largest attachment.
pub const MAX_ATTACHMENT: u64 = 104_857_600;
/// Most chunks of one attachment: those of the largest one.
pub const MAX_CHUNKS: u64 = MAX_ATTACHMENT.div_ceil(CHUNK_LEN);

fn set_value_to_value(v: &SetValue) -> Value {
    match v {
        SetValue::Text(t) => Value::text(t),
        SetValue::Attachment(a) => {
            let mut entries = vec![
                (1, Value::bytes(&a.id)),
                (2, Value::bytes(a.key.as_ref())),
                (3, Value::text(&a.name)),
                (4, Value::text(&a.media_type)),
                (5, Value::Uint(a.size)),
                (6, Value::Uint(a.chunks)),
            ];
            if let Some(d) = &a.digest {
                entries.push((7, Value::bytes(d)));
            }
            Value::map(entries)
        }
        SetValue::App(a) => a.to_value(),
        SetValue::Login(l) => l.to_value(),
    }
}

/// Number of chunks of an attachment of `size` bytes.
#[must_use]
pub fn chunk_count(size: u64) -> u64 {
    size.div_ceil(CHUNK_LEN).max(1)
}

fn set_value_from_value(kind: ElemKind, v: &Value) -> Result<SetValue, CborError> {
    Ok(match kind {
        ElemKind::Text(max) => SetValue::Text(Zeroizing::new(text_max(v, max)?.to_owned())),
        ElemKind::Attachment => {
            let f = Fields::new(v, &[1, 2, 3, 4, 5, 6, 7])?;
            let mut key = Zeroizing::new([0u8; 32]);
            key.copy_from_slice(&fixed::<32>(f.req(2)?)?);
            let size = uint_in(f.req(5)?, 0..=MAX_ATTACHMENT)?;
            let chunks = uint(f.req(6)?)?;
            if chunks != chunk_count(size) {
                return Err(CborError::Malformed);
            }
            SetValue::Attachment(AttachmentRef {
                id: fixed::<16>(f.req(1)?)?,
                key,
                name: text_max(f.req(3)?, 512)?.to_owned(),
                media_type: text_max(f.req(4)?, 128)?.to_owned(),
                size,
                chunks,
                digest: f.opt(7).map(fixed::<48>).transpose()?,
            })
        }
        ElemKind::App => SetValue::App(AppLink::from_value(v)?),
        ElemKind::Login => SetValue::Login(Login::from_value(v)?),
    })
}

// -----------------------------------------------------------------------------------------
// SecretBody
// -----------------------------------------------------------------------------------------

/// A field with the stamp of the write that set it.
#[derive(Clone, PartialEq, Eq)]
pub struct FieldEntry {
    /// Value.
    pub value: FieldValue,
    /// Write that set it.
    pub stamp: Stamp,
}

/// An element of an add-wins set.
#[derive(Clone, PartialEq, Eq)]
pub struct OrElem {
    /// Value.
    pub value: SetValue,
    /// Adding point.
    pub dot: Dot,
}

/// Add-wins set.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct OrSet {
    /// Added elements.
    pub elems: Vec<OrElem>,
    /// Removed adding points.
    pub removed: Vec<Dot>,
}

impl OrSet {
    /// Elements whose adding point was not removed.
    pub fn visible(&self) -> impl Iterator<Item = &SetValue> {
        self.elems
            .iter()
            .filter(|e| !self.removed.contains(&e.dot))
            .map(|e| &e.value)
    }
}

/// A custom field entry; `None` marks a deletion.
#[derive(Clone, PartialEq, Eq)]
pub struct CustomEntry {
    /// Value, or deleted.
    pub value: Option<CustomField>,
    /// Write that set it.
    pub stamp: Stamp,
}

/// State of a secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretState {
    /// Active.
    Active = 0,
    /// In the trash.
    Trash = 1,
    /// Purged, final.
    Purged = 2,
}

/// A version of a secret: its complete state as written.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretBody {
    /// Secret identifier.
    pub secret_id: Id16,
    /// Type, immutable.
    pub secret_type: SecretType,
    /// Heads merged by the author.
    pub parents: Vec<OpId>,
    /// Fields.
    pub fields: BTreeMap<Field, FieldEntry>,
    /// Sets.
    pub sets: BTreeMap<SetKind, OrSet>,
    /// Custom fields.
    pub custom: BTreeMap<Id16, CustomEntry>,
    /// State and the write that set it.
    pub state: (SecretState, Stamp),
    /// Reseal-only version.
    pub reseal: bool,
}

/// Most custom fields per secret.
pub const MAX_CUSTOM: usize = 64;

impl SecretBody {
    /// Canonical value.
    ///
    /// # Errors
    /// [`CborError`].
    pub fn to_value(&self) -> Result<Value, CborError> {
        let fields = Value::Map(
            self.fields
                .iter()
                .map(|(k, e)| {
                    (
                        Value::Uint(*k as u64),
                        Value::map(vec![(1, field_to_value(&e.value)), (2, e.stamp.to_value())]),
                    )
                })
                .collect(),
        );
        let mut sets = Vec::new();
        for (k, s) in &self.sets {
            let elems = cbor::sorted(
                s.elems
                    .iter()
                    .map(|e| {
                        Value::map(vec![
                            (1, set_value_to_value(&e.value)),
                            (2, e.dot.to_value()),
                        ])
                    })
                    .collect(),
            )?;
            let removed = cbor::sorted(s.removed.iter().map(Dot::to_value).collect())?;
            sets.push((
                Value::Uint(*k as u64),
                Value::map(vec![(1, Value::Array(elems)), (2, Value::Array(removed))]),
            ));
        }
        let custom = Value::Map(
            self.custom
                .iter()
                .map(|(k, e)| {
                    let v = match &e.value {
                        Some(c) => Value::map(vec![
                            (1, Value::text(&c.label)),
                            (2, Value::text(&c.value)),
                            (3, Value::Bool(c.sensitive)),
                        ]),
                        None => Value::Null,
                    };
                    (
                        Value::bytes(k),
                        Value::map(vec![(1, v), (2, e.stamp.to_value())]),
                    )
                })
                .collect(),
        );
        Ok(Value::map(vec![
            (1, Value::bytes(&self.secret_id)),
            (2, Value::Uint(self.secret_type as u64)),
            (3, op_ids_value(&self.parents)?),
            (4, fields),
            (5, Value::Map(sets)),
            (6, custom),
            (
                7,
                Value::map(vec![
                    (1, Value::Uint(self.state.0 as u64)),
                    (2, self.state.1.to_value()),
                ]),
            ),
            (8, Value::Bool(self.reseal)),
        ]))
    }

    /// Strict decoding against the schema of its type, required fields included.
    ///
    /// # Errors
    /// [`CborError`].
    pub fn from_value(v: &Value) -> Result<Self, CborError> {
        let f = Fields::new(v, &[1, 2, 3, 4, 5, 6, 7, 8])?;
        let secret_type = SecretType::from_u64(uint(f.req(2)?)?)?;
        let parent_items = array_max(f.req(3)?, crate::model::MAX_DEPS)?;
        check_sorted(parent_items)?;
        let parents = parent_items
            .iter()
            .map(fixed::<48>)
            .collect::<Result<_, _>>()?;

        let mut fields = BTreeMap::new();
        let Value::Map(fm) = f.req(4)? else {
            return Err(CborError::Malformed);
        };
        for (k, e) in fm {
            let field = Field::from_u64(uint(k)?).ok_or(CborError::Malformed)?;
            let spec = field_spec(secret_type, field).ok_or(CborError::Malformed)?;
            let ef = Fields::new(e, &[1, 2])?;
            fields.insert(
                field,
                FieldEntry {
                    value: field_from_value(spec.kind, ef.req(1)?)?,
                    stamp: Stamp::from_value(ef.req(2)?)?,
                },
            );
        }

        let mut sets = BTreeMap::new();
        let Value::Map(sm) = f.req(5)? else {
            return Err(CborError::Malformed);
        };
        for (k, s) in sm {
            let kind = SetKind::from_u64(uint(k)?).ok_or(CborError::Malformed)?;
            let spec = set_spec(secret_type, kind).ok_or(CborError::Malformed)?;
            let sf = Fields::new(s, &[1, 2])?;
            let elems_v = array_max(sf.req(1)?, 4096)?;
            check_sorted(elems_v)?;
            let removed_v = array_max(sf.req(2)?, 4096)?;
            check_sorted(removed_v)?;
            let mut elems = Vec::with_capacity(elems_v.len());
            for e in elems_v {
                let ef = Fields::new(e, &[1, 2])?;
                elems.push(OrElem {
                    value: set_value_from_value(spec.elem, ef.req(1)?)?,
                    dot: Dot::from_value(ef.req(2)?)?,
                });
            }
            let set = OrSet {
                elems,
                removed: removed_v
                    .iter()
                    .map(Dot::from_value)
                    .collect::<Result<_, _>>()?,
            };
            if set.visible().count() > spec.max {
                return Err(CborError::Malformed);
            }
            sets.insert(kind, set);
        }

        let mut custom = BTreeMap::new();
        let Value::Map(cm) = f.req(6)? else {
            return Err(CborError::Malformed);
        };
        if cm.len() > MAX_CUSTOM {
            return Err(CborError::Malformed);
        }
        for (k, e) in cm {
            let ef = Fields::new(e, &[1, 2])?;
            let value = match ef.req(1)? {
                Value::Null => None,
                c => {
                    let cf = Fields::new(c, &[1, 2, 3])?;
                    Some(CustomField {
                        label: text_max(cf.req(1)?, 256)?.to_owned(),
                        value: Zeroizing::new(text_max(cf.req(2)?, 65_536)?.to_owned()),
                        sensitive: boolean(cf.req(3)?)?,
                    })
                }
            };
            custom.insert(
                fixed::<16>(k)?,
                CustomEntry {
                    value,
                    stamp: Stamp::from_value(ef.req(2)?)?,
                },
            );
        }

        let st = Fields::new(f.req(7)?, &[1, 2])?;
        let state = match uint_in(st.req(1)?, 0..=2)? {
            0 => SecretState::Active,
            1 => SecretState::Trash,
            _ => SecretState::Purged,
        };
        let body = SecretBody {
            secret_id: fixed::<16>(f.req(1)?)?,
            secret_type,
            parents,
            fields,
            sets,
            custom,
            state: (state, Stamp::from_value(st.req(2)?)?),
            reseal: boolean(f.req(8)?)?,
        };
        body.check_required()?;
        Ok(body)
    }

    fn check_required(&self) -> Result<(), CborError> {
        // A purged version carries no content at all (§ 7.3), and only then.
        if self.state.0 == SecretState::Purged {
            return if self.fields.is_empty() && self.sets.is_empty() && self.custom.is_empty() {
                Ok(())
            } else {
                Err(CborError::Malformed)
            };
        }
        for r in required_fields(self.secret_type) {
            if !self.fields.contains_key(r) {
                return Err(CborError::Malformed);
            }
        }
        if self.secret_type == SecretType::File
            && self
                .sets
                .get(&SetKind::Attachments)
                .is_none_or(|s| s.visible().next().is_none())
        {
            return Err(CborError::Malformed);
        }
        Ok(())
    }

    /// The first format version that can hold this version (`docs/format.md` § 5.3): 7 if its
    /// sets carry other logins, even all removed (ADR 0107), or for a profile (ADR 0108), 6 if it
    /// carries an attachment with a digest, even removed (ADR 0100), 5 if its sets carry
    /// application links, even all removed (ADR 0092), 3 if it carries a folder (ADR 0076),
    /// else that of its type.
    #[must_use]
    pub fn min_format_version(&self) -> u16 {
        let digest = self.sets.get(&SetKind::Attachments).is_some_and(|s| {
            s.elems
                .iter()
                .any(|e| matches!(&e.value, SetValue::Attachment(a) if a.digest.is_some()))
        });
        if self.sets.contains_key(&SetKind::Logins) || self.secret_type == SecretType::Profile {
            LOGINS_FORMAT_VERSION
        } else if digest {
            DIGEST_FORMAT_VERSION
        } else if self.sets.contains_key(&SetKind::Apps) {
            APPS_FORMAT_VERSION
        } else if self.fields.contains_key(&Field::Folder) {
            3
        } else {
            self.secret_type.min_format_version()
        }
    }

    /// The visible application links of the secret, each once, in the order of their
    /// canonical encoding (§ 10).
    #[must_use]
    pub fn app_links(&self) -> Vec<AppLink> {
        let mut keyed: Vec<(Vec<u8>, AppLink)> = self
            .sets
            .get(&SetKind::Apps)
            .into_iter()
            .flat_map(OrSet::visible)
            .filter_map(|v| match v {
                SetValue::App(a) => Some((cbor::encode_public(&a.to_value()).ok()?, a.clone())),
                _ => None,
            })
            .collect();
        keyed.sort_by(|a, b| a.0.cmp(&b.0));
        keyed.dedup_by(|a, b| a.0 == b.0);
        keyed.into_iter().map(|(_, a)| a).collect()
    }

    /// The main login: the `username` field.
    fn main_login(&self) -> Option<&str> {
        match self.fields.get(&Field::Username).map(|e| &e.value) {
            Some(FieldValue::Text(t)) => Some(t),
            _ => None,
        }
    }

    /// The other logins to show (§ 8.3), in the order of their canonical encoding (§ 10).
    /// A merge may leave the same value twice, or that of the main login: each value is
    /// given once, with its label if one of them has one, and never the main one. It may also
    /// add up to more than a reader takes: the first [`MAX_MERGED_LOGINS`] are given, so that
    /// the index and every reply built from this list can be read back.
    #[must_use]
    pub fn logins(&self) -> Vec<Login> {
        let main = self.main_login();
        let mut keyed: Vec<(Zeroizing<Vec<u8>>, &Login)> = self
            .sets
            .get(&SetKind::Logins)
            .into_iter()
            .flat_map(OrSet::visible)
            .filter_map(|v| match v {
                SetValue::Login(l) if main != Some(l.value.as_str()) => {
                    Some((cbor::encode(&l.to_value()).ok()?, l))
                }
                _ => None,
            })
            .collect();
        keyed.sort_by(|a, b| a.0.cmp(&b.0));
        let mut out: Vec<Login> = Vec::with_capacity(keyed.len());
        for (i, (_, l)) in keyed.iter().enumerate() {
            let same = |o: &&Login| o.value == l.value;
            let labelled_later = l.label.is_none() && keyed[i + 1..].iter().any(|(_, o)| same(o));
            if !labelled_later && !out.iter().any(|o| same(&o)) {
                out.push((*l).clone());
            }
            if out.len() == MAX_MERGED_LOGINS {
                break;
            }
        }
        out
    }

    /// Removes the logins that [`SecretBody::logins`] does not show, and all but one adding
    /// point of those it shows: an edit of the logins starts from what the user saw.
    fn tidy_logins(&mut self) {
        let mut left = self.logins();
        let Some(set) = self.sets.get_mut(&SetKind::Logins) else {
            return;
        };
        for e in &set.elems {
            if set.removed.contains(&e.dot) {
                continue;
            }
            let shown = match &e.value {
                SetValue::Login(l) => left.iter().position(|s| s == l),
                _ => None,
            };
            match shown {
                Some(i) => {
                    left.swap_remove(i);
                }
                None => set.removed.push(e.dot),
            }
        }
    }

    /// Brings the logins back to those shown when a merge left more than a reader takes
    /// (§ 8.3), and tells whether it did: a version is written readable, and no secret stays
    /// blocked by what concurrent versions added up to.
    pub fn bound_logins(&mut self) -> bool {
        let over = self
            .sets
            .get(&SetKind::Logins)
            .is_some_and(|s| s.visible().count() > MAX_MERGED_LOGINS);
        if over {
            self.tidy_logins();
        }
        over
    }

    /// Whether the visible logins are all different from each other and from the main one.
    fn logins_are_distinct(&self) -> bool {
        let visible = self
            .sets
            .get(&SetKind::Logins)
            .map_or(0, |s| s.visible().count());
        self.logins().len() == visible
    }

    /// The `folder` register: the folder the secret was put in, `None` for the root (field
    /// absent, or set to the root).
    #[must_use]
    pub fn folder(&self) -> Option<Id16> {
        match self.fields.get(&Field::Folder).map(|e| &e.value) {
            Some(FieldValue::Folder(f)) => *f,
            _ => None,
        }
    }

    /// Largest stamp of the secret.
    #[must_use]
    pub fn updated(&self) -> Stamp {
        let mut max = self.state.1;
        for e in self.fields.values() {
            max = max.max(e.stamp);
        }
        for e in self.custom.values() {
            max = max.max(e.stamp);
        }
        max
    }
}

/// Merges the head versions of one secret (`sync-protocol.md` § 8.2).
///
/// # Errors
/// [`CborError::Malformed`] if the heads disagree on identity or type.
pub fn merge(heads: &[SecretBody]) -> Result<SecretBody, CborError> {
    let first = heads.first().ok_or(CborError::Malformed)?;
    let mut out = first.clone();
    for h in &heads[1..] {
        if h.secret_id != out.secret_id || h.secret_type != out.secret_type {
            return Err(CborError::Malformed);
        }
        for (k, e) in &h.fields {
            let merge_kind = field_spec(out.secret_type, *k).map_or(Merge::Register, |s| s.merge);
            match out.fields.get(k) {
                Some(cur) => {
                    let take = match (merge_kind, &cur.value, &e.value) {
                        (Merge::Counter, FieldValue::Uint(a), FieldValue::Uint(b)) => {
                            b > a || (b == a && e.stamp > cur.stamp)
                        }
                        _ => e.stamp > cur.stamp,
                    };
                    if take {
                        out.fields.insert(*k, e.clone());
                    }
                }
                None => {
                    out.fields.insert(*k, e.clone());
                }
            }
        }
        for (k, s) in &h.sets {
            let cur = out.sets.entry(*k).or_default();
            for e in &s.elems {
                if !cur.elems.iter().any(|c| c.dot == e.dot) {
                    cur.elems.push(e.clone());
                }
            }
            for d in &s.removed {
                if !cur.removed.contains(d) {
                    cur.removed.push(*d);
                }
            }
        }
        for (k, e) in &h.custom {
            if out.custom.get(k).is_none_or(|c| e.stamp > c.stamp) {
                out.custom.insert(*k, e.clone());
            }
        }
        let purged = out.state.0 == SecretState::Purged || h.state.0 == SecretState::Purged;
        if h.state.1 > out.state.1 {
            out.state = h.state;
        }
        if purged {
            out.state.0 = SecretState::Purged;
        }
    }
    if out.state.0 == SecretState::Purged {
        // The merged state of a purged secret keeps no content (`sync-protocol.md` § 8.2).
        out.fields.clear();
        out.sets.clear();
        out.custom.clear();
    }
    Ok(out)
}

impl SecretBody {
    /// The edit that creates a copy of the current state of this secret in another locker
    /// (ADR 0103 § 3): every field but the folder, which belongs to its locker, every visible
    /// element of the sets once, and the custom fields under new identifiers. Attachments are
    /// left out: their content is sealed for this locker, see [`SecretBody::attachments`].
    #[must_use]
    pub fn copy_edit(&self) -> SecretEdit {
        let mut add: Vec<(SetKind, SetValue)> = Vec::new();
        for (k, set) in &self.sets {
            if matches!(*k, SetKind::Attachments | SetKind::Logins) {
                continue;
            }
            let first = add.len();
            for v in set.visible() {
                if !add[first..].iter().any(|(_, seen)| seen == v) {
                    add.push((*k, v.clone()));
                }
            }
        }
        // What the user sees: a merge may have left a login twice (§ 8.3).
        add.extend(
            self.logins()
                .into_iter()
                .map(|l| (SetKind::Logins, SetValue::Login(l))),
        );
        SecretEdit {
            copied: true,
            set: self
                .fields
                .iter()
                .filter(|(f, _)| **f != Field::Folder)
                .map(|(f, e)| (*f, e.value.clone()))
                .collect(),
            add,
            set_custom: self
                .custom
                .values()
                .filter_map(|e| e.value.clone().map(|c| (None, c)))
                .collect(),
            ..SecretEdit::default()
        }
    }

    /// The visible attachments of the secret, each once.
    #[must_use]
    pub fn attachments(&self) -> Vec<&AttachmentRef> {
        let mut out: Vec<&AttachmentRef> = Vec::new();
        for v in self
            .sets
            .get(&SetKind::Attachments)
            .into_iter()
            .flat_map(OrSet::visible)
        {
            if let SetValue::Attachment(a) = v {
                if !out.iter().any(|seen| seen.id == a.id) {
                    out.push(a);
                }
            }
        }
        out
    }

    /// What identifies the writes this state comes from, the folder left aside: equal for two
    /// states exactly when no field, set, custom field nor state was written between them. A
    /// reseal or a compaction does not change it. Holds no value of the secret.
    #[must_use]
    pub fn writes(&self) -> SecretWrites {
        let visible = |s: &OrSet| -> BTreeSet<Dot> {
            s.elems
                .iter()
                .map(|e| e.dot)
                .filter(|d| !s.removed.contains(d))
                .collect()
        };
        SecretWrites {
            fields: self
                .fields
                .iter()
                .filter(|(f, _)| **f != Field::Folder)
                .map(|(f, e)| (*f, e.stamp))
                .collect(),
            sets: self
                .sets
                .iter()
                .map(|(k, s)| (*k, visible(s)))
                .filter(|(_, dots)| !dots.is_empty())
                .collect(),
            custom: self
                .custom
                .iter()
                .filter(|(_, e)| e.value.is_some())
                .map(|(id, e)| (*id, e.stamp))
                .collect(),
            state: self.state,
        }
    }
}

/// See [`SecretBody::writes`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretWrites {
    fields: BTreeMap<Field, Stamp>,
    sets: BTreeMap<SetKind, BTreeSet<Dot>>,
    custom: BTreeMap<Id16, Stamp>,
    state: (SecretState, Stamp),
}

/// A change to apply to a secret.
#[derive(Default)]
pub struct SecretEdit {
    /// Fields to set.
    pub set: Vec<(Field, FieldValue)>,
    /// Fields to clear.
    pub clear: Vec<Field>,
    /// Set elements to add.
    pub add: Vec<(SetKind, SetValue)>,
    /// Set elements to remove (every element with this value).
    pub remove: Vec<(SetKind, SetValue)>,
    /// Custom fields to set: existing identifier, or `None` for a new one.
    pub set_custom: Vec<(Option<Id16>, CustomField)>,
    /// Custom fields to delete.
    pub remove_custom: Vec<Id16>,
    /// New state.
    pub state: Option<SecretState>,
    /// The edit copies an existing secret (transfer, import of an export): it may carry as
    /// many logins as a merge can leave, not only [`MAX_LOGINS`].
    pub copied: bool,
}

/// Errors when applying an edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditError {
    /// A field or set is not allowed for the type, or a value is out of bounds.
    NotAllowed,
    /// A required field is missing.
    Incomplete,
    /// The secret is purged.
    Purged,
}

/// Builds the next version of a secret from the merged heads (or nothing, for a creation).
///
/// `stamp` is the stamp of the new operation; `dot` gives the adding point of new elements.
///
/// # Errors
/// [`EditError`].
#[allow(clippy::too_many_arguments)] // each argument is a distinct part of the version
pub fn apply_edit(
    base: Option<&SecretBody>,
    secret_id: Id16,
    secret_type: SecretType,
    parents: Vec<OpId>,
    edit: SecretEdit,
    stamp: Stamp,
    dot: impl Fn(u64) -> Dot,
    mut new_custom_id: impl FnMut() -> Id16,
) -> Result<SecretBody, EditError> {
    let mut body = match base {
        Some(b) => {
            if b.state.0 == SecretState::Purged {
                return Err(EditError::Purged);
            }
            let mut b = b.clone();
            b.parents = parents;
            b.reseal = false;
            b
        }
        None => SecretBody {
            secret_id,
            secret_type,
            parents,
            fields: BTreeMap::new(),
            sets: BTreeMap::new(),
            custom: BTreeMap::new(),
            state: (SecretState::Active, stamp),
            reseal: false,
        },
    };
    let adds_logins = edit.add.iter().any(|(k, _)| *k == SetKind::Logins);
    let edits_logins = adds_logins
        || edit.remove.iter().any(|(k, _)| *k == SetKind::Logins)
        || edit.set.iter().any(|(f, _)| *f == Field::Username)
        || edit.clear.contains(&Field::Username);
    if edits_logins {
        body.tidy_logins();
    } else {
        body.bound_logins();
    }
    for (f, v) in edit.set {
        let spec = field_spec(body.secret_type, f).ok_or(EditError::NotAllowed)?;
        if !kind_matches(spec.kind, &v) {
            return Err(EditError::NotAllowed);
        }
        body.fields.insert(f, FieldEntry { value: v, stamp });
    }
    for f in edit.clear {
        body.fields.remove(&f);
    }
    for (k, v) in edit.remove {
        let target = cbor::encode(&set_value_to_value(&v)).map_err(|_| EditError::NotAllowed)?;
        if let Some(set) = body.sets.get_mut(&k) {
            let dots: Vec<Dot> = set
                .elems
                .iter()
                .filter(|e| cbor::encode(&set_value_to_value(&e.value)).is_ok_and(|x| x == target))
                .map(|e| e.dot)
                .collect();
            for d in dots {
                if !set.removed.contains(&d) {
                    set.removed.push(d);
                }
            }
        }
    }
    for (idx, (k, v)) in (0u64..).zip(edit.add) {
        let spec = set_spec(body.secret_type, k).ok_or(EditError::NotAllowed)?;
        let ok = match (&spec.elem, &v) {
            (ElemKind::Text(max), SetValue::Text(t)) => t.len() <= *max,
            (ElemKind::Attachment, SetValue::Attachment(a)) => {
                a.size <= MAX_ATTACHMENT && a.chunks == chunk_count(a.size)
            }
            (ElemKind::App, SetValue::App(a)) => a.is_valid(),
            (ElemKind::Login, SetValue::Login(l)) => l.is_valid(),
            _ => false,
        };
        if !ok {
            return Err(EditError::NotAllowed);
        }
        body.sets.entry(k).or_default().elems.push(OrElem {
            value: v,
            dot: dot(idx),
        });
    }
    for (id, c) in edit.set_custom {
        if c.label.len() > 256 || c.value.len() > 65_536 {
            return Err(EditError::NotAllowed);
        }
        let id = id.unwrap_or_else(&mut new_custom_id);
        body.custom.insert(
            id,
            CustomEntry {
                value: Some(c),
                stamp,
            },
        );
    }
    for id in edit.remove_custom {
        body.custom.insert(id, CustomEntry { value: None, stamp });
    }
    if let Some(s) = edit.state {
        body.state = (s, stamp);
    }
    if body.state.0 == SecretState::Purged {
        // A purge version carries no content (§ 7.3, § 9.2).
        body.fields.clear();
        body.sets.clear();
        body.custom.clear();
    }
    if body.custom.len() > MAX_CUSTOM {
        return Err(EditError::NotAllowed);
    }
    for (k, s) in &body.sets {
        let max = set_spec(body.secret_type, *k).map_or(0, |s| s.max);
        if s.visible().count() > max {
            return Err(EditError::NotAllowed);
        }
    }
    // A login is written once (§ 8.3). A merge may break this rule, never an edit.
    if edits_logins && !body.logins_are_distinct() {
        return Err(EditError::NotAllowed);
    }
    if adds_logins && !edit.copied && body.logins().len() > MAX_LOGINS {
        return Err(EditError::NotAllowed);
    }
    body.check_required().map_err(|_| EditError::Incomplete)?;
    Ok(body)
}

// -----------------------------------------------------------------------------------------
// LockerBody (§ 7.4)
// -----------------------------------------------------------------------------------------

/// Locker metadata field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LockerField {
    /// Name.
    Name = 1,
    /// Description.
    Description = 2,
    /// Colour index.
    Color = 3,
    /// Icon.
    Icon = 4,
    /// Versions kept per secret.
    KeepVersions = 10,
    /// Quarantine timeout, hours.
    QuarantineTimeoutH = 11,
}

impl LockerField {
    const ALL: [LockerField; 6] = [
        LockerField::Name,
        LockerField::Description,
        LockerField::Color,
        LockerField::Icon,
        LockerField::KeepVersions,
        LockerField::QuarantineTimeoutH,
    ];

    fn check(self, v: &FieldValue) -> bool {
        match (self, v) {
            (LockerField::Name, FieldValue::Text(t)) => !t.is_empty() && t.len() <= 256,
            (LockerField::Description, FieldValue::Text(t)) => t.len() <= 4096,
            (LockerField::Icon, FieldValue::Text(t)) => t.len() <= 64,
            (LockerField::Color, FieldValue::Uint(_)) => true,
            (LockerField::KeepVersions, FieldValue::Uint(n)) => (1..=1000).contains(n),
            (LockerField::QuarantineTimeoutH, FieldValue::Uint(n)) => (1..=2160).contains(n),
            _ => false,
        }
    }
}

/// Locker metadata version.
#[derive(Clone, PartialEq, Eq)]
pub struct LockerBody {
    /// Heads merged by the author.
    pub parents: Vec<OpId>,
    /// Fields.
    pub fields: BTreeMap<LockerField, FieldEntry>,
    /// Folders (format version 3, ADR 0076); key 3, omitted when empty.
    pub folders: Folders,
}

impl LockerBody {
    /// The first format version that can hold this version: 3 if it carries folders.
    #[must_use]
    pub fn min_format_version(&self) -> u16 {
        if self.folders.is_empty() {
            1
        } else {
            3
        }
    }

    /// Canonical value.
    ///
    /// # Errors
    /// [`CborError`].
    pub fn to_value(&self) -> Result<Value, CborError> {
        let mut entries = vec![
            (1, op_ids_value(&self.parents)?),
            (
                2,
                Value::Map(
                    self.fields
                        .iter()
                        .map(|(k, e)| {
                            (
                                Value::Uint(*k as u64),
                                Value::map(vec![
                                    (1, field_to_value(&e.value)),
                                    (2, e.stamp.to_value()),
                                ]),
                            )
                        })
                        .collect(),
                ),
            ),
        ];
        if !self.folders.is_empty() {
            entries.push((3, folders_to_value(&self.folders)));
        }
        Ok(Value::map(entries))
    }

    /// Strict decoding; the name is required.
    ///
    /// # Errors
    /// [`CborError`].
    pub fn from_value(v: &Value) -> Result<Self, CborError> {
        let f = Fields::new(v, &[1, 2, 3])?;
        let parent_items = array_max(f.req(1)?, crate::model::MAX_DEPS)?;
        check_sorted(parent_items)?;
        let Value::Map(fm) = f.req(2)? else {
            return Err(CborError::Malformed);
        };
        let mut fields = BTreeMap::new();
        for (k, e) in fm {
            let n = uint(k)?;
            let lf = LockerField::ALL
                .into_iter()
                .find(|l| *l as u64 == n)
                .ok_or(CborError::Malformed)?;
            let ef = Fields::new(e, &[1, 2])?;
            let value = match ef.req(1)? {
                Value::Text(t) => FieldValue::Text(Zeroizing::new(t.clone())),
                Value::Uint(n) => FieldValue::Uint(*n),
                _ => return Err(CborError::Malformed),
            };
            if !lf.check(&value) {
                return Err(CborError::Malformed);
            }
            fields.insert(
                lf,
                FieldEntry {
                    value,
                    stamp: Stamp::from_value(ef.req(2)?)?,
                },
            );
        }
        if !fields.contains_key(&LockerField::Name) {
            return Err(CborError::Malformed);
        }
        Ok(LockerBody {
            parents: parent_items
                .iter()
                .map(fixed::<48>)
                .collect::<Result<_, _>>()?,
            fields,
            folders: f
                .opt(3)
                .map(folders_from_value)
                .transpose()?
                .unwrap_or_default(),
        })
    }

    /// Applies field changes, refusing invalid values.
    ///
    /// # Errors
    /// [`EditError::NotAllowed`].
    pub fn edit(
        base: Option<&LockerBody>,
        parents: Vec<OpId>,
        set: Vec<(LockerField, FieldValue)>,
        stamp: Stamp,
    ) -> Result<LockerBody, EditError> {
        let mut body = base.cloned().unwrap_or(LockerBody {
            parents: Vec::new(),
            fields: BTreeMap::new(),
            folders: Folders::new(),
        });
        body.parents = parents;
        for (k, v) in set {
            if !k.check(&v) {
                return Err(EditError::NotAllowed);
            }
            body.fields.insert(k, FieldEntry { value: v, stamp });
        }
        if !body.fields.contains_key(&LockerField::Name) {
            return Err(EditError::Incomplete);
        }
        Ok(body)
    }

    /// Applies folder changes (ADR 0076 § 4) on top of `base`, the merge of the heads.
    ///
    /// # Errors
    /// [`EditError::NotAllowed`] if an edit breaks a writer's rule, [`EditError::Incomplete`]
    /// without a base (a locker gets its name first).
    pub fn edit_folders(
        base: Option<&LockerBody>,
        parents: Vec<OpId>,
        edits: Vec<FolderEdit>,
        stamp: Stamp,
    ) -> Result<LockerBody, EditError> {
        let mut body = base.cloned().ok_or(EditError::Incomplete)?;
        body.parents = parents;
        edit_folders(&mut body.folders, edits, stamp)?;
        Ok(body)
    }

    /// The tree shown to the user (ADR 0076 § 3).
    #[must_use]
    pub fn tree(&self) -> FolderTree {
        FolderTree::of(&self.folders)
    }

    /// The locker name.
    #[must_use]
    pub fn name(&self) -> &str {
        match self.fields.get(&LockerField::Name).map(|e| &e.value) {
            Some(FieldValue::Text(t)) => t,
            _ => "",
        }
    }
}

/// Merges locker metadata heads: registers, and folders (ADR 0076).
#[must_use]
pub fn merge_locker(heads: &[LockerBody]) -> Option<LockerBody> {
    let mut out = heads.first()?.clone();
    for h in &heads[1..] {
        for (k, e) in &h.fields {
            if out.fields.get(k).is_none_or(|c| e.stamp > c.stamp) {
                out.fields.insert(*k, e.clone());
            }
        }
        merge_folders(&mut out.folders, &h.folders);
    }
    Some(out)
}

// -----------------------------------------------------------------------------------------
// Index (§ 10)
// -----------------------------------------------------------------------------------------

/// One secret in the index. Holds no sensitive field.
#[derive(Clone, PartialEq, Eq)]
pub struct IndexEntry {
    /// Secret.
    pub secret_id: Id16,
    /// Type.
    pub secret_type: SecretType,
    /// Head versions.
    pub heads: Vec<OpId>,
    /// Title.
    pub title: Zeroizing<String>,
    /// User name.
    pub username: Option<Zeroizing<String>>,
    /// Hosts of the URLs (WHATWG URL Standard, ASCII), sorted.
    pub hosts: Vec<String>,
    /// Tags.
    pub tags: Vec<Zeroizing<String>>,
    /// Favourite.
    pub favorite: bool,
    /// State.
    pub state: SecretState,
    /// Largest stamp.
    pub updated: Stamp,
    /// The `folder` register (format version 3); `None` at the root.
    pub folder: Option<Id16>,
    /// Application links (format version 5), sorted by canonical encoding, each once.
    pub apps: Vec<AppLink>,
    /// Other logins (format version 7), sorted by canonical encoding, each value once.
    pub logins: Vec<Login>,
}

/// Decodes a non-empty sorted array of logins, each once (§ 10, § 16.3).
pub(crate) fn logins_from_value(v: &Value) -> Result<Vec<Login>, CborError> {
    let items = array_max(v, MAX_MERGED_LOGINS)?;
    if items.is_empty() {
        return Err(CborError::Malformed);
    }
    check_sorted(items)?;
    items.iter().map(Login::from_value).collect()
}

/// Host of a URL per the WHATWG URL Standard, in ASCII, or `None`.
#[must_use]
pub fn url_host(url: &str) -> Option<String> {
    url::Url::parse(url)
        .ok()?
        .host_str()
        .filter(|h| !h.is_empty())
        .map(str::to_ascii_lowercase)
}

impl IndexEntry {
    /// Builds the entry of a merged secret.
    #[must_use]
    pub fn of(body: &SecretBody, heads: Vec<OpId>) -> Self {
        let text = |f: Field| match body.fields.get(&f).map(|e| &e.value) {
            Some(FieldValue::Text(t)) => Some(t.clone()),
            _ => None,
        };
        let set_texts = |k: SetKind| -> Vec<Zeroizing<String>> {
            body.sets
                .get(&k)
                .map(|s| {
                    s.visible()
                        .filter_map(|v| match v {
                            SetValue::Text(t) => Some(t.clone()),
                            SetValue::Attachment(_) | SetValue::App(_) | SetValue::Login(_) => None,
                        })
                        .collect()
                })
                .unwrap_or_default()
        };
        let mut hosts: Vec<String> = set_texts(SetKind::Urls)
            .iter()
            .filter_map(|u| url_host(u))
            .collect();
        if body.secret_type.is_connection() {
            // § 10: a connection is found by its host, in lower case.
            if let Some(h) = text(Field::Host) {
                hosts.push(h.to_ascii_lowercase());
            }
        }
        hosts.sort();
        hosts.dedup();
        let mut tags = set_texts(SetKind::Tags);
        tags.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        tags.dedup_by(|a, b| a.as_str() == b.as_str());
        IndexEntry {
            secret_id: body.secret_id,
            secret_type: body.secret_type,
            heads,
            title: text(Field::Title).unwrap_or_default(),
            username: text(Field::Username),
            hosts,
            tags,
            favorite: matches!(
                body.fields.get(&Field::Favorite).map(|e| &e.value),
                Some(FieldValue::Bool(true))
            ),
            state: body.state.0,
            updated: body.updated(),
            folder: body.folder(),
            apps: body.app_links(),
            logins: body.logins(),
        }
    }

    fn to_value(&self) -> Result<Value, CborError> {
        let mut e = vec![
            (1, Value::bytes(&self.secret_id)),
            (2, Value::Uint(self.secret_type as u64)),
            (3, op_ids_value(&self.heads)?),
            (4, Value::text(&self.title)),
            (
                6,
                Value::Array(cbor::sorted(
                    self.hosts.iter().map(|h| Value::text(h)).collect(),
                )?),
            ),
            (
                7,
                Value::Array(cbor::sorted(
                    self.tags.iter().map(|t| Value::text(t)).collect(),
                )?),
            ),
            (8, Value::Bool(self.favorite)),
            (9, Value::Uint(self.state as u64)),
            (10, self.updated.to_value()),
        ];
        if let Some(u) = &self.username {
            e.push((5, Value::text(u)));
        }
        if let Some(f) = &self.folder {
            e.push((11, Value::bytes(f)));
        }
        if !self.apps.is_empty() {
            e.push((
                12,
                Value::Array(cbor::sorted(
                    self.apps.iter().map(AppLink::to_value).collect(),
                )?),
            ));
        }
        if !self.logins.is_empty() {
            e.push((
                13,
                Value::Array(cbor::sorted(
                    self.logins.iter().map(Login::to_value).collect(),
                )?),
            ));
        }
        Ok(Value::map(e))
    }

    fn from_value(v: &Value) -> Result<Self, CborError> {
        let f = Fields::new(v, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13])?;
        let texts = |v: &Value, max_len: usize| -> Result<Vec<String>, CborError> {
            let items = array_max(v, 4096)?;
            check_sorted(items)?;
            items
                .iter()
                .map(|t| text_max(t, max_len).map(str::to_owned))
                .collect()
        };
        Ok(IndexEntry {
            secret_id: fixed::<16>(f.req(1)?)?,
            secret_type: SecretType::from_u64(uint(f.req(2)?)?)?,
            heads: {
                let items = array_max(f.req(3)?, crate::model::MAX_DEPS)?;
                check_sorted(items)?;
                items.iter().map(fixed::<48>).collect::<Result<_, _>>()?
            },
            title: Zeroizing::new(text_max(f.req(4)?, 1024)?.to_owned()),
            username: f
                .opt(5)
                .map(|u| text_max(u, 1024).map(|s| Zeroizing::new(s.to_owned())))
                .transpose()?,
            hosts: texts(f.req(6)?, 2048)?,
            tags: texts(f.req(7)?, 128)?
                .into_iter()
                .map(Zeroizing::new)
                .collect(),
            favorite: boolean(f.req(8)?)?,
            state: match uint_in(f.req(9)?, 0..=2)? {
                0 => SecretState::Active,
                1 => SecretState::Trash,
                _ => SecretState::Purged,
            },
            updated: Stamp::from_value(f.req(10)?)?,
            folder: f.opt(11).map(fixed::<16>).transpose()?,
            apps: match f.opt(12) {
                None => Vec::new(),
                Some(a) => {
                    let items = array_max(a, MAX_APP_LINKS)?;
                    // Omitted when empty, sorted, each once (§ 10).
                    if items.is_empty() {
                        return Err(CborError::Malformed);
                    }
                    check_sorted(items)?;
                    items
                        .iter()
                        .map(AppLink::from_value)
                        .collect::<Result<_, _>>()?
                }
            },
            logins: match f.opt(13) {
                None => Vec::new(),
                Some(a) => logins_from_value(a)?,
            },
        })
    }
}

/// Index fragment of one locker (§ 10). Erased on drop through its fields.
#[derive(Clone, PartialEq, Eq)]
pub struct IndexShard {
    /// Locker.
    pub locker_id: Id16,
    /// Heads of the locker journal when built.
    pub built_from: Vec<OpId>,
    /// Locker name.
    pub name: Zeroizing<String>,
    /// `LockerMetaPut` heads.
    pub meta_heads: Vec<OpId>,
    /// Entries, sorted by secret.
    pub entries: BTreeMap<Id16, IndexEntry>,
    /// Merged folders of the locker (format version 3); key 6, omitted when empty.
    pub folders: Folders,
}

impl IndexShard {
    /// Canonical encoding.
    ///
    /// # Errors
    /// [`CborError`].
    pub fn encode(&self) -> Result<Zeroizing<Vec<u8>>, CborError> {
        let entries = self
            .entries
            .values()
            .map(IndexEntry::to_value)
            .collect::<Result<Vec<_>, _>>()?;
        let mut map = vec![
            (1, Value::bytes(&self.locker_id)),
            (2, op_ids_value(&self.built_from)?),
            (3, Value::text(&self.name)),
            (4, op_ids_value(&self.meta_heads)?),
            (5, Value::Array(entries)),
        ];
        if !self.folders.is_empty() {
            map.push((6, folders_to_value(&self.folders)));
        }
        cbor::encode(&Value::map(map))
    }

    /// Strict decoding.
    ///
    /// # Errors
    /// [`CborError`].
    pub fn decode(bytes: &[u8]) -> Result<Self, CborError> {
        let v = cbor::decode(bytes)?;
        let f = Fields::new(&v, &[1, 2, 3, 4, 5, 6])?;
        let ids = |v: &Value| -> Result<Vec<OpId>, CborError> {
            let items = array_max(v, crate::model::MAX_DEPS)?;
            check_sorted(items)?;
            items.iter().map(fixed::<48>).collect()
        };
        let mut entries = BTreeMap::new();
        let mut last: Option<Id16> = None;
        for e in array_max(f.req(5)?, 1 << 20)? {
            let entry = IndexEntry::from_value(e)?;
            if last.is_some_and(|l| l >= entry.secret_id) {
                return Err(CborError::NonCanonical);
            }
            last = Some(entry.secret_id);
            entries.insert(entry.secret_id, entry);
        }
        Ok(IndexShard {
            locker_id: fixed::<16>(f.req(1)?)?,
            built_from: ids(f.req(2)?)?,
            name: Zeroizing::new(text_max(f.req(3)?, 256)?.to_owned()),
            meta_heads: ids(f.req(4)?)?,
            entries,
            folders: f
                .opt(6)
                .map(folders_from_value)
                .transpose()?
                .unwrap_or_default(),
        })
    }
}

#[cfg(test)]
mod tests;
