use super::ObjectUpdateError;
use super::movement::LivingMovement;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid, Vector3, Vector4};

/// Raw create-record update-flag word, preserving unknown bits.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct UpdateFlags(u16);

impl UpdateFlags {
    /// SELF bit.
    pub const SELF: u16 = 0x0001;
    /// TRANSPORT bit.
    pub const TRANSPORT: u16 = 0x0002;
    /// `HAS_ATTACKING_TARGET` bit.
    pub const HAS_ATTACKING_TARGET: u16 = 0x0004;
    /// Raw word selected by bit `0x0008`.
    pub const RAW_WORD_0008: u16 = 0x0008;
    /// Raw word selected by bit `0x0010`.
    pub const RAW_WORD_0010: u16 = 0x0010;
    /// LIVING body selector.
    pub const LIVING: u16 = 0x0020;
    /// Stationary Vector4 body selector.
    pub const HAS_POSITION: u16 = 0x0040;
    /// Vehicle ID/orientation tail selector.
    pub const VEHICLE: u16 = 0x0080;
    /// Transport-position body selector, higher precedence than `HAS_POSITION`.
    pub const POSITION: u16 = 0x0100;
    /// Packed rotation tail selector.
    pub const ROTATION: u16 = 0x0200;

    /// Constructs a raw flag set without discarding unknown bits.
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    /// Returns all raw flag bits.
    #[must_use]
    pub const fn bits(self) -> u16 {
        self.0
    }

    /// Tests whether all supplied bits are present.
    #[must_use]
    pub const fn contains(self, bits: u16) -> bool {
        self.0 & bits == bits
    }
}

/// Vehicle ID and orientation tail selected by update flag bit `0x0080`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct VehicleUpdate {
    /// Raw vehicle identifier.
    pub id: u32,
    /// Raw IEEE-754 orientation word.
    pub orientation: F32Bits,
}

/// Mutually ordered primary body selected by create-record flags.
///
/// LIVING takes precedence over POSITION; POSITION takes precedence over
/// `HAS_POSITION`. If none selected, no primary body is present. Other flags do
/// not change this branch order.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum MovementBlockBody {
    /// `MovementInfo`, nine rates, and optional create spline.
    Living(LivingMovement),
    /// Packed transport GUID followed by eight f32-bit words: position XYZ,
    /// transport-offset XYZ, orientation, and one additional orientation word.
    TransportPosition {
        /// Packed transport GUID.
        transport_guid: Guid,
        /// First three position words.
        position: Vector3,
        /// Next three transport-offset words.
        transport_offset: Vector3,
        /// First orientation word.
        orientation: F32Bits,
        /// Final orientation word, retained without interpretation.
        final_orientation: F32Bits,
    },
    /// Stationary position Vector4 body.
    Position(Vector4),
    /// No primary movement body selected.
    None,
}

/// Inputs for an immutable, flag-validated create movement block.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct MovementBlockFields {
    /// Full raw u16 `UpdateFlag` word.
    pub flags: UpdateFlags,
    /// Selected primary body, using native precedence.
    pub body: MovementBlockBody,
    /// Raw u32 selected by flag bit `0x0008`.
    pub raw_word_0008: Option<u32>,
    /// Raw u32 selected by flag bit `0x0010`.
    pub raw_word_0010: Option<u32>,
    /// Packed target GUID selected by flag bit `0x0004`.
    pub attacking_target: Option<Guid>,
    /// Transport progress in milliseconds selected by flag bit `0x0002`.
    pub transport_progress_ms: Option<u32>,
    /// Vehicle tail selected by flag bit `0x0080`.
    pub vehicle: Option<VehicleUpdate>,
    /// Full raw packed-world-rotation u64 selected by flag bit `0x0200`.
    pub rotation: Option<u64>,
}

/// Validated create-object movement block.
///
/// This type does not apply to selector-1 MOVEMENT records, whose native body
/// has no `UpdateFlag` prefix. All `UpdateFlag` predicates are independent except
/// for native primary-body precedence; unknown bits remain unchanged.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MovementBlock(MovementBlockFields);

