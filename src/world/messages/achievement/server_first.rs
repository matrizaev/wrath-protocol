//! `SMSG_SERVER_FIRST_ACHIEVEMENT` (S→C, opcode `0x0498`).

use super::AchievementError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Native server-first handler's bounded name field, including wire NUL.
pub const SERVER_FIRST_NAME_MAXIMUM_WIRE_BYTES: usize = 96;

/// Maximum server-first name content bytes before its required wire NUL.
pub const SERVER_FIRST_NAME_MAXIMUM_BYTES: usize = SERVER_FIRST_NAME_MAXIMUM_WIRE_BYTES - 1;

/// Server-first achievement notification body.
///
/// Wire layout: bounded NUL-terminated raw name, full eight-byte player GUID,
/// raw `u32` achievement ID, and raw `u32` link type. Native reads the final
/// word as a `u32` and branches on zero/nonzero; all values are preserved.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgServerFirstAchievement {
    name: WireCString,
    player: Guid,
    achievement_id: u32,
    link_type: u32,
}

impl SmsgServerFirstAchievement {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0498;

    /// Constructs a notification after enforcing the native 96-byte name buffer.
    ///
    /// # Errors
    /// Returns [`AchievementError::NameTooLong`] for more than 95 content bytes.
    pub fn try_new(
        name: WireCString,
        player: Guid,
        achievement_id: u32,
        link_type: u32,
    ) -> Result<Self, AchievementError> {
        validate_name(&name)?;
        Ok(Self {
            name,
            player,
            achievement_id,
            link_type,
        })
    }

    /// Borrows raw name bytes without UTF-8 interpretation.
    #[must_use]
    pub fn name(&self) -> &WireCString {
        &self.name
    }

    /// Returns full player GUID.
    pub const fn player(&self) -> Guid {
        self.player
    }

    /// Returns raw achievement ID.
    #[must_use]
    pub const fn achievement_id(&self) -> u32 {
        self.achievement_id
    }

    /// Returns exact raw link-type word; native uses zero/nonzero semantics.
    #[must_use]
    pub const fn link_type(&self) -> u32 {
        self.link_type
    }

    /// Decodes the name within native buffer width while reserving the fixed
    /// 16-byte GUID/ID/link suffix.
    ///
    /// # Errors
    /// Returns typed truncation, missing-terminator, allocation, or trailing
    /// errors. No bytes beyond the native name buffer are accepted as a name.
    pub fn decode_body(input: &[u8]) -> Result<Self, AchievementError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AchievementError> {
        let name = WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(
            reader,
            SERVER_FIRST_NAME_MAXIMUM_WIRE_BYTES,
            16,
        )?;
        let player = Guid::read_full(reader)?;
        let achievement_id = reader.read_u32_le()?;
        let link_type = reader.read_u32_le()?;
        Self::try_new(name, player, achievement_id, link_type)
    }

    /// Returns checked complete-body length, including name terminator.
    ///
    /// # Errors
    /// Returns [`AchievementError::LengthOverflow`] if checked size arithmetic
    /// exceeds platform capacity.
    pub fn encoded_body_len(&self) -> Result<usize, AchievementError> {
        self.name
            .encoded_nul_len()?
            .checked_add(16)
            .ok_or(AchievementError::LengthOverflow {
                field: "SMSG_SERVER_FIRST_ACHIEVEMENT body",
            })
    }

    /// Encodes complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or writer errors; no partial buffer
    /// escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, AchievementError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.name.write_terminated(&mut writer)?;
        writer.write_u64_le(self.player.value())?;
        writer.write_u32_le(self.achievement_id)?;
        writer.write_u32_le(self.link_type)?;
        Ok(writer.finish())
    }
}

fn validate_name(name: &WireCString) -> Result<(), AchievementError> {
    if name.as_bytes().len() > SERVER_FIRST_NAME_MAXIMUM_BYTES {
        return Err(AchievementError::NameTooLong {
            actual: name.as_bytes().len(),
            maximum: SERVER_FIRST_NAME_MAXIMUM_BYTES,
        });
    }
    Ok(())
}
