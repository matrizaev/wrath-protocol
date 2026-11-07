//! Wire message: `SMSG_GODMODE` / native `SMSG_GOD_MODE` (S→C, opcode `0x0023`).
//!
//! Native build-12340 receiver reads one raw octet and treats every nonzero
//! value as enabled for its action. The codec preserves the octet without
//! boolean normalization. Body decoding requires exactly one byte; suffix
//! rejection is local complete-body API policy, not a claim about native EOF
//! behavior.

use super::ConsoleError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Raw enabled octet from the build-12340 `SMSG_GODMODE` body.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGodmode {
    /// Raw wire octet; native action treats zero as disabled and nonzero as enabled.
    pub enabled: u8,
}

impl SmsgGodmode {
    /// Server-to-client opcode `0x0023`.
    pub const OPCODE: u16 = 0x0023;

    /// Decodes exactly one raw octet from a complete body.
    ///
    /// # Errors
    ///
    /// Returns a typed read error for an empty or trailing-byte body. Native
    /// field reads establish the one-byte layout, not native packet-boundary
    /// behavior.
    #[must_use = "handle malformed console body errors"]
    pub fn decode_body(input: &[u8]) -> Result<Self, ConsoleError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ConsoleError> {
        Ok(Self {
            enabled: reader.read_u8()?,
        })
    }

    /// Encodes the raw octet into a fresh one-byte body.
    ///
    /// # Errors
    ///
    /// Returns a typed output-allocation or checked-size error; no partial
    /// output is exposed on failure.
    #[must_use = "handle console body encoding errors"]
    pub fn encode_body(&self) -> Result<Vec<u8>, ConsoleError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.enabled)?;
        Ok(writer.finish())
    }

    /// Returns exact body length, one byte.
    ///
    /// # Errors
    ///
    /// This fixed-size length is always available; the result type is retained
    /// for the public codec contract and currently returns `Ok`.
    #[must_use = "handle console body length errors"]
    pub const fn encoded_body_len(&self) -> Result<usize, ConsoleError> {
        Ok(1)
    }
}
