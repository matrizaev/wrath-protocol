//! Wire message `SMSG_EQUIPMENT_SET_USE_RESULT` (S→C, opcode `0x04D6`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server result byte for an equipment-set use request.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgEquipmentSetUseResult {
    /// Raw result selector; application meanings are not interpreted here.
    pub result: u8,
}

impl SmsgEquipmentSetUseResult {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04D6;

    /// Constructs a result while preserving its raw selector.
    pub const fn new(result: u8) -> Self {
        Self { result }
    }

    /// Decodes one complete body containing exactly one raw result octet.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, InventoryError> {
        Ok(Self::new(reader.read_u8()?))
    }

    /// Returns fixed body length, one byte.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        1
    }

    /// Encodes one raw result octet without opcode or frame header.
    ///
    /// # Errors
    /// Returns a typed output-allocation error. No partial buffer escapes on
    /// failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u8(self.result)?;
        Ok(writer.finish())
    }
}
