//! Client-to-server equipment-set deletion (`CMSG_DELETEEQUIPMENT_SET`, opcode `0x013E`).

use super::ClientSettingsError;
use crate::types::Guid;

/// Client-to-server equipment-set deletion containing one packed GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgDeleteEquipmentSet {
    set: Guid,
}

impl CmsgDeleteEquipmentSet {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x013E;

    /// Creates a deletion request for one equipment-set GUID.
    pub const fn new(set: Guid) -> Self {
        Self { set }
    }

    /// Returns equipment-set GUID.
    pub const fn set(&self) -> Guid {
        self.set
    }

    /// Decodes one complete packed-GUID body.
    ///
    /// # Errors
    /// Returns malformed, truncated or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let set = Guid::decode_packed(input)?;
        Ok(Self { set })
    }

    /// Returns canonical encoded body length.
    ///
    /// # Errors
    /// This length calculation cannot fail; result type follows body API convention.
    pub fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(self.set.encoded_packed_len())
    }

    /// Encodes one canonical packed GUID without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        Ok(self.set.encode_packed()?)
    }
}
