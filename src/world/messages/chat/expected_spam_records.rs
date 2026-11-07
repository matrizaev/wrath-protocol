//! Expected-spam-record list (`SMSG_EXPECTED_SPAM_RECORDS`, opcode `0x0332`).

use std::collections::TryReserveError;

use super::ChatError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

const COUNT_LEN: usize = 4;
const RECORD_MAX_WIRE_LEN: usize = 512;

/// Server notification containing a raw count and selected NUL-terminated names.
///
/// Native treats the count as signed i32 and reads strings only when positive;
/// zero and negative raw counts select no records. Each native string reader
/// requires a NUL within its 512-byte destination capacity. The complete-body
/// decoder rejects trailing bytes as codec policy; native EOF behavior is
/// unproven.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgExpectedSpamRecords {
    raw_count: u32,
    records: Vec<WireCString>,
}

impl SmsgExpectedSpamRecords {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0332;

    /// Creates a body while preserving native signed-count branch behavior.
    ///
    /// The record vector length must equal the positive signed interpretation
    /// of `raw_count`; nonpositive signed counts require an empty vector.
    ///
    /// # Errors
    /// Returns [`ChatError::SpamRecordCountMismatch`] when selected count and
    /// supplied records disagree.
    pub fn try_new(raw_count: u32, records: Vec<WireCString>) -> Result<Self, ChatError> {
        let expected = selected_record_count(raw_count)?;
        if expected != records.len() {
            return Err(ChatError::SpamRecordCountMismatch {
                raw_count,
                expected,
                actual: records.len(),
            });
        }
        validate_record_lengths(&records)?;
        Ok(Self { raw_count, records })
    }

    /// Returns the raw count word without signed normalization.
    #[must_use]
    pub const fn raw_count(&self) -> u32 {
        self.raw_count
    }

    /// Returns selected records as raw byte strings.
    #[must_use]
    pub fn records(&self) -> &[WireCString] {
        &self.records
    }

    /// Decodes one complete body using native signed-count and bounded-string behavior.
    ///
    /// Before reserving records, the decoder checks that at least one byte per
    /// selected record remains. Each NUL terminator must occur within the
    /// native 512-byte string-reader capacity. Trailing bytes are rejected.
    ///
    /// # Errors
    /// Returns typed truncation, missing-terminator, allocation, count, or
    /// trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChatError> {
        let raw_count = reader.read_u32_le()?;
        let count = selected_record_count(raw_count)?;
        reader.require_remaining(count)?;

        let mut records = Vec::new();
        records
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| ChatError::SpamRecordAllocation { count, source })?;
        for _ in 0..count {
            let bytes = reader.c_string_with_wire_limit(RECORD_MAX_WIRE_LEN)?;
            records.push(WireCString::try_from_bytes(bytes)?);
        }
        Self::try_new(raw_count, records)
    }

    /// Returns checked body length including count and NUL terminators.
    ///
    /// # Errors
    /// Returns count mismatch, string-size, or checked-arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChatError> {
        validate_count(self.raw_count, self.records.len())?;
        let mut length = COUNT_LEN;
        for record in &self.records {
            length =
                length
                    .checked_add(record.encoded_nul_len()?)
                    .ok_or(ChatError::LengthOverflow {
                        field: "expected spam records body",
                    })?;
        }
        Ok(length)
    }

    /// Encodes the raw count followed by its selected NUL-terminated records.
    ///
    /// # Errors
    /// Returns a typed count, size, string, or allocation error. No partial
    /// output buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.raw_count)?;
        for record in &self.records {
            record.write_terminated(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

fn selected_record_count(raw_count: u32) -> Result<usize, ChatError> {
    let signed_count = i32::from_le_bytes(raw_count.to_le_bytes());
    if signed_count <= 0 {
        return Ok(0);
    }
    usize::try_from(signed_count).map_err(|_| ChatError::LengthOverflow {
        field: "expected spam records count",
    })
}

fn validate_record_lengths(records: &[WireCString]) -> Result<(), ChatError> {
    for (index, record) in records.iter().enumerate() {
        let actual = record.encoded_nul_len()?;
        if actual > RECORD_MAX_WIRE_LEN {
            return Err(ChatError::SpamRecordStringTooLong {
                index,
                actual,
                maximum: RECORD_MAX_WIRE_LEN,
            });
        }
    }
    Ok(())
}

fn validate_count(raw_count: u32, actual: usize) -> Result<(), ChatError> {
    let expected = selected_record_count(raw_count)?;
    if expected == actual {
        Ok(())
    } else {
        Err(ChatError::SpamRecordCountMismatch {
            raw_count,
            expected,
            actual,
        })
    }
}
