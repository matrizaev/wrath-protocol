//! Wire message `CMSG_TOGGLE_CLOAK` (C→S, opcode `0x02BA`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Requests cloak visibility (`CMSG_TOGGLE_CLOAK` / `CMSG_SHOWING_CLOAK`, C→S).
///
/// Body is one raw visibility octet. Native senders emit 0 to hide and 1 to
/// show; codec preserves the octet rather than narrowing it to a Rust `bool`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgToggleCloak {
    /// Raw show-cloak octet.
    pub show_cloak: u8,
}

impl CmsgToggleCloak {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x02BA;

    /// Decodes one complete one-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self {
            show_cloak: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        Ok(1)
    }

    /// Encodes the raw body octet without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.show_cloak)?;
        Ok(writer.finish())
    }
}
