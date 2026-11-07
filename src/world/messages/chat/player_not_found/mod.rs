//! Player-not-found notice (`SMSG_CHAT_PLAYER_NOT_FOUND`, opcode `0x02A9`).

use super::{ChatError, validate_native_c_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

const PLAYER_NAME_MAX_WIRE_LEN: usize = 305;

/// Server notice carrying requested player-name bytes.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgChatPlayerNotFound {
    name: WireCString,
}

impl SmsgChatPlayerNotFound {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02A9;

    /// Constructs notice if name fits native 305-byte wire capacity.
    ///
    /// # Errors
    /// Returns [`ChatError::NativeCStringTooLong`] when encoded name exceeds
    /// native destination capacity, including its terminator.
    pub fn try_new(name: WireCString) -> Result<Self, ChatError> {
        validate_native_c_string(&name, "player name", PLAYER_NAME_MAX_WIRE_LEN)?;
        Ok(Self { name })
    }

    /// Name bytes excluding wire NUL.
    #[must_use]
    pub const fn name(&self) -> &WireCString {
        &self.name
    }

    /// Decodes one native-bounded `CString` body.
    ///
    /// Native `OnPlayerEvent` calls `CDataStore::GetString` with a 305-byte
    /// destination, including the NUL terminator.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChatError> {
        let name = WireCString::try_from_bytes(
            reader.c_string_with_wire_limit(PLAYER_NAME_MAX_WIRE_LEN)?,
        )?;
        Ok(Self { name })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns native-capacity or checked string-length errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChatError> {
        validate_native_c_string(&self.name, "player name", PLAYER_NAME_MAX_WIRE_LEN)?;
        Ok(self.name.encoded_nul_len()?)
    }

    /// Encodes one `CString` body.
    ///
    /// # Errors
    /// Returns native-capacity, allocation, or checked-length errors. No
    /// partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.name.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}
