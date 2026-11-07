//! Separate knockback command and broadcast field tables.

use super::MovementControlError;
use super::body::{movement_len, packed_len, read_info, write_info};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};
use crate::world::movement::info::MovementInfo;

/// `SMSG_MOVE_KNOCK_BACK` (00EF), S→C,21–29 canonical bytes.
///
/// Packed GUID, u32 counter, then four float slots in command wire order:
/// direction component A, direction component B, horizontal speed, vertical
/// speed. AC labels A/B cosine/sine; no reordering or sign change is performed.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMoveKnockBack {
    guid: Guid,
    counter: u32,
    parameters: [F32Bits; 4],
}
impl SmsgMoveKnockBack {
    /// Server-originated opcode.
    pub const OPCODE: u16 = 0x00EF;
    /// Constructs raw slots without physical-plausibility policy.
    pub const fn new(guid: Guid, counter: u32, parameters: [F32Bits; 4]) -> Self {
        Self {
            guid,
            counter,
            parameters,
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
    /// Borrows the four command-order slots, not M's jump-slot order.
    #[must_use]
    pub const fn parameters(&self) -> &[F32Bits; 4] {
        &self.parameters
    }
    /// Decodes exactly one body without changing caller state.
    /// # Errors
    /// Returns typed GUID, truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(
        reader: &mut Reader<'_>,
    ) -> Result<Self, MovementControlError> {
        let guid = Guid::read_packed(reader)?;
        let counter = reader.read_u32_le()?;
        let parameters = [
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
        ];
        Ok(Self::new(guid, counter, parameters))
    }
    /// Exact canonical body length.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        packed_len(self.guid, 20)
    }
    /// Encodes fresh output; failure exposes no partial bytes.
    /// # Errors
    /// Returns typed capacity or writing error.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.counter)?;
        for slot in self.parameters {
            writer.write_u32_le(slot.bits())?;
        }
        Ok(writer.finish())
    }
}

/// `MSG_MOVE_KNOCK_BACK` (00F1), admitted S→C only,47–113 bytes.
///
/// Packed GUID, `MovementInfo`, then four unconditional float slots in broadcast
/// order: direction A/B, horizontal, vertical. AC calls A/B sine/cosine, opposite
/// to its command labels. These slots are independent of M's optional jump;
/// absence of FALLING never removes this16-byte suffix. No counter appears.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMoveKnockBackBroadcast {
    guid: Guid,
    info: MovementInfo,
    parameters: [F32Bits; 4],
}
impl SmsgMoveKnockBackBroadcast {
    /// Server-originated opcode.
    pub const OPCODE: u16 = 0x00F1;
    /// Constructs validated movement with independently preserved suffix slots.
    pub const fn new(guid: Guid, info: MovementInfo, parameters: [F32Bits; 4]) -> Self {
        Self {
            guid,
            info,
            parameters,
        }
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Borrows validated movement, whose jump fields are separate from suffix.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.info
    }
    /// Borrows the four broadcast-order float slots.
    #[must_use]
    pub const fn parameters(&self) -> &[F32Bits; 4] {
        &self.parameters
    }
    /// Decodes exactly one body; no partial value escapes on failure.
    /// # Errors
    /// Returns typed GUID, nested movement or complete-boundary errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(
        reader: &mut Reader<'_>,
    ) -> Result<Self, MovementControlError> {
        let guid = Guid::read_packed(reader)?;
        let info = read_info(reader, u32::from(Self::OPCODE))?;
        let parameters = [
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
        ];
        Ok(Self::new(guid, info, parameters))
    }
    /// Exact canonical body length.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        movement_len(self.guid, &self.info, 16)
    }
    /// Encodes into privately reserved output, with no caller-visible partial write.
    /// # Errors
    /// Returns typed capacity, GUID or nested movement writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        write_info(&self.info, &mut writer, u32::from(Self::OPCODE))?;
        for slot in self.parameters {
            writer.write_u32_le(slot.bits())?;
        }
        Ok(writer.finish())
    }
}
