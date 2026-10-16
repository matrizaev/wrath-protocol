//! Wire message: `CMSG_TELEPORT_TO_UNIT` (C→S, opcode `0x0009`).

use super::TeleportError;
use crate::types::WireCString;

/// `CMSG_TELEPORT_TO_UNIT` (0009, C→S): raw NUL-terminated name.
/// Body length1+name octets, with no hidden UTF-8, DBC or255-byte cap.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgTeleportToUnit {
    name: WireCString,
}
impl CmsgTeleportToUnit {
    /// Client opcode.
    pub const OPCODE: u32 = 0x0009;
    /// Constructs from a validated raw wire string; ownership is moved.
    pub const fn new(name: WireCString) -> Self {
        Self { name }
    }
    /// Name octets excluding terminator, without normalization.
    #[must_use]
    pub fn name(&self) -> &[u8] {
        self.name.as_bytes()
    }
    /// Decodes exactly one body; terminator and EOF checked before allocation.
    /// # Errors
    /// Returns raw-string boundary or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        Ok(Self::new(WireCString::decode_nul(input)?))
    }
    /// Checked exact body size including terminator, excluding opcode/header.
    /// # Errors
    /// Returns checked terminator length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(self.name.encoded_nul_len()?)
    }
    /// Encodes fresh output; failure exposes no partial bytes.
    /// # Errors
    /// Returns checked length/capacity/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        Ok(self.name.encode_nul()?)
    }
}
