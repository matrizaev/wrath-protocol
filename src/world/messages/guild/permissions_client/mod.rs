use super::GuildError;
use crate::codec::reader::Reader;

/// Empty client-to-server `MSG_GUILD_PERMISSIONS` request body (`0x03FD`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildPermissions;

impl CmsgGuildPermissions {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x03FD;

    /// Decodes an exactly empty body.
    ///
    /// # Errors
    /// Returns [`GuildError::Read`] for any trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Exact body length, always zero.
    ///
    /// # Errors
    /// This fixed empty body has no length failure and always returns `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(0)
    }

    /// Encodes the empty body without a frame header.
    ///
    /// # Errors
    /// This empty body requires no allocation or fallible operation.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        Ok(Vec::new())
    }
}
