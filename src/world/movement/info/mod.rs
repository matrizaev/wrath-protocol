//! Shared Wrath `MovementInfo`, used in both wire directions.
//!
//! Wire order: u32 primary mask, u16 extra mask, u32 timestamp, XYZO,
//! optional transport, optional pitch, always-present u32 fall time,
//! optional four-word jump, optional spline elevation. All scalars are LE.
//! Base length is 30 bytes; maximum is 88. Transport adds packed GUID (1–9),
//! XYZO (16), time (4), seat (1), and optionally time2 (4). Pitch and spline
//! add four bytes each; jump adds sixteen. Unknown mask bits are preserved.
//! Opposing motion, coordinate ranges and other gameplay rules are not checked.
//!
//! No outer mover GUID, opcode, frame, speed or spline-path tail belongs here.
//! Complete decoding rejects trailing bytes; nested parsing reports consumed
//! length. Packed GUIDs accept selected zero octets and encode canonically.

pub use self::error::MovementInfoError;
pub use self::flags::{ExtraMovementFlags, MovementFlags};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid, Vector4};

mod error;
mod flags;

/// Packed transport GUID and its mask-selected movement data.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct TransportMovement {
    guid: Guid,
    position: Vector4,
    time: u32,
    seat: u8,
    time2: Option<u32>,
}

impl TransportMovement {
    /// Constructs transport data. The enclosing movement constructor checks
    /// time2 presence against extra `INTERPOLATED_MOVEMENT`.
    pub const fn new(
        guid: Guid,
        position: Vector4,
        time: u32,
        seat: u8,
        time2: Option<u32>,
    ) -> Self {
        Self {
            guid,
            position,
            time,
            seat,
            time2,
        }
    }

    /// Transport GUID, distinct from the outer mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Transport-relative XYZO raw float words.
    #[must_use]
    pub const fn position(&self) -> &Vector4 {
        &self.position
    }
    /// First raw transport time word.
    #[must_use]
    pub const fn time(&self) -> u32 {
        self.time
    }
    /// Raw seat octet, including 0xFF.
    #[must_use]
    pub const fn seat(&self) -> u8 {
        self.seat
    }
    /// Second time, selected only inside `ON_TRANSPORT`.
    #[must_use]
    pub const fn time2(&self) -> Option<u32> {
        self.time2
    }
}

/// Four ordered lossless jump words. Slot A/B have no claimed trig semantics.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct JumpMovement {
    z_speed: F32Bits,
    slot_a: F32Bits,
    slot_b: F32Bits,
    xy_speed: F32Bits,
}

impl JumpMovement {
    /// Constructs physical z/A/B/XY order, without sine/cosine aliases.
    pub const fn new(
        z_speed: F32Bits,
        slot_a: F32Bits,
        slot_b: F32Bits,
        xy_speed: F32Bits,
    ) -> Self {
        Self {
            z_speed,
            slot_a,
            slot_b,
            xy_speed,
        }
    }
    /// First jump word.
    pub const fn z_speed(&self) -> F32Bits {
        self.z_speed
    }
    /// Second jump word; semantic angle label unknown.
    pub const fn slot_a(&self) -> F32Bits {
        self.slot_a
    }
    /// Third jump word; semantic angle label unknown.
    pub const fn slot_b(&self) -> F32Bits {
        self.slot_b
    }
    /// Fourth jump word.
    pub const fn xy_speed(&self) -> F32Bits {
        self.xy_speed
    }
}

/// Construction inputs in physical wire order. Conversion validates presence.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct MovementInfoFields {
    /// Raw-preserving u32 primary mask.
    pub flags: MovementFlags,
    /// Raw-preserving u16 extra mask.
    pub extra_flags: ExtraMovementFlags,
    /// Raw timestamp word.
    pub timestamp: u32,
    /// Base x/y/z/orientation float words.
    pub position: Vector4,
    /// Selected by primary `ON_TRANSPORT`.
    pub transport: Option<TransportMovement>,
    /// One word selected by SWIMMING, FLYING or `ALWAYS_ALLOW_PITCHING`.
    pub pitch: Option<F32Bits>,
    /// Always-present raw integer fall time, never numerically converted to f32.
    pub fall_time: u32,
    /// Selected by FALLING (not `FALLING_FAR`).
    pub jump: Option<JumpMovement>,
    /// Selected by `SPLINE_ELEVATION`.
    pub spline_elevation: Option<F32Bits>,
}

