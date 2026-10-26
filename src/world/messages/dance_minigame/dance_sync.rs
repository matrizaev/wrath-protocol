//! `CMSG_SYNC_DANCE` (C→S, opcode `0x0450`), an active empty-body message.

use super::DanceMinigameError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Empty dance-sync completion message.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSyncDance;

impl CmsgSyncDance {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0450;
    /// Accepts only the empty complete body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, DanceMinigameError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }
    /// Returns zero body bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }
    /// Encodes an empty body.
    ///
    /// # Errors
    /// Returns a typed allocation error if the empty output buffer cannot be reserved.
    pub fn encode_body(&self) -> Result<Vec<u8>, DanceMinigameError> {
        Ok(Writer::with_capacity(0)?.finish())
    }
}
