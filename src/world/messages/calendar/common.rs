//! Shared non-parsing helpers for calendar message bodies.

use std::collections::TryReserveError;

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::types::WireCString;

/// Adds a checked field length to a running body size.
pub(super) fn add_len(
    total: usize,
    length: usize,
    field: &'static str,
) -> Result<usize, CalendarError> {
    total
        .checked_add(length)
        .ok_or(CalendarError::LengthOverflow { field })
}

/// Adds a NUL-inclusive string width, enforcing an optional native capacity.
pub(super) fn c_string_len(
    value: &WireCString,
    field: &'static str,
    maximum_payload: Option<usize>,
) -> Result<usize, CalendarError> {
    let payload_len = value.as_bytes().len();
    if let Some(maximum) = maximum_payload
        && payload_len > maximum
    {
        return Err(CalendarError::StringTooLong {
            field,
            maximum,
            actual: payload_len,
        });
    }
    payload_len
        .checked_add(1)
        .ok_or(CalendarError::LengthOverflow { field })
}

/// Reads a native u32 count and proves its minimum record bytes fit before allocation.
pub(super) fn read_count(
    reader: &mut Reader<'_>,
    field: &'static str,
    minimum_element_length: usize,
    minimum_remaining: usize,
) -> Result<usize, CalendarError> {
    let raw_count = reader.read_u32_le()?;
    let count = usize::try_from(raw_count).map_err(|_| CalendarError::LengthOverflow { field })?;
    reader.require_count_fits(count, minimum_element_length, minimum_remaining)?;
    Ok(count)
}

/// Fallibly reserves storage after count feasibility has been established.
pub(super) fn records_vec<T>(count: usize, field: &'static str) -> Result<Vec<T>, CalendarError> {
    let mut records = Vec::new();
    records
        .try_reserve_exact(count)
        .map_err(|source: TryReserveError| CalendarError::Allocation { field, source })?;
    Ok(records)
}

/// Converts a collection length to its native count width.
pub(super) fn count_u32(count: usize, field: &'static str) -> Result<u32, CalendarError> {
    u32::try_from(count).map_err(|_| CalendarError::CountTooLarge { field, count })
}
