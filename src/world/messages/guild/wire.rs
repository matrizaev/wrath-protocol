use super::GuildError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

pub(super) fn read_guid(reader: &mut Reader<'_>) -> Result<Guid, GuildError> {
    Ok(Guid::read_full(reader)?)
}

pub(super) fn write_guid(writer: &mut Writer, guid: Guid) -> Result<(), GuildError> {
    writer.write_u64_le(guid.value())?;
    Ok(())
}

pub(super) fn read_bool(reader: &mut Reader<'_>, field: &'static str) -> Result<bool, GuildError> {
    match reader.read_u8()? {
        0 => Ok(false),
        1 => Ok(true),
        value => Err(GuildError::InvalidBoolean { field, value }),
    }
}

pub(super) fn write_bool(writer: &mut Writer, value: bool) -> Result<(), GuildError> {
    writer.write_u8(u8::from(value))?;
    Ok(())
}

pub(super) fn read_string(
    reader: &mut Reader<'_>,
    maximum_content: Option<usize>,
) -> Result<WireCString, GuildError> {
    let bytes = match maximum_content {
        Some(maximum) => {
            let maximum_wire_len = maximum.checked_add(1).ok_or(GuildError::LengthOverflow {
                field: "bounded guild CString width",
            })?;
            reader.c_string_with_wire_limit(maximum_wire_len)?
        }
        None => WireCString::read_terminated_bytes(reader)?,
    };
    Ok(WireCString::try_from_bytes(bytes)?)
}

/// Reads native `GetString` content within destination-buffer capacity.
///
/// Capacity includes the NUL byte. Missing NUL within capacity is rejected
/// before following fields can be parsed; native advances its cursor past the
/// datastore in this case.
pub(super) fn read_native_bounded_string(
    reader: &mut Reader<'_>,
    buffer_capacity: usize,
) -> Result<WireCString, GuildError> {
    let bytes = reader.c_string_with_wire_limit(buffer_capacity)?;
    Ok(WireCString::try_from_bytes(bytes)?)
}

pub(super) fn write_string(
    writer: &mut Writer,
    field: &'static str,
    value: &WireCString,
    maximum_content: Option<usize>,
) -> Result<(), GuildError> {
    validate_string(field, value, maximum_content)?;
    value.write_terminated(writer)?;
    Ok(())
}

pub(super) fn string_len(
    field: &'static str,
    value: &WireCString,
    maximum_content: Option<usize>,
) -> Result<usize, GuildError> {
    validate_string(field, value, maximum_content)?;
    Ok(value.encoded_nul_len()?)
}

fn validate_string(
    field: &'static str,
    value: &WireCString,
    maximum_content: Option<usize>,
) -> Result<(), GuildError> {
    if let Some(maximum) = maximum_content {
        let actual = value.as_bytes().len();
        if actual > maximum {
            return Err(GuildError::OutOfRange {
                field,
                actual,
                maximum,
            });
        }
    }
    Ok(())
}

pub(super) fn add_length(
    current: usize,
    amount: usize,
    field: &'static str,
) -> Result<usize, GuildError> {
    current
        .checked_add(amount)
        .ok_or(GuildError::LengthOverflow { field })
}

pub(super) fn count_u8(field: &'static str, count: usize) -> Result<u8, GuildError> {
    u8::try_from(count).map_err(|_| GuildError::OutOfRange {
        field,
        actual: count,
        maximum: usize::from(u8::MAX),
    })
}

pub(super) fn count_u32(field: &'static str, count: usize) -> Result<u32, GuildError> {
    u32::try_from(count).map_err(|_| GuildError::LengthOverflow { field })
}

pub(super) fn reserve_vec<T>(values: &mut Vec<T>, count: usize) -> Result<(), GuildError> {
    values
        .try_reserve_exact(count)
        .map_err(|source| GuildError::Allocation { source })
}

pub(super) fn minimum_count_bytes(
    reader: &Reader<'_>,
    count: usize,
    minimum_record_size: usize,
    suffix: usize,
    field: &'static str,
) -> Result<(), GuildError> {
    let records_size = count
        .checked_mul(minimum_record_size)
        .ok_or(GuildError::LengthOverflow { field })?;
    let required = records_size
        .checked_add(suffix)
        .ok_or(GuildError::LengthOverflow { field })?;
    reader.require_remaining(required)?;
    Ok(())
}
