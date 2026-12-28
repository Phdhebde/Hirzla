//! Profile operations of the local API (`docs/api-locale.md` § 32): version 25, operation
//! codes 220 to 229. Same frames, same CBOR profile and same strict decoding as the rest of
//! the API (`crate::proto`). The general error codes of § 7 are the only ones used.

use std::collections::BTreeMap;

use hirzla_vault::cbor::{self, array_max, boolean, fixed, text_max, uint, uint_in, Fields, Value};
use hirzla_vault::model::Id16;
use hirzla_vault::secret::Field;
use zeroize::Zeroizing;

use crate::proto::wire::{self, m, tags_from};
use crate::proto::{ErrorCode, MAX_TEXT};

/// Version of the protocol that carries the profile operations.
pub const PROFILE_VERSION: u64 = 25;
/// Operation codes reserved for profiles.
pub const PROFILE_OPS: std::ops::RangeInclusive<u64> = 220..=229;
/// Longest text but the notes on the wire; the vault applies its own, smaller, limits.
const MAX_SHORT: usize = 4096;
/// Most keys of a profile: the title, the notes, the favourite flag and its 13 details.
const MAX_KEYS: usize = 3 + Field::PROFILE.len();

crate::proto::wire::wire_enum! {
    /// Profile operation codes.
    pub enum ProfileOp {
        /// Create a profile.
        ProfileCreate = 220 => "profile_create",
        /// Read a profile, without its notes.
        ProfileRead = 221 => "profile_read",
        /// Set or clear fields of a profile.
        ProfileUpdate = 222 => "profile_update",
    }
}

/// Whether `f` is a text of the profile map (§ 32.2): the title, the notes or a detail.
fn is_text(f: Field) -> bool {
    matches!(f, Field::Title | Field::Notes) || Field::PROFILE.contains(&f)
}

/// The fields of a profile, each present or absent (§ 32.2), under their numbers of
/// `docs/format.md`. Texts are erased on drop.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct ProfileFields {
    /// Title, notes and details.
    texts: BTreeMap<Field, Zeroizing<String>>,
    /// Favourite.
    pub favorite: Option<bool>,
}

impl ProfileFields {
    /// Sets a text; `false` if a profile has no such text.
    #[must_use]
    pub fn set(&mut self, field: Field, value: Zeroizing<String>) -> bool {
        let known = is_text(field);
        if known {
            self.texts.insert(field, value);
        }
        known
    }

    /// A text, if it is present.
    #[must_use]
    pub fn get(&self, field: Field) -> Option<&Zeroizing<String>> {
        self.texts.get(&field)
    }

    /// The texts present, in the order of their numbers.
    pub fn texts(&self) -> impl Iterator<Item = (Field, &Zeroizing<String>)> {
        self.texts.iter().map(|(f, t)| (*f, t))
    }

    /// The texts, taken out.
    #[must_use]
    pub fn into_texts(self) -> BTreeMap<Field, Zeroizing<String>> {
        self.texts
    }

    /// Whether no field is present.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.texts.is_empty() && self.favorite.is_none()
    }

    fn to_value(&self) -> Value {
        let mut e: Vec<(u64, Value)> = self
            .texts
            .iter()
            .map(|(f, t)| (*f as u64, Value::text(t)))
            .collect();
        if let Some(b) = self.favorite {
            e.push((Field::Favorite as u64, Value::Bool(b)));
        }
        Value::map(e)
    }

    fn from_value(v: &Value) -> Result<Self, cbor::CborError> {
        let bad = cbor::CborError::Malformed;
        let Value::Map(entries) = v else {
            return Err(bad);
        };
        let mut out = ProfileFields::default();
        // The decoder already refused a key given twice.
        for (k, value) in entries {
            let field = Field::from_u64(uint(k)?).ok_or(cbor::CborError::Malformed)?;
            if field == Field::Favorite {
                out.favorite = Some(boolean(value)?);
                continue;
            }
            let max = if field == Field::Notes {
                MAX_TEXT
            } else {
                MAX_SHORT
            };
            let text = Zeroizing::new(text_max(value, max)?.to_owned());
            if !out.set(field, text) {
                return Err(cbor::CborError::Malformed);
            }
        }
        Ok(out)
    }
}

/// The card of a profile (§ 32.2): everything but the notes.
#[derive(Clone, PartialEq, Eq)]
pub struct ProfileCard {
    /// Whether the profile is in the trash.
    pub trashed: bool,
    /// Its fields, without the notes.
    pub fields: ProfileFields,
    /// Whether notes are stored.
    pub has_notes: bool,
    /// Tags, sorted.
    pub tags: Vec<Zeroizing<String>>,
}

