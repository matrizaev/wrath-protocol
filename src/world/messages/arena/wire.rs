use super::error::ArenaError;
use super::types::CommentatorInstanceKey;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Native `char[0x60]` destination capacity, including the terminating NUL.
pub(super) const ARENA_TEAM_NAME_WIRE_CAPACITY: usize = 0x60;
/// Native `char[0x30]` destination capacity, including the terminating NUL.
pub(super) const ARENA_PLAYER_NAME_WIRE_CAPACITY: usize = 0x30;
/// Native `char[0x100]` destination capacity, including the terminating NUL.
pub(super) const ARENA_EVENT_STRING_WIRE_CAPACITY: usize = 0x100;

pub(super) const ARENA_TEAM_NAME_MAXIMUM: usize = 95;
pub(super) const ARENA_PLAYER_NAME_MAXIMUM: usize = 47;
pub(super) const ARENA_EVENT_STRING_MAXIMUM: usize = 255;

pub(super) fn add_length(
    current: usize,
    additional: usize,
    field: &'static str,
) -> Result<usize, ArenaError> {
    current
        .checked_add(additional)
        .ok_or(ArenaError::LengthOverflow { field })
}

pub(super) fn count_u32(field: &'static str, count: usize) -> Result<u32, ArenaError> {
    u32::try_from(count).map_err(|_| ArenaError::CountOutOfRange {
        field,
        actual: count,
        maximum: usize::try_from(u32::MAX).unwrap_or(usize::MAX),
    })
}

pub(super) fn reserve_vec<T>(values: &mut Vec<T>, count: usize) -> Result<(), ArenaError> {
    values
        .try_reserve_exact(count)
        .map_err(|source| ArenaError::Allocation { source })
}

pub(super) fn read_guid(reader: &mut Reader<'_>) -> Result<Guid, ArenaError> {
    Ok(Guid::read_full(reader)?)
}

pub(super) fn write_guid(writer: &mut Writer, guid: Guid) -> Result<(), ArenaError> {
    writer.write_u64_le(guid.value())?;
    Ok(())
}

pub(super) fn read_string(
    reader: &mut Reader<'_>,
    minimum_remaining: usize,
) -> Result<WireCString, ArenaError> {
    Ok(WireCString::read_from_reader_with_minimum_remaining(
        reader,
        minimum_remaining,
    )?)
}

pub(super) fn read_bounded_string(
    reader: &mut Reader<'_>,
    minimum_remaining: usize,
    maximum_wire_len: usize,
) -> Result<WireCString, ArenaError> {
    Ok(
        WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(
            reader,
            maximum_wire_len,
            minimum_remaining,
        )?,
    )
}

pub(super) fn validate_string(
    value: &WireCString,
    maximum: usize,
    field: &'static str,
) -> Result<(), ArenaError> {
    let actual = value.as_bytes().len();
    if actual > maximum {
        return Err(ArenaError::StringTooLong {
            field,
            actual,
            maximum,
        });
    }
    Ok(())
}

pub(super) fn checked_string_len(
    value: &WireCString,
    maximum: usize,
    field: &'static str,
) -> Result<usize, ArenaError> {
    validate_string(value, maximum, field)?;
    Ok(value.encoded_nul_len()?)
}

pub(super) fn write_string(writer: &mut Writer, value: &WireCString) -> Result<(), ArenaError> {
    value.write_terminated(writer)?;
    Ok(())
}

pub(super) fn read_instance_key(
    reader: &mut Reader<'_>,
) -> Result<CommentatorInstanceKey, ArenaError> {
    Ok(CommentatorInstanceKey {
        first: reader.read_u32_le()?,
        second: reader.read_u16_le()?,
        third: reader.read_u8()?,
    })
}

pub(super) fn write_instance_key(
    writer: &mut Writer,
    key: CommentatorInstanceKey,
) -> Result<(), ArenaError> {
    writer.write_u32_le(key.first)?;
    writer.write_u16_le(key.second)?;
    writer.write_u8(key.third)?;
    Ok(())
}

pub(super) fn checked_counted_minimum(
    count: usize,
    element_minimum: usize,
    field: &'static str,
) -> Result<usize, ArenaError> {
    count
        .checked_mul(element_minimum)
        .ok_or(ArenaError::LengthOverflow { field })
}
