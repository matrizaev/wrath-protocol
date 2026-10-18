//! Wire message: `SMSG_PRE_RESURRECT` (S→C, opcode `0x0494`).

use super::DeathError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Pre-resurrection notification (`SMSG_PRE_RESURRECT`, S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPreResurrect {
    player: Guid,
}

impl SmsgPreResurrect {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0494;

    /// Constructs a notification for the given player GUID.
    pub const fn new(player: Guid) -> Self {
        Self { player }
    }

    /// Player GUID encoded in packed form.
    pub const fn player(&self) -> Guid {
        self.player
    }

    /// Decodes one complete packed-GUID body.
    ///
    /// Selected zero octets are accepted as legal packed-GUID input; encoder
    /// emits canonical packed bytes.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, DeathError> {
        let mut reader = Reader::new(input);
        let value = Self::new(Guid::read_packed(&mut reader)?);
        reader.finish()?;
        Ok(value)
    }

    /// Returns canonical packed-GUID body length.
    ///
    /// # Errors
    /// This length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, DeathError> {
        Ok(self.player.encoded_packed_len())
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, DeathError> {
        let mut writer = Writer::with_capacity(self.player.encoded_packed_len())?;
        self.player.write_packed(&mut writer)?;
        Ok(writer.finish())
    }
}
