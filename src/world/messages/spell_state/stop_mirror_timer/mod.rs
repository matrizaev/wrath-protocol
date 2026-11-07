//! `SMSG_STOP_MIRROR_TIMER` (S→C, opcode `0x01DB`).

use super::{MirrorTimerType, SpellStateError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Stops one mirror timer.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgStopMirrorTimer {
    timer: MirrorTimerType,
}

impl SmsgStopMirrorTimer {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01DB;

    /// Constructs packet.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(timer: MirrorTimerType) -> Result<Self, SpellStateError> {
        Ok(Self { timer })
    }

    /// Returns raw timer selector.
    pub const fn timer(self) -> MirrorTimerType {
        self.timer
    }

    /// Decodes exact four-byte body.
    /// # Errors
    ///
    /// Returns an error if input is truncated, has trailing bytes, or violates the body layout.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellStateError> {
        let timer = MirrorTimerType::new(reader.read_u32_le()?);
        Self::try_new(timer)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(4)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.timer.value())?;
        Ok(writer.finish())
    }
}