/// Immutable, validated shared movement information.
///
/// Independent flag-selected fields must match their selectors. Interpolation
/// without transport is valid and adds no bytes. Float words preserve signed
/// zero and NaN payloads. Successful decoding establishes syntax, not eligibility.
///
/// ```
/// use wrath_protocol::world::movement::info::MovementInfo;
/// let bytes = [0_u8; 30];
/// let info = MovementInfo::decode(&bytes)?;
/// assert_eq!(info.fields().fall_time, 0);
/// assert_eq!(info.encoded_len(), 30);
/// assert_eq!(info.encode()?, bytes);
/// # Ok::<(), wrath_protocol::world::movement::info::MovementInfoError>(())
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MovementInfo(MovementInfoFields);

impl TryFrom<MovementInfoFields> for MovementInfo {
    type Error = MovementInfoError;

    fn try_from(fields: MovementInfoFields) -> Result<Self, Self::Error> {
        let checks = [
            (
                "transport",
                fields.flags.contains(MovementFlags::ON_TRANSPORT),
                fields.transport.is_some(),
            ),
            (
                "transport.time2",
                fields.transport.is_some()
                    && fields
                        .extra_flags
                        .contains(ExtraMovementFlags::INTERPOLATED_MOVEMENT),
                fields.transport.is_some_and(|t| t.time2.is_some()),
            ),
            (
                "pitch",
                selects_pitch(fields.flags, fields.extra_flags),
                fields.pitch.is_some(),
            ),
            (
                "jump",
                fields.flags.contains(MovementFlags::FALLING),
                fields.jump.is_some(),
            ),
            (
                "spline_elevation",
                fields.flags.contains(MovementFlags::SPLINE_ELEVATION),
                fields.spline_elevation.is_some(),
            ),
        ];
        for (field, expected, present) in checks {
            if expected != present {
                return Err(MovementInfoError::ConditionalField {
                    field,
                    flags: fields.flags.bits(),
                    extra_flags: fields.extra_flags.bits(),
                    expected,
                    present,
                });
            }
        }
        Ok(Self(fields))
    }
}

impl MovementInfo {
    /// Borrows validated fields. No mutable access can break mask/tail coupling.
    #[must_use]
    pub const fn fields(&self) -> &MovementInfoFields {
        &self.0
    }

