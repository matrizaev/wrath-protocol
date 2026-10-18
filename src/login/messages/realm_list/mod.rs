//! Login protocol-8 realm-list request and reply codecs.
//!
//! Wire messages: `CMD_REALM_LIST_Client` (C→S, opcode `0x10`) and
//! `CMD_REALM_LIST_Server` (S→C, opcode `0x10`).

pub use self::error::RealmListError;
pub use self::reply::SmsgRealmListReply;
pub use self::request::CmsgRealmListRequest;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, WireCString};

mod error;
mod reply;
mod request;

const REALM_LIST_OPCODE: u8 = 0x10;
const SPECIFY_BUILD_BIT: u8 = 0x04;
const MAX_REALM_STRING_LENGTH: usize = 255;
const MINIMUM_REALM_RECORD_LENGTH: usize = 12;
const MINIMUM_BODY_LENGTH: usize = 8;
const MAX_U16_LENGTH: usize = 65_535;

/// Build metadata advertised by one realm; it need not match client build 12340.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AdvertisedBuild {
    version: [u8; 3],
    build: u16,
}

impl AdvertisedBuild {
    /// Constructs raw advertised version bytes and build number.
    pub const fn new(version: [u8; 3], build: u16) -> Self {
        Self { version, build }
    }

    /// Returns major, minor, and patch version bytes.
    #[must_use]
    pub const fn version(self) -> [u8; 3] {
        self.version
    }

    /// Returns the advertised build number without target-version validation.
    #[must_use]
    pub const fn build(self) -> u16 {
        self.build
    }
}

/// Public input fields for constructing one validated realm record.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct RealmFields {
    /// Raw realm type octet.
    pub kind: u8,
    /// Raw locked octet; noncanonical values are preserved.
    pub locked: u8,
    /// Raw flags other than derived `SPECIFY_BUILD` bit `0x04`.
    pub extra_flags: u8,
    /// Raw name bytes, excluding NUL.
    pub name: WireCString,
    /// Raw address bytes, excluding NUL.
    pub address: WireCString,
    /// Raw IEEE-754 population word.
    pub population: F32Bits,
    /// Character count octet.
    pub character_count: u8,
    /// Raw realm category octet.
    pub category: u8,
    /// Realm ID octet.
    pub id: u8,
    /// Optional build selected by flag bit `0x04`.
    pub build: Option<AdvertisedBuild>,
}

/// Validated, lossless realm record from a server realm-list reply.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct Realm {
    kind: u8,
    locked: u8,
    extra_flags: u8,
    name: WireCString,
    address: WireCString,
    population: F32Bits,
    character_count: u8,
    category: u8,
    id: u8,
    build: Option<AdvertisedBuild>,
    encoded_length: usize,
}

impl TryFrom<RealmFields> for Realm {
    type Error = RealmListError;

    /// Validates native string limits and derives the build-selection flag.
    fn try_from(fields: RealmFields) -> Result<Self, Self::Error> {
        if fields.extra_flags & SPECIFY_BUILD_BIT != 0 {
            return Err(RealmListError::InvalidExtraFlags {
                actual: fields.extra_flags,
            });
        }
        validate_realm_string("name", fields.name.as_bytes())?;
        validate_realm_string("address", fields.address.as_bytes())?;

        let mut encoded_length = 10usize;
        encoded_length = encoded_length
            .checked_add(fields.name.encoded_len()?)
            .ok_or(RealmListError::LengthOverflow {
                field: "realm name",
            })?;
        encoded_length = encoded_length
            .checked_add(fields.address.encoded_len()?)
            .ok_or(RealmListError::LengthOverflow {
                field: "realm address",
            })?;
        if fields.build.is_some() {
            encoded_length =
                encoded_length
                    .checked_add(5)
                    .ok_or(RealmListError::LengthOverflow {
                        field: "realm advertised build",
                    })?;
        }

        Ok(Self {
            kind: fields.kind,
            locked: fields.locked,
            extra_flags: fields.extra_flags,
            name: fields.name,
            address: fields.address,
            population: fields.population,
            character_count: fields.character_count,
            category: fields.category,
            id: fields.id,
            build: fields.build,
            encoded_length,
        })
    }
}

