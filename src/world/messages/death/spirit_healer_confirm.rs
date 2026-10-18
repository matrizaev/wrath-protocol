//! Wire message: `SMSG_SPIRIT_HEALER_CONFIRM` (S→C, opcode `0x0222`).

use super::DeathError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Spirit-healer confirmation (`SMSG_SPIRIT_HEALER_CONFIRM`, S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpiritHealerConfirm {
    guid: Guid,
}

impl SmsgSpiritHealerConfirm {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0222;

    /// Constructs a confirmation for the given full spirit-healer GUID.
    pub const fn new(guid: Guid) -> Self {
        Self { guid }
    }

    /// Full spirit-healer GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, DeathError> {
        let mut reader = Reader::new(input);
        let value = Self::new(Guid::read_full(&mut reader)?);
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, DeathError> {
        Ok(8)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, DeathError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
