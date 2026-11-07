//! Wire message: `SMSG_AUTH_CHALLENGE` (server to client, opcode `0x01EC`).

use super::AuthenticationError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// The fixed 40-byte build-12340 world authentication challenge body.
///
/// The body is `unknown1:u32`, `server_seed:u32`, and a 32-byte seed. The raw
/// unknown word is preserved; its general native acceptance range is not known.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAuthChallenge {
    unknown1: u32,
    server_seed: u32,
    seed: [u8; 32],
}

impl SmsgAuthChallenge {
    /// Server-to-client world opcode.
    pub const OPCODE: u16 = 0x01EC;

    /// Creates a challenge without imposing an unproven restriction on `unknown1`.
    pub const fn new(unknown1: u32, server_seed: u32, seed: [u8; 32]) -> Self {
        Self {
            unknown1,
            server_seed,
            seed,
        }
    }

    /// Decodes one complete 40-byte challenge body.
    ///
    /// # Errors
    ///
    /// Returns a typed read error for truncation or trailing bytes.
    #[must_use = "handle authentication body decoding errors"]
    pub fn decode_body(body: &[u8]) -> Result<Self, AuthenticationError> {
        let mut reader = Reader::new(body);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AuthenticationError> {
        let unknown1 = reader.read_u32_le()?;
        let server_seed = reader.read_u32_le()?;
        let seed = reader.read_array::<32>()?;
        Ok(Self::new(unknown1, server_seed, seed))
    }

    /// Encodes the complete 40-byte challenge body.
    ///
    /// # Errors
    ///
    /// Returns a typed allocation or checked-writer error; no partial body is
    /// exposed on failure.
    #[must_use = "handle authentication body encoding errors"]
    pub fn encode_body(&self) -> Result<Vec<u8>, AuthenticationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.unknown1)?;
        writer.write_u32_le(self.server_seed)?;
        writer.write_bytes(&self.seed)?;
        Ok(writer.finish())
    }

    /// Returns the exact body length, always 40 bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        40
    }

    /// Returns the raw first challenge word.
    #[must_use]
    pub const fn unknown1(&self) -> u32 {
        self.unknown1
    }

    /// Returns the server's authentication seed.
    #[must_use]
    pub const fn server_seed(&self) -> u32 {
        self.server_seed
    }

    /// Borrows the 32-byte challenge seed.
    #[must_use]
    pub const fn seed(&self) -> &[u8; 32] {
        &self.seed
    }
}
