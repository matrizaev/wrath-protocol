//! `SMSG_START_MIRROR_TIMER` (S→C, opcode `0x01D9`).

use super::super::spell_cast::SpellId;
use super::{MirrorTimerType, SpellStateError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Starts or refreshes one mirror timer. Boolean and selector bytes stay raw.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgStartMirrorTimer {
    timer: MirrorTimerType,
    time_remaining: u32,
    duration: u32,
    scale: i32,
    is_frozen: u8,
    spell: SpellId,
}

impl SmsgStartMirrorTimer {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01D9;

    /// Constructs packet; `scale` is signed i32 per `AzerothCore` writer.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(
        timer: MirrorTimerType,
        time_remaining: u32,
        duration: u32,
        scale: i32,
        is_frozen: u8,
        spell: SpellId,
    ) -> Result<Self, SpellStateError> {
        Ok(Self {
            timer,
            time_remaining,
            duration,
            scale,
            is_frozen,
            spell,
        })
    }

    /// Returns raw timer selector.
    pub const fn timer(self) -> MirrorTimerType {
        self.timer
    }

    /// Returns raw remaining-time word.
    #[must_use]
    pub const fn time_remaining(self) -> u32 {
        self.time_remaining
    }

    /// Returns raw duration word.
    #[must_use]
    pub const fn duration(self) -> u32 {
        self.duration
    }

    /// Returns signed scale word.
    #[must_use]
    pub const fn scale(self) -> i32 {
        self.scale
    }

    /// Returns raw frozen byte without boolean normalization.
    #[must_use]
    pub const fn is_frozen(self) -> u8 {
        self.is_frozen
    }

    /// Returns spell identifier.
    pub const fn spell(self) -> SpellId {
        self.spell
    }

    /// Decodes exact 21-byte body.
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
        let time_remaining = reader.read_u32_le()?;
        let duration = reader.read_u32_le()?;
        let scale = reader.read_i32_le()?;
        let is_frozen = reader.read_u8()?;
        let spell = SpellId::new(reader.read_u32_le()?);
        Self::try_new(timer, time_remaining, duration, scale, is_frozen, spell)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(21)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.timer.value())?;
        writer.write_u32_le(self.time_remaining)?;
        writer.write_u32_le(self.duration)?;
        writer.write_i32_le(self.scale)?;
        writer.write_u8(self.is_frozen)?;
        writer.write_u32_le(self.spell.value())?;
        Ok(writer.finish())
    }
}
