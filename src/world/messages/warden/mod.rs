//! Opaque build-12340 Warden message bodies.
//!
//! `SMSG_WARDEN_DATA` (S→C, opcode `0x02E6`) and `CMSG_WARDEN_DATA` (C→S,
//! opcode `0x02E7`) each contain one `encrypted_data` byte remainder. These
//! codecs preserve body bytes without interpreting commands or performing
//! encryption, decryption, checksums, or other Warden operations. They do not
//! establish framing boundaries, authenticity, or inner-payload validity.

pub use self::error::WardenError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

mod error;

/// Typed payload for native `SMSG_WARDEN_DATA` (server-to-client, opcode
/// `0x02E6`). Its complete body is the opaque `encrypted_data` remainder.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgWardenData {
    encrypted_data: Vec<u8>,
}

impl SmsgWardenData {
    /// Native server-to-client opcode `0x02E6`.
    pub const OPCODE: u16 = 0x02E6;

    /// Constructs a body from its complete opaque byte remainder.
    #[must_use = "retain the constructed Warden payload"]
    pub const fn new(encrypted_data: Vec<u8>) -> Self {
        Self { encrypted_data }
    }

    /// Returns the exact opaque bytes carried by this message body.
    #[must_use]
    pub fn encrypted_data(&self) -> &[u8] {
        &self.encrypted_data
    }

    /// Decodes all supplied bytes as the complete body remainder.
    ///
    /// This performs no Warden command parsing or cryptographic operation.
    /// Frame boundaries and their limits belong to `world::framing`.
    ///
    /// # Errors
    ///
    /// Returns [`WardenError::Read`] if allocation for the owned bytes fails.
    #[must_use = "handle the Warden body decoding result"]
    pub fn decode_body(input: &[u8]) -> Result<Self, WardenError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, WardenError> {
        let remaining = reader.remaining()?;
        let encrypted_data = reader.take_owned(remaining)?;
        Ok(Self { encrypted_data })
    }

    /// Encodes the opaque body bytes without adding a count or other prefix.
    ///
    /// No partial output is returned if output-buffer preparation fails.
    ///
    /// # Errors
    ///
    /// Returns [`WardenError::Write`] if output-buffer allocation fails.
    #[must_use = "handle the Warden body encoding result"]
    pub fn encode_body(&self) -> Result<Vec<u8>, WardenError> {
        let mut writer = Writer::with_capacity(self.encrypted_data.len())?;
        writer.write_bytes(&self.encrypted_data)?;
        Ok(writer.finish())
    }

    /// Returns the exact body byte length without allocating.
    ///
    /// # Errors
    ///
    /// This calculation cannot fail; the `Result` matches the shared world
    /// message length API contract.
    #[must_use = "use the encoded Warden body length"]
    pub fn encoded_body_len(&self) -> Result<usize, WardenError> {
        Ok(self.encrypted_data.len())
    }
}

/// Typed payload for native `CMSG_WARDEN_DATA` (client-to-server, opcode
/// `0x02E7`). Its complete body is the opaque `encrypted_data` remainder.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgWardenData {
    encrypted_data: Vec<u8>,
}

impl CmsgWardenData {
    /// Native client-to-server opcode `0x02E7`.
    pub const OPCODE: u32 = 0x02E7;

    /// Constructs a body from its complete opaque byte remainder.
    #[must_use = "retain the constructed Warden payload"]
    pub const fn new(encrypted_data: Vec<u8>) -> Self {
        Self { encrypted_data }
    }

    /// Returns the exact opaque bytes carried by this message body.
    #[must_use]
    pub fn encrypted_data(&self) -> &[u8] {
        &self.encrypted_data
    }

    /// Decodes all supplied bytes as the complete body remainder.
    ///
    /// This performs no Warden command parsing or cryptographic operation.
    /// Frame boundaries and their limits belong to `world::framing`.
    ///
    /// # Errors
    ///
    /// Returns [`WardenError::Read`] if allocation for the owned bytes fails.
    #[must_use = "handle the Warden body decoding result"]
    pub fn decode_body(input: &[u8]) -> Result<Self, WardenError> {
        let mut reader = Reader::new(input);
        let remaining = reader.remaining()?;
        let encrypted_data = reader.take_owned(remaining)?;
        reader.finish()?;
        Ok(Self { encrypted_data })
    }

    /// Encodes the opaque body bytes without adding a count or other prefix.
    ///
    /// No partial output is returned if output-buffer preparation fails.
    ///
    /// # Errors
    ///
    /// Returns [`WardenError::Write`] if output-buffer allocation fails.
    #[must_use = "handle the Warden body encoding result"]
    pub fn encode_body(&self) -> Result<Vec<u8>, WardenError> {
        let mut writer = Writer::with_capacity(self.encrypted_data.len())?;
        writer.write_bytes(&self.encrypted_data)?;
        Ok(writer.finish())
    }

    /// Returns the exact body byte length without allocating.
    ///
    /// # Errors
    ///
    /// This calculation cannot fail; the `Result` matches the shared world
    /// message length API contract.
    #[must_use = "use the encoded Warden body length"]
    pub fn encoded_body_len(&self) -> Result<usize, WardenError> {
        Ok(self.encrypted_data.len())
    }
}