impl MovementBlock {
    /// Constructs a block after validating branch and optional-tail presence.
    ///
    /// # Errors
    /// Returns [`ObjectUpdateError::ConditionalField`] for a body/tail mismatch.
    pub fn try_new(fields: MovementBlockFields) -> Result<Self, ObjectUpdateError> {
        let bits = fields.flags.bits();
        let (expected_body, actual_body) = if bits & UpdateFlags::LIVING != 0 {
            ("living", body_name(&fields.body))
        } else if bits & UpdateFlags::POSITION != 0 {
            ("transport position", body_name(&fields.body))
        } else if bits & UpdateFlags::HAS_POSITION != 0 {
            ("position", body_name(&fields.body))
        } else {
            ("none", body_name(&fields.body))
        };
        if expected_body != actual_body {
            return Err(ObjectUpdateError::InvalidUpdateBody {
                flags: bits,
                expected: expected_body,
                actual: actual_body,
            });
        }
        for (field, selected, present) in [
            (
                "raw word 0x0008",
                bits & UpdateFlags::RAW_WORD_0008 != 0,
                fields.raw_word_0008.is_some(),
            ),
            (
                "raw word 0x0010",
                bits & UpdateFlags::RAW_WORD_0010 != 0,
                fields.raw_word_0010.is_some(),
            ),
            (
                "attacking target",
                bits & UpdateFlags::HAS_ATTACKING_TARGET != 0,
                fields.attacking_target.is_some(),
            ),
            (
                "transport progress",
                bits & UpdateFlags::TRANSPORT != 0,
                fields.transport_progress_ms.is_some(),
            ),
            (
                "vehicle",
                bits & UpdateFlags::VEHICLE != 0,
                fields.vehicle.is_some(),
            ),
            (
                "rotation",
                bits & UpdateFlags::ROTATION != 0,
                fields.rotation.is_some(),
            ),
        ] {
            if selected != present {
                return Err(ObjectUpdateError::ConditionalField {
                    field,
                    flags: u32::from(bits),
                    expected: selected,
                    present,
                });
            }
        }
        Ok(Self(fields))
    }

    /// Borrows validated create movement fields.
    #[must_use]
    pub const fn fields(&self) -> &MovementBlockFields {
        &self.0
    }

