use super::ObjectUpdateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid, Vector3};
use crate::world::movement::info::{MovementFlags, MovementInfo};

/// Nine movement rate words in native update order.
///
/// Each value retains raw IEEE-754 bits. Order: walk, run, run-back, swim,
/// swim-back, flight, flight-back, turn rate, pitch rate.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MovementRates([F32Bits; 9]);

impl MovementRates {
    /// Constructs all nine rate words in native wire order.
    pub const fn new(values: [F32Bits; 9]) -> Self {
        Self(values)
    }

    /// Borrows the nine raw rate words in native wire order.
    #[must_use]
    pub const fn values(&self) -> &[F32Bits; 9] {
        &self.0
    }

    /// Exact encoded size.
    pub const ENCODED_LEN: usize = 36;

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, ObjectUpdateError> {
        let mut values = [F32Bits::from_bits(0); 9];
        for value in &mut values {
            *value = F32Bits::from_bits(reader.read_u32_le()?);
        }
        Ok(Self(values))
    }

    pub(crate) fn write(&self, writer: &mut Writer) -> Result<(), ObjectUpdateError> {
        for value in &self.0 {
            writer.write_u32_le(value.bits())?;
        }
        Ok(())
    }
}

/// Create-object spline facing selector and payload.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum CreateSplineFacing {
    /// Selected by `FINAL_ANGLE` (`0x0002_0000`); one f32-bit word.
    Angle(F32Bits),
    /// Selected by `FINAL_TARGET` (`0x0001_0000`); one full u64 GUID.
    Target(Guid),
    /// Selected by `FINAL_POINT` (`0x0000_8000`); three f32-bit words.
    Point(Vector3),
}

/// Inputs for a create-object spline record.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct CreateSplineFields {
    /// Full raw spline flag word, including unknown bits.
    pub flags: u32,
    /// Native-priority facing payload, if any selector bit is set.
    pub facing: Option<CreateSplineFacing>,
    /// Elapsed time word.
    pub time_passed: u32,
    /// Duration word.
    pub duration: u32,
    /// Spline identifier word.
    pub id: u32,
    /// Raw duration modifier word.
    pub duration_mod: F32Bits,
    /// Raw next-duration modifier word.
    pub duration_mod_next: F32Bits,
    /// Raw vertical acceleration word.
    pub vertical_acceleration: F32Bits,
    /// Integer timing bits, retained without float conversion or sign policy.
    pub effect_start_time_bits: u32,
    /// Full node array, each element three f32-bit words.
    pub nodes: Vec<Vector3>,
    /// Raw spline mode octet.
    pub mode: u8,
    /// Final destination, always present after mode.
    pub final_destination: Vector3,
}

/// Create-object spline state; distinct from monster-movement spline data.
///
/// Wire order is flags, selected facing payload, time-passed/duration/id,
/// duration modifiers/acceleration, integer effect-start time, counted full
/// Vector3 nodes, mode octet, and final destination. Native-facing precedence
/// is `FINAL_ANGLE`, then `FINAL_TARGET`, then `FINAL_POINT`. Unknown flag bits and
/// all scalar/float words remain lossless.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CreateSpline(CreateSplineFields);

impl CreateSpline {
    /// `FINAL_POINT` selector bit.
    pub const FINAL_POINT: u32 = 0x0000_8000;
    /// `FINAL_TARGET` selector bit.
    pub const FINAL_TARGET: u32 = 0x0001_0000;
    /// `FINAL_ANGLE` selector bit.
    pub const FINAL_ANGLE: u32 = 0x0002_0000;

    /// Validates facing presence and variant against native flag precedence.
    ///
    /// # Errors
    /// Returns [`ObjectUpdateError::SplineFacing`] when selected facing data
    /// does not match the highest-priority selector.
    pub fn try_new(fields: CreateSplineFields) -> Result<Self, ObjectUpdateError> {
        let expected = if fields.flags & Self::FINAL_ANGLE != 0 {
            "angle"
        } else if fields.flags & Self::FINAL_TARGET != 0 {
            "target"
        } else if fields.flags & Self::FINAL_POINT != 0 {
            "point"
        } else {
            "none"
        };
        let actual = match fields.facing {
            Some(CreateSplineFacing::Angle(_)) => "angle",
            Some(CreateSplineFacing::Target(_)) => "target",
            Some(CreateSplineFacing::Point(_)) => "point",
            None => "none",
        };
        if expected != actual {
            return Err(ObjectUpdateError::SplineFacing {
                flags: fields.flags,
                expected,
                actual,
            });
        }
        Ok(Self(fields))
    }

