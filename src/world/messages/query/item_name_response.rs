//! Wire message: `SMSG_ITEM_NAME_QUERY_RESPONSE` (S→C, opcode 0x02C5).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Item-name response. Key bit 31 selects missing; present inventory type is u32.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgItemNameQueryResponse {
    item_id: u32,
    present: Option<(WireCString, u32)>,
}

impl SmsgItemNameQueryResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02C5;

    /// Constructs a missing response from an unmarked item key.
    ///
    /// # Errors
    /// Returns invalid-key error if bit 31 is set.
    pub fn missing(item_id: u32) -> Result<Self, QueryError> {
        Self::from_parts(item_id, None)
    }

    /// Constructs a present response, retaining raw name and inventory word.
    /// Empty name is distinct from missing.
    ///
    /// # Errors
    /// Returns invalid-key error if bit 31 is set.
    pub fn present(
        item_id: u32,
        name: WireCString,
        inventory_type: u32,
    ) -> Result<Self, QueryError> {
        Self::from_parts(item_id, Some((name, inventory_type)))
    }

    fn from_parts(item_id: u32, present: Option<(WireCString, u32)>) -> Result<Self, QueryError> {
        if item_id & 0x8000_0000 != 0 {
            return Err(QueryError::InvalidTemplateKey { entry: item_id });
        }
        Ok(Self { item_id, present })
    }

    /// Returns unmarked item key.
    #[must_use]
    pub const fn item_id(&self) -> u32 {
        self.item_id
    }

    /// Returns name and raw inventory type; `None` denotes missing item.
    #[must_use]
    pub const fn present_fields(&self) -> Option<&(WireCString, u32)> {
        self.present.as_ref()
    }

    /// Decodes complete body without changing caller input or state on error.
    ///
    /// # Errors
    /// Returns typed truncation, missing-NUL, trailing-byte or string-allocation error.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        let key = reader.read_u32_le()?;
        let present = if key & 0x8000_0000 == 0 {
            Some((
                WireCString::try_from_bytes(reader.c_string()?)?,
                reader.read_u32_le()?,
            ))
        } else {
            None
        };
        Ok(Self {
            item_id: key & 0x7fff_ffff,
            present,
        })
    }

    /// Exact body length: four bytes missing, nine plus name byte length present.
    ///
    /// # Errors
    /// Returns length overflow for unrepresentable aggregate length.
    pub fn encoded_body_len(&self) -> Result<usize, QueryError> {
        match &self.present {
            None => Ok(4),
            Some((name, _)) => 8_usize
                .checked_add(name.encoded_nul_len()?)
                .ok_or(QueryError::LengthOverflow),
        }
    }

    /// Encodes privately reserved output; errors expose no partial body or state change.
    ///
    /// # Errors
    /// Returns typed size or allocation/write error.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(
            self.item_id
                | if self.present.is_none() {
                    0x8000_0000
                } else {
                    0
                },
        )?;
        if let Some((name, inventory_type)) = &self.present {
            writer.write_bytes(name.as_bytes())?;
            writer.write_u8(0)?;
            writer.write_u32_le(*inventory_type)?;
        }
        Ok(writer.finish())
    }
}
