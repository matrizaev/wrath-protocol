//! Raid-instance announcement (`SMSG_RAID_INSTANCE_MESSAGE`, `0x02FA`).

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Raid-instance notification with raw selector and optional welcome bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgRaidInstanceMessage {
    message_type: u32,
    map_id: u32,
    difficulty: u32,
    time_left: u32,
    locked: Option<u8>,
    extended: Option<u8>,
}

impl SmsgRaidInstanceMessage {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02FA;

    /// Constructs a message; selector `4` carries both raw welcome bytes.
    ///
    /// # Errors
    /// Returns an error if optional welcome fields do not match selector `4`.
    pub fn try_new(
        message_type: u32,
        map_id: u32,
        difficulty: u32,
        time_left: u32,
        locked: Option<u8>,
        extended: Option<u8>,
    ) -> Result<Self, GroupError> {
        let welcome = message_type == 4;
        if locked.is_some() != welcome || extended.is_some() != welcome {
            return Err(GroupError::ConditionalFieldMismatch {
                field: "raid-instance welcome bytes",
                selector: message_type,
            });
        }
        Ok(Self {
            message_type,
            map_id,
            difficulty,
            time_left,
            locked,
            extended,
        })
    }

    /// Returns raw message selector.
    #[must_use]
    pub const fn message_type(self) -> u32 {
        self.message_type
    }

    /// Returns raw map identifier.
    #[must_use]
    pub const fn map_id(self) -> u32 {
        self.map_id
    }

    /// Returns raw difficulty word.
    #[must_use]
    pub const fn difficulty(self) -> u32 {
        self.difficulty
    }

    /// Returns raw time-left word.
    #[must_use]
    pub const fn time_left(self) -> u32 {
        self.time_left
    }

    /// Returns raw welcome lock byte when selector is `4`.
    #[must_use]
    pub const fn locked(self) -> Option<u8> {
        self.locked
    }

    /// Returns raw welcome extension byte when selector is `4`.
    #[must_use]
    pub const fn extended(self) -> Option<u8> {
        self.extended
    }

    /// Decodes four raw words and selector-4's two raw octets.
    ///
    /// # Errors
    /// Returns truncation, trailing-byte, or conditional-layout errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        let message_type = reader.read_u32_le()?;
        let map_id = reader.read_u32_le()?;
        let difficulty = reader.read_u32_le()?;
        let time_left = reader.read_u32_le()?;
        let (locked, extended) = if message_type == 4 {
            (Some(reader.read_u8()?), Some(reader.read_u8()?))
        } else {
            (None, None)
        };
        Self::try_new(
            message_type,
            map_id,
            difficulty,
            time_left,
            locked,
            extended,
        )
    }

    /// Returns exact body length for selected layout.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        if self.message_type == 4 { 18 } else { 16 }
    }

    /// Encodes four raw words and conditional welcome bytes.
    ///
    /// # Errors
    /// Returns output-allocation or write errors.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.message_type)?;
        writer.write_u32_le(self.map_id)?;
        writer.write_u32_le(self.difficulty)?;
        writer.write_u32_le(self.time_left)?;
        if let (Some(locked), Some(extended)) = (self.locked, self.extended) {
            writer.write_u8(locked)?;
            writer.write_u8(extended)?;
        }
        Ok(writer.finish())
    }
}
