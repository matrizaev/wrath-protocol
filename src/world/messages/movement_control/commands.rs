//! Reviewed forced server command bodies; opcode kinds have identical field tables.

use super::body::packed_len;
use super::{MovementControlError, ServerCounterKind, ServerRateKind};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};

/// Counter-only server command: packed GUID then u32 counter (5–13 bytes).
///
/// Distinct typed opcode kinds do not encode enable/disable as a payload bit.
/// Every GUID/counter is valid syntax; authorization and ACK matching are external.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCounterCommand {
    kind: ServerCounterKind,
    guid: Guid,
    counter: u32,
}
impl SmsgCounterCommand {
    /// Constructs independent raw metadata without gameplay checks.
    pub const fn new(kind: ServerCounterKind, guid: Guid, counter: u32) -> Self {
        Self {
            kind,
            guid,
            counter,
        }
    }
    /// Separately reviewed command opcode identity.
    pub const fn kind(&self) -> ServerCounterKind {
        self.kind
    }
    /// Mover GUID, not transport GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Raw server command counter.
    #[must_use]
    pub const fn counter(&self) -> u32 {
        self.counter
    }
    /// Decodes exactly one body for the supplied typed opcode.
    /// # Errors
    /// Returns typed packed-GUID, truncation or trailing-byte failures.
    pub fn decode_body(
        kind: ServerCounterKind,
        input: &[u8],
    ) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(kind, &mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(
        kind: ServerCounterKind,
        reader: &mut Reader<'_>,
    ) -> Result<Self, MovementControlError> {
        Ok(Self::new(
            kind,
            Guid::read_packed(reader)?,
            reader.read_u32_le()?,
        ))
    }
    /// Exact canonical body length, excluding opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        packed_len(self.guid, 4)
    }
    /// Encodes into privately reserved output, no partial caller bytes on error.
    /// # Errors
    /// Returns typed capacity or writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.counter)?;
        Ok(writer.finish())
    }
}

/// Forced rate/height command: packed GUID, counter, float bits (9–17 bytes).
///
/// Each kind independently establishes this field order. Run command00E2 has
/// an additional metadata octet and cannot be represented by this type.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgRateCommand {
    kind: ServerRateKind,
    guid: Guid,
    counter: u32,
    parameter: F32Bits,
}
impl SmsgRateCommand {
    /// Constructs without physical-plausibility or authorization policy.
    pub const fn new(kind: ServerRateKind, guid: Guid, counter: u32, parameter: F32Bits) -> Self {
        Self {
            kind,
            guid,
            counter,
            parameter,
        }
    }
    /// Command identity and interpretation of the parameter.
    pub const fn kind(&self) -> ServerRateKind {
        self.kind
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Raw server command counter.
    #[must_use]
    pub const fn counter(&self) -> u32 {
        self.counter
    }
    /// Speed, angular rate or collision height according to kind, without conversion.
    pub const fn parameter(&self) -> F32Bits {
        self.parameter
    }
    /// Decodes exactly one body; input and caller state remain unchanged on error.
    /// # Errors
    /// Returns typed GUID, truncation or trailing-byte errors.
    pub fn decode_body(kind: ServerRateKind, input: &[u8]) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(kind, &mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(
        kind: ServerRateKind,
        reader: &mut Reader<'_>,
    ) -> Result<Self, MovementControlError> {
        Ok(Self::new(
            kind,
            Guid::read_packed(reader)?,
            reader.read_u32_le()?,
            F32Bits::from_bits(reader.read_u32_le()?),
        ))
    }
    /// Exact canonical body length.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        packed_len(self.guid, 8)
    }
    /// Encodes fresh owned bytes, exposing no partial output on failure.
    /// # Errors
    /// Returns typed capacity or write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.counter)?;
        writer.write_u32_le(self.parameter.bits())?;
        Ok(writer.finish())
    }
}

/// `SMSG_FORCE_RUN_SPEED_CHANGE` (00E2): packed GUID, counter, u8, float.
///
/// Canonical length10–18 bytes. The metadata octet is not reserved zero: native
/// reader uses its nonzero state locally. All raw octets and speed bits survive.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgForceRunSpeedChange {
    guid: Guid,
    counter: u32,
    metadata: u8,
    speed: F32Bits,
}
impl SmsgForceRunSpeedChange {
    /// Server-originated opcode.
    pub const OPCODE: u16 = 0x00E2;
    /// Constructs raw metadata without gameplay checks.
    pub const fn new(guid: Guid, counter: u32, metadata: u8, speed: F32Bits) -> Self {
        Self {
            guid,
            counter,
            metadata,
            speed,
        }
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Server command counter.
    #[must_use]
    pub const fn counter(&self) -> u32 {
        self.counter
    }
    /// Raw command metadata octet.
    #[must_use]
    pub const fn metadata(&self) -> u8 {
        self.metadata
    }
    /// Lossless speed word.
    pub const fn speed(&self) -> F32Bits {
        self.speed
    }
    /// Decodes exactly one body, not opcode/header bytes.
    /// # Errors
    /// Returns typed GUID or complete-boundary errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(
        reader: &mut Reader<'_>,
    ) -> Result<Self, MovementControlError> {
        Ok(Self::new(
            Guid::read_packed(reader)?,
            reader.read_u32_le()?,
            reader.read_u8()?,
            F32Bits::from_bits(reader.read_u32_le()?),
        ))
    }
    /// Exact canonical body length.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        packed_len(self.guid, 9)
    }
    /// Encodes fresh owned output, no partial bytes escape on failure.
    /// # Errors
    /// Returns typed capacity or writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.counter)?;
        writer.write_u8(self.metadata)?;
        writer.write_u32_le(self.speed.bits())?;
        Ok(writer.finish())
    }
}
