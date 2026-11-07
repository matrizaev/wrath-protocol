//! `SMSG_SUMMON_REQUEST` (S→C, opcode `0x02AB`).

use super::{AreaId, SpellStateError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Summon request with full summoner GUID and raw area/time words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSummonRequest {
    summoner: Guid,
    area: AreaId,
    auto_decline_time: u32,
}

impl SmsgSummonRequest {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02AB;

    /// Constructs request without area-catalog or timer-policy validation.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(
        summoner: Guid,
        area: AreaId,
        auto_decline_time: u32,
    ) -> Result<Self, SpellStateError> {
        Ok(Self {
            summoner,
            area,
            auto_decline_time,
        })
    }

    /// Returns full summoner GUID.
    pub const fn summoner(self) -> Guid {
        self.summoner
    }

    /// Returns raw area identifier.
    pub const fn area(self) -> AreaId {
        self.area
    }

    /// Returns raw auto-decline-time word.
    #[must_use]
    pub const fn auto_decline_time(self) -> u32 {
        self.auto_decline_time
    }

    /// Decodes exact body: full GUID followed by area and time u32 words.
    /// # Errors
    ///
    /// Returns an error if input is truncated, has trailing bytes, or violates the body layout.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellStateError> {
        let summoner = Guid::read_full(reader)?;
        let area = AreaId::new(reader.read_u32_le()?);
        let auto_decline_time = reader.read_u32_le()?;
        Self::try_new(summoner, area, auto_decline_time)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(16)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.summoner.value())?;
        writer.write_u32_le(self.area.value())?;
        writer.write_u32_le(self.auto_decline_time)?;
        Ok(writer.finish())
    }
}
