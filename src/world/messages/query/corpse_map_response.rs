//! Wire message: `SMSG_CORPSE_MAP_POSITION_QUERY_RESPONSE` (S→C, opcode 0x04B7).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::F32Bits;

/// Four ordered, uninterpreted IEEE-754 words (16 little-endian body bytes).
///
/// No finiteness, coordinate or zero-value restriction applies. In particular,
/// negative zero and NaN payload bits survive decoding and encoding unchanged.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCorpseMapPositionQueryResponse {
    /// Four ordered raw IEEE-754 words.
    pub values: [F32Bits; 4],
}

impl SmsgCorpseMapPositionQueryResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04B7;

    /// Decodes exactly 16 body bytes; failure leaves input untouched.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let response = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(response)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        let values = [
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
        ];
        Ok(Self { values })
    }

    /// Returns the exact body length (16).
    ///
    /// # Errors
    ///
    /// Fixed-size body cannot fail size computation.
    pub const fn encoded_body_len(&self) -> Result<usize, QueryError> {
        Ok(16)
    }

    /// Encodes into owned output; failure exposes no partial bytes.
    ///
    /// # Errors
    ///
    /// Returns a write error if allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(16)?;
        for value in self.values {
            writer.write_u32_le(value.bits())?;
        }
        Ok(writer.finish())
    }
}
