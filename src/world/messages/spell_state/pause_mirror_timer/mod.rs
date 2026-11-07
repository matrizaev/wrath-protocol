//! `SMSG_PAUSE_MIRROR_TIMER` (S→C, opcode `0x01DA`).

use super::{MirrorTimerType, SpellStateError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Pauses or resumes a mirror timer; frozen byte remains raw.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPauseMirrorTimer {
    timer: MirrorTimerType,
    is_frozen: u8,
}

impl SmsgPauseMirrorTimer {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01DA;

    /// Constructs packet without normalizing frozen byte.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(timer: MirrorTimerType, is_frozen: u8) -> Result<Self, SpellStateError> {
        Ok(Self { timer, is_frozen })
    }

    /// Returns timer selector.
    pub const fn timer(self) -> MirrorTimerType {
        self.timer
    }

    /// Returns raw frozen byte.
    #[must_use]
    pub const fn is_frozen(self) -> u8 {
        self.is_frozen
    }

    /// Decodes exact five-byte body.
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
        let is_frozen = reader.read_u8()?;
        Self::try_new(timer, is_frozen)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(5)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.timer.value())?;
        writer.write_u8(self.is_frozen)?;
        Ok(writer.finish())
    }
}