/// A profile request.
#[derive(Clone, PartialEq, Eq)]
pub enum ProfileRequest {
    /// Create a profile.
    Create {
        /// Locker; the personal locker when absent.
        locker: Option<Id16>,
        /// Fields: a title at least.
        fields: ProfileFields,
        /// Tags.
        tags: Vec<Zeroizing<String>>,
    },
    /// Read a profile.
    Read {
        /// Locker.
        locker: Id16,
        /// Secret.
        id: Id16,
    },
    /// Change a profile.
    Update {
        /// Locker.
        locker: Id16,
        /// Secret.
        id: Id16,
        /// Fields to set.
        set: ProfileFields,
        /// Fields to clear: the notes and the details, never the title.
        clear: Vec<Field>,
    },
}

impl std::fmt::Debug for ProfileRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The operation only: the arguments are personal data.
        write!(f, "ProfileRequest::{}", self.op().name())
    }
}

/// A successful reply to a profile request.
#[derive(Clone, PartialEq, Eq)]
pub enum ProfileReply {
    /// Nothing to return.
    Done,
    /// A profile was created.
    Created {
        /// Its locker.
        locker: Id16,
        /// Its identifier.
        id: Id16,
    },
    /// A profile.
    Card(Box<ProfileCard>),
}

impl std::fmt::Debug for ProfileReply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never print content: names and addresses are not for logs.
        f.write_str(match self {
            ProfileReply::Done => "ProfileReply::Done",
            ProfileReply::Created { .. } => "ProfileReply::Created",
            ProfileReply::Card(_) => "ProfileReply::Card",
        })
    }
}

fn tags_value(tags: &[Zeroizing<String>]) -> Value {
    Value::Array(tags.iter().map(|t| Value::text(t)).collect())
}

/// Whether `ProfileUpdate` may clear `f` (§ 32.3).
fn clearable(f: Field) -> bool {
    f != Field::Title && is_text(f)
}

impl ProfileRequest {
    /// Its operation.
    #[must_use]
    pub fn op(&self) -> ProfileOp {
        match self {
            ProfileRequest::Create { .. } => ProfileOp::ProfileCreate,
            ProfileRequest::Read { .. } => ProfileOp::ProfileRead,
            ProfileRequest::Update { .. } => ProfileOp::ProfileUpdate,
        }
    }

    fn args(&self) -> Value {
        let mut e = Vec::new();
        match self {
            ProfileRequest::Create {
                locker,
                fields,
                tags,
            } => {
                if let Some(l) = locker {
                    e.push((1, Value::bytes(l)));
                }
                e.push((2, fields.to_value()));
                if !tags.is_empty() {
                    e.push((3, tags_value(tags)));
                }
            }
            ProfileRequest::Read { locker, id } => {
                e.push((1, Value::bytes(locker)));
                e.push((2, Value::bytes(id)));
            }
            ProfileRequest::Update {
                locker,
                id,
                set,
                clear,
            } => {
                e.push((1, Value::bytes(locker)));
                e.push((2, Value::bytes(id)));
                if !set.is_empty() {
                    e.push((3, set.to_value()));
                }
                if !clear.is_empty() {
                    let keys = clear.iter().map(|f| Value::Uint(*f as u64)).collect();
                    e.push((4, Value::Array(keys)));
                }
            }
        }
        Value::map(e)
    }

