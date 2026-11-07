//! Wire message: `SMSG_ITEM_TEXT_QUERY_RESPONSE` (S→C, opcode 0x0244).

use std::num::NonZeroU8;

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Zero result selects full item GUID and raw NUL text; nonzero results have no tail.
///
/// Present empty text is distinct from missing. All nonzero result octets retain
/// their original bits; the native reader gives them the same no-tail layout.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum SmsgItemTextQueryResponse {
    /// Result zero, followed by full GUID and NUL-terminated text (minimum ten bytes).
    HasText {
        /// Full item GUID; ownership and lookup belong to callers.
        guid: Guid,
        /// Raw text without its wire terminator.
        text: WireCString,
    },
    /// Nonzero result with no further body bytes (one byte total).
    NoText {
        /// Original nonzero result; ordinary missing-item sender uses one.
        result: NonZeroU8,
    },
}

impl SmsgItemTextQueryResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0244;

    /// Decodes a complete body without modifying input or caller state.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation, missing NUL or trailing bytes, or a
    /// primitive error if copying text into owned storage fails.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        if let Some(result) = NonZeroU8::new(reader.read_u8()?) {
            Ok(Self::NoText { result })
        } else {
            Ok(Self::HasText {
                guid: Guid::new(reader.read_u64_le()?),
                text: WireCString::try_from_bytes(reader.c_string()?)?,
            })
        }
    }

    /// Returns exact body length: one or ten plus text byte length.
    ///
    /// # Errors
    ///
    /// Returns a typed length overflow if text length cannot fit in usize.
    pub fn encoded_body_len(&self) -> Result<usize, QueryError> {
        match self {
            Self::NoText { .. } => Ok(1),
            Self::HasText { text, .. } => 9_usize
                .checked_add(text.encoded_nul_len()?)
                .ok_or(QueryError::LengthOverflow),
        }
    }

    /// Encodes into privately reserved output; errors expose no partial bytes.
    ///
    /// # Errors
    ///
    /// Returns a size or write error on length overflow or allocation failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        match self {
            Self::NoText { result } => writer.write_u8(result.get())?,
            Self::HasText { guid, text } => {
                writer.write_u8(0)?;
                writer.write_u64_le(guid.value())?;
                writer.write_bytes(text.as_bytes())?;
                writer.write_u8(0)?;
            }
        }
        Ok(writer.finish())
    }
}
