//! Quest-confirm-accept request and confirmation bodies (`0x019B`/`0x019C`).

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

const QUEST_TITLE_MAX_CONTENT_BYTES: usize = 1023;
const QUEST_TITLE_MAX_WIRE_BYTES: usize = 1024;

/// Client request to confirm quest acceptance (`CMSG_QUEST_CONFIRM_ACCEPT`, C→S).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQuestConfirmAccept {
    /// Raw quest identifier.
    pub quest_id: u32,
}

impl CmsgQuestConfirmAccept {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x019B;

    /// Decodes one complete 4-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self {
            quest_id: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width body has no length calculation failure.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(4)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.quest_id)?;
        Ok(writer.finish())
    }
}

/// Server quest confirmation (`SMSG_QUEST_CONFIRM_ACCEPT`, S→C).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestConfirmAccept {
    /// Raw quest identifier.
    pub quest_id: u32,
    /// Raw quest-title bytes without terminator; not assumed to be UTF-8.
    /// Native receiver uses a 1024-byte buffer including NUL.
    pub quest_title: WireCString,
    /// Full player GUID.
    pub player_guid: Guid,
}

impl SmsgQuestConfirmAccept {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x019C;

    /// Decodes quest ID, NUL-terminated title, then full GUID.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, over-limit-title, primitive, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        let quest_id = reader.read_u32_le()?;
        let title_prefix_len = reader.remaining()?.min(QUEST_TITLE_MAX_WIRE_BYTES);
        let title_prefix = reader.peek(title_prefix_len)?;
        if title_prefix_len == QUEST_TITLE_MAX_WIRE_BYTES && !title_prefix.contains(&0) {
            return Err(QuestError::StringTooLong {
                field: "quest-confirm title",
                length: QUEST_TITLE_MAX_WIRE_BYTES,
                maximum: QUEST_TITLE_MAX_CONTENT_BYTES,
            });
        }
        let title_bytes = reader.c_string_with_wire_limit(QUEST_TITLE_MAX_WIRE_BYTES)?;
        let player_guid = Guid::read_full(reader)?;
        let quest_title = WireCString::try_from_bytes(title_bytes)?;
        Ok(Self {
            quest_id,
            quest_title,
            player_guid,
        })
    }

    /// Returns exact body length, including title terminator.
    ///
    /// # Errors
    /// Returns `StringTooLong` above 1023 title bytes or checked length/primitive errors.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, QuestError> {
        let title_len = self.quest_title.encoded_nul_len()?;
        if self.quest_title.as_bytes().len() > QUEST_TITLE_MAX_CONTENT_BYTES {
            return Err(QuestError::StringTooLong {
                field: "quest-confirm title",
                length: self.quest_title.as_bytes().len(),
                maximum: QUEST_TITLE_MAX_CONTENT_BYTES,
            });
        }
        12_usize
            .checked_add(title_len)
            .ok_or(QuestError::LengthOverflow {
                field: "quest-confirm title and GUID",
            })
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, primitive, or output-allocation errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let body_len = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u32_le(self.quest_id)?;
        self.quest_title.write_terminated(&mut writer)?;
        writer.write_u64_le(self.player_guid.value())?;
        Ok(writer.finish())
    }
}
