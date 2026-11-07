//! Wire message: `SMSG_GAMEOBJECT_QUERY_RESPONSE` (S→C, opcode 0x005F).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, WireCString};

/// Present gameobject template, in native wire order. IDs/flags remain raw words.
/// Fixed arrays enforce cardinality; validated strings exclude interior NULs.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GameObjectTemplate {
    /// Raw gameobject type; no content-membership restriction.
    pub object_type: u32,
    /// Display identifier.
    pub display_id: u32,
    /// Four localized name slots, including explicitly empty slots.
    pub names: [WireCString; 4],
    /// Icon name.
    pub icon_name: WireCString,
    /// Cast-bar caption.
    pub cast_bar_caption: WireCString,
    /// Uninterpreted final string.
    pub unknown: WireCString,
    /// Exactly 24 type-dependent data words, not the reference's six.
    pub data: [u32; 24],
    /// Size as lossless IEEE-754 bits; no gameplay finiteness rule.
    pub size: F32Bits,
    /// Six quest-item identifiers.
    pub quest_items: [u32; 6],
}

/// Key bit 31 selects missing; other keys require the complete Wrath template.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGameobjectQueryResponse {
    entry: u32,
    template: Option<GameObjectTemplate>,
}

impl SmsgGameobjectQueryResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x005F;

    /// Constructs missing response from unmarked key.
    ///
    /// # Errors
    /// Returns invalid-key error if bit 31 is set.
    pub fn missing(entry: u32) -> Result<Self, QueryError> {
        Self::from_parts(entry, None)
    }

    /// Constructs present response. All scalar bit patterns and empty strings survive.
    ///
    /// # Errors
    /// Returns invalid-key error if bit 31 is set.
    pub fn present(entry: u32, template: GameObjectTemplate) -> Result<Self, QueryError> {
        Self::from_parts(entry, Some(template))
    }

    fn from_parts(entry: u32, template: Option<GameObjectTemplate>) -> Result<Self, QueryError> {
        if entry & 0x8000_0000 != 0 {
            return Err(QueryError::InvalidTemplateKey { entry });
        }
        Ok(Self { entry, template })
    }

    /// Returns unmarked entry key.
    #[must_use]
    pub const fn entry(&self) -> u32 {
        self.entry
    }

    /// Borrows complete present template; `None` denotes missing.
    #[must_use]
    pub const fn template(&self) -> Option<&GameObjectTemplate> {
        self.template.as_ref()
    }

    /// Decodes complete body: four-byte missing, or minimum 143-byte present form.
    /// Strings are raw NUL-terminated bytes, followed by fixed arrays (no wire counts).
    /// Failure leaves input/caller state unchanged.
    ///
    /// # Errors
    /// Returns typed truncation, missing terminator, trailing bytes or allocation error.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let response = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(response)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        let key = reader.read_u32_le()?;
        let template = if key & 0x8000_0000 == 0 {
            let object_type = reader.read_u32_le()?;
            let display_id = reader.read_u32_le()?;
            let names = [
                WireCString::try_from_bytes(reader.c_string()?)?,
                WireCString::try_from_bytes(reader.c_string()?)?,
                WireCString::try_from_bytes(reader.c_string()?)?,
                WireCString::try_from_bytes(reader.c_string()?)?,
            ];
            let icon_name = WireCString::try_from_bytes(reader.c_string()?)?;
            let cast_bar_caption = WireCString::try_from_bytes(reader.c_string()?)?;
            let unknown = WireCString::try_from_bytes(reader.c_string()?)?;
            let mut data = [0; 24];
            for word in &mut data {
                *word = reader.read_u32_le()?;
            }
            let size = F32Bits::from_bits(reader.read_u32_le()?);
            let mut quest_items = [0; 6];
            for word in &mut quest_items {
                *word = reader.read_u32_le()?;
            }
            Some(GameObjectTemplate {
                object_type,
                display_id,
                names,
                icon_name,
                cast_bar_caption,
                unknown,
                data,
                size,
                quest_items,
            })
        } else {
            None
        };
        Ok(Self {
            entry: key & 0x7fff_ffff,
            template,
        })
    }

    /// Returns checked exact body size: four or 143 plus all string content bytes.
    ///
    /// # Errors
    /// Returns aggregate length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, QueryError> {
        let Some(template) = &self.template else {
            return Ok(4);
        };
        template
            .names
            .iter()
            .chain([
                &template.icon_name,
                &template.cast_bar_caption,
                &template.unknown,
            ])
            .try_fold(136_usize, |size, text| {
                size.checked_add(text.encoded_nul_len()?)
                    .ok_or(QueryError::LengthOverflow)
            })
    }

    /// Encodes privately reserved body. Errors expose no partial bytes or state changes.
    ///
    /// # Errors
    /// Returns checked size or output-allocation/write error.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(
            self.entry
                | if self.template.is_none() {
                    0x8000_0000
                } else {
                    0
                },
        )?;
        if let Some(template) = &self.template {
            writer.write_u32_le(template.object_type)?;
            writer.write_u32_le(template.display_id)?;
            for text in template.names.iter().chain([
                &template.icon_name,
                &template.cast_bar_caption,
                &template.unknown,
            ]) {
                writer.write_bytes(text.as_bytes())?;
                writer.write_u8(0)?;
            }
            for word in template.data {
                writer.write_u32_le(word)?;
            }
            writer.write_u32_le(template.size.bits())?;
            for word in template.quest_items {
                writer.write_u32_le(word)?;
            }
        }
        Ok(writer.finish())
    }
}
