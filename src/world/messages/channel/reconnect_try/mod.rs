use super::ChannelError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// COMSAT reconnect-attempt notification (`SMSG_COMSAT_RECONNECT_TRY`, `0x03E0`).
///
/// Native handler performs a fixed error action without reading body fields.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgComsatReconnectTry;

impl SmsgComsatReconnectTry {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03E0;

    /// Decodes the required empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChannelError> {
        let reader = Reader::new(input);
        reader.finish()?;
        Ok(Self)
    }

    /// Decodes the empty message without consuming shared-reader bytes.
    pub(crate) fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self
    }

    /// Returns empty body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }

    /// Encodes empty body.
    ///
    /// # Errors
    /// Returns allocation failure. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        Ok(Writer::with_capacity(0)?.finish())
    }
}
