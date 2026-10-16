//! Wire message: `CMSG_REMOVE_GLYPH` (C→S, opcode 0x048A).

use super::MovementControlError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Glyph removal request, exactly one little-endian u32 socket slot.
///
/// This is a socket slot, not a glyph spell/content ID. The native UI's
/// six-slot eligibility check is not a wire restriction. All u32 bits survive.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgRemoveGlyph {
    slot: u32,
}

impl CmsgRemoveGlyph {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x048A;

    /// Constructs a request without checking glyph-slot eligibility.
    ///
    /// # Errors
    ///
    /// Currently infallible: every u32 word is representable.
    pub const fn try_new(slot: u32) -> Result<Self, MovementControlError> {
        Ok(Self { slot })
    }

    /// Returns the raw full-width socket slot.
    #[must_use]
    pub const fn slot(&self) -> u32 {
        self.slot
    }

    /// Decodes exactly one slot; input remains unchanged on failure.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let value = Self {
            slot: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns the exact body size (4).
    ///
    /// # Errors
    ///
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        Ok(4)
    }

    /// Encodes the slot into privately reserved output.
    ///
    /// # Errors
    ///
    /// Returns a write error without exposing partial bytes or changing state.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.slot)?;
        Ok(writer.finish())
    }
}
