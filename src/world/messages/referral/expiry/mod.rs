//! Wire message: `SMSG_REFER_A_FRIEND_EXPIRED` (S→C, opcode `0x001E`).

use super::ReferralError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Expired refer-a-friend link notification containing one full GUID.
///
/// Body is exactly eight little-endian GUID bytes; unlike the level-grant
/// messages, this field is not packed.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgReferAFriendExpired {
    /// Full semantic GUID of expired friend link.
    pub guid: Guid,
}

impl SmsgReferAFriendExpired {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x001E;

    /// Decodes exactly one full little-endian GUID.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ReferralError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ReferralError> {
        Ok(Self {
            guid: Guid::read_full(reader)?,
        })
    }

    /// Returns the fixed complete body length.
    ///
    /// # Errors
    /// This fixed-width calculation has no failure case.
    pub const fn encoded_body_len(&self) -> Result<usize, ReferralError> {
        Ok(8)
    }

    /// Encodes the full GUID as eight little-endian bytes.
    ///
    /// # Errors
    /// Returns output-allocation or writer errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ReferralError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
