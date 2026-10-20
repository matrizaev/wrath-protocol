//! Quest-log slot-swap request (`CMSG_QUESTLOG_SWAP_QUEST`, opcode `0x0193`).

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client request preserving both raw quest-log slot bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQuestLogSwapQuest {
    slot1: u8,
    slot2: u8,
}

impl CmsgQuestLogSwapQuest {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x0193;

    /// Creates a request without slot-range validation.
    pub const fn new(slot1: u8, slot2: u8) -> Self {
        Self { slot1, slot2 }
    }

    /// Returns first raw slot byte.
    #[must_use]
    pub const fn slot1(&self) -> u8 {
        self.slot1
    }

    /// Returns second raw slot byte.
    #[must_use]
    pub const fn slot2(&self) -> u8 {
        self.slot2
    }

    /// Decodes one complete two-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let slot1 = reader.read_u8()?;
        let slot2 = reader.read_u8()?;
        reader.finish()?;
        Ok(Self { slot1, slot2 })
    }

    /// Returns exact fixed body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(2)
    }

    /// Encodes both slot bytes without imposing quest-log policy.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(2)?;
        writer.write_u8(self.slot1)?;
        writer.write_u8(self.slot2)?;
        Ok(writer.finish())
    }
}