    /// Computes exact encoded size.
    ///
    /// # Errors
    /// Returns checked nested size errors.
    pub fn encoded_len(&self) -> Result<usize, ObjectUpdateError> {
        let body_length = match &self.0.body {
            MovementBlockBody::Living(living) => living.encoded_len()?,
            MovementBlockBody::TransportPosition { transport_guid, .. } => checked_add(
                checked_add(
                    checked_add(
                        transport_guid.encoded_packed_len(),
                        Vector3::ENCODED_LEN,
                        "create transport-position GUID and position length",
                    )?,
                    Vector3::ENCODED_LEN,
                    "create transport-position second vector length",
                )?,
                8,
                "create transport-position orientation words length",
            )?,
            MovementBlockBody::Position(_) => Vector4::ENCODED_LEN,
            MovementBlockBody::None => 0,
        };
        let mut length = checked_add(2, body_length, "create movement body length")?;
        for (present, size, field) in [
            (self.0.raw_word_0008.is_some(), 4, "raw word 0x0008 length"),
            (self.0.raw_word_0010.is_some(), 4, "raw word 0x0010 length"),
            (
                self.0.transport_progress_ms.is_some(),
                4,
                "transport progress length",
            ),
            (self.0.vehicle.is_some(), 8, "vehicle tail length"),
            (self.0.rotation.is_some(), 8, "rotation tail length"),
        ] {
            if present {
                length = checked_add(length, size, field)?;
            }
        }
        if let Some(target) = self.0.attacking_target {
            length = checked_add(
                length,
                target.encoded_packed_len(),
                "packed target GUID length",
            )?;
        }
        Ok(length)
    }

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, ObjectUpdateError> {
        let flags = UpdateFlags::from_bits(reader.read_u16_le()?);
        let body = if flags.contains(UpdateFlags::LIVING) {
            MovementBlockBody::Living(LivingMovement::read(reader)?)
        } else if flags.contains(UpdateFlags::POSITION) {
            MovementBlockBody::TransportPosition {
                transport_guid: Guid::read_packed(reader)?,
                position: Vector3::decode_le(reader.take(Vector3::ENCODED_LEN)?)?,
                transport_offset: Vector3::decode_le(reader.take(Vector3::ENCODED_LEN)?)?,
                orientation: F32Bits::from_bits(reader.read_u32_le()?),
                final_orientation: F32Bits::from_bits(reader.read_u32_le()?),
            }
        } else if flags.contains(UpdateFlags::HAS_POSITION) {
            MovementBlockBody::Position(Vector4::decode_le(reader.take(Vector4::ENCODED_LEN)?)?)
        } else {
            MovementBlockBody::None
        };
        let raw_word_0008 = if flags.contains(UpdateFlags::RAW_WORD_0008) {
            Some(reader.read_u32_le()?)
        } else {
            None
        };
        let raw_word_0010 = if flags.contains(UpdateFlags::RAW_WORD_0010) {
            Some(reader.read_u32_le()?)
        } else {
            None
        };
        let attacking_target = if flags.contains(UpdateFlags::HAS_ATTACKING_TARGET) {
            Some(Guid::read_packed(reader)?)
        } else {
            None
        };
        let transport_progress_ms = if flags.contains(UpdateFlags::TRANSPORT) {
            Some(reader.read_u32_le()?)
        } else {
            None
        };
        let vehicle = if flags.contains(UpdateFlags::VEHICLE) {
            Some(VehicleUpdate {
                id: reader.read_u32_le()?,
                orientation: F32Bits::from_bits(reader.read_u32_le()?),
            })
        } else {
            None
        };
        let rotation = if flags.contains(UpdateFlags::ROTATION) {
            Some(reader.read_u64_le()?)
        } else {
            None
        };
        Self::try_new(MovementBlockFields {
            flags,
            body,
            raw_word_0008,
            raw_word_0010,
            attacking_target,
            transport_progress_ms,
            vehicle,
            rotation,
        })
    }

    pub(crate) fn write(&self, writer: &mut Writer) -> Result<(), ObjectUpdateError> {
        writer.write_u16_le(self.0.flags.bits())?;
        match &self.0.body {
            MovementBlockBody::Living(living) => living.write(writer)?,
            MovementBlockBody::TransportPosition {
                transport_guid,
                position,
                transport_offset,
                orientation,
                final_orientation,
            } => {
                transport_guid.write_packed(writer)?;
                writer.write_bytes(&position.encode_le())?;
                writer.write_bytes(&transport_offset.encode_le())?;
                writer.write_u32_le(orientation.bits())?;
                writer.write_u32_le(final_orientation.bits())?;
            }
            MovementBlockBody::Position(position) => {
                writer.write_bytes(&position.encode_le())?;
            }
            MovementBlockBody::None => {}
        }
        if let Some(value) = self.0.raw_word_0008 {
            writer.write_u32_le(value)?;
        }
        if let Some(value) = self.0.raw_word_0010 {
            writer.write_u32_le(value)?;
        }
        if let Some(value) = self.0.attacking_target {
            value.write_packed(writer)?;
        }
        if let Some(value) = self.0.transport_progress_ms {
            writer.write_u32_le(value)?;
        }
        if let Some(value) = self.0.vehicle {
            writer.write_u32_le(value.id)?;
            writer.write_u32_le(value.orientation.bits())?;
        }
        if let Some(value) = self.0.rotation {
            writer.write_u64_le(value)?;
        }
        Ok(())
    }
}

fn body_name(body: &MovementBlockBody) -> &'static str {
    match body {
        MovementBlockBody::Living(_) => "living",
        MovementBlockBody::TransportPosition { .. } => "transport position",
        MovementBlockBody::Position(_) => "position",
        MovementBlockBody::None => "none",
    }
}

fn checked_add(left: usize, right: usize, field: &'static str) -> Result<usize, ObjectUpdateError> {
    left.checked_add(right).ok_or(ObjectUpdateError::Write(
        crate::codec::WriteError::LengthOverflow { field },
    ))
}
