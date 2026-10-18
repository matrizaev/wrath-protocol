//! Packed transport-relative source/destination target record.

use super::super::SpellCastError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, Vector3};

/// Spell source/destination location with packed transport-relative GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct TargetLocation {
    transport: Guid,
    position: Vector3,
}

impl TargetLocation {
    /// Constructs a location without interpreting its GUID or float words.
    pub const fn new(transport: Guid, position: Vector3) -> Self {
        Self {
            transport,
            position,
        }
    }

    /// Returns the transport GUID; zero denotes no transport object.
    pub const fn transport(self) -> Guid {
        self.transport
    }

    /// Returns the three raw position words.
    pub const fn position(self) -> Vector3 {
        self.position
    }

    /// Returns packed GUID length plus three little-endian float words.
    #[must_use]
    pub fn encoded_len(self) -> usize {
        self.transport
            .encoded_packed_len()
            .saturating_add(Vector3::ENCODED_LEN)
    }

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, SpellCastError> {
        let transport = Guid::read_packed(reader)?;
        let position = Vector3::decode_le(reader.take(Vector3::ENCODED_LEN)?)?;
        Ok(Self::new(transport, position))
    }

    pub(crate) fn write(self, writer: &mut Writer) -> Result<(), SpellCastError> {
        self.transport.write_packed(writer)?;
        writer.write_bytes(&self.position.encode_le())?;
        Ok(())
    }
}
