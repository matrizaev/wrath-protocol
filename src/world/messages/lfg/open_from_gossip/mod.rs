//! Wire message: `SMSG_OPEN_LFG_DUNGEON_FINDER` (S→C, opcode `0x0515`).

use super::LfgError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server-to-client open-from-gossip request (`0x0515`).
///
/// Native handler reads one little-endian `u32` dungeon slot and passes it to
/// the client UI event. This codec models wire bytes only; slot eligibility is
/// caller policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgOpenLfgDungeonFinder {
    slot: u32,
}

impl SmsgOpenLfgDungeonFinder {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0515;

    /// Creates an open-from-gossip message with raw slot value.
    pub const fn new(slot: u32) -> Self {
        Self { slot }
    }

    /// Raw dungeon slot value.
    #[must_use]
    pub const fn slot(self) -> u32 {
        self.slot
    }

    /// Decodes one complete four-byte body.
    ///
    /// # Errors
    /// Returns a typed read error on truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        Ok(Self {
            slot: reader.read_u32_le()?,
        })
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        4
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns a typed write error if output allocation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, LfgError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.slot)?;
        Ok(writer.finish())
    }
}
