//! Native client acknowledgement layouts, with packed mover GUID prefixes.

use super::body::{movement_len, read_info, write_info};
use super::{ClientCounterAckKind, ClientScalarAckKind, MovementControlError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};
use crate::world::movement::info::MovementInfo;

/// Counter-only client acknowledgement: packed GUID, u32 counter, `MovementInfo`.
///
/// Canonical length35–101 bytes. Gravity, root and knockback ACKs do not have
/// a float tail. Counter matching and movement eligibility are caller policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ClientCounterAck {
    kind: ClientCounterAckKind,
    guid: Guid,
    counter: u32,
    info: MovementInfo,
}
impl ClientCounterAck {
    /// Constructs from independent raw metadata and validated movement.
    pub const fn new(
        kind: ClientCounterAckKind,
        guid: Guid,
        counter: u32,
        info: MovementInfo,
    ) -> Self {
        Self {
            kind,
            guid,
            counter,
            info,
        }
    }
    /// Acknowledged opcode identity.
    pub const fn kind(&self) -> ClientCounterAckKind {
        self.kind
    }
    /// Mover GUID, not nested transport GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Raw acknowledgement counter.
    #[must_use]
    pub const fn counter(&self) -> u32 {
        self.counter
    }
    /// Borrows validated movement state.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.info
    }
    /// Decodes exactly one body; failure changes no input/caller state.
    /// # Errors
    /// Returns typed GUID, nested movement and complete-boundary errors.
    pub fn decode_body(
        kind: ClientCounterAckKind,
        input: &[u8],
    ) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let guid = Guid::read_packed(&mut reader)?;
        let counter = reader.read_u32_le()?;
        let info = read_info(&mut reader, kind.opcode())?;
        reader.finish()?;
        Ok(Self::new(kind, guid, counter, info))
    }
    /// Exact canonical body length.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        movement_len(self.guid, &self.info, 4)
    }
    /// Encodes fresh owned output with canonical packed GUID.
    /// # Errors
    /// Returns typed capacity/GUID/movement writing failure; no partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.counter)?;
        write_info(&self.info, &mut writer, self.kind.opcode())?;
        Ok(writer.finish())
    }
}

/// Scalar client acknowledgement: packed GUID, counter, `MovementInfo`, float bits.
///
/// Canonical length39–105 bytes. Parameter means speed/rate/height or native
/// float-valued apply state according to kind. It is not an integer Bool32;
/// all bits, including NaNs and noncanonical values, remain representable.
/// Pitch ACK045D has a dedicated type with the same reviewed wire shape.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ClientScalarAck {
    kind: ClientScalarAckKind,
    guid: Guid,
    counter: u32,
    info: MovementInfo,
    parameter: F32Bits,
}
impl ClientScalarAck {
    /// Constructs from validated movement and lossless independent scalar words.
    pub const fn new(
        kind: ClientScalarAckKind,
        guid: Guid,
        counter: u32,
        info: MovementInfo,
        parameter: F32Bits,
    ) -> Self {
        Self {
            kind,
            guid,
            counter,
            info,
            parameter,
        }
    }
    /// Acknowledged opcode and interpretation of parameter.
    pub const fn kind(&self) -> ClientScalarAckKind {
        self.kind
    }
    /// Mover GUID, not transport GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Raw acknowledgement counter.
    #[must_use]
    pub const fn counter(&self) -> u32 {
        self.counter
    }
    /// Borrows validated movement state.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.info
    }
    /// Lossless speed, rate, height or float-valued apply-state slot.
    pub const fn parameter(&self) -> F32Bits {
        self.parameter
    }
    /// Decodes exactly one supplied body without opcode/header bytes.
    /// # Errors
    /// Returns typed GUID, movement or complete-boundary failure.
    pub fn decode_body(
        kind: ClientScalarAckKind,
        input: &[u8],
    ) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let guid = Guid::read_packed(&mut reader)?;
        let counter = reader.read_u32_le()?;
        let info = read_info(&mut reader, kind.opcode())?;
        let parameter = F32Bits::from_bits(reader.read_u32_le()?);
        reader.finish()?;
        Ok(Self::new(kind, guid, counter, info, parameter))
    }
    /// Exact canonical body length.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        movement_len(self.guid, &self.info, 8)
    }
    /// Encodes fresh owned bytes, preserving all scalar bits.
    /// # Errors
    /// Returns typed capacity, GUID or nested movement failure; no partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.counter)?;
        write_info(&self.info, &mut writer, self.kind.opcode())?;
        writer.write_u32_le(self.parameter.bits())?;
        Ok(writer.finish())
    }
}
