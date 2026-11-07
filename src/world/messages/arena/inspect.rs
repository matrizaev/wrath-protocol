use super::error::ArenaError;
use super::wire::{read_guid, write_guid};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client arena-team inspect request (`0x0377`, C→S body).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgInspectArenaTeamsClient {
    target: Guid,
}

impl CmsgInspectArenaTeamsClient {
    /// Native client/server opcode.
    pub const OPCODE: u32 = 0x0377;

    /// Creates a request for the complete target GUID.
    pub const fn new(target: Guid) -> Self {
        Self { target }
    }

    /// Target player GUID.
    pub const fn target(self) -> Guid {
        self.target
    }

    /// Decodes exactly one full GUID.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::new(read_guid(&mut reader)?);
        reader.finish()?;
        Ok(value)
    }

    /// Exact fixed request length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(8)
    }

    /// Encodes the full target GUID.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(8)?;
        write_guid(&mut writer, self.target)?;
        Ok(writer.finish())
    }
}

/// Server arena-team inspect record (`0x0377`, S→C body).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInspectArenaTeamsServer {
    target: Guid,
    slot: u8,
    words: [u32; 6],
}

impl SmsgInspectArenaTeamsServer {
    /// Native client/server opcode.
    pub const OPCODE: u16 = 0x0377;

    /// Creates a response, retaining unknown slot and statistic words.
    pub const fn new(target: Guid, slot: u8, words: [u32; 6]) -> Self {
        Self {
            target,
            slot,
            words,
        }
    }

    /// Target player GUID.
    pub const fn target(self) -> Guid {
        self.target
    }

    /// Raw arena-team slot byte.
    #[must_use]
    pub const fn slot(self) -> u8 {
        self.slot
    }

    /// Team ID, rating, member weekly games/wins, member season games, personal rating.
    #[must_use]
    pub const fn words(self) -> [u32; 6] {
        self.words
    }

    /// Decodes full GUID, slot byte, and six raw statistic words.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ArenaError> {
        let target = read_guid(reader)?;
        let slot = reader.read_u8()?;
        let mut words = [0; 6];
        for word in &mut words {
            *word = reader.read_u32_le()?;
        }
        Ok(Self::new(target, slot, words))
    }

    /// Exact fixed response length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(33)
    }

    /// Encodes target GUID, slot, and six raw words.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(33)?;
        write_guid(&mut writer, self.target)?;
        writer.write_u8(self.slot)?;
        for word in self.words {
            writer.write_u32_le(word)?;
        }
        Ok(writer.finish())
    }
}
