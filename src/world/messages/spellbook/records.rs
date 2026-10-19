//! Shared talent records carried by spellbook messages.

use super::TalentId;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Talent identifier and raw highest-rank byte in talent information records.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct InspectTalent {
    /// Lossless talent identifier.
    pub talent: TalentId,
    /// Raw rank byte; no gameplay range is imposed.
    pub max_rank: u8,
}

impl InspectTalent {
    pub(super) fn read(reader: &mut Reader<'_>) -> Result<Self, crate::codec::ReadError> {
        Ok(Self {
            talent: TalentId::new(reader.read_u32_le()?),
            max_rank: reader.read_u8()?,
        })
    }

    pub(super) fn write(self, writer: &mut Writer) -> Result<(), crate::codec::WriteError> {
        writer.write_u32_le(self.talent.value())?;
        writer.write_u8(self.max_rank)
    }
}

/// Talent identifier and raw rank word in preview requests.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct PreviewTalent {
    /// Lossless talent identifier.
    pub talent: TalentId,
    /// Raw requested rank word.
    pub rank: u32,
}

impl PreviewTalent {
    pub(super) fn read(reader: &mut Reader<'_>) -> Result<Self, crate::codec::ReadError> {
        Ok(Self {
            talent: TalentId::new(reader.read_u32_le()?),
            rank: reader.read_u32_le()?,
        })
    }

    pub(super) fn write(self, writer: &mut Writer) -> Result<(), crate::codec::WriteError> {
        writer.write_u32_le(self.talent.value())?;
        writer.write_u32_le(self.rank)
    }
}
