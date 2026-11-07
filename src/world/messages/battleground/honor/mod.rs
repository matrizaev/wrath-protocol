//! Inspect-honor request and response layouts for shared opcode `0x02D6`.

use super::BattlegroundError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// `MSG_INSPECT_HONOR_STATS` (S→C, opcode `0x02D6`), 25-byte response.
///
/// Native reads one `u8`, two `u16`s, then three `u32`s after GUID.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInspectHonorStats {
    /// Inspected player's complete GUID.
    pub player: Guid,
    /// Lifetime-highest-rank byte.
    pub lifetime_highest_rank: u8,
    /// Honorable-kill count today.
    pub honorable_kills_today: u16,
    /// Honorable-kill count yesterday.
    pub honorable_kills_yesterday: u16,
    /// Honor earned today.
    pub honor_today: u32,
    /// Honor earned yesterday.
    pub honor_yesterday: u32,
    /// Lifetime honorable-kill count.
    pub lifetime_honorable_kills: u32,
}

impl SmsgInspectHonorStats {
    /// Decodes the exact 25-byte native response.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            player: Guid::new(reader.read_u64_le()?),
            lifetime_highest_rank: reader.read_u8()?,
            honorable_kills_today: reader.read_u16_le()?,
            honorable_kills_yesterday: reader.read_u16_le()?,
            honor_today: reader.read_u32_le()?,
            honor_yesterday: reader.read_u32_le()?,
            lifetime_honorable_kills: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Encodes the response in native field order.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.player.value())?;
        writer.write_u8(self.lifetime_highest_rank)?;
        writer.write_u16_le(self.honorable_kills_today)?;
        writer.write_u16_le(self.honorable_kills_yesterday)?;
        writer.write_u32_le(self.honor_today)?;
        writer.write_u32_le(self.honor_yesterday)?;
        writer.write_u32_le(self.lifetime_honorable_kills)?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(25)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(25)?)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x02D6;
}
