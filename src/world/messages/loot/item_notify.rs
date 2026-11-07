//! Wire message: `SMSG_LOOT_ITEM_NOTIFY` (S→C, opcode `0x0164`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Item-notification body observed by native client reader.
///
/// Two bytes and one word have no separately reviewed semantic labels; retain
/// their full raw values. Final field is NUL-terminated non-UTF-8 bytes.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLootItemNotify {
    /// Full loot-source GUID.
    pub source: Guid,
    /// First uninterpreted notification byte.
    pub unknown_0: u8,
    /// Second uninterpreted notification byte.
    pub unknown_1: u8,
    /// Uninterpreted little-endian word.
    pub unknown_word: u32,
    /// Raw NUL-terminated text bytes, excluding terminator.
    pub text: WireCString,
}

impl SmsgLootItemNotify {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0164;

    /// Decodes fields through final NUL-terminated byte string.
    ///
    /// The native destination buffer is 64 bytes; that local truncation buffer
    /// is not imposed as a protocol validity cap.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, trailing-byte, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LootError> {
        let source = Guid::read_full(reader)?;
        let unknown_0 = reader.read_u8()?;
        let unknown_1 = reader.read_u8()?;
        let unknown_word = reader.read_u32_le()?;
        let text = WireCString::try_from_bytes(WireCString::read_terminated_bytes(reader)?)?;
        Ok(Self {
            source,
            unknown_0,
            unknown_1,
            unknown_word,
            text,
        })
    }

    /// Returns checked body length including final NUL.
    ///
    /// # Errors
    /// Returns string-length or body-length overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, LootError> {
        14usize
            .checked_add(self.text.encoded_nul_len()?)
            .ok_or(LootError::LengthOverflow {
                field: "loot item notification body",
            })
    }

    /// Encodes the observed raw fields and NUL-terminated text.
    ///
    /// # Errors
    /// Returns checked-size, string, or output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.source.value())?;
        writer.write_u8(self.unknown_0)?;
        writer.write_u8(self.unknown_1)?;
        writer.write_u32_le(self.unknown_word)?;
        self.text.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}
