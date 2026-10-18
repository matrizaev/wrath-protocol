//! `CMSG_SUMMON_RESPONSE` (C→S, opcode `0x02AC`).

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client summon response; agreement byte remains raw.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSummonResponse {
    summoner: Guid,
    agree: u8,
}

impl CmsgSummonResponse {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x02AC;

    /// Constructs response without boolean normalization.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(summoner: Guid, agree: u8) -> Result<Self, SpellStateError> {
        Ok(Self { summoner, agree })
    }

    /// Returns full summoner GUID.
    pub const fn summoner(self) -> Guid {
        self.summoner
    }

    /// Returns raw agreement byte.
    #[must_use]
    pub const fn agree(self) -> u8 {
        self.agree
    }

    /// Decodes exact body: full u64 GUID and u8 agreement.
    /// # Errors
    ///
    /// Returns an error if input is truncated, has trailing bytes, or violates the body layout.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let mut reader = Reader::new(input);
        let summoner = Guid::read_full(&mut reader)?;
        let agree = reader.read_u8()?;
        reader.finish()?;
        Self::try_new(summoner, agree)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(9)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.summoner.value())?;
        writer.write_u8(self.agree)?;
        Ok(writer.finish())
    }
}
