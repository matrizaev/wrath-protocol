//! Wire message: `SMSG_PAGE_TEXT_QUERY_RESPONSE` (S→C, opcode 0x005B).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Response key's high bit selects four-byte missing form; other keys carry text and next key.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPageTextQueryResponse {
    body: PageBody,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum PageBody {
    Missing {
        page_id: u32,
    },
    Present {
        page_id: u32,
        text: WireCString,
        next_page_id: u32,
    },
}

impl SmsgPageTextQueryResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x005B;

    /// Constructs missing-page response from unmarked page key.
    ///
    /// # Errors
    ///
    /// Returns invalid-key error if input already carries high marker bit.
    pub const fn missing(page_id: u32) -> Result<Self, QueryError> {
        if page_id & 0x8000_0000 != 0 {
            return Err(QueryError::InvalidPageKey { page_id });
        }
        Ok(Self {
            body: PageBody::Missing { page_id },
        })
    }

    /// Constructs present-page response; empty text is distinct from missing.
    ///
    /// # Errors
    ///
    /// Returns invalid-key error if page key carries missing marker bit.
    pub fn present(page_id: u32, text: WireCString, next_page_id: u32) -> Result<Self, QueryError> {
        if page_id & 0x8000_0000 != 0 {
            return Err(QueryError::InvalidPageKey { page_id });
        }
        Ok(Self {
            body: PageBody::Present {
                page_id,
                text,
                next_page_id,
            },
        })
    }

    /// Returns unmarked page key.
    #[must_use]
    pub const fn page_id(&self) -> u32 {
        match &self.body {
            PageBody::Missing { page_id } | PageBody::Present { page_id, .. } => *page_id,
        }
    }

    /// Returns present text and next-page key, or `None` for missing page.
    #[must_use]
    pub const fn present_fields(&self) -> Option<(&WireCString, u32)> {
        match &self.body {
            PageBody::Missing { .. } => None,
            PageBody::Present {
                text, next_page_id, ..
            } => Some((text, *next_page_id)),
        }
    }

    /// Decodes complete response; failed reads do not modify input or caller state.
    ///
    /// # Errors
    ///
    /// Returns read error for truncation, missing NUL or trailing bytes; primitive
    /// error if copying text into owned storage fails.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        let key = reader.read_u32_le()?;
        let body = if key & 0x8000_0000 != 0 {
            PageBody::Missing {
                page_id: key & 0x7fff_ffff,
            }
        } else {
            let text = WireCString::try_from_bytes(reader.c_string()?)?;
            let next_page_id = reader.read_u32_le()?;
            PageBody::Present {
                page_id: key,
                text,
                next_page_id,
            }
        };
        Ok(Self { body })
    }

    /// Returns checked exact body size: four bytes or nine plus text length.
    ///
    /// # Errors
    ///
    /// Returns typed length overflow for unrepresentable text size.
    pub fn encoded_body_len(&self) -> Result<usize, QueryError> {
        match &self.body {
            PageBody::Missing { .. } => Ok(4),
            PageBody::Present { text, .. } => 8_usize
                .checked_add(text.encoded_nul_len()?)
                .ok_or(QueryError::LengthOverflow),
        }
    }

    /// Encodes privately reserved body; error exposes no partial output.
    ///
    /// # Errors
    ///
    /// Returns size or write error on length overflow or failed reservation.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        match &self.body {
            PageBody::Missing { page_id } => writer.write_u32_le(page_id | 0x8000_0000)?,
            PageBody::Present {
                page_id,
                text,
                next_page_id,
            } => {
                writer.write_u32_le(*page_id)?;
                writer.write_bytes(text.as_bytes())?;
                writer.write_u8(0)?;
                writer.write_u32_le(*next_page_id)?;
            }
        }
        Ok(writer.finish())
    }
}