    /// Borrows validated spline fields.
    #[must_use]
    pub const fn fields(&self) -> &CreateSplineFields {
        &self.0
    }

    /// Computes exact size with checked node-count and length arithmetic.
    ///
    /// # Errors
    /// Returns a typed write failure if count conversion or size arithmetic
    /// exceeds the host or native wire width.
    pub fn encoded_len(&self) -> Result<usize, ObjectUpdateError> {
        let _node_count = u32::try_from(self.0.nodes.len()).map_err(|_| {
            ObjectUpdateError::Write(crate::codec::WriteError::LengthOverflow {
                field: "create-spline node count",
            })
        })?;
        let node_bytes = self.0.nodes.len().checked_mul(Vector3::ENCODED_LEN).ok_or(
            crate::codec::WriteError::LengthOverflow {
                field: "create-spline node bytes",
            },
        )?;
        let facing_bytes = match self.0.facing {
            Some(CreateSplineFacing::Angle(_)) => 4,
            Some(CreateSplineFacing::Target(_)) => 8,
            Some(CreateSplineFacing::Point(_)) => Vector3::ENCODED_LEN,
            None => 0,
        };
        49_usize
            .checked_add(facing_bytes)
            .and_then(|length| length.checked_add(node_bytes))
            .ok_or(ObjectUpdateError::Write(
                crate::codec::WriteError::LengthOverflow {
                    field: "create-spline encoded length",
                },
            ))
    }

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, ObjectUpdateError> {
        let flags = reader.read_u32_le()?;
        let facing = if flags & Self::FINAL_ANGLE != 0 {
            Some(CreateSplineFacing::Angle(F32Bits::from_bits(
                reader.read_u32_le()?,
            )))
        } else if flags & Self::FINAL_TARGET != 0 {
            Some(CreateSplineFacing::Target(Guid::read_full(reader)?))
        } else if flags & Self::FINAL_POINT != 0 {
            Some(CreateSplineFacing::Point(Vector3::decode_le(
                reader.take(Vector3::ENCODED_LEN)?,
            )?))
        } else {
            None
        };
        let time_passed = reader.read_u32_le()?;
        let duration = reader.read_u32_le()?;
        let id = reader.read_u32_le()?;
        let duration_mod = F32Bits::from_bits(reader.read_u32_le()?);
        let duration_mod_next = F32Bits::from_bits(reader.read_u32_le()?);
        let vertical_acceleration = F32Bits::from_bits(reader.read_u32_le()?);
        let effect_start_time_bits = reader.read_u32_le()?;
        let raw_node_count = reader.read_u32_le()?;
        let node_count = usize::try_from(raw_node_count).map_err(|_| {
            ObjectUpdateError::Read(crate::codec::ReadError::LengthOverflow {
                field: "create-spline node count conversion",
            })
        })?;
        let node_bytes = node_count.checked_mul(Vector3::ENCODED_LEN).ok_or(
            crate::codec::ReadError::LengthOverflow {
                field: "create-spline node byte length",
            },
        )?;
        let suffix_bytes = 1_usize.checked_add(Vector3::ENCODED_LEN).ok_or(
            crate::codec::ReadError::LengthOverflow {
                field: "create-spline mode and destination length",
            },
        )?;
        let required = node_bytes.checked_add(suffix_bytes).ok_or(
            crate::codec::ReadError::LengthOverflow {
                field: "create-spline required suffix",
            },
        )?;
        let remaining = reader.remaining()?;
        if required > remaining {
            return Err(ObjectUpdateError::Read(
                crate::codec::ReadError::Truncated {
                    offset: reader.position(),
                    needed: required,
                    remaining,
                },
            ));
        }
        let mut nodes = Vec::new();
        nodes
            .try_reserve_exact(node_count)
            .map_err(|source| ObjectUpdateError::Allocation { source })?;
        for _ in 0..node_count {
            nodes.push(Vector3::decode_le(reader.take(Vector3::ENCODED_LEN)?)?);
        }
        let mode = reader.read_u8()?;
        let final_destination = Vector3::decode_le(reader.take(Vector3::ENCODED_LEN)?)?;
        Self::try_new(CreateSplineFields {
            flags,
            facing,
            time_passed,
            duration,
            id,
            duration_mod,
            duration_mod_next,
            vertical_acceleration,
            effect_start_time_bits,
            nodes,
            mode,
            final_destination,
        })
    }