    /// Decodes exactly one standalone shared record, without outer mover GUID.
    /// Failure leaves borrowed input untouched; no partial value escapes.
    ///
    /// # Errors
    /// Returns typed truncation, primitive or trailing-byte errors.
    pub fn decode(input: &[u8]) -> Result<Self, MovementInfoError> {
        let mut reader = Reader::new(input);
        let value = Self::read(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    /// Decodes a nested record and returns its exact consumed byte count.
    /// Truncation is a typed error, not a successful short record. Failure
    /// leaves caller input untouched; success does not consume a following tail.
    ///
    /// # Errors
    /// Returns typed truncation or primitive failures.
    pub fn decode_prefix(input: &[u8]) -> Result<(Self, usize), MovementInfoError> {
        let mut reader = Reader::new(input);
        let value = Self::read(&mut reader)?;
        Ok((value, reader.position()))
    }

    /// Canonical encoded record length (30–88), excluding all outer fields.
    #[must_use]
    pub fn encoded_len(&self) -> usize {
        let f = &self.0;
        let transport = f.transport.map_or(0, |t| {
            t.guid
                .encoded_packed_len()
                .saturating_add(21)
                .saturating_add(if t.time2.is_some() { 4 } else { 0 })
        });
        // Fixed maximum 88 proves these bounded additions cannot overflow.
        30_usize
            .saturating_add(transport)
            .saturating_add(if f.pitch.is_some() { 4 } else { 0 })
            .saturating_add(if f.jump.is_some() { 16 } else { 0 })
            .saturating_add(if f.spline_elevation.is_some() { 4 } else { 0 })
    }

    /// Encodes into freshly reserved owned bytes. Failure exposes no partial
    /// output and changes no caller state. Packed transport GUID is canonical.
    ///
    /// # Errors
    /// Returns typed allocation or byte-writing failures.
    pub fn encode(&self) -> Result<Vec<u8>, MovementInfoError> {
        let mut writer = Writer::with_capacity(self.encoded_len())?;
        self.write(&mut writer)?;
        Ok(writer.finish())
    }

    // A failed nested read can advance this private cursor; enclosing decoders
    // discard it on failure. Individual scalar reads remain atomic.
    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, MovementInfoError> {
        let flags = MovementFlags::from_bits(reader.read_u32_le()?);
        let extra_flags = ExtraMovementFlags::from_bits(reader.read_u16_le()?);
        let timestamp = reader.read_u32_le()?;
        let position = Vector4::decode_le(reader.take(16)?)?;
        let transport = if flags.contains(MovementFlags::ON_TRANSPORT) {
            Some(TransportMovement::new(
                Guid::read_packed(reader)?,
                Vector4::decode_le(reader.take(16)?)?,
                reader.read_u32_le()?,
                reader.read_u8()?,
                if extra_flags.contains(ExtraMovementFlags::INTERPOLATED_MOVEMENT) {
                    Some(reader.read_u32_le()?)
                } else {
                    None
                },
            ))
        } else {
            None
        };
        let pitch = if selects_pitch(flags, extra_flags) {
            Some(F32Bits::from_bits(reader.read_u32_le()?))
        } else {
            None
        };
        let fall_time = reader.read_u32_le()?;
        let jump = if flags.contains(MovementFlags::FALLING) {
            Some(JumpMovement::new(
                F32Bits::from_bits(reader.read_u32_le()?),
                F32Bits::from_bits(reader.read_u32_le()?),
                F32Bits::from_bits(reader.read_u32_le()?),
                F32Bits::from_bits(reader.read_u32_le()?),
            ))
        } else {
            None
        };
        let spline_elevation = if flags.contains(MovementFlags::SPLINE_ELEVATION) {
            Some(F32Bits::from_bits(reader.read_u32_le()?))
        } else {
            None
        };
        // Presence established directly by the same predicates as construction.
        Ok(Self(MovementInfoFields {
            flags,
            extra_flags,
            timestamp,
            position,
            transport,
            pitch,
            fall_time,
            jump,
            spline_elevation,
        }))
    }

    // Partial private output on append failure must be discarded by parent.
    pub(crate) fn write(&self, writer: &mut Writer) -> Result<(), MovementInfoError> {
        let f = &self.0;
        writer.write_u32_le(f.flags.bits())?;
        writer.write_u16_le(f.extra_flags.bits())?;
        writer.write_u32_le(f.timestamp)?;
        writer.write_bytes(&f.position.encode_le())?;
        if let Some(t) = f.transport {
            t.guid.write_packed(writer)?;
            writer.write_bytes(&t.position.encode_le())?;
            writer.write_u32_le(t.time)?;
            writer.write_u8(t.seat)?;
            if let Some(time2) = t.time2 {
                writer.write_u32_le(time2)?;
            }
        }
        if let Some(pitch) = f.pitch {
            writer.write_u32_le(pitch.bits())?;
        }
        writer.write_u32_le(f.fall_time)?;
        if let Some(j) = f.jump {
            for word in [j.z_speed, j.slot_a, j.slot_b, j.xy_speed] {
                writer.write_u32_le(word.bits())?;
            }
        }
        if let Some(spline) = f.spline_elevation {
            writer.write_u32_le(spline.bits())?;
        }
        Ok(())
    }
}

fn selects_pitch(flags: MovementFlags, extra: ExtraMovementFlags) -> bool {
    flags.contains(MovementFlags::SWIMMING)
        || flags.contains(MovementFlags::FLYING)
        || extra.contains(ExtraMovementFlags::ALWAYS_ALLOW_PITCHING)
}
