//! Shared checked operations used by LFG body codecs.

use super::LfgError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::codec::{ReadError, WriteError};
use crate::types::WireCString;

/// Checks count feasibility, including mandatory following fields, before allocation/iteration.
pub(super) fn check_count_with_suffix(
    reader: &Reader<'_>,
    count: usize,
    minimum_record_width: usize,
    minimum_suffix_width: usize,
    field: &'static str,
) -> Result<(), LfgError> {
    let records_width = count
        .checked_mul(minimum_record_width)
        .ok_or(ReadError::LengthOverflow { field })?;
    let minimum_bytes = records_width
        .checked_add(minimum_suffix_width)
        .ok_or(ReadError::LengthOverflow { field })?;
    reader.require_remaining(minimum_bytes)?;
    Ok(())
}

/// Checks count feasibility against remaining bytes before allocation/iteration.
pub(super) fn check_count(
    reader: &Reader<'_>,
    count: usize,
    minimum_record_width: usize,
    field: &'static str,
) -> Result<(), LfgError> {
    check_count_with_suffix(reader, count, minimum_record_width, 0, field)
}

/// Fallibly reserves exactly enough owned records.
pub(super) fn reserve_records<T>(records: &mut Vec<T>, count: usize) -> Result<(), LfgError> {
    records
        .try_reserve_exact(count)
        .map_err(|source| ReadError::Allocation { source })?;
    Ok(())
}

/// Converts a native `u8` collection count before writing any body bytes.
pub(super) fn count_u8(count: usize, field: &'static str) -> Result<u8, LfgError> {
    u8::try_from(count).map_err(|_| LfgError::CountTooLarge {
        field,
        count,
        maximum: usize::from(u8::MAX),
    })
}

/// Converts a native `u32` collection count before writing any body bytes.
pub(super) fn count_u32(count: usize, field: &'static str) -> Result<u32, LfgError> {
    let maximum = match usize::try_from(u32::MAX) {
        Ok(value) => value,
        Err(_) => usize::MAX,
    };
    u32::try_from(count).map_err(|_| LfgError::CountTooLarge {
        field,
        count,
        maximum,
    })
}

/// Reads a bounded owned NUL string, preserving a known suffix.
pub(super) fn read_string(
    reader: &mut Reader<'_>,
    maximum_wire_len: usize,
    minimum_remaining: usize,
) -> Result<WireCString, LfgError> {
    Ok(
        WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(
            reader,
            maximum_wire_len,
            minimum_remaining,
        )?,
    )
}

/// Reads a bounded owned NUL string at end of body.
pub(super) fn read_string_at_end(
    reader: &mut Reader<'_>,
    maximum_wire_len: usize,
) -> Result<WireCString, LfgError> {
    let bytes = reader.c_string_with_wire_limit(maximum_wire_len)?;
    Ok(WireCString::try_from_bytes(bytes)?)
}

/// Appends a complete NUL-terminated string.
pub(super) fn write_string(writer: &mut Writer, value: &WireCString) -> Result<(), LfgError> {
    value.write_terminated(writer)?;
    Ok(())
}

/// Adds body lengths without wrapping.
pub(super) fn checked_add(
    left: usize,
    right: usize,
    field: &'static str,
) -> Result<usize, LfgError> {
    left.checked_add(right)
        .ok_or(LfgError::Write(WriteError::LengthOverflow { field }))
}

/// Multiplies body lengths without wrapping.
pub(super) fn checked_mul(
    left: usize,
    right: usize,
    field: &'static str,
) -> Result<usize, LfgError> {
    left.checked_mul(right)
        .ok_or(LfgError::Write(WriteError::LengthOverflow { field }))
}

/// Checks a NUL-terminated string against a native fixed buffer width.
pub(super) fn check_string_width(
    value: &WireCString,
    maximum_wire_len: usize,
    field: &'static str,
) -> Result<usize, LfgError> {
    let length = value.encoded_nul_len()?;
    if length > maximum_wire_len {
        return Err(LfgError::FieldTooLarge {
            field,
            length,
            maximum: maximum_wire_len,
        });
    }
    Ok(length)
}
