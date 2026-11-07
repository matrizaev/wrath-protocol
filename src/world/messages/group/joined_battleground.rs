//! Battleground-queue group result notification (`0x02E8`).

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server response for a group battleground-queue request.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGroupJoinedBattleground {
    result: i32,
    player: Option<Guid>,
}

impl SmsgGroupJoinedBattleground {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02E8;

    /// Constructs a response with the native GUID tail iff result is `-11` or `-12`.
    ///
    /// # Errors
    /// Returns an error when GUID presence disagrees with native result branches.
    pub fn try_new(result: i32, player: Option<Guid>) -> Result<Self, GroupError> {
        let requires_player = matches!(result, -12 | -11);
        if player.is_some() != requires_player {
            return Err(GroupError::ConditionalFieldMismatch {
                field: "battleground result player GUID",
                selector: u32::from_le_bytes(result.to_le_bytes()),
            });
        }
        Ok(Self { result, player })
    }

    /// Returns raw signed result code.
    #[must_use]
    pub const fn result(self) -> i32 {
        self.result
    }

    /// Returns player GUID for result codes `-11` and `-12`.
    #[must_use]
    pub const fn player(self) -> Option<Guid> {
        self.player
    }

    /// Decodes raw result and native conditional full-GUID tail.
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
        let result = reader.read_i32_le()?;
        let player = if matches!(result, -12 | -11) {
            Some(Guid::read_full(reader)?)
        } else {
            None
        };
        Self::try_new(result, player)
    }

    /// Returns exact body length for selected result branch.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        if self.player.is_some() { 12 } else { 4 }
    }

    /// Encodes raw result and optional native GUID tail.
    ///
    /// # Errors
    /// Returns output-allocation or write errors.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_i32_le(self.result)?;
        if let Some(player) = self.player {
            writer.write_u64_le(player.value())?;
        }
        Ok(writer.finish())
    }
}
