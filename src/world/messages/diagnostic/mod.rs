//! Build-12340 diagnostic and bot-check message bodies.
//!
//! `SMSG_CHECK_FOR_BOTS` (`0x0015`, S→C) carries one fixed 16-byte key field.
//! Field contents remain uninterpreted. Complete-body decoding enforces the
//! local 16-byte body boundary; native suffix and EOF behavior are unproven.

pub use self::error::DiagnosticError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

mod error;

/// Server-to-client `SMSG_CHECK_FOR_BOTS` (`0x0015`) body.
///
/// Wire layout: one uninterpreted 16-byte key. Native build-12340 client reads
/// exactly 16 bytes; it does not establish suffix or packet-boundary policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCheckForBots {
    /// Raw key bytes, preserved without interpretation.
    pub key: [u8; 16],
}

impl SmsgCheckForBots {
    /// Server-to-client `SMSG_CHECK_FOR_BOTS` opcode.
    pub const OPCODE: u16 = 0x0015;

    /// Decodes one complete 16-byte message body.
    ///
    /// # Errors
    ///
    /// Returns a truncation error when fewer than 16 bytes are supplied, or a
    /// trailing-bytes error when more than 16 bytes are supplied. Exact suffix
    /// rejection is complete-body API policy, not a native EOF claim.
    #[must_use = "handle malformed or incomplete message bodies"]
    pub fn decode_body(input: &[u8]) -> Result<Self, DiagnosticError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, DiagnosticError> {
        Ok(Self {
            key: reader.read_array::<16>()?,
        })
    }

    /// Encodes the fixed 16-byte body into owned output.
    ///
    /// # Errors
    ///
    /// Returns an allocation or checked-output error. No partial output escapes.
    #[must_use = "handle output allocation or size errors"]
    pub fn encode_body(&self) -> Result<Vec<u8>, DiagnosticError> {
        let mut writer = Writer::with_capacity(16)?;
        writer.write_bytes(&self.key)?;
        Ok(writer.finish())
    }

    /// Returns the exact encoded body length, always 16 bytes.
    ///
    /// # Errors
    ///
    /// The fixed-width body has no fallible size calculation; this returns `Ok(16)`.
    #[must_use = "handle the body-length result"]
    pub fn encoded_body_len(&self) -> Result<usize, DiagnosticError> {
        Ok(16)
    }
}
