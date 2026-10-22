use super::SocialError;
use crate::codec::reader::Reader;
use crate::types::WireCString;

pub(super) fn read_cstring(reader: &mut Reader<'_>) -> Result<WireCString, SocialError> {
    Ok(WireCString::try_from_bytes(reader.c_string()?)?)
}

pub(super) fn read_cstring_with_wire_limit(
    reader: &mut Reader<'_>,
    maximum_wire_bytes: usize,
) -> Result<WireCString, SocialError> {
    Ok(WireCString::try_from_bytes(
        reader.c_string_with_wire_limit(maximum_wire_bytes)?,
    )?)
}

pub(super) fn validate_string_length(
    field: &'static str,
    value: &WireCString,
    maximum_content_bytes: usize,
) -> Result<(), SocialError> {
    let length = value.as_bytes().len();
    if length > maximum_content_bytes {
        return Err(SocialError::InvalidStringLength {
            field,
            length,
            maximum: maximum_content_bytes,
        });
    }
    Ok(())
}

pub(super) fn checked_count(
    reader: &Reader<'_>,
    raw_count: u32,
    minimum_record_length: usize,
    field: &'static str,
) -> Result<usize, SocialError> {
    let count = usize::try_from(raw_count)
        .map_err(|_| crate::codec::ReadError::LengthOverflow { field })?;
    let minimum_length = count
        .checked_mul(minimum_record_length)
        .ok_or(crate::codec::ReadError::LengthOverflow { field })?;
    reader.require_remaining(minimum_length)?;
    Ok(count)
}

pub(super) fn reserve<T>(values: &mut Vec<T>, count: usize) -> Result<(), SocialError> {
    values
        .try_reserve_exact(count)
        .map_err(|source| SocialError::Allocation { source })
}

pub(super) fn add_length(
    current: usize,
    additional: usize,
    field: &'static str,
) -> Result<usize, SocialError> {
    current
        .checked_add(additional)
        .ok_or(SocialError::LengthOverflow { field })
}

pub(super) fn wire_count(count: usize, field: &'static str) -> Result<u32, SocialError> {
    u32::try_from(count).map_err(|_| SocialError::LengthOverflow { field })
}
