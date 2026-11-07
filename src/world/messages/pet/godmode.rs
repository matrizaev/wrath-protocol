//! Pet godmode notification (`SMSG_PETGODMODE`, opcode `0x001D`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server notification carrying one raw octet.
///
/// The native receiver reads the byte and branches on zero versus nonzero for
/// UI handling. Preserve all octets without treating the field as a validated
/// boolean or assigning gameplay meaning.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetGodMode {
    value: u8,
}

impl SmsgPetGodMode {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x001D;

    /// Creates a notification preserving the raw octet.
    pub const fn new(value: u8) -> Self {
        Self { value }
    }

    /// Returns the raw octet.
    #[must_use]
    pub const fn value(&self) -> u8 {
        self.value
    }

    /// Decodes one raw octet from a complete body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PetError> {
        Ok(Self::new(reader.read_u8()?))
    }

    /// Returns fixed one-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        1
    }

    /// Encodes the raw octet unchanged.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u8(self.value)?;
        Ok(writer.finish())
    }
}
