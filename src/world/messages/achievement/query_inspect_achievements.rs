//! `CMSG_QUERY_INSPECT_ACHIEVEMENTS` (C→S, opcode `0x046B`).

use super::AchievementError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Inspect-achievements request containing one packed player GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQueryInspectAchievements {
    /// Requested player GUID.
    pub player: Guid,
}

impl CmsgQueryInspectAchievements {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x046B;

    /// Decodes exactly one complete request body.
    ///
    /// # Errors
    /// Returns a typed packed-GUID, truncation, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, AchievementError> {
        let mut reader = Reader::new(input);
        let player = Guid::read_packed(&mut reader)?;
        reader.finish()?;
        Ok(Self { player })
    }

    /// Returns canonical packed-GUID body length.
    ///
    /// # Errors
    /// This bounded GUID length cannot overflow; the fallible result matches
    /// the world payload size API.
    pub fn encoded_body_len(&self) -> Result<usize, AchievementError> {
        Ok(self.player.encoded_packed_len())
    }

    /// Encodes complete request body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output allocation or packed-GUID writer errors; no partial
    /// buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, AchievementError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.player.write_packed(&mut writer)?;
        Ok(writer.finish())
    }
}
