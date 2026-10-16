//! Protocol-specific sizing and `MovementInfo` error context, not a byte engine.

use super::MovementControlError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;
use crate::world::movement::info::MovementInfo;

pub(super) fn packed_len(guid: Guid, suffix: usize) -> Result<usize, MovementControlError> {
    Ok(guid
        .encoded_packed_len()
        .checked_add(suffix)
        .ok_or(WriteError::LengthOverflow {
            field: "movement-control body",
        })?)
}

pub(super) fn movement_len(
    guid: Guid,
    info: &MovementInfo,
    extra: usize,
) -> Result<usize, MovementControlError> {
    let suffix = info
        .encoded_len()
        .checked_add(extra)
        .ok_or(WriteError::LengthOverflow {
            field: "movement-control body",
        })?;
    packed_len(guid, suffix)
}

pub(super) fn read_info(
    reader: &mut Reader<'_>,
    opcode: u32,
) -> Result<MovementInfo, MovementControlError> {
    MovementInfo::read(reader).map_err(|source| MovementControlError::Movement { opcode, source })
}

pub(super) fn write_info(
    info: &MovementInfo,
    writer: &mut Writer,
    opcode: u32,
) -> Result<(), MovementControlError> {
    info.write(writer)
        .map_err(|source| MovementControlError::Movement { opcode, source })
}