    pub(crate) fn write(&self, writer: &mut Writer) -> Result<(), ObjectUpdateError> {
        let node_count = u32::try_from(self.0.nodes.len()).map_err(|_| {
            ObjectUpdateError::Write(crate::codec::WriteError::LengthOverflow {
                field: "create-spline node count",
            })
        })?;
        writer.write_u32_le(self.0.flags)?;
        if let Some(facing) = self.0.facing {
            match facing {
                CreateSplineFacing::Angle(value) => writer.write_u32_le(value.bits())?,
                CreateSplineFacing::Target(value) => writer.write_u64_le(value.value())?,
                CreateSplineFacing::Point(value) => writer.write_bytes(&value.encode_le())?,
            }
        }
        writer.write_u32_le(self.0.time_passed)?;
        writer.write_u32_le(self.0.duration)?;
        writer.write_u32_le(self.0.id)?;
        writer.write_u32_le(self.0.duration_mod.bits())?;
        writer.write_u32_le(self.0.duration_mod_next.bits())?;
        writer.write_u32_le(self.0.vertical_acceleration.bits())?;
        writer.write_u32_le(self.0.effect_start_time_bits)?;
        writer.write_u32_le(node_count)?;
        for node in &self.0.nodes {
            writer.write_bytes(&node.encode_le())?;
        }
        writer.write_u8(self.0.mode)?;
        writer.write_bytes(&self.0.final_destination.encode_le())?;
        Ok(())
    }
}

/// Living update data shared by selector 1 and create-object living branches.
///
/// Layout is a complete `MovementInfo`, nine f32-bit rates, and create-spline
/// state exactly when `MovementFlags::SPLINE_ENABLED` is set.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct LivingMovement {
    info: MovementInfo,
    rates: MovementRates,
    spline: Option<CreateSpline>,
}

impl LivingMovement {
    /// Constructs living data after checking optional spline presence.
    ///
    /// # Errors
    /// Returns [`ObjectUpdateError::ConditionalField`] if spline presence
    /// disagrees with `MovementInfo`'s `SPLINE_ENABLED` bit.
    pub fn try_new(
        info: MovementInfo,
        rates: MovementRates,
        spline: Option<CreateSpline>,
    ) -> Result<Self, ObjectUpdateError> {
        let selected = info.fields().flags.contains(MovementFlags::SPLINE_ENABLED);
        if selected != spline.is_some() {
            return Err(ObjectUpdateError::ConditionalField {
                field: "create spline",
                flags: info.fields().flags.bits(),
                expected: selected,
                present: spline.is_some(),
            });
        }
        Ok(Self {
            info,
            rates,
            spline,
        })
    }

    /// Borrows shared movement information.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.info
    }

    /// Returns all nine speed/rate words.
    #[must_use]
    pub const fn rates(&self) -> &MovementRates {
        &self.rates
    }

    /// Borrows optional create-object spline data.
    #[must_use]
    pub const fn spline(&self) -> Option<&CreateSpline> {
        self.spline.as_ref()
    }

    /// Computes exact encoded size.
    ///
    /// # Errors
    /// Returns a checked nested size error.
    pub fn encoded_len(&self) -> Result<usize, ObjectUpdateError> {
        let base = self
            .info
            .encoded_len()
            .checked_add(MovementRates::ENCODED_LEN)
            .ok_or(crate::codec::WriteError::LengthOverflow {
                field: "living movement base length",
            })?;
        match &self.spline {
            Some(spline) => {
                base.checked_add(spline.encoded_len()?)
                    .ok_or(ObjectUpdateError::Write(
                        crate::codec::WriteError::LengthOverflow {
                            field: "living movement encoded length",
                        },
                    ))
            }
            None => Ok(base),
        }
    }

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, ObjectUpdateError> {
        let info = MovementInfo::read(reader)?;
        let rates = MovementRates::read(reader)?;
        let spline = if info.fields().flags.contains(MovementFlags::SPLINE_ENABLED) {
            Some(CreateSpline::read(reader)?)
        } else {
            None
        };
        Ok(Self {
            info,
            rates,
            spline,
        })
    }

    pub(crate) fn write(&self, writer: &mut Writer) -> Result<(), ObjectUpdateError> {
        self.info.write(writer)?;
        self.rates.write(writer)?;
        if let Some(spline) = &self.spline {
            spline.write(writer)?;
        }
        Ok(())
    }
}