    /// Encodes the request with identifier `id` (client side, tests).
    ///
    /// # Errors
    /// [`ErrorCode::Internal`].
    pub fn encode(&self, id: u64) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
        wire::encode_request(PROFILE_VERSION, id, self.op() as u64, Some(self.args()))
    }

    /// Strict decoding of a profile request. Returns the identifier (0 if unreadable) with
    /// the code to answer on failure.
    ///
    /// # Errors
    /// `(id, code)`.
    pub fn decode(frame: &[u8]) -> Result<(u64, ProfileRequest), (u64, ErrorCode)> {
        wire::decode_request(frame, PROFILE_VERSION, ProfileOp::from_u64, |op, args| {
            Self::decode_args(op, args.ok_or(ErrorCode::Malformed)?)
        })
    }

    fn decode_args(op: ProfileOp, args: &Value) -> Result<ProfileRequest, ErrorCode> {
        match op {
            ProfileOp::ProfileCreate => {
                let f = m(Fields::new(args, &[1, 2, 3]))?;
                let fields = m(f.req(2).and_then(ProfileFields::from_value))?;
                if fields.get(Field::Title).is_none() {
                    return Err(ErrorCode::InvalidInput);
                }
                Ok(ProfileRequest::Create {
                    locker: m(f.opt(1).map(fixed::<16>).transpose())?,
                    fields,
                    tags: m(f.opt(3).map(tags_from).transpose())?.unwrap_or_default(),
                })
            }
            ProfileOp::ProfileRead => {
                let f = m(Fields::new(args, &[1, 2]))?;
                Ok(ProfileRequest::Read {
                    locker: m(f.req(1).and_then(fixed::<16>))?,
                    id: m(f.req(2).and_then(fixed::<16>))?,
                })
            }
            ProfileOp::ProfileUpdate => {
                let f = m(Fields::new(args, &[1, 2, 3, 4]))?;
                let set =
                    m(f.opt(3).map(ProfileFields::from_value).transpose())?.unwrap_or_default();
                let mut clear = Vec::new();
                if let Some(list) = f.opt(4) {
                    for k in m(array_max(list, MAX_KEYS))? {
                        let field = Field::from_u64(m(uint(k))?).ok_or(ErrorCode::InvalidInput)?;
                        if !clearable(field) || clear.contains(&field) {
                            return Err(ErrorCode::InvalidInput);
                        }
                        clear.push(field);
                    }
                }
                // At least one change, and no field both set and cleared.
                if (set.is_empty() && clear.is_empty())
                    || clear.iter().any(|f| set.get(*f).is_some())
                {
                    return Err(ErrorCode::InvalidInput);
                }
                Ok(ProfileRequest::Update {
                    locker: m(f.req(1).and_then(fixed::<16>))?,
                    id: m(f.req(2).and_then(fixed::<16>))?,
                    set,
                    clear,
                })
            }
        }
    }
}

fn card_value(c: &ProfileCard) -> Value {
    Value::map(vec![
        (1, Value::Uint(u64::from(c.trashed))),
        (2, c.fields.to_value()),
        (3, Value::Bool(c.has_notes)),
        (4, tags_value(&c.tags)),
    ])
}

fn card_from(v: &Value) -> Result<ProfileCard, cbor::CborError> {
    let f = Fields::new(v, &[1, 2, 3, 4])?;
    let fields = f.req(2).and_then(ProfileFields::from_value)?;
    // A card never carries the notes: they are read on their own.
    if fields.get(Field::Notes).is_some() {
        return Err(cbor::CborError::Malformed);
    }
    Ok(ProfileCard {
        trashed: f.req(1).and_then(|s| uint_in(s, 0..=1))? == 1,
        fields,
        has_notes: f.req(3).and_then(boolean)?,
        tags: f.req(4).and_then(tags_from)?,
    })
}

impl ProfileReply {
    fn body(&self) -> Option<Value> {
        match self {
            ProfileReply::Done => None,
            ProfileReply::Created { locker, id } => Some(Value::map(vec![
                (1, Value::bytes(locker)),
                (2, Value::bytes(id)),
            ])),
            ProfileReply::Card(c) => Some(card_value(c)),
        }
    }

    /// Encodes a reply (success or refusal) to request `id`.
    ///
    /// # Errors
    /// [`ErrorCode::Internal`].
    pub fn encode(
        id: u64,
        result: &Result<ProfileReply, ErrorCode>,
    ) -> Result<Zeroizing<Vec<u8>>, ErrorCode> {
        wire::encode_general_reply(
            PROFILE_VERSION,
            id,
            result.as_ref().map(Self::body).map_err(|c| *c),
        )
    }

    /// Decodes the reply to a profile request of operation `op` (client side, tests).
    ///
    /// # Errors
    /// [`ErrorCode::Malformed`].
    pub fn decode(
        op: ProfileOp,
        frame: &[u8],
    ) -> Result<(u64, Result<ProfileReply, ErrorCode>), ErrorCode> {
        wire::decode_reply(frame, |r| {
            let bad = |_| ErrorCode::Malformed;
            // A core without profiles answers in its own version.
            if r.status != 0 {
                let code = ErrorCode::from_u64(r.status).ok_or(ErrorCode::Malformed)?;
                return Ok((r.id, Err(code)));
            }
            if r.version != PROFILE_VERSION {
                return Err(ErrorCode::Malformed);
            }
            let id = r.id;
            let reply = match op {
                ProfileOp::ProfileUpdate => {
                    r.empty()?;
                    ProfileReply::Done
                }
                ProfileOp::ProfileCreate => {
                    let b = Fields::new(r.body()?, &[1, 2]).map_err(bad)?;
                    ProfileReply::Created {
                        locker: b.req(1).and_then(fixed::<16>).map_err(bad)?,
                        id: b.req(2).and_then(fixed::<16>).map_err(bad)?,
                    }
                }
                ProfileOp::ProfileRead => {
                    ProfileReply::Card(Box::new(card_from(r.body()?).map_err(bad)?))
                }
            };
            Ok((id, Ok(reply)))
        })
    }
}
