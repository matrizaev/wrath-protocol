use super::MonsterMovementError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid, Vector3};
use crate::world::movement::spline::MovingSpline;

/// Monster-move selector and its required payload; STOP cannot carry a tail.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum MonsterMoveMode {
    /// Selector0, ordinary movement.
    Normal(MovingSpline),
    /// Selector1; terminates immediately, no flags/duration/path.
    Stop,
    /// Selector2, full facing point followed by moving spline.
    FacingSpot {
        /// Raw full XYZ facing position.
        position: Vector3,
        /// Required movement data.
        movement: MovingSpline,
    },
    /// Selector3, full eight-byte target GUID followed by moving spline.
    FacingTarget {
        /// Full, not packed, target GUID.
        target: Guid,
        /// Required movement data.
        movement: MovingSpline,
    },
    /// Selector4, raw angle followed by moving spline.
    FacingAngle {
        /// Raw IEEE-754 facing angle.
        angle: F32Bits,
        /// Required movement data.
        movement: MovingSpline,
    },
}
impl MonsterMoveMode {
    fn read(reader: &mut Reader<'_>) -> Result<Self, MonsterMovementError> {
        Ok(match reader.read_u8()? {
            0 => Self::Normal(MovingSpline::read(reader)?),
            1 => Self::Stop,
            2 => Self::FacingSpot {
                position: Vector3::decode_le(reader.take(12)?)?,
                movement: MovingSpline::read(reader)?,
            },
            3 => Self::FacingTarget {
                target: Guid::new(reader.read_u64_le()?),
                movement: MovingSpline::read(reader)?,
            },
            4 => Self::FacingAngle {
                angle: F32Bits::from_bits(reader.read_u32_le()?),
                movement: MovingSpline::read(reader)?,
            },
            selector => return Err(MonsterMovementError::Selector { selector }),
        })
    }
    fn encoded_len(&self) -> Result<usize, MonsterMovementError> {
        let (extra, movement): (usize, _) = match self {
            Self::Stop => return Ok(1),
            Self::Normal(movement) => (1, movement),
            Self::FacingSpot { movement, .. } => (13, movement),
            Self::FacingTarget { movement, .. } => (9, movement),
            Self::FacingAngle { movement, .. } => (5, movement),
        };
        add_len(extra, movement.encoded_len()?)
    }
    fn write(&self, writer: &mut Writer) -> Result<(), MonsterMovementError> {
        let movement = match self {
            Self::Stop => {
                writer.write_u8(1)?;
                return Ok(());
            }
            Self::Normal(movement) => {
                writer.write_u8(0)?;
                movement
            }
            Self::FacingSpot { position, movement } => {
                writer.write_u8(2)?;
                writer.write_bytes(&position.encode_le())?;
                movement
            }
            Self::FacingTarget { target, movement } => {
                writer.write_u8(3)?;
                writer.write_u64_le(target.value())?;
                movement
            }
            Self::FacingAngle { angle, movement } => {
                writer.write_u8(4)?;
                writer.write_u32_le(angle.bits())?;
                movement
            }
        };
        movement.write(writer)?;
        Ok(())
    }
}

