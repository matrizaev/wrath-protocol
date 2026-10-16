use super::{PackedOffset, SplineError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Vector3;

/// Counted monster path, retaining zero-count's mandatory full vector.
///
/// Full vectors include cyclic fake points verbatim. Packed paths keep destination
/// separate from midpoint offsets; no coordinate reconstruction or route policy.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SplinePath {
    data: PathData,
    count: u32,
    length: usize,
}
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum PathData {
    Full {
        first: Vector3,
        rest: Vec<Vector3>,
    },
    Packed {
        destination: Vector3,
        offsets: Vec<PackedOffset>,
    },
}
impl SplinePath {
    /// Positive-count full path; first vector makes empty full paths impossible.
    /// # Errors
    /// Returns count or size overflow before accepting content.
    pub fn full(first: Vector3, rest: Vec<Vector3>) -> Result<Self, SplineError> {
        let count = positive_count(rest.len())?;
        Ok(Self {
            length: path_length(count, true)?,
            count,
            data: PathData::Full { first, rest },
        })
    }
    /// Count zero with one mandatory full vector, as consumed by native receiver.
    /// Normal validated `AzerothCore` Launch does not emit this count.
    pub const fn full_zero(first: Vector3) -> Self {
        Self {
            data: PathData::Full {
                first,
                rest: Vec::new(),
            },
            count: 0,
            length: 16,
        }
    }
    /// Positive-count packed path; count is one plus offset count.
    /// # Errors
    /// Returns count or size overflow, without truncating or wrapping.
    pub fn packed(destination: Vector3, offsets: Vec<PackedOffset>) -> Result<Self, SplineError> {
        let count = positive_count(offsets.len())?;
        Ok(Self {
            length: path_length(count, false)?,
            count,
            data: PathData::Packed {
                destination,
                offsets,
            },
        })
    }
    /// Packed count zero still carries a destination, unlike pinned gtker helper.
    pub const fn packed_zero(destination: Vector3) -> Self {
        Self {
            data: PathData::Packed {
                destination,
                offsets: Vec::new(),
            },
            count: 0,
            length: 16,
        }
    }
    /// Native count word, including its distinct zero representation.
    #[must_use]
    pub const fn count(&self) -> u32 {
        self.count
    }
    /// Whether full-vector mode is required by this representation.
    #[must_use]
    pub const fn is_full(&self) -> bool {
        matches!(self.data, PathData::Full { .. })
    }
    /// First full vector and remaining full vectors, or None for packed mode.
    #[must_use]
    pub fn full_nodes(&self) -> Option<(&Vector3, &[Vector3])> {
        match &self.data {
            PathData::Full { first, rest } => Some((first, rest)),
            PathData::Packed { .. } => None,
        }
    }
    /// Full destination and midpoint offsets, or None for full mode.
    #[must_use]
    pub fn packed_parts(&self) -> Option<(&Vector3, &[PackedOffset])> {
        match &self.data {
            PathData::Packed {
                destination,
                offsets,
            } => Some((destination, offsets)),
            PathData::Full { .. } => None,
        }
    }
    /// Exact bytes including u32 count; proved at construction.
    #[must_use]
    pub const fn encoded_len(&self) -> usize {
        self.length
    }

    pub(super) fn read(reader: &mut Reader<'_>, full: bool) -> Result<Self, SplineError> {
        let count = reader.read_u32_le()?;
        let length = path_length(count, full)?;
        let needed = length.checked_sub(4).ok_or(SplineError::CountOverflow)?;
        let remaining = reader.remaining()?;
        if needed > remaining {
            return Err(SplineError::InfeasibleCount {
                count,
                needed,
                remaining,
            });
        }
        let mut region = reader.subreader(needed)?;
        let first = Vector3::decode_le(region.take(12)?)?;
        let rest_count =
            usize::try_from(count.saturating_sub(1)).map_err(|_| SplineError::CountOverflow)?;
        let data = if full {
            let mut rest = Vec::new();
            rest.try_reserve_exact(rest_count)?;
            for _ in 0..rest_count {
                rest.push(Vector3::decode_le(region.take(12)?)?);
            }
            PathData::Full { first, rest }
        } else {
            let mut offsets = Vec::new();
            offsets.try_reserve_exact(rest_count)?;
            for _ in 0..rest_count {
                offsets.push(PackedOffset::from_bits(region.read_u32_le()?));
            }
            PathData::Packed {
                destination: first,
                offsets,
            }
        };
        region.finish()?;
        Ok(Self {
            data,
            count,
            length,
        })
    }
    pub(super) fn write(&self, writer: &mut Writer) -> Result<(), SplineError> {
        writer.write_u32_le(self.count)?;
        match &self.data {
            PathData::Full { first, rest } => {
                writer.write_bytes(&first.encode_le())?;
                for node in rest {
                    writer.write_bytes(&node.encode_le())?;
                }
            }
            PathData::Packed {
                destination,
                offsets,
            } => {
                writer.write_bytes(&destination.encode_le())?;
                for offset in offsets {
                    writer.write_u32_le(offset.bits())?;
                }
            }
        }
        Ok(())
    }
}
fn positive_count(rest: usize) -> Result<u32, SplineError> {
    u32::try_from(rest.checked_add(1).ok_or(SplineError::CountOverflow)?)
        .map_err(|_| SplineError::CountOverflow)
}
fn path_length(count: u32, full: bool) -> Result<usize, SplineError> {
    let count = usize::try_from(count).map_err(|_| SplineError::CountOverflow)?;
    if full {
        count.max(1).checked_mul(12).and_then(|n| n.checked_add(4))
    } else {
        count
            .saturating_sub(1)
            .checked_mul(4)
            .and_then(|n| n.checked_add(16))
    }
    .ok_or(SplineError::CountOverflow)
}
