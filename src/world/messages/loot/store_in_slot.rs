//! Wire message: `CMSG_STORE_LOOT_IN_SLOT` (C→S, opcode `0x0109`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Three raw octets emitted by the native `PutLootInSlot` sender.
///
/// Native code derives first octet from current loot-source GUID lookup, then
/// writes two caller-supplied octets. Their application meanings remain opaque.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgStoreLootInSlot {
    /// Exact three-byte body, preserved without interpreting fields.
    pub fields: [u8; 3],
}

impl CmsgStoreLootInSlot {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0109;

    /// Decodes one complete three-octet body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        let mut reader = Reader::new(input);
        let fields = reader.read_array()?;
        reader.finish()?;
        Ok(Self { fields })
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        3
    }

    /// Encodes the three raw octets.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_bytes(&self.fields)?;
        Ok(writer.finish())
    }
}
