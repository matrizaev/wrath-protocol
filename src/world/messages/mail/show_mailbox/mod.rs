//! Wire message: `SMSG_SHOW_MAILBOX` (S→C), opcode `0x0297`.

use super::MailError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server-to-client `SMSG_SHOW_MAILBOX` body (`0x0297`): one GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgShowMailbox {
    mailbox: Guid,
}

impl SmsgShowMailbox {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0297;

    /// Creates a mailbox-open notification.
    pub const fn new(mailbox: Guid) -> Self {
        Self { mailbox }
    }

    /// Mailbox GUID.
    pub const fn mailbox(self) -> Guid {
        self.mailbox
    }

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns a typed read error on truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, MailError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, MailError> {
        Ok(Self::new(Guid::new(reader.read_u64_le()?)))
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        8
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns a typed write error if output allocation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, MailError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.mailbox.value())?;
        Ok(writer.finish())
    }
}
