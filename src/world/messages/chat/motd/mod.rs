//! Message-of-the-day (`SMSG_MOTD`, opcode `0x033D`).

use std::collections::TryReserveError;

use super::{ChatError, validate_native_c_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

const MOTD_LINE_MAX_WIRE_LEN: usize = 100;

/// Ordered MOTD lines selected by a u32 count.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMotd {
    raw_line_count: u32,
    lines: Vec<WireCString>,
}

impl SmsgMotd {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x033D;

    /// Constructs message while preserving native signed interpretation of raw count.
    ///
    /// The client casts the u32 count to i32 before looping. High-bit counts
    /// therefore select zero lines; nonnegative counts must equal `lines.len()`.
    ///
    /// # Errors
    /// Returns an error when owned lines disagree with count-selected wire
    /// layout or any line exceeds native 100-byte wire capacity.
    pub fn try_new(raw_line_count: u32, lines: Vec<WireCString>) -> Result<Self, ChatError> {
        let expected = native_line_count(raw_line_count)?;
        if expected != lines.len() {
            return Err(ChatError::MotdLineCountMismatch {
                raw_count: raw_line_count,
                expected,
                actual: lines.len(),
            });
        }
        for line in &lines {
            validate_native_c_string(line, "MOTD line", MOTD_LINE_MAX_WIRE_LEN)?;
        }
        Ok(Self {
            raw_line_count,
            lines,
        })
    }

    /// Returns the original raw u32 line count without signed normalization.
    #[must_use]
    pub const fn raw_line_count(&self) -> u32 {
        self.raw_line_count
    }

    /// MOTD lines in wire order.
    #[must_use]
    pub fn lines(&self) -> &[WireCString] {
        &self.lines
    }

    /// Decodes raw u32 count followed by the native signed-count-selected strings.
    ///
    /// Native `Packet_SMSG_MOTD` casts the u32 to i32 for its loop. Negative
    /// values select no strings; nonnegative counts are checked against the
    /// enclosing body before allocation. Each line must fit the native
    /// 100-byte destination, including its NUL terminator.
    ///
    /// # Errors
    /// Returns malformed count, truncation, string, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChatError> {
        let raw_count = reader.read_u32_le()?;
        let count = native_line_count(raw_count)?;
        let remaining = reader.remaining()?;
        if count > remaining {
            return Err(ChatError::CountExceedsRemaining {
                field: "MOTD lines",
                count: raw_count,
                remaining,
            });
        }
        let mut lines = Vec::new();
        lines
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| ChatError::CollectionAllocation {
                field: "MOTD lines",
                count,
                source,
            })?;
        for _ in 0..count {
            lines.push(WireCString::try_from_bytes(
                reader.c_string_with_wire_limit(MOTD_LINE_MAX_WIRE_LEN)?,
            )?);
        }
        Self::try_new(raw_count, lines)
    }

    /// Returns checked complete body length, including preserved raw u32 count.
    ///
    /// # Errors
    /// Returns checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChatError> {
        let mut length = 4_usize;
        for line in &self.lines {
            length = length
                .checked_add(line.encoded_nul_len()?)
                .ok_or(ChatError::LengthOverflow { field: "MOTD body" })?;
        }
        Ok(length)
    }

    /// Encodes preserved raw count and ordered C strings.
    ///
    /// # Errors
    /// Returns allocation or checked-size errors. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let body_len = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u32_le(self.raw_line_count)?;
        for line in &self.lines {
            line.write_terminated(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

fn native_line_count(raw_line_count: u32) -> Result<usize, ChatError> {
    let signed_count = i32::from_le_bytes(raw_line_count.to_le_bytes());
    if signed_count <= 0 {
        return Ok(0);
    }
    usize::try_from(signed_count).map_err(|_| ChatError::LengthOverflow {
        field: "MOTD line count",
    })
}
