//! Reviewed packed-mover movement events and server broadcasts.

use super::body::{movement_len, read_info, write_info};
use super::{ClientMovementKind, MovementControlError, ServerMovementKind, ServerRateUpdateKind};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};
use crate::world::movement::info::MovementInfo;

/// Client movement event: packed mover GUID then `MovementInfo` (31–97 bytes).
///
/// No counter/scalar follows. Old-mover02D1 uses a packed GUID just like the
/// other independently reviewed kinds, not its reference's full-GUID layout.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgMovementEvent {
    kind: ClientMovementKind,
    guid: Guid,
    info: MovementInfo,
}
impl CmsgMovementEvent {
    /// Constructs with validated movement; flags need not match opcode names.
    pub const fn new(kind: ClientMovementKind, guid: Guid, info: MovementInfo) -> Self {
        Self { kind, guid, info }
    }
    /// Client opcode identity.
    pub const fn kind(&self) -> ClientMovementKind {
        self.kind
    }
    /// Mover (or old-mover for02D1), distinct from nested transport.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Borrows validated movement.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.info
    }
    /// Decodes exactly one body, preserving caller state on failure.
    /// # Errors
    /// Returns typed GUID, nested movement or complete-boundary failure.
    pub fn decode_body(
        kind: ClientMovementKind,
        input: &[u8],
    ) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(kind, &mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(
        kind: ClientMovementKind,
        reader: &mut Reader<'_>,
    ) -> Result<Self, MovementControlError> {
        let guid = Guid::read_packed(reader)?;
        let info = read_info(reader, kind.opcode())?;
        Ok(Self::new(kind, guid, info))
    }
    /// Exact canonical body length.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        movement_len(self.guid, &self.info, 0)
    }
    /// Encodes into privately reserved fresh output.
    /// # Errors
    /// Returns typed capacity/GUID/movement failure; no partial bytes escape.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        write_info(&self.info, &mut writer, self.kind.opcode())?;
        Ok(writer.finish())
    }
}

/// Server movement broadcast: packed mover GUID and `MovementInfo` (31–97 bytes).
///
/// No counter, scalar or boolean tail. Only `StartBackward` also has a client
/// event kind; similar MSG names do not imply opposite-direction codecs.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMovementUpdate {
    kind: ServerMovementKind,
    guid: Guid,
    info: MovementInfo,
}
impl SmsgMovementUpdate {
    /// Constructs from independent metadata and already validated movement.
    pub const fn new(kind: ServerMovementKind, guid: Guid, info: MovementInfo) -> Self {
        Self { kind, guid, info }
    }
    /// Server opcode identity.
    pub const fn kind(&self) -> ServerMovementKind {
        self.kind
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Borrows validated movement.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.info
    }
    /// Decodes exactly one body; no partial value or changed input on failure.
    /// # Errors
    /// Returns typed GUID, movement or complete-boundary failure.
    pub fn decode_body(
        kind: ServerMovementKind,
        input: &[u8],
    ) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(kind, &mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(
        kind: ServerMovementKind,
        reader: &mut Reader<'_>,
    ) -> Result<Self, MovementControlError> {
        let guid = Guid::read_packed(reader)?;
        let info = read_info(reader, u32::from(kind.opcode()))?;
        Ok(Self::new(kind, guid, info))
    }
    /// Exact canonical body length.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        movement_len(self.guid, &self.info, 0)
    }
    /// Encodes fresh owned bytes with canonical GUID packing.
    /// # Errors
    /// Returns typed capacity, GUID or movement error; no partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        write_info(&self.info, &mut writer, u32::from(self.kind.opcode()))?;
        Ok(writer.finish())
    }
}

/// Server rate broadcast: packed GUID, `MovementInfo`, float word (35–101 bytes).
///
/// No command counter. Collision-height update0518 retains its dedicated type.
/// All rate bits survive without physical-plausibility checks or normalization.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgRateUpdate {
    kind: ServerRateUpdateKind,
    guid: Guid,
    info: MovementInfo,
    parameter: F32Bits,
}
impl SmsgRateUpdate {
    /// Constructs from independent metadata and validated movement.
    pub const fn new(
        kind: ServerRateUpdateKind,
        guid: Guid,
        info: MovementInfo,
        parameter: F32Bits,
    ) -> Self {
        Self {
            kind,
            guid,
            info,
            parameter,
        }
    }
    /// Server opcode and parameter interpretation.
    pub const fn kind(&self) -> ServerRateUpdateKind {
        self.kind
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Borrows validated movement.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.info
    }
    /// Lossless speed/angular-rate word.
    pub const fn parameter(&self) -> F32Bits {
        self.parameter
    }
    /// Decodes exactly one body, changing no caller state on failure.
    /// # Errors
    /// Returns typed GUID, movement or complete-boundary failures.
    pub fn decode_body(
        kind: ServerRateUpdateKind,
        input: &[u8],
    ) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(kind, &mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(
        kind: ServerRateUpdateKind,
        reader: &mut Reader<'_>,
    ) -> Result<Self, MovementControlError> {
        let guid = Guid::read_packed(reader)?;
        let info = read_info(reader, u32::from(kind.opcode()))?;
        let parameter = F32Bits::from_bits(reader.read_u32_le()?);
        Ok(Self::new(kind, guid, info, parameter))
    }
    /// Exact canonical body length.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        movement_len(self.guid, &self.info, 4)
    }
    /// Encodes fresh owned bytes, never a caller-visible partial prefix.
    /// # Errors
    /// Returns typed capacity, GUID or movement writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        write_info(&self.info, &mut writer, u32::from(self.kind.opcode()))?;
        writer.write_u32_le(self.parameter.bits())?;
        Ok(writer.finish())
    }
}
