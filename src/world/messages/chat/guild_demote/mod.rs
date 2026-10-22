//! Guild-demotion request (`CMSG_GUILD_DEMOTE`, opcode `0x008C`).

use super::ChatError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Requests demotion of guild member named by a NUL-terminated byte string.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildDemote {
    /// Raw player-name bytes excluding the wire NUL.
    pub player_name: WireCString,
}

impl CmsgGuildDemote {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x008C;

    /// Decodes one complete `CString` body.
    ///
    /// Native `Script_GuildDemote` writes this string using `CDataStore::PutString`.
    /// The client's gameplay UI name limit is not a wire-validity rule.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let player_name = WireCString::try_from_bytes(reader.c_string()?)?;
        reader.finish()?;
        Ok(Self { player_name })
    }

    /// Returns complete body length.
    ///
    /// # Errors
    /// Returns checked string-length errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChatError> {
        Ok(self.player_name.encoded_nul_len()?)
    }

    /// Encodes one `CString` body.
    ///
    /// # Errors
    /// Returns allocation or checked-length errors. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.player_name.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}
