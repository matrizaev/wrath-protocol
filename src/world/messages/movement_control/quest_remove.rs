//! Wire message: `CMSG_QUESTLOG_REMOVE_QUEST` (C→S, opcode 0x0194).

use super::MovementControlError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Quest-log removal request, exactly one raw slot octet.
///
/// Slot eligibility and quest state are application policy, not wire validity.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQuestlogRemoveQuest {
    slot: u8,
}

impl CmsgQuestlogRemoveQuest {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0194;

    /// Constructs a request without checking quest-log membership.
    ///
    /// # Errors
    ///
    /// Currently infallible: every slot octet is representable.
    pub const fn try_new(slot: u8) -> Result<Self, MovementControlError> {
        Ok(Self { slot })
    }

    /// Returns the raw quest-log slot.
    #[must_use]
    pub const fn slot(&self) -> u8 {
        self.slot
    }

    /// Decodes exactly one slot; input remains unchanged on failure.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let value = Self {
            slot: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns the exact body size (1).
    ///
    /// # Errors
    ///
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        Ok(1)
    }

    /// Encodes the slot into privately reserved output.
    ///
    /// # Errors
    ///
    /// Returns a write error without exposing partial bytes or changing state.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.slot)?;
        Ok(writer.finish())
    }
}
