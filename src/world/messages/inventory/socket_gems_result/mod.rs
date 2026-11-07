//! Wire message `SMSG_SOCKET_GEMS_RESULT` (S→C, opcode `0x050B`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

const ENCHANTMENT_COUNT: usize = 4;
const BODY_LEN: usize = 24;

/// Item identifier and raw enchantment values returned after socket updates.
///
/// Native client reads four u32 values after the full item GUID. `AzerothCore`
/// writes enchantment slots 2 through 5 inclusive: three socket slots and
/// the bonus enchantment. This codec preserves values without gameplay rules.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSocketGemsResult {
    /// Full item GUID.
    pub item_guid: Guid,
    /// Four raw u32 enchantment values in wire order.
    pub enchantments: [u32; ENCHANTMENT_COUNT],
}

impl SmsgSocketGemsResult {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x050B;

    /// Constructs the message with four raw enchantment values.
    pub const fn new(item_guid: Guid, enchantments: [u32; ENCHANTMENT_COUNT]) -> Self {
        Self {
            item_guid,
            enchantments,
        }
    }

    /// Decodes one complete 24-byte body.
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
        let item_guid = Guid::new(reader.read_u64_le()?);
        let enchantments = [
            reader.read_u32_le()?,
            reader.read_u32_le()?,
            reader.read_u32_le()?,
            reader.read_u32_le()?,
        ];
        Ok(Self::new(item_guid, enchantments))
    }

    /// Returns exact fixed body length, 24 bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        Ok(BODY_LEN)
    }

    /// Encodes the full item GUID followed by four little-endian u32 values.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(BODY_LEN)?;
        writer.write_u64_le(self.item_guid.value())?;
        for enchantment in self.enchantments {
            writer.write_u32_le(enchantment)?;
        }
        Ok(writer.finish())
    }
}
