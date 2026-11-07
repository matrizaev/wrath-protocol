//! `SMSG_DANCE_QUERY_RESPONSE` (S→C, opcode `0x0452`).

use std::collections::TryReserveError;

use super::DanceMinigameError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// One four-byte `DanceCache` movement entry.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct DanceMove {
    /// Signed move identifier.
    pub move_id: i16,
    /// Raw chance byte.
    pub chance: u8,
    /// Raw movement type byte.
    pub move_type: u8,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum ResponseKind {
    Denied {
        dance_id: u32,
    },
    Record {
        dance_id: u32,
        guid: Guid,
        name: WireCString,
        moves: Vec<DanceMove>,
        version: u32,
    },
}

/// Validated denied or record response selected by the dance ID high bit.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct DanceQueryResponse {
    kind: ResponseKind,
}

impl DanceQueryResponse {
    /// Constructs the denied form for a low-31-bit dance key.
    ///
    /// # Errors
    /// Returns `ResponseBranchMismatch` if the key's high bit is set.
    pub fn denied(dance_id: u32) -> Result<Self, DanceMinigameError> {
        if dance_id & 0x8000_0000 != 0 {
            return Err(DanceMinigameError::ResponseBranchMismatch { dance_id });
        }
        Ok(Self {
            kind: ResponseKind::Denied { dance_id },
        })
    }

    /// Constructs the record form; `dance_id` must have high bit clear.
    ///
    /// # Errors
    /// Returns `ResponseBranchMismatch` if the key's high bit is set.
    pub fn record(
        dance_id: u32,
        guid: Guid,
        name: WireCString,
        moves: Vec<DanceMove>,
        version: u32,
    ) -> Result<Self, DanceMinigameError> {
        if dance_id & 0x8000_0000 != 0 {
            return Err(DanceMinigameError::ResponseBranchMismatch { dance_id });
        }
        Ok(Self {
            kind: ResponseKind::Record {
                dance_id,
                guid,
                name,
                moves,
                version,
            },
        })
    }

    /// Returns true for denied response form.
    #[must_use]
    pub const fn is_denied(&self) -> bool {
        matches!(&self.kind, ResponseKind::Denied { .. })
    }
    /// Returns low-31-bit dance key for either response form.
    #[must_use]
    pub const fn dance_id(&self) -> u32 {
        match &self.kind {
            ResponseKind::Denied { dance_id } | ResponseKind::Record { dance_id, .. } => *dance_id,
        }
    }
    /// Borrows record GUID when response contains a record.
    #[must_use]
    pub const fn guid(&self) -> Option<Guid> {
        match &self.kind {
            ResponseKind::Record { guid, .. } => Some(*guid),
            ResponseKind::Denied { .. } => None,
        }
    }
    /// Borrows record name when response contains a record.
    #[must_use]
    pub fn name(&self) -> Option<&WireCString> {
        match &self.kind {
            ResponseKind::Record { name, .. } => Some(name),
            ResponseKind::Denied { .. } => None,
        }
    }
    /// Borrows record move list when response contains a record.
    #[must_use]
    pub fn moves(&self) -> Option<&[DanceMove]> {
        match &self.kind {
            ResponseKind::Record { moves, .. } => Some(moves),
            ResponseKind::Denied { .. } => None,
        }
    }
    /// Returns record version when response contains a record.
    #[must_use]
    pub const fn version(&self) -> Option<u32> {
        match &self.kind {
            ResponseKind::Record { version, .. } => Some(*version),
            ResponseKind::Denied { .. } => None,
        }
    }
}

/// Server dance-cache query response, including denied and counted record forms.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgDanceQueryResponse {
    /// Validated branch and fields.
    pub response: DanceQueryResponse,
}

impl SmsgDanceQueryResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0452;

    /// Decodes denial marker or bounded record body.
    ///
    /// # Errors
    /// Returns a typed read, primitive, or allocation error for malformed input.
    pub fn decode_body(input: &[u8]) -> Result<Self, DanceMinigameError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, DanceMinigameError> {
        let raw_id = reader.read_u32_le()?;
        let response = if raw_id & 0x8000_0000 != 0 {
            DanceQueryResponse::denied(raw_id & 0x7FFF_FFFF)?
        } else {
            let guid = Guid::read_packed(reader)?;
            let name = WireCString::read_from_reader_with_minimum_remaining(reader, 8)?;
            let count_raw = reader.read_u32_le()?;
            let count = usize::try_from(count_raw).map_err(|_| {
                crate::codec::ReadError::LengthOverflow {
                    field: "dance move count",
                }
            })?;
            reader.require_count_fits(count, 4, 4)?;
            let mut moves = Vec::new();
            moves
                .try_reserve_exact(count)
                .map_err(|source: TryReserveError| DanceMinigameError::Allocation { source })?;
            for _ in 0..count {
                let move_id = i16::from_le_bytes(reader.read_u16_le()?.to_le_bytes());
                let chance = reader.read_u8()?;
                let move_type = reader.read_u8()?;
                moves.push(DanceMove {
                    move_id,
                    chance,
                    move_type,
                });
            }
            let version = reader.read_u32_le()?;
            DanceQueryResponse::record(raw_id, guid, name, moves, version)?
        };
        Ok(Self { response })
    }

    /// Returns checked exact body size.
    ///
    /// # Errors
    /// Returns a checked-length error if the move count or total size overflows.
    pub fn encoded_body_len(&self) -> Result<usize, DanceMinigameError> {
        match &self.response.kind {
            ResponseKind::Denied { .. } => Ok(4),
            ResponseKind::Record {
                guid, name, moves, ..
            } => {
                let count = u32::try_from(moves.len())
                    .map_err(|_| DanceMinigameError::MoveCountOverflow { count: moves.len() })?;
                let move_bytes = usize::try_from(count)
                    .map_err(|_| DanceMinigameError::LengthOverflow {
                        field: "dance move count",
                    })?
                    .checked_mul(4)
                    .ok_or(DanceMinigameError::LengthOverflow {
                        field: "dance move records",
                    })?;
                12_usize
                    .checked_add(name.encoded_nul_len()?)
                    .and_then(|length| length.checked_add(guid.encoded_packed_len()))
                    .and_then(|length| length.checked_add(move_bytes))
                    .ok_or(DanceMinigameError::LengthOverflow {
                        field: "dance query response",
                    })
            }
        }
    }

    /// Encodes complete response into a fresh, fallibly reserved buffer.
    ///
    /// # Errors
    /// Returns a typed validation, length, allocation, or writer error.
    pub fn encode_body(&self) -> Result<Vec<u8>, DanceMinigameError> {
        let length = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(length)?;
        match &self.response.kind {
            ResponseKind::Denied { dance_id } => writer.write_u32_le(dance_id | 0x8000_0000)?,
            ResponseKind::Record {
                dance_id,
                guid,
                name,
                moves,
                version,
            } => {
                let count = u32::try_from(moves.len())
                    .map_err(|_| DanceMinigameError::MoveCountOverflow { count: moves.len() })?;
                writer.write_u32_le(*dance_id)?;
                guid.write_packed(&mut writer)?;
                name.write_terminated(&mut writer)?;
                writer.write_u32_le(count)?;
                for movement in moves {
                    writer.write_u16_le(u16::from_le_bytes(movement.move_id.to_le_bytes()))?;
                    writer.write_u8(movement.chance)?;
                    writer.write_u8(movement.move_type)?;
                }
                writer.write_u32_le(*version)?;
            }
        }
        Ok(writer.finish())
    }
}
