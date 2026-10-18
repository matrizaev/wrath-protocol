//! Shared rune-transition cooldown fields used by spell start/go bodies.

use super::SpellCastError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Rune masks and cooldown octets for runes transitioning from ready to cooldown.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct RuneCooldowns {
    initial_mask: u8,
    after_cast_mask: u8,
    cooldowns: Vec<u8>,
}

impl RuneCooldowns {
    /// Constructs a rune update with exactly one cooldown per transitioned rune.
    ///
    /// Only the six native rune slots select cooldown octets; higher mask bits
    /// remain preserved but select no additional values.
    ///
    /// # Errors
    /// Returns `RuneCooldownCountMismatch` when cooldown count differs from
    /// `initial_mask & !after_cast_mask` across the low six bits.
    pub fn try_new(
        initial_mask: u8,
        after_cast_mask: u8,
        cooldowns: Vec<u8>,
    ) -> Result<Self, SpellCastError> {
        let expected = cooldown_count(initial_mask, after_cast_mask)?;
        if cooldowns.len() != expected {
            return Err(SpellCastError::RuneCooldownCountMismatch {
                expected,
                actual: cooldowns.len(),
            });
        }
        Ok(Self {
            initial_mask,
            after_cast_mask,
            cooldowns,
        })
    }

    /// Returns the raw initial rune mask.
    #[must_use]
    pub const fn initial_mask(&self) -> u8 {
        self.initial_mask
    }

    /// Returns the raw post-cast rune mask.
    #[must_use]
    pub const fn after_cast_mask(&self) -> u8 {
        self.after_cast_mask
    }

    /// Borrows cooldown octets in native ascending-rune order.
    #[must_use]
    pub fn cooldowns(&self) -> &[u8] {
        &self.cooldowns
    }

    /// Returns the two mask bytes plus selected cooldown bytes.
    #[must_use]
    pub fn encoded_len(&self) -> usize {
        2_usize.saturating_add(self.cooldowns.len())
    }

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, SpellCastError> {
        let initial_mask = reader.read_u8()?;
        let after_cast_mask = reader.read_u8()?;
        let count = cooldown_count(initial_mask, after_cast_mask)?;
        let bytes = reader.take(count)?;
        let mut cooldowns = Vec::new();
        cooldowns
            .try_reserve_exact(count)
            .map_err(|source| SpellCastError::Allocation {
                field: "rune cooldowns",
                source,
            })?;
        cooldowns.extend_from_slice(bytes);
        Self::try_new(initial_mask, after_cast_mask, cooldowns)
    }

    pub(crate) fn write(&self, writer: &mut Writer) -> Result<(), SpellCastError> {
        writer.write_u8(self.initial_mask)?;
        writer.write_u8(self.after_cast_mask)?;
        writer.write_bytes(&self.cooldowns)?;
        Ok(())
    }
}

fn cooldown_count(initial_mask: u8, after_cast_mask: u8) -> Result<usize, SpellCastError> {
    usize::try_from((initial_mask & !after_cast_mask & 0x3F).count_ones()).map_err(|_| {
        SpellCastError::LengthOverflow {
            field: "rune cooldown count",
        }
    })
}
