//! `SMSG_MODIFY_COOLDOWN` (S→C, opcode `0x0491`).

use super::super::spell_cast::SpellId;
use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Cooldown adjustment; `AzerothCore` writes cooldown as signed i32 milliseconds.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgModifyCooldown {
    spell: SpellId,
    player: Guid,
    cooldown_ms: i32,
}

impl SmsgModifyCooldown {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0491;

    /// Constructs adjustment without cooldown-policy validation.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(
        spell: SpellId,
        player: Guid,
        cooldown_ms: i32,
    ) -> Result<Self, SpellStateError> {
        Ok(Self {
            spell,
            player,
            cooldown_ms,
        })
    }

    /// Returns spell identifier.
    pub const fn spell(self) -> SpellId {
        self.spell
    }

    /// Returns full player GUID.
    pub const fn player(self) -> Guid {
        self.player
    }

    /// Returns signed cooldown adjustment in milliseconds.
    #[must_use]
    pub const fn cooldown_ms(self) -> i32 {
        self.cooldown_ms
    }

    /// Decodes exact body: u32 spell, full GUID, signed i32 adjustment.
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
        let spell = SpellId::new(reader.read_u32_le()?);
        let player = Guid::read_full(reader)?;
        let cooldown_ms = reader.read_i32_le()?;
        Self::try_new(spell, player, cooldown_ms)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(16)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.spell.value())?;
        writer.write_u64_le(self.player.value())?;
        writer.write_i32_le(self.cooldown_ms)?;
        Ok(writer.finish())
    }
}
