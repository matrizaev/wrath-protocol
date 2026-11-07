use super::{MonsterMovementError, SplineRateKind, SplineStateKind};
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};

/// Server spline rate notification: packed GUID then f32; canonical length5..13.
///
/// Rates retain every IEEE-754 bit pattern. Speed eligibility is caller policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SplineRate {
    kind: SplineRateKind,
    guid: Guid,
    rate: F32Bits,
}
impl SplineRate {
    /// Constructs independent wire values, without gameplay validation.
    pub const fn new(kind: SplineRateKind, guid: Guid, rate: F32Bits) -> Self {
        Self { kind, guid, rate }
    }
    /// Server opcode identity.
    pub const fn kind(&self) -> SplineRateKind {
        self.kind
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Raw speed/angular-rate word.
    pub const fn rate(&self) -> F32Bits {
        self.rate
    }
    /// Decodes exactly one body for this typed opcode; input remains unchanged.
    /// # Errors
    /// Returns GUID, truncation or trailing-byte errors.
    pub fn decode_body(kind: SplineRateKind, input: &[u8]) -> Result<Self, MonsterMovementError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(kind, &mut reader)?;
        reader.finish()?;
        Ok(value)
    }
    pub(crate) fn decode_from_reader(
        kind: SplineRateKind,
        reader: &mut Reader<'_>,
    ) -> Result<Self, MonsterMovementError> {
        Ok(Self::new(
            kind,
            Guid::read_packed(reader)?,
            F32Bits::from_bits(reader.read_u32_le()?),
        ))
    }
    /// Exact canonical body length, excluding opcode/header.
    /// # Errors
    /// Returns checked size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MonsterMovementError> {
        rate_len(self.guid)
    }
    /// Encodes fresh owned bytes; no partial output escapes on error.
    /// # Errors
    /// Returns capacity or checked write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, MonsterMovementError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.rate.bits())?;
        Ok(writer.finish())
    }
}

/// Server spline state notification: packed GUID only, canonical length1..9.
/// Enable/disable operation comes from opcode, never an extra payload boolean.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SplineState {
    kind: SplineStateKind,
    guid: Guid,
}
impl SplineState {
    /// Constructs raw mover metadata.
    pub const fn new(kind: SplineStateKind, guid: Guid) -> Self {
        Self { kind, guid }
    }
    /// Server opcode identity.
    pub const fn kind(&self) -> SplineStateKind {
        self.kind
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Decodes exactly one body; input remains unchanged on failure.
    /// # Errors
    /// Returns GUID, truncation or trailing-byte failures.
    pub fn decode_body(kind: SplineStateKind, input: &[u8]) -> Result<Self, MonsterMovementError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(kind, &mut reader)?;
        reader.finish()?;
        Ok(value)
    }
    pub(crate) fn decode_from_reader(
        kind: SplineStateKind,
        reader: &mut Reader<'_>,
    ) -> Result<Self, MonsterMovementError> {
        Ok(Self::new(kind, Guid::read_packed(reader)?))
    }
    /// Exact canonical body length, excluding opcode/header.
    /// # Errors
    /// None: one packed GUID is bounded by nine bytes.
    pub fn encoded_body_len(&self) -> Result<usize, MonsterMovementError> {
        Ok(self.guid.encoded_packed_len())
    }
    /// Encodes fresh owned bytes, no partial caller output on failure.
    /// # Errors
    /// Returns capacity or checked write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, MonsterMovementError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        Ok(writer.finish())
    }
}

/// `SMSG_FLIGHT_SPLINE_SYNC` (0388, S→C): f32 then packed GUID, length5..13.
/// The float precedes GUID, unlike spline speed notifications.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgFlightSplineSync {
    elapsed: F32Bits,
    guid: Guid,
}
impl SmsgFlightSplineSync {
    /// Server-originated opcode.
    pub const OPCODE: u16 = 0x0388;
    /// Constructs lossless wire values; no elapsed-fraction range restriction.
    pub const fn new(elapsed: F32Bits, guid: Guid) -> Self {
        Self { elapsed, guid }
    }
    /// Raw elapsed value.
    pub const fn elapsed(&self) -> F32Bits {
        self.elapsed
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Decodes exactly one body without mutating input.
    /// # Errors
    /// Returns GUID, truncation or trailing-byte failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, MonsterMovementError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }
    pub(crate) fn decode_from_reader(
        reader: &mut Reader<'_>,
    ) -> Result<Self, MonsterMovementError> {
        Ok(Self::new(
            F32Bits::from_bits(reader.read_u32_le()?),
            Guid::read_packed(reader)?,
        ))
    }
    /// Exact canonical body length.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MonsterMovementError> {
        rate_len(self.guid)
    }
    /// Encodes fresh owned output, no partial bytes on failure.
    /// # Errors
    /// Returns capacity or checked write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, MonsterMovementError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.elapsed.bits())?;
        self.guid.write_packed(&mut writer)?;
        Ok(writer.finish())
    }
}

fn rate_len(guid: Guid) -> Result<usize, MonsterMovementError> {
    Ok(guid
        .encoded_packed_len()
        .checked_add(4)
        .ok_or(WriteError::LengthOverflow {
            field: "spline notification",
        })?)
}