impl Realm {
    /// Returns the raw realm type octet.
    #[must_use]
    pub const fn kind(&self) -> u8 {
        self.kind
    }

    /// Returns the raw locked octet.
    #[must_use]
    pub const fn locked(&self) -> u8 {
        self.locked
    }

    /// Returns all raw realm flags, including derived build bit `0x04`.
    #[must_use]
    pub const fn flags(&self) -> u8 {
        match self.build {
            Some(_) => self.extra_flags | SPECIFY_BUILD_BIT,
            None => self.extra_flags,
        }
    }

    /// Returns the raw realm name bytes excluding NUL.
    #[must_use]
    pub fn name(&self) -> &WireCString {
        &self.name
    }

    /// Returns the raw realm address bytes excluding NUL.
    #[must_use]
    pub fn address(&self) -> &WireCString {
        &self.address
    }

    /// Returns the raw population bits.
    pub const fn population(&self) -> F32Bits {
        self.population
    }

    /// Returns the character-count octet.
    #[must_use]
    pub const fn character_count(&self) -> u8 {
        self.character_count
    }

    /// Returns the raw realm category octet.
    #[must_use]
    pub const fn category(&self) -> u8 {
        self.category
    }

    /// Returns the realm ID octet.
    #[must_use]
    pub const fn id(&self) -> u8 {
        self.id
    }

    /// Returns advertised build metadata selected by flag bit `0x04`.
    #[must_use]
    pub const fn build(&self) -> Option<AdvertisedBuild> {
        self.build
    }

    fn read_from(reader: &mut Reader<'_>) -> Result<Self, RealmListError> {
        let kind = reader.read_u8()?;
        let locked = reader.read_u8()?;
        let flags = reader.read_u8()?;
        let name_bytes = WireCString::read_terminated_bytes(reader)?;
        validate_realm_string("name", name_bytes)?;
        let name = WireCString::try_from_bytes(name_bytes)?;
        let address_bytes = WireCString::read_terminated_bytes(reader)?;
        validate_realm_string("address", address_bytes)?;
        let address = WireCString::try_from_bytes(address_bytes)?;
        let population = F32Bits::from_bits(reader.read_u32_le()?);
        let character_count = reader.read_u8()?;
        let category = reader.read_u8()?;
        let id = reader.read_u8()?;
        let build = if flags & SPECIFY_BUILD_BIT != 0 {
            let mut build_reader = reader.subreader(5)?;
            let version = build_reader.read_array::<3>()?;
            let build = build_reader.read_u16_le()?;
            build_reader.finish()?;
            Some(AdvertisedBuild::new(version, build))
        } else {
            None
        };

        Self::try_from(RealmFields {
            kind,
            locked,
            extra_flags: flags & !SPECIFY_BUILD_BIT,
            name,
            address,
            population,
            character_count,
            category,
            id,
            build,
        })
    }

    fn write_to(&self, writer: &mut Writer) -> Result<(), RealmListError> {
        writer.write_u8(self.kind)?;
        writer.write_u8(self.locked)?;
        writer.write_u8(self.flags())?;
        self.name.write_terminated(writer)?;
        self.address.write_terminated(writer)?;
        writer.write_u32_le(self.population.bits())?;
        writer.write_u8(self.character_count)?;
        writer.write_u8(self.category)?;
        writer.write_u8(self.id)?;
        if let Some(build) = self.build {
            writer.write_bytes(&build.version)?;
            writer.write_u16_le(build.build)?;
        }
        Ok(())
    }
}

fn validate_realm_string(field: &'static str, bytes: &[u8]) -> Result<(), RealmListError> {
    if bytes.len() > MAX_REALM_STRING_LENGTH {
        return Err(RealmListError::RealmStringTooLong {
            field,
            actual: bytes.len(),
            maximum: MAX_REALM_STRING_LENGTH,
        });
    }
    Ok(())
}