/// `SMSG_MONSTER_MOVE` (00DD, S→C), packed mover GUID then monster spline record.
///
/// Common suffix: raw u8, XYZ12, spline ID:u32, selector:u8 + selected payload.
/// Canonical STOP length19..27; moving size depends on facing, independent tails
/// and counted path. No route feasibility, timing or float plausibility policy.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMonsterMove {
    guid: Guid,
    unknown: u8,
    start: Vector3,
    spline_id: u32,
    mode: MonsterMoveMode,
}
impl SmsgMonsterMove {
    /// Server-originated opcode.
    pub const OPCODE: u16 = 0x00DD;
    /// Constructs independent fields and validated state-specific mode.
    pub const fn new(
        guid: Guid,
        unknown: u8,
        start: Vector3,
        spline_id: u32,
        mode: MonsterMoveMode,
    ) -> Self {
        Self {
            guid,
            unknown,
            start,
            spline_id,
            mode,
        }
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Raw metadata octet; not reserved zero.
    #[must_use]
    pub const fn unknown(&self) -> u8 {
        self.unknown
    }
    /// Raw spline starting point.
    #[must_use]
    pub const fn start(&self) -> &Vector3 {
        &self.start
    }
    /// Raw spline identifier.
    #[must_use]
    pub const fn spline_id(&self) -> u32 {
        self.spline_id
    }
    /// Selector and required state-specific payload.
    #[must_use]
    pub const fn mode(&self) -> &MonsterMoveMode {
        &self.mode
    }
    /// Decodes exactly one body; no caller state or input mutation on failure.
    /// # Errors
    /// Returns typed primitive, selector, spline count/allocation or boundary errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, MonsterMovementError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }
    pub(crate) fn decode_from_reader(
        reader: &mut Reader<'_>,
    ) -> Result<Self, MonsterMovementError> {
        let guid = Guid::read_packed(reader)?;
        Self::read_tail(guid, reader)
    }
    /// Exact canonical body length, excluding opcode/header.
    /// # Errors
    /// Returns checked host size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MonsterMovementError> {
        add_len(
            add_len(self.guid.encoded_packed_len(), 17)?,
            self.mode.encoded_len()?,
        )
    }
    /// Encodes fresh reserved bytes; no partial output exposed on failure.
    /// # Errors
    /// Returns typed size, capacity or writing failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, MonsterMovementError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        self.write_tail(&mut writer)?;
        Ok(writer.finish())
    }
    fn read_tail(guid: Guid, reader: &mut Reader<'_>) -> Result<Self, MonsterMovementError> {
        Ok(Self::new(
            guid,
            reader.read_u8()?,
            Vector3::decode_le(reader.take(12)?)?,
            reader.read_u32_le()?,
            MonsterMoveMode::read(reader)?,
        ))
    }
    fn write_tail(&self, writer: &mut Writer) -> Result<(), MonsterMovementError> {
        writer.write_u8(self.unknown)?;
        writer.write_bytes(&self.start.encode_le())?;
        writer.write_u32_le(self.spline_id)?;
        self.mode.write(writer)
    }
}

/// `SMSG_MONSTER_MOVE_TRANSPORT` (02AE, S→C).
///
/// Mover packed GUID, transport packed GUID, signed i8 seat, then ordinary
/// monster record suffix. Canonical STOP length21..37. Transport fields precede
/// ordinary unknown octet; neither GUID nor seat is application-validated.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMonsterMoveTransport {
    movement: SmsgMonsterMove,
    transport: Guid,
    seat: i8,
}
impl SmsgMonsterMoveTransport {
    /// Server-originated opcode.
    pub const OPCODE: u16 = 0x02AE;
    /// Adds transport prefix to a validated ordinary monster record.
    pub const fn new(movement: SmsgMonsterMove, transport: Guid, seat: i8) -> Self {
        Self {
            movement,
            transport,
            seat,
        }
    }
    /// Common mover/metadata/selector data, excluding transport prefix.
    #[must_use]
    pub const fn movement(&self) -> &SmsgMonsterMove {
        &self.movement
    }
    /// Transport GUID, not mover GUID.
    pub const fn transport(&self) -> Guid {
        self.transport
    }
    /// Signed wire seat, including negative sentinel values.
    #[must_use]
    pub const fn seat(&self) -> i8 {
        self.seat
    }
    /// Decodes exactly one body; input and caller state unchanged on failure.
    /// # Errors
    /// Returns typed primitive, selector, spline or boundary failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, MonsterMovementError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }
    pub(crate) fn decode_from_reader(
        reader: &mut Reader<'_>,
    ) -> Result<Self, MonsterMovementError> {
        let guid = Guid::read_packed(reader)?;
        let transport = Guid::read_packed(reader)?;
        let seat = i8::from_le_bytes(reader.read_array()?);
        let movement = SmsgMonsterMove::read_tail(guid, reader)?;
        Ok(Self::new(movement, transport, seat))
    }
    /// Exact canonical body length, excluding opcode/header.
    /// # Errors
    /// Returns checked host size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MonsterMovementError> {
        add_len(
            add_len(
                self.movement.encoded_body_len()?,
                self.transport.encoded_packed_len(),
            )?,
            1,
        )
    }
    /// Encodes fresh owned bytes; no partial caller output escapes on failure.
    /// # Errors
    /// Returns typed size, capacity or write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, MonsterMovementError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.movement.guid.write_packed(&mut writer)?;
        self.transport.write_packed(&mut writer)?;
        writer.write_bytes(&self.seat.to_le_bytes())?;
        self.movement.write_tail(&mut writer)?;
        Ok(writer.finish())
    }
}
fn add_len(a: usize, b: usize) -> Result<usize, MonsterMovementError> {
    Ok(a.checked_add(b).ok_or(WriteError::LengthOverflow {
        field: "monster movement body",
    })?)
}
