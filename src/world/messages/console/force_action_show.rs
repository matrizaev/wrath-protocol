//! Wire message: `SMSG_FORCEACTIONSHOW` (S→C, opcode `0x001B`).
//!
//! Native build-12340 receiver reads two little-endian `u32` words in order.
//! Their meanings are unknown, so both fields preserve all raw values. Body
//! decoding requires exactly eight bytes; suffix rejection is local complete-
//! body API policy, not a claim about native EOF behavior.

use super::ConsoleError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Two raw words from the build-12340 `SMSG_FORCEACTIONSHOW` body.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgForceActionShow {
    /// First little-endian `u32` word at body offset zero.
    pub first: u32,
    /// Second little-endian `u32` word at body offset four.
    pub second: u32,
}

impl SmsgForceActionShow {
    /// Server-to-client opcode `0x001B`.
    pub const OPCODE: u16 = 0x001B;

    /// Decodes exactly two little-endian `u32` words from a complete body.
    ///
    /// # Errors
    ///
    /// Returns a typed read error for truncation or trailing bytes. The native
    /// receiver's field reads establish the eight-byte field layout, not native
    /// packet-boundary behavior.
    #[must_use = "handle malformed console body errors"]
    pub fn decode_body(input: &[u8]) -> Result<Self, ConsoleError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ConsoleError> {
        Ok(Self {
            first: reader.read_u32_le()?,
            second: reader.read_u32_le()?,
        })
    }

    /// Encodes both raw words into a fresh eight-byte body.
    ///
    /// # Errors
    ///
    /// Returns a typed output-allocation or checked-size error; no partial
    /// output is exposed on failure.
    #[must_use = "handle console body encoding errors"]
    pub fn encode_body(&self) -> Result<Vec<u8>, ConsoleError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u32_le(self.first)?;
        writer.write_u32_le(self.second)?;
        Ok(writer.finish())
    }

    /// Returns exact body length, eight bytes.
    ///
    /// # Errors
    ///
    /// This fixed-size length is always available; the result type is retained
    /// for the public codec contract and currently returns `Ok`.
    #[must_use = "handle console body length errors"]
    pub const fn encoded_body_len(&self) -> Result<usize, ConsoleError> {
        Ok(8)
    }
}
