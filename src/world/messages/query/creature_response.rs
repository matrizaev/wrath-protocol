//! Wire message: `SMSG_CREATURE_QUERY_RESPONSE` (S→C, opcode 0x0061).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, WireCString};

/// Complete present Wrath creature template. Catalog identifiers and flags stay raw.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CreatureTemplate {
    /// Four localized name slots.
    pub names: [WireCString; 4],
    /// Subname/title, possibly empty.
    pub sub_name: WireCString,
    /// Icon/description string.
    pub icon_name: WireCString,
    /// Raw type flags, including unknown bits.
    pub type_flags: u32,
    /// Creature type identifier.
    pub creature_type: u32,
    /// Full u32 family identifier; never narrowed to u8.
    pub family: u32,
    /// Raw rank word.
    pub rank: u32,
    /// Two kill-credit identifiers.
    pub kill_credit: [u32; 2],
    /// Four model identifiers.
    pub display_ids: [u32; 4],
    /// Lossless health multiplier word.
    pub health_multiplier: F32Bits,
    /// Lossless mana multiplier word.
    pub mana_multiplier: F32Bits,
    /// Raw zero/nonzero octet; not normalized to bool.
    pub racial_leader: u8,
    /// Six quest-item identifiers.
    pub quest_items: [u32; 6],
    /// Movement-information identifier.
    pub movement_id: u32,
}

/// Missing/present response selected only by key bit 31, never remaining length.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCreatureQueryResponse {
    entry: u32,
    template: Option<CreatureTemplate>,
}

impl SmsgCreatureQueryResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0061;

    /// Constructs missing response from unmarked key.
    ///
    /// # Errors
    /// Returns invalid-key error if bit 31 is set.
    pub fn missing(entry: u32) -> Result<Self, QueryError> {
        Self::from_parts(entry, None)
    }

    /// Constructs complete present response.
    ///
    /// # Errors
    /// Returns invalid-key error if bit 31 is set.
    pub fn present(entry: u32, template: CreatureTemplate) -> Result<Self, QueryError> {
        Self::from_parts(entry, Some(template))
    }

    fn from_parts(entry: u32, template: Option<CreatureTemplate>) -> Result<Self, QueryError> {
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

    /// Borrows present template; `None` denotes missing.
    #[must_use]
    pub const fn template(&self) -> Option<&CreatureTemplate> {
        self.template.as_ref()
    }

    /// Decodes complete body: four bytes missing, minimum 87 present.
    /// Six raw NUL strings precede fixed scalar/array fields; no counts on wire.
    /// Errors leave input/caller state unchanged.
    ///
    /// # Errors
    /// Returns typed truncation, missing NUL, trailing-byte or allocation error.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let response = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(response)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        let key = reader.read_u32_le()?;
        let template = if key & 0x8000_0000 == 0 {
            let names = [
                WireCString::try_from_bytes(reader.c_string()?)?,
                WireCString::try_from_bytes(reader.c_string()?)?,
                WireCString::try_from_bytes(reader.c_string()?)?,
                WireCString::try_from_bytes(reader.c_string()?)?,
            ];
            let sub_name = WireCString::try_from_bytes(reader.c_string()?)?;
            let icon_name = WireCString::try_from_bytes(reader.c_string()?)?;
            let type_flags = reader.read_u32_le()?;
            let creature_type = reader.read_u32_le()?;
            let family = reader.read_u32_le()?;
            let rank = reader.read_u32_le()?;
            let kill_credit = [reader.read_u32_le()?, reader.read_u32_le()?];
            let mut display_ids = [0; 4];
            for word in &mut display_ids {
                *word = reader.read_u32_le()?;
            }
            let health_multiplier = F32Bits::from_bits(reader.read_u32_le()?);
            let mana_multiplier = F32Bits::from_bits(reader.read_u32_le()?);
            let racial_leader = reader.read_u8()?;
            let mut quest_items = [0; 6];
            for word in &mut quest_items {
                *word = reader.read_u32_le()?;
            }
            let movement_id = reader.read_u32_le()?;
            Some(CreatureTemplate {
                names,
                sub_name,
                icon_name,
                type_flags,
                creature_type,
                family,
                rank,
                kill_credit,
                display_ids,
                health_multiplier,
                mana_multiplier,
                racial_leader,
                quest_items,
                movement_id,
            })
        } else {
            None
        };
        Ok(Self {
            entry: key & 0x7fff_ffff,
            template,
        })
    }

    /// Returns checked exact body length: four or 87 plus string-content bytes.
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
            .chain([&template.sub_name, &template.icon_name])
            .try_fold(81_usize, |size, text| {
                size.checked_add(text.encoded_nul_len()?)
                    .ok_or(QueryError::LengthOverflow)
            })
    }

    /// Encodes privately reserved output. Errors expose no partial body or state changes.
    ///
    /// # Errors
    /// Returns checked length or allocation/write error.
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
            for text in template
                .names
                .iter()
                .chain([&template.sub_name, &template.icon_name])
            {
                writer.write_bytes(text.as_bytes())?;
                writer.write_u8(0)?;
            }
            for word in [
                template.type_flags,
                template.creature_type,
                template.family,
                template.rank,
            ] {
                writer.write_u32_le(word)?;
            }
            for word in template.kill_credit {
                writer.write_u32_le(word)?;
            }
            for word in template.display_ids {
                writer.write_u32_le(word)?;
            }
            writer.write_u32_le(template.health_multiplier.bits())?;
            writer.write_u32_le(template.mana_multiplier.bits())?;
            writer.write_u8(template.racial_leader)?;
            for word in template.quest_items {
                writer.write_u32_le(word)?;
            }
            writer.write_u32_le(template.movement_id)?;
        }
        Ok(writer.finish())
    }
}
