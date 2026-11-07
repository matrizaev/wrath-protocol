//! `SMSG_NAME_QUERY_RESPONSE` (S→C, opcode 0x0051).

use std::num::NonZeroU8;

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Present-name fields, in wire order after packed GUID and zero result.
///
/// Numeric catalogs remain raw octets. Declined selector is zero when absent;
/// a selected branch preserves its nonzero octet and exactly five raw strings.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct NameQueryFields {
    /// Character name, possibly empty or non-UTF-8.
    pub character_name: WireCString,
    /// Realm name; empty is distinct from an absent response.
    pub realm_name: WireCString,
    /// Raw race catalog value.
    pub race: u8,
    /// Raw sex catalog value.
    pub sex: u8,
    /// Raw class catalog value.
    pub class: u8,
    /// Nonzero selector and five declined forms, or no selected tail.
    pub declined: Option<(NonZeroU8, [WireCString; 5])>,
}

/// Name reply containing packed GUID and raw result-selected payload.
///
/// Nonzero results (including distinct native cache outcomes 2 and 3) carry no
/// tail. Zero carries present-name fields. Encoding canonicalizes packed GUIDs
/// by omitting zero octets, but preserves strings and selectors.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgNameQueryResponse {
    guid: Guid,
    body: NameBody,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum NameBody {
    Missing(NonZeroU8),
    Present(NameQueryFields),
}

impl SmsgNameQueryResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0051;

    /// Constructs nonzero-result reply without a tail.
    pub const fn missing(guid: Guid, result: NonZeroU8) -> Self {
        Self {
            guid,
            body: NameBody::Missing(result),
        }
    }

    /// Constructs zero-result reply with validated strings and derived branch.
    pub const fn present(guid: Guid, fields: NameQueryFields) -> Self {
        Self {
            guid,
            body: NameBody::Present(fields),
        }
    }

    /// Returns semantic GUID (encoded packed in this message).
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Returns raw result octet; zero selects present fields.
    #[must_use]
    pub const fn result(&self) -> u8 {
        match &self.body {
            NameBody::Missing(result) => result.get(),
            NameBody::Present(_) => 0,
        }
    }

    /// Borrows present-name fields, or `None` for nonzero result.
    #[must_use]
    pub const fn present_fields(&self) -> Option<&NameQueryFields> {
        match &self.body {
            NameBody::Missing(_) => None,
            NameBody::Present(fields) => Some(fields),
        }
    }

    /// Decodes complete body, without changing caller state on failure.
    ///
    /// # Errors
    ///
    /// Returns truncation, missing-NUL, trailing-byte or owned-string error.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        let guid = Guid::read_packed(reader)?;
        let message = if let Some(result) = NonZeroU8::new(reader.read_u8()?) {
            Self::missing(guid, result)
        } else {
            let character_name = WireCString::try_from_bytes(reader.c_string()?)?;
            let realm_name = WireCString::try_from_bytes(reader.c_string()?)?;
            let race = reader.read_u8()?;
            let sex = reader.read_u8()?;
            let class = reader.read_u8()?;
            let declined = if let Some(selector) = NonZeroU8::new(reader.read_u8()?) {
                reader.take_with_minimum_remaining(0, 5)?;
                Some((
                    selector,
                    [
                        WireCString::try_from_bytes(reader.c_string()?)?,
                        WireCString::try_from_bytes(reader.c_string()?)?,
                        WireCString::try_from_bytes(reader.c_string()?)?,
                        WireCString::try_from_bytes(reader.c_string()?)?,
                        WireCString::try_from_bytes(reader.c_string()?)?,
                    ],
                ))
            } else {
                None
            };
            Self::present(
                guid,
                NameQueryFields {
                    character_name,
                    realm_name,
                    race,
                    sex,
                    class,
                    declined,
                },
            )
        };
        Ok(message)
    }

    /// Returns checked exact body length; minimum two (missing) or eight (present).
    ///
    /// # Errors
    ///
    /// Returns typed length overflow for unrepresentable aggregate string size.
    pub fn encoded_body_len(&self) -> Result<usize, QueryError> {
        let mut len = self
            .guid
            .encoded_packed_len()
            .checked_add(1)
            .ok_or(QueryError::LengthOverflow)?;
        if let NameBody::Present(fields) = &self.body {
            len = len
                .checked_add(4)
                .and_then(|n| n.checked_add(fields.character_name.as_bytes().len()))
                .and_then(|n| n.checked_add(fields.realm_name.as_bytes().len()))
                .and_then(|n| n.checked_add(2))
                .ok_or(QueryError::LengthOverflow)?;
            if let Some((_, names)) = &fields.declined {
                for name in names {
                    len = len
                        .checked_add(name.encoded_nul_len()?)
                        .ok_or(QueryError::LengthOverflow)?;
                }
            }
        }
        Ok(len)
    }

    /// Encodes privately reserved body; failure exposes no partial output.
    ///
    /// # Errors
    ///
    /// Returns size, string-size, allocation or write error.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u8(self.result())?;
        if let NameBody::Present(fields) = &self.body {
            writer.write_bytes(fields.character_name.as_bytes())?;
            writer.write_u8(0)?;
            writer.write_bytes(fields.realm_name.as_bytes())?;
            writer.write_u8(0)?;
            writer.write_u8(fields.race)?;
            writer.write_u8(fields.sex)?;
            writer.write_u8(fields.class)?;
            if let Some((selector, names)) = &fields.declined {
                writer.write_u8(selector.get())?;
                for name in names {
                    writer.write_bytes(name.as_bytes())?;
                    writer.write_u8(0)?;
                }
            } else {
                writer.write_u8(0)?;
            }
        }
        Ok(writer.finish())
    }
}
