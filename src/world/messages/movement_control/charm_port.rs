//! Native console charm-port request, separate from ordinary movement records.

use super::MovementControlError;
use crate::codec::writer::Writer;
use crate::types::Vector4;

/// `CMSG_MOVE_CHARM_PORT_CHEAT` (0x00E0), C→S, exactly 16 body bytes.
///
/// Four little-endian float words in x/y/z/orientation order. Native `charmport`
/// computes this opcode before writing the coordinates; no GUID, map, counter
/// or `MovementInfo` appears. Console access and coordinate eligibility are
/// caller policy. Every float bit pattern is preserved without conversion.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgMoveCharmPortCheat {
    position: Vector4,
}

impl CmsgMoveCharmPortCheat {
    /// Client-originated opcode, computed by the native console writer.
    pub const OPCODE: u32 = 0x00E0;

    /// Constructs independent coordinate/orientation words without gameplay checks.
    pub const fn new(position: Vector4) -> Self {
        Self { position }
    }

    /// Returns the lossless x/y/z/orientation slots.
    pub const fn position(&self) -> Vector4 {
        self.position
    }

    /// Decodes exactly one body; errors leave input and caller state unchanged.
    ///
    /// # Errors
    ///
    /// Returns a typed primitive read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        Ok(Self::new(Vector4::decode_le(input)?))
    }

    /// Exact body length, excluding opcode and header.
    ///
    /// # Errors
    ///
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        Ok(Vector4::ENCODED_LEN)
    }

    /// Encodes fresh owned bytes; no partial output escapes on returned error.
    ///
    /// # Errors
    ///
    /// Returns a typed reservation or writing error without changing caller state.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(Vector4::ENCODED_LEN)?;
        writer.write_bytes(&self.position.encode_le())?;
        Ok(writer.finish())
    }
}
