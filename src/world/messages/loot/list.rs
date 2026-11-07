//! Wire message: `SMSG_LOOT_LIST` (S→C, opcode `0x03F9`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Loot-source notification with two packed GUID fields.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLootList {
    /// Full loot-source GUID.
    pub creature: Guid,
    /// Master-looter GUID encoded as a packed GUID.
    pub master_looter: Guid,
    /// Group-looter GUID encoded as a packed GUID.
    pub group_looter: Guid,
}

impl SmsgLootList {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03F9;

    /// Decodes full source GUID and two mask-prefixed packed GUIDs.
    ///
    /// Packed-GUID selected zero bytes are accepted and canonicalized on write.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LootError> {
        Ok(Self {
            creature: Guid::read_full(reader)?,
            master_looter: Guid::read_packed(reader)?,
            group_looter: Guid::read_packed(reader)?,
        })
    }

    /// Returns checked canonical body length.
    ///
    /// # Errors
    /// Returns a checked-size error if length arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, LootError> {
        8usize
            .checked_add(self.master_looter.encoded_packed_len())
            .and_then(|length| length.checked_add(self.group_looter.encoded_packed_len()))
            .ok_or(LootError::LengthOverflow {
                field: "loot-list body",
            })
    }

    /// Encodes full source GUID followed by canonical packed GUIDs.
    ///
    /// # Errors
    /// Returns checked-size or output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.creature.value())?;
        self.master_looter.write_packed(&mut writer)?;
        self.group_looter.write_packed(&mut writer)?;
        Ok(writer.finish())
    }
}
