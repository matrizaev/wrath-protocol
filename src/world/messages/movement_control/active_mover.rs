//! Wire message: `CMSG_SET_ACTIVE_MOVER` (C→S, opcode 0x026A).

use super::MovementControlError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Active-mover selection, exactly eight full-GUID little-endian body bytes.
///
/// No movement record, packed-GUID mask or counter follows. Caller validates
/// whether this GUID may control movement; zero and all raw GUID bits survive.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetActiveMover {
    guid: Guid,
}

impl CmsgSetActiveMover {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x026A;

    /// Constructs a request without checking active-mover eligibility.
    ///
    /// # Errors
    ///
    /// Currently infallible: every GUID is representable.
    pub const fn try_new(guid: Guid) -> Result<Self, MovementControlError> {
        Ok(Self { guid })
    }

    /// Returns the requested mover's complete GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes exactly one full GUID; input remains unchanged on failure.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let value = Self {
            guid: Guid::new(reader.read_u64_le()?),
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns the exact body size (8).
    ///
    /// # Errors
    ///
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        Ok(8)
    }

    /// Encodes a full GUID into privately reserved output.
    ///
    /// # Errors
    ///
    /// Returns a write error without exposing partial bytes or changing state.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
