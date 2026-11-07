//! Wire message: `SMSG_NPC_TEXT_UPDATE` (S→C, opcode `0x0180`).

use std::collections::TryReserveError;

use super::GossipError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, WireCString};

const NPC_TEXT_MAX_CONTENT_BYTES: usize = 2999;
const NPC_TEXT_MAX_WIRE_BYTES: usize = 3000;

/// One delay/emote pair in an NPC-text record.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct NpcTextEmote {
    /// Raw delay value.
    pub delay: u32,
    /// Raw emote identifier.
    pub emote: u32,
}

/// One of eight NPC-text choices.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct NpcTextRecord {
    /// Probability represented by its exact IEEE-754 wire bits.
    pub probability: F32Bits,
    /// Two localized text alternatives, excluding wire NULs.
    pub texts: [WireCString; 2],
    /// Raw language identifier, preserving unknown values.
    pub language: u32,
    /// Three ordered delay/emote pairs.
    pub emotes: [NpcTextEmote; 3],
}

/// NPC dialog text projection (`SMSG_NPC_TEXT_UPDATE`, S→C, opcode `0x0180`).
///
/// Body starts with a text ID, followed by exactly eight records. Each record
/// contains an f32 probability, two `CStrings`, a u32 language value, then three
/// `(u32 delay, u32 emote)` pairs. Native `NPCText__Unpack` and `AzerothCore`'s
/// build-12340 packet writer establish u32 language width; the pinned generated
/// `wow_messages` codec incorrectly reads u8. No UTF-8 conversion or
/// language-enum filtering occurs.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgNpcTextUpdate {
    /// Text query identifier.
    pub text_id: u32,
    /// Exactly eight ordered text choices.
    pub texts: [NpcTextRecord; 8],
}

impl SmsgNpcTextUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0180;

    const RECORD_COUNT: usize = 8;
    const RECORD_MIN_LEN: usize = 34;
    const FIXED_PREFIX_LEN: usize = 4;

    /// Decodes one complete eight-record response.
    ///
    /// The minimum 276-byte body is validated before reserving the fixed
    /// records. Native `GetString` uses a 3000-byte destination, so each string
    /// must terminate within 3000 wire bytes (2999 content bytes).
    ///
    /// # Errors
    /// Returns truncation, allocation, malformed `CString`, or trailing-byte
    /// errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GossipError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GossipError> {
        let minimum_len = Self::RECORD_COUNT
            .checked_mul(Self::RECORD_MIN_LEN)
            .and_then(|length| length.checked_add(Self::FIXED_PREFIX_LEN))
            .ok_or(GossipError::LengthOverflow {
                field: "NPC text minimum body length",
            })?;
        let remaining = reader.remaining()?;
        if remaining < minimum_len {
            return Err(GossipError::CountInfeasible {
                field: "NPC text records",
                count: Self::RECORD_COUNT,
                needed: minimum_len,
                remaining,
            });
        }

        let text_id = reader.read_u32_le()?;
        let mut records = Vec::new();
        records
            .try_reserve_exact(Self::RECORD_COUNT)
            .map_err(|source: TryReserveError| GossipError::Allocation { source })?;
        for _ in 0..Self::RECORD_COUNT {
            records.push(read_record(reader)?);
        }
        let texts = records
            .try_into()
            .map_err(|_| GossipError::LengthOverflow {
                field: "NPC text fixed record conversion",
            })?;
        Ok(Self { text_id, texts })
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// Returns native string-limit or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, GossipError> {
        let mut length = Self::FIXED_PREFIX_LEN;
        for record in &self.texts {
            length = length.checked_add(32).ok_or(GossipError::LengthOverflow {
                field: "NPC text fixed record fields",
            })?;
            for text in &record.texts {
                length = add_string_length(length, text, NPC_TEXT_MAX_CONTENT_BYTES)?;
            }
        }
        Ok(length)
    }

    /// Encodes body without opcode or frame header.
    ///
    /// Exact size is prepared before allocating output; failure exposes no
    /// partial buffer.
    ///
    /// # Errors
    /// Returns native string-limit, checked-size, or output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GossipError> {
        let body_len = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u32_le(self.text_id)?;
        for record in &self.texts {
            writer.write_u32_le(record.probability.bits())?;
            for text in &record.texts {
                write_c_string(&mut writer, text)?;
            }
            writer.write_u32_le(record.language)?;
            for emote in &record.emotes {
                writer.write_u32_le(emote.delay)?;
                writer.write_u32_le(emote.emote)?;
            }
        }
        Ok(writer.finish())
    }
}

fn read_record(reader: &mut Reader<'_>) -> Result<NpcTextRecord, GossipError> {
    let probability = F32Bits::from_bits(reader.read_u32_le()?);
    let first = read_c_string(reader)?;
    let second = read_c_string(reader)?;
    let language = reader.read_u32_le()?;
    let mut emotes = [NpcTextEmote { delay: 0, emote: 0 }; 3];
    for entry in &mut emotes {
        entry.delay = reader.read_u32_le()?;
        entry.emote = reader.read_u32_le()?;
    }
    Ok(NpcTextRecord {
        probability,
        texts: [first, second],
        language,
        emotes,
    })
}

fn read_c_string(reader: &mut Reader<'_>) -> Result<WireCString, GossipError> {
    let bytes = reader.c_string_with_wire_limit(NPC_TEXT_MAX_WIRE_BYTES)?;
    WireCString::try_from_bytes(bytes).map_err(GossipError::from)
}

fn write_c_string(writer: &mut Writer, value: &WireCString) -> Result<(), GossipError> {
    value.write_terminated(writer).map_err(GossipError::from)
}

fn add_string_length(
    length: usize,
    value: &WireCString,
    maximum_content_bytes: usize,
) -> Result<usize, GossipError> {
    let content_length = value.as_bytes().len();
    if content_length > maximum_content_bytes {
        return Err(GossipError::StringTooLong {
            field: "NPC text alternative",
            length: content_length,
            maximum: maximum_content_bytes,
        });
    }
    length
        .checked_add(value.encoded_nul_len()?)
        .ok_or(GossipError::LengthOverflow {
            field: "NPC text strings",
        })
}
