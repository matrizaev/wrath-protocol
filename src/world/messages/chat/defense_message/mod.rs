//! Zone-defense announcement (`SMSG_DEFENSE_MESSAGE`, opcode `0x033A`).

use super::ChatError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireSizedNul;

/// Defense announcement with raw area ID and counted NUL-terminated text.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgDefenseMessage {
    /// Raw area identifier.
    pub area: u32,
    /// Counted message bytes excluding the final wire NUL.
    pub message: WireSizedNul,
}

impl SmsgDefenseMessage {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x033A;

    /// Decodes `area:u32, message_length:u32, message_bytes[message_length]`.
    ///
    /// Native `CGChat::OnDefenseMessage` reads area, count, and exactly the
    /// counted data span, but does not validate the span's NUL/count relation.
    /// The pinned wowm `SizedCString` writer includes the final NUL in its count;
    /// no matching `AzerothCore` writer was found. No DBC area restriction applies.
    ///
    /// # Errors
    /// Returns truncation, invalid count/terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChatError> {
        let area = reader.read_u32_le()?;
        let message = WireSizedNul::read_u32_nul_with_minimum_remaining(reader, 0)?;
        Ok(Self { area, message })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChatError> {
        4_usize
            .checked_add(self.message.encoded_u32_nul_len())
            .ok_or(ChatError::LengthOverflow {
                field: "defense message body",
            })
    }

    /// Encodes complete body.
    ///
    /// # Errors
    /// Returns allocation or checked-size errors. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.area)?;
        self.message.write_u32_nul(&mut writer)?;
        Ok(writer.finish())
    }
}
