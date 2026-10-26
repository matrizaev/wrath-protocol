//! `CMSG_BUG` (C→S, opcode `0x01CA`).

use super::super::GameMasterError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Client bug report with two u32-length-prefixed NUL-terminated byte strings.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CmsgBug {
    /// Raw suggestion identifier.
    pub suggestion: u32,
    /// First counted string, including one NUL on wire.
    pub content: WireCString,
    /// Second counted string, including one NUL on wire.
    pub bug_type: WireCString,
}

impl CmsgBug {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x01CA;

    /// Decodes both counted NUL-terminated strings and rejects trailing bytes.
    ///
    /// Each u32 length includes the final NUL. Interior NUL bytes are not
    /// valid in either counted field.
    ///
    /// # Errors
    /// Returns a typed truncation, invalid count/terminator, primitive, or
    /// trailing-byte error.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameMasterError> {
        let mut reader = Reader::new(input);
        let suggestion = reader.read_u32_le()?;
        let content = read_sized_cstring(&mut reader, "content")?;
        let bug_type = read_sized_cstring(&mut reader, "bug_type")?;
        reader.finish()?;
        Ok(Self {
            suggestion,
            content,
            bug_type,
        })
    }

    /// Returns checked complete-body length, including both length words and NULs.
    ///
    /// # Errors
    /// Returns a checked length error if a field size cannot fit its u32 prefix
    /// or total body size overflows `usize`.
    pub fn encoded_body_len(&self) -> Result<usize, GameMasterError> {
        let content_len = self.content.encoded_nul_len()?;
        let bug_type_len = self.bug_type.encoded_nul_len()?;
        u32::try_from(content_len).map_err(|_| GameMasterError::LengthOverflow {
            field: "CMSG_BUG content length u32",
        })?;
        u32::try_from(bug_type_len).map_err(|_| GameMasterError::LengthOverflow {
            field: "CMSG_BUG bug-type length u32",
        })?;
        12_usize
            .checked_add(content_len)
            .and_then(|length| length.checked_add(bug_type_len))
            .ok_or(GameMasterError::LengthOverflow {
                field: "CMSG_BUG body length",
            })
    }

    /// Encodes the suggestion and both counted strings into a fresh buffer.
    ///
    /// # Errors
    /// Returns a typed checked-size, allocation, or writer failure; no partial
    /// output is exposed.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameMasterError> {
        let body_len = self.encoded_body_len()?;
        let content_len = u32::try_from(self.content.encoded_nul_len()?).map_err(|_| {
            GameMasterError::LengthOverflow {
                field: "CMSG_BUG content length u32",
            }
        })?;
        let bug_type_len = u32::try_from(self.bug_type.encoded_nul_len()?).map_err(|_| {
            GameMasterError::LengthOverflow {
                field: "CMSG_BUG bug-type length u32",
            }
        })?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u32_le(self.suggestion)?;
        writer.write_u32_le(content_len)?;
        self.content.write_terminated(&mut writer)?;
        writer.write_u32_le(bug_type_len)?;
        self.bug_type.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}

fn read_sized_cstring(
    reader: &mut Reader<'_>,
    field: &'static str,
) -> Result<WireCString, GameMasterError> {
    let length = reader.read_u32_le()?;
    if length == 0 {
        return Err(GameMasterError::InvalidSizedStringLength { field, length });
    }
    let length_usize = usize::try_from(length).map_err(|_| GameMasterError::LengthOverflow {
        field: "CMSG_BUG counted string length",
    })?;
    let bytes = reader.take(length_usize)?;
    let Some((terminator, content)) = bytes.split_last() else {
        return Err(GameMasterError::InvalidSizedStringLength { field, length });
    };
    if *terminator != 0 {
        return Err(GameMasterError::InvalidSizedStringTerminator { field });
    }
    Ok(WireCString::try_from_bytes(content)?)
}
