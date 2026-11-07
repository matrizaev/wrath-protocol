//! Server emote notification body.

use super::ChatError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server-to-client emote notification (`SMSG_EMOTE`, opcode `0x0103`).
///
/// Body is one raw little-endian u32 emote ID followed by one full eight-byte
/// GUID. No emote-catalog validation is applied.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgEmote {
    emote_id: u32,
    guid: Guid,
}

impl SmsgEmote {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0103;

    /// Creates a notification preserving the raw emote ID and full GUID.
    pub const fn new(emote_id: u32, guid: Guid) -> Self {
        Self { emote_id, guid }
    }

    /// Returns raw emote ID without catalog validation.
    #[must_use]
    pub const fn emote_id(&self) -> u32 {
        self.emote_id
    }

    /// Returns full actor GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes one u32 emote ID followed by one full GUID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChatError> {
        Ok(Self {
            emote_id: reader.read_u32_le()?,
            guid: Guid::new(reader.read_u64_le()?),
        })
    }

    /// Returns fixed 12-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        12
    }

    /// Encodes raw emote ID followed by full GUID.
    ///
    /// # Errors
    /// Returns output-allocation errors. No partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.emote_id)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
